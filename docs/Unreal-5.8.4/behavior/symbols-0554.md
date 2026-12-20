# Записи 553001–554000

[По модулям](README.md) · [Предыдущий том](symbols-0553.md) · [Следующий том](symbols-0555.md)

<a id="sym-553001"></a>

## FJoinSessionOptions::FJoinSessionOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 2942 · function

```
FJoinSessionOptions::FJoinSessionOptions(const char * InSessionNameAnsi)
```

AST · строки 2942–2947

```
2942 Инициализирует — : TNamedSessionOptions<EOS_Sessions_JoinSessionOptions>(InSessionNameAnsi)
2945 Записывает в ApiVersion значение 2
2946 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_JOINSESSION_API_LATEST, 2)
```

<a id="sym-553002"></a>

## FOnlineSessionEOS::JoinEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 2952 · function

```
uint32 FOnlineSessionEOS::JoinEOSSession(int32 PlayerNum,FNamedOnlineSession * Session)
```

AST · строки 2952–3009

```
2954 Если (!Session->SessionInfo.IsValid())
2956   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Session (%s) has invalid session info"), *Session->SessionName.ToString())
2957   Возвращает ONLINE_FAIL
2959 Объявляет — EOS_ProductUserId ProductUserId = EOSSubsystem->UserManager->GetLocalProductUserId(PlayerNum);
2960 Если (ProductUserId == nullptr)
2962   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Session (%s) invalid user id (%d)"), *Session->SessionName.ToString(), PlayerNum)
2963   Возвращает ONLINE_FAIL
2965 Объявляет — TSharedPtr<FOnlineSessionInfoEOS> EOSSessionInfo = StaticCastSharedPtr<FOnlineSessionInfoEOS>(Session->SessionInfo);
2966 Если (!EOSSessionInfo->SessionId->IsValid())
2968   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("Session (%s) has invalid session id"), *Session->SessionName.ToString())
2969   Возвращает ONLINE_FAIL
2972 Записывает в Session->SessionState значение EOnlineSessionState::Pending
2974 Объявляет — FName SessionName = Session->SessionName;
2976 Объявляет — FJoinSessionCallback* CallbackObj = new FJoinSessionCallback(FOnlineSessionEOSWeakPtr(AsShared()));
2977 Записывает в CallbackObj->CallbackLambda значение [this, SessionName](const EOS_Sessions_JoinSessionCallbackInfo* Data) { bool bWasSuccessful = false; FNamedOnlineSession* Session = GetNamedSession(SessionName); if (Session) { bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { BeginSessionAnalytics(Session); } else { UE_LOG_ONLINE_SESSION(Error, TEXT("EOS_Sessions_JoinSession() failed for session (%s) with EOS result code (%s)"), *SessionName.ToString(), *LexToString(Data->ResultCode)); Session->SessionState = EOnlineSessionState::NoSession; RemoveNamedSession(SessionName); } } TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError); }
3002 Объявляет — FJoinSessionOptions Options(TCHAR_TO_UTF8(*Session->SessionName.ToString()));
3003 Записывает в Options.LocalUserId значение ProductUserId
3004 Записывает в Options.SessionHandle значение EOSSessionInfo->SessionHandle->SessionDetailsHandle
3005 Записывает в Options.bPresenceEnabled значение Session->SessionSettings.bUsesPresence
3006 Вызывает EOS_Sessions_JoinSession(EOSSubsystem->SessionsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3008 Возвращает ONLINE_IO_PENDING
```

<a id="sym-553003"></a>

## FOnlineSessionEOS::JoinEOSSession::__anon821df3293d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 2978 · function

```
FOnlineSessionEOS::JoinEOSSession::__anon821df3293d02(const EOS_Sessions_JoinSessionCallbackInfo* Data)
```

Лямбда AST · строки 2978–3000

```
2977 Захват лямбды — [this, SessionName]
2979 Объявляет — bool bWasSuccessful = false;
2981 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
2982 Если (Session)
2984   Записывает в bWasSuccessful значение Data->ResultCode == EOS_EResult::EOS_Success
2985   Если (bWasSuccessful)
2987     Вызывает BeginSessionAnalytics(Session)
2989   Иначе
2991     Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("EOS_Sessions_JoinSession() failed for session (%s) with EOS result code (%s)"), *SessionName.ToString(), *LexToString(Data->ResultCode))
2993     Записывает в Session->SessionState значение EOnlineSessionState::NoSession
2995     Вызывает RemoveNamedSession(SessionName)
2999 Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
```

<a id="sym-553004"></a>

## FOnlineSessionEOS::JoinLANSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3011 · function

```
uint32 FOnlineSessionEOS::JoinLANSession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 3011–3030

```
3013 Объявляет — uint32 Result = ONLINE_FAIL;
3014 Записывает в Session->SessionState значение EOnlineSessionState::Pending
3016 Если (Session->SessionInfo.IsValid())
3019   Объявляет — TSharedPtr<const FOnlineSessionInfoEOS> SearchSessionInfo = StaticCastSharedPtr<const FOnlineSessionInfoEOS>(SearchSession->SessionInfo);
3020   Объявляет — TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoEOS>(Session->SessionInfo);
3021   Записывает в SessionInfo->HostAddr значение SearchSessionInfo->HostAddr->Clone()
3022   Записывает в Result значение ONLINE_SUCCESS
3024 Иначе
3026   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Session (%s) has invalid session info"), *Session->SessionName.ToString())
3029 Возвращает Result
```

<a id="sym-553005"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3032 · function

```
bool FOnlineSessionEOS::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

AST · строки 3032–3079

```
3034 Объявляет — bool bResult = false;
3039 Объявляет — EOS_HLobbySearch LobbySearchHandle;
3040 Объявляет — EOS_Lobby_CreateLobbySearchOptions CreateLobbySearchOptions = { 0 };
3041 Записывает в CreateLobbySearchOptions.ApiVersion значение 1
3042 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_CREATELOBBYSEARCH_API_LATEST, 1)
3043 Записывает в CreateLobbySearchOptions.MaxResults значение EOS_SESSIONS_MAX_SEARCH_RESULTS
3045 Объявляет — EOS_EResult CreateLobbySearchResult = EOS_Lobby_CreateLobbySearch(LobbyHandle, &CreateLobbySearchOptions, &LobbySearchHandle);
3046 Если (CreateLobbySearchResult == EOS_EResult::EOS_Success)
3048   Объявляет — const FUniqueNetIdEOS& FriendEOSId = FUniqueNetIdEOS::Cast(Friend);
3051   Объявляет — EOS_LobbySearch_SetTargetUserIdOptions SetTargetUserIdOptions = { 0 };
3052   Записывает в SetTargetUserIdOptions.ApiVersion значение 1
3053   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_SETTARGETUSERID_API_LATEST, 1)
3054   Записывает в SetTargetUserIdOptions.TargetUserId значение FriendEOSId.GetProductUserId()
3056   Вызывает EOS_LobbySearch_SetTargetUserId(LobbySearchHandle, &SetTargetUserIdOptions)
3059   Записывает в CurrentSessionSearch значение MakeShareable(new FOnlineSessionSearch())
3060   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::InProgress
3062   Вызывает StartLobbySearch(LocalUserNum, LobbySearchHandle, CurrentSessionSearch.ToSharedRef(), FOnSingleSessionResultCompleteDelegate::CreateLambda([this](int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& EOSResult) { TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bWasSuccessful, {EOSResult}); }))
3067   Записывает в bResult значение true
3069 Иначе
3071   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::FindFriendSession] CreateLobbySearch not successful. Finished with EOS_EResult %s"), *LexToString(CreateLobbySearchResult))
3072   Вызывает EOSSubsystem->ExecuteNextTick([this, LocalUserNum]() { TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, {}); })
3078 Возвращает bResult
```

<a id="sym-553006"></a>

## FOnlineSessionEOS::FindFriendSession::__anon821df3293e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3063 · function

```
FOnlineSessionEOS::FindFriendSession::__anon821df3293e02(int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& EOSResult)
```

Лямбда AST · строки 3063–3065

```
3062 Захват лямбды — [this]
3064 Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, bWasSuccessful, {EOSResult})
```

<a id="sym-553007"></a>

## FOnlineSessionEOS::FindFriendSession::__anon821df3293f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3073 · function

```
FOnlineSessionEOS::FindFriendSession::__anon821df3293f02()
```

Лямбда AST · строки 3073–3075

```
3072 Захват лямбды — [this, LocalUserNum]
3074 Вызывает TriggerOnFindFriendSessionCompleteDelegates(LocalUserNum, false, {})
```

<a id="sym-553008"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3081 · function

```
bool FOnlineSessionEOS::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

AST · строки 3081–3084

```
3083 Возвращает FindFriendSession(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(LocalUserId), Friend)
```

<a id="sym-553009"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3086 · function

```
bool FOnlineSessionEOS::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

AST · строки 3086–3095

```
3088 Вызывает EOSSubsystem->ExecuteNextTick([this, LocalUserIdRef = LocalUserId.AsShared()]() { // this function has to exist due to interface definition, but it does not have a meaningful implementation in EOS subsystem yet TriggerOnFindFriendSessionCompleteDelegates(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(*LocalUserIdRef), false, {}); })
3094 Возвращает true
```

<a id="sym-553010"></a>

## FOnlineSessionEOS::FindFriendSession::__anon821df3294002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3089 · function

```
FOnlineSessionEOS::FindFriendSession::__anon821df3294002()
```

Лямбда AST · строки 3089–3092

```
3088 Захват лямбды — [this, LocalUserIdRef = LocalUserId.AsShared()]
3091 Вызывает TriggerOnFindFriendSessionCompleteDelegates(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(*LocalUserIdRef), false, {})
```

<a id="sym-553011"></a>

## FSendSessionInviteOptions::FSendSessionInviteOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3100 · function

```
FSendSessionInviteOptions::FSendSessionInviteOptions(const char * InSessionNameAnsi)
```

AST · строки 3100–3105

```
3100 Инициализирует — : TNamedSessionOptions<EOS_Sessions_SendInviteOptions>(InSessionNameAnsi)
3103 Записывает в ApiVersion значение 1
3104 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_SENDINVITE_API_LATEST, 1)
```

<a id="sym-553012"></a>

## FOnlineSessionEOS::SendSessionInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3110 · function

```
bool FOnlineSessionEOS::SendSessionInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

AST · строки 3110–3132

```
3112 Объявляет — bool bResult = false;
3114 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3115 Если (Session != nullptr)
3117   Если (Session->SessionSettings.bUseLobbiesIfAvailable)
3119     Записывает в bResult значение SendLobbyInvite(SessionName, SenderId, ReceiverId)
3121   Иначе
3123     Записывает в bResult значение SendEOSSessionInvite(SessionName, SenderId, ReceiverId)
3126 Иначе
3128   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::SendSessionInvite] Session with name %s not valid"), *SessionName.ToString())
3131 Возвращает bResult
```

<a id="sym-553013"></a>

## FOnlineSessionEOS::SendLobbyInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3134 · function

```
bool FOnlineSessionEOS::SendLobbyInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

AST · строки 3134–3161

```
3136 Объявляет — EOS_Lobby_SendInviteOptions SendInviteOptions = { 0 };
3137 Записывает в SendInviteOptions.ApiVersion значение 1
3138 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_SENDINVITE_API_LATEST, 1)
3139 Объявляет — const FTCHARToUTF8 Utf8LobbyId(*GetNamedSession(SessionName)->SessionInfo->GetSessionId().ToString());
3140 Записывает в SendInviteOptions.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
3141 Записывает в SendInviteOptions.LocalUserId значение SenderId
3142 Записывает в SendInviteOptions.TargetUserId значение ReceiverId
3144 Объявляет — FLobbySendInviteCallback* CallbackObj = new FLobbySendInviteCallback(FOnlineSessionEOSWeakPtr(AsShared()));
3145 Записывает в LobbySendInviteCallback значение CallbackObj
3146 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_Lobby_SendInviteCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::SendLobbyInvite] SendInvite was successful.")); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::SendLobbyInvite] SendInvite not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); } }
3158 Вызывает EOS_Lobby_SendInvite(LobbyHandle, &SendInviteOptions, CallbackObj, CallbackObj->GetCallbackPtr())
3160 Возвращает true
```

<a id="sym-553014"></a>

## FOnlineSessionEOS::SendLobbyInvite::__anon821df3294102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3147 · function

```
FOnlineSessionEOS::SendLobbyInvite::__anon821df3294102(const EOS_Lobby_SendInviteCallbackInfo* Data)
```

Лямбда AST · строки 3147–3156

```
3146 Захват лямбды — [this]
3148 Если (Data->ResultCode == EOS_EResult::EOS_Success)
3150   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::SendLobbyInvite] SendInvite was successful."))
3152 Иначе
3154   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::SendLobbyInvite] SendInvite not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
```

<a id="sym-553015"></a>

## FOnlineSessionEOS::SendEOSSessionInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3163 · function

```
bool FOnlineSessionEOS::SendEOSSessionInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

AST · строки 3163–3182

```
3165 Объявляет — FSendSessionInviteOptions Options(TCHAR_TO_UTF8(*SessionName.ToString()));
3166 Записывает в Options.LocalUserId значение SenderId
3167 Записывает в Options.TargetUserId значение ReceiverId
3169 Объявляет — FSendSessionInviteCallback* CallbackObj = new FSendSessionInviteCallback(FOnlineSessionEOSWeakPtr(AsShared()));
3170 Записывает в CallbackObj->CallbackLambda значение [this, SessionName](const EOS_Sessions_SendInviteCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (!bWasSuccessful) { UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInvite() failed for session (%s) with EOS result code (%s)"), *SessionName.ToString(), *LexToString(Data->ResultCode)); } }
3179 Вызывает EOS_Sessions_SendInvite(EOSSubsystem->SessionsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3181 Возвращает true
```

<a id="sym-553016"></a>

## FOnlineSessionEOS::SendEOSSessionInvite::__anon821df3294202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3171 · function

```
FOnlineSessionEOS::SendEOSSessionInvite::__anon821df3294202(const EOS_Sessions_SendInviteCallbackInfo* Data)
```

Лямбда AST · строки 3171–3177

```
3170 Захват лямбды — [this, SessionName]
3172 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
3173 Если (!bWasSuccessful)
3175   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInvite() failed for session (%s) with EOS result code (%s)"), *SessionName.ToString(), *LexToString(Data->ResultCode))
```

<a id="sym-553017"></a>

## FOnlineSessionEOS::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3184 · function

```
bool FOnlineSessionEOS::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 3184–3201

```
3186 Объявляет — EOS_ProductUserId LocalUserId = EOSSubsystem->UserManager->GetLocalProductUserId(LocalUserNum);
3187 Если (LocalUserId == nullptr)
3189   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInviteToFriend() failed due to user (%d) being not logged in"), (int32)LocalUserNum)
3190   Возвращает false
3192 Объявляет — const FUniqueNetIdEOS& FriendEOSId = FUniqueNetIdEOS::Cast(Friend);
3193 Объявляет — const EOS_ProductUserId FriendId = FriendEOSId.GetProductUserId();
3194 Если (EOS_ProductUserId_IsValid(FriendId) == EOS_FALSE)
3196   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInviteToFriend() failed due to target user (%s) having not played this game"), *Friend.ToDebugString())
3197   Возвращает false
3200 Возвращает SendSessionInvite(SessionName, LocalUserId, FriendId)
```

<a id="sym-553018"></a>

## FOnlineSessionEOS::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3203 · function

```
bool FOnlineSessionEOS::SendSessionInviteToFriend(const FUniqueNetId & LocalNetId,FName SessionName,const FUniqueNetId & Friend)
```

AST · строки 3203–3221

```
3205 Объявляет — const FUniqueNetIdEOS& LocalEOSId = FUniqueNetIdEOS::Cast(LocalNetId);
3206 Объявляет — const EOS_ProductUserId LocalUserId = LocalEOSId.GetProductUserId();
3207 Если (EOS_ProductUserId_IsValid(LocalUserId) == EOS_FALSE)
3209   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInviteToFriend() failed due to user (%s) being not logged in"), *LocalNetId.ToDebugString())
3210   Возвращает false
3212 Объявляет — const FUniqueNetIdEOS& FriendEOSId = FUniqueNetIdEOS::Cast(Friend);
3213 Объявляет — const EOS_ProductUserId FriendId = FriendEOSId.GetProductUserId();
3214 Если (EOS_ProductUserId_IsValid(FriendId) == EOS_FALSE)
3216   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("SendSessionInviteToFriend() failed due to target user (%s) having not played this game"), *Friend.ToDebugString())
3217   Возвращает false
3220 Возвращает SendSessionInvite(SessionName, LocalUserId, FriendId)
```

<a id="sym-553019"></a>

## FOnlineSessionEOS::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3223 · function

```
bool FOnlineSessionEOS::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 3223–3233

```
3225 Перебор — for (const FUniqueNetIdRef& NetId : Friends)
3227   Если (SendSessionInviteToFriend(LocalUserNum, SessionName, *NetId) == false)
3229     Возвращает false
3232 Возвращает true
```

<a id="sym-553020"></a>

## FOnlineSessionEOS::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3235 · function

```
bool FOnlineSessionEOS::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

AST · строки 3235–3245

```
3237 Перебор — for (const FUniqueNetIdRef& NetId : Friends)
3239   Если (SendSessionInviteToFriend(LocalUserId, SessionName, *NetId) == false)
3241     Возвращает false
3244 Возвращает true
```

<a id="sym-553021"></a>

## FOnlineSessionEOS::PingSearchResults

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3247 · function

```
bool FOnlineSessionEOS::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3247–3250

```
3249 Возвращает false
```

<a id="sym-553022"></a>

## GetConnectStringFromSessionInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3253 · function

```
bool GetConnectStringFromSessionInfo(TSharedPtr<FOnlineSessionInfoEOS> & SessionInfo,FString & ConnectInfo,FName SocketNameOverride=NAME_None,int32 PortOverride=0)
```

AST · строки 3253–3277

```
3255 Если (!SessionInfo.IsValid() || !SessionInfo->HostAddr.IsValid())
3257   Возвращает false
3260 Объявляет — FString AddrString = SessionInfo->HostAddr->ToString(false);
3261 Если (AddrString.StartsWith(EOS_CONNECTION_URL_PREFIX, ESearchCase::IgnoreCase))
3263   Записывает в ConnectInfo значение FString::Printf(TEXT("[%s]"), *AddrString)
3265 Иначе
3267   Объявляет — int32 Port = PortOverride != 0 ? PortOverride : SessionInfo->HostAddr->GetPort();
3268   Записывает в ConnectInfo значение FString::Printf(TEXT("[%s]:%d"), *SessionInfo->HostAddr->ToString(false), Port)
3271 Если (SocketNameOverride != NAME_None)
3273   Вызывает ConnectInfo.ReplaceInline(*FName(NAME_GameNetDriver).ToString(), *SocketNameOverride.ToString())
3276 Возвращает true
```

<a id="sym-553023"></a>

## FOnlineSessionEOS::GetResolvedConnectString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3279 · function

```
bool FOnlineSessionEOS::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

AST · строки 3279–3310

```
3281 Объявляет — bool bSuccess = false;
3283 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3284 Если (Session != nullptr)
3286   Объявляет — TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoEOS>(Session->SessionInfo);
3287   Если (PortType == NAME_BeaconPort)
3289     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(Session->SessionSettings);
3290     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, NAME_BeaconNetDriver, BeaconListenPort)
3292   Иначе
3292     Если (PortType == NAME_GamePort)
3294       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
3297   Если (!bSuccess)
3299     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info for session %s in GetResolvedConnectString()"), *SessionName.ToString())
3302 Иначе
3304   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Unknown session name (%s) specified to GetResolvedConnectString()"), *SessionName.ToString())
3309 Возвращает bSuccess
```

<a id="sym-553024"></a>

## FOnlineSessionEOS::GetResolvedConnectString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3312 · function

```
bool FOnlineSessionEOS::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

AST · строки 3312–3336

```
3314 Объявляет — bool bSuccess = false;
3315 Если (SearchResult.Session.SessionInfo.IsValid())
3317   Объявляет — TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = StaticCastSharedPtr<FOnlineSessionInfoEOS>(SearchResult.Session.SessionInfo);
3319   Если (PortType == NAME_BeaconPort)
3321     Объявляет — int32 BeaconListenPort = GetBeaconPortFromSessionSettings(SearchResult.Session.SessionSettings);
3322     Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo, NAME_BeaconNetDriver, BeaconListenPort)
3324   Иначе
3324     Если (PortType == NAME_GamePort)
3326       Записывает в bSuccess значение GetConnectStringFromSessionInfo(SessionInfo, ConnectInfo)
3330 Если (!bSuccess || ConnectInfo.IsEmpty())
3332   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Invalid session info in search result to GetResolvedConnectString()"))
3335 Возвращает bSuccess
```

<a id="sym-553025"></a>

## FOnlineSessionEOS::GetSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3338 · function

```
FOnlineSessionSettings * FOnlineSessionEOS::GetSessionSettings(FName SessionName)
```

AST · строки 3338–3346

```
3340 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3341 Если (Session)
3343   Возвращает &Session->SessionSettings
3345 Возвращает nullptr
```

<a id="sym-553026"></a>

## FOnlineSessionEOS::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3348 · function

```
void FOnlineSessionEOS::RegisterLocalPlayers(FNamedOnlineSession * Session)
```

AST · строки 3348–3351

```
3349 Пустое тело функции.
```

<a id="sym-553027"></a>

## FOnlineSessionEOS::UpdateOrAddLobbyMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3353 · function

```
void FOnlineSessionEOS::UpdateOrAddLobbyMember(const FUniqueNetIdEOSLobbyRef & LobbyNetId,const FUniqueNetIdEOSRef & PlayerId)
```

AST · строки 3353–3407

```
3355 Если (FNamedOnlineSession* Session = GetNamedSessionFromLobbyId(*LobbyNetId))
3358   Объявляет — bool bWasLobbyMemberAdded = false;
3359   Если (!Session->SessionSettings.MemberSettings.Contains(PlayerId))
3361     Записывает в bWasLobbyMemberAdded значение AddOnlineSessionMember(Session->SessionName, PlayerId)
3364   Если (FSessionSettings* MemberSettings = Session->SessionSettings.MemberSettings.Find(PlayerId))
3366     Объявляет — const FTCHARToUTF8 Utf8LobbyId(*LobbyNetId->ToString());
3368     Объявляет — EOS_Lobby_CopyLobbyDetailsHandleOptions Options = {};
3369     Записывает в Options.ApiVersion значение 1
3370     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_COPYLOBBYDETAILSHANDLE_API_LATEST, 1)
3371     Записывает в Options.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
3372     Записывает в Options.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(GetDefaultLocalUserForLobby(*LobbyNetId))
3374     Объявляет — EOS_HLobbyDetails LobbyDetailsHandle;
3376     Объявляет — EOS_EResult Result = EOS_Lobby_CopyLobbyDetailsHandle(LobbyHandle, &Options, &LobbyDetailsHandle);
3377     Если (Result == EOS_EResult::EOS_Success)
3379       Объявляет — FLobbyDetailsEOS LobbyDetails(LobbyDetailsHandle);
3382       Вызывает CopyLobbyMemberAttributes(LobbyDetails, PlayerId->GetProductUserId(), *MemberSettings)
3384       Если (bWasLobbyMemberAdded)
3386         Вызывает TriggerOnSessionParticipantJoinedDelegates(Session->SessionName, *PlayerId)
3388       Иначе
3390         Вызывает TriggerOnSessionParticipantSettingsUpdatedDelegates(Session->SessionName, *PlayerId, Session->SessionSettings)
3393     Иначе
3395       Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateOrAddLobbyMember] EOS_LobbyDetails_CopyLobbyDetailsHandle not successful. Finished with EOS_EResult %s"), *LexToString(Result))
3398   Иначе
3400     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateOrAddLobbyMember] UniqueNetId %s not registered in the session's member settings."), *PlayerId->ToString())
3403 Иначе
3405   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateOrAddLobbyMember] Unable to retrieve session with LobbyId %s"), *LobbyNetId->ToString())
```

<a id="sym-553028"></a>

## FOnlineSessionEOS::AddOnlineSessionMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3409 · function

```
bool FOnlineSessionEOS::AddOnlineSessionMember(FName SessionName,const FUniqueNetIdRef & PlayerId)
```

AST · строки 3409–3443

```
3411 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3412 Если (Session)
3414   Если (!Session->SessionSettings.MemberSettings.Contains(PlayerId))
3417     Если (Session->NumOpenPublicConnections > 0)
3419       Операция — Session->NumOpenPublicConnections--
3421     Иначе
3421       Если (Session->NumOpenPrivateConnections > 0)
3423         Операция — Session->NumOpenPrivateConnections--
3425       Иначе
3427         Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::AddOnlineSessionMember] Could not add new member to session %s, no Public or Private connections open"), *SessionName.ToString())
3429         Возвращает false
3432     Вызывает Session->SessionSettings.MemberSettings.Add(PlayerId, FSessionSettings())
3434     Возвращает true
3437 Иначе
3439   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::AddOnlineSessionMember] Could not find session with name: %s"), *SessionName.ToString())
3442 Возвращает false
```

<a id="sym-553029"></a>

## FOnlineSessionEOS::RemoveOnlineSessionMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3445 · function

```
bool FOnlineSessionEOS::RemoveOnlineSessionMember(FName SessionName,const FUniqueNetIdRef & PlayerId)
```

AST · строки 3445–3470

```
3447 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3448 Если (Session)
3451   Если (Session->NumOpenPublicConnections < Session->SessionSettings.NumPublicConnections)
3453     Операция — Session->NumOpenPublicConnections++
3455   Иначе
3455     Если (Session->NumOpenPrivateConnections < Session->SessionSettings.NumPrivateConnections)
3457       Операция — Session->NumOpenPrivateConnections++
3460   Вызывает Session->SessionSettings.MemberSettings.Remove(PlayerId)
3462   Возвращает true
3464 Иначе
3466   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::RemoveOnlineSessionMember] Could not find session with name: %s"), *SessionName.ToString())
3469 Возвращает false
```

<a id="sym-553030"></a>

## FOnlineSessionEOS::RegisterPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3472 · function

```
bool FOnlineSessionEOS::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

AST · строки 3472–3477

```
3474 Объявляет — TArray< FUniqueNetIdRef > Players;
3475 Вызывает Players.Add(PlayerId.AsShared())
3476 Возвращает RegisterPlayers(SessionName, Players, bWasInvited)
```

<a id="sym-553031"></a>

## FOnlineSessionEOS::RegisterPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3481 · function

```
bool FOnlineSessionEOS::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited)
```

AST · строки 3481–3544

```
3483 Объявляет — bool bSuccess = false;
3484 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3485 Если (Session)
3487   Объявляет — TArray<EOS_ProductUserId> EOSIds;
3488   Записывает в bSuccess значение true
3489   Объявляет — bool bRegisterEOS = !Session->SessionSettings.bUseLobbiesIfAvailable;
3491   Цикл — for (int32 PlayerIdx=0; PlayerIdx<Players.Num(); PlayerIdx++)
3493     Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
3494     Объявляет — const FUniqueNetIdEOS& PlayerEOSId = FUniqueNetIdEOS::Cast(*PlayerId);
3496     Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
3497     Если (Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch) == INDEX_NONE)
3499       Вызывает Session->RegisteredPlayers.Add(PlayerId)
3500       Если (bRegisterEOS)
3502         Вызывает EOSIds.Add(PlayerEOSId.GetProductUserId())
3505       Вызывает AddOnlineSessionMember(SessionName, PlayerId)
3507     Иначе
3509       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("Player %s already registered in session %s"), *PlayerId->ToDebugString(), *SessionName.ToString())
3513   Если (bRegisterEOS && EOSIds.Num() > 0)
3515     Объявляет — EOS_Sessions_RegisterPlayersOptions Options = { };
3516     Записывает в Options.ApiVersion значение 3
3517     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_REGISTERPLAYERS_API_LATEST, 3)
3518     Записывает в Options.PlayersToRegister значение EOSIds.GetData()
3519     Записывает в Options.PlayersToRegisterCount значение EOSIds.Num()
3520     Объявляет — const FTCHARToUTF8 Utf8SessionName(*SessionName.ToString());
3521     Записывает в Options.SessionName значение Utf8SessionName.Get()
3523     Объявляет — FRegisterPlayersCallback* CallbackObj = new FRegisterPlayersCallback(FOnlineSessionEOSWeakPtr(AsShared()));
3524     Записывает в CallbackObj->CallbackLambda значение [this, SessionName, RegisteredPlayers = TArray<FUniqueNetIdRef>(Players)](const EOS_Sessions_RegisterPlayersCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NoChange; TriggerOnRegisterPlayersCompleteDelegates(SessionName, RegisteredPlayers, bWasSuccessful); }
3529     Вызывает EOS_Sessions_RegisterPlayers(EOSSubsystem->SessionsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3530     Возвращает true
3533 Иначе
3535   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to join for session (%s)"), *SessionName.ToString())
3538 Вызывает EOSSubsystem->ExecuteNextTick([this, SessionName, RegisteredPlayers = TArray<FUniqueNetIdRef>(Players), bSuccess]() { TriggerOnRegisterPlayersCompleteDelegates(SessionName, RegisteredPlayers, bSuccess); })
3543 Возвращает true
```

<a id="sym-553032"></a>

## FOnlineSessionEOS::RegisterPlayers::__anon821df3294302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3525 · function

```
FOnlineSessionEOS::RegisterPlayers::__anon821df3294302(const EOS_Sessions_RegisterPlayersCallbackInfo* Data)
```

Лямбда AST · строки 3525–3528

```
3524 Захват лямбды — [this, SessionName, RegisteredPlayers = TArray<FUniqueNetIdRef>(Players)]
3526 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NoChange;
3527 Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, RegisteredPlayers, bWasSuccessful)
```

<a id="sym-553033"></a>

## FOnlineSessionEOS::RegisterPlayers::__anon821df3294402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3539 · function

```
FOnlineSessionEOS::RegisterPlayers::__anon821df3294402()
```

Лямбда AST · строки 3539–3541

```
3538 Захват лямбды — [this, SessionName, RegisteredPlayers = TArray<FUniqueNetIdRef>(Players), bSuccess]
3540 Вызывает TriggerOnRegisterPlayersCompleteDelegates(SessionName, RegisteredPlayers, bSuccess)
```

<a id="sym-553034"></a>

## FOnlineSessionEOS::UnregisterPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3546 · function

```
bool FOnlineSessionEOS::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

AST · строки 3546–3551

```
3548 Объявляет — TArray< FUniqueNetIdRef > Players;
3549 Вызывает Players.Add(PlayerId.AsShared())
3550 Возвращает UnregisterPlayers(SessionName, Players)
```

<a id="sym-553035"></a>

## FOnlineSessionEOS::UnregisterPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3555 · function

```
bool FOnlineSessionEOS::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

AST · строки 3555–3618

```
3557 Объявляет — bool bSuccess = true;
3559 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3560 Если (Session)
3562   Объявляет — TArray<EOS_ProductUserId> EOSIds;
3563   Объявляет — bool bUnregisterEOS = !Session->SessionSettings.bUseLobbiesIfAvailable;
3564   Цикл — for (int32 PlayerIdx=0; PlayerIdx < Players.Num(); PlayerIdx++)
3566     Объявляет — const FUniqueNetIdRef& PlayerId = Players[PlayerIdx];
3567     Объявляет — const FUniqueNetIdEOS& PlayerEOSId = FUniqueNetIdEOS::Cast(*PlayerId);
3569     Объявляет — FUniqueNetIdMatcher PlayerMatch(*PlayerId);
3570     Объявляет — int32 RegistrantIndex = Session->RegisteredPlayers.IndexOfByPredicate(PlayerMatch);
3571     Если (RegistrantIndex != INDEX_NONE)
3573       Вызывает Session->RegisteredPlayers.RemoveAtSwap(RegistrantIndex)
3574       Если (bUnregisterEOS)
3576         Вызывает EOSIds.Add(PlayerEOSId.GetProductUserId())
3579       Вызывает RemoveOnlineSessionMember(SessionName, PlayerId)
3581     Иначе
3583       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Player %s is not a registered player of session (%s)"), *PlayerId->ToDebugString(), *SessionName.ToString())
3586   Если (bUnregisterEOS && EOSIds.Num() > 0)
3588     Объявляет — EOS_Sessions_UnregisterPlayersOptions Options = { };
3589     Записывает в Options.ApiVersion значение 2
3590     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONS_UNREGISTERPLAYERS_API_LATEST, 2)
3591     Записывает в Options.PlayersToUnregister значение EOSIds.GetData()
3592     Записывает в Options.PlayersToUnregisterCount значение EOSIds.Num()
3593     Объявляет — const FTCHARToUTF8 Utf8SessionName(*SessionName.ToString());
3594     Записывает в Options.SessionName значение Utf8SessionName.Get()
3596     Объявляет — FUnregisterPlayersCallback* CallbackObj = new FUnregisterPlayersCallback(FOnlineSessionEOSWeakPtr(AsShared()));
3597     Записывает в CallbackObj->CallbackLambda значение [this, SessionName, UnregisteredPlayers = TArray<FUniqueNetIdRef>(Players)](const EOS_Sessions_UnregisterPlayersCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NoChange; TriggerOnUnregisterPlayersCompleteDelegates(SessionName, UnregisteredPlayers, bWasSuccessful); }
3602     Вызывает EOS_Sessions_UnregisterPlayers(EOSSubsystem->SessionsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3603     Возвращает true
3606 Иначе
3608   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("No game present to leave for session (%s)"), *SessionName.ToString())
3609   Записывает в bSuccess значение false
3612 Вызывает EOSSubsystem->ExecuteNextTick([this, SessionName, Players, bSuccess]() { TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess); })
3617 Возвращает true
```

<a id="sym-553036"></a>

## FOnlineSessionEOS::UnregisterPlayers::__anon821df3294502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3598 · function

```
FOnlineSessionEOS::UnregisterPlayers::__anon821df3294502(const EOS_Sessions_UnregisterPlayersCallbackInfo* Data)
```

Лямбда AST · строки 3598–3601

```
3597 Захват лямбды — [this, SessionName, UnregisteredPlayers = TArray<FUniqueNetIdRef>(Players)]
3599 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NoChange;
3600 Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, UnregisteredPlayers, bWasSuccessful)
```

<a id="sym-553037"></a>

## FOnlineSessionEOS::UnregisterPlayers::__anon821df3294602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3613 · function

```
FOnlineSessionEOS::UnregisterPlayers::__anon821df3294602()
```

Лямбда AST · строки 3613–3615

```
3612 Захват лямбды — [this, SessionName, Players, bSuccess]
3614 Вызывает TriggerOnUnregisterPlayersCompleteDelegates(SessionName, Players, bSuccess)
```

<a id="sym-553038"></a>

## FOnlineSessionEOS::Tick

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3620 · function

```
void FOnlineSessionEOS::Tick(float DeltaTime)
```

AST · строки 3620–3624

```
3622 Вызывает SCOPE_CYCLE_COUNTER(STAT_Session_Interface)
3623 Вызывает TickLanTasks(DeltaTime)
```

<a id="sym-553039"></a>

## FOnlineSessionEOS::TickLanTasks

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3626 · function

```
void FOnlineSessionEOS::TickLanTasks(float DeltaTime)
```

AST · строки 3626–3633

```
3628 Если (LANSession.IsValid() && LANSession->GetBeaconState() > ELanBeaconState::NotUsingLanBeacon)
3631   Вызывает LANSession->Tick(DeltaTime)
```

<a id="sym-553040"></a>

## FOnlineSessionEOS::AppendSessionToPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3635 · function

```
void FOnlineSessionEOS::AppendSessionToPacket(FNboSerializeToBufferEOS & Packet,FOnlineSession * Session)
```

AST · строки 3635–3651

```
3638 Операция — ((FNboSerializeToBuffer&)Packet) << Session->OwningUserId->ToString() << Session->OwningUserName << Session->NumOpenPrivateConnections << Session->NumOpenPublicConnections
3644 Вызывает SetPortFromNetDriver(*EOSSubsystem, Session->SessionInfo)
3647 Операция — Packet << *StaticCastSharedPtr<FOnlineSessionInfoEOS>(Session->SessionInfo)
3650 Вызывает AppendSessionSettingsToPacket(Packet, &Session->SessionSettings)
```

<a id="sym-553041"></a>

## FOnlineSessionEOS::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3653 · function

```
void FOnlineSessionEOS::AppendSessionSettingsToPacket(FNboSerializeToBufferEOS & Packet,FOnlineSessionSettings * SessionSettings)
```

AST · строки 3653–3699

```
3655 Ветка препроцессора — #if DEBUG_LAN_BEACON
3656   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Sending session settings to client"))
3660 Операция — ((FNboSerializeToBuffer&)Packet) << SessionSettings->NumPublicConnections << SessionSettings->NumPrivateConnections << (uint8)SessionSettings->bShouldAdvertise << (uint8)SessionSettings->bIsLANMatch << (uint8)SessionSettings->bIsDedicated << (uint8)SessionSettings->bUsesStats << (uint8)SessionSettings->bAllowJoinInProgress << (uint8)SessionSettings->bAllowInvites << (uint8)SessionSettings->bUsesPresence << (uint8)SessionSettings->bAllowJoinViaPresence << (uint8)SessionSettings->bAllowJoinViaPresenceFriendsOnly << (uint8)SessionSettings->bAntiCheatProtected << SessionSettings->BuildUniqueId
3675 Объявляет — int32 NumAdvertisedProperties = 0;
3676 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
3678   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
3679   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
3681     Операция — NumAdvertisedProperties++
3686 Операция — ((FNboSerializeToBuffer&)Packet) << (int32)NumAdvertisedProperties
3687 Цикл — for (FSessionSettings::TConstIterator It(SessionSettings->Settings); It; ++It)
3689   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
3690   Если (Setting.AdvertisementType >= EOnlineDataAdvertisementType::ViaOnlineService)
3692     Операция — ((FNboSerializeToBuffer&)Packet) << It.Key()
3693     Операция — Packet << Setting
3694     Ветка препроцессора — #if DEBUG_LAN_BEACON
3695       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting.ToString())
```

<a id="sym-553042"></a>

## FOnlineSessionEOS::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3701 · function

```
void FOnlineSessionEOS::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

AST · строки 3701–3734

```
3704 Объявляет — FScopeLock ScopeLock(&SessionLock);
3705 Цикл — for (int32 SessionIndex = 0; SessionIndex < Sessions.Num(); SessionIndex++)
3707   Объявляет — FNamedOnlineSession* Session = &Sessions[SessionIndex];
3710   Если (Session != nullptr)
3712     Объявляет — const FOnlineSessionSettings& Settings = Session->SessionSettings;
3714     Объявляет — const bool bIsMatchInProgress = Session->SessionState == EOnlineSessionState::InProgress;
3716     Объявляет — const bool bIsMatchJoinable = Settings.bIsLANMatch && (!bIsMatchInProgress || Settings.bAllowJoinInProgress) && Settings.NumPublicConnections > 0;
3720     Если (bIsMatchJoinable)
3722       Объявляет — FNboSerializeToBufferEOS Packet(LAN_BEACON_MAX_PACKET_SIZE);
3724       Вызывает LANSession->CreateHostResponsePacket(Packet, ClientNonce)
3727       Вызывает AppendSessionToPacket(Packet, Session)
3730       Вызывает LANSession->BroadcastPacket(Packet, Packet.GetByteCount())
```

<a id="sym-553043"></a>

## FOnlineSessionEOS::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3736 · function

```
void FOnlineSessionEOS::ReadSessionFromPacket(FNboSerializeFromBufferEOS & Packet,FOnlineSession * Session)
```

AST · строки 3736–3759

```
3738 Ветка препроцессора — #if DEBUG_LAN_BEACON
3739   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading session information from server"))
3743 Объявляет — FString OwningUserIdStr;
3744 Операция — Packet >> OwningUserIdStr >> Session->OwningUserName >> Session->NumOpenPrivateConnections >> Session->NumOpenPublicConnections
3749 Записывает в Session->OwningUserId значение FUniqueNetIdEOSRegistry::FindOrAdd(OwningUserIdStr)
3752 Объявляет — FOnlineSessionInfoEOS* EOSSessionInfo = new FOnlineSessionInfoEOS();
3753 Записывает в EOSSessionInfo->HostAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr()
3754 Операция — Packet >> *EOSSessionInfo
3755 Записывает в Session->SessionInfo значение MakeShareable(EOSSessionInfo)
3758 Вызывает ReadSettingsFromPacket(Packet, Session->SessionSettings)
```

<a id="sym-553044"></a>

## FOnlineSessionEOS::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3761 · function

```
void FOnlineSessionEOS::ReadSettingsFromPacket(FNboSerializeFromBufferEOS & Packet,FOnlineSessionSettings & SessionSettings)
```

AST · строки 3761–3828

```
3763 Ветка препроцессора — #if DEBUG_LAN_BEACON
3764   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Reading game settings from server"))
3768 Вызывает SessionSettings.Settings.Empty()
3771 Операция — Packet >> SessionSettings.NumPublicConnections >> SessionSettings.NumPrivateConnections
3773 Объявляет — uint8 Read = 0;
3775 Операция — Packet >> Read
3776 Записывает в SessionSettings.bShouldAdvertise значение !!Read
3777 Операция — Packet >> Read
3778 Записывает в SessionSettings.bIsLANMatch значение !!Read
3779 Операция — Packet >> Read
3780 Записывает в SessionSettings.bIsDedicated значение !!Read
3781 Операция — Packet >> Read
3782 Записывает в SessionSettings.bUsesStats значение !!Read
3783 Операция — Packet >> Read
3784 Записывает в SessionSettings.bAllowJoinInProgress значение !!Read
3785 Операция — Packet >> Read
3786 Записывает в SessionSettings.bAllowInvites значение !!Read
3787 Операция — Packet >> Read
3788 Записывает в SessionSettings.bUsesPresence значение !!Read
3789 Операция — Packet >> Read
3790 Записывает в SessionSettings.bAllowJoinViaPresence значение !!Read
3791 Операция — Packet >> Read
3792 Записывает в SessionSettings.bAllowJoinViaPresenceFriendsOnly значение !!Read
3793 Операция — Packet >> Read
3794 Записывает в SessionSettings.bAntiCheatProtected значение !!Read
3797 Операция — Packet >> SessionSettings.BuildUniqueId
3800 Объявляет — int32 NumAdvertisedProperties = 0;
3802 Операция — Packet >> NumAdvertisedProperties
3803 Если (Packet.HasOverflow() == false)
3805   Объявляет — FName Key;
3807   Цикл — for (int32 Index = 0; Index < NumAdvertisedProperties && Packet.HasOverflow() == false; Index++)
3811     Объявляет — FOnlineSessionSetting Setting;
3812     Операция — Packet >> Key
3813     Операция — Packet >> Setting
3814     Вызывает SessionSettings.Set(Key, Setting)
3816     Ветка препроцессора — #if DEBUG_LAN_BEACON
3817       Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("%s"), *Setting->ToString())
3823 Если (Packet.HasOverflow())
3825   Вызывает SessionSettings.Settings.Empty()
3826   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Packet overflow detected in ReadGameSettingsFromPacket()"))
```

<a id="sym-553045"></a>

## FOnlineSessionEOS::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3830 · function

```
void FOnlineSessionEOS::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

AST · строки 3830–3854

```
3833 Объявляет — FOnlineSessionSettings NewServer;
3834 Если (CurrentSessionSearch.IsValid())
3837   Объявляет — FOnlineSessionSearchResult* NewResult = new (CurrentSessionSearch->SearchResults) FOnlineSessionSearchResult();
3839   Записывает в NewResult->PingInMs значение static_cast<int32>((FPlatformTime::Seconds() - SessionSearchStartInSeconds) * 1000)
3841   Объявляет — FOnlineSession* NewSession = &NewResult->Session;
3844   Объявляет — FNboSerializeFromBufferEOS Packet(PacketData, PacketLength);
3846   Вызывает ReadSessionFromPacket(Packet, NewSession)
3850 Иначе
3852   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to create new online game settings object"))
```

<a id="sym-553046"></a>

## FOnlineSessionEOS::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3856 · function

```
void FOnlineSessionEOS::OnLANSearchTimeout()
```

AST · строки 3856–3909

```
3859 Объявляет — bool bWasHosting = false;
3862 Объявляет — FScopeLock ScopeLock(&SessionLock);
3863 Цикл — for (int32 SessionIdx = 0; SessionIdx < Sessions.Num(); SessionIdx++)
3865   Объявляет — FNamedOnlineSession& Session = Sessions[SessionIdx];
3866   Если (Session.SessionSettings.bShouldAdvertise && Session.SessionSettings.bIsLANMatch && EOSSubsystem->IsServer())
3870     Записывает в bWasHosting значение true
3871     Выходит из ближайшего цикла или switch — break;
3876 Если (bWasHosting)
3878   Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateRaw(this, &FOnlineSessionEOS::OnValidQueryPacketReceived);
3880   Если (LANSession->Host(QueryPacketDelegate))
3882     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("Failed to restart hosted LAN session after search completion"))
3885 Иначе
3888   Вызывает LANSession->StopLANSession()
3891 Если (CurrentSessionSearch.IsValid())
3893   Если (CurrentSessionSearch->SearchResults.Num() > 0)
3896     Вызывает CurrentSessionSearch->SortSearchResults()
3899   Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Done
3901   Записывает в CurrentSessionSearch значение nullptr
3905 Вызывает EOSSubsystem->ExecuteNextTick([this]() { TriggerOnFindSessionsCompleteDelegates(true); })
```

<a id="sym-553047"></a>

## FOnlineSessionEOS::OnLANSearchTimeout::__anon821df3294702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3906 · function

```
FOnlineSessionEOS::OnLANSearchTimeout::__anon821df3294702()
```

Лямбда AST · строки 3906–3908

```
3905 Захват лямбды — [this]
3907 Вызывает TriggerOnFindSessionsCompleteDelegates(true)
```

<a id="sym-553048"></a>

## FOnlineSessionEOS::GetNumSessions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3911 · function

```
int32 FOnlineSessionEOS::GetNumSessions()
```

AST · строки 3911–3915

```
3913 Объявляет — FScopeLock ScopeLock(&SessionLock);
3914 Возвращает Sessions.Num()
```

<a id="sym-553049"></a>

## FOnlineSessionEOS::DumpSessionState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3917 · function

```
void FOnlineSessionEOS::DumpSessionState()
```

AST · строки 3917–3925

```
3919 Объявляет — FScopeLock ScopeLock(&SessionLock);
3921 Цикл — for (int32 SessionIdx=0; SessionIdx < Sessions.Num(); SessionIdx++)
3923   Вызывает DumpNamedSession(&Sessions[SessionIdx])
```

<a id="sym-553050"></a>

## FOnlineSessionEOS::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3927 · function

```
void FOnlineSessionEOS::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, EOnJoinSessionCompleteResult::Success. Сам вызов записан как отдельная инструкция.

AST · строки 3927–3930

```
3929 Вызывает Delegate.ExecuteIfBound(PlayerId, EOnJoinSessionCompleteResult::Success)
```

<a id="sym-553051"></a>

## FOnlineSessionEOS::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3932 · function

```
void FOnlineSessionEOS::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Передаёт управление Delegate.ExecuteIfBound с аргументами PlayerId, true. Сам вызов записан как отдельная инструкция.

AST · строки 3932–3935

```
3934 Вызывает Delegate.ExecuteIfBound(PlayerId, true)
```

<a id="sym-553052"></a>

## FOnlineSessionEOS::RemovePlayerFromSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3937 · function

```
void FOnlineSessionEOS::RemovePlayerFromSession(int32 LocalUserNum,FName SessionName,const FUniqueNetId & TargetPlayerId)
```

AST · строки 3937–3971

```
3939 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
3940 Если (Session)
3942   Объявляет — const FUniqueNetIdEOS& TargetPlayerEOSId = FUniqueNetIdEOS::Cast(TargetPlayerId);
3944   Объявляет — EOS_Lobby_KickMemberOptions KickMemberOptions = {};
3945   Записывает в KickMemberOptions.ApiVersion значение 1
3946   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_KICKMEMBER_API_LATEST, 1)
3947   Объявляет — const FTCHARToUTF8 Utf8LobbyId(*Session->SessionInfo->GetSessionId().ToString());
3948   Записывает в KickMemberOptions.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
3949   Записывает в KickMemberOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(LocalUserNum)
3950   Записывает в KickMemberOptions.TargetUserId значение TargetPlayerEOSId.GetProductUserId()
3952   Объявляет — FLobbyRemovePlayerCallback* CallbackObj = new FLobbyRemovePlayerCallback(FOnlineSessionEOSWeakPtr(AsShared()));
3953   Записывает в CallbackObj->CallbackLambda значение [this](const EOS_Lobby_KickMemberCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::RemovePlayerFromSession] KickMember finished successfully for lobby %s."), UTF8_TO_TCHAR(Data->LobbyId)); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::RemovePlayerFromSession] KickMember not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); } }
3965   Вызывает EOS_Lobby_KickMember(LobbyHandle, &KickMemberOptions, CallbackObj, CallbackObj->GetCallbackPtr())
3967 Иначе
3969   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::RemovePlayerFromSession] Unable to retrieve session named %s"), *SessionName.ToString())
```

<a id="sym-553053"></a>

## FOnlineSessionEOS::RemovePlayerFromSession::__anon821df3294802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3954 · function

```
FOnlineSessionEOS::RemovePlayerFromSession::__anon821df3294802(const EOS_Lobby_KickMemberCallbackInfo* Data)
```

Лямбда AST · строки 3954–3963

```
3953 Захват лямбды — [this]
3955 Если (Data->ResultCode == EOS_EResult::EOS_Success)
3957   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::RemovePlayerFromSession] KickMember finished successfully for lobby %s."), UTF8_TO_TCHAR(Data->LobbyId))
3959 Иначе
3961   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::RemovePlayerFromSession] KickMember not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
```

<a id="sym-553054"></a>

## FOnlineSessionEOS::SetPortFromNetDriver

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3973 · function

```
void FOnlineSessionEOS::SetPortFromNetDriver(const FOnlineSubsystemEOS & Subsystem,const TSharedPtr<FOnlineSessionInfo> & SessionInfo)
```

AST · строки 3973–3986

```
3975 Объявляет — auto NetDriverPort = GetPortFromNetDriver(Subsystem.GetInstanceName());
3976 Объявляет — auto SessionInfoEOS = StaticCastSharedPtr<FOnlineSessionInfoEOS>(SessionInfo);
3977 Если (SessionInfoEOS.IsValid() && SessionInfoEOS->HostAddr.IsValid())
3979   Объявляет — FString AddrString = SessionInfoEOS->HostAddr->ToString(false);
3981   Если (!AddrString.StartsWith(EOS_CONNECTION_URL_PREFIX, ESearchCase::IgnoreCase))
3983     Вызывает SessionInfoEOS->HostAddr->SetPort(NetDriverPort)
```

<a id="sym-553055"></a>

## FOnlineSessionEOS::IsHost

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3988 · function

```
bool FOnlineSessionEOS::IsHost(const FNamedOnlineSession & Session) const
```

AST · строки 3988–3997

```
3990 Если (EOSSubsystem->IsDedicated())
3992   Возвращает true
3995 Объявляет — FUniqueNetIdPtr UserId = EOSSubsystem->UserManager->GetUniquePlayerId(Session.HostingPlayerNum);
3996 Возвращает (UserId.IsValid() && (*UserId == *Session.OwningUserId))
```

<a id="sym-553056"></a>

## FOnlineSessionEOS::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 3999 · function

```
FUniqueNetIdPtr FOnlineSessionEOS::CreateSessionIdFromString(const FString & SessionIdStr)
```

Возвращает результат FUniqueNetIdEOSSession::Create с аргументами SessionIdStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3999–4002

```
4001 Возвращает FUniqueNetIdEOSSession::Create(SessionIdStr)
```

<a id="sym-553057"></a>

## FOnlineSessionEOS::GetVoiceChatRoomName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4004 · function

```
FString FOnlineSessionEOS::GetVoiceChatRoomName(int32 LocalUserNum,const FName & SessionName)
```

AST · строки 4004–4037

```
4006 Объявляет — FString RTCRoomNameStr;
4008 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
4009 Если (Session == nullptr)
4011   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::GetRTCRoomNameFromLobbyId] Unable to find session with name %s"), *SessionName.ToString())
4012   Возвращает RTCRoomNameStr
4015 Объявляет — const FUniqueNetIdEOSLobby& LobbyId = FUniqueNetIdEOSLobby::Cast(Session->SessionInfo->GetSessionId());
4016 Объявляет — const auto LobbyIdUTF8 = StringCast<UTF8CHAR>(*LobbyId.ToString());
4018 Объявляет — EOS_Lobby_GetRTCRoomNameOptions GetRTCRoomNameOptions = {};
4019 Записывает в GetRTCRoomNameOptions.ApiVersion значение 1
4020 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_GETRTCROOMNAME_API_LATEST, 1)
4021 Записывает в GetRTCRoomNameOptions.LobbyId значение (const char*)LobbyIdUTF8.Get()
4022 Записывает в GetRTCRoomNameOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(LocalUserNum)
4024 Объявляет — char RTCRoomNameUTF8[256];
4025 Объявляет — uint32_t RTCRoomNameUTF8Length = UE_ARRAY_COUNT(RTCRoomNameUTF8);
4026 Объявляет — const EOS_EResult Result = EOS_Lobby_GetRTCRoomName(LobbyHandle, &GetRTCRoomNameOptions, RTCRoomNameUTF8, &RTCRoomNameUTF8Length);
4027 Если (Result == EOS_EResult::EOS_Success)
4029   Записывает в RTCRoomNameStr значение UTF8_TO_TCHAR(RTCRoomNameUTF8)
4031 Иначе
4033   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::GetRTCRoomNameFromLobbyId] EOS_Lobby_GetRTCRoomName not successful. Finished with EOS_EResult %s"), *LexToString(Result))
4036 Возвращает RTCRoomNameStr
```

<a id="sym-553058"></a>

## FOnlineSessionEOS::GetLobbyPermissionLevelFromSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4039 · function

```
EOS_ELobbyPermissionLevel FOnlineSessionEOS::GetLobbyPermissionLevelFromSessionSettings(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 4039–4057

```
4041 Объявляет — EOS_ELobbyPermissionLevel Result;
4043 Если (SessionSettings.NumPublicConnections > 0)
4045   Записывает в Result значение EOS_ELobbyPermissionLevel::EOS_LPL_PUBLICADVERTISED
4047 Иначе
4047   Если (SessionSettings.bAllowJoinViaPresence)
4049     Записывает в Result значение EOS_ELobbyPermissionLevel::EOS_LPL_JOINVIAPRESENCE
4051   Иначе
4053     Записывает в Result значение EOS_ELobbyPermissionLevel::EOS_LPL_INVITEONLY
4056 Возвращает Result
```

<a id="sym-553059"></a>

## FOnlineSessionEOS::GetLobbyMaxMembersFromSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4059 · function

```
uint32_t FOnlineSessionEOS::GetLobbyMaxMembersFromSessionSettings(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 4059–4062

```
4061 Возвращает SessionSettings.NumPrivateConnections + SessionSettings.NumPublicConnections
```

<a id="sym-553060"></a>

## FOnlineSessionEOS::GetBucketId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4064 · function

```
FString FOnlineSessionEOS::GetBucketId(const FOnlineSessionSettings & SessionSettings)
```

AST · строки 4064–4083

```
4067 Объявляет — FString BucketIdStr;
4069 Если (const FOnlineSessionSetting* BucketIdSetting = SessionSettings.Settings.Find(OSSEOS_BUCKET_ID_ATTRIBUTE_KEY))
4071   Вызывает BucketIdSetting->Data.GetValue(BucketIdStr)
4073 Иначе
4075   Объявляет — const int32 BuildUniqueId = GetBuildUniqueId();
4077   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::GetBucketId] 'OSSEOS_BUCKET_ID_ATTRIBUTE_KEY' (FString) Custom Setting needed to create EOS sessions not found. Setting \"%d\" as default."), BuildUniqueId)
4079   Записывает в BucketIdStr значение FString::FromInt(BuildUniqueId)
4082 Возвращает BucketIdStr
```

<a id="sym-553061"></a>

## FOnlineSessionEOS::GetBucketId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4085 · function

```
FString FOnlineSessionEOS::GetBucketId(const FOnlineSessionSearch & SessionSearch)
```

AST · строки 4085–4104

```
4088 Объявляет — FString BucketIdStr;
4090 Если (const FOnlineSessionSearchParam* BucketIdSetting = SessionSearch.QuerySettings.SearchParams.Find(OSSEOS_BUCKET_ID_ATTRIBUTE_KEY))
4092   Вызывает BucketIdSetting->Data.GetValue(BucketIdStr)
4094 Иначе
4096   Объявляет — const int32 BuildUniqueId = GetBuildUniqueId();
4098   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::GetBucketId] 'OSSEOS_BUCKET_ID_ATTRIBUTE_KEY' (FString) Custom Setting used to find EOS sessions not found. Setting \"%d\" as default."), BuildUniqueId)
4100   Записывает в BucketIdStr значение FString::FromInt(BuildUniqueId)
4103 Возвращает BucketIdStr
```

<a id="sym-553062"></a>

## FOnlineSessionEOS::CreateLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4106 · function

```
uint32 FOnlineSessionEOS::CreateLobbySession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

AST с фрагментами · строки 4106–4210

```
4108 Вызывает check(Session != nullptr)
4110 Записывает в Session->SessionState значение EOnlineSessionState::Creating
4111 Записывает в Session->bHosting значение true
4113 Объявляет — const EOS_ProductUserId LocalProductUserId = EOSSubsystem->UserManager->GetLocalProductUserId(HostingPlayerNum);
4114 Объявляет — const FUniqueNetIdPtr LocalUserNetId = EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(HostingPlayerNum);
4115 Объявляет — bool bUseHostMigration = true;
4116 Вызывает Session->SessionSettings.Get(SETTING_HOST_MIGRATION, bUseHostMigration)
4118 Если (!Session->SessionSettings.bUsesPresence && (Session->SessionSettings.bAllowJoinViaPresence || Session->SessionSettings.bAllowJoinViaPresenceFriendsOnly))
4120   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("FOnlineSessionSettings::bUsesPresence is set to false, bAllowJoinViaPresence and bAllowJoinViaPresenceFriendsOnly will be automatically set to false as well"))
4122   Записывает в Session->SessionSettings.bAllowJoinViaPresence значение false
4123   Записывает в Session->SessionSettings.bAllowJoinViaPresenceFriendsOnly значение false
4126 Объявляет — EOS_Lobby_CreateLobbyOptions CreateLobbyOptions = { 0 };
4127 Записывает в CreateLobbyOptions.ApiVersion значение 10
4128 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_CREATELOBBY_API_LATEST, 10)
4129 Записывает в CreateLobbyOptions.LocalUserId значение LocalProductUserId
4130 Записывает в CreateLobbyOptions.MaxLobbyMembers значение GetLobbyMaxMembersFromSessionSettings(Session->SessionSettings)
4131 Записывает в CreateLobbyOptions.PermissionLevel значение GetLobbyPermissionLevelFromSessionSettings(Session->SessionSettings)
4132 Записывает в CreateLobbyOptions.bPresenceEnabled значение Session->SessionSettings.bUsesPresence
4133 Записывает в CreateLobbyOptions.bAllowInvites значение Session->SessionSettings.bAllowInvites
4134 Объявляет — const auto BucketIdUtf8 = StringCast<UTF8CHAR>(*GetBucketId(Session->SessionSettings));
4135 Записывает в CreateLobbyOptions.BucketId значение (const char*)BucketIdUtf8.Get()
4136 Записывает в CreateLobbyOptions.bDisableHostMigration значение !bUseHostMigration
4137 Ветка препроцессора — #if WITH_EOS_RTC
4138   Записывает в CreateLobbyOptions.bEnableRTCRoom значение Session->SessionSettings.bUseLobbiesVoiceChatIfAvailable
4140 Объявляет — const FTCHARToUTF8 Utf8SessionIdOverride(*Session->SessionSettings.SessionIdOverride);
4141 Если (Session->SessionSettings.SessionIdOverride.Len() >= EOS_LOBBY_MIN_LOBBYIDOVERRIDE_LENGTH && Session->SessionSettings.SessionIdOverride.Len() <= EOS_LOBBY_MAX_LOBBYIDOVERRIDE_LENGTH)
4143   Записывает в CreateLobbyOptions.LobbyId значение Utf8SessionIdOverride.Get()
4145 Иначе
4145   Если (!Session->SessionSettings.SessionIdOverride.IsEmpty())
4147     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::CreateLobbySession] Session setting SessionIdOverride is of invalid length [%d]. Valid length range is between %d and %d."), Session->SessionSettings.SessionIdOverride.Len(), EOS_LOBBY_MIN_LOBBYIDOVERRIDE_LENGTH, EOS_LOBBY_MAX_LOBBYIDOVERRIDE_LENGTH)
4150 Записывает в CreateLobbyOptions.bEnableJoinById значение false
4151 Записывает в CreateLobbyOptions.bRejoinAfterKickRequiresInvite значение false
4152 Записывает в CreateLobbyOptions.bCrossplayOptOut значение false
4153 Записывает в CreateLobbyOptions.RTCRoomJoinActionType значение EOS_ELobbyRTCRoomJoinActionType::EOS_LRRJAT_AutomaticJoin
4158 Объявляет — FName SessionName = Session->SessionName;
4159 Объявляет — FLobbyCreatedCallback* CallbackObj = new FLobbyCreatedCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4160 Записывает в LobbyCreatedCallback значение CallbackObj
4161 Записывает в CallbackObj->CallbackLambda значение [this, HostingPlayerNum, SessionName, LocalProductUserId, LocalUserNetId](const EOS_Lobby_CreateLobbyCallbackInfo* Data) { FNamedOnlineSession* Session = GetNamedSession(SessionName); if (Session) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::CreateLobbySession] CreateLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId)); // Add the lobby owner to the member settings AddOnlineSessionMember(SessionName, LocalUserNetId.ToSharedRef()); Session->SessionState = EOnlineSessionState::Pending; TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = MakeShared<FOnlineSessionInfoEOS>(FOnlineSessionInfoEOS::Create(FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(Data->LobbyId)))); const FName NetDriverName = GetDefault<UNetDriverEOS>()->NetDriverName; SessionInfo->HostAddr = MakeShared<FInternetAddrEOS>(LocalProductUserId); Session->SessionInfo = SessionInfo; #if WITH_EOSVOICECHAT if (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*LocalUserNetId))) { VoiceChatUser->AddLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId)); } #endif // WITH_EOSVOICECHAT BeginSessionAnalytics(Session); UpdateLobbySession(Session, FOnUpdateSessionCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete, HostingPlayerNum)); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::CreateLobbySession] CreateLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); Session->SessionState = EOnlineSessionState::NoSession; RemoveNamedSession(SessionName); TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful); } } }
4207 Вызывает EOS_Lobby_CreateLobby(LobbyHandle, &CreateLobbyOptions, CallbackObj, CallbackObj->GetCallbackPtr())
4209 Возвращает ONLINE_IO_PENDING
```

<a id="sym-553063"></a>

## FOnlineSessionEOS::CreateLobbySession::__anon821df3294902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4162 · function

```
FOnlineSessionEOS::CreateLobbySession::__anon821df3294902(const EOS_Lobby_CreateLobbyCallbackInfo* Data)
```

Лямбда AST · строки 4162–4205

```
4161 Захват лямбды — [this, HostingPlayerNum, SessionName, LocalProductUserId, LocalUserNetId]
4163 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
4164 Если (Session)
4166   Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
4167   Если (bWasSuccessful)
4169     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::CreateLobbySession] CreateLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId))
4172     Вызывает AddOnlineSessionMember(SessionName, LocalUserNetId.ToSharedRef())
4174     Записывает в Session->SessionState значение EOnlineSessionState::Pending
4176     Объявляет — TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = MakeShared<FOnlineSessionInfoEOS>(FOnlineSessionInfoEOS::Create(FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(Data->LobbyId))));
4178     Объявляет — const FName NetDriverName = GetDefault<UNetDriverEOS>()->NetDriverName;
4179     Записывает в SessionInfo->HostAddr значение MakeShared<FInternetAddrEOS>(LocalProductUserId)
4181     Записывает в Session->SessionInfo значение SessionInfo
4183     Ветка препроцессора — #if WITH_EOSVOICECHAT
4184       Если (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*LocalUserNetId)))
4186         Вызывает VoiceChatUser->AddLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId))
4190     Вызывает BeginSessionAnalytics(Session)
4192     Вызывает UpdateLobbySession(Session, FOnUpdateSessionCompleteDelegate::CreateThreadSafeSP(this, &FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete, HostingPlayerNum))
4194   Иначе
4196     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::CreateLobbySession] CreateLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4198     Записывает в Session->SessionState значение EOnlineSessionState::NoSession
4200     Вызывает RemoveNamedSession(SessionName)
4202     Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-553064"></a>

## FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4212 · function

```
void FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete(FName SessionName,bool bWasSuccessful,int32 HostingPlayerNum)
```

AST · строки 4212–4228

```
4214 Если (!bWasSuccessful)
4216   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[OnCreateLobbySessionUpdateComplete] UpdateLobby not successful. Created session [%s] will be destroyed."), *SessionName.ToString())
4218   Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
4219   Если (Session)
4221     Вызывает DestroyLobbySessionOnCreationUpdateError(HostingPlayerNum, Session)
4224 Иначе
4226   Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, bWasSuccessful)
```

<a id="sym-553065"></a>

## FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4230 · function

```
void FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError(int32 LocalUserNum,FNamedOnlineSession * Session)
```

AST · строки 4230–4286

```
4232 Вызывает check(Session != nullptr)
4233 Вызывает check(Session->SessionInfo.IsValid())
4235 Объявляет — FOnlineSessionInfoEOS* SessionInfo = (FOnlineSessionInfoEOS*)(Session->SessionInfo.Get());
4236 Вызывает check(Session->SessionSettings.bUseLobbiesIfAvailable)
4238 Объявляет — EOS_Lobby_DestroyLobbyOptions DestroyOptions = { 0 };
4239 Записывает в DestroyOptions.ApiVersion значение 1
4240 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_DESTROYLOBBY_API_LATEST, 1)
4241 Объявляет — const FTCHARToUTF8 Utf8LobbyId(*SessionInfo->GetSessionId().ToString());
4242 Записывает в DestroyOptions.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
4243 Записывает в DestroyOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(LocalUserNum)
4245 Объявляет — FName SessionName = Session->SessionName;
4246 Объявляет — FLobbyDestroyedCallback* DestroyCallbackObj = new FLobbyDestroyedCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4247 Записывает в LobbyLeftCallback значение DestroyCallbackObj
4248 Записывает в DestroyCallbackObj->CallbackLambda значение [this, LocalUserNum, SessionName](const EOS_Lobby_DestroyLobbyCallbackInfo* Data) { FNamedOnlineSession* LobbySession = GetNamedSession(SessionName); if (LobbySession) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError] DestroyLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId)); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError] DestroyLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); } #if WITH_EOSVOICECHAT if (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(LocalUserNum)))) { VoiceChatUser->RemoveLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId)); } #endif // WITH_EOSVOICECHAT EndSessionAnalytics(); LobbySession->SessionState = EOnlineSessionState::NoSession; RemoveNamedSession(SessionName); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] Unable to find session %s"), *SessionName.ToString()); } // Whether Lobby destruction is successful or not, creation will always be failed at this point TriggerOnCreateSessionCompleteDelegates(SessionName, false); }
4285 Вызывает EOS_Lobby_DestroyLobby(LobbyHandle, &DestroyOptions, DestroyCallbackObj, DestroyCallbackObj->GetCallbackPtr())
```

<a id="sym-553066"></a>

## FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError::__anon821df3294a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4249 · function

```
FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError::__anon821df3294a02(const EOS_Lobby_DestroyLobbyCallbackInfo* Data)
```

Лямбда AST · строки 4249–4283

```
4248 Захват лямбды — [this, LocalUserNum, SessionName]
4250 Объявляет — FNamedOnlineSession* LobbySession = GetNamedSession(SessionName);
4251 Если (LobbySession)
4253   Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
4254   Если (bWasSuccessful)
4256     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError] DestroyLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId))
4258   Иначе
4260     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError] DestroyLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4263   Ветка препроцессора — #if WITH_EOSVOICECHAT
4264     Если (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(LocalUserNum))))
4266       Вызывает VoiceChatUser->RemoveLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId))
4270   Вызывает EndSessionAnalytics()
4272   Записывает в LobbySession->SessionState значение EOnlineSessionState::NoSession
4274   Вызывает RemoveNamedSession(SessionName)
4276 Иначе
4278   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] Unable to find session %s"), *SessionName.ToString())
4282 Вызывает TriggerOnCreateSessionCompleteDelegates(SessionName, false)
```

<a id="sym-553067"></a>

## FOnlineSessionEOS::JoinLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4288 · function

```
uint32 FOnlineSessionEOS::JoinLobbySession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

AST · строки 4288–4378

```
4290 Вызывает check(Session != nullptr)
4292 Объявляет — uint32 Result = ONLINE_FAIL;
4294 Если (Session->SessionInfo.IsValid())
4296   Объявляет — FOnlineSessionInfoEOS* EOSSessionInfo = (FOnlineSessionInfoEOS*)(Session->SessionInfo.Get());
4297   Если (EOSSessionInfo->SessionId->IsValid())
4300     Объявляет — const FOnlineSessionInfoEOS* SearchSessionInfo = (const FOnlineSessionInfoEOS*)(SearchSession->SessionInfo.Get());
4301     Записывает в EOSSessionInfo->HostAddr значение SearchSessionInfo->HostAddr
4302     Записывает в EOSSessionInfo->SessionHandle значение SearchSessionInfo->SessionHandle
4303     Записывает в EOSSessionInfo->LobbyHandle значение SearchSessionInfo->LobbyHandle
4304     Записывает в EOSSessionInfo->SessionId значение SearchSessionInfo->SessionId
4306     Записывает в Session->SessionState значение EOnlineSessionState::Pending
4309     Объявляет — EOS_Lobby_JoinLobbyOptions JoinLobbyOptions = { 0 };
4310     Записывает в JoinLobbyOptions.ApiVersion значение 5
4311     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_JOINLOBBY_API_LATEST, 5)
4312     Записывает в JoinLobbyOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(PlayerNum)
4313     Записывает в JoinLobbyOptions.bPresenceEnabled значение Session->SessionSettings.bUsesPresence
4314     Записывает в JoinLobbyOptions.LobbyDetailsHandle значение EOSSessionInfo->LobbyHandle->LobbyDetailsHandle
4315     Записывает в JoinLobbyOptions.LocalRTCOptions значение nullptr
4316     Записывает в JoinLobbyOptions.bCrossplayOptOut значение false
4317     Записывает в JoinLobbyOptions.RTCRoomJoinActionType значение EOS_ELobbyRTCRoomJoinActionType::EOS_LRRJAT_AutomaticJoin
4319     Объявляет — const FName SessionName = Session->SessionName;
4320     Объявляет — const FUniqueNetIdEOSPtr LocalUserNetId = EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(PlayerNum);
4322     Объявляет — FLobbyJoinedCallback* CallbackObj = new FLobbyJoinedCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4323     Записывает в LobbyJoinedCallback значение CallbackObj
4324     Записывает в CallbackObj->CallbackLambda значение [this, SessionName, LocalUserNetId](const EOS_Lobby_JoinLobbyCallbackInfo* Data) { FNamedOnlineSession* Session = GetNamedSession(SessionName); if (Session) { const bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::JoinLobbySession] JoinLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId)); BeginSessionAnalytics(Session); #if WITH_EOSVOICECHAT if (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*LocalUserNetId))) { VoiceChatUser->AddLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId)); } #endif // WITH_EOSVOICECHAT OnLobbyUpdateReceived(Data->LobbyId); // We could use LocalUserNetId here instead of the default local user for the session, but the end result should be the same } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] JoinLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); Session->SessionState = EOnlineSessionState::NoSession; RemoveNamedSession(SessionName); } TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] Unable to find session %s"), *SessionName.ToString()); TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::SessionDoesNotExist); } }
4363     Вызывает EOS_Lobby_JoinLobby(LobbyHandle, &JoinLobbyOptions, CallbackObj, CallbackObj->GetCallbackPtr())
4365     Записывает в Result значение ONLINE_IO_PENDING
4367   Иначе
4369     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] SessionId not valid"))
4372 Иначе
4374   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] SessionInfo not valid."))
4377 Возвращает Result
```

<a id="sym-553068"></a>

## FOnlineSessionEOS::JoinLobbySession::__anon821df3294b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4325 · function

```
FOnlineSessionEOS::JoinLobbySession::__anon821df3294b02(const EOS_Lobby_JoinLobbyCallbackInfo* Data)
```

Лямбда AST · строки 4325–4361

```
4324 Захват лямбды — [this, SessionName, LocalUserNetId]
4326 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
4327 Если (Session)
4329   Объявляет — const bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
4330   Если (bWasSuccessful)
4332     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::JoinLobbySession] JoinLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId))
4334     Вызывает BeginSessionAnalytics(Session)
4336     Ветка препроцессора — #if WITH_EOSVOICECHAT
4337       Если (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*LocalUserNetId)))
4339         Вызывает VoiceChatUser->AddLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId))
4343     Вызывает OnLobbyUpdateReceived(Data->LobbyId)
4345   Иначе
4347     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] JoinLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4349     Записывает в Session->SessionState значение EOnlineSessionState::NoSession
4351     Вызывает RemoveNamedSession(SessionName)
4354   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, bWasSuccessful ? EOnJoinSessionCompleteResult::Success : EOnJoinSessionCompleteResult::UnknownError)
4356 Иначе
4358   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::JoinLobbySession] Unable to find session %s"), *SessionName.ToString())
4359   Вызывает TriggerOnJoinSessionCompleteDelegates(SessionName, EOnJoinSessionCompleteResult::SessionDoesNotExist)
```

<a id="sym-553069"></a>

## FOnlineSessionEOS::SetLobbyPermissionLevel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4380 · function

```
void FOnlineSessionEOS::SetLobbyPermissionLevel(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

AST · строки 4380–4394

```
4382 Вызывает check(Session != nullptr)
4384 Объявляет — EOS_LobbyModification_SetPermissionLevelOptions Options = { 0 };
4385 Записывает в Options.ApiVersion значение 1
4386 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_SESSIONMODIFICATION_SETPERMISSIONLEVEL_API_LATEST, 1)
4387 Записывает в Options.PermissionLevel значение GetLobbyPermissionLevelFromSessionSettings(Session->SessionSettings)
4389 Объявляет — EOS_EResult ResultCode = EOS_LobbyModification_SetPermissionLevel(LobbyModificationHandle, &Options);
4390 Если (ResultCode != EOS_EResult::EOS_Success)
4392   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::SetLobbyPermissionLevel] LobbyModification_SetPermissionLevel not successful. Finished with EOS_EResult %s"), *LexToString(ResultCode))
```

<a id="sym-553070"></a>

## FOnlineSessionEOS::SetLobbyMaxMembers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4396 · function

```
void FOnlineSessionEOS::SetLobbyMaxMembers(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

AST · строки 4396–4410

```
4398 Вызывает check(Session != nullptr)
4400 Объявляет — EOS_LobbyModification_SetMaxMembersOptions Options = { };
4401 Записывает в Options.ApiVersion значение 1
4402 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYMODIFICATION_SETMAXMEMBERS_API_LATEST, 1)
4403 Записывает в Options.MaxMembers значение GetLobbyMaxMembersFromSessionSettings(Session->SessionSettings)
4405 Объявляет — EOS_EResult ResultCode = EOS_LobbyModification_SetMaxMembers(LobbyModificationHandle, &Options);
4406 Если (ResultCode != EOS_EResult::EOS_Success)
4408   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::SetLobbyMaxMembers] LobbyModification_SetJoinInProgressAllowed not successful. Finished with EOS_EResult %s"), *LexToString(ResultCode))
```

<a id="sym-553071"></a>

## FOnlineSessionEOS::AddLobbyAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4412 · function

```
void FOnlineSessionEOS::AddLobbyAttribute(EOS_HLobbyModification LobbyModificationHandle,const EOS_Lobby_AttributeData * Attribute)
```

AST · строки 4412–4425

```
4414 Объявляет — EOS_LobbyModification_AddAttributeOptions Options = { };
4415 Записывает в Options.ApiVersion значение 2
4416 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYMODIFICATION_ADDATTRIBUTE_API_LATEST, 2)
4417 Записывает в Options.Visibility значение EOS_ELobbyAttributeVisibility::EOS_LAT_PUBLIC
4418 Записывает в Options.Attribute значение Attribute
4420 Объявляет — EOS_EResult ResultCode = EOS_LobbyModification_AddAttribute(LobbyModificationHandle, &Options);
4421 Если (ResultCode != EOS_EResult::EOS_Success)
4423   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("[FOnlineSessionEOS::AddLobbyAttribute] LobbyModification_AddAttribute for attribute name (%s) not successful. Finished with EOS_EResult %s"), *FString(Attribute->Key), *LexToString(ResultCode))
```

<a id="sym-553072"></a>

## FOnlineSessionEOS::AddLobbyMemberAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4427 · function

```
void FOnlineSessionEOS::AddLobbyMemberAttribute(EOS_HLobbyModification LobbyModificationHandle,const EOS_Lobby_AttributeData * Attribute)
```

AST · строки 4427–4440

```
4429 Объявляет — EOS_LobbyModification_AddMemberAttributeOptions Options = { };
4430 Записывает в Options.ApiVersion значение 2
4431 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYMODIFICATION_ADDMEMBERATTRIBUTE_API_LATEST, 2)
4432 Записывает в Options.Visibility значение EOS_ELobbyAttributeVisibility::EOS_LAT_PUBLIC
4433 Записывает в Options.Attribute значение Attribute
4435 Объявляет — EOS_EResult ResultCode = EOS_LobbyModification_AddMemberAttribute(LobbyModificationHandle, &Options);
4436 Если (ResultCode != EOS_EResult::EOS_Success)
4438   Вызывает UE_LOG_ONLINE_SESSION(Error, TEXT("[FOnlineSessionEOS::AddLobbyMemberAttribute] LobbyModification_AddMemberAttribute for attribute name (%s) not successful. Finished with EOS_EResult %s"), *FString(Attribute->Key), *LexToString(ResultCode))
```

<a id="sym-553073"></a>

## FOnlineSessionEOS::SetLobbyAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4442 · function

```
void FOnlineSessionEOS::SetLobbyAttributes(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

AST · строки 4442–4483

```
4444 Вызывает check(Session != nullptr)
4447 Объявляет — const FLobbyAttributeOptions Opt1("NumPrivateConnections", Session->SessionSettings.NumPrivateConnections);
4448 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt1)
4450 Объявляет — const FLobbyAttributeOptions Opt2("NumPublicConnections", Session->SessionSettings.NumPublicConnections);
4451 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt2)
4453 Объявляет — const FLobbyAttributeOptions Opt5("bAntiCheatProtected", Session->SessionSettings.bAntiCheatProtected);
4454 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt5)
4456 Объявляет — const FLobbyAttributeOptions Opt6("bUsesStats", Session->SessionSettings.bUsesStats);
4457 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt6)
4460 Объявляет — const FLobbyAttributeOptions Opt7("bIsDedicated", Session->SessionSettings.bIsDedicated);
4461 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt7)
4463 Объявляет — const FLobbyAttributeOptions Opt8("BuildUniqueId", Session->SessionSettings.BuildUniqueId);
4464 Вызывает AddLobbyAttribute(LobbyModificationHandle, &Opt8)
4467 Цикл — for (FSessionSettings::TConstIterator It(Session->SessionSettings.Settings); It; ++It)
4469   Объявляет — const FName KeyName = It.Key();
4470   Объявляет — const FOnlineSessionSetting& Setting = It.Value();
4473   Если (Setting.AdvertisementType < EOnlineDataAdvertisementType::ViaOnlineService || !IsSessionSettingTypeSupported(Setting.Data.GetType()))
4475     Переходит к следующей итерации — continue;
4478   Объявляет — const FLobbyAttributeOptions Attribute(TCHAR_TO_UTF8(*KeyName.ToString()), Setting.Data);
4479   Вызывает AddLobbyAttribute(LobbyModificationHandle, &Attribute)
4482 Вызывает SetLobbyMemberAttributes(LobbyModificationHandle, EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetDefaultLocalUser()).ToSharedRef(), *Session)
```

<a id="sym-553074"></a>

## FOnlineSessionEOS::SetLobbyMemberAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4485 · function

```
void FOnlineSessionEOS::SetLobbyMemberAttributes(EOS_HLobbyModification LobbyModificationHandle,FUniqueNetIdRef LobbyMemberId,FNamedOnlineSession & Session)
```

AST · строки 4485–4508

```
4487 Если (FSessionSettings* MemberSettings = Session.SessionSettings.MemberSettings.Find(LobbyMemberId))
4489   Цикл — for (FSessionSettings::TConstIterator It(*MemberSettings); It; ++It)
4491     Объявляет — const FName KeyName = It.Key();
4492     Объявляет — const FOnlineSessionSetting& Setting = It.Value();
4495     Если (Setting.AdvertisementType < EOnlineDataAdvertisementType::ViaOnlineService || !IsSessionSettingTypeSupported(Setting.Data.GetType()))
4497       Переходит к следующей итерации — continue;
4500     Объявляет — const FLobbyAttributeOptions Attribute(TCHAR_TO_UTF8(*KeyName.ToString()), Setting.Data);
4501     Вызывает AddLobbyMemberAttribute(LobbyModificationHandle, &Attribute)
4504 Иначе
4506   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::SetLobbyMemberAttributes] Lobby Member with UniqueNetId [%s] not found in Lobby Session with SessionId [%s]. This is expected when the lobby owner creates the lobby, or when a new member joins."), *LobbyMemberId->ToDebugString(), *Session.GetSessionIdStr())
```

<a id="sym-553075"></a>

## FOnlineSessionEOS::UpdateLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4510 · function

```
uint32 FOnlineSessionEOS::UpdateLobbySession(FNamedOnlineSession * Session,const FOnUpdateSessionCompleteDelegate & CompletionDelegate)
```

AST · строки 4510–4598

```
4512 Вызывает check(Session != nullptr)
4514 Объявляет — uint32 Result = ONLINE_FAIL;
4516 Если (Session->SessionState == EOnlineSessionState::Creating)
4518   Записывает в Result значение ONLINE_IO_PENDING
4520   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] UpdateLobby not successful. Session %s is still being created."), *Session->SessionName.ToString())
4522   Вызывает EOSSubsystem->ExecuteNextTick([CompletionDelegate, SessionName = Session->SessionName]() { CompletionDelegate.ExecuteIfBound(SessionName, false); })
4527 Иначе
4529   Объявляет — EOS_Lobby_UpdateLobbyModificationOptions UpdateLobbyModificationOptions = { 0 };
4530   Записывает в UpdateLobbyModificationOptions.ApiVersion значение 1
4531   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_UPDATELOBBYMODIFICATION_API_LATEST, 1)
4532   Объявляет — const FTCHARToUTF8 Utf8LobbyId(*Session->SessionInfo->GetSessionId().ToString());
4533   Записывает в UpdateLobbyModificationOptions.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
4534   Записывает в UpdateLobbyModificationOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(EOSSubsystem->UserManager->GetDefaultLocalUser())
4536   Объявляет — EOS_HLobbyModification LobbyModificationHandle;
4538   Объявляет — EOS_EResult LobbyModificationResult = EOS_Lobby_UpdateLobbyModification(LobbyHandle, &UpdateLobbyModificationOptions, &LobbyModificationHandle);
4539   Если (LobbyModificationResult == EOS_EResult::EOS_Success)
4542     Если (FUniqueNetIdEOS::Cast(*Session->OwningUserId).GetProductUserId() == UpdateLobbyModificationOptions.LocalUserId)
4544       Вызывает SetLobbyPermissionLevel(LobbyModificationHandle, Session)
4545       Вызывает SetLobbyMaxMembers(LobbyModificationHandle, Session)
4546       Вызывает SetLobbyAttributes(LobbyModificationHandle, Session)
4548     Иначе
4550       Вызывает SetLobbyMemberAttributes(LobbyModificationHandle, EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetDefaultLocalUser()).ToSharedRef(), *Session)
4553     Объявляет — EOS_Lobby_UpdateLobbyOptions UpdateLobbyOptions = { 0 };
4554     Записывает в UpdateLobbyOptions.ApiVersion значение 1
4555     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_UPDATELOBBY_API_LATEST, 1)
4556     Записывает в UpdateLobbyOptions.LobbyModificationHandle значение LobbyModificationHandle
4558     Объявляет — FName SessionName = Session->SessionName;
4559     Объявляет — FLobbyUpdatedCallback* CallbackObj = new FLobbyUpdatedCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4560     Записывает в CallbackObj->CallbackLambda значение [this, SessionName, CompletionDelegate](const EOS_Lobby_UpdateLobbyCallbackInfo* Data) { FNamedOnlineSession* Session = GetNamedSession(SessionName); if (Session) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_Sessions_OutOfSync; if (!bWasSuccessful) { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] UpdateLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); } CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] Unable to find session %s"), *SessionName.ToString()); CompletionDelegate.ExecuteIfBound(SessionName, false); } }
4580     Вызывает EOS_Lobby_UpdateLobby(LobbyHandle, &UpdateLobbyOptions, CallbackObj, CallbackObj->GetCallbackPtr())
4582     Вызывает EOS_LobbyModification_Release(LobbyModificationHandle)
4584     Записывает в Result значение ONLINE_IO_PENDING
4586   Иначе
4588     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] UpdateLobbyModification not successful. Finished with EOS_EResult %s"), *LexToString(LobbyModificationResult))
4590     Вызывает EOSSubsystem->ExecuteNextTick([CompletionDelegate, SessionName = Session->SessionName]() { CompletionDelegate.ExecuteIfBound(SessionName, false); })
4597 Возвращает Result
```

<a id="sym-553076"></a>

## FOnlineSessionEOS::UpdateLobbySession::__anon821df3294c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4523 · function

```
FOnlineSessionEOS::UpdateLobbySession::__anon821df3294c02()
```

Лямбда AST · строки 4523–4525

```
4522 Захват лямбды — [CompletionDelegate, SessionName = Session->SessionName]
4524 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-553077"></a>

## FOnlineSessionEOS::UpdateLobbySession::__anon821df3294d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4561 · function

```
FOnlineSessionEOS::UpdateLobbySession::__anon821df3294d02(const EOS_Lobby_UpdateLobbyCallbackInfo* Data)
```

Лямбда AST · строки 4561–4578

```
4560 Захват лямбды — [this, SessionName, CompletionDelegate]
4562 Объявляет — FNamedOnlineSession* Session = GetNamedSession(SessionName);
4563 Если (Session)
4565   Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_Sessions_OutOfSync;
4566   Если (!bWasSuccessful)
4568     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] UpdateLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4571   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
4573 Иначе
4575   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::UpdateLobbySession] Unable to find session %s"), *SessionName.ToString())
4576   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-553078"></a>

## FOnlineSessionEOS::UpdateLobbySession::__anon821df3294e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4591 · function

```
FOnlineSessionEOS::UpdateLobbySession::__anon821df3294e02()
```

Лямбда AST · строки 4591–4593

```
4590 Захват лямбды — [CompletionDelegate, SessionName = Session->SessionName]
4592 Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-553079"></a>

## FOnlineSessionEOS::EndLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4600 · function

```
uint32 FOnlineSessionEOS::EndLobbySession(FNamedOnlineSession * Session)
```

AST · строки 4600–4620

```
4603 Вызывает check(Session && Session->SessionState == EOnlineSessionState::InProgress)
4605 Вызывает EOSSubsystem->ExecuteNextTick([this, SessionName = Session->SessionName]() { if (FNamedOnlineSession* Session = GetNamedSession(SessionName)) { Session->SessionState = EOnlineSessionState::Ended; } else { UE_LOG_ONLINE_SESSION(Verbose, TEXT("Session [%s] not found"), *SessionName.ToString()); } TriggerOnEndSessionCompleteDelegates(SessionName, true); })
4619 Возвращает ONLINE_IO_PENDING
```

<a id="sym-553080"></a>

## FOnlineSessionEOS::EndLobbySession::__anon821df3294f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4606 · function

```
FOnlineSessionEOS::EndLobbySession::__anon821df3294f02()
```

Лямбда AST · строки 4606–4617

```
4605 Захват лямбды — [this, SessionName = Session->SessionName]
4607 Если (FNamedOnlineSession* Session = GetNamedSession(SessionName))
4609   Записывает в Session->SessionState значение EOnlineSessionState::Ended
4611 Иначе
4613   Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("Session [%s] not found"), *SessionName.ToString())
4616 Вызывает TriggerOnEndSessionCompleteDelegates(SessionName, true)
```

<a id="sym-553081"></a>

## FOnlineSessionEOS::DestroyLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4622 · function

```
uint32 FOnlineSessionEOS::DestroyLobbySession(int32 LocalUserNum,FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

AST · строки 4622–4691

```
4624 Вызывает check(Session != nullptr)
4626 Объявляет — uint32 Result = ONLINE_FAIL;
4628 Если (Session->SessionInfo.IsValid())
4630   Записывает в Session->SessionState значение EOnlineSessionState::Destroying
4632   Объявляет — FOnlineSessionInfoEOS* SessionInfo = (FOnlineSessionInfoEOS*)(Session->SessionInfo.Get());
4633   Вызывает check(Session->SessionSettings.bUseLobbiesIfAvailable)
4636   Объявляет — EOS_Lobby_LeaveLobbyOptions LeaveOptions = { 0 };
4637   Записывает в LeaveOptions.ApiVersion значение 1
4638   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_LEAVELOBBY_API_LATEST, 1)
4639   Объявляет — const FTCHARToUTF8 Utf8LobbyId(*SessionInfo->GetSessionId().ToString());
4640   Записывает в LeaveOptions.LobbyId значение (EOS_LobbyId)Utf8LobbyId.Get()
4641   Записывает в LeaveOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(LocalUserNum)
4643   Объявляет — FName SessionName = Session->SessionName;
4644   Объявляет — FLobbyLeftCallback* LeaveCallbackObj = new FLobbyLeftCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4645   Записывает в LobbyLeftCallback значение LeaveCallbackObj
4646   Записывает в LeaveCallbackObj->CallbackLambda значение [this, LocalUserNum, SessionName, CompletionDelegate](const EOS_Lobby_LeaveLobbyCallbackInfo* Data) { FNamedOnlineSession* LobbySession = GetNamedSession(SessionName); if (LobbySession) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::DestroyLobbySession] LeaveLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId)); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] LeaveLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); } #if WITH_EOSVOICECHAT if (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(LocalUserNum)))) { VoiceChatUser->RemoveLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId)); } #endif // WITH_EOSVOICECHAT EndSessionAnalytics(); LobbySession->SessionState = EOnlineSessionState::NoSession; RemoveNamedSession(SessionName); CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful); TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful); } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] Unable to find session %s"), *SessionName.ToString()); CompletionDelegate.ExecuteIfBound(SessionName, false); TriggerOnDestroySessionCompleteDelegates(SessionName, false); } }
4685   Вызывает EOS_Lobby_LeaveLobby(LobbyHandle, &LeaveOptions, LeaveCallbackObj, LeaveCallbackObj->GetCallbackPtr())
4687   Записывает в Result значение ONLINE_IO_PENDING
4690 Возвращает Result
```

<a id="sym-553082"></a>

## FOnlineSessionEOS::DestroyLobbySession::__anon821df3295002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4647 · function

```
FOnlineSessionEOS::DestroyLobbySession::__anon821df3295002(const EOS_Lobby_LeaveLobbyCallbackInfo* Data)
```

Лямбда AST · строки 4647–4683

```
4646 Захват лямбды — [this, LocalUserNum, SessionName, CompletionDelegate]
4648 Объявляет — FNamedOnlineSession* LobbySession = GetNamedSession(SessionName);
4649 Если (LobbySession)
4651   Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
4652   Если (bWasSuccessful)
4654     Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::DestroyLobbySession] LeaveLobby was successful. LobbyId is %s."), UTF8_TO_TCHAR(Data->LobbyId))
4656   Иначе
4658     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] LeaveLobby not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4661   Ветка препроцессора — #if WITH_EOSVOICECHAT
4662     Если (FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(EOSSubsystem->GetEOSVoiceChatUserInterface(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(LocalUserNum))))
4664       Вызывает VoiceChatUser->RemoveLobbyRoom(UTF8_TO_TCHAR(Data->LobbyId))
4668   Вызывает EndSessionAnalytics()
4670   Записывает в LobbySession->SessionState значение EOnlineSessionState::NoSession
4672   Вызывает RemoveNamedSession(SessionName)
4674   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, bWasSuccessful)
4675   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, bWasSuccessful)
4677 Иначе
4679   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::DestroyLobbySession] Unable to find session %s"), *SessionName.ToString())
4680   Вызывает CompletionDelegate.ExecuteIfBound(SessionName, false)
4681   Вызывает TriggerOnDestroySessionCompleteDelegates(SessionName, false)
```

<a id="sym-553083"></a>

## FOnlineSessionEOS::FindLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4693 · function

```
uint32 FOnlineSessionEOS::FindLobbySession(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

AST · строки 4693–4748

```
4695 Объявляет — uint32 Result = ONLINE_FAIL;
4697 Объявляет — EOS_Lobby_CreateLobbySearchOptions CreateLobbySearchOptions = { 0 };
4698 Записывает в CreateLobbySearchOptions.ApiVersion значение 1
4699 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_CREATELOBBYSEARCH_API_LATEST, 1)
4700 Записывает в CreateLobbySearchOptions.MaxResults значение FMath::Clamp(SearchSettings->MaxSearchResults, 0, EOS_LOBBY_MAX_SEARCH_RESULTS)
4702 Объявляет — EOS_HLobbySearch LobbySearchHandle;
4704 Объявляет — EOS_EResult SearchResult = EOS_Lobby_CreateLobbySearch(LobbyHandle, &CreateLobbySearchOptions, &LobbySearchHandle);
4705 Если (SearchResult == EOS_EResult::EOS_Success)
4707   Объявляет — const auto BucketIdUtf8 = StringCast<UTF8CHAR>(*GetBucketId(*SearchSettings));
4708   Объявляет — FLobbyAttributeOptions BucketIdAttribute(EOS_LOBBY_SEARCH_BUCKET_ID, (const char*)BucketIdUtf8.Get());
4709   Вызывает AddLobbySearchAttribute(LobbySearchHandle, &BucketIdAttribute, EOS_EOnlineComparisonOp::EOS_CO_EQUAL)
4712   Цикл — for (FSearchParams::TConstIterator It(SearchSettings->QuerySettings.SearchParams); It; ++It)
4714     Объявляет — const FName Key = It.Key();
4715     Объявляет — const FOnlineSessionSearchParam& SearchParam = It.Value();
4718     Если (Key == SEARCH_DEDICATED_ONLY || Key == SETTING_MAPNAME || Key == SEARCH_EMPTY_SERVERS_ONLY || Key == SEARCH_SECURE_SERVERS_ONLY || Key == SEARCH_LOBBIES)
4720       Переходит к следующей итерации — continue;
4723     Если (!IsSessionSettingTypeSupported(SearchParam.Data.GetType()))
4725       Переходит к следующей итерации — continue;
4728     Вызывает UE_LOG_ONLINE_SESSION(VeryVerbose, TEXT("[FOnlineSessionEOS::FindLobbySession] Adding lobby search param named (%s), (%s)"), *Key.ToString(), *SearchParam.ToString())
4730     Объявляет — FString ParamName(Key.ToString());
4731     Объявляет — FLobbyAttributeOptions Attribute(TCHAR_TO_UTF8(*ParamName), SearchParam.Data);
4732     Вызывает AddLobbySearchAttribute(LobbySearchHandle, &Attribute, ToEOSSearchOp(SearchParam.ComparisonOp))
4735   Вызывает StartLobbySearch(SearchingPlayerNum, LobbySearchHandle, SearchSettings, FOnSingleSessionResultCompleteDelegate::CreateLambda([this](int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& EOSResult) { TriggerOnFindSessionsCompleteDelegates(bWasSuccessful); }))
4740   Записывает в Result значение ONLINE_IO_PENDING
4742 Иначе
4744   Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::FindLobbySession] CreateLobbySearch not successful. Finished with EOS_EResult %s"), *LexToString(SearchResult))
4747 Возвращает Result
```

<a id="sym-553084"></a>

## FOnlineSessionEOS::FindLobbySession::__anon821df3295102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4736 · function

```
FOnlineSessionEOS::FindLobbySession::__anon821df3295102(int32 LocalUserNum, bool bWasSuccessful, const FOnlineSessionSearchResult& EOSResult)
```

Лямбда AST · строки 4736–4738

```
4735 Захват лямбды — [this]
4737 Вызывает TriggerOnFindSessionsCompleteDelegates(bWasSuccessful)
```

<a id="sym-553085"></a>

## FOnlineSessionEOS::StartLobbySearch

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4750 · function

```
void FOnlineSessionEOS::StartLobbySearch(int32 SearchingPlayerNum,EOS_HLobbySearch LobbySearchHandle,const TSharedRef<FOnlineSessionSearch> & SearchSettings,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

AST · строки 4750–4845

```
4752 Записывает в SessionSearchStartInSeconds значение FPlatformTime::Seconds()
4754 Объявляет — EOS_LobbySearch_FindOptions FindOptions = { 0 };
4755 Записывает в FindOptions.ApiVersion значение 1
4756 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_FIND_API_LATEST, 1)
4757 Записывает в FindOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(SearchingPlayerNum)
4759 Объявляет — FLobbySearchFindCallback* CallbackObj = new FLobbySearchFindCallback(FOnlineSessionEOSWeakPtr(AsShared()));
4760 Записывает в LobbySearchFindCallback значение CallbackObj
4761 Записывает в CallbackObj->CallbackLambda значение [this, SearchingPlayerNum, LobbySearchHandle, SearchSettings, CompletionDelegate](const EOS_LobbySearch_FindCallbackInfo* Data) { if (!CurrentSessionSearch.IsValid()) { UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch] Current session search is invalid. It may have been canceled.")); CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, FOnlineSessionSearchResult()); } else if (Data->ResultCode == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch] LobbySearch_Find was successful.")); CurrentSessionSearch->SearchState = EOnlineAsyncTaskState::Done; EOS_LobbySearch_GetSearchResultCountOptions GetSearchResultCountOptions = { 0 }; GetSearchResultCountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_GETSEARCHRESULTCOUNT_API_LATEST, 1); uint32_t SearchResultsCount = EOS_LobbySearch_GetSearchResultCount(LobbySearchHandle, &GetSearchResultCountOptions); if (SearchResultsCount > 0) { EOS_LobbySearch_CopySearchResultByIndexOptions CopySearchResultByIndexOptions = { 0 }; CopySearchResultByIndexOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_COPYSEARCHRESULTBYINDEX_API_LATEST, 1); for (uint32_t LobbyIndex = 0; LobbyIndex < SearchResultsCount; LobbyIndex++) { EOS_HLobbyDetails LobbyDetailsHandle; CopySearchResultByIndexOptions.LobbyIndex = LobbyIndex; EOS_EResult Result = EOS_LobbySearch_CopySearchResultByIndex(LobbySearchHandle, &CopySearchResultByIndexOptions, &LobbyDetailsHandle); if (Result == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_CopySearchResultByIndex was successful.")); const TSharedRef<FLobbyDetailsEOS> LobbyDetails = MakeShared<FLobbyDetailsEOS>(LobbyDetailsHandle); LobbySearchResultsPendingIdResolution.Add(LobbyDetails); } else { // It's unlikely EOS_LobbySearch_CopySearchResultByIndex would return failure. If it does return to the caller the failure and stop copying search results
						UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_CopySearchResultByIndex not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode));
						CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, SearchSettings->SearchResults.Last());
						return; 
					}
				}

				// Make a copy to iterate over, as the AddLobbySearchResult delegate removes entries.
				const TArray<TSharedRef<FLobbyDetailsEOS>> LobbySearchResultsPendingIdResolutionCopy = LobbySearchResultsPendingIdResolution;
				for (const TSharedRef<FLobbyDetailsEOS>& LobbyDetails : LobbySearchResultsPendingIdResolutionCopy)
				{
					AddLobbySearchResult(LobbyDetails, SearchSettings, [this, LobbyDetails, CompletionDelegate, SearchingPlayerNum, SearchSettings](bool bWasSuccessful)
					{
						LobbySearchResultsPendingIdResolution.Remove(LobbyDetails);

						if (LobbySearchResultsPendingIdResolution.IsEmpty())
						{
							// If we fail to copy the lobby data, we won't add a new search result, so we'll return an empty one CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, bWasSuccessful, bWasSuccessful ? SearchSettings->SearchResults.Last() : FOnlineSessionSearchResult()); } }); } } else { UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_GetSearchResultCount returned no results")); CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, true, FOnlineSessionSearchResult()); } } else { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_Find not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode)); CurrentSessionSearch->SearchState = EOnlineAsyncTaskState::Failed; CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, FOnlineSessionSearchResult()); } EOS_LobbySearch_Release(LobbySearchHandle); }
4844 Вызывает EOS_LobbySearch_Find(LobbySearchHandle, &FindOptions, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553086"></a>

## FOnlineSessionEOS::StartLobbySearch::__anon821df3295202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4762 · function

```
FOnlineSessionEOS::StartLobbySearch::__anon821df3295202(const EOS_LobbySearch_FindCallbackInfo* Data)
```

Лямбда AST · строки 4762–4842

```
4761 Захват лямбды — [this, SearchingPlayerNum, LobbySearchHandle, SearchSettings, CompletionDelegate]
4763 Если (!CurrentSessionSearch.IsValid())
4765   Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch] Current session search is invalid. It may have been canceled."))
4766   Вызывает CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, FOnlineSessionSearchResult())
4769 Иначе
4769   Если (Data->ResultCode == EOS_EResult::EOS_Success)
4771     Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch] LobbySearch_Find was successful."))
4773     Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Done
4775     Объявляет — EOS_LobbySearch_GetSearchResultCountOptions GetSearchResultCountOptions = { 0 };
4776     Записывает в GetSearchResultCountOptions.ApiVersion значение 1
4777     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_GETSEARCHRESULTCOUNT_API_LATEST, 1)
4779     Объявляет — uint32_t SearchResultsCount = EOS_LobbySearch_GetSearchResultCount(LobbySearchHandle, &GetSearchResultCountOptions);
4781     Если (SearchResultsCount > 0)
4783       Объявляет — EOS_LobbySearch_CopySearchResultByIndexOptions CopySearchResultByIndexOptions = { 0 };
4784       Записывает в CopySearchResultByIndexOptions.ApiVersion значение 1
4785       Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYSEARCH_COPYSEARCHRESULTBYINDEX_API_LATEST, 1)
4787       Цикл — for (uint32_t LobbyIndex = 0; LobbyIndex < SearchResultsCount; LobbyIndex++)
4789         Объявляет — EOS_HLobbyDetails LobbyDetailsHandle;
4791         Записывает в CopySearchResultByIndexOptions.LobbyIndex значение LobbyIndex
4793         Объявляет — EOS_EResult Result = EOS_LobbySearch_CopySearchResultByIndex(LobbySearchHandle, &CopySearchResultByIndexOptions, &LobbyDetailsHandle);
4794         Если (Result == EOS_EResult::EOS_Success)
4796           Вызывает UE_LOG_ONLINE_SESSION(Verbose, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_CopySearchResultByIndex was successful."))
4797           Объявляет — const TSharedRef<FLobbyDetailsEOS> LobbyDetails = MakeShared<FLobbyDetailsEOS>(LobbyDetailsHandle);
4798           Вызывает LobbySearchResultsPendingIdResolution.Add(LobbyDetails)
4800         Иначе
4803           Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_CopySearchResultByIndex not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4804           Вызывает CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, SearchSettings->SearchResults.Last())
4805           Завершает вызов без значения
4810       Объявляет — const TArray<TSharedRef<FLobbyDetailsEOS>> LobbySearchResultsPendingIdResolutionCopy = LobbySearchResultsPendingIdResolution;
4811       Перебор — for (const TSharedRef<FLobbyDetailsEOS>& LobbyDetails : LobbySearchResultsPendingIdResolutionCopy)
4813         Вызывает AddLobbySearchResult(LobbyDetails, SearchSettings, [this, LobbyDetails, CompletionDelegate, SearchingPlayerNum, SearchSettings](bool bWasSuccessful) { LobbySearchResultsPendingIdResolution.Remove(LobbyDetails); if (LobbySearchResultsPendingIdResolution.IsEmpty()) { // If we fail to copy the lobby data, we won't add a new search result, so we'll return an empty one CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, bWasSuccessful, bWasSuccessful ? SearchSettings->SearchResults.Last() : FOnlineSessionSearchResult()); } })
4825     Иначе
4827       Вызывает UE_LOG_ONLINE_SESSION(Log, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_GetSearchResultCount returned no results"))
4829       Вызывает CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, true, FOnlineSessionSearchResult())
4832   Иначе
4834     Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::StartLobbySearch::FLobbySearchFindCallback] LobbySearch_Find not successful. Finished with EOS_EResult %s"), *LexToString(Data->ResultCode))
4836     Записывает в CurrentSessionSearch->SearchState значение EOnlineAsyncTaskState::Failed
4838     Вызывает CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, false, FOnlineSessionSearchResult())
4841 Вызывает EOS_LobbySearch_Release(LobbySearchHandle)
```

<a id="sym-553087"></a>

## FOnlineSessionEOS::StartLobbySearch::__anon821df3295202::__anon821df3295302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4814 · function

```
FOnlineSessionEOS::StartLobbySearch::__anon821df3295202::__anon821df3295302(bool bWasSuccessful)
```

Лямбда AST · строки 4814–4822

```
4813 Захват лямбды — [this, LobbyDetails, CompletionDelegate, SearchingPlayerNum, SearchSettings]
4815 Вызывает LobbySearchResultsPendingIdResolution.Remove(LobbyDetails)
4817 Если (LobbySearchResultsPendingIdResolution.IsEmpty())
4820   Вызывает CompletionDelegate.ExecuteIfBound(SearchingPlayerNum, bWasSuccessful, bWasSuccessful ? SearchSettings->SearchResults.Last() : FOnlineSessionSearchResult())
```

<a id="sym-553088"></a>

## FOnlineSessionEOS::AddLobbySearchResult

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4847 · function

```
void FOnlineSessionEOS::AddLobbySearchResult(const TSharedRef<FLobbyDetailsEOS> & LobbyDetails,const TSharedRef<FOnlineSessionSearch> & SearchSettings,FOnCopyLobbyDataCompleteCallback && Callback)
```

AST · строки 4847–4884

```
4849 Объявляет — EOS_LobbyDetails_Info* LobbyDetailsInfo = nullptr;
4850 Объявляет — EOS_LobbyDetails_CopyInfoOptions CopyOptions = { };
4851 Записывает в CopyOptions.ApiVersion значение 1
4852 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_COPYINFO_API_LATEST, 1)
4853 Объявляет — EOS_EResult CopyResult = EOS_LobbyDetails_CopyInfo(LobbyDetails->LobbyDetailsHandle, &CopyOptions, &LobbyDetailsInfo);
4854 Если (CopyResult == EOS_EResult::EOS_Success)
4856   Объявляет — int32 Position = SearchSettings->SearchResults.AddZeroed();
4857   Объявляет — FOnlineSessionSearchResult& SearchResult = SearchSettings->SearchResults[Position];
4858   Записывает в SearchResult.PingInMs значение static_cast<int32>((FPlatformTime::Seconds() - SessionSearchStartInSeconds) * 1000)
4860   Объявляет — TSharedPtr<FOnlineSessionInfoEOS> SessionInfo = MakeShared<FOnlineSessionInfoEOS>(FOnlineSessionInfoEOS::Create(FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(LobbyDetailsInfo->LobbyId)), LobbyDetails));
4862   Объявляет — const FName NetDriverName = GetDefault<UNetDriverEOS>()->NetDriverName;
4863   Записывает в SessionInfo->HostAddr значение MakeShared<FInternetAddrEOS>(LobbyDetailsInfo->LobbyOwnerUserId)
4865   Записывает в SearchResult.Session.SessionInfo значение SessionInfo
4868   Вызывает CopyLobbyData(LobbyDetails, LobbyDetailsInfo, SearchResult.Session, false, MoveTemp(Callback))
4870   Вызывает EOS_LobbyDetails_Info_Release(LobbyDetailsInfo)
4874 Иначе
4877   Вызывает EOSSubsystem->ExecuteNextTick([CopyResult, Callback = MoveTemp(Callback)]() { UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::AddLobbySearchResult] LobbyDetails_CopyInfo not successful. Finished with EOS_EResult %s"), *LexToString(CopyResult)); Callback(false); })
```

<a id="sym-553089"></a>

## FOnlineSessionEOS::AddLobbySearchResult::__anon821df3295402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4878 · function

```
FOnlineSessionEOS::AddLobbySearchResult::__anon821df3295402()
```

Лямбда AST · строки 4878–4882

```
4877 Захват лямбды — [CopyResult, Callback = MoveTemp(Callback)]
4879 Вызывает UE_LOG_ONLINE_SESSION(Warning, TEXT("[FOnlineSessionEOS::AddLobbySearchResult] LobbyDetails_CopyInfo not successful. Finished with EOS_EResult %s"), *LexToString(CopyResult))
4881 Вызывает Callback(false)
```

<a id="sym-553090"></a>

## FOnlineSessionEOS::CopyLobbyData

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4886 · function

```
void FOnlineSessionEOS::CopyLobbyData(const TSharedRef<FLobbyDetailsEOS> & LobbyDetails,EOS_LobbyDetails_Info * LobbyDetailsInfo,FOnlineSession & OutSession,bool bCopyMemberData,FOnCopyLobbyDataCompleteCallback && Callback)
```

AST · строки 4886–5026

```
4892 Записывает в OutSession.SessionSettings.bUseLobbiesIfAvailable значение true
4893 Записывает в OutSession.SessionSettings.bIsLANMatch значение false
4894 Вызывает OutSession.SessionSettings.Set(SETTING_HOST_MIGRATION, LobbyDetailsInfo->bAllowHostMigration, EOnlineDataAdvertisementType::DontAdvertise)
4895 Ветка препроцессора — #if WITH_EOS_RTC
4896   Записывает в OutSession.SessionSettings.bUseLobbiesVoiceChatIfAvailable значение LobbyDetailsInfo->bRTCRoomEnabled == EOS_TRUE
4899 Выбор ветви — switch (LobbyDetailsInfo->PermissionLevel)
4901   Ветка EOS_ELobbyPermissionLevel::EOS_LPL_PUBLICADVERTISED
4902   Ветка EOS_ELobbyPermissionLevel::EOS_LPL_JOINVIAPRESENCE
4903     Записывает в OutSession.SessionSettings.bAllowJoinViaPresence значение true
4905     Записывает в OutSession.SessionSettings.NumPublicConnections значение LobbyDetailsInfo->MaxMembers
4906     Записывает в OutSession.NumOpenPublicConnections значение LobbyDetailsInfo->AvailableSlots
4908     Выходит из ближайшего цикла или switch — break;
4909   Ветка EOS_ELobbyPermissionLevel::EOS_LPL_INVITEONLY
4910     Записывает в OutSession.SessionSettings.bAllowJoinViaPresence значение false
4912     Записывает в OutSession.SessionSettings.NumPrivateConnections значение LobbyDetailsInfo->MaxMembers
4913     Записывает в OutSession.NumOpenPrivateConnections значение LobbyDetailsInfo->AvailableSlots
4915     Выходит из ближайшего цикла или switch — break;
4918 Записывает в OutSession.SessionSettings.bAllowInvites значение (bool)LobbyDetailsInfo->bAllowInvites
4921 Вызывает CopyLobbyAttributes(*LobbyDetails, OutSession)
4923 Если (bCopyMemberData)
4926   Объявляет — EOS_LobbyDetails_GetMemberCountOptions CountOptions = { };
4927   Записывает в CountOptions.ApiVersion значение 1
4928   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETMEMBERCOUNT_API_LATEST, 1)
4929   Объявляет — int32 Count = EOS_LobbyDetails_GetMemberCount(LobbyDetails->LobbyDetailsHandle, &CountOptions);
4931   Объявляет — TArray<EOS_ProductUserId> TargetUserIds;
4932   Вызывает TargetUserIds.Reserve(Count)
4933   Цикл — for (int32 Index = 0; Index < Count; Index++)
4935     Объявляет — EOS_LobbyDetails_GetMemberByIndexOptions GetMemberByIndexOptions = { };
4936     Записывает в GetMemberByIndexOptions.ApiVersion значение 1
4937     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETMEMBERBYINDEX_API_LATEST, 1)
4938     Записывает в GetMemberByIndexOptions.MemberIndex значение Index
4940     Если (EOS_ProductUserId TargetUserId = EOS_LobbyDetails_GetMemberByIndex(LobbyDetails->LobbyDetailsHandle, &GetMemberByIndexOptions))
4942       Вызывает TargetUserIds.Add(TargetUserId)
4946   Если (!TargetUserIds.IsEmpty())
4948     Вызывает EOSSubsystem->UserManager->ResolveUniqueNetIds(EOSSubsystem->UserManager->GetDefaultLocalUser(), TargetUserIds, [this, LobbyDetails, LobbyId = FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(LobbyDetailsInfo->LobbyId)), Callback = MoveTemp(Callback)](TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error) { FOnlineSession* Session = GetOnlineSessionFromLobbyId(*LobbyId); if (Session) { // One of the resolved ids will be the Owner's, so we'll set that too EOS_LobbyDetails_GetLobbyOwnerOptions GetLobbyOwnerOptions = {}; GetLobbyOwnerOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETLOBBYOWNER_API_LATEST, 1); const EOS_ProductUserId LobbyOwner = EOS_LobbyDetails_GetLobbyOwner(LobbyDetails->LobbyDetailsHandle, &GetLobbyOwnerOptions); if (FUniqueNetIdEOSRef* OwnerNetId = ResolvedUniqueNetIds.Find(LobbyOwner)) { Session->OwningUserId = *OwnerNetId; Session->OwningUserName = EOSSubsystem->UserManager->GetPlayerNickname(**OwnerNetId); } for (TMap<EOS_ProductUserId, FUniqueNetIdEOSRef>::TConstIterator It(ResolvedUniqueNetIds); It; ++It) { FSessionSettings& MemberSettings = Session->SessionSettings.MemberSettings.FindOrAdd(It.Value()); CopyLobbyMemberAttributes(*LobbyDetails, It.Key(), MemberSettings); } // We'll update the search result to make sure the data is updated in all copies of the session if (FOnlineSessionSearchResult* SearchResult = GetSearchResultFromLobbyId(*LobbyId)) { SearchResult->Session = *Session; } } const bool bWasSuccessful = Session != nullptr; Callback(bWasSuccessful); })
4984     Завершает вызов без значения
4987 Иначе
4989   Объявляет — EOS_LobbyDetails_GetLobbyOwnerOptions GetLobbyOwnerOptions = {};
4990   Записывает в GetLobbyOwnerOptions.ApiVersion значение 1
4991   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETLOBBYOWNER_API_LATEST, 1)
4993   Объявляет — const EOS_ProductUserId LobbyOwner = EOS_LobbyDetails_GetLobbyOwner(LobbyDetails->LobbyDetailsHandle, &GetLobbyOwnerOptions);
4995   Вызывает EOSSubsystem->UserManager->ResolveUniqueNetIds(EOSSubsystem->UserManager->GetDefaultLocalUser(), { LobbyOwner }, [this, LobbyOwner, LobbyDetails, LobbyId = FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(LobbyDetailsInfo->LobbyId)), Callback = MoveTemp(Callback)](TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error) { FOnlineSession* Session = GetOnlineSessionFromLobbyId(*LobbyId); if (Session) { FUniqueNetIdEOSRef* OwnerNetId = ResolvedUniqueNetIds.Find(LobbyOwner); if (ensure(OwnerNetId)) { Session->OwningUserId = *OwnerNetId; Session->OwningUserName = EOSSubsystem->UserManager->GetPlayerNickname(**OwnerNetId); } // We'll update the search result to make sure the data is updated in all copies of the session if (FOnlineSessionSearchResult* SearchResult = GetSearchResultFromLobbyId(*LobbyId)) { SearchResult->Session = *Session; } } const bool bWasSuccessful = Session != nullptr; Callback(bWasSuccessful); })
5018   Завершает вызов без значения
5022 Вызывает EOSSubsystem->ExecuteNextTick([Callback = MoveTemp(Callback)]() { Callback(true); })
```

<a id="sym-553091"></a>

## FOnlineSessionEOS::CopyLobbyData::__anon821df3295502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4949 · function

```
FOnlineSessionEOS::CopyLobbyData::__anon821df3295502(TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error)
```

Лямбда AST · строки 4949–4982

```
4948 Захват лямбды — [this, LobbyDetails, LobbyId = FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(LobbyDetailsInfo->LobbyId)), Callback = MoveTemp(Callback)]
4950 Объявляет — FOnlineSession* Session = GetOnlineSessionFromLobbyId(*LobbyId);
4951 Если (Session)
4954   Объявляет — EOS_LobbyDetails_GetLobbyOwnerOptions GetLobbyOwnerOptions = {};
4955   Записывает в GetLobbyOwnerOptions.ApiVersion значение 1
4956   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETLOBBYOWNER_API_LATEST, 1)
4958   Объявляет — const EOS_ProductUserId LobbyOwner = EOS_LobbyDetails_GetLobbyOwner(LobbyDetails->LobbyDetailsHandle, &GetLobbyOwnerOptions);
4960   Если (FUniqueNetIdEOSRef* OwnerNetId = ResolvedUniqueNetIds.Find(LobbyOwner))
4962     Записывает в Session->OwningUserId значение *OwnerNetId
4963     Записывает в Session->OwningUserName значение EOSSubsystem->UserManager->GetPlayerNickname(**OwnerNetId)
4966   Цикл — for (TMap<EOS_ProductUserId, FUniqueNetIdEOSRef>::TConstIterator It(ResolvedUniqueNetIds); It; ++It)
4968     Объявляет — FSessionSettings& MemberSettings = Session->SessionSettings.MemberSettings.FindOrAdd(It.Value());
4970     Вызывает CopyLobbyMemberAttributes(*LobbyDetails, It.Key(), MemberSettings)
4974   Если (FOnlineSessionSearchResult* SearchResult = GetSearchResultFromLobbyId(*LobbyId))
4976     Записывает в SearchResult->Session значение *Session
4980 Объявляет — const bool bWasSuccessful = Session != nullptr;
4981 Вызывает Callback(bWasSuccessful)
```

<a id="sym-553092"></a>

## FOnlineSessionEOS::CopyLobbyData::__anon821df3295602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 4996 · function

```
FOnlineSessionEOS::CopyLobbyData::__anon821df3295602(TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error)
```

Лямбда AST · строки 4996–5016

```
4995 Захват лямбды — [this, LobbyOwner, LobbyDetails, LobbyId = FUniqueNetIdEOSLobby::Create(UTF8_TO_TCHAR(LobbyDetailsInfo->LobbyId)), Callback = MoveTemp(Callback)]
4997 Объявляет — FOnlineSession* Session = GetOnlineSessionFromLobbyId(*LobbyId);
4998 Если (Session)
5000   Объявляет — FUniqueNetIdEOSRef* OwnerNetId = ResolvedUniqueNetIds.Find(LobbyOwner);
5001   Если (ensure(OwnerNetId))
5003     Записывает в Session->OwningUserId значение *OwnerNetId
5004     Записывает в Session->OwningUserName значение EOSSubsystem->UserManager->GetPlayerNickname(**OwnerNetId)
5008   Если (FOnlineSessionSearchResult* SearchResult = GetSearchResultFromLobbyId(*LobbyId))
5010     Записывает в SearchResult->Session значение *Session
5014 Объявляет — const bool bWasSuccessful = Session != nullptr;
5015 Вызывает Callback(bWasSuccessful)
```

<a id="sym-553093"></a>

## FOnlineSessionEOS::CopyLobbyData::__anon821df3295702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 5023 · function

```
FOnlineSessionEOS::CopyLobbyData::__anon821df3295702()
```

Лямбда AST · строки 5023–5025

```
5022 Захват лямбды — [Callback = MoveTemp(Callback)]
5024 Вызывает Callback(true)
```

<a id="sym-553094"></a>

## FOnlineSessionEOS::CopyLobbyAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 5028 · function

```
void FOnlineSessionEOS::CopyLobbyAttributes(const FLobbyDetailsEOS & LobbyDetails,FOnlineSession & OutSession)
```

AST · строки 5028–5107

```
5032 Объявляет — EOS_LobbyDetails_GetAttributeCountOptions CountOptions = { };
5033 Записывает в CountOptions.ApiVersion значение 1
5034 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETATTRIBUTECOUNT_API_LATEST, 1)
5035 Объявляет — int32 Count = EOS_LobbyDetails_GetAttributeCount(LobbyDetails.LobbyDetailsHandle, &CountOptions);
5037 Цикл — for (int32 Index = 0; Index < Count; Index++)
5039   Объявляет — EOS_LobbyDetails_CopyAttributeByIndexOptions AttrOptions = { };
5040   Записывает в AttrOptions.ApiVersion значение 1
5041   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_COPYATTRIBUTEBYINDEX_API_LATEST, 1)
5042   Записывает в AttrOptions.AttrIndex значение Index
5044   Объявляет — EOS_Lobby_Attribute* Attribute = NULL;
5045   Объявляет — EOS_EResult ResultCode = EOS_LobbyDetails_CopyAttributeByIndex(LobbyDetails.LobbyDetailsHandle, &AttrOptions, &Attribute);
5046   Если (ResultCode == EOS_EResult::EOS_Success)
5048     Объявляет — FString Key = UTF8_TO_TCHAR(Attribute->Data->Key);
5049     Если (Key == TEXT("NumPublicConnections"))
5051       Записывает в OutSession.SessionSettings.NumPublicConnections значение Attribute->Data->Value.AsInt64
5053     Иначе
5053       Если (Key == TEXT("NumPrivateConnections"))
5055         Записывает в OutSession.SessionSettings.NumPrivateConnections значение Attribute->Data->Value.AsInt64
5057       Иначе
5057         Если (Key == TEXT("bAntiCheatProtected"))
5059           Записывает в OutSession.SessionSettings.bAntiCheatProtected значение Attribute->Data->Value.AsBool == EOS_TRUE
5061         Иначе
5061           Если (Key == TEXT("bUsesStats"))
5063             Записывает в OutSession.SessionSettings.bUsesStats значение Attribute->Data->Value.AsBool == EOS_TRUE
5065           Иначе
5065             Если (Key == TEXT("bIsDedicated"))
5067               Записывает в OutSession.SessionSettings.bIsDedicated значение Attribute->Data->Value.AsBool == EOS_TRUE
5069             Иначе
5069               Если (Key == TEXT("BuildUniqueId"))
5071                 Записывает в OutSession.SessionSettings.BuildUniqueId значение Attribute->Data->Value.AsInt64
5074               Иначе
5076                 Объявляет — FOnlineSessionSetting Setting;
5077                 Выбор ветви — switch (Attribute->Data->ValueType)
5079                   Ветка EOS_ESessionAttributeType::EOS_SAT_Boolean
5081                     Вызывает Setting.Data.SetValue(Attribute->Data->Value.AsBool == EOS_TRUE)
5082                     Выходит из ближайшего цикла или switch — break;
5084                   Ветка EOS_ESessionAttributeType::EOS_SAT_Int64
5086                     Вызывает Setting.Data.SetValue(int64(Attribute->Data->Value.AsInt64))
5087                     Выходит из ближайшего цикла или switch — break;
5089                   Ветка EOS_ESessionAttributeType::EOS_SAT_Double
5091                     Вызывает Setting.Data.SetValue(Attribute->Data->Value.AsDouble)
5092                     Выходит из ближайшего цикла или switch — break;
5094                   Ветка EOS_ESessionAttributeType::EOS_SAT_String
5096                     Вызывает Setting.Data.SetValue(UTF8_TO_TCHAR(Attribute->Data->Value.AsUtf8))
5097                     Выходит из ближайшего цикла или switch — break;
5101                 Вызывает OutSession.SessionSettings.Settings.Emplace(FName(Key), MoveTemp(Setting))
5105   Вызывает EOS_Lobby_Attribute_Release(Attribute)
```

<a id="sym-553095"></a>

## FOnlineSessionEOS::CopyLobbyMemberAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 5109 · function

```
void FOnlineSessionEOS::CopyLobbyMemberAttributes(const FLobbyDetailsEOS & LobbyDetails,const EOS_ProductUserId & TargetUserId,FSessionSettings & OutSessionSettings)
```

AST · строки 5109–5168

```
5113 Объявляет — EOS_LobbyDetails_GetMemberAttributeCountOptions GetMemberAttributeCountOptions = {};
5114 Записывает в GetMemberAttributeCountOptions.ApiVersion значение 1
5115 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_GETMEMBERATTRIBUTECOUNT_API_LATEST, 1)
5116 Записывает в GetMemberAttributeCountOptions.TargetUserId значение TargetUserId
5118 Объявляет — uint32_t MemberAttributeCount = EOS_LobbyDetails_GetMemberAttributeCount(LobbyDetails.LobbyDetailsHandle, &GetMemberAttributeCountOptions);
5119 Цикл — for (uint32_t MemberAttributeIndex = 0; MemberAttributeIndex < MemberAttributeCount; MemberAttributeIndex++)
5121   Объявляет — EOS_LobbyDetails_CopyMemberAttributeByIndexOptions AttrOptions = { };
5122   Записывает в AttrOptions.ApiVersion значение 1
5123   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBYDETAILS_COPYMEMBERATTRIBUTEBYINDEX_API_LATEST, 1)
5124   Записывает в AttrOptions.AttrIndex значение MemberAttributeIndex
5125   Записывает в AttrOptions.TargetUserId значение TargetUserId
5127   Объявляет — EOS_Lobby_Attribute* Attribute = NULL;
5128   Объявляет — EOS_EResult ResultCode = EOS_LobbyDetails_CopyMemberAttributeByIndex(LobbyDetails.LobbyDetailsHandle, &AttrOptions, &Attribute);
5129   Если (ResultCode == EOS_EResult::EOS_Success)
5131     Объявляет — FString Key = Attribute->Data->Key;
5133     Объявляет — FOnlineSessionSetting Setting;
5134     Выбор ветви — switch (Attribute->Data->ValueType)
5136       Ветка EOS_ESessionAttributeType::EOS_SAT_Boolean
5138         Вызывает Setting.Data.SetValue(Attribute->Data->Value.AsBool == EOS_TRUE)
5139         Выходит из ближайшего цикла или switch — break;
5141       Ветка EOS_ESessionAttributeType::EOS_SAT_Int64
5143         Вызывает Setting.Data.SetValue(int64(Attribute->Data->Value.AsInt64))
5144         Выходит из ближайшего цикла или switch — break;
5146       Ветка EOS_ESessionAttributeType::EOS_SAT_Double
5148         Вызывает Setting.Data.SetValue(Attribute->Data->Value.AsDouble)
5149         Выходит из ближайшего цикла или switch — break;
5151       Ветка EOS_ESessionAttributeType::EOS_SAT_String
5153         Вызывает Setting.Data.SetValue(UTF8_TO_TCHAR(Attribute->Data->Value.AsUtf8))
5154         Выходит из ближайшего цикла или switch — break;
5158     Если (OutSessionSettings.Contains(FName(Key)))
5160       Записывает в OutSessionSettings[FName(Key)] значение Setting
5162     Иначе
5164       Вызывает OutSessionSettings.Add(FName(Key), Setting)
```

<a id="sym-553096"></a>

## FOnlineSessionEOS::HandleSessionExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.cpp, строка 5170 · function

```
bool FOnlineSessionEOS::HandleSessionExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 5170–5203

```
5172 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5173   Объявляет — bool bWasHandled = true;
5175   Если (FParse::Command(&Cmd, TEXT("FindFriendSession")))
5177     Объявляет — int LocalUserNum = 0;
5178     Вызывает FParse::Value(Cmd, TEXT("LocalUserNum="), LocalUserNum)
5180     Объявляет — FString FriendListName;
5181     Вызывает FParse::Value(Cmd, TEXT("FriendListName="), FriendListName)
5183     Объявляет — int FriendIndex = 0;
5184     Вызывает FParse::Value(Cmd, TEXT("FriendIndex="), FriendIndex)
5186     Объявляет — TArray<TSharedRef<FOnlineFriend>> FriendList;
5187     Вызывает EOSSubsystem->UserManager->GetFriendsList(LocalUserNum, FriendListName, FriendList)
5188     Если (FriendList.Num() > FriendIndex)
5190       Объявляет — const TSharedRef<FOnlineFriend>& Friend = FriendList[FriendIndex];
5191       Вызывает FindFriendSession(LocalUserNum, *Friend->GetUserId())
5194   Иначе
5196     Записывает в bWasHandled значение false
5199   Возвращает bWasHandled
5200   Ветка препроцессора — #else
5201     Возвращает false
```

<a id="sym-553097"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 19 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdEOSSession,EOS_SESSION_ID)
```

[Одноимённые определения макроса](macros.md#macro-1858)

<a id="sym-553098"></a>

## TEMP_UNIQUENETIDSTRING_SUBCLASS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 20 · prototype

```
TEMP_UNIQUENETIDSTRING_SUBCLASS(FUniqueNetIdEOSLobby,EOS_LOBBY_ID)
```

[Одноимённые определения макроса](macros.md#macro-1858)

<a id="sym-553099"></a>

## FSessionSearchEOS::FSessionSearchEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 26 · function

```
FSessionSearchEOS::FSessionSearchEOS(EOS_HSessionSearch InSearchHandle)
```

AST · строки 26–29

```
27 Инициализирует — : SearchHandle(InSearchHandle)
28 Пустое тело функции.
```

<a id="sym-553100"></a>

## FSessionSearchEOS::~FSessionSearchEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 31 · function

```
FSessionSearchEOS::~FSessionSearchEOS()
```

Передаёт управление EOS_SessionSearch_Release с аргументами SearchHandle. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает EOS_SessionSearch_Release(SearchHandle)
```

<a id="sym-553101"></a>

## FOnlineSessionEOS::FOnlineSessionEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 45 · prototype

```
FOnlineSessionEOS::FOnlineSessionEOS()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553102"></a>

## FOnlineSessionEOS::~FOnlineSessionEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 46 · prototype

```
FOnlineSessionEOS::~FOnlineSessionEOS()
```

[Разбор связанной реализации](symbols-0553.md#sym-552873)

<a id="sym-553103"></a>

## FOnlineSessionEOS::CreateSessionIdFromString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 48 · prototype

```
FUniqueNetIdPtr FOnlineSessionEOS::CreateSessionIdFromString(const FString & SessionIdStr)
```

[Разбор связанной реализации](symbols-0554.md#sym-553056)

<a id="sym-553104"></a>

## FOnlineSessionEOS::GetNamedSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 50 · function

```
FNamedOnlineSession * FOnlineSessionEOS::GetNamedSession(FName SessionName)
```

AST · строки 50–61

```
52 Объявляет — FScopeLock ScopeLock(&SessionLock);
53 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
55   Если (Sessions[SearchIndex].SessionName == SessionName)
57     Возвращает &Sessions[SearchIndex]
60 Возвращает nullptr
```

<a id="sym-553105"></a>

## FOnlineSessionEOS::RemoveNamedSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 63 · function

```
void FOnlineSessionEOS::RemoveNamedSession(FName SessionName)
```

AST · строки 63–74

```
65 Объявляет — FScopeLock ScopeLock(&SessionLock);
66 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
68   Если (Sessions[SearchIndex].SessionName == SessionName)
70     Вызывает Sessions.RemoveAtSwap(SearchIndex)
71     Завершает вызов без значения
```

<a id="sym-553106"></a>

## FOnlineSessionEOS::GetSessionState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 76 · function

```
EOnlineSessionState::Type FOnlineSessionEOS::GetSessionState(FName SessionName) const
```

AST · строки 76–88

```
78 Объявляет — FScopeLock ScopeLock(&SessionLock);
79 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
81   Если (Sessions[SearchIndex].SessionName == SessionName)
83     Возвращает Sessions[SearchIndex].SessionState
87 Возвращает EOnlineSessionState::NoSession
```

<a id="sym-553107"></a>

## FOnlineSessionEOS::HasPresenceSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 90 · function

```
bool FOnlineSessionEOS::HasPresenceSession()
```

AST · строки 90–102

```
92 Объявляет — FScopeLock ScopeLock(&SessionLock);
93 Цикл — for (int32 SearchIndex = 0; SearchIndex < Sessions.Num(); SearchIndex++)
95   Если (Sessions[SearchIndex].SessionSettings.bUsesPresence)
97     Возвращает true
101 Возвращает false
```

<a id="sym-553108"></a>

## FOnlineSessionEOS::CreateSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 107 · prototype

```
bool FOnlineSessionEOS::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552924)

Комментарий исходника

```
The BucketId for the session can be specified via adding a custom session setting with the key OSSEOS_BUCKET_ID_ATTRIBUTE_KEY. A default value will be used otherwise
```

<a id="sym-553109"></a>

## FOnlineSessionEOS::CreateSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 109 · prototype

```
bool FOnlineSessionEOS::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552926)

Комментарий исходника

```
The BucketId for the session can be specified via adding a custom session setting with the key OSSEOS_BUCKET_ID_ATTRIBUTE_KEY. A default value will be used otherwise
```

<a id="sym-553110"></a>

## FOnlineSessionEOS::StartSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 110 · prototype

```
bool FOnlineSessionEOS::StartSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0553.md#sym-552944)

<a id="sym-553111"></a>

## FOnlineSessionEOS::UpdateSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 111 · prototype

```
bool FOnlineSessionEOS::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=true)
```

[Разбор связанной реализации](symbols-0553.md#sym-552951)

<a id="sym-553112"></a>

## FOnlineSessionEOS::EndSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 112 · prototype

```
bool FOnlineSessionEOS::EndSession(FName SessionName)
```

[Разбор связанной реализации](symbols-0553.md#sym-552957)

<a id="sym-553113"></a>

## FOnlineSessionEOS::DestroySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 113 · prototype

```
bool FOnlineSessionEOS::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0553.md#sym-552962)

<a id="sym-553114"></a>

## FOnlineSessionEOS::IsPlayerInSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 114 · prototype

```
bool FOnlineSessionEOS::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552970)

<a id="sym-553115"></a>

## FOnlineSessionEOS::StartMatchmaking

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 115 · prototype

```
bool FOnlineSessionEOS::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552971)

<a id="sym-553116"></a>

## FOnlineSessionEOS::CancelMatchmaking

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 116 · prototype

```
bool FOnlineSessionEOS::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

[Разбор связанной реализации](symbols-0553.md#sym-552973)

<a id="sym-553117"></a>

## FOnlineSessionEOS::CancelMatchmaking

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 117 · prototype

```
bool FOnlineSessionEOS::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

[Разбор связанной реализации](symbols-0553.md#sym-552975)

<a id="sym-553118"></a>

## FOnlineSessionEOS::FindSessions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 119 · prototype

```
bool FOnlineSessionEOS::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552977)

Комментарий исходника

```
The BucketId to be used in the search can be specified via adding a custom search filter with the key OSSEOS_BUCKET_ID_ATTRIBUTE_KEY. A default value will be used otherwise
```

<a id="sym-553119"></a>

## FOnlineSessionEOS::FindSessions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 121 · prototype

```
bool FOnlineSessionEOS::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552978)

Комментарий исходника

```
The BucketId to be used in the search can be specified via adding a custom search filter with the key OSSEOS_BUCKET_ID_ATTRIBUTE_KEY. A default value will be used otherwise
```

<a id="sym-553120"></a>

## FOnlineSessionEOS::FindSessionById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 122 · prototype

```
bool FOnlineSessionEOS::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0553.md#sym-552979)

<a id="sym-553121"></a>

## FOnlineSessionEOS::CancelFindSessions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 123 · prototype

```
bool FOnlineSessionEOS::CancelFindSessions()
```

[Разбор связанной реализации](symbols-0553.md#sym-552996)

<a id="sym-553122"></a>

## FOnlineSessionEOS::PingSearchResults

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 124 · prototype

```
bool FOnlineSessionEOS::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

[Разбор связанной реализации](symbols-0554.md#sym-553021)

<a id="sym-553123"></a>

## FOnlineSessionEOS::JoinSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 125 · prototype

```
bool FOnlineSessionEOS::JoinSession(int32 PlayerNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0553.md#sym-552998)

<a id="sym-553124"></a>

## FOnlineSessionEOS::JoinSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 126 · prototype

```
bool FOnlineSessionEOS::JoinSession(const FUniqueNetId & PlayerId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

[Разбор связанной реализации](symbols-0553.md#sym-553000)

<a id="sym-553125"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 127 · prototype

```
bool FOnlineSessionEOS::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0554.md#sym-553005)

<a id="sym-553126"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 128 · prototype

```
bool FOnlineSessionEOS::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0554.md#sym-553008)

<a id="sym-553127"></a>

## FOnlineSessionEOS::FindFriendSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 129 · prototype

```
bool FOnlineSessionEOS::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

[Разбор связанной реализации](symbols-0554.md#sym-553009)

<a id="sym-553128"></a>

## FOnlineSessionEOS::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 130 · prototype

```
bool FOnlineSessionEOS::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0554.md#sym-553017)

<a id="sym-553129"></a>

## FOnlineSessionEOS::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 131 · prototype

```
bool FOnlineSessionEOS::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

[Разбор связанной реализации](symbols-0554.md#sym-553018)

<a id="sym-553130"></a>

## FOnlineSessionEOS::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 132 · prototype

```
bool FOnlineSessionEOS::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0554.md#sym-553019)

<a id="sym-553131"></a>

## FOnlineSessionEOS::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 133 · prototype

```
bool FOnlineSessionEOS::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

[Разбор связанной реализации](symbols-0554.md#sym-553020)

<a id="sym-553132"></a>

## FOnlineSessionEOS::GetResolvedConnectString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 134 · prototype

```
bool FOnlineSessionEOS::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType)
```

[Разбор связанной реализации](symbols-0554.md#sym-553023)

<a id="sym-553133"></a>

## FOnlineSessionEOS::GetResolvedConnectString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 135 · prototype

```
bool FOnlineSessionEOS::GetResolvedConnectString(const FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0554.md#sym-553024)

<a id="sym-553134"></a>

## FOnlineSessionEOS::GetSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 136 · prototype

```
FOnlineSessionSettings * FOnlineSessionEOS::GetSessionSettings(FName SessionName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553025)

<a id="sym-553135"></a>

## FOnlineSessionEOS::GetVoiceChatRoomName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 137 · prototype

```
FString FOnlineSessionEOS::GetVoiceChatRoomName(int32 LocalUserNum,const FName & SessionName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553057)

<a id="sym-553136"></a>

## FOnlineSessionEOS::RegisterPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 138 · prototype

```
bool FOnlineSessionEOS::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

[Разбор связанной реализации](symbols-0554.md#sym-553030)

<a id="sym-553137"></a>

## FOnlineSessionEOS::RegisterPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 139 · prototype

```
bool FOnlineSessionEOS::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

[Разбор связанной реализации](symbols-0554.md#sym-553031)

<a id="sym-553138"></a>

## FOnlineSessionEOS::UnregisterPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 140 · prototype

```
bool FOnlineSessionEOS::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553034)

<a id="sym-553139"></a>

## FOnlineSessionEOS::UnregisterPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 141 · prototype

```
bool FOnlineSessionEOS::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

[Разбор связанной реализации](symbols-0554.md#sym-553035)

<a id="sym-553140"></a>

## FOnlineSessionEOS::RegisterLocalPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 142 · prototype

```
void FOnlineSessionEOS::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553050)

<a id="sym-553141"></a>

## FOnlineSessionEOS::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 143 · prototype

```
void FOnlineSessionEOS::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553051)

<a id="sym-553142"></a>

## FOnlineSessionEOS::RemovePlayerFromSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 144 · prototype

```
void FOnlineSessionEOS::RemovePlayerFromSession(int32 LocalUserNum,FName SessionName,const FUniqueNetId & TargetPlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553052)

<a id="sym-553143"></a>

## FOnlineSessionEOS::GetNumSessions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 145 · prototype

```
int32 FOnlineSessionEOS::GetNumSessions()
```

[Разбор связанной реализации](symbols-0554.md#sym-553048)

<a id="sym-553144"></a>

## FOnlineSessionEOS::DumpSessionState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 146 · prototype

```
void FOnlineSessionEOS::DumpSessionState()
```

[Разбор связанной реализации](symbols-0554.md#sym-553049)

<a id="sym-553145"></a>

## FOnlineSessionEOS::FOnlineSessionEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 161 · function

```
FOnlineSessionEOS::FOnlineSessionEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 161–166

```
162 Инициализирует — : CurrentSessionSearch(nullptr) , SessionSearchStartInSeconds(0) , EOSSubsystem(InSubsystem)
165 Пустое тело функции.
```

<a id="sym-553146"></a>

## FOnlineSessionEOS::Tick

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 171 · prototype

```
void FOnlineSessionEOS::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0554.md#sym-553038)

Комментарий исходника

```
Session tick for various background tasks
```

<a id="sym-553147"></a>

## FOnlineSessionEOS::AddNamedSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 174 · function

```
class:FNamedOnlineSession * FOnlineSessionEOS::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 174–178

```
176 Объявляет — FScopeLock ScopeLock(&SessionLock);
177 Возвращает new (Sessions) FNamedOnlineSession(SessionName, SessionSettings)
```

<a id="sym-553148"></a>

## FOnlineSessionEOS::AddNamedSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 180 · function

```
class:FNamedOnlineSession * FOnlineSessionEOS::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

AST · строки 180–184

```
182 Объявляет — FScopeLock ScopeLock(&SessionLock);
183 Возвращает new (Sessions) FNamedOnlineSession(SessionName, Session)
```

<a id="sym-553149"></a>

## FOnlineSessionEOS::CheckPendingSessionInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 186 · prototype

```
void FOnlineSessionEOS::CheckPendingSessionInvite()
```

Реализация для этой записи пока не установлена.

<a id="sym-553150"></a>

## FOnlineSessionEOS::UpdateOrAddLobbyMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 188 · prototype

```
void FOnlineSessionEOS::UpdateOrAddLobbyMember(const FUniqueNetIdEOSLobbyRef & LobbyNetId,const FUniqueNetIdEOSRef & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553027)

<a id="sym-553151"></a>

## FOnlineSessionEOS::AddOnlineSessionMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 189 · prototype

```
bool FOnlineSessionEOS::AddOnlineSessionMember(FName SessionName,const FUniqueNetIdRef & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553028)

<a id="sym-553152"></a>

## FOnlineSessionEOS::RemoveOnlineSessionMember

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 190 · prototype

```
bool FOnlineSessionEOS::RemoveOnlineSessionMember(FName SessionName,const FUniqueNetIdRef & PlayerId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553029)

<a id="sym-553153"></a>

## FOnlineSessionEOS::RegisterLocalPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 192 · prototype

```
void FOnlineSessionEOS::RegisterLocalPlayers(class FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553026)

<a id="sym-553154"></a>

## FOnlineSessionEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 194 · prototype

```
void FOnlineSessionEOS::Init()
```

[Разбор связанной реализации](symbols-0553.md#sym-552874)

<a id="sym-553155"></a>

## FOnlineSessionEOS::HandleSessionExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 196 · prototype

```
bool FOnlineSessionEOS::HandleSessionExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553096)

<a id="sym-553156"></a>

## FOnlineSessionEOS::CreateLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 212 · prototype

```
uint32 FOnlineSessionEOS::CreateLobbySession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553062)

<a id="sym-553157"></a>

## FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 213 · prototype

```
void FOnlineSessionEOS::OnCreateLobbySessionUpdateComplete(FName SessionName,bool bWasSuccessful,int32 HostingPlayerNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553064)

<a id="sym-553158"></a>

## FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 214 · prototype

```
void FOnlineSessionEOS::DestroyLobbySessionOnCreationUpdateError(int32 LocalUserNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553065)

<a id="sym-553159"></a>

## FOnlineSessionEOS::FindLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 215 · prototype

```
uint32 FOnlineSessionEOS::FindLobbySession(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553083)

<a id="sym-553160"></a>

## FOnlineSessionEOS::StartLobbySearch

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 216 · prototype

```
void FOnlineSessionEOS::StartLobbySearch(int32 SearchingPlayerNum,EOS_HLobbySearch LobbySearchHandle,const TSharedRef<FOnlineSessionSearch> & SearchSettings,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553085)

<a id="sym-553161"></a>

## FOnlineSessionEOS::JoinLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 217 · prototype

```
uint32 FOnlineSessionEOS::JoinLobbySession(int32 PlayerNum,FNamedOnlineSession * Session,const FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0554.md#sym-553067)

<a id="sym-553162"></a>

## FOnlineSessionEOS::UpdateLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 218 · prototype

```
uint32 FOnlineSessionEOS::UpdateLobbySession(FNamedOnlineSession * Session,const FOnUpdateSessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553075)

<a id="sym-553163"></a>

## FOnlineSessionEOS::StartLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 219 · prototype

```
uint32 FOnlineSessionEOS::StartLobbySession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552949)

<a id="sym-553164"></a>

## FOnlineSessionEOS::EndLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 220 · prototype

```
uint32 FOnlineSessionEOS::EndLobbySession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553079)

<a id="sym-553165"></a>

## FOnlineSessionEOS::DestroyLobbySession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 221 · prototype

```
uint32 FOnlineSessionEOS::DestroyLobbySession(int32 LocalUserNum,FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553081)

<a id="sym-553166"></a>

## FOnlineSessionEOS::SendLobbyInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 222 · prototype

```
bool FOnlineSessionEOS::SendLobbyInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553013)

<a id="sym-553167"></a>

## FOnlineSessionEOS::OnLobbyUpdateReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 240 · prototype

```
void FOnlineSessionEOS::OnLobbyUpdateReceived(const EOS_LobbyId & LobbyId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552902)

<a id="sym-553168"></a>

## FOnlineSessionEOS::OnLobbyMemberUpdateReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 241 · prototype

```
void FOnlineSessionEOS::OnLobbyMemberUpdateReceived(const EOS_LobbyId & LobbyId,const EOS_ProductUserId & TargetUserId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552904)

<a id="sym-553169"></a>

## FOnlineSessionEOS::OnMemberStatusReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 242 · prototype

```
void FOnlineSessionEOS::OnMemberStatusReceived(const EOS_LobbyId & LobbyId,const EOS_ProductUserId & TargetUserId,EOS_ELobbyMemberStatus CurrentStatus)
```

[Разбор связанной реализации](symbols-0553.md#sym-552906)

<a id="sym-553170"></a>

## FOnlineSessionEOS::OnLobbyInviteReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 243 · prototype

```
void FOnlineSessionEOS::OnLobbyInviteReceived(const EOS_Lobby_LobbyInviteReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552914)

<a id="sym-553171"></a>

## FOnlineSessionEOS::OnLobbyInviteAccepted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 244 · prototype

```
void FOnlineSessionEOS::OnLobbyInviteAccepted(const EOS_Lobby_LobbyInviteAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552917)

<a id="sym-553172"></a>

## FOnlineSessionEOS::OnJoinLobbyAccepted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 245 · prototype

```
void FOnlineSessionEOS::OnJoinLobbyAccepted(const EOS_Lobby_JoinLobbyAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552920)

<a id="sym-553173"></a>

## FOnlineSessionEOS::OnLeaveLobbyRequested

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 246 · prototype

```
void FOnlineSessionEOS::OnLeaveLobbyRequested(const EOS_Lobby_LeaveLobbyRequestedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552923)

<a id="sym-553174"></a>

## FOnlineSessionEOS::SetLobbyPermissionLevel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 249 · prototype

```
void FOnlineSessionEOS::SetLobbyPermissionLevel(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553069)

Комментарий исходника

```
Methods to update an API Lobby from an OSS Lobby
```

<a id="sym-553175"></a>

## FOnlineSessionEOS::SetLobbyMaxMembers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 250 · prototype

```
void FOnlineSessionEOS::SetLobbyMaxMembers(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553070)

<a id="sym-553176"></a>

## FOnlineSessionEOS::SetLobbyAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 251 · prototype

```
void FOnlineSessionEOS::SetLobbyAttributes(EOS_HLobbyModification LobbyModificationHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553073)

<a id="sym-553177"></a>

## FOnlineSessionEOS::AddLobbyAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 252 · prototype

```
void FOnlineSessionEOS::AddLobbyAttribute(EOS_HLobbyModification LobbyModificationHandle,const EOS_Lobby_AttributeData * Attribute)
```

[Разбор связанной реализации](symbols-0554.md#sym-553071)

<a id="sym-553178"></a>

## FOnlineSessionEOS::SetLobbyMemberAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 253 · prototype

```
void FOnlineSessionEOS::SetLobbyMemberAttributes(EOS_HLobbyModification LobbyModificationHandle,FUniqueNetIdRef LobbyMemberId,FNamedOnlineSession & Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553074)

<a id="sym-553179"></a>

## FOnlineSessionEOS::AddLobbyMemberAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 254 · prototype

```
void FOnlineSessionEOS::AddLobbyMemberAttribute(EOS_HLobbyModification LobbyModificationHandle,const EOS_Lobby_AttributeData * Attribute)
```

[Разбор связанной реализации](symbols-0554.md#sym-553072)

<a id="sym-553180"></a>

## FOnlineSessionEOS::CopyLobbyData

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 258 · prototype

```
void FOnlineSessionEOS::CopyLobbyData(const TSharedRef<FLobbyDetailsEOS> & LobbyDetails,EOS_LobbyDetails_Info * LobbyDetailsInfo,FOnlineSession & OutSession,bool bCopyMemberData,FOnCopyLobbyDataCompleteCallback && Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553090)

<a id="sym-553181"></a>

## FOnlineSessionEOS::CopyLobbyAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 259 · prototype

```
void FOnlineSessionEOS::CopyLobbyAttributes(const FLobbyDetailsEOS & LobbyDetails,FOnlineSession & OutSession)
```

[Разбор связанной реализации](symbols-0554.md#sym-553094)

<a id="sym-553182"></a>

## FOnlineSessionEOS::CopyLobbyMemberAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 260 · prototype

```
void FOnlineSessionEOS::CopyLobbyMemberAttributes(const FLobbyDetailsEOS & LobbyDetails,const EOS_ProductUserId & TargetUserId,FSessionSettings & OutSessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553095)

<a id="sym-553183"></a>

## FOnlineSessionEOS::AddLobbySearchAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 263 · prototype

```
void FOnlineSessionEOS::AddLobbySearchAttribute(EOS_HLobbySearch LobbySearchHandle,const EOS_Lobby_AttributeData * Attribute,EOS_EOnlineComparisonOp ComparisonOp)
```

[Разбор связанной реализации](symbols-0553.md#sym-552982)

Комментарий исходника

```
Lobby search
```

<a id="sym-553184"></a>

## FOnlineSessionEOS::AddLobbySearchResult

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 264 · prototype

```
void FOnlineSessionEOS::AddLobbySearchResult(const TSharedRef<FLobbyDetailsEOS> & LobbyDetails,const TSharedRef<FOnlineSessionSearch> & SearchSettings,FOnCopyLobbyDataCompleteCallback && Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553088)

<a id="sym-553185"></a>

## FOnlineSessionEOS::RegisterSessionNotifications

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 269 · prototype

```
void FOnlineSessionEOS::RegisterSessionNotifications()
```

[Разбор связанной реализации](symbols-0553.md#sym-552879)

<a id="sym-553186"></a>

## FOnlineSessionEOS::OnSessionInviteReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 270 · prototype

```
void FOnlineSessionEOS::OnSessionInviteReceived(const EOS_Sessions_SessionInviteReceivedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552884)

<a id="sym-553187"></a>

## FOnlineSessionEOS::OnSessionInviteAccepted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 271 · prototype

```
void FOnlineSessionEOS::OnSessionInviteAccepted(const EOS_Sessions_SessionInviteAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552887)

<a id="sym-553188"></a>

## FOnlineSessionEOS::OnJoinSessionAccepted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 272 · prototype

```
void FOnlineSessionEOS::OnJoinSessionAccepted(const EOS_Sessions_JoinSessionAcceptedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552890)

<a id="sym-553189"></a>

## FOnlineSessionEOS::OnLeaveSessionRequested

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 273 · prototype

```
void FOnlineSessionEOS::OnLeaveSessionRequested(const EOS_Sessions_LeaveSessionRequestedCallbackInfo * Data)
```

[Разбор связанной реализации](symbols-0553.md#sym-552893)

<a id="sym-553190"></a>

## FOnlineSessionEOS::RegisterLobbyNotifications

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 275 · prototype

```
void FOnlineSessionEOS::RegisterLobbyNotifications()
```

[Разбор связанной реализации](symbols-0553.md#sym-552894)

<a id="sym-553191"></a>

## FOnlineSessionEOS::GetNamedSessionFromLobbyId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 276 · prototype

```
FNamedOnlineSession * FOnlineSessionEOS::GetNamedSessionFromLobbyId(const FUniqueNetIdEOSLobby & LobbyId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552875)

<a id="sym-553192"></a>

## FOnlineSessionEOS::GetSearchResultFromLobbyId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 277 · prototype

```
FOnlineSessionSearchResult * FOnlineSessionEOS::GetSearchResultFromLobbyId(const FUniqueNetIdEOSLobby & LobbyId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552876)

<a id="sym-553193"></a>

## FOnlineSessionEOS::GetOnlineSessionFromLobbyId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 278 · prototype

```
FOnlineSession * FOnlineSessionEOS::GetOnlineSessionFromLobbyId(const FUniqueNetIdEOSLobby & LobbyId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552877)

<a id="sym-553194"></a>

## FOnlineSessionEOS::GetLobbyPermissionLevelFromSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 279 · prototype

```
EOS_ELobbyPermissionLevel FOnlineSessionEOS::GetLobbyPermissionLevelFromSessionSettings(const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553058)

<a id="sym-553195"></a>

## FOnlineSessionEOS::GetLobbyMaxMembersFromSessionSettings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 280 · prototype

```
uint32_t FOnlineSessionEOS::GetLobbyMaxMembersFromSessionSettings(const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553059)

<a id="sym-553196"></a>

## FOnlineSessionEOS::GetBucketId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 281 · prototype

```
FString FOnlineSessionEOS::GetBucketId(const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553060)

<a id="sym-553197"></a>

## FOnlineSessionEOS::GetBucketId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 282 · prototype

```
FString FOnlineSessionEOS::GetBucketId(const FOnlineSessionSearch & SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553061)

<a id="sym-553198"></a>

## FOnlineSessionEOS::CreateEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 287 · prototype

```
uint32 FOnlineSessionEOS::CreateEOSSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552941)

<a id="sym-553199"></a>

## FOnlineSessionEOS::JoinEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 288 · prototype

```
uint32 FOnlineSessionEOS::JoinEOSSession(int32 PlayerNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553002)

<a id="sym-553200"></a>

## FOnlineSessionEOS::StartEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 289 · prototype

```
uint32 FOnlineSessionEOS::StartEOSSession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552947)

<a id="sym-553201"></a>

## FOnlineSessionEOS::UpdateEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 290 · prototype

```
uint32 FOnlineSessionEOS::UpdateEOSSession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552955)

<a id="sym-553202"></a>

## FOnlineSessionEOS::EndEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 291 · prototype

```
uint32 FOnlineSessionEOS::EndEOSSession(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552960)

<a id="sym-553203"></a>

## FOnlineSessionEOS::DestroyEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 292 · prototype

```
uint32 FOnlineSessionEOS::DestroyEOSSession(FNamedOnlineSession * Session,const FOnDestroySessionCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0553.md#sym-552968)

<a id="sym-553204"></a>

## FOnlineSessionEOS::FindEOSSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 293 · prototype

```
uint32 FOnlineSessionEOS::FindEOSSession(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

[Разбор связанной реализации](symbols-0553.md#sym-552988)

<a id="sym-553205"></a>

## FOnlineSessionEOS::SendEOSSessionInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 294 · prototype

```
bool FOnlineSessionEOS::SendEOSSessionInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553015)

<a id="sym-553206"></a>

## FOnlineSessionEOS::FindEOSSessionById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 295 · prototype

```
void FOnlineSessionEOS::FindEOSSessionById(int32 SearchingPlayerNum,const FUniqueNetId & SessionId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0553.md#sym-552991)

<a id="sym-553207"></a>

## FOnlineSessionEOS::SendSessionInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 297 · prototype

```
bool FOnlineSessionEOS::SendSessionInvite(FName SessionName,EOS_ProductUserId SenderId,EOS_ProductUserId ReceiverId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553012)

<a id="sym-553208"></a>

## FOnlineSessionEOS::BeginSessionAnalytics

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 299 · prototype

```
void FOnlineSessionEOS::BeginSessionAnalytics(FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552935)

<a id="sym-553209"></a>

## FOnlineSessionEOS::EndSessionAnalytics

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 300 · prototype

```
void FOnlineSessionEOS::EndSessionAnalytics()
```

[Разбор связанной реализации](symbols-0553.md#sym-552966)

<a id="sym-553210"></a>

## FOnlineSessionEOS::AddSearchResult

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 303 · prototype

```
void FOnlineSessionEOS::AddSearchResult(const TSharedRef<FSessionDetailsEOS> & SessionHandle,const TSharedRef<FOnlineSessionSearch> & SearchSettings,FOnCopySessionDataCompleteCallback && Callback)
```

[Разбор связанной реализации](symbols-0553.md#sym-552984)

<a id="sym-553211"></a>

## FOnlineSessionEOS::AddSearchAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 304 · prototype

```
void FOnlineSessionEOS::AddSearchAttribute(EOS_HSessionSearch SearchHandle,const EOS_Sessions_AttributeData * Attribute,EOS_EOnlineComparisonOp ComparisonOp)
```

[Разбор связанной реализации](symbols-0553.md#sym-552981)

<a id="sym-553212"></a>

## FOnlineSessionEOS::CopyAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 305 · prototype

```
void FOnlineSessionEOS::CopyAttributes(const FSessionDetailsEOS & SessionHandle,FOnlineSession & OutSession)
```

[Разбор связанной реализации](symbols-0553.md#sym-552983)

<a id="sym-553213"></a>

## FOnlineSessionEOS::SetPermissionLevel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 307 · prototype

```
void FOnlineSessionEOS::SetPermissionLevel(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552928)

<a id="sym-553214"></a>

## FOnlineSessionEOS::SetMaxPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 308 · prototype

```
void FOnlineSessionEOS::SetMaxPlayers(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552929)

<a id="sym-553215"></a>

## FOnlineSessionEOS::SetInvitesAllowed

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 309 · prototype

```
void FOnlineSessionEOS::SetInvitesAllowed(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552930)

<a id="sym-553216"></a>

## FOnlineSessionEOS::SetJoinInProgress

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 310 · prototype

```
void FOnlineSessionEOS::SetJoinInProgress(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552931)

<a id="sym-553217"></a>

## FOnlineSessionEOS::AddAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 311 · prototype

```
void FOnlineSessionEOS::AddAttribute(EOS_HSessionModification SessionModHandle,const EOS_Sessions_AttributeData * Attribute)
```

[Разбор связанной реализации](symbols-0553.md#sym-552932)

<a id="sym-553218"></a>

## FOnlineSessionEOS::SetAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 312 · prototype

```
void FOnlineSessionEOS::SetAttributes(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552933)

<a id="sym-553219"></a>

## FOnlineSessionEOS::SharedSessionUpdate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 314 · prototype

```
uint32 FOnlineSessionEOS::SharedSessionUpdate(EOS_HSessionModification SessionModHandle,FNamedOnlineSession * Session,FUpdateSessionCallback * Callback)
```

[Разбор связанной реализации](symbols-0553.md#sym-552943)

<a id="sym-553220"></a>

## FOnlineSessionEOS::TickLanTasks

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 316 · prototype

```
void FOnlineSessionEOS::TickLanTasks(float DeltaTime)
```

[Разбор связанной реализации](symbols-0554.md#sym-553039)

<a id="sym-553221"></a>

## FOnlineSessionEOS::CreateLANSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 317 · prototype

```
uint32 FOnlineSessionEOS::CreateLANSession(int32 HostingPlayerNum,FNamedOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0553.md#sym-552927)

<a id="sym-553222"></a>

## FOnlineSessionEOS::JoinLANSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 318 · prototype

```
uint32 FOnlineSessionEOS::JoinLANSession(int32 PlayerNum,class FNamedOnlineSession * Session,const class FOnlineSession * SearchSession)
```

[Разбор связанной реализации](symbols-0554.md#sym-553004)

<a id="sym-553223"></a>

## FOnlineSessionEOS::FindLANSession

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 319 · prototype

```
uint32 FOnlineSessionEOS::FindLANSession()
```

[Разбор связанной реализации](symbols-0553.md#sym-552994)

<a id="sym-553224"></a>

## FOnlineSessionEOS::AppendSessionToPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 321 · prototype

```
void FOnlineSessionEOS::AppendSessionToPacket(class FNboSerializeToBufferEOS & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553040)

<a id="sym-553225"></a>

## FOnlineSessionEOS::AppendSessionSettingsToPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 322 · prototype

```
void FOnlineSessionEOS::AppendSessionSettingsToPacket(class FNboSerializeToBufferEOS & Packet,FOnlineSessionSettings * SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553041)

<a id="sym-553226"></a>

## FOnlineSessionEOS::ReadSessionFromPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 323 · prototype

```
void FOnlineSessionEOS::ReadSessionFromPacket(class FNboSerializeFromBufferEOS & Packet,class FOnlineSession * Session)
```

[Разбор связанной реализации](symbols-0554.md#sym-553043)

<a id="sym-553227"></a>

## FOnlineSessionEOS::ReadSettingsFromPacket

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 324 · prototype

```
void FOnlineSessionEOS::ReadSettingsFromPacket(class FNboSerializeFromBufferEOS & Packet,FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0554.md#sym-553044)

<a id="sym-553228"></a>

## FOnlineSessionEOS::OnValidQueryPacketReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 325 · prototype

```
void FOnlineSessionEOS::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0554.md#sym-553042)

<a id="sym-553229"></a>

## FOnlineSessionEOS::OnValidResponsePacketReceived

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 326 · prototype

```
void FOnlineSessionEOS::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength)
```

[Разбор связанной реализации](symbols-0554.md#sym-553045)

<a id="sym-553230"></a>

## FOnlineSessionEOS::OnLANSearchTimeout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 327 · prototype

```
void FOnlineSessionEOS::OnLANSearchTimeout()
```

[Разбор связанной реализации](symbols-0554.md#sym-553046)

<a id="sym-553231"></a>

## FOnlineSessionEOS::SetPortFromNetDriver

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 328 · prototype

```
void FOnlineSessionEOS::SetPortFromNetDriver(const FOnlineSubsystemEOS & Subsystem,const TSharedPtr<FOnlineSessionInfo> & SessionInfo)
```

[Разбор связанной реализации](symbols-0554.md#sym-553054)

<a id="sym-553232"></a>

## FOnlineSessionEOS::IsHost

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 329 · prototype

```
bool FOnlineSessionEOS::IsHost(const FNamedOnlineSession & Session) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553055)

<a id="sym-553233"></a>

## FOnlineSessionEOS::GetDefaultLocalUserForLobby

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSessionEOS.h, строка 331 · prototype

```
int32 FOnlineSessionEOS::GetDefaultLocalUserForLobby(const FUniqueNetIdString & SessionId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552878)

<a id="sym-553234"></a>

## FloatStatToIntStat

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 15 · function

```
int32 FloatStatToIntStat(float Value)
```

Возвращает результат FMath::TruncToInt с аргументами Value * FLOAT_STAT_SCALER. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FMath::TruncToInt(Value * FLOAT_STAT_SCALER)
```

<a id="sym-553235"></a>

## IntStatToFloatStat

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 20 · function

```
float IntStatToFloatStat(int32 Value)
```

AST · строки 20–23

```
22 Возвращает (float)Value / FLOAT_STAT_SCALER
```

<a id="sym-553236"></a>

## FOnlineStatsEOS::QueryStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 31 · function

```
void FOnlineStatsEOS::QueryStats(const FUniqueNetIdRef LocalUserId,const FUniqueNetIdRef StatsUser,const FOnlineStatsQueryUserStatsComplete & Delegate)
```

AST · строки 31–36

```
33 Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("QueryStats() without a list of stats names to query is not supported"))
34 Объявляет — const TSharedPtr<const FOnlineStatsUserStats> Result = MakeShared<const FOnlineStatsUserStats>(StatsUser);
35 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::NotImplemented), Result)
```

<a id="sym-553237"></a>

## FQueryStatsOptions::FQueryStatsOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 43 · function

```
FQueryStatsOptions::FQueryStatsOptions(const uint32 InNumStatIds)
```

AST · строки 43–59

```
43 Инициализирует — : EOS_Stats_QueryStatsOptions()
46 Записывает в ApiVersion значение 3
47 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_QUERYSTATS_API_LATEST, 3)
49 Записывает в StartTime значение EOS_STATS_TIME_UNDEFINED
50 Записывает в EndTime значение EOS_STATS_TIME_UNDEFINED
52 Вызывает PointerArray.AddZeroed(InNumStatIds)
53 Цикл — for (int32 Index = 0; Index < PointerArray.Num(); Index++)
55   Записывает в PointerArray[Index] значение new char[EOS_OSS_STRING_BUFFER_LENGTH]
57 Записывает в StatNames значение (const char**)PointerArray.GetData()
58 Записывает в StatNamesCount значение InNumStatIds
```

<a id="sym-553238"></a>

## FQueryStatsOptions::~FQueryStatsOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 61 · function

```
FQueryStatsOptions::~FQueryStatsOptions()
```

AST · строки 61–67

```
63 Цикл — for (int32 Index = 0; Index < PointerArray.Num(); Index++)
65   Операция — delete [] PointerArray[Index]
```

<a id="sym-553239"></a>

## FStatsQueryContext::FStatsQueryContext

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 80 · function

```
FStatsQueryContext::FStatsQueryContext(int32 InNumPlayerReads,const TArray<FString> & InStatNames,const FOnlineStatsQueryUsersStatsComplete & InDelegate)
```

AST · строки 80–85

```
81 Инициализирует — : NumPlayerReads(InNumPlayerReads) , StatNames(InStatNames) , Delegate(InDelegate)
84 Пустое тело функции.
```

<a id="sym-553240"></a>

## AppendStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 91 · function

```
void AppendStats(TUniqueNetIdMap<TSharedRef<FOnlineStatsUserStats>> & StatsCache,const TUniqueNetIdMap<TSharedRef<FOnlineStatsUserStats>> & StatsCacheToAppend)
```

AST · строки 91–107

```
93 Перебор — for (const TPair<FUniqueNetIdRef, TSharedRef<FOnlineStatsUserStats>>& StatsUser : StatsCacheToAppend)
95   Объявляет — TSharedRef<FOnlineStatsUserStats>* UserCachedStats = StatsCache.Find(StatsUser.Key);
96   Если (!UserCachedStats)
98     Записывает в UserCachedStats значение &StatsCache.Emplace(StatsUser.Key, MakeShared<FOnlineStatsUserStats>(StatsUser.Key))
101   Перебор — for (TPair<FString, FOnlineStatValue>& NewStat : StatsUser.Value->Stats)
103     Объявляет — FOnlineStatValue& StatToUpdate = (*UserCachedStats)->Stats.FindOrAdd(NewStat.Key);
104     Записывает в StatToUpdate значение NewStat.Value
```

<a id="sym-553241"></a>

## FOnlineStatsEOS::QueryStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 109 · function

```
void FOnlineStatsEOS::QueryStats(const FUniqueNetIdRef LocalUserId,const TArray<FUniqueNetIdRef> & StatUsers,const TArray<FString> & StatNames,const FOnlineStatsQueryUsersStatsComplete & Delegate)
```

AST · строки 109–214

```
111 Объявляет — const FUniqueNetIdEOS& LocalEOSId = FUniqueNetIdEOS::Cast(*LocalUserId);
112 Объявляет — const EOS_ProductUserId LocalEOSUserId = LocalEOSId.GetProductUserId();
113 Если (StatNames.Num() == 0)
115   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("QueryStats() without a list of stats names to query is not supported"))
116   Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::NotImplemented), TArray<TSharedRef<const FOnlineStatsUserStats>>())
117   Завершает вызов без значения
119 Если (StatUsers.Num() == 0)
121   Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("QueryStats() without a list of users to query is not supported"))
122   Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::NotImplemented), TArray<TSharedRef<const FOnlineStatsUserStats>>())
123   Завершает вызов без значения
127 Объявляет — FQueryStatsOptions Options(StatNames.Num());
128 Цикл — for (int32 Index = 0; Index < StatNames.Num(); Index++)
130   Вызывает FCStringAnsi::Strncpy(Options.PointerArray[Index], TCHAR_TO_UTF8(*StatNames[Index].ToUpper()), EOS_OSS_STRING_BUFFER_LENGTH)
133 Объявляет — int32 NumKnownUsers = 0;
135 Перебор — for (const FUniqueNetIdRef& StatUserId : StatUsers)
137   Объявляет — const FUniqueNetIdEOS& EOSId = FUniqueNetIdEOS::Cast(*StatUserId);
138   Объявляет — const EOS_ProductUserId UserId = EOSId.GetProductUserId();
139   Если (UserId == nullptr)
141     Переходит к следующей итерации — continue;
143   Операция — NumKnownUsers++
147 Объявляет — FStatsQueryContextPtr StatsQueryContext = MakeShareable(new FStatsQueryContext(NumKnownUsers, StatNames, Delegate));
149 Перебор — for (const FUniqueNetIdRef& StatUserId : StatUsers)
151   Объявляет — const FUniqueNetIdEOS& EOSId = FUniqueNetIdEOS::Cast(*StatUserId);
152   Объявляет — const EOS_ProductUserId TargetEOSUserId = EOSId.GetProductUserId();
153   Если (TargetEOSUserId == nullptr)
155     Переходит к следующей итерации — continue;
158   Записывает в Options.LocalUserId значение LocalEOSUserId
159   Записывает в Options.TargetUserId значение TargetEOSUserId
161   Объявляет — FReadStatsCallback* CallbackObj = new FReadStatsCallback(FOnlineStatsEOSWeakPtr(AsShared()));
162   Записывает в CallbackObj->CallbackLambda значение [this, StatUserId, StatsQueryContext](const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data) { StatsQueryContext->NumPlayerReads--; bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { char StatNameANSI[EOS_OSS_STRING_BUFFER_LENGTH]; EOS_Stats_CopyStatByNameOptions Options = { }; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_STATS_COPYSTATBYNAME_API_LATEST, 1); Options.TargetUserId = Data->TargetUserId; Options.Name = StatNameANSI; TSharedPtr<FOnlineStatsUserStats> UserStats = StatsCache.Emplace(StatUserId, MakeShared<FOnlineStatsUserStats>(StatUserId)); // Read each stat that we were looking for so we can mark missing ones as "empty" for (const FString& StatName : StatsQueryContext->StatNames) { FCStringAnsi::Strncpy(StatNameANSI, TCHAR_TO_UTF8(*StatName.ToUpper()), EOS_OSS_STRING_BUFFER_LENGTH); EOS_Stats_Stat* ReadStat = nullptr; if (EOS_Stats_CopyStatByName(EOSSubsystem->StatsHandle, &Options, &ReadStat) == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_STATS(VeryVerbose, TEXT("Found value for stat %s"), *StatName); UserStats->Stats.Add(StatName, FOnlineStatValue(ReadStat->Value)); EOS_Stats_Stat_Release(ReadStat); } else { // Put an empty stat in UE_LOG_ONLINE_STATS(VeryVerbose, TEXT("Value not found for stat %s, adding empty value"), *StatName); UserStats->Stats.Add(StatName, FOnlineStatValue()); } } } else { UE_LOG_ONLINE_STATS(Error, TEXT("EOS_Stats_QueryStats() for user (%s) failed with EOS result code (%s)"), *LexToString(Data->TargetUserId), *LexToString(Data->ResultCode)); } if (StatsQueryContext->NumPlayerReads <= 0) { TArray<TSharedRef<const FOnlineStatsUserStats>> OutArray; for (const TPair<FUniqueNetIdRef, TSharedRef<FOnlineStatsUserStats>>& StatsUser : StatsCache) { OutArray.Add(StatsUser.Value); } StatsQueryContext->Delegate.ExecuteIfBound(FOnlineError(StatsCache.Num() > 0), OutArray); } }
212   Вызывает EOS_Stats_QueryStats(EOSSubsystem->StatsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553242"></a>

## FOnlineStatsEOS::QueryStats::__anon91e312540102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 163 · function

```
FOnlineStatsEOS::QueryStats::__anon91e312540102(const EOS_Stats_OnQueryStatsCompleteCallbackInfo* Data)
```

Лямбда AST · строки 163–211

```
162 Захват лямбды — [this, StatUserId, StatsQueryContext]
164 Операция — StatsQueryContext->NumPlayerReads--
165 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
166 Если (bWasSuccessful)
168   Объявляет — char StatNameANSI[EOS_OSS_STRING_BUFFER_LENGTH];
169   Объявляет — EOS_Stats_CopyStatByNameOptions Options = { };
170   Записывает в Options.ApiVersion значение 1
171   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_COPYSTATBYNAME_API_LATEST, 1)
172   Записывает в Options.TargetUserId значение Data->TargetUserId
173   Записывает в Options.Name значение StatNameANSI
175   Объявляет — TSharedPtr<FOnlineStatsUserStats> UserStats = StatsCache.Emplace(StatUserId, MakeShared<FOnlineStatsUserStats>(StatUserId));
177   Перебор — for (const FString& StatName : StatsQueryContext->StatNames)
179     Вызывает FCStringAnsi::Strncpy(StatNameANSI, TCHAR_TO_UTF8(*StatName.ToUpper()), EOS_OSS_STRING_BUFFER_LENGTH)
181     Объявляет — EOS_Stats_Stat* ReadStat = nullptr;
182     Если (EOS_Stats_CopyStatByName(EOSSubsystem->StatsHandle, &Options, &ReadStat) == EOS_EResult::EOS_Success)
184       Вызывает UE_LOG_ONLINE_STATS(VeryVerbose, TEXT("Found value for stat %s"), *StatName)
186       Вызывает UserStats->Stats.Add(StatName, FOnlineStatValue(ReadStat->Value))
188       Вызывает EOS_Stats_Stat_Release(ReadStat)
190     Иначе
193       Вызывает UE_LOG_ONLINE_STATS(VeryVerbose, TEXT("Value not found for stat %s, adding empty value"), *StatName)
194       Вызывает UserStats->Stats.Add(StatName, FOnlineStatValue())
198 Иначе
200   Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("EOS_Stats_QueryStats() for user (%s) failed with EOS result code (%s)"), *LexToString(Data->TargetUserId), *LexToString(Data->ResultCode))
202 Если (StatsQueryContext->NumPlayerReads <= 0)
204   Объявляет — TArray<TSharedRef<const FOnlineStatsUserStats>> OutArray;
205   Перебор — for (const TPair<FUniqueNetIdRef, TSharedRef<FOnlineStatsUserStats>>& StatsUser : StatsCache)
207     Вызывает OutArray.Add(StatsUser.Value)
209   Вызывает StatsQueryContext->Delegate.ExecuteIfBound(FOnlineError(StatsCache.Num() > 0), OutArray)
```

<a id="sym-553243"></a>

## FOnlineStatsEOS::GetStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 216 · function

```
TSharedPtr<const FOnlineStatsUserStats> FOnlineStatsEOS::GetStats(const FUniqueNetIdRef StatsUserId) const
```

AST · строки 216–223

```
218 Если (const TSharedRef<FOnlineStatsUserStats>* const FoundStats = StatsCache.Find(StatsUserId))
220   Возвращает *FoundStats
222 Возвращает nullptr
```

<a id="sym-553244"></a>

## GetVariantValue

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 225 · function

```
int32 GetVariantValue(const FOnlineStatValue & Data)
```

AST · строки 225–279

```
227 Объявляет — int32 Value = 0;
228 Выбор ветви — switch (Data.GetType())
230   Ветка EOnlineKeyValuePairDataType::Int32
232     Вызывает Data.GetValue(Value)
233     Выходит из ближайшего цикла или switch — break;
235   Ветка EOnlineKeyValuePairDataType::UInt32
237     Объявляет — uint32 Value1 = 0;
238     Вызывает Data.GetValue(Value)
239     Записывает в Value значение (int32)Value1
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EOnlineKeyValuePairDataType::Int64
244     Объявляет — int64 Value1 = 0;
245     Вызывает Data.GetValue(Value1)
246     Записывает в Value значение (int32)Value1
247     Выходит из ближайшего цикла или switch — break;
249   Ветка EOnlineKeyValuePairDataType::UInt64
251     Объявляет — uint64 Value1 = 0;
252     Вызывает Data.GetValue(Value1)
253     Записывает в Value значение (int32)Value1
254     Выходит из ближайшего цикла или switch — break;
256   Ветка EOnlineKeyValuePairDataType::Bool
258     Объявляет — bool Value1 = false;
259     Вызывает Data.GetValue(Value1)
260     Записывает в Value значение Value1 ? 1 : 0
261     Выходит из ближайшего цикла или switch — break;
263   Ветка EOnlineKeyValuePairDataType::Float
265     Объявляет — float Value1 = 0.f;
266     Вызывает Data.GetValue(Value1)
267     Записывает в Value значение FloatStatToIntStat(Value1)
268     Выходит из ближайшего цикла или switch — break;
270   Ветка EOnlineKeyValuePairDataType::Double
272     Объявляет — double Value1 = 0.f;
273     Вызывает Data.GetValue(Value1)
274     Записывает в Value значение FloatStatToIntStat(Value1)
275     Выходит из ближайшего цикла или switch — break;
278 Возвращает Value
```

<a id="sym-553245"></a>

## FOnlineStatsEOS::WriteStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 283 · function

```
void FOnlineStatsEOS::WriteStats(EOS_ProductUserId LocalUserId,EOS_ProductUserId UserId,const FOnlineStatsUserUpdatedStats & PlayerStats)
```

AST · строки 283–329

```
285 Объявляет — TArray<EOS_Stats_IngestData> EOSData;
286 Объявляет — TArray<FTCHARToUTF8> EOSStatNamesUtf8;
288 Вызывает EOSData.AddZeroed(PlayerStats.Stats.Num())
289 Вызывает EOSStatNamesUtf8.Reserve(PlayerStats.Stats.Num())
290 Объявляет — uint32 Index = 0;
292 Перебор — for (const TPair<FString, FOnlineStatUpdate>& Stat : PlayerStats.Stats)
294   Объявляет — FString StatKeyUppercase = Stat.Key.ToUpper();
295   Вызывает EOSStatNamesUtf8.Emplace(*StatKeyUppercase)
297   Если (Stat.Key != StatKeyUppercase)
299     Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("WriteStats() stat name (%s) is not upper case. Ingest will fail if the stat name is not upper case in the Developer Portal."), *Stat.Key)
302   Объявляет — EOS_Stats_IngestData& EOSStat = EOSData[Index];
303   Записывает в EOSStat.ApiVersion значение 1
304   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTDATA_API_LATEST, 1)
305   Записывает в EOSStat.IngestAmount значение GetVariantValue(Stat.Value.GetValue())
306   Записывает в EOSStat.StatName значение EOSStatNamesUtf8.Last().Get()
308   Операция — Index++
311 Объявляет — EOS_Stats_IngestStatOptions Options = { };
312 Записывает в Options.ApiVersion значение 3
313 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_STATS_INGESTSTAT_API_LATEST, 3)
314 Записывает в Options.LocalUserId значение LocalUserId
315 Записывает в Options.TargetUserId значение UserId
316 Записывает в Options.Stats значение EOSData.GetData()
317 Записывает в Options.StatsCount значение EOSData.Num()
319 Объявляет — FWriteStatsCallback* CallbackObj = new FWriteStatsCallback(FOnlineStatsEOSWeakPtr(AsShared()));
320 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_Stats_IngestStatCompleteCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (!bWasSuccessful) { UE_LOG_ONLINE_STATS(Error, TEXT("EOS_Stats_IngestStat() failed with EOS result code (%s)"), *LexToString(Data->ResultCode)); } }
328 Вызывает EOS_Stats_IngestStat(EOSSubsystem->StatsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553246"></a>

## FOnlineStatsEOS::WriteStats::__anon91e312540202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 321 · function

```
FOnlineStatsEOS::WriteStats::__anon91e312540202(const EOS_Stats_IngestStatCompleteCallbackInfo* Data)
```

Лямбда AST · строки 321–327

```
320 Захват лямбды — [this]
322 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
323 Если (!bWasSuccessful)
325   Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("EOS_Stats_IngestStat() failed with EOS result code (%s)"), *LexToString(Data->ResultCode))
```

<a id="sym-553247"></a>

## FOnlineStatsEOS::UpdateStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 331 · function

```
void FOnlineStatsEOS::UpdateStats(const FUniqueNetIdRef LocalUserId,const TArray<FOnlineStatsUserUpdatedStats> & UpdatedUserStats,const FOnlineStatsUpdateStatsComplete & Delegate)
```

AST · строки 331–369

```
333 Объявляет — EOS_ProductUserId UserId = nullptr;
334 Если (!IsRunningDedicatedServer())
336   Объявляет — const FUniqueNetIdEOS& EOSId = FUniqueNetIdEOS::Cast(*LocalUserId);
337   Записывает в UserId значение EOSId.GetProductUserId()
338   Если (UserId == nullptr)
340     Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("UpdateStats() failed for unknown player (%s)"), *EOSId.ToDebugString())
341     Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::InvalidCreds))
342     Завершает вызов без значения
346 Если (UpdatedUserStats.Num() == 0 )
348   Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("UpdateStats() failed for player due to no user stats being specified"))
349   Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::InvalidParams))
350   Завершает вызов без значения
354 Перебор — for (const FOnlineStatsUserUpdatedStats& StatsUpdate : UpdatedUserStats)
356   Объявляет — const FUniqueNetIdEOS& AccountEOSId = FUniqueNetIdEOS::Cast(*StatsUpdate.Account);
357   Объявляет — const EOS_ProductUserId StatsUser = AccountEOSId.GetProductUserId();
358   Если (StatsUser != nullptr)
360     Вызывает WriteStats(UserId, StatsUser, StatsUpdate)
362   Иначе
364     Вызывает UE_LOG_ONLINE_STATS(Error, TEXT("UpdateStats() failed for unknown player (%s)"), *StatsUpdate.Account->ToDebugString())
368 Вызывает Delegate.ExecuteIfBound(FOnlineError(EOnlineErrorResult::Success))
```

<a id="sym-553248"></a>

## FOnlineStatsEOS::ResetStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.cpp, строка 372 · function

```
void FOnlineStatsEOS::ResetStats(const FUniqueNetIdRef StatsUserId)
```

AST · строки 372–375

```
374 Вызывает UE_LOG_ONLINE_STATS(Warning, TEXT("ResetStats() is not supported"))
```

<a id="sym-553249"></a>

## FOnlineStatsEOS::FOnlineStatsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 21 · prototype

```
FOnlineStatsEOS::FOnlineStatsEOS()
```

Явное объявление · строки 21–21

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553250"></a>

## FOnlineStatsEOS::~FOnlineStatsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 22 · prototype

```
FOnlineStatsEOS::~FOnlineStatsEOS()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553251"></a>

## FOnlineStatsEOS::QueryStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 25 · prototype

```
void FOnlineStatsEOS::QueryStats(const FUniqueNetIdRef LocalUserId,const FUniqueNetIdRef StatsUser,const FOnlineStatsQueryUserStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553236)

Комментарий исходника

```
IOnlineStats Interface
```

<a id="sym-553252"></a>

## FOnlineStatsEOS::QueryStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 26 · prototype

```
void FOnlineStatsEOS::QueryStats(const FUniqueNetIdRef LocalUserId,const TArray<FUniqueNetIdRef> & StatUsers,const TArray<FString> & StatNames,const FOnlineStatsQueryUsersStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553241)

<a id="sym-553253"></a>

## FOnlineStatsEOS::GetStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 27 · prototype

```
TSharedPtr<const FOnlineStatsUserStats> FOnlineStatsEOS::GetStats(const FUniqueNetIdRef StatsUserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553243)

<a id="sym-553254"></a>

## FOnlineStatsEOS::UpdateStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 28 · prototype

```
void FOnlineStatsEOS::UpdateStats(const FUniqueNetIdRef LocalUserId,const TArray<FOnlineStatsUserUpdatedStats> & UpdatedUserStats,const FOnlineStatsUpdateStatsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553247)

<a id="sym-553255"></a>

## FOnlineStatsEOS::ResetStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 30 · prototype

```
void FOnlineStatsEOS::ResetStats(const FUniqueNetIdRef StatsUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553248)

<a id="sym-553256"></a>

## FOnlineStatsEOS::FOnlineStatsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 34 · function

```
FOnlineStatsEOS::FOnlineStatsEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 34–37

```
35 Инициализирует — : EOSSubsystem(InSubsystem)
36 Пустое тело функции.
```

<a id="sym-553257"></a>

## FOnlineStatsEOS::WriteStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStatsEOS.h, строка 40 · prototype

```
void FOnlineStatsEOS::WriteStats(EOS_ProductUserId LocalUserId,EOS_ProductUserId UserId,const FOnlineStatsUserUpdatedStats & PlayerStats)
```

[Разбор связанной реализации](symbols-0554.md#sym-553245)

<a id="sym-553258"></a>

## FOnlineStoreEOS::FOnlineStoreEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 18 · function

```
FOnlineStoreEOS::FOnlineStoreEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 18–22

```
19 Инициализирует — : EOSSubsystem(InSubsystem)
21 Вызывает check(EOSSubsystem != nullptr)
```

<a id="sym-553259"></a>

## FOnlineStoreEOS::QueryCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 24 · function

```
void FOnlineStoreEOS::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 24–27

```
26 Вызывает Delegate.ExecuteIfBound(false, TEXT("QueryCategories Not Implemented"))
```

<a id="sym-553260"></a>

## FOnlineStoreEOS::GetCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 29 · function

```
void FOnlineStoreEOS::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Передаёт управление OutCategories.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает OutCategories.Reset()
```

<a id="sym-553261"></a>

## FOnlineStoreEOS::QueryOffersByFilter

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 34 · function

```
void FOnlineStoreEOS::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

Передаёт управление QueryOffers с аргументами UserId, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает QueryOffers(UserId, Delegate)
```

<a id="sym-553262"></a>

## FOnlineStoreEOS::QueryOffersById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 39 · function

```
void FOnlineStoreEOS::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

Передаёт управление QueryOffers с аргументами UserId, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает QueryOffers(UserId, Delegate)
```

<a id="sym-553263"></a>

## FOnlineStoreEOS::QueryOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 46 · function

```
void FOnlineStoreEOS::QueryOffers(const FUniqueNetId & UserId,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 46–133

```
48 Если (CachedOfferIds.Num() && CachedOffers.Num())
50   Вызывает Delegate.ExecuteIfBound(true, CachedOfferIds, TEXT("Returning cached offers"))
51   Завершает вызов без значения
53 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
54 Объявляет — const EOS_EpicAccountId AccountId = UserEOSId.GetEpicAccountId();
55 Если (AccountId == nullptr)
57   Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), TEXT("Can't query offers for a null user"))
58   Завершает вызов без значения
61 Вызывает CachedOfferIds.Reset()
62 Вызывает CachedOffers.Reset()
64 Объявляет — EOS_Ecom_QueryOffersOptions Options = { };
65 Записывает в Options.ApiVersion значение 1
66 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_QUERYOFFERS_API_LATEST, 1)
67 Записывает в Options.LocalUserId значение AccountId
69 Объявляет — FQueryOffersCallback* CallbackObj = new FQueryOffersCallback(FOnlineStoreEOSWeakPtr(AsShared()));
70 Записывает в CallbackObj->CallbackLambda значение [this, OnComplete = FOnQueryOnlineStoreOffersComplete(Delegate)](const EOS_Ecom_QueryOffersCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (Result != EOS_EResult::EOS_Success) { OnComplete.ExecuteIfBound(false, CachedOfferIds, LexToString(Data->ResultCode)); return; } EOS_Ecom_GetOfferCountOptions CountOptions = { }; CountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETOFFERCOUNT_API_LATEST, 1); CountOptions.LocalUserId = Data->LocalUserId; uint32 OfferCount = EOS_Ecom_GetOfferCount(EOSSubsystem->EcomHandle, &CountOptions); EOS_Ecom_CopyOfferByIndexOptions OfferOptions = { }; OfferOptions.ApiVersion = 3; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYOFFERBYINDEX_API_LATEST, 3); OfferOptions.LocalUserId = Data->LocalUserId; // Iterate and parse the offer list for (uint32 OfferIndex = 0; OfferIndex < OfferCount; OfferIndex++) { EOS_Ecom_CatalogOffer* Offer = nullptr; OfferOptions.OfferIndex = OfferIndex; EOS_EResult OfferResult = EOS_Ecom_CopyOfferByIndex(EOSSubsystem->EcomHandle, &OfferOptions, &Offer); if (OfferResult != EOS_EResult::EOS_Success) { continue; } FOnlineStoreOfferRef OfferRef(new FOnlineStoreOffer()); OfferRef->OfferId = Offer->Id; OfferRef->Title = FText::FromString(Offer->TitleText); OfferRef->Description = FText::FromString(Offer->DescriptionText); OfferRef->LongDescription = FText::FromString(Offer->LongDescriptionText); OfferRef->ExpirationDate = FDateTime(Offer->ExpirationTimestamp); OfferRef->CurrencyCode = Offer->CurrencyCode; if (Offer->PriceResult == EOS_EResult::EOS_Success) { #if EOS_ECOM_CATALOGOFFER_API_LATEST >= 3 OfferRef->RegularPrice = Offer->OriginalPrice64; OfferRef->NumericPrice = Offer->CurrentPrice64; #else OfferRef->RegularPrice = Offer->OriginalPrice; OfferRef->NumericPrice = Offer->CurrentPrice; #endif OfferRef->DiscountType = Offer->DiscountPercentage == 100 ? EOnlineStoreOfferDiscountType::NotOnSale : EOnlineStoreOfferDiscountType::DiscountAmount; } OfferRef->RegularPriceText = FText::AsCurrencyBase(OfferRef->RegularPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint); OfferRef->PriceText = FText::AsCurrencyBase(OfferRef->NumericPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint); CachedOffers.Add(OfferRef); CachedOfferIds.Add(OfferRef->OfferId); EOS_Ecom_CatalogOffer_Release(Offer); } OnComplete.ExecuteIfBound(true, CachedOfferIds, TEXT("")); }
132 Вызывает EOS_Ecom_QueryOffers(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553264"></a>

## FOnlineStoreEOS::QueryOffers::__anonf5e47bd20102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 71 · function

```
FOnlineStoreEOS::QueryOffers::__anonf5e47bd20102(const EOS_Ecom_QueryOffersCallbackInfo* Data)
```

Лямбда AST · строки 71–131

```
70 Захват лямбды — [this, OnComplete = FOnQueryOnlineStoreOffersComplete(Delegate)]
72 Объявляет — EOS_EResult Result = Data->ResultCode;
73 Если (Result != EOS_EResult::EOS_Success)
75   Вызывает OnComplete.ExecuteIfBound(false, CachedOfferIds, LexToString(Data->ResultCode))
76   Завершает вызов без значения
79 Объявляет — EOS_Ecom_GetOfferCountOptions CountOptions = { };
80 Записывает в CountOptions.ApiVersion значение 1
81 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETOFFERCOUNT_API_LATEST, 1)
82 Записывает в CountOptions.LocalUserId значение Data->LocalUserId
83 Объявляет — uint32 OfferCount = EOS_Ecom_GetOfferCount(EOSSubsystem->EcomHandle, &CountOptions);
85 Объявляет — EOS_Ecom_CopyOfferByIndexOptions OfferOptions = { };
86 Записывает в OfferOptions.ApiVersion значение 3
87 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYOFFERBYINDEX_API_LATEST, 3)
88 Записывает в OfferOptions.LocalUserId значение Data->LocalUserId
90 Цикл — for (uint32 OfferIndex = 0; OfferIndex < OfferCount; OfferIndex++)
92   Объявляет — EOS_Ecom_CatalogOffer* Offer = nullptr;
93   Записывает в OfferOptions.OfferIndex значение OfferIndex
94   Объявляет — EOS_EResult OfferResult = EOS_Ecom_CopyOfferByIndex(EOSSubsystem->EcomHandle, &OfferOptions, &Offer);
95   Если (OfferResult != EOS_EResult::EOS_Success)
97     Переходит к следующей итерации — continue;
99   Объявляет — FOnlineStoreOfferRef OfferRef(new FOnlineStoreOffer());
100   Записывает в OfferRef->OfferId значение Offer->Id
102   Записывает в OfferRef->Title значение FText::FromString(Offer->TitleText)
103   Записывает в OfferRef->Description значение FText::FromString(Offer->DescriptionText)
104   Записывает в OfferRef->LongDescription значение FText::FromString(Offer->LongDescriptionText)
106   Записывает в OfferRef->ExpirationDate значение FDateTime(Offer->ExpirationTimestamp)
108   Записывает в OfferRef->CurrencyCode значение Offer->CurrencyCode
109   Если (Offer->PriceResult == EOS_EResult::EOS_Success)
111     Ветка препроцессора — #if EOS_ECOM_CATALOGOFFER_API_LATEST >= 3
112       Записывает в OfferRef->RegularPrice значение Offer->OriginalPrice64
113       Записывает в OfferRef->NumericPrice значение Offer->CurrentPrice64
114       Ветка препроцессора — #else
115         Записывает в OfferRef->RegularPrice значение Offer->OriginalPrice
116         Записывает в OfferRef->NumericPrice значение Offer->CurrentPrice
118     Записывает в OfferRef->DiscountType значение Offer->DiscountPercentage == 100 ? EOnlineStoreOfferDiscountType::NotOnSale : EOnlineStoreOfferDiscountType::DiscountAmount
121   Записывает в OfferRef->RegularPriceText значение FText::AsCurrencyBase(OfferRef->RegularPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint)
122   Записывает в OfferRef->PriceText значение FText::AsCurrencyBase(OfferRef->NumericPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint)
124   Вызывает CachedOffers.Add(OfferRef)
125   Вызывает CachedOfferIds.Add(OfferRef->OfferId)
127   Вызывает EOS_Ecom_CatalogOffer_Release(Offer)
130 Вызывает OnComplete.ExecuteIfBound(true, CachedOfferIds, TEXT(""))
```

<a id="sym-553265"></a>

## FOnlineStoreEOS::GetOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 135 · function

```
void FOnlineStoreEOS::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Выполняет присваивание OutOffers из CachedOffers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в OutOffers значение CachedOffers
```

<a id="sym-553266"></a>

## FOnlineStoreEOS::GetOffer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 140 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreEOS::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 140–150

```
142 Перебор — for (FOnlineStoreOfferRef Offer : CachedOffers)
144   Если (Offer->OfferId == OfferId)
146     Возвращает Offer
149 Возвращает nullptr
```

<a id="sym-553267"></a>

## FOnlineStoreEOS::Checkout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 154 · function

```
void FOnlineStoreEOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

AST · строки 154–284

```
156 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
157 Объявляет — const EOS_EpicAccountId AccountId = UserEOSId.GetEpicAccountId();
158 Если (AccountId == nullptr)
160   Вызывает UE_LOG_ONLINE(Error, TEXT("Checkout: failed due to invalid user"))
161   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), MakeShared<FPurchaseReceipt>())
162   Завершает вызов без значения
164 Если (CheckoutRequest.PurchaseOffers.Num() == 0)
166   Вызывает UE_LOG_ONLINE(Error, TEXT("Checkout: failed due to no items to buy"))
167   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidParams), MakeShared<FPurchaseReceipt>())
168   Завершает вызов без значения
170 Если (CheckoutRequest.PurchaseOffers.Num() > EOS_ECOM_CHECKOUT_MAX_ENTRIES)
172   Вызывает UE_LOG_ONLINE(Error, TEXT("Checkout: can only buy %d items at a time"), EOS_ECOM_CHECKOUT_MAX_ENTRIES)
173   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidParams), MakeShared<FPurchaseReceipt>())
174   Завершает вызов без значения
177 Объявляет — const int32 NumItems = CheckoutRequest.PurchaseOffers.Num();
178 Объявляет — char Items[EOS_ECOM_CHECKOUT_MAX_ENTRIES][EOS_ECOM_TRANSACTIONID_MAXIMUM_LENGTH];
179 Объявляет — TArray<EOS_Ecom_CheckoutEntry> Entries;
180 Вызывает Entries.AddZeroed(NumItems)
183 Цикл — for (int32 Index = 0; Index < NumItems; Index++)
185   Записывает в Entries[Index].ApiVersion значение 1
186   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_CHECKOUTENTRY_API_LATEST, 1)
187   Записывает в Entries[Index].OfferId значение Items[Index]
188   Вызывает FCStringAnsi::Strncpy(Items[Index], TCHAR_TO_UTF8(*CheckoutRequest.PurchaseOffers[Index].OfferId), EOS_ECOM_TRANSACTIONID_MAXIMUM_LENGTH)
191 Объявляет — EOS_Ecom_CheckoutOptions Options = { };
192 Записывает в Options.ApiVersion значение 2
193 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_CHECKOUT_API_LATEST, 2)
194 Записывает в Options.LocalUserId значение AccountId
195 Записывает в Options.EntryCount значение NumItems
196 Записывает в Options.Entries значение (const EOS_Ecom_CheckoutEntry*)Entries.GetData()
197 Записывает в Options.OverrideCatalogNamespace значение nullptr
198 Записывает в Options.PreferredOrientation значение EOS_ECheckoutOrientation::EOS_ECO_Default
200 Объявляет — FCheckoutCallback* CallbackObj = new FCheckoutCallback(FOnlineStoreEOSWeakPtr(AsShared()));
201 Записывает в CallbackObj->CallbackLambda значение [this, OnComplete = FOnPurchaseCheckoutComplete(Delegate)](const EOS_Ecom_CheckoutCallbackInfo* Data) { const EOS_EResult CheckoutResult = Data->ResultCode; if (CheckoutResult != EOS_EResult::EOS_Success) { if (CheckoutResult == EOS_EResult::EOS_Canceled) { UE_LOG_ONLINE(Log, TEXT("EOS_Ecom_Checkout was canceled by user.")); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Canceled), MakeShared<FPurchaseReceipt>()); } else if (CheckoutResult == EOS_EResult::EOS_Ecom_PurchaseProcessing) { // See header documentation for EOS_Ecom_PurchaseProcessing and online EOS documentation for more information UE_LOG_ONLINE(Log, TEXT("QueryReceipts will need to be called to confirm the purchase. This can be done via a UI button.")); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::FailExtended, LexToString(CheckoutResult)), MakeShared<FPurchaseReceipt>()); } else { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_Checkout: failed with error (%s)"), *LexToString(CheckoutResult)); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>()); } return; } EOS_Ecom_CopyTransactionByIdOptions CopyTransactionOptions = { }; CopyTransactionOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYTRANSACTIONBYID_API_LATEST, 1); CopyTransactionOptions.LocalUserId = Data->LocalUserId; CopyTransactionOptions.TransactionId = Data->TransactionId; EOS_Ecom_HTransaction TransactionHandle; const EOS_EResult CopyTransactionResult = EOS_Ecom_CopyTransactionById(EOSSubsystem->EcomHandle, &CopyTransactionOptions, &TransactionHandle); if (CopyTransactionResult != EOS_EResult::EOS_Success) { OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>()); return; } TSet<FString> EntitlementIds = { }; EOS_Ecom_Transaction_GetEntitlementsCountOptions EntitlementCountOptions = { }; EntitlementCountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_TRANSACTION_GETENTITLEMENTSCOUNT_API_LATEST, 1); const uint32_t EntitlementsCount = EOS_Ecom_Transaction_GetEntitlementsCount(TransactionHandle, &EntitlementCountOptions); for (uint32_t i = 0; i < EntitlementsCount; i++) { EOS_Ecom_Transaction_CopyEntitlementByIndexOptions Options = { }; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_TRANSACTION_COPYENTITLEMENTBYINDEX_API_LATEST, 1); EOS_Ecom_Entitlement* Entitlement; const EOS_EResult CopyEntitlementResult = EOS_Ecom_Transaction_CopyEntitlementByIndex(TransactionHandle, &Options, &Entitlement); if (CopyEntitlementResult == EOS_EResult::EOS_Success) { EntitlementIds.Add(FString(UTF8_TO_TCHAR(Entitlement->EntitlementId))); EOS_Ecom_Entitlement_Release(Entitlement); } } EOS_Ecom_Transaction_Release(TransactionHandle); // Update the cached receipts QueryReceipts(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(Data->LocalUserId), true, FOnQueryReceiptsComplete::CreateLambda([this, PurchaseComplete = FOnPurchaseCheckoutComplete(OnComplete), EntitlementIds = MoveTemp(EntitlementIds)](const FOnlineError& Result) { if (!Result.WasSuccessful()) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_Checkout: failed to query receipts after purchase")); PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>()); return; } TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>(); // Find the transaction in our receipts for (const FPurchaseReceipt& SearchReceipt : CachedReceipts) { if (EntitlementIds.Contains(SearchReceipt.TransactionId)) { Receipt = MakeShared<FPurchaseReceipt>(SearchReceipt); break; } } PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), Receipt); })); }
283 Вызывает EOS_Ecom_Checkout(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553268"></a>

## FOnlineStoreEOS::Checkout::__anonf5e47bd20202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 202 · function

```
FOnlineStoreEOS::Checkout::__anonf5e47bd20202(const EOS_Ecom_CheckoutCallbackInfo* Data)
```

Лямбда AST · строки 202–282

```
201 Захват лямбды — [this, OnComplete = FOnPurchaseCheckoutComplete(Delegate)]
203 Объявляет — const EOS_EResult CheckoutResult = Data->ResultCode;
204 Если (CheckoutResult != EOS_EResult::EOS_Success)
206   Если (CheckoutResult == EOS_EResult::EOS_Canceled)
208     Вызывает UE_LOG_ONLINE(Log, TEXT("EOS_Ecom_Checkout was canceled by user."))
209     Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Canceled), MakeShared<FPurchaseReceipt>())
211   Иначе
211     Если (CheckoutResult == EOS_EResult::EOS_Ecom_PurchaseProcessing)
214       Вызывает UE_LOG_ONLINE(Log, TEXT("QueryReceipts will need to be called to confirm the purchase. This can be done via a UI button."))
215       Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::FailExtended, LexToString(CheckoutResult)), MakeShared<FPurchaseReceipt>())
217     Иначе
219       Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_Checkout: failed with error (%s)"), *LexToString(CheckoutResult))
220       Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>())
222   Завершает вызов без значения
225 Объявляет — EOS_Ecom_CopyTransactionByIdOptions CopyTransactionOptions = { };
226 Записывает в CopyTransactionOptions.ApiVersion значение 1
227 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYTRANSACTIONBYID_API_LATEST, 1)
228 Записывает в CopyTransactionOptions.LocalUserId значение Data->LocalUserId
229 Записывает в CopyTransactionOptions.TransactionId значение Data->TransactionId
230 Объявляет — EOS_Ecom_HTransaction TransactionHandle;
231 Объявляет — const EOS_EResult CopyTransactionResult = EOS_Ecom_CopyTransactionById(EOSSubsystem->EcomHandle, &CopyTransactionOptions, &TransactionHandle);
232 Если (CopyTransactionResult != EOS_EResult::EOS_Success)
234   Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>())
235   Завершает вызов без значения
238 Объявляет — TSet<FString> EntitlementIds = { };
239 Объявляет — EOS_Ecom_Transaction_GetEntitlementsCountOptions EntitlementCountOptions = { };
240 Записывает в EntitlementCountOptions.ApiVersion значение 1
241 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_TRANSACTION_GETENTITLEMENTSCOUNT_API_LATEST, 1)
242 Объявляет — const uint32_t EntitlementsCount = EOS_Ecom_Transaction_GetEntitlementsCount(TransactionHandle, &EntitlementCountOptions);
243 Цикл — for (uint32_t i = 0; i < EntitlementsCount; i++)
245   Объявляет — EOS_Ecom_Transaction_CopyEntitlementByIndexOptions Options = { };
246   Записывает в Options.ApiVersion значение 1
247   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_TRANSACTION_COPYENTITLEMENTBYINDEX_API_LATEST, 1)
248   Объявляет — EOS_Ecom_Entitlement* Entitlement;
249   Объявляет — const EOS_EResult CopyEntitlementResult = EOS_Ecom_Transaction_CopyEntitlementByIndex(TransactionHandle, &Options, &Entitlement);
250   Если (CopyEntitlementResult == EOS_EResult::EOS_Success)
252     Вызывает EntitlementIds.Add(FString(UTF8_TO_TCHAR(Entitlement->EntitlementId)))
253     Вызывает EOS_Ecom_Entitlement_Release(Entitlement)
256 Вызывает EOS_Ecom_Transaction_Release(TransactionHandle)
259 Вызывает QueryReceipts(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(Data->LocalUserId), true, FOnQueryReceiptsComplete::CreateLambda([this, PurchaseComplete = FOnPurchaseCheckoutComplete(OnComplete), EntitlementIds = MoveTemp(EntitlementIds)](const FOnlineError& Result) { if (!Result.WasSuccessful()) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_Checkout: failed to query receipts after purchase")); PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>()); return; } TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>(); // Find the transaction in our receipts for (const FPurchaseReceipt& SearchReceipt : CachedReceipts) { if (EntitlementIds.Contains(SearchReceipt.TransactionId)) { Receipt = MakeShared<FPurchaseReceipt>(SearchReceipt); break; } } PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), Receipt); }))
```

<a id="sym-553269"></a>

## FOnlineStoreEOS::Checkout::__anonf5e47bd20202::__anonf5e47bd20302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 261 · function

```
FOnlineStoreEOS::Checkout::__anonf5e47bd20202::__anonf5e47bd20302(const FOnlineError& Result)
```

Лямбда AST · строки 261–280

```
260 Захват лямбды — [this, PurchaseComplete = FOnPurchaseCheckoutComplete(OnComplete), EntitlementIds = MoveTemp(EntitlementIds)]
262 Если (!Result.WasSuccessful())
264   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_Checkout: failed to query receipts after purchase"))
265   Вызывает PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), MakeShared<FPurchaseReceipt>())
266   Завершает вызов без значения
269 Объявляет — TSharedRef<FPurchaseReceipt> Receipt = MakeShared<FPurchaseReceipt>();
271 Перебор — for (const FPurchaseReceipt& SearchReceipt : CachedReceipts)
273   Если (EntitlementIds.Contains(SearchReceipt.TransactionId))
275     Записывает в Receipt значение MakeShared<FPurchaseReceipt>(SearchReceipt)
276     Выходит из ближайшего цикла или switch — break;
279 Вызывает PurchaseComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), Receipt)
```

<a id="sym-553270"></a>

## FOnlineStoreEOS::Checkout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 286 · function

```
void FOnlineStoreEOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

AST · строки 286–290

```
289 Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::NotImplemented))
```

<a id="sym-553271"></a>

## FOnlineStoreEOS::FinalizePurchase

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 292 · function

```
void FOnlineStoreEOS::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

AST · строки 292–295

```
294 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FinalizePurchase: Not supported. Did you mean FinalizeReceiptValidationInfo?"))
```

<a id="sym-553272"></a>

## FOnlineStoreEOS::RedeemCode

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 297 · function

```
void FOnlineStoreEOS::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

AST · строки 297–301

```
299 Объявляет — static const TSharedRef<FPurchaseReceipt> BlankReceipt(MakeShared<FPurchaseReceipt>());
300 Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::NotImplemented), BlankReceipt)
```

<a id="sym-553273"></a>

## FOnlineStoreEOS::QueryReceipts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 306 · function

```
void FOnlineStoreEOS::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

AST · строки 306–457

```
308 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
309 Объявляет — const EOS_EpicAccountId AccountId = UserEOSId.GetEpicAccountId();
310 Если (AccountId == nullptr)
312   Вызывает UE_LOG_ONLINE(Error, TEXT("QueryReceipts: failed due to invalid user"))
313   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser))
314   Завершает вызов без значения
317 Вызывает CachedReceipts.Reset()
321 Объявляет — EOS_Ecom_QueryEntitlementsOptions Options = { };
322 Записывает в Options.ApiVersion значение 3
323 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_QUERYENTITLEMENTS_API_LATEST, 3)
324 Записывает в Options.LocalUserId значение AccountId
325 Записывает в Options.bIncludeRedeemed значение bRestoreReceipts ? EOS_TRUE : EOS_FALSE
326 Записывает в Options.OverrideCatalogNamespace значение nullptr
328 Объявляет — FQueryReceiptsCallback* CallbackObj = new FQueryReceiptsCallback(FOnlineStoreEOSWeakPtr(AsShared()));
329 Записывает в CallbackObj->CallbackLambda значение [this, OnComplete = FOnQueryReceiptsComplete(Delegate)](const EOS_Ecom_QueryEntitlementsCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (Result != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_QueryEntitlements: failed with error (%s)"), *LexToString(Data->ResultCode)); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } EOS_Ecom_GetEntitlementsCountOptions CountOptions = { }; CountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETENTITLEMENTSCOUNT_API_LATEST, 1); CountOptions.LocalUserId = Data->LocalUserId; uint32 Count = EOS_Ecom_GetEntitlementsCount(EOSSubsystem->EcomHandle, &CountOptions); CachedReceipts.AddZeroed(Count); EOS_Ecom_CopyEntitlementByIndexOptions CopyOptions = { }; CopyOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYENTITLEMENTBYINDEX_API_LATEST, 1); CopyOptions.LocalUserId = Data->LocalUserId; for (uint32 Index = 0; Index < Count; Index++) { CopyOptions.EntitlementIndex = Index; EOS_Ecom_Entitlement* Receipt = nullptr; EOS_EResult CopyResult = EOS_Ecom_CopyEntitlementByIndex(EOSSubsystem->EcomHandle, &CopyOptions, &Receipt); if (CopyResult != EOS_EResult::EOS_Success && CopyResult != EOS_EResult::EOS_Ecom_EntitlementStale) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_CopyEntitlementByIndex: failed with error (%s)"), *LexToString(CopyResult)); continue; } // Parse the entitlement into the receipt format FPurchaseReceipt& PurchaseReceipt = CachedReceipts[Index]; PurchaseReceipt.TransactionId = Receipt->EntitlementId; PurchaseReceipt.TransactionState = EPurchaseTransactionState::Purchased; PurchaseReceipt.AddReceiptOffer(FOfferNamespace(), Receipt->CatalogItemId, 1); FPurchaseReceipt::FLineItemInfo& LineItem = PurchaseReceipt.ReceiptOffers[0].LineItems.Emplace_GetRef(); LineItem.ItemName = Receipt->EntitlementName; LineItem.UniqueId = Receipt->EntitlementId; LineItem.ValidationInfo = Receipt->bRedeemed == EOS_TRUE ? "" : Receipt->EntitlementId; EOS_Ecom_Entitlement_Release(Receipt); } // After QueryEntitlements is done, we call QueryOwnership to query ownership granted by other services like season passes, any benefits of which would not have been returned by QueryEntitlements // Retrieve the SandboxId from config FString SandboxIdString; const FEOSSettings& EOSSettings = UEOSSettings::GetSettings(); if (EOSSettings.bUseNamedPlatformConfig) { const FEOSSDKPlatformConfig* const PlatformConfig = EOSSubsystem->EOSSDKManager->GetPlatformConfig(EOSSettings.PlatformConfigName); if (!PlatformConfig) { UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - GetPlatformConfig failed - EOS_Ecom_QueryOwnershipBySandboxIds not called")); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } SandboxIdString = PlatformConfig->SandboxId; } else { FEOSArtifactSettings ArtifactSettings; if (!UEOSSettings::GetSelectedArtifactSettings(ArtifactSettings)) { UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - GetSelectedArtifactSettings failed - EOS_Ecom_QueryOwnershipBySandboxIds not called")); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } SandboxIdString = ArtifactSettings.SandboxId; } if (SandboxIdString.IsEmpty()) { UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - Empty SandboxId - EOS_Ecom_QueryOwnershipBySandboxIds not called")); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } EOS_Ecom_QueryOwnershipBySandboxIdsOptions Options = {}; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_QUERYOWNERSHIPBYSANDBOXIDSOPTIONS_API_LATEST, 1); Options.LocalUserId = Data->LocalUserId; Options.SandboxIdsCount = 1; const auto SandboxIdUtf8 = StringCast<UTF8CHAR>(*SandboxIdString); const char* SandboxId = (const char*)SandboxIdUtf8.Get(); Options.SandboxIds = &SandboxId; FQueryOwnershipBySandboxIdsCallback* CallbackObj = new FQueryOwnershipBySandboxIdsCallback(FOnlineStoreEOSWeakPtr(AsShared())); CallbackObj->CallbackLambda = [this, OnComplete = FOnQueryReceiptsComplete(OnComplete)](const EOS_Ecom_QueryOwnershipBySandboxIdsCallbackInfo* Data) { const EOS_EResult Result = Data->ResultCode; if (Result != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_QueryOwnership: failed with error (%s)"), *LexToString(Data->ResultCode)); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } UE_LOG_ONLINE(VeryVerbose, TEXT("Sandbox Id Ownership Count: %d"), Data->SandboxIdItemOwnershipsCount); for (const EOS_Ecom_SandboxIdItemOwnership& SandboxOwnershipEntry : TArrayView<const EOS_Ecom_SandboxIdItemOwnership>(Data->SandboxIdItemOwnerships, Data->SandboxIdItemOwnershipsCount)) { UE_LOG_ONLINE(VeryVerbose, TEXT("	Sandbox Id: %hs"), SandboxOwnershipEntry.SandboxId); UE_LOG_ONLINE(VeryVerbose, TEXT("	Ownership Count: %d"), SandboxOwnershipEntry.OwnedCatalogItemIdsCount); for (uint32_t CatalogItemIndex = 0; CatalogItemIndex < SandboxOwnershipEntry.OwnedCatalogItemIdsCount; CatalogItemIndex++) { const EOS_Ecom_CatalogItemId& CatalogItemId = SandboxOwnershipEntry.OwnedCatalogItemIds[CatalogItemIndex]; FPurchaseReceipt& PurchaseReceipt = CachedReceipts.Emplace_GetRef(); PurchaseReceipt.TransactionState = EPurchaseTransactionState::Purchased; PurchaseReceipt.TransactionId = FString(CatalogItemId); UE_LOG_ONLINE(VeryVerbose, TEXT("		Catalog Item %d"), CatalogItemIndex); UE_LOG_ONLINE(VeryVerbose, TEXT("			Catalog Item Id: %hs"), CatalogItemId); } } OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success)); }; EOS_Ecom_QueryOwnershipBySandboxIds(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr()); }
456 Вызывает EOS_Ecom_QueryEntitlements(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553274"></a>

## FOnlineStoreEOS::QueryReceipts::__anonf5e47bd20402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 330 · function

```
FOnlineStoreEOS::QueryReceipts::__anonf5e47bd20402(const EOS_Ecom_QueryEntitlementsCallbackInfo* Data)
```

Лямбда AST · строки 330–455

```
329 Захват лямбды — [this, OnComplete = FOnQueryReceiptsComplete(Delegate)]
331 Объявляет — EOS_EResult Result = Data->ResultCode;
332 Если (Result != EOS_EResult::EOS_Success)
334   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_QueryEntitlements: failed with error (%s)"), *LexToString(Data->ResultCode))
335   Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown))
336   Завершает вызов без значения
339 Объявляет — EOS_Ecom_GetEntitlementsCountOptions CountOptions = { };
340 Записывает в CountOptions.ApiVersion значение 1
341 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETENTITLEMENTSCOUNT_API_LATEST, 1)
342 Записывает в CountOptions.LocalUserId значение Data->LocalUserId
343 Объявляет — uint32 Count = EOS_Ecom_GetEntitlementsCount(EOSSubsystem->EcomHandle, &CountOptions);
344 Вызывает CachedReceipts.AddZeroed(Count)
346 Объявляет — EOS_Ecom_CopyEntitlementByIndexOptions CopyOptions = { };
347 Записывает в CopyOptions.ApiVersion значение 1
348 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYENTITLEMENTBYINDEX_API_LATEST, 1)
349 Записывает в CopyOptions.LocalUserId значение Data->LocalUserId
351 Цикл — for (uint32 Index = 0; Index < Count; Index++)
353   Записывает в CopyOptions.EntitlementIndex значение Index
355   Объявляет — EOS_Ecom_Entitlement* Receipt = nullptr;
356   Объявляет — EOS_EResult CopyResult = EOS_Ecom_CopyEntitlementByIndex(EOSSubsystem->EcomHandle, &CopyOptions, &Receipt);
357   Если (CopyResult != EOS_EResult::EOS_Success && CopyResult != EOS_EResult::EOS_Ecom_EntitlementStale)
359     Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_CopyEntitlementByIndex: failed with error (%s)"), *LexToString(CopyResult))
360     Переходит к следующей итерации — continue;
364   Объявляет — FPurchaseReceipt& PurchaseReceipt = CachedReceipts[Index];
365   Записывает в PurchaseReceipt.TransactionId значение Receipt->EntitlementId
366   Записывает в PurchaseReceipt.TransactionState значение EPurchaseTransactionState::Purchased
367   Вызывает PurchaseReceipt.AddReceiptOffer(FOfferNamespace(), Receipt->CatalogItemId, 1)
368   Объявляет — FPurchaseReceipt::FLineItemInfo& LineItem = PurchaseReceipt.ReceiptOffers[0].LineItems.Emplace_GetRef();
369   Записывает в LineItem.ItemName значение Receipt->EntitlementName
370   Записывает в LineItem.UniqueId значение Receipt->EntitlementId
371   Записывает в LineItem.ValidationInfo значение Receipt->bRedeemed == EOS_TRUE ? "" : Receipt->EntitlementId
373   Вызывает EOS_Ecom_Entitlement_Release(Receipt)
379 Объявляет — FString SandboxIdString;
380 Объявляет — const FEOSSettings& EOSSettings = UEOSSettings::GetSettings();
381 Если (EOSSettings.bUseNamedPlatformConfig)
383   Объявляет — const FEOSSDKPlatformConfig* const PlatformConfig = EOSSubsystem->EOSSDKManager->GetPlatformConfig(EOSSettings.PlatformConfigName);
384   Если (!PlatformConfig)
386     Вызывает UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - GetPlatformConfig failed - EOS_Ecom_QueryOwnershipBySandboxIds not called"))
387     Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown))
388     Завершает вызов без значения
390   Записывает в SandboxIdString значение PlatformConfig->SandboxId
392 Иначе
394   Объявляет — FEOSArtifactSettings ArtifactSettings;
395   Если (!UEOSSettings::GetSelectedArtifactSettings(ArtifactSettings))
397     Вызывает UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - GetSelectedArtifactSettings failed - EOS_Ecom_QueryOwnershipBySandboxIds not called"))
398     Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown))
399     Завершает вызов без значения
401   Записывает в SandboxIdString значение ArtifactSettings.SandboxId
404 Если (SandboxIdString.IsEmpty())
406   Вызывает UE_LOG_ONLINE(Warning, TEXT("QueryReceipts - Empty SandboxId - EOS_Ecom_QueryOwnershipBySandboxIds not called"))
407   Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown))
408   Завершает вызов без значения
411 Объявляет — EOS_Ecom_QueryOwnershipBySandboxIdsOptions Options = {};
412 Записывает в Options.ApiVersion значение 1
413 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_QUERYOWNERSHIPBYSANDBOXIDSOPTIONS_API_LATEST, 1)
414 Записывает в Options.LocalUserId значение Data->LocalUserId
415 Записывает в Options.SandboxIdsCount значение 1
416 Объявляет — const auto SandboxIdUtf8 = StringCast<UTF8CHAR>(*SandboxIdString);
417 Объявляет — const char* SandboxId = (const char*)SandboxIdUtf8.Get();
418 Записывает в Options.SandboxIds значение &SandboxId
420 Объявляет — FQueryOwnershipBySandboxIdsCallback* CallbackObj = new FQueryOwnershipBySandboxIdsCallback(FOnlineStoreEOSWeakPtr(AsShared()));
421 Записывает в CallbackObj->CallbackLambda значение [this, OnComplete = FOnQueryReceiptsComplete(OnComplete)](const EOS_Ecom_QueryOwnershipBySandboxIdsCallbackInfo* Data) { const EOS_EResult Result = Data->ResultCode; if (Result != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_QueryOwnership: failed with error (%s)"), *LexToString(Data->ResultCode)); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown)); return; } UE_LOG_ONLINE(VeryVerbose, TEXT("Sandbox Id Ownership Count: %d"), Data->SandboxIdItemOwnershipsCount); for (const EOS_Ecom_SandboxIdItemOwnership& SandboxOwnershipEntry : TArrayView<const EOS_Ecom_SandboxIdItemOwnership>(Data->SandboxIdItemOwnerships, Data->SandboxIdItemOwnershipsCount)) { UE_LOG_ONLINE(VeryVerbose, TEXT("	Sandbox Id: %hs"), SandboxOwnershipEntry.SandboxId); UE_LOG_ONLINE(VeryVerbose, TEXT("	Ownership Count: %d"), SandboxOwnershipEntry.OwnedCatalogItemIdsCount); for (uint32_t CatalogItemIndex = 0; CatalogItemIndex < SandboxOwnershipEntry.OwnedCatalogItemIdsCount; CatalogItemIndex++) { const EOS_Ecom_CatalogItemId& CatalogItemId = SandboxOwnershipEntry.OwnedCatalogItemIds[CatalogItemIndex]; FPurchaseReceipt& PurchaseReceipt = CachedReceipts.Emplace_GetRef(); PurchaseReceipt.TransactionState = EPurchaseTransactionState::Purchased; PurchaseReceipt.TransactionId = FString(CatalogItemId); UE_LOG_ONLINE(VeryVerbose, TEXT("		Catalog Item %d"), CatalogItemIndex); UE_LOG_ONLINE(VeryVerbose, TEXT("			Catalog Item Id: %hs"), CatalogItemId); } } OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success)); }
454 Вызывает EOS_Ecom_QueryOwnershipBySandboxIds(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553275"></a>

## FOnlineStoreEOS::QueryReceipts::__anonf5e47bd20402::__anonf5e47bd20502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 422 · function

```
FOnlineStoreEOS::QueryReceipts::__anonf5e47bd20402::__anonf5e47bd20502(const EOS_Ecom_QueryOwnershipBySandboxIdsCallbackInfo* Data)
```

Лямбда AST · строки 422–452

```
421 Захват лямбды — [this, OnComplete = FOnQueryReceiptsComplete(OnComplete)]
423 Объявляет — const EOS_EResult Result = Data->ResultCode;
424 Если (Result != EOS_EResult::EOS_Success)
426   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_QueryOwnership: failed with error (%s)"), *LexToString(Data->ResultCode))
427   Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown))
428   Завершает вызов без значения
431 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("Sandbox Id Ownership Count: %d"), Data->SandboxIdItemOwnershipsCount)
433 Перебор — for (const EOS_Ecom_SandboxIdItemOwnership& SandboxOwnershipEntry : TArrayView<const EOS_Ecom_SandboxIdItemOwnership>(Data->SandboxIdItemOwnerships, Data->SandboxIdItemOwnershipsCount))
435   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("	Sandbox Id: %hs"), SandboxOwnershipEntry.SandboxId)
436   Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("	Ownership Count: %d"), SandboxOwnershipEntry.OwnedCatalogItemIdsCount)
438   Цикл — for (uint32_t CatalogItemIndex = 0; CatalogItemIndex < SandboxOwnershipEntry.OwnedCatalogItemIdsCount; CatalogItemIndex++)
440     Объявляет — const EOS_Ecom_CatalogItemId& CatalogItemId = SandboxOwnershipEntry.OwnedCatalogItemIds[CatalogItemIndex];
442     Объявляет — FPurchaseReceipt& PurchaseReceipt = CachedReceipts.Emplace_GetRef();
443     Записывает в PurchaseReceipt.TransactionState значение EPurchaseTransactionState::Purchased
444     Записывает в PurchaseReceipt.TransactionId значение FString(CatalogItemId)
446     Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("		Catalog Item %d"), CatalogItemIndex)
447     Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("			Catalog Item Id: %hs"), CatalogItemId)
451 Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success))
```

<a id="sym-553276"></a>

## FOnlineStoreEOS::GetReceipts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 459 · function

```
void FOnlineStoreEOS::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

Выполняет присваивание OutReceipts из CachedReceipts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 459–462

```
461 Записывает в OutReceipts значение CachedReceipts
```

<a id="sym-553277"></a>

## FOnlineStoreEOS::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 466 · function

```
void FOnlineStoreEOS::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

AST · строки 466–517

```
468 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
469 Объявляет — const EOS_EpicAccountId AccountId = UserEOSId.GetEpicAccountId();
470 Если (AccountId == nullptr)
472   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidUser), InReceiptValidationInfo)
473   Завершает вызов без значения
475 Если (InReceiptValidationInfo.IsEmpty())
477   Вызывает Delegate.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::InvalidParams), InReceiptValidationInfo)
478   Завершает вызов без значения
481 Объявляет — char const* Ids[1];
482 Объявляет — FTCHARToUTF8 EntitlementId(*InReceiptValidationInfo);
483 Записывает в Ids[0] значение EntitlementId.Get()
485 Объявляет — EOS_Ecom_RedeemEntitlementsOptions Options = { };
486 Записывает в Options.ApiVersion значение 2
487 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_REDEEMENTITLEMENTS_API_LATEST, 2)
488 Записывает в Options.LocalUserId значение AccountId
489 Записывает в Options.EntitlementIdCount значение 1
490 Записывает в Options.EntitlementIds значение Ids
492 Объявляет — FRedeemReceiptCallback* CallbackObj = new FRedeemReceiptCallback(FOnlineStoreEOSWeakPtr(AsShared()));
493 Записывает в CallbackObj->CallbackLambda значение [this, Info = FString(InReceiptValidationInfo), OnComplete = FOnFinalizeReceiptValidationInfoComplete(Delegate)](const EOS_Ecom_RedeemEntitlementsCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (Result != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_RedeemEntitlements: failed with error (%s)"), *LexToString(Data->ResultCode)); OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), Info); return; } // Find the receipt in our list and mark as redeemed (clear the validation info) for (FPurchaseReceipt& SearchReceipt : CachedReceipts) { if (SearchReceipt.TransactionId == Info) { // Clearing this field tells the game it can't be redeemed SearchReceipt.ReceiptOffers[0].LineItems[0].ValidationInfo.Empty(); break; } } OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), Info); }
516 Вызывает EOS_Ecom_RedeemEntitlements(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553278"></a>

## FOnlineStoreEOS::FinalizeReceiptValidationInfo::__anonf5e47bd20602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 494 · function

```
FOnlineStoreEOS::FinalizeReceiptValidationInfo::__anonf5e47bd20602(const EOS_Ecom_RedeemEntitlementsCallbackInfo* Data)
```

Лямбда AST · строки 494–515

```
493 Захват лямбды — [this, Info = FString(InReceiptValidationInfo), OnComplete = FOnFinalizeReceiptValidationInfoComplete(Delegate)]
495 Объявляет — EOS_EResult Result = Data->ResultCode;
496 Если (Result != EOS_EResult::EOS_Success)
498   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_Ecom_RedeemEntitlements: failed with error (%s)"), *LexToString(Data->ResultCode))
499   Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Unknown), Info)
500   Завершает вызов без значения
504 Перебор — for (FPurchaseReceipt& SearchReceipt : CachedReceipts)
506   Если (SearchReceipt.TransactionId == Info)
509     Вызывает SearchReceipt.ReceiptOffers[0].LineItems[0].ValidationInfo.Empty()
510     Выходит из ближайшего цикла или switch — break;
514 Вызывает OnComplete.ExecuteIfBound(ONLINE_ERROR(EOnlineErrorResult::Success), Info)
```

<a id="sym-553279"></a>

## FOnlineStoreEOS::HandleEcomExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 519 · function

```
bool FOnlineStoreEOS::HandleEcomExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 519–551

```
521 Если (FParse::Command(&Cmd, TEXT("OFFERS")))
523   Вызывает QueryOffers(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(EOSSubsystem->UserManager->GetDefaultLocalUser()), FOnQueryOnlineStoreOffersComplete::CreateLambda([this](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& ErrorStr) { UE_LOG_ONLINE(Error, TEXT("QueryOffers: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *ErrorStr); for (const FUniqueOfferId& OfferId : OfferIds) { UE_LOG_ONLINE(Log, TEXT("OfferId: %s"), *OfferId); } }))
533   Возвращает true
535 Иначе
535   Если (FParse::Command(&Cmd, TEXT("RECEIPTS")))
537     Вызывает QueryReceipts(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(EOSSubsystem->UserManager->GetDefaultLocalUser()), false, FOnQueryReceiptsComplete::CreateLambda([this](const FOnlineError& Result) { UE_LOG_ONLINE(Log, TEXT("QueryReceipts: %s with error (%s)"), Result.WasSuccessful() ? TEXT("succeeded") : TEXT("failed"), *Result.GetErrorRaw()); for (const FPurchaseReceipt& Receipt : CachedReceipts) { UE_LOG_ONLINE(Log, TEXT("Receipt: %s"), *Receipt.TransactionId); UE_LOG_ONLINE(Log, TEXT("\tOffer Id (%s), Quantity (%d)"), *Receipt.ReceiptOffers[0].OfferId, Receipt.ReceiptOffers[0].Quantity); UE_LOG_ONLINE(Log, TEXT("\tLine item (%s) is %s"), *Receipt.ReceiptOffers[0].LineItems[0].ItemName, Receipt.ReceiptOffers[0].LineItems[0].IsRedeemable() ? TEXT("redeemable") : TEXT("not redeemable")); } }))
548     Возвращает true
550 Возвращает false
```

<a id="sym-553280"></a>

## FOnlineStoreEOS::HandleEcomExec::__anonf5e47bd20702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 525 · function

```
FOnlineStoreEOS::HandleEcomExec::__anonf5e47bd20702(bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& ErrorStr)
```

Лямбда AST · строки 525–532

```
524 Захват лямбды — [this]
526 Вызывает UE_LOG_ONLINE(Error, TEXT("QueryOffers: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *ErrorStr)
528 Перебор — for (const FUniqueOfferId& OfferId : OfferIds)
530   Вызывает UE_LOG_ONLINE(Log, TEXT("OfferId: %s"), *OfferId)
```

<a id="sym-553281"></a>

## FOnlineStoreEOS::HandleEcomExec::__anonf5e47bd20802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.cpp, строка 539 · function

```
FOnlineStoreEOS::HandleEcomExec::__anonf5e47bd20802(const FOnlineError& Result)
```

Лямбда AST · строки 539–547

```
538 Захват лямбды — [this]
540 Вызывает UE_LOG_ONLINE(Log, TEXT("QueryReceipts: %s with error (%s)"), Result.WasSuccessful() ? TEXT("succeeded") : TEXT("failed"), *Result.GetErrorRaw())
541 Перебор — for (const FPurchaseReceipt& Receipt : CachedReceipts)
543   Вызывает UE_LOG_ONLINE(Log, TEXT("Receipt: %s"), *Receipt.TransactionId)
544   Вызывает UE_LOG_ONLINE(Log, TEXT("\tOffer Id (%s), Quantity (%d)"), *Receipt.ReceiptOffers[0].OfferId, Receipt.ReceiptOffers[0].Quantity)
545   Вызывает UE_LOG_ONLINE(Log, TEXT("\tLine item (%s) is %s"), *Receipt.ReceiptOffers[0].LineItems[0].ItemName, Receipt.ReceiptOffers[0].LineItems[0].IsRedeemable() ? TEXT("redeemable") : TEXT("not redeemable"))
```

<a id="sym-553282"></a>

## FOnlineStoreEOS::~FOnlineStoreEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 25 · prototype

```
FOnlineStoreEOS::~FOnlineStoreEOS()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553283"></a>

## FOnlineStoreEOS::QueryCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 28 · prototype

```
void FOnlineStoreEOS::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553259)

Комментарий исходника

```
Begin IOnlineStoreV2
```

<a id="sym-553284"></a>

## FOnlineStoreEOS::GetCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 29 · prototype

```
void FOnlineStoreEOS::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553260)

<a id="sym-553285"></a>

## FOnlineStoreEOS::QueryOffersByFilter

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 30 · prototype

```
void FOnlineStoreEOS::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553261)

<a id="sym-553286"></a>

## FOnlineStoreEOS::QueryOffersById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 31 · prototype

```
void FOnlineStoreEOS::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553262)

<a id="sym-553287"></a>

## FOnlineStoreEOS::GetOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 32 · prototype

```
void FOnlineStoreEOS::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553265)

<a id="sym-553288"></a>

## FOnlineStoreEOS::GetOffer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 33 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreEOS::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553266)

<a id="sym-553289"></a>

## FOnlineStoreEOS::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 37 · function

```
bool FOnlineStoreEOS::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-553290"></a>

## FOnlineStoreEOS::IsAllowedToPurchase

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 38 · function

```
bool FOnlineStoreEOS::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

AST · строки 38–42

```
40 Записывает в Error значение FOnlineError(EOnlineErrorResult::Success)
41 Возвращает true
```

<a id="sym-553291"></a>

## FOnlineStoreEOS::Checkout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 44 · prototype

```
void FOnlineStoreEOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553267)

<a id="sym-553292"></a>

## FOnlineStoreEOS::Checkout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 45 · prototype

```
void FOnlineStoreEOS::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553270)

<a id="sym-553293"></a>

## FOnlineStoreEOS::FinalizePurchase

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 46 · prototype

```
void FOnlineStoreEOS::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553271)

<a id="sym-553294"></a>

## FOnlineStoreEOS::RedeemCode

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 47 · prototype

```
void FOnlineStoreEOS::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553272)

<a id="sym-553295"></a>

## FOnlineStoreEOS::QueryReceipts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 48 · prototype

```
void FOnlineStoreEOS::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553273)

<a id="sym-553296"></a>

## FOnlineStoreEOS::GetReceipts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 49 · prototype

```
void FOnlineStoreEOS::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553276)

<a id="sym-553297"></a>

## FOnlineStoreEOS::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 50 · prototype

```
void FOnlineStoreEOS::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553277)

<a id="sym-553298"></a>

## FOnlineStoreEOS::FOnlineStoreEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 53 · prototype

```
FOnlineStoreEOS::FOnlineStoreEOS(FOnlineSubsystemEOS * InSubsystem)
```

[Разбор связанной реализации](symbols-0554.md#sym-553258)

<a id="sym-553299"></a>

## FOnlineStoreEOS::HandleEcomExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 55 · prototype

```
bool FOnlineStoreEOS::HandleEcomExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553279)

<a id="sym-553300"></a>

## FOnlineStoreEOS::FOnlineStoreEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 59 · prototype

```
FOnlineStoreEOS::FOnlineStoreEOS()
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553301"></a>

## FOnlineStoreEOS::QueryOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOS.h, строка 61 · prototype

```
void FOnlineStoreEOS::QueryOffers(const FUniqueNetId & UserId,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553263)

<a id="sym-553302"></a>

## FOnlineStoreEOSV2::FOnlineStoreEOSV2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 17 · function

```
FOnlineStoreEOSV2::FOnlineStoreEOSV2(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 17–21

```
18 Инициализирует — : EOSSubsystem(InSubsystem)
20 Вызывает check(EOSSubsystem != nullptr)
```

<a id="sym-553303"></a>

## FOnlineStoreEOSV2::QueryCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 23 · function

```
void FOnlineStoreEOSV2::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

AST · строки 23–27

```
25 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] Not implemented"), __FUNCTION__)
26 Вызывает Delegate.ExecuteIfBound(false, "Not implemented")
```

<a id="sym-553304"></a>

## FOnlineStoreEOSV2::GetCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 29 · function

```
void FOnlineStoreEOSV2::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

AST · строки 29–33

```
31 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] Not implemented"), __FUNCTION__)
32 Вызывает OutCategories.Reset()
```

<a id="sym-553305"></a>

## FOnlineStoreEOSV2::QueryOffersByFilter

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 35 · function

```
void FOnlineStoreEOSV2::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 35–39

```
37 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] Not implemented - No EOS SDK API to query offers by filter - Querying all offers"), __FUNCTION__)
38 Вызывает QueryOffers(UserId, Delegate)
```

<a id="sym-553306"></a>

## FOnlineStoreEOSV2::QueryOffersById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 41 · function

```
void FOnlineStoreEOSV2::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 41–45

```
43 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] Not implemented - No EOS SDK API to query offers by Id - Querying all offers"), __FUNCTION__)
44 Вызывает QueryOffers(UserId, Delegate)
```

<a id="sym-553307"></a>

## FOnlineStoreEOSV2::QueryOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 49 · function

```
void FOnlineStoreEOSV2::QueryOffers(const FUniqueNetId & UserId,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

AST · строки 49–141

```
51 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
52 Объявляет — const EOS_EpicAccountId AccountId = UserEOSId.GetEpicAccountId();
53 Если (AccountId == nullptr)
55   Вызывает UE_LOG_ONLINE(Error, TEXT("[%hs] EpicAccountId is null"), __FUNCTION__)
56   Вызывает Delegate.ExecuteIfBound(false, TArray<FUniqueOfferId>(), "EpicAccountId is null")
57   Завершает вызов без значения
60 Объявляет — EOS_Ecom_QueryOffersOptions Options = { };
61 Записывает в Options.ApiVersion значение 1
62 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_QUERYOFFERS_API_LATEST, 1)
63 Записывает в Options.LocalUserId значение AccountId
65 Объявляет — FOnlineStoreV2QueryOffersCallback* CallbackObj = new FOnlineStoreV2QueryOffersCallback(FOnlineStoreEOSV2WeakPtr(AsShared()));
66 Записывает в CallbackObj->CallbackLambda значение [this, OnComplete = FOnQueryOnlineStoreOffersComplete(Delegate)](const EOS_Ecom_QueryOffersCallbackInfo* Data) { CachedOfferIds.Reset(); CachedOffers.Reset(); if (Data->ResultCode == EOS_EResult::EOS_Success) { EOS_Ecom_GetOfferCountOptions CountOptions = { }; CountOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETOFFERCOUNT_API_LATEST, 1); CountOptions.LocalUserId = Data->LocalUserId; uint32 OfferCount = EOS_Ecom_GetOfferCount(EOSSubsystem->EcomHandle, &CountOptions); EOS_Ecom_CopyOfferByIndexOptions OfferOptions = { }; OfferOptions.ApiVersion = 3; UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYOFFERBYINDEX_API_LATEST, 3); OfferOptions.LocalUserId = Data->LocalUserId; for (uint32 OfferIndex = 0; OfferIndex < OfferCount; OfferIndex++) { EOS_Ecom_CatalogOffer* Offer = nullptr; OfferOptions.OfferIndex = OfferIndex; EOS_EResult OfferResult = EOS_Ecom_CopyOfferByIndex(EOSSubsystem->EcomHandle, &OfferOptions, &Offer); if (OfferResult == EOS_EResult::EOS_Success) { FOnlineStoreOfferRef OfferRef = MakeShared<FOnlineStoreOffer>(); //OfferId represents an EOS_Ecom_CatalogOfferId OfferRef->OfferId = Offer->Id ? FUniqueOfferId(StringCast<TCHAR>(Offer->Id).Get()) : FString(); OfferRef->Title = FText::FromString(Offer->TitleText ? StringCast<TCHAR>(Offer->TitleText).Get() : FString()); OfferRef->Description = FText::FromString(Offer->DescriptionText ? StringCast<TCHAR>(Offer->DescriptionText).Get() : FString()); OfferRef->LongDescription = FText::FromString(Offer->LongDescriptionText ? StringCast<TCHAR>(Offer->LongDescriptionText).Get() : FString()); OfferRef->ExpirationDate = FDateTime::FromUnixTimestamp(Offer->ExpirationTimestamp); OfferRef->CurrencyCode = Offer->CurrencyCode ? StringCast<TCHAR>(Offer->CurrencyCode).Get() : FString(); OfferRef->DynamicFields.Add(TEXT("bAvailableForPurchase"), LexToString(Offer->bAvailableForPurchase)); OfferRef->DynamicFields.Add(TEXT("PurchaseLimit"), LexToString(Offer->PurchaseLimit)); if (Offer->PriceResult == EOS_EResult::EOS_Success) { #if EOS_ECOM_CATALOGOFFER_API_LATEST >= 3 OfferRef->RegularPrice = Offer->OriginalPrice64; OfferRef->NumericPrice = Offer->CurrentPrice64; #else OfferRef->RegularPrice = Offer->OriginalPrice; OfferRef->NumericPrice = Offer->CurrentPrice; #endif OfferRef->DiscountType = Offer->DiscountPercentage == 0 ? EOnlineStoreOfferDiscountType::NotOnSale : EOnlineStoreOfferDiscountType::DiscountAmount; OfferRef->RegularPriceText = FText::AsCurrencyBase(OfferRef->RegularPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint); OfferRef->PriceText = FText::AsCurrencyBase(OfferRef->NumericPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint); } else { UE_LOG_ONLINE(Verbose, TEXT("[FOnlineStoreEOSV2::QueryOffers] Price Result %s Offer %s"), *LexToString(Offer->PriceResult), *OfferRef->OfferId); } CachedOffers.Add(OfferRef); CachedOfferIds.Add(OfferRef->OfferId); EOS_Ecom_CatalogOffer_Release(Offer); } else { UE_LOG_ONLINE(Warning, TEXT("[FOnlineStoreEOSV2::QueryOffers] EOS_Ecom_CopyOfferByIndex result code (%s)"), *LexToString(OfferResult)); continue; } } OnComplete.ExecuteIfBound(true, CachedOfferIds, TEXT("")); } else { FString ErrorString = FString::Printf(TEXT("result code (%s)"), *LexToString(Data->ResultCode)); UE_LOG_ONLINE(Error, TEXT("[FOnlineStoreEOSV2::QueryOffers] %s"), *ErrorString); OnComplete.ExecuteIfBound(false, CachedOfferIds, ErrorString); } }
140 Вызывает EOS_Ecom_QueryOffers(EOSSubsystem->EcomHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553308"></a>

## FOnlineStoreEOSV2::QueryOffers::__anon5aa6075a0102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 67 · function

```
FOnlineStoreEOSV2::QueryOffers::__anon5aa6075a0102(const EOS_Ecom_QueryOffersCallbackInfo* Data)
```

Лямбда AST · строки 67–139

```
66 Захват лямбды — [this, OnComplete = FOnQueryOnlineStoreOffersComplete(Delegate)]
68 Вызывает CachedOfferIds.Reset()
69 Вызывает CachedOffers.Reset()
71 Если (Data->ResultCode == EOS_EResult::EOS_Success)
73   Объявляет — EOS_Ecom_GetOfferCountOptions CountOptions = { };
74   Записывает в CountOptions.ApiVersion значение 1
75   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_GETOFFERCOUNT_API_LATEST, 1)
76   Записывает в CountOptions.LocalUserId значение Data->LocalUserId
77   Объявляет — uint32 OfferCount = EOS_Ecom_GetOfferCount(EOSSubsystem->EcomHandle, &CountOptions);
79   Объявляет — EOS_Ecom_CopyOfferByIndexOptions OfferOptions = { };
80   Записывает в OfferOptions.ApiVersion значение 3
81   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_ECOM_COPYOFFERBYINDEX_API_LATEST, 3)
82   Записывает в OfferOptions.LocalUserId значение Data->LocalUserId
84   Цикл — for (uint32 OfferIndex = 0; OfferIndex < OfferCount; OfferIndex++)
86     Объявляет — EOS_Ecom_CatalogOffer* Offer = nullptr;
87     Записывает в OfferOptions.OfferIndex значение OfferIndex
88     Объявляет — EOS_EResult OfferResult = EOS_Ecom_CopyOfferByIndex(EOSSubsystem->EcomHandle, &OfferOptions, &Offer);
89     Если (OfferResult == EOS_EResult::EOS_Success)
91       Объявляет — FOnlineStoreOfferRef OfferRef = MakeShared<FOnlineStoreOffer>();
93       Записывает в OfferRef->OfferId значение Offer->Id ? FUniqueOfferId(StringCast<TCHAR>(Offer->Id).Get()) : FString()
94       Записывает в OfferRef->Title значение FText::FromString(Offer->TitleText ? StringCast<TCHAR>(Offer->TitleText).Get() : FString())
95       Записывает в OfferRef->Description значение FText::FromString(Offer->DescriptionText ? StringCast<TCHAR>(Offer->DescriptionText).Get() : FString())
96       Записывает в OfferRef->LongDescription значение FText::FromString(Offer->LongDescriptionText ? StringCast<TCHAR>(Offer->LongDescriptionText).Get() : FString())
97       Записывает в OfferRef->ExpirationDate значение FDateTime::FromUnixTimestamp(Offer->ExpirationTimestamp)
98       Записывает в OfferRef->CurrencyCode значение Offer->CurrencyCode ? StringCast<TCHAR>(Offer->CurrencyCode).Get() : FString()
99       Вызывает OfferRef->DynamicFields.Add(TEXT("bAvailableForPurchase"), LexToString(Offer->bAvailableForPurchase))
100       Вызывает OfferRef->DynamicFields.Add(TEXT("PurchaseLimit"), LexToString(Offer->PurchaseLimit))
102       Если (Offer->PriceResult == EOS_EResult::EOS_Success)
104         Ветка препроцессора — #if EOS_ECOM_CATALOGOFFER_API_LATEST >= 3
105           Записывает в OfferRef->RegularPrice значение Offer->OriginalPrice64
106           Записывает в OfferRef->NumericPrice значение Offer->CurrentPrice64
107           Ветка препроцессора — #else
108             Записывает в OfferRef->RegularPrice значение Offer->OriginalPrice
109             Записывает в OfferRef->NumericPrice значение Offer->CurrentPrice
111         Записывает в OfferRef->DiscountType значение Offer->DiscountPercentage == 0 ? EOnlineStoreOfferDiscountType::NotOnSale : EOnlineStoreOfferDiscountType::DiscountAmount
112         Записывает в OfferRef->RegularPriceText значение FText::AsCurrencyBase(OfferRef->RegularPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint)
113         Записывает в OfferRef->PriceText значение FText::AsCurrencyBase(OfferRef->NumericPrice, OfferRef->CurrencyCode, NULL, Offer->DecimalPoint)
115       Иначе
117         Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FOnlineStoreEOSV2::QueryOffers] Price Result %s Offer %s"), *LexToString(Offer->PriceResult), *OfferRef->OfferId)
120       Вызывает CachedOffers.Add(OfferRef)
121       Вызывает CachedOfferIds.Add(OfferRef->OfferId)
123       Вызывает EOS_Ecom_CatalogOffer_Release(Offer)
125     Иначе
127       Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineStoreEOSV2::QueryOffers] EOS_Ecom_CopyOfferByIndex result code (%s)"), *LexToString(OfferResult))
128       Переходит к следующей итерации — continue;
131   Вызывает OnComplete.ExecuteIfBound(true, CachedOfferIds, TEXT(""))
133 Иначе
135   Объявляет — FString ErrorString = FString::Printf(TEXT("result code (%s)"), *LexToString(Data->ResultCode));
136   Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineStoreEOSV2::QueryOffers] %s"), *ErrorString)
137   Вызывает OnComplete.ExecuteIfBound(false, CachedOfferIds, ErrorString)
```

<a id="sym-553309"></a>

## FOnlineStoreEOSV2::GetOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 143 · function

```
void FOnlineStoreEOSV2::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

AST · строки 143–154

```
145 Вызывает OutOffers.Empty()
147 Если (CachedOffers.IsEmpty())
149   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] CachedOffers empty, call QueryOffers"), __FUNCTION__)
150   Завершает вызов без значения
153 Записывает в OutOffers значение CachedOffers
```

<a id="sym-553310"></a>

## FOnlineStoreEOSV2::GetOffer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 156 · function

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreEOSV2::GetOffer(const FUniqueOfferId & OfferId) const
```

AST · строки 156–168

```
158 Перебор — for (FOnlineStoreOfferRef Offer : CachedOffers)
160   Если (Offer->OfferId == OfferId)
162     Возвращает Offer
166 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] CachedOffers does not contain an offer with OfferId (%s)"), __FUNCTION__,*OfferId)
167 Возвращает nullptr
```

<a id="sym-553311"></a>

## FOnlineStoreEOSV2::HandleEcomExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 170 · function

```
bool FOnlineStoreEOSV2::HandleEcomExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 170–199

```
172 Если (!EOSSubsystem || !EOSSubsystem->UserManager.IsValid() || !EOSSubsystem->StoreInterfaceV2Ptr.IsValid())
174   Вызывает UE_LOG_ONLINE(Error, TEXT("[%hs] EOSSubsystem or UserManager or StoreInterfaceV2 invalid"), __FUNCTION__)
175   Возвращает false
178 Если (FParse::Command(&Cmd, TEXT("OFFERS")))
180   Вызывает QueryOffers(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(EOSSubsystem->UserManager->GetDefaultLocalUser()), FOnQueryOnlineStoreOffersComplete::CreateLambda([this](bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& ErrorStr) { if (bWasSuccessful) { UE_LOG_ONLINE(Log, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] QueryOffers success")); for (const FUniqueOfferId& OfferId : OfferIds) { UE_LOG_ONLINE(Log, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] OfferId: %s"), *OfferId); } } else { UE_LOG_ONLINE(Error, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] QueryOffers error (%s)"), *ErrorStr); } }))
196   Возвращает true
198 Возвращает false
```

<a id="sym-553312"></a>

## FOnlineStoreEOSV2::HandleEcomExec::__anon5aa6075a0202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.cpp, строка 182 · function

```
FOnlineStoreEOSV2::HandleEcomExec::__anon5aa6075a0202(bool bWasSuccessful, const TArray<FUniqueOfferId>& OfferIds, const FString& ErrorStr)
```

Лямбда AST · строки 182–195

```
181 Захват лямбды — [this]
183 Если (bWasSuccessful)
185   Вызывает UE_LOG_ONLINE(Log, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] QueryOffers success"))
186   Перебор — for (const FUniqueOfferId& OfferId : OfferIds)
188     Вызывает UE_LOG_ONLINE(Log, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] OfferId: %s"), *OfferId)
191 Иначе
193   Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineStoreEOSV2::HandleEcomExec] QueryOffers error (%s)"), *ErrorStr)
```

<a id="sym-553313"></a>

## FOnlineStoreEOSV2::~FOnlineStoreEOSV2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 23 · prototype

```
FOnlineStoreEOSV2::~FOnlineStoreEOSV2()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553314"></a>

## FOnlineStoreEOSV2::QueryCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 25 · prototype

```
void FOnlineStoreEOSV2::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553303)

<a id="sym-553315"></a>

## FOnlineStoreEOSV2::GetCategories

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 26 · prototype

```
void FOnlineStoreEOSV2::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553304)

<a id="sym-553316"></a>

## FOnlineStoreEOSV2::QueryOffersByFilter

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 27 · prototype

```
void FOnlineStoreEOSV2::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553305)

<a id="sym-553317"></a>

## FOnlineStoreEOSV2::QueryOffersById

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 28 · prototype

```
void FOnlineStoreEOSV2::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553306)

<a id="sym-553318"></a>

## FOnlineStoreEOSV2::GetOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 29 · prototype

```
void FOnlineStoreEOSV2::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553309)

<a id="sym-553319"></a>

## FOnlineStoreEOSV2::GetOffer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 30 · prototype

```
TSharedPtr<FOnlineStoreOffer> FOnlineStoreEOSV2::GetOffer(const FUniqueOfferId & OfferId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553310)

<a id="sym-553320"></a>

## FOnlineStoreEOSV2::FOnlineStoreEOSV2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 32 · prototype

```
FOnlineStoreEOSV2::FOnlineStoreEOSV2(FOnlineSubsystemEOS * InSubsystem)
```

[Разбор связанной реализации](symbols-0554.md#sym-553302)

<a id="sym-553321"></a>

## FOnlineStoreEOSV2::HandleEcomExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 34 · prototype

```
bool FOnlineStoreEOSV2::HandleEcomExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553311)

<a id="sym-553322"></a>

## FOnlineStoreEOSV2::FOnlineStoreEOSV2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 38 · prototype

```
FOnlineStoreEOSV2::FOnlineStoreEOSV2()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553323"></a>

## FOnlineStoreEOSV2::QueryOffers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineStoreEOSV2.h, строка 41 · prototype

```
void FOnlineStoreEOSV2::QueryOffers(const FUniqueNetId & UserId,const FOnQueryOnlineStoreOffersComplete & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553307)

Комментарий исходника

```
Retrieve Epic Games Store offers
```

<a id="sym-553324"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::FOnlineSubsystemEOSVoiceChatUserWrapper

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 48 · function

```
FOnlineSubsystemEOSVoiceChatUserWrapper::FOnlineSubsystemEOSVoiceChatUserWrapper(FEOSVoiceChatUser & InVoiceChatUser)
```

AST · строки 48–48

```
48 Инициализирует — : VoiceChatUser(InVoiceChatUser)
48 Пустое тело функции.
```

<a id="sym-553325"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::~FOnlineSubsystemEOSVoiceChatUserWrapper

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 49 · prototype

```
FOnlineSubsystemEOSVoiceChatUserWrapper::~FOnlineSubsystemEOSVoiceChatUserWrapper()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553326"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetSetting

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 52 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetSetting(const FString & Name,const FString & Value)
```

Передаёт управление VoiceChatUser.SetSetting с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает VoiceChatUser.SetSetting(Name, Value)
```

<a id="sym-553327"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetSetting

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 53 · function

```
FString FOnlineSubsystemEOSVoiceChatUserWrapper::GetSetting(const FString & Name)
```

Возвращает результат VoiceChatUser.GetSetting с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает VoiceChatUser.GetSetting(Name)
```

<a id="sym-553328"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioInputVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 54 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioInputVolume(float Volume)
```

Передаёт управление VoiceChatUser.SetAudioInputVolume с аргументами Volume. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает VoiceChatUser.SetAudioInputVolume(Volume)
```

<a id="sym-553329"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioOutputVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 55 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioOutputVolume(float Volume)
```

Передаёт управление VoiceChatUser.SetAudioOutputVolume с аргументами Volume. Сам вызов записан как отдельная инструкция.

AST · строки 55–55

```
55 Вызывает VoiceChatUser.SetAudioOutputVolume(Volume)
```

<a id="sym-553330"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioInputVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 56 · function

```
float FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioInputVolume() const
```

Возвращает результат VoiceChatUser.GetAudioInputVolume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает VoiceChatUser.GetAudioInputVolume()
```

<a id="sym-553331"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioOutputVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 57 · function

```
float FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioOutputVolume() const
```

Возвращает результат VoiceChatUser.GetAudioOutputVolume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает VoiceChatUser.GetAudioOutputVolume()
```

<a id="sym-553332"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioInputDeviceMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 58 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioInputDeviceMuted(bool bIsMuted)
```

Передаёт управление VoiceChatUser.SetAudioInputDeviceMuted с аргументами bIsMuted. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает VoiceChatUser.SetAudioInputDeviceMuted(bIsMuted)
```

<a id="sym-553333"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioOutputDeviceMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 59 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetAudioOutputDeviceMuted(bool bIsMuted)
```

Передаёт управление VoiceChatUser.SetAudioOutputDeviceMuted с аргументами bIsMuted. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает VoiceChatUser.SetAudioOutputDeviceMuted(bIsMuted)
```

<a id="sym-553334"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioInputDeviceMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 60 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioInputDeviceMuted() const
```

Возвращает результат VoiceChatUser.GetAudioInputDeviceMuted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает VoiceChatUser.GetAudioInputDeviceMuted()
```

<a id="sym-553335"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioOutputDeviceMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 61 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::GetAudioOutputDeviceMuted() const
```

Возвращает результат VoiceChatUser.GetAudioOutputDeviceMuted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает VoiceChatUser.GetAudioOutputDeviceMuted()
```

<a id="sym-553336"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAvailableInputDeviceInfos

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 62 · function

```
TArray<FVoiceChatDeviceInfo> FOnlineSubsystemEOSVoiceChatUserWrapper::GetAvailableInputDeviceInfos() const
```

Возвращает результат VoiceChatUser.GetAvailableInputDeviceInfos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает VoiceChatUser.GetAvailableInputDeviceInfos()
```

<a id="sym-553337"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetAvailableOutputDeviceInfos

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 63 · function

```
TArray<FVoiceChatDeviceInfo> FOnlineSubsystemEOSVoiceChatUserWrapper::GetAvailableOutputDeviceInfos() const
```

Возвращает результат VoiceChatUser.GetAvailableOutputDeviceInfos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает VoiceChatUser.GetAvailableOutputDeviceInfos()
```

<a id="sym-553338"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatAvailableAudioDevicesChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 64 · function

```
FOnVoiceChatAvailableAudioDevicesChangedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatAvailableAudioDevicesChanged()
```

Возвращает результат VoiceChatUser.OnVoiceChatAvailableAudioDevicesChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает VoiceChatUser.OnVoiceChatAvailableAudioDevicesChanged()
```

<a id="sym-553339"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetInputDeviceId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 65 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetInputDeviceId(const FString & InputDeviceId)
```

Передаёт управление VoiceChatUser.SetInputDeviceId с аргументами InputDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает VoiceChatUser.SetInputDeviceId(InputDeviceId)
```

<a id="sym-553340"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetOutputDeviceId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 66 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetOutputDeviceId(const FString & OutputDeviceId)
```

Передаёт управление VoiceChatUser.SetOutputDeviceId с аргументами OutputDeviceId. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает VoiceChatUser.SetOutputDeviceId(OutputDeviceId)
```

<a id="sym-553341"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetInputDeviceInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 67 · function

```
FVoiceChatDeviceInfo FOnlineSubsystemEOSVoiceChatUserWrapper::GetInputDeviceInfo() const
```

Возвращает результат VoiceChatUser.GetInputDeviceInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает VoiceChatUser.GetInputDeviceInfo()
```

<a id="sym-553342"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetOutputDeviceInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 68 · function

```
FVoiceChatDeviceInfo FOnlineSubsystemEOSVoiceChatUserWrapper::GetOutputDeviceInfo() const
```

Возвращает результат VoiceChatUser.GetOutputDeviceInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает VoiceChatUser.GetOutputDeviceInfo()
```

<a id="sym-553343"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetDefaultInputDeviceInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 69 · function

```
FVoiceChatDeviceInfo FOnlineSubsystemEOSVoiceChatUserWrapper::GetDefaultInputDeviceInfo() const
```

Возвращает результат VoiceChatUser.GetDefaultInputDeviceInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает VoiceChatUser.GetDefaultInputDeviceInfo()
```

<a id="sym-553344"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetDefaultOutputDeviceInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 70 · function

```
FVoiceChatDeviceInfo FOnlineSubsystemEOSVoiceChatUserWrapper::GetDefaultOutputDeviceInfo() const
```

Возвращает результат VoiceChatUser.GetDefaultOutputDeviceInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает VoiceChatUser.GetDefaultOutputDeviceInfo()
```

<a id="sym-553345"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::Login

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 71 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & Delegate)
```

AST · строки 71–76

```
73 Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: IVoiceChatUser::Login called on OSS EOS managed VoiceChatUser interface."))
74 Вызывает checkNoEntry()
75 Вызывает Delegate.ExecuteIfBound(PlayerName, VoiceChat::Errors::NotPermitted())
```

<a id="sym-553346"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::Logout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 77 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

AST · строки 77–82

```
79 Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: IVoiceChatUser::Logout called on OSS EOS managed VoiceChatUser interface."))
80 Вызывает checkNoEntry()
81 Вызывает Delegate.ExecuteIfBound(VoiceChatUser.GetLoggedInPlayerName(), VoiceChat::Errors::NotPermitted())
```

<a id="sym-553347"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::IsLoggingIn

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 83 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::IsLoggingIn() const
```

Возвращает результат VoiceChatUser.IsLoggingIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает VoiceChatUser.IsLoggingIn()
```

<a id="sym-553348"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::IsLoggedIn

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 84 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::IsLoggedIn() const
```

Возвращает результат VoiceChatUser.IsLoggedIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает VoiceChatUser.IsLoggedIn()
```

<a id="sym-553349"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatLoggedIn

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 85 · function

```
FOnVoiceChatLoggedInDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatLoggedIn()
```

Возвращает результат VoiceChatUser.OnVoiceChatLoggedIn без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает VoiceChatUser.OnVoiceChatLoggedIn()
```

<a id="sym-553350"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatLoggedOut

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 86 · function

```
FOnVoiceChatLoggedOutDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatLoggedOut()
```

Возвращает результат VoiceChatUser.OnVoiceChatLoggedOut без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 86–86

```
86 Возвращает VoiceChatUser.OnVoiceChatLoggedOut()
```

<a id="sym-553351"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetLoggedInPlayerName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 87 · function

```
FString FOnlineSubsystemEOSVoiceChatUserWrapper::GetLoggedInPlayerName() const
```

Возвращает результат VoiceChatUser.GetLoggedInPlayerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает VoiceChatUser.GetLoggedInPlayerName()
```

<a id="sym-553352"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::BlockPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 88 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::BlockPlayers(const TArray<FString> & PlayerNames)
```

Передаёт управление VoiceChatUser.BlockPlayers с аргументами PlayerNames. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает VoiceChatUser.BlockPlayers(PlayerNames)
```

<a id="sym-553353"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::UnblockPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 89 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::UnblockPlayers(const TArray<FString> & PlayerNames)
```

Возвращает результат VoiceChatUser.UnblockPlayers с аргументами PlayerNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает VoiceChatUser.UnblockPlayers(PlayerNames)
```

<a id="sym-553354"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::JoinChannel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 90 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

Передаёт управление VoiceChatUser.JoinChannel с аргументами ChannelName, ChannelCredentials, ChannelType, Delegate, Channel3dProperties. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает VoiceChatUser.JoinChannel(ChannelName, ChannelCredentials, ChannelType, Delegate, Channel3dProperties)
```

<a id="sym-553355"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::LeaveChannel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 91 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::LeaveChannel(const FString & ChannelName,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

Передаёт управление VoiceChatUser.LeaveChannel с аргументами ChannelName, Delegate. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает VoiceChatUser.LeaveChannel(ChannelName, Delegate)
```

<a id="sym-553356"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatChannelJoined

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 92 · function

```
FOnVoiceChatChannelJoinedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatChannelJoined()
```

Возвращает результат VoiceChatUser.OnVoiceChatChannelJoined без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 92–92

```
92 Возвращает VoiceChatUser.OnVoiceChatChannelJoined()
```

<a id="sym-553357"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatChannelExited

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 93 · function

```
FOnVoiceChatChannelExitedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatChannelExited()
```

Возвращает результат VoiceChatUser.OnVoiceChatChannelExited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 93–93

```
93 Возвращает VoiceChatUser.OnVoiceChatChannelExited()
```

<a id="sym-553358"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatCallStatsUpdated

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 95 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatCallStatsUpdated()
```

Возвращает результат VoiceChatUser.OnVoiceChatCallStatsUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–95

```
95 Возвращает VoiceChatUser.OnVoiceChatCallStatsUpdated()
```

<a id="sym-553359"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatCallStatsUpdated2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 97 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate2 & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatCallStatsUpdated2()
```

Возвращает результат VoiceChatUser.OnVoiceChatCallStatsUpdated2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–97

```
97 Возвращает VoiceChatUser.OnVoiceChatCallStatsUpdated2()
```

<a id="sym-553360"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannelCallStats

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 98 · function

```
TOptional<FVoiceChatCallStats> FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannelCallStats(const FString & ChannelName) const
```

Возвращает результат VoiceChatUser.GetChannelCallStats с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает VoiceChatUser.GetChannelCallStats(ChannelName)
```

<a id="sym-553361"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::Set3DPosition

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 99 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

Передаёт управление VoiceChatUser.Set3DPosition с аргументами ChannelName, Position. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает VoiceChatUser.Set3DPosition(ChannelName, Position)
```

<a id="sym-553362"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannels

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 100 · function

```
TArray<FString> FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannels() const
```

Возвращает результат VoiceChatUser.GetChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает VoiceChatUser.GetChannels()
```

<a id="sym-553363"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetPlayersInChannel

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 101 · function

```
TArray<FString> FOnlineSubsystemEOSVoiceChatUserWrapper::GetPlayersInChannel(const FString & ChannelName) const
```

Возвращает результат VoiceChatUser.GetPlayersInChannel с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает VoiceChatUser.GetPlayersInChannel(ChannelName)
```

<a id="sym-553364"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannelType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 102 · function

```
EVoiceChatChannelType FOnlineSubsystemEOSVoiceChatUserWrapper::GetChannelType(const FString & ChannelName) const
```

Возвращает результат VoiceChatUser.GetChannelType с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает VoiceChatUser.GetChannelType(ChannelName)
```

<a id="sym-553365"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerAdded

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 103 · function

```
FOnVoiceChatPlayerAddedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerAdded()
```

Возвращает результат VoiceChatUser.OnVoiceChatPlayerAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–103

```
103 Возвращает VoiceChatUser.OnVoiceChatPlayerAdded()
```

<a id="sym-553366"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerRemoved

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 104 · function

```
FOnVoiceChatPlayerRemovedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerRemoved()
```

Возвращает результат VoiceChatUser.OnVoiceChatPlayerRemoved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–104

```
104 Возвращает VoiceChatUser.OnVoiceChatPlayerRemoved()
```

<a id="sym-553367"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::IsPlayerTalking

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 105 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::IsPlayerTalking(const FString & PlayerName) const
```

Возвращает результат VoiceChatUser.IsPlayerTalking с аргументами PlayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает VoiceChatUser.IsPlayerTalking(PlayerName)
```

<a id="sym-553368"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerTalkingUpdated

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 106 · function

```
FOnVoiceChatPlayerTalkingUpdatedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerTalkingUpdated()
```

Возвращает результат VoiceChatUser.OnVoiceChatPlayerTalkingUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает VoiceChatUser.OnVoiceChatPlayerTalkingUpdated()
```

<a id="sym-553369"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetPlayerMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 107 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetPlayerMuted(const FString & PlayerName,bool bMuted)
```

Передаёт управление VoiceChatUser.SetPlayerMuted с аргументами PlayerName, bMuted. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает VoiceChatUser.SetPlayerMuted(PlayerName, bMuted)
```

<a id="sym-553370"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::IsPlayerMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 108 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::IsPlayerMuted(const FString & PlayerName) const
```

Возвращает результат VoiceChatUser.IsPlayerMuted с аргументами PlayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает VoiceChatUser.IsPlayerMuted(PlayerName)
```

<a id="sym-553371"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetChannelPlayerMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 109 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bMuted)
```

Передаёт управление VoiceChatUser.SetChannelPlayerMuted с аргументами ChannelName, PlayerName, bMuted. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает VoiceChatUser.SetChannelPlayerMuted(ChannelName, PlayerName, bMuted)
```

<a id="sym-553372"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::IsChannelPlayerMuted

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 110 · function

```
bool FOnlineSubsystemEOSVoiceChatUserWrapper::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

Возвращает результат VoiceChatUser.IsChannelPlayerMuted с аргументами ChannelName, PlayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает VoiceChatUser.IsChannelPlayerMuted(ChannelName, PlayerName)
```

<a id="sym-553373"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerMuteUpdated

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 111 · function

```
FOnVoiceChatPlayerMuteUpdatedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerMuteUpdated()
```

Возвращает результат VoiceChatUser.OnVoiceChatPlayerMuteUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–111

```
111 Возвращает VoiceChatUser.OnVoiceChatPlayerMuteUpdated()
```

<a id="sym-553374"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::SetPlayerVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 112 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::SetPlayerVolume(const FString & PlayerName,float Volume)
```

Передаёт управление VoiceChatUser.SetPlayerVolume с аргументами PlayerName, Volume. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает VoiceChatUser.SetPlayerVolume(PlayerName, Volume)
```

<a id="sym-553375"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetPlayerVolume

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 113 · function

```
float FOnlineSubsystemEOSVoiceChatUserWrapper::GetPlayerVolume(const FString & PlayerName) const
```

Возвращает результат VoiceChatUser.GetPlayerVolume с аргументами PlayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает VoiceChatUser.GetPlayerVolume(PlayerName)
```

<a id="sym-553376"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerVolumeUpdated

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 114 · function

```
FOnVoiceChatPlayerVolumeUpdatedDelegate & FOnlineSubsystemEOSVoiceChatUserWrapper::OnVoiceChatPlayerVolumeUpdated()
```

Возвращает результат VoiceChatUser.OnVoiceChatPlayerVolumeUpdated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 114–114

```
114 Возвращает VoiceChatUser.OnVoiceChatPlayerVolumeUpdated()
```

<a id="sym-553377"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToAllChannels

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 115 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToAllChannels()
```

Передаёт управление VoiceChatUser.TransmitToAllChannels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает VoiceChatUser.TransmitToAllChannels()
```

<a id="sym-553378"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToNoChannels

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 116 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToNoChannels()
```

Передаёт управление VoiceChatUser.TransmitToNoChannels без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает VoiceChatUser.TransmitToNoChannels()
```

<a id="sym-553379"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToSpecificChannels

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 117 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

Передаёт управление VoiceChatUser.TransmitToSpecificChannels с аргументами ChannelNames. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает VoiceChatUser.TransmitToSpecificChannels(ChannelNames)
```

<a id="sym-553380"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetTransmitMode

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 118 · function

```
EVoiceChatTransmitMode FOnlineSubsystemEOSVoiceChatUserWrapper::GetTransmitMode() const
```

Возвращает результат VoiceChatUser.GetTransmitMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает VoiceChatUser.GetTransmitMode()
```

<a id="sym-553381"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::GetTransmitChannels

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 119 · function

```
TSet<FString> FOnlineSubsystemEOSVoiceChatUserWrapper::GetTransmitChannels() const
```

Возвращает результат VoiceChatUser.GetTransmitChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает VoiceChatUser.GetTransmitChannels()
```

<a id="sym-553382"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::StartRecording

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 120 · function

```
FDelegateHandle FOnlineSubsystemEOSVoiceChatUserWrapper::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

Возвращает результат VoiceChatUser.StartRecording с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает VoiceChatUser.StartRecording(Delegate)
```

<a id="sym-553383"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::StopRecording

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 121 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::StopRecording(FDelegateHandle Handle)
```

Передаёт управление VoiceChatUser.StopRecording с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает VoiceChatUser.StopRecording(Handle)
```

<a id="sym-553384"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 122 · function

```
FDelegateHandle FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

Возвращает результат VoiceChatUser.RegisterOnVoiceChatAfterCaptureAudioReadDelegate с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–122

```
122 Возвращает VoiceChatUser.RegisterOnVoiceChatAfterCaptureAudioReadDelegate(Delegate)
```

<a id="sym-553385"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 123 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

Передаёт управление VoiceChatUser.UnregisterOnVoiceChatAfterCaptureAudioReadDelegate с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 123–123

```
123 Вызывает VoiceChatUser.UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(Handle)
```

<a id="sym-553386"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 124 · function

```
FDelegateHandle FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

Возвращает результат VoiceChatUser.RegisterOnVoiceChatBeforeCaptureAudioSentDelegate с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает VoiceChatUser.RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(Delegate)
```

<a id="sym-553387"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 125 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

Передаёт управление VoiceChatUser.UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 125–125

```
125 Вызывает VoiceChatUser.UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(Handle)
```

<a id="sym-553388"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 126 · function

```
FDelegateHandle FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

Возвращает результат VoiceChatUser.RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает VoiceChatUser.RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Delegate)
```

<a id="sym-553389"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 127 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

Передаёт управление VoiceChatUser.UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает VoiceChatUser.UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Handle)
```

<a id="sym-553390"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 128 · function

```
FDelegateHandle FOnlineSubsystemEOSVoiceChatUserWrapper::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

Возвращает результат VoiceChatUser.RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает VoiceChatUser.RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(Delegate)
```

<a id="sym-553391"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 129 · function

```
void FOnlineSubsystemEOSVoiceChatUserWrapper::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

Передаёт управление VoiceChatUser.UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает VoiceChatUser.UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(Handle)
```

<a id="sym-553392"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::InsecureGetLoginToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 130 · function

```
FString FOnlineSubsystemEOSVoiceChatUserWrapper::InsecureGetLoginToken(const FString & PlayerName)
```

Возвращает результат VoiceChatUser.InsecureGetLoginToken с аргументами PlayerName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает VoiceChatUser.InsecureGetLoginToken(PlayerName)
```

<a id="sym-553393"></a>

## FOnlineSubsystemEOSVoiceChatUserWrapper::InsecureGetJoinToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 131 · function

```
FString FOnlineSubsystemEOSVoiceChatUserWrapper::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

Возвращает результат VoiceChatUser.InsecureGetJoinToken с аргументами ChannelName, ChannelType, Channel3dProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает VoiceChatUser.InsecureGetJoinToken(ChannelName, ChannelType, Channel3dProperties)
```

<a id="sym-553394"></a>

## FOnlineSubsystemEOS::ModuleInit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 141 · function

```
void FOnlineSubsystemEOS::ModuleInit()
```

AST · строки 141–168

```
143 Вызывает LLM_SCOPE(ELLMTag::RealTimeCommunications)
145 Записывает в EOSHelpersPtr значение MakeShareable(new FPlatformEOSHelpers())
147 Объявляет — const FName EOSSharedModuleName = TEXT("EOSShared");
148 Если (!FModuleManager::Get().IsModuleLoaded(EOSSharedModuleName))
150   Вызывает FModuleManager::Get().LoadModuleChecked(EOSSharedModuleName)
152 Объявляет — IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get();
153 Если (!EOSSDKManager)
155   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: Missing IEOSSDKManager modular feature."))
156   Завершает вызов без значения
160 Если (!FForkProcessHelper::IsForkRequested() || FForkProcessHelper::IsForkedChildProcess())
162   Если (!EOSSDKManager->IsInitialized())
164     Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: EOSSDK not initialized"))
165     Завершает вызов без значения
```

<a id="sym-553395"></a>

## FOnlineSubsystemEOS::ModuleShutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 170 · function

```
void FOnlineSubsystemEOS::ModuleShutdown()
```

AST · строки 170–182

```
172 Операция — #define DESTRUCT_INTERFACE(Interface) \ if (Interface.IsValid()) \ { \ ensure(Interface.IsUnique()); \ Interface = nullptr; \ }
179 Вызывает DESTRUCT_INTERFACE(EOSHelpersPtr)
181 Операция — #undef DESTRUCT_INTERFACE
```

<a id="sym-553396"></a>

## FOnlineSubsystemEOS::PlatformCreate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 185 · function

```
bool FOnlineSubsystemEOS::PlatformCreate()
```

AST · строки 185–277

```
187 Объявляет — const FEOSSettings& EOSSettings = UEOSSettings::GetSettings();
189 Если (EOSSettings.bUseNamedPlatformConfig)
191   Записывает в EOSPlatformHandle значение EOSSDKManager->CreatePlatform(EOSSettings.PlatformConfigName, InstanceName == FOnlineSubsystemImpl::DefaultInstanceName ? NAME_None : InstanceName)
192   Вызывает UE_CLOG_ONLINE(!EOSPlatformHandle.IsValid(), Error, TEXT("FOnlineSubsystemEOS::PlatformCreate() PlatformConfigName=%s failed"), *EOSSettings.PlatformConfigName)
194   Возвращает EOSPlatformHandle.IsValid()
197 Объявляет — FEOSArtifactSettings ArtifactSettings;
198 Если (!UEOSSettings::GetSelectedArtifactSettings(ArtifactSettings))
200   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS::PlatformCreate() GetSelectedArtifactSettings failed"))
201   Возвращает false
204 Объявляет — const auto ClientIdUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.ClientId);
205 Объявляет — const auto ClientSecretUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.ClientSecret);
206 Объявляет — const auto ProductIdUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.ProductId);
207 Объявляет — const auto SandboxIdUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.SandboxId);
208 Объявляет — const auto DeploymentIdUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.DeploymentId);
209 Объявляет — const auto EncryptionKeyUtf8 = StringCast<UTF8CHAR>(*ArtifactSettings.EncryptionKey);
212 Объявляет — EOS_Platform_Options PlatformOptions = {};
213 Записывает в PlatformOptions.ApiVersion значение 14
214 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_OPTIONS_API_LATEST, 15)
215 Записывает в PlatformOptions.ClientCredentials.ClientId значение reinterpret_cast<const char*>(ArtifactSettings.ClientId.IsEmpty() ? nullptr : (const char*)ClientIdUtf8.Get())
216 Записывает в PlatformOptions.ClientCredentials.ClientSecret значение ArtifactSettings.ClientSecret.IsEmpty() ? nullptr : (const char*)ClientSecretUtf8.Get()
217 Записывает в PlatformOptions.ProductId значение ArtifactSettings.ProductId.IsEmpty() ? nullptr : (const char*)ProductIdUtf8.Get()
218 Записывает в PlatformOptions.SandboxId значение ArtifactSettings.SandboxId.IsEmpty() ? nullptr : (const char*)SandboxIdUtf8.Get()
219 Записывает в PlatformOptions.DeploymentId значение ArtifactSettings.DeploymentId.IsEmpty() ? nullptr : (const char*)DeploymentIdUtf8.Get()
220 Записывает в PlatformOptions.EncryptionKey значение ArtifactSettings.EncryptionKey.IsEmpty() ? nullptr : (const char*)EncryptionKeyUtf8.Get()
221 Записывает в PlatformOptions.bIsServer значение IsRunningDedicatedServer() ? EOS_TRUE : EOS_FALSE
222 Записывает в PlatformOptions.Reserved значение nullptr
223 Записывает в PlatformOptions.TaskNetworkTimeoutSeconds значение nullptr
225 Объявляет — uint64 OverlayFlags = 0;
226 Если (!EOSSettings.bEnableOverlay)
228   Обновляет OverlayFlags операцией |= с EOS_PF_DISABLE_OVERLAY
230 Если (!EOSSettings.bEnableSocialOverlay)
232   Обновляет OverlayFlags операцией |= с EOS_PF_DISABLE_SOCIAL_OVERLAY
234 Ветка препроцессора — #if WITH_EDITOR
235   Если (GIsEditor && EOSSettings.bEnableEditorOverlay)
237     Обновляет OverlayFlags операцией |= с EOS_PF_LOADING_IN_EDITOR
242 Объявляет — const bool bEditorOverlayAllowed = EOSSettings.bEnableEditorOverlay && InstanceName == FOnlineSubsystemImpl::DefaultInstanceName;
243 Объявляет — const bool bOverlayAllowed = IsRunningGame() || bEditorOverlayAllowed;
245 Записывает в PlatformOptions.Flags значение bOverlayAllowed ? OverlayFlags : EOS_PF_DISABLE_OVERLAY
248 Объявляет — FString CacheDir;
250 Объявляет — const FString CacheDirBase = EOSSDKManager->GetCacheDirBase();
252 Если (!CacheDirBase.IsEmpty())
254   Записывает в CacheDir значение CacheDirBase / ArtifactSettings.ArtifactName / EOSSettings.CacheDir
256 Объявляет — const auto CacheDirUtf8 = StringCast<UTF8CHAR>(*CacheDir);
257 Записывает в PlatformOptions.CacheDirectory значение CacheDir.IsEmpty() ? nullptr : (const char*)CacheDirUtf8.Get()
259 Ветка препроцессора — #if WITH_EOS_RTC
260   Объявляет — EOS_Platform_RTCOptions RtcOptions = { 0 };
261   Записывает в RtcOptions.ApiVersion значение 3
262   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_RTCOPTIONS_API_LATEST, 3)
263   Записывает в RtcOptions.PlatformSpecificOptions значение nullptr
264   Записывает в RtcOptions.BackgroundMode значение EOSSettings.RTCBackgroundMode
265   Записывает в RtcOptions.Reserved значение nullptr
266   Записывает в PlatformOptions.RTCOptions значение EOSSettings.bUseEOSRTC ? &RtcOptions : nullptr
269 Записывает в EOSPlatformHandle значение EOSHelpersPtr->CreatePlatform(PlatformOptions)
270 Если (EOSPlatformHandle == nullptr)
272   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS::PlatformCreate() failed to init EOS platform"))
273   Возвращает false
276 Возвращает true
```

<a id="sym-553397"></a>

## FOnlineSubsystemEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 279 · function

```
bool FOnlineSubsystemEOS::Init()
```

AST · строки 279–496

```
281 Объявляет — bool bShouldEnforceBeingLaunchedByEGS = false;
282 Вызывает GConfig->GetBool(TEXT("/Script/OnlineSubsystemEOS.EOSSettings"), TEXT("bShouldEnforceBeingLaunchedByEGS"), bShouldEnforceBeingLaunchedByEGS, GEngineIni)
283 Если (bShouldEnforceBeingLaunchedByEGS)
285   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: Support for bShouldEnforceBeingLaunchedByEGS has been removed, please delete this config entry and instead set bUseLauncherChecks=true in your .Target.cs file(s)"))
286   Возвращает false
289 Записывает в EOSSDKManager значение IEOSSDKManager::Get()
290 Если (!EOSSDKManager)
292   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to get EOSSDKManager interface"))
293   Возвращает false
296 Если (!EOSSDKManager->IsInitialized())
298   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: EOSSDK not initialized"))
299   Возвращает false
302 Если (!PlatformCreate())
304   Возвращает false
308 Записывает в AuthHandle значение EOS_Platform_GetAuthInterface(*EOSPlatformHandle)
309 Если (AuthHandle == nullptr)
311   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get auth handle"))
312   Возвращает false
314 Записывает в UserInfoHandle значение EOS_Platform_GetUserInfoInterface(*EOSPlatformHandle)
315 Если (UserInfoHandle == nullptr)
317   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get user info handle"))
318   Возвращает false
320 Записывает в UIHandle значение EOS_Platform_GetUIInterface(*EOSPlatformHandle)
321 Если (UIHandle == nullptr)
323   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get UI handle"))
324   Возвращает false
326 Записывает в FriendsHandle значение EOS_Platform_GetFriendsInterface(*EOSPlatformHandle)
327 Если (FriendsHandle == nullptr)
329   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get friends handle"))
330   Возвращает false
332 Записывает в PresenceHandle значение EOS_Platform_GetPresenceInterface(*EOSPlatformHandle)
333 Если (PresenceHandle == nullptr)
335   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get presence handle"))
336   Возвращает false
338 Записывает в ConnectHandle значение EOS_Platform_GetConnectInterface(*EOSPlatformHandle)
339 Если (ConnectHandle == nullptr)
341   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get connect handle"))
342   Возвращает false
344 Записывает в SessionsHandle значение EOS_Platform_GetSessionsInterface(*EOSPlatformHandle)
345 Если (SessionsHandle == nullptr)
347   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get sessions handle"))
348   Возвращает false
350 Записывает в StatsHandle значение EOS_Platform_GetStatsInterface(*EOSPlatformHandle)
351 Если (StatsHandle == nullptr)
353   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get stats handle"))
354   Возвращает false
356 Записывает в LeaderboardsHandle значение EOS_Platform_GetLeaderboardsInterface(*EOSPlatformHandle)
357 Если (LeaderboardsHandle == nullptr)
359   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get leaderboards handle"))
360   Возвращает false
362 Записывает в MetricsHandle значение EOS_Platform_GetMetricsInterface(*EOSPlatformHandle)
363 Если (MetricsHandle == nullptr)
365   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get metrics handle"))
366   Возвращает false
368 Записывает в AchievementsHandle значение EOS_Platform_GetAchievementsInterface(*EOSPlatformHandle)
369 Если (AchievementsHandle == nullptr)
371   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get achievements handle"))
372   Возвращает false
374 Записывает в EcomHandle значение EOS_Platform_GetEcomInterface(*EOSPlatformHandle)
375 Если (EcomHandle == nullptr)
377   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get ecom handle"))
378   Возвращает false
380 Записывает в PlayerSanctionHandle значение EOS_Platform_GetSanctionsInterface(*EOSPlatformHandle)
381 Если (PlayerSanctionHandle == nullptr)
383   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get player sanction handle"))
384   Возвращает false
386 Записывает в PlayerReportHandle значение EOS_Platform_GetReportsInterface(*EOSPlatformHandle)
387 Если (PlayerReportHandle == nullptr)
389   Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get player report handle"))
390   Возвращает false
394 Объявляет — FString EncryptionKey, ArtifactName;
396 Объявляет — const FEOSSettings& EOSSettings = UEOSSettings::GetSettings();
397 Если (EOSSettings.bUseNamedPlatformConfig)
399   Если (const FEOSSDKPlatformConfig* PlatformConfig = EOSSDKManager->GetPlatformConfig(EOSSettings.PlatformConfigName))
401     Записывает в ProductId значение PlatformConfig->ProductId
402     Записывает в EncryptionKey значение PlatformConfig->EncryptionKey
403     Записывает в ArtifactName значение PlatformConfig->Name
405   Иначе
408     Вызывает checkNoEntry()
409     Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineSubsystemEOS::Init] GetPlatformConfig failed"))
410     Возвращает false
413 Иначе
415   Объявляет — FEOSArtifactSettings ArtifactSettings;
416   Если (UEOSSettings::GetSelectedArtifactSettings(ArtifactSettings))
418     Записывает в ProductId значение ArtifactSettings.ProductId
419     Записывает в EncryptionKey значение ArtifactSettings.EncryptionKey
420     Записывает в ArtifactName значение ArtifactSettings.ArtifactName
422   Иначе
425     Вызывает checkNoEntry()
426     Вызывает UE_LOG_ONLINE(Error, TEXT("[FOnlineSubsystemEOS::Init] GetSelectedArtifactSettings failed"))
427     Возвращает false
431 Записывает в TitleStorageHandle значение EOS_Platform_GetTitleStorageInterface(*EOSPlatformHandle)
432 Если (TitleStorageHandle)
434   Записывает в TitleFileInterfacePtr значение MakeShared<FOnlineTitleFileEOS>(this)
436 Иначе
436   Если (EncryptionKey.IsEmpty())
438     Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemEOS: ArtifactName=[%s] EncryptionKey unset, TitleFile interface unavailable."), *ArtifactName)
440   Иначе
442     Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get title storage handle"))
443     Возвращает false
446 Записывает в PlayerDataStorageHandle значение EOS_Platform_GetPlayerDataStorageInterface(*EOSPlatformHandle)
447 Если (PlayerDataStorageHandle)
449   Записывает в UserCloudInterfacePtr значение MakeShared<FOnlineUserCloudEOS>(this)
451 Иначе
451   Если (EncryptionKey.IsEmpty())
453     Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemEOS: ArtifactName=[%s] EncryptionKey unset, UserCloud interface unavailable."), *ArtifactName)
455   Иначе
457     Вызывает UE_LOG_ONLINE(Error, TEXT("FOnlineSubsystemEOS: failed to init EOS platform, couldn't get player data storage handle"))
458     Возвращает false
461 Записывает в SocketSubsystem значение MakeShareable(new FSocketSubsystemEOS(EOSPlatformHandle, MakeShareable(new FSocketSubsystemEOSUtils_OnlineSubsystemEOS(*this))))
462 Вызывает check(SocketSubsystem)
463 Объявляет — FString ErrorMessage;
464 Если (!SocketSubsystem->Init(ErrorMessage))
466   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSubsystemEOS::Init] Unable to initialize Socket Subsystem. Error=[%s]"), *ErrorMessage)
469 Записывает в UserManager значение MakeShared<FUserManagerEOS>(this)
470 Вызывает UserManager->Init()
471 Записывает в SessionInterfacePtr значение MakeShared<FOnlineSessionEOS>(this)
472 Вызывает SessionInterfacePtr->Init()
473 Записывает в StatsInterfacePtr значение MakeShared<FOnlineStatsEOS>(this)
474 Записывает в LeaderboardsInterfacePtr значение MakeShared<FOnlineLeaderboardsEOS>(this)
475 Записывает в AchievementsInterfacePtr значение MakeShared<FOnlineAchievementsEOS>(this)
476 Записывает в PlayerSanctionEOSPtr значение MakeShared<FOnlinePlayerSanctionEOS>(this)
477 Записывает в PlayerReportInterfacePtr значение MakeShared<FOnlinePlayerReportEOS>(this)
479 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
480 Если (Settings.bUseNewEcomFlow)
482   Записывает в EntitlementsInterfacePtr значение MakeShared<FOnlineEntitlementsEOS>(this)
483   Записывает в PurchaseInterfacePtr значение MakeShared<FOnlinePurchaseEOS>(this)
484   Записывает в StoreInterfaceV2Ptr значение MakeShared<FOnlineStoreEOSV2>(this)
486 Иначе
488   Записывает в StoreInterfacePtr значение MakeShared<FOnlineStoreEOS>(this)
489   Вызывает UE_LOG_ONLINE(Warning, TEXT("[FOnlineSubsystemEOS::Init] bUseNewEcomFlow set to false. Note the old ecom flow will be deprecated in a future version"))
493 Вызывает StartTicker()
495 Возвращает true
```

<a id="sym-553398"></a>

## FOnlineSubsystemEOS::Shutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 498 · function

```
bool FOnlineSubsystemEOS::Shutdown()
```

AST · строки 498–542

```
500 Вызывает UE_LOG_ONLINE(VeryVerbose, TEXT("FOnlineSubsystemEOS::Shutdown()"))
503 Если (EOSPlatformHandle)
505   Вызывает EOS_Platform_Tick(*EOSPlatformHandle)
508 Вызывает StopTicker()
510 Если (SocketSubsystem)
512   Вызывает SocketSubsystem->Shutdown()
513   Записывает в SocketSubsystem значение nullptr
517 Записывает в UserManager значение nullptr
518 Записывает в SessionInterfacePtr значение nullptr
519 Записывает в StatsInterfacePtr значение nullptr
520 Записывает в LeaderboardsInterfacePtr значение nullptr
521 Записывает в AchievementsInterfacePtr значение nullptr
522 Записывает в TitleFileInterfacePtr значение nullptr
523 Записывает в UserCloudInterfacePtr значение nullptr
524 Записывает в EntitlementsInterfacePtr значение nullptr
525 Записывает в PurchaseInterfacePtr значение nullptr
526 Записывает в StoreInterfaceV2Ptr значение nullptr
527 Записывает в StoreInterfacePtr значение nullptr
529 Ветка препроцессора — #if WITH_EOSVOICECHAT
530   Перебор — for (TPair<FUniqueNetIdRef, FOnlineSubsystemEOSVoiceChatUserWrapperRef>& Pair : LocalVoiceChatUsers)
532     Объявляет — FOnlineSubsystemEOSVoiceChatUserWrapperRef& VoiceChatUserWrapper = Pair.Value;
533     Вызывает VoiceChatInterface->ReleaseUser(&VoiceChatUserWrapper->VoiceChatUser)
535   Вызывает LocalVoiceChatUsers.Reset()
536   Записывает в VoiceChatInterface значение nullptr
539 Записывает в EOSPlatformHandle значение nullptr
541 Возвращает FOnlineSubsystemImpl::Shutdown()
```

<a id="sym-553399"></a>

## FOnlineSubsystemEOS::Tick

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 544 · function

```
bool FOnlineSubsystemEOS::Tick(float DeltaTime)
```

AST · строки 544–555

```
546 Если (!bTickerStarted)
548   Возвращает true
551 Вызывает SessionInterfacePtr->Tick(DeltaTime)
552 Вызывает FOnlineSubsystemImpl::Tick(DeltaTime)
554 Возвращает true
```

<a id="sym-553400"></a>

## FOnlineSubsystemEOS::Exec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 557 · function

```
bool FOnlineSubsystemEOS::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 557–607

```
559 Если (FOnlineSubsystemImpl::Exec(InWorld, Cmd, Ar))
561   Возвращает true
564 Объявляет — bool bWasHandled = false;
565 Если (UserManager != nullptr && FParse::Command(&Cmd, TEXT("FRIENDS")))
567   Записывает в bWasHandled значение UserManager->HandleFriendsExec(InWorld, Cmd, Ar)
569 Иначе
569   Если (StoreInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("ECOM")))
571     Записывает в bWasHandled значение StoreInterfacePtr->HandleEcomExec(InWorld, Cmd, Ar)
573   Иначе
573     Если (StoreInterfaceV2Ptr != nullptr && FParse::Command(&Cmd, TEXT("ECOM")))
575       Записывает в bWasHandled значение StoreInterfaceV2Ptr->HandleEcomExec(InWorld, Cmd, Ar)
577     Иначе
577       Если (PurchaseInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("PURCHASE")))
579         Записывает в bWasHandled значение PurchaseInterfacePtr->HandlePurchaseExec(InWorld, Cmd, Ar)
581       Иначе
581         Если (EntitlementsInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("ENTITLEMENTS")))
583           Записывает в bWasHandled значение EntitlementsInterfacePtr->HandleEntitlementsExec(InWorld, Cmd, Ar)
585         Иначе
585           Если (LeaderboardsInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("LEADERBOARDS")))
587             Записывает в bWasHandled значение LeaderboardsInterfacePtr->HandleLeaderboardsExec(InWorld, Cmd, Ar)
589           Иначе
589             Если (SessionInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("SESSION")))
591               Записывает в bWasHandled значение SessionInterfacePtr->HandleSessionExec(InWorld, Cmd, Ar)
593             Иначе
593               Если (TitleFileInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("TITLEFILE")))
595                 Записывает в bWasHandled значение TitleFileInterfacePtr->HandleTitleFileExec(InWorld, Cmd, Ar)
597               Иначе
597                 Если (UserCloudInterfacePtr != nullptr && FParse::Command(&Cmd, TEXT("USERCLOUD")))
599                   Записывает в bWasHandled значение UserCloudInterfacePtr->HandleUserCloudExec(InWorld, Cmd, Ar)
601                 Иначе
603                   Записывает в bWasHandled значение false
606 Возвращает bWasHandled
```

<a id="sym-553401"></a>

## FOnlineSubsystemEOS::ReloadConfigs

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 609 · function

```
void FOnlineSubsystemEOS::ReloadConfigs(const TSet<FString> & ConfigSections)
```

AST · строки 609–638

```
611 Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemEOS::ReloadConfigs"))
614 Объявляет — const bool bWasInitialized = EOSPlatformHandle != nullptr;
615 Объявляет — const bool bConfigChanged = ConfigSections.Find(GetDefault<UEOSSettings>()->GetClass()->GetPathName()) != nullptr;
616 Объявляет — const bool bRestartRequired = bWasInitialized && bConfigChanged;
618 Если (bRestartRequired)
620   Вызывает UE_LOG_ONLINE(Verbose, TEXT("FOnlineSubsystemEOS::ReloadConfigs: Restarting subsystem to pick up changes."))
621   Вызывает PreUnload()
622   Вызывает Shutdown()
626 Вызывает TriggerOnConfigChangedDelegates(ConfigSections)
629 Если (bConfigChanged)
631   Вызывает GetMutableDefault<UEOSSettings>()->ReloadConfig()
634 Если (bRestartRequired)
636   Вызывает Init()
```

<a id="sym-553402"></a>

## FOnlineSubsystemEOS::GetAppId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 640 · function

```
FString FOnlineSubsystemEOS::GetAppId() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–643

```
642 Возвращает TEXT("")
```

<a id="sym-553403"></a>

## FOnlineSubsystemEOS::GetOnlineServiceName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 645 · function

```
FText FOnlineSubsystemEOS::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemEOS", "OnlineServiceName", "EOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 645–648

```
647 Возвращает NSLOCTEXT("OnlineSubsystemEOS", "OnlineServiceName", "EOS")
```

<a id="sym-553404"></a>

## FOnlineSubsystemEOS::FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 650 · function

```
FOnlineSubsystemEOS::FOnlineSubsystemEOS(FName InInstanceName)
```

AST · строки 650–679

```
650 Инициализирует — : IOnlineSubsystemEOS(EOS_SUBSYSTEM, InInstanceName) , EOSSDKManager(nullptr) , AuthHandle(nullptr) , UIHandle(nullptr) , FriendsHandle(nullptr) , UserInfoHandle(nullptr) , PresenceHandle(nullptr) , ConnectHandle(nullptr) , SessionsHandle(nullptr) , StatsHandle(nullptr) , LeaderboardsHandle(nullptr) , MetricsHandle(nullptr) , AchievementsHandle(nullptr) , EcomHandle(nullptr) , TitleStorageHandle(nullptr) , PlayerDataStorageHandle(nullptr) , UserManager(nullptr) , SessionInterfacePtr(nullptr) , LeaderboardsInterfacePtr(nullptr) , AchievementsInterfacePtr(nullptr) , StoreInterfacePtr(nullptr) , TitleFileInterfacePtr(nullptr) , UserCloudInterfacePtr(nullptr) , EntitlementsInterfacePtr(nullptr) , PurchaseInterfacePtr(nullptr) , StoreInterfaceV2Ptr(nullptr)
678 Вызывает StopTicker()
```

<a id="sym-553405"></a>

## FOnlineSubsystemEOS::GetSessionInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 681 · function

```
IOnlineSessionPtr FOnlineSubsystemEOS::GetSessionInterface() const
```

AST · строки 681–684

```
683 Возвращает SessionInterfacePtr
```

<a id="sym-553406"></a>

## FOnlineSubsystemEOS::GetFriendsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 686 · function

```
IOnlineFriendsPtr FOnlineSubsystemEOS::GetFriendsInterface() const
```

AST · строки 686–689

```
688 Возвращает UserManager
```

<a id="sym-553407"></a>

## FOnlineSubsystemEOS::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 691 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemEOS::GetSharedCloudInterface() const
```

AST · строки 691–695

```
693 Вызывает UE_LOG_ONLINE(Error, TEXT("Shared Cloud Interface Requested"))
694 Возвращает nullptr
```

<a id="sym-553408"></a>

## FOnlineSubsystemEOS::GetUserCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 697 · function

```
IOnlineUserCloudPtr FOnlineSubsystemEOS::GetUserCloudInterface() const
```

AST · строки 697–700

```
699 Возвращает UserCloudInterfacePtr
```

<a id="sym-553409"></a>

## FOnlineSubsystemEOS::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 702 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemEOS::GetEntitlementsInterface() const
```

AST · строки 702–717

```
704 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
705 Если (Settings.bUseNewEcomFlow)
707   Возвращает EntitlementsInterfacePtr
709 Иначе
711   Вызывает UE_CALL_ONCE([]() { UE_LOG_ONLINE(Warning, TEXT("Entitlements Interface Requested - only supported with bUseNewEcomFlow")); })
715   Возвращает nullptr
```

<a id="sym-553410"></a>

## FOnlineSubsystemEOS::GetEntitlementsInterface::__anon58cc96d40102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 712 · function

```
FOnlineSubsystemEOS::GetEntitlementsInterface::__anon58cc96d40102()
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — []
713 Вызывает UE_LOG_ONLINE(Warning, TEXT("Entitlements Interface Requested - only supported with bUseNewEcomFlow"))
```

<a id="sym-553411"></a>

## FOnlineSubsystemEOS::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 719 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemEOS::GetLeaderboardsInterface() const
```

AST · строки 719–722

```
721 Возвращает LeaderboardsInterfacePtr
```

<a id="sym-553412"></a>

## FOnlineSubsystemEOS::GetVoiceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 724 · function

```
IOnlineVoicePtr FOnlineSubsystemEOS::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 724–727

```
726 Возвращает nullptr
```

<a id="sym-553413"></a>

## FOnlineSubsystemEOS::GetExternalUIInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 729 · function

```
IOnlineExternalUIPtr FOnlineSubsystemEOS::GetExternalUIInterface() const
```

AST · строки 729–732

```
731 Возвращает UserManager
```

<a id="sym-553414"></a>

## FOnlineSubsystemEOS::GetIdentityInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 734 · function

```
IOnlineIdentityPtr FOnlineSubsystemEOS::GetIdentityInterface() const
```

AST · строки 734–737

```
736 Возвращает UserManager
```

<a id="sym-553415"></a>

## FOnlineSubsystemEOS::GetTitleFileInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 739 · function

```
IOnlineTitleFilePtr FOnlineSubsystemEOS::GetTitleFileInterface() const
```

AST · строки 739–742

```
741 Возвращает TitleFileInterfacePtr
```

<a id="sym-553416"></a>

## FOnlineSubsystemEOS::GetStoreV2Interface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 744 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemEOS::GetStoreV2Interface() const
```

AST · строки 744–755

```
746 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
747 Если (Settings.bUseNewEcomFlow)
749   Возвращает StoreInterfaceV2Ptr
751 Иначе
753   Возвращает StoreInterfacePtr
```

<a id="sym-553417"></a>

## FOnlineSubsystemEOS::GetPurchaseInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 757 · function

```
IOnlinePurchasePtr FOnlineSubsystemEOS::GetPurchaseInterface() const
```

AST · строки 757–768

```
759 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
760 Если (Settings.bUseNewEcomFlow)
762   Возвращает PurchaseInterfacePtr
764 Иначе
766   Возвращает StoreInterfacePtr
```

<a id="sym-553418"></a>

## FOnlineSubsystemEOS::GetAchievementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 770 · function

```
IOnlineAchievementsPtr FOnlineSubsystemEOS::GetAchievementsInterface() const
```

AST · строки 770–773

```
772 Возвращает AchievementsInterfacePtr
```

<a id="sym-553419"></a>

## FOnlineSubsystemEOS::GetUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 775 · function

```
IOnlineUserPtr FOnlineSubsystemEOS::GetUserInterface() const
```

AST · строки 775–778

```
777 Возвращает UserManager
```

<a id="sym-553420"></a>

## FOnlineSubsystemEOS::GetPresenceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 780 · function

```
IOnlinePresencePtr FOnlineSubsystemEOS::GetPresenceInterface() const
```

AST · строки 780–783

```
782 Возвращает UserManager
```

<a id="sym-553421"></a>

## FOnlineSubsystemEOS::GetStatsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 785 · function

```
IOnlineStatsPtr FOnlineSubsystemEOS::GetStatsInterface() const
```

AST · строки 785–788

```
787 Возвращает StatsInterfacePtr
```

<a id="sym-553422"></a>

## FOnlineSubsystemEOS::GetPlayerSanctionEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 790 · function

```
IOnlinePlayerSanctionEOSPtr FOnlineSubsystemEOS::GetPlayerSanctionEOSInterface() const
```

AST · строки 790–793

```
792 Возвращает PlayerSanctionEOSPtr
```

<a id="sym-553423"></a>

## FOnlineSubsystemEOS::GetPlayerReportEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 795 · function

```
IOnlinePlayerReportEOSPtr FOnlineSubsystemEOS::GetPlayerReportEOSInterface() const
```

AST · строки 795–798

```
797 Возвращает PlayerReportInterfacePtr
```

<a id="sym-553424"></a>

## FOnlineSubsystemEOS::GetVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 800 · function

```
IVoiceChatUser * FOnlineSubsystemEOS::GetVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

AST · строки 800–855

```
802 Объявляет — IVoiceChatUser* Result = nullptr;
804 Ветка препроцессора — #if WITH_EOSVOICECHAT
805   Если (!VoiceChatInterface)
807     Если (FEOSVoiceChatFactory* EOSVoiceChatFactory = FEOSVoiceChatFactory::Get())
809       Записывает в VoiceChatInterface значение EOSVoiceChatFactory->CreateInstanceWithPlatform(EOSPlatformHandle)
811       Если (VoiceChatInterface)
813         Если (VoiceChatInterface->Initialize())
815           Объявляет — TOptional<bool> bConnectResult;
816           Вызывает VoiceChatInterface->Connect(FOnVoiceChatConnectCompleteDelegate::CreateLambda( [&bConnectResult](const FVoiceChatResult& VoiceChatResult) { bConnectResult = VoiceChatResult.IsSuccess(); }))
822           Если (!bConnectResult.IsSet() || !bConnectResult.GetValue())
824             Вызывает UE_LOG_ONLINE(Warning, TEXT("GetVoiceChatUserInterface: VoiceChat Connect failed"))
825             Вызывает VoiceChatInterface.Reset()
828         Иначе
830           Вызывает UE_LOG_ONLINE(Warning, TEXT("GetVoiceChatUserInterface: VoiceChat Initialize failed"))
831           Вызывает VoiceChatInterface.Reset()
837   Если (VoiceChatInterface && UserManager->IsLocalUser(LocalUserId))
839     Если (FOnlineSubsystemEOSVoiceChatUserWrapperRef* WrapperPtr = LocalVoiceChatUsers.Find(LocalUserId.AsShared()))
841       Записывает в Result значение &WrapperPtr->Get()
843     Иначе
845       Объявляет — FEOSVoiceChatUser* VoiceChatUser = static_cast<FEOSVoiceChatUser*>(VoiceChatInterface->CreateUser());
846       Вызывает VoiceChatUser->Login(UserManager->GetPlatformUserIdFromUniqueNetId(LocalUserId), LexToString(FUniqueNetIdEOS::Cast(LocalUserId).GetProductUserId()), FString(), FOnVoiceChatLoginCompleteDelegate())
848       Объявляет — const FOnlineSubsystemEOSVoiceChatUserWrapperRef& Wrapper = LocalVoiceChatUsers.Emplace(LocalUserId.AsShared(), MakeShared<FOnlineSubsystemEOSVoiceChatUserWrapper, ESPMode::ThreadSafe>(*VoiceChatUser));
849       Записывает в Result значение &Wrapper.Get()
854 Возвращает Result
```

<a id="sym-553425"></a>

## FOnlineSubsystemEOS::GetVoiceChatUserInterface::__anon58cc96d40202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 818 · function

```
FOnlineSubsystemEOS::GetVoiceChatUserInterface::__anon58cc96d40202(const FVoiceChatResult& VoiceChatResult)
```

Лямбда AST · строки 818–820

```
817 Захват лямбды — [&bConnectResult]
819 Записывает в bConnectResult значение VoiceChatResult.IsSuccess()
```

<a id="sym-553426"></a>

## FOnlineSubsystemEOS::QueryUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 857 · function

```
void FOnlineSubsystemEOS::QueryUniqueNetId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,const FOnQueryUniqueNetIdComplete & Callback)
```

AST · строки 857–877

```
859 Если (UserManager)
861   Объявляет — FUserManagerEOS::FResolveUniqueNetIdCallback ResolveUniqueNetIdCallback = [Callback](FUniqueNetIdEOSRef ResolvedUniqueNetId, const FOnlineError& Error) { Callback.ExecuteIfBound(ResolvedUniqueNetId, Error); };
866   Вызывает UserManager->ResolveUniqueNetId(LocalUserNum, ProductUserId, ResolveUniqueNetIdCallback)
868 Иначе
870   Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to query UniqueNetId for ProductUserId. UserManager not valid."))
872   Вызывает ExecuteNextTick([Callback]() { Callback.ExecuteIfBound(FUniqueNetIdEOS::EmptyId(), FOnlineError(EOnlineErrorResult::MissingInterface)); })
```

<a id="sym-553427"></a>

## FOnlineSubsystemEOS::QueryUniqueNetId::__anon58cc96d40302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 862 · function

```
FOnlineSubsystemEOS::QueryUniqueNetId::__anon58cc96d40302(FUniqueNetIdEOSRef ResolvedUniqueNetId, const FOnlineError& Error)
```

Лямбда AST · строки 862–864

```
861 Захват лямбды — [Callback]
863 Вызывает Callback.ExecuteIfBound(ResolvedUniqueNetId, Error)
```

<a id="sym-553428"></a>

## FOnlineSubsystemEOS::QueryUniqueNetId::__anon58cc96d40402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 873 · function

```
FOnlineSubsystemEOS::QueryUniqueNetId::__anon58cc96d40402()
```

Лямбда AST · строки 873–875

```
872 Захват лямбды — [Callback]
874 Вызывает Callback.ExecuteIfBound(FUniqueNetIdEOS::EmptyId(), FOnlineError(EOnlineErrorResult::MissingInterface))
```

<a id="sym-553429"></a>

## FOnlineSubsystemEOS::GetEOSVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 879 · function

```
FEOSVoiceChatUser * FOnlineSubsystemEOS::GetEOSVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

AST · строки 879–889

```
881 Объявляет — FEOSVoiceChatUser* Result = nullptr;
882 Ветка препроцессора — #if WITH_EOSVOICECHAT
883   Если (IVoiceChatUser* Wrapper = GetVoiceChatUserInterface(LocalUserId))
885     Записывает в Result значение &static_cast<FOnlineSubsystemEOSVoiceChatUserWrapper*>(Wrapper)->VoiceChatUser
888 Возвращает Result
```

<a id="sym-553430"></a>

## FOnlineSubsystemEOS::ReleaseVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.cpp, строка 891 · function

```
void FOnlineSubsystemEOS::ReleaseVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

AST · строки 891–903

```
893 Ветка препроцессора — #if WITH_EOSVOICECHAT
894   Если (VoiceChatInterface)
896     Если (FOnlineSubsystemEOSVoiceChatUserWrapperRef* WrapperPtr = LocalVoiceChatUsers.Find(LocalUserId.AsShared()))
898       Вызывает VoiceChatInterface->ReleaseUser(&(**WrapperPtr).VoiceChatUser)
899       Вызывает LocalVoiceChatUsers.Remove(LocalUserId.AsShared())
```

<a id="sym-553431"></a>

## FOnlineSubsystemEOS::~FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 75 · prototype

```
FOnlineSubsystemEOS::~FOnlineSubsystemEOS()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553432"></a>

## FOnlineSubsystemEOS::ModuleInit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 78 · prototype

```
void FOnlineSubsystemEOS::ModuleInit()
```

[Разбор связанной реализации](symbols-0554.md#sym-553394)

Комментарий исходника

```
Used to be called before RHIInit()
```

<a id="sym-553433"></a>

## FOnlineSubsystemEOS::ModuleShutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 79 · prototype

```
void FOnlineSubsystemEOS::ModuleShutdown()
```

[Разбор связанной реализации](symbols-0554.md#sym-553395)

<a id="sym-553434"></a>

## FOnlineSubsystemEOS::GetEOSHelpers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 81 · function

```
FPlatformEOSHelpersPtr FOnlineSubsystemEOS::GetEOSHelpers()
```

AST · строки 81–81

```
81 Возвращает EOSHelpersPtr
```

<a id="sym-553435"></a>

## FOnlineSubsystemEOS::GetVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 84 · prototype

```
IVoiceChatUser * FOnlineSubsystemEOS::GetVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553424)

Комментарий исходника

```
IOnlineSubsystemEOS
```

<a id="sym-553436"></a>

## FOnlineSubsystemEOS::GetEOSPlatformHandle

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 85 · function

```
IEOSPlatformHandlePtr FOnlineSubsystemEOS::GetEOSPlatformHandle() const
```

AST · строки 85–85

```
85 Возвращает EOSPlatformHandle
```

<a id="sym-553437"></a>

## FOnlineSubsystemEOS::QueryUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 86 · prototype

```
void FOnlineSubsystemEOS::QueryUniqueNetId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,const FOnQueryUniqueNetIdComplete & Callback)
```

[Разбор связанной реализации](symbols-0554.md#sym-553426)

<a id="sym-553438"></a>

## FOnlineSubsystemEOS::GetSessionInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 89 · prototype

```
IOnlineSessionPtr FOnlineSubsystemEOS::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553405)

Комментарий исходника

```
IOnlineSubsystem
```

<a id="sym-553439"></a>

## FOnlineSubsystemEOS::GetFriendsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 90 · prototype

```
IOnlineFriendsPtr FOnlineSubsystemEOS::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553406)

<a id="sym-553440"></a>

## FOnlineSubsystemEOS::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 91 · prototype

```
IOnlineSharedCloudPtr FOnlineSubsystemEOS::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553407)

<a id="sym-553441"></a>

## FOnlineSubsystemEOS::GetUserCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 92 · prototype

```
IOnlineUserCloudPtr FOnlineSubsystemEOS::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553408)

<a id="sym-553442"></a>

## FOnlineSubsystemEOS::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 93 · prototype

```
IOnlineEntitlementsPtr FOnlineSubsystemEOS::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553409)

<a id="sym-553443"></a>

## FOnlineSubsystemEOS::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 94 · prototype

```
IOnlineLeaderboardsPtr FOnlineSubsystemEOS::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553411)

<a id="sym-553444"></a>

## FOnlineSubsystemEOS::GetVoiceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 95 · prototype

```
IOnlineVoicePtr FOnlineSubsystemEOS::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553412)

<a id="sym-553445"></a>

## FOnlineSubsystemEOS::GetExternalUIInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 96 · prototype

```
IOnlineExternalUIPtr FOnlineSubsystemEOS::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553413)

<a id="sym-553446"></a>

## FOnlineSubsystemEOS::GetIdentityInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 97 · prototype

```
IOnlineIdentityPtr FOnlineSubsystemEOS::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553414)

<a id="sym-553447"></a>

## FOnlineSubsystemEOS::GetTitleFileInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 98 · prototype

```
IOnlineTitleFilePtr FOnlineSubsystemEOS::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553415)

<a id="sym-553448"></a>

## FOnlineSubsystemEOS::GetStoreV2Interface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 99 · prototype

```
IOnlineStoreV2Ptr FOnlineSubsystemEOS::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553416)

<a id="sym-553449"></a>

## FOnlineSubsystemEOS::GetPurchaseInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 100 · prototype

```
IOnlinePurchasePtr FOnlineSubsystemEOS::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553417)

<a id="sym-553450"></a>

## FOnlineSubsystemEOS::GetAchievementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 101 · prototype

```
IOnlineAchievementsPtr FOnlineSubsystemEOS::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553418)

<a id="sym-553451"></a>

## FOnlineSubsystemEOS::GetUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 102 · prototype

```
IOnlineUserPtr FOnlineSubsystemEOS::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553419)

<a id="sym-553452"></a>

## FOnlineSubsystemEOS::GetPresenceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 103 · prototype

```
IOnlinePresencePtr FOnlineSubsystemEOS::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553420)

<a id="sym-553453"></a>

## FOnlineSubsystemEOS::GetOnlineServiceName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 104 · prototype

```
FText FOnlineSubsystemEOS::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553403)

<a id="sym-553454"></a>

## FOnlineSubsystemEOS::GetStatsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 105 · prototype

```
IOnlineStatsPtr FOnlineSubsystemEOS::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553421)

<a id="sym-553455"></a>

## FOnlineSubsystemEOS::GetPlayerSanctionEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 106 · prototype

```
IOnlinePlayerSanctionEOSPtr FOnlineSubsystemEOS::GetPlayerSanctionEOSInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553422)

<a id="sym-553456"></a>

## FOnlineSubsystemEOS::GetPlayerReportEOSInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 107 · prototype

```
IOnlinePlayerReportEOSPtr FOnlineSubsystemEOS::GetPlayerReportEOSInterface() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553423)

<a id="sym-553457"></a>

## FOnlineSubsystemEOS::Exec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 108 · prototype

```
bool FOnlineSubsystemEOS::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553400)

<a id="sym-553458"></a>

## FOnlineSubsystemEOS::ReloadConfigs

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 109 · prototype

```
void FOnlineSubsystemEOS::ReloadConfigs(const TSet<FString> & ConfigSections)
```

[Разбор связанной реализации](symbols-0554.md#sym-553401)

<a id="sym-553459"></a>

## FOnlineSubsystemEOS::GetGroupsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 111 · function

```
IOnlineGroupsPtr FOnlineSubsystemEOS::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 111–111

```
111 Возвращает nullptr
```

<a id="sym-553460"></a>

## FOnlineSubsystemEOS::GetPartyInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 112 · function

```
IOnlinePartyPtr FOnlineSubsystemEOS::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 112–112

```
112 Возвращает nullptr
```

<a id="sym-553461"></a>

## FOnlineSubsystemEOS::GetTimeInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 113 · function

```
IOnlineTimePtr FOnlineSubsystemEOS::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–113

```
113 Возвращает nullptr
```

<a id="sym-553462"></a>

## FOnlineSubsystemEOS::GetEventsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 114 · function

```
IOnlineEventsPtr FOnlineSubsystemEOS::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 114–114

```
114 Возвращает nullptr
```

<a id="sym-553463"></a>

## FOnlineSubsystemEOS::GetSharingInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 115 · function

```
IOnlineSharingPtr FOnlineSubsystemEOS::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 115–115

```
115 Возвращает nullptr
```

<a id="sym-553464"></a>

## FOnlineSubsystemEOS::GetMessageInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 116 · function

```
IOnlineMessagePtr FOnlineSubsystemEOS::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 116–116

```
116 Возвращает nullptr
```

<a id="sym-553465"></a>

## FOnlineSubsystemEOS::GetChatInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 117 · function

```
IOnlineChatPtr FOnlineSubsystemEOS::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 117–117

```
117 Возвращает nullptr
```

<a id="sym-553466"></a>

## FOnlineSubsystemEOS::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 118 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemEOS::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 118–118

```
118 Возвращает nullptr
```

<a id="sym-553467"></a>

## FOnlineSubsystemEOS::GetTournamentInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 119 · function

```
IOnlineTournamentPtr FOnlineSubsystemEOS::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 119–119

```
119 Возвращает nullptr
```

<a id="sym-553468"></a>

## FOnlineSubsystemEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 122 · prototype

```
bool FOnlineSubsystemEOS::Init()
```

[Разбор связанной реализации](symbols-0554.md#sym-553397)

<a id="sym-553469"></a>

## FOnlineSubsystemEOS::Shutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 123 · prototype

```
bool FOnlineSubsystemEOS::Shutdown()
```

[Разбор связанной реализации](symbols-0554.md#sym-553398)

<a id="sym-553470"></a>

## FOnlineSubsystemEOS::GetAppId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 124 · prototype

```
FString FOnlineSubsystemEOS::GetAppId() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553402)

<a id="sym-553471"></a>

## FOnlineSubsystemEOS::Tick

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 127 · prototype

```
bool FOnlineSubsystemEOS::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0554.md#sym-553399)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-553472"></a>

## FOnlineSubsystemEOS::FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 130 · prototype

```
FOnlineSubsystemEOS::FOnlineSubsystemEOS()
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553473"></a>

## FOnlineSubsystemEOS::FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 131 · prototype

```
FOnlineSubsystemEOS::FOnlineSubsystemEOS(FName InInstanceName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553404)

<a id="sym-553474"></a>

## FOnlineSubsystemEOS::GetEOSVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 186 · prototype

```
FEOSVoiceChatUser * FOnlineSubsystemEOS::GetEOSVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553429)

<a id="sym-553475"></a>

## FOnlineSubsystemEOS::ReleaseVoiceChatUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 187 · prototype

```
void FOnlineSubsystemEOS::ReleaseVoiceChatUserInterface(const FUniqueNetId & LocalUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553430)

<a id="sym-553476"></a>

## FOnlineSubsystemEOS::PlatformCreate

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 190 · prototype

```
bool FOnlineSubsystemEOS::PlatformCreate()
```

[Разбор связанной реализации](symbols-0554.md#sym-553396)

<a id="sym-553477"></a>

## FOnlineSubsystemEOS::FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 202 · function

```
FOnlineSubsystemEOS::FOnlineSubsystemEOS(FName InInstanceName)
```

AST · строки 202–205

```
202 Инициализирует — : FOnlineSubsystemImpl(EOS_SUBSYSTEM, InInstanceName)
204 Пустое тело функции.
```

<a id="sym-553478"></a>

## FOnlineSubsystemEOS::~FOnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 207 · prototype

```
FOnlineSubsystemEOS::~FOnlineSubsystemEOS()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553479"></a>

## FOnlineSubsystemEOS::GetSessionInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 209 · function

```
IOnlineSessionPtr FOnlineSubsystemEOS::GetSessionInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 209–209

```
209 Возвращает nullptr
```

<a id="sym-553480"></a>

## FOnlineSubsystemEOS::GetFriendsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 210 · function

```
IOnlineFriendsPtr FOnlineSubsystemEOS::GetFriendsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–210

```
210 Возвращает nullptr
```

<a id="sym-553481"></a>

## FOnlineSubsystemEOS::GetGroupsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 211 · function

```
IOnlineGroupsPtr FOnlineSubsystemEOS::GetGroupsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 211–211

```
211 Возвращает nullptr
```

<a id="sym-553482"></a>

## FOnlineSubsystemEOS::GetPartyInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 212 · function

```
IOnlinePartyPtr FOnlineSubsystemEOS::GetPartyInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 212–212

```
212 Возвращает nullptr
```

<a id="sym-553483"></a>

## FOnlineSubsystemEOS::GetSharedCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 213 · function

```
IOnlineSharedCloudPtr FOnlineSubsystemEOS::GetSharedCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 213–213

```
213 Возвращает nullptr
```

<a id="sym-553484"></a>

## FOnlineSubsystemEOS::GetUserCloudInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 214 · function

```
IOnlineUserCloudPtr FOnlineSubsystemEOS::GetUserCloudInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 214–214

```
214 Возвращает nullptr
```

<a id="sym-553485"></a>

## FOnlineSubsystemEOS::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 215 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemEOS::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 215–215

```
215 Возвращает nullptr
```

<a id="sym-553486"></a>

## FOnlineSubsystemEOS::GetLeaderboardsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 216 · function

```
IOnlineLeaderboardsPtr FOnlineSubsystemEOS::GetLeaderboardsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 216–216

```
216 Возвращает nullptr
```

<a id="sym-553487"></a>

## FOnlineSubsystemEOS::GetVoiceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 217 · function

```
IOnlineVoicePtr FOnlineSubsystemEOS::GetVoiceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 217–217

```
217 Возвращает nullptr
```

<a id="sym-553488"></a>

## FOnlineSubsystemEOS::GetExternalUIInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 218 · function

```
IOnlineExternalUIPtr FOnlineSubsystemEOS::GetExternalUIInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 218–218

```
218 Возвращает nullptr
```

<a id="sym-553489"></a>

## FOnlineSubsystemEOS::GetTimeInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 219 · function

```
IOnlineTimePtr FOnlineSubsystemEOS::GetTimeInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 219–219

```
219 Возвращает nullptr
```

<a id="sym-553490"></a>

## FOnlineSubsystemEOS::GetIdentityInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 220 · function

```
IOnlineIdentityPtr FOnlineSubsystemEOS::GetIdentityInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 220–220

```
220 Возвращает nullptr
```

<a id="sym-553491"></a>

## FOnlineSubsystemEOS::GetTitleFileInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 221 · function

```
IOnlineTitleFilePtr FOnlineSubsystemEOS::GetTitleFileInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 221–221

```
221 Возвращает nullptr
```

<a id="sym-553492"></a>

## FOnlineSubsystemEOS::GetStoreV2Interface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 222 · function

```
IOnlineStoreV2Ptr FOnlineSubsystemEOS::GetStoreV2Interface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 222–222

```
222 Возвращает nullptr
```

<a id="sym-553493"></a>

## FOnlineSubsystemEOS::GetPurchaseInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 223 · function

```
IOnlinePurchasePtr FOnlineSubsystemEOS::GetPurchaseInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 223–223

```
223 Возвращает nullptr
```

<a id="sym-553494"></a>

## FOnlineSubsystemEOS::GetEntitlementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 224 · function

```
IOnlineEntitlementsPtr FOnlineSubsystemEOS::GetEntitlementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 224–224

```
224 Возвращает nullptr
```

<a id="sym-553495"></a>

## FOnlineSubsystemEOS::GetEventsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 225 · function

```
IOnlineEventsPtr FOnlineSubsystemEOS::GetEventsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 225–225

```
225 Возвращает nullptr
```

<a id="sym-553496"></a>

## FOnlineSubsystemEOS::GetAchievementsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 226 · function

```
IOnlineAchievementsPtr FOnlineSubsystemEOS::GetAchievementsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 226–226

```
226 Возвращает nullptr
```

<a id="sym-553497"></a>

## FOnlineSubsystemEOS::GetSharingInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 227 · function

```
IOnlineSharingPtr FOnlineSubsystemEOS::GetSharingInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 227–227

```
227 Возвращает nullptr
```

<a id="sym-553498"></a>

## FOnlineSubsystemEOS::GetUserInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 228 · function

```
IOnlineUserPtr FOnlineSubsystemEOS::GetUserInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 228–228

```
228 Возвращает nullptr
```

<a id="sym-553499"></a>

## FOnlineSubsystemEOS::GetMessageInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 229 · function

```
IOnlineMessagePtr FOnlineSubsystemEOS::GetMessageInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 229–229

```
229 Возвращает nullptr
```

<a id="sym-553500"></a>

## FOnlineSubsystemEOS::GetPresenceInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 230 · function

```
IOnlinePresencePtr FOnlineSubsystemEOS::GetPresenceInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 230–230

```
230 Возвращает nullptr
```

<a id="sym-553501"></a>

## FOnlineSubsystemEOS::GetChatInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 231 · function

```
IOnlineChatPtr FOnlineSubsystemEOS::GetChatInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 231–231

```
231 Возвращает nullptr
```

<a id="sym-553502"></a>

## FOnlineSubsystemEOS::GetStatsInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 232 · function

```
IOnlineStatsPtr FOnlineSubsystemEOS::GetStatsInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 232–232

```
232 Возвращает nullptr
```

<a id="sym-553503"></a>

## FOnlineSubsystemEOS::GetTurnBasedInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 233 · function

```
IOnlineTurnBasedPtr FOnlineSubsystemEOS::GetTurnBasedInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 233–233

```
233 Возвращает nullptr
```

<a id="sym-553504"></a>

## FOnlineSubsystemEOS::GetTournamentInterface

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 234 · function

```
IOnlineTournamentPtr FOnlineSubsystemEOS::GetTournamentInterface() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–234

```
234 Возвращает nullptr
```

<a id="sym-553505"></a>

## FOnlineSubsystemEOS::GetOnlineServiceName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 235 · function

```
FText FOnlineSubsystemEOS::GetOnlineServiceName() const
```

Возвращает результат NSLOCTEXT с аргументами "OnlineSubsystemEOS", "OnlineServiceName", "EOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает NSLOCTEXT("OnlineSubsystemEOS", "OnlineServiceName", "EOS")
```

<a id="sym-553506"></a>

## FOnlineSubsystemEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 237 · function

```
bool FOnlineSubsystemEOS::Init()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 237–237

```
237 Возвращает false
```

<a id="sym-553507"></a>

## FOnlineSubsystemEOS::Shutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 238 · function

```
bool FOnlineSubsystemEOS::Shutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–238

```
238 Возвращает true
```

<a id="sym-553508"></a>

## FOnlineSubsystemEOS::GetAppId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOS.h, строка 239 · function

```
FString FOnlineSubsystemEOS::GetAppId() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает TEXT("")
```

<a id="sym-553509"></a>

## FOnlineFactoryEOS::FOnlineFactoryEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 34 · function

```
FOnlineFactoryEOS::FOnlineFactoryEOS()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-553510"></a>

## FOnlineFactoryEOS::~FOnlineFactoryEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 35 · function

```
FOnlineFactoryEOS::~FOnlineFactoryEOS()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-553511"></a>

## FOnlineFactoryEOS::CreateSubsystem

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 37 · function

```
IOnlineSubsystemPtr FOnlineFactoryEOS::CreateSubsystem(FName InstanceName)
```

AST · строки 37–48

```
39 Объявляет — FOnlineSubsystemEOSPtr OnlineSub = MakeShared<FOnlineSubsystemEOS, ESPMode::ThreadSafe>(InstanceName);
40 Если (!OnlineSub->Init())
42   Вызывает UE_LOG_ONLINE(Warning, TEXT("EOS API failed to initialize!"))
43   Вызывает OnlineSub->Shutdown()
44   Записывает в OnlineSub значение nullptr
47 Возвращает OnlineSub
```

<a id="sym-553512"></a>

## FOnlineSubsystemEOSModule::FOnlineSubsystemEOSModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 58 · prototype

```
FOnlineSubsystemEOSModule::FOnlineSubsystemEOSModule()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553513"></a>

## FOnlineSubsystemEOSModule::~FOnlineSubsystemEOSModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 60 · prototype

```
FOnlineSubsystemEOSModule::~FOnlineSubsystemEOSModule()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553514"></a>

## FOnlineSubsystemEOSModule::OnPostEngineInit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 63 · prototype

```
void FOnlineSubsystemEOSModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0554.md#sym-553522)

<a id="sym-553515"></a>

## FOnlineSubsystemEOSModule::OnPreExit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 64 · prototype

```
void FOnlineSubsystemEOSModule::OnPreExit()
```

[Разбор связанной реализации](symbols-0554.md#sym-553523)

<a id="sym-553516"></a>

## FOnlineSubsystemEOSModule::StartupModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 69 · prototype

```
void FOnlineSubsystemEOSModule::StartupModule()
```

[Разбор связанной реализации](symbols-0554.md#sym-553521)

<a id="sym-553517"></a>

## FOnlineSubsystemEOSModule::ShutdownModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 70 · prototype

```
void FOnlineSubsystemEOSModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0554.md#sym-553524)

<a id="sym-553518"></a>

## FOnlineSubsystemEOSModule::SupportsDynamicReloading

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 71 · function

```
bool FOnlineSubsystemEOSModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–74

```
73 Возвращает false
```

<a id="sym-553519"></a>

## FOnlineSubsystemEOSModule::SupportsAutomaticShutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 76 · function

```
bool FOnlineSubsystemEOSModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–79

```
78 Возвращает false
```

<a id="sym-553520"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 86 · prototype

```
IMPLEMENT_MODULE(FOnlineSubsystemEOSModule,OnlineSubsystemEOS)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-553521"></a>

## FOnlineSubsystemEOSModule::StartupModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 88 · function

```
void FOnlineSubsystemEOSModule::StartupModule()
```

AST · строки 88–111

```
90 Если (FParse::Param(FCommandLine::Get(), TEXT("NoEOS")))
92   Завершает вызов без значения
95 Записывает в EOSFactory значение MakeUnique<FOnlineFactoryEOS>()
98 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
99 Вызывает OSS.RegisterPlatformService(EOS_SUBSYSTEM, EOSFactory.Get())
101 Ветка препроцессора — #if WITH_EOS_SDK
103   Вызывает FOnlineSubsystemEOS::ModuleInit()
104   Вызывает UEOSSettings::ModuleInit()
107 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FOnlineSubsystemEOSModule::OnPostEngineInit)
109   Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FOnlineSubsystemEOSModule::OnPreExit)
```

<a id="sym-553522"></a>

## FOnlineSubsystemEOSModule::OnPostEngineInit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 114 · function

```
void FOnlineSubsystemEOSModule::OnPostEngineInit()
```

AST · строки 114–123

```
116 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
118   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Online Subsystem EOS", LOCTEXT("OSSEOSSettingsName", "Online Subsystem EOS"), LOCTEXT("OSSEOSSettingsDescription", "Configure Online Subsystem EOS"), GetMutableDefault<UEOSSettings>())
```

<a id="sym-553523"></a>

## FOnlineSubsystemEOSModule::OnPreExit

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 127 · function

```
void FOnlineSubsystemEOSModule::OnPreExit()
```

AST · строки 127–133

```
129 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
131   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Online Subsystem EOS")
```

<a id="sym-553524"></a>

## FOnlineSubsystemEOSModule::ShutdownModule

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSModule.cpp, строка 136 · function

```
void FOnlineSubsystemEOSModule::ShutdownModule()
```

AST · строки 136–154

```
138 Ветка препроцессора — #if WITH_EDITOR
139   Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
140   Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
143 Ветка препроцессора — #if WITH_EOS_SDK
144   Вызывает FOnlineSubsystemEOS::ModuleShutdown()
145   Вызывает UEOSSettings::ModuleShutdown()
148 Объявляет — FOnlineSubsystemModule& OSS = FModuleManager::GetModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem");
149 Вызывает OSS.UnregisterPlatformService(EOS_SUBSYSTEM)
151 Вызывает EOSFactory.Reset()
153 Вызывает TLazySingleton<FUniqueNetIdEOSRegistry>::TearDown()
```

<a id="sym-553525"></a>

## FUniqueNetIdEOS::Cast

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 13 · function

```
const FUniqueNetIdEOS & FUniqueNetIdEOS::Cast(const FUniqueNetId & NetId)
```

Границы Ctags · строки 13–17

```
15 Вызывает check(GetTypeStatic() == NetId.GetType())
16 Возвращает *static_cast<const FUniqueNetIdEOS*>(&NetId)
```

<a id="sym-553526"></a>

## FUniqueNetIdEOS::EmptyId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 19 · function

```
const FUniqueNetIdEOSRef & FUniqueNetIdEOS::EmptyId()
```

Границы Ctags · строки 19–23

```
21 Объявляет — static const FUniqueNetIdEOSRef EmptyId(Create());
22 Возвращает EmptyId
```

<a id="sym-553527"></a>

## FUniqueNetIdEOS::DedicatedServerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 25 · function

```
const FUniqueNetIdEOSRef & FUniqueNetIdEOS::DedicatedServerId()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static const FUniqueNetIdEOSRef DedicatedServerId(Create(EOS_DedicatedServer_ID_RawBytes, EOS_ID_BYTE_SIZE));
28 Возвращает DedicatedServerId
```

<a id="sym-553528"></a>

## FUniqueNetIdEOS::GetTypeStatic

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 31 · function

```
FName FUniqueNetIdEOS::GetTypeStatic()
```

AST · строки 31–35

```
33 Объявляет — static FName NAME_Eos(TEXT("EOS"));
34 Возвращает NAME_Eos
```

<a id="sym-553529"></a>

## FUniqueNetIdEOS::GetType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 37 · function

```
FName FUniqueNetIdEOS::GetType() const
```

Возвращает результат GetTypeStatic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает GetTypeStatic()
```

<a id="sym-553530"></a>

## FUniqueNetIdEOS::GetBytes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 42 · function

```
const uint8 * FUniqueNetIdEOS::GetBytes() const
```

AST · строки 42–45

```
44 Возвращает RawBytes
```

<a id="sym-553531"></a>

## FUniqueNetIdEOS::GetSize

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 47 · function

```
int32 FUniqueNetIdEOS::GetSize() const
```

AST · строки 47–50

```
49 Возвращает EOS_ID_BYTE_SIZE
```

<a id="sym-553532"></a>

## FUniqueNetIdEOS::IsDSValue

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 52 · function

```
bool FUniqueNetIdEOS::IsDSValue() const
```

AST · строки 52–55

```
54 Возвращает ProductUserId == EOS_ProductUserId(EOS_DedicatedServer_ID)
```

<a id="sym-553533"></a>

## FUniqueNetIdEOS::IsValid

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 57 · function

```
bool FUniqueNetIdEOS::IsValid() const
```

AST · строки 57–60

```
59 Возвращает IsDSValue() || EOS_EpicAccountId_IsValid(EpicAccountId) || EOS_ProductUserId_IsValid(ProductUserId)
```

<a id="sym-553534"></a>

## FUniqueNetIdEOS::GetEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 62 · function

```
const EOS_EpicAccountId FUniqueNetIdEOS::GetEpicAccountId() const
```

AST · строки 62–65

```
64 Возвращает EpicAccountId
```

<a id="sym-553535"></a>

## FUniqueNetIdEOS::GetProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 67 · function

```
const EOS_ProductUserId FUniqueNetIdEOS::GetProductUserId() const
```

AST · строки 67–70

```
69 Возвращает IsDSValue() ? nullptr: ProductUserId
```

<a id="sym-553536"></a>

## FUniqueNetIdEOS::GetTypeHash

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 72 · function

```
uint32 FUniqueNetIdEOS::GetTypeHash() const
```

AST · строки 72–75

```
74 Возвращает ::GetTypeHash(static_cast<const void*>(this))
```

<a id="sym-553537"></a>

## FUniqueNetIdEOS::ToString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 77 · function

```
FString FUniqueNetIdEOS::ToString() const
```

AST · строки 77–80

```
79 Возвращает LexToString(EpicAccountId) + EOS_ID_SEPARATOR + LexToString(ProductUserId)
```

<a id="sym-553538"></a>

## FUniqueNetIdEOS::ToDebugString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 82 · function

```
FString FUniqueNetIdEOS::ToDebugString() const
```

AST · строки 82–94

```
84 Если (IsValid())
86   Объявляет — const FString EpicAccountIdStr = LexToString(EpicAccountId);
87   Объявляет — const FString ProductUserIdStr = LexToString(ProductUserId);
88   Возвращает OSS_UNIQUEID_REDACT(*this, EpicAccountIdStr) + EOS_ID_SEPARATOR + OSS_UNIQUEID_REDACT(*this, ProductUserIdStr)
90 Иначе
92   Возвращает TEXT("INVALID")
```

<a id="sym-553539"></a>

## FUniqueNetIdEOS::FUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 96 · function

```
FUniqueNetIdEOS::FUniqueNetIdEOS(const uint8 * Bytes,int32 Size)
```

AST · строки 96–122

```
98 Вызывает check(Size == EOS_ID_BYTE_SIZE)
99 Вызывает FMemory::Memcpy(RawBytes, Bytes, EOS_ID_BYTE_SIZE)
101 Если (FMemory::Memcmp(RawBytes, EOS_DedicatedServer_ID_RawBytes, EOS_ID_BYTE_SIZE) == 0)
103   Записывает в EpicAccountId значение nullptr
104   Записывает в ProductUserId значение EOS_ProductUserId(EOS_DedicatedServer_ID)
106 Иначе
108   Объявляет — const bool bIsEasNonZero = Algo::AnyOf(TArrayView<const uint8>(Bytes, ID_HALF_BYTE_SIZE));
109   Если (bIsEasNonZero)
111     Объявляет — const FString EpicAccountIdStr = BytesToHexLower(Bytes, ID_HALF_BYTE_SIZE);
112     Записывает в EpicAccountId значение EOS_EpicAccountId_FromString(TCHAR_TO_UTF8(*EpicAccountIdStr))
115   Объявляет — const bool bIsPuidNonZero = Algo::AnyOf(TArrayView<const uint8>(Bytes + ID_HALF_BYTE_SIZE, ID_HALF_BYTE_SIZE));
116   Если (bIsPuidNonZero)
118     Объявляет — const FString ProductUserIdStr = BytesToHexLower(Bytes + ID_HALF_BYTE_SIZE, ID_HALF_BYTE_SIZE);
119     Записывает в ProductUserId значение EOS_ProductUserId_FromString(TCHAR_TO_UTF8(*ProductUserIdStr))
```

<a id="sym-553540"></a>

## FUniqueNetIdEOS::FUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 124 · function

```
FUniqueNetIdEOS::FUniqueNetIdEOS(EOS_EpicAccountId InEpicAccountId,EOS_ProductUserId InProductUserId)
```

AST · строки 124–130

```
125 Инициализирует — : EpicAccountId(InEpicAccountId) , ProductUserId(InProductUserId)
128 Вызывает HexToBytes(LexToString(EpicAccountId), RawBytes)
129 Вызывает HexToBytes(LexToString(ProductUserId), RawBytes + ID_HALF_BYTE_SIZE)
```

<a id="sym-553541"></a>

## FUniqueNetIdEOSRegistry::Get

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 132 · function

```
FUniqueNetIdEOSRegistry & FUniqueNetIdEOSRegistry::Get()
```

Границы Ctags · строки 132–135

```
134 Возвращает TLazySingleton<FUniqueNetIdEOSRegistry>::Get()
```

<a id="sym-553542"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 137 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(const FString & NetIdStr)
```

AST · строки 137–160

```
139 Объявляет — FString EpicAccountIdStr;
140 Объявляет — FString ProductUserIdStr;
141 Если (!NetIdStr.Split(EOS_ID_SEPARATOR, &EpicAccountIdStr, &ProductUserIdStr) || (!EpicAccountIdStr.IsEmpty() && EpicAccountIdStr.Len() != EOS_EPICACCOUNTID_MAX_LENGTH) || (!ProductUserIdStr.IsEmpty() && ProductUserIdStr.Len() != EOS_PRODUCTUSERID_MAX_LENGTH))
145   Возвращает FUniqueNetIdEOS::EmptyId()
148 Объявляет — EOS_EpicAccountId EpicAccountId = nullptr;
149 Если (!EpicAccountIdStr.IsEmpty())
151   Записывает в EpicAccountId значение EOS_EpicAccountId_FromString(TCHAR_TO_UTF8(*EpicAccountIdStr))
153 Объявляет — EOS_ProductUserId ProductUserId = nullptr;
154 Если (!ProductUserIdStr.IsEmpty())
156   Записывает в ProductUserId значение EOS_ProductUserId_FromString(TCHAR_TO_UTF8(*ProductUserIdStr))
159 Возвращает FindOrAddImpl(EpicAccountId, ProductUserId)
```

<a id="sym-553543"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 162 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(const uint8 * Bytes,int32 Size)
```

AST · строки 162–175

```
164 Если (Size == EOS_ID_BYTE_SIZE)
167   Объявляет — FUniqueNetIdEOS Temp(Bytes, Size);
168   Если (Temp.IsDSValue())
170     Возвращает FUniqueNetIdEOS::DedicatedServerId()
172   Возвращает FindOrAddImpl(Temp.GetEpicAccountId(), Temp.GetProductUserId())
174 Возвращает FUniqueNetIdEOS::EmptyId()
```

<a id="sym-553544"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 177 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(const EOS_EpicAccountId InEpicAccountId,const EOS_ProductUserId InProductUserId)
```

AST · строки 177–264

```
179 Объявляет — FUniqueNetIdEOSPtr Result;
181 Объявляет — const bool bInEpicAccountIdValid = EOS_EpicAccountId_IsValid(InEpicAccountId) == EOS_TRUE;
182 Объявляет — const bool bInProductUserIdValid = EOS_ProductUserId_IsValid(InProductUserId) == EOS_TRUE;
183 Если (bInEpicAccountIdValid || bInProductUserIdValid)
185   Объявляет — bool bUpdateEpicAccountId = false;
186   Объявляет — bool bUpdateProductUserId = false;
188   Объявляет — auto FindExisting = [this, InEpicAccountId, InProductUserId, bInEpicAccountIdValid, bInProductUserIdValid, &bUpdateEpicAccountId, &bUpdateProductUserId]() { FUniqueNetIdEOSPtr Result; if (const FUniqueNetIdEOSRef* FoundEas = bInEpicAccountIdValid ? EasToNetId.Find(InEpicAccountId) : nullptr) { Result = *FoundEas; } else if (const FUniqueNetIdEOSRef* FoundProd = bInProductUserIdValid ? PuidToNetId.Find(InProductUserId) : nullptr) { Result = *FoundProd; } if (Result.IsValid()) { const EOS_EpicAccountId FoundEpicAccountId = Result->GetEpicAccountId(); const EOS_ProductUserId FoundProductUserId = Result->GetProductUserId(); const bool bFoundEpicAccountIdValid = EOS_EpicAccountId_IsValid(FoundEpicAccountId) == EOS_TRUE; const bool bFoundProductUserIdValid = EOS_ProductUserId_IsValid(FoundProductUserId) == EOS_TRUE; // Check that the found EAS/EOS ids are either unset, or match the input. If a valid input is passed for a currently unset field, this is an update check(!bFoundEpicAccountIdValid || !bInEpicAccountIdValid || InEpicAccountId == FoundEpicAccountId); check(!bFoundProductUserIdValid || !bInProductUserIdValid || InProductUserId == FoundProductUserId); bUpdateEpicAccountId = !bFoundEpicAccountIdValid && bInEpicAccountIdValid; bUpdateProductUserId = !bFoundProductUserIdValid && bInProductUserIdValid; } return Result; };
220   Объявляет — const FReadScopeLock ReadLock(Lock);
221   Записывает в Result значение FindExisting()
224   Если (!Result.IsValid())
227     Объявляет — const FWriteScopeLock WriteLock(Lock);
228     Записывает в Result значение FindExisting()
230     Если (!Result.IsValid())
233       Записывает в Result значение FUniqueNetIdEOS::Create(InEpicAccountId, InProductUserId)
234       Если (bInEpicAccountIdValid)
236         Вызывает EasToNetId.Emplace(InEpicAccountId, Result.ToSharedRef())
238       Если (bInProductUserIdValid)
240         Вызывает PuidToNetId.Emplace(InProductUserId, Result.ToSharedRef())
245   Вызывает check(Result.IsValid())
246   Если (bUpdateEpicAccountId || bUpdateProductUserId)
249     Объявляет — const FWriteScopeLock WriteLock(Lock);
250     Если (bUpdateEpicAccountId)
252       Вызывает EasToNetId.Emplace(InEpicAccountId, Result.ToSharedRef())
253       Записывает в *ConstCastSharedPtr<FUniqueNetIdEOS>(Result) значение FUniqueNetIdEOS(InEpicAccountId, Result->GetProductUserId())
255     Если (bUpdateProductUserId)
257       Вызывает PuidToNetId.Emplace(InProductUserId, Result.ToSharedRef())
258       Записывает в *ConstCastSharedPtr<FUniqueNetIdEOS>(Result) значение FUniqueNetIdEOS(Result->GetEpicAccountId(), InProductUserId)
263 Возвращает Result ? Result.ToSharedRef() : FUniqueNetIdEOS::EmptyId()
```

<a id="sym-553545"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl::__anon13543d490102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 189 · function

```
FUniqueNetIdEOSRegistry::FindOrAddImpl::__anon13543d490102()
```

Лямбда AST · строки 189–216

```
188 Захват лямбды — [this, InEpicAccountId, InProductUserId, bInEpicAccountIdValid, bInProductUserIdValid, &bUpdateEpicAccountId, &bUpdateProductUserId]
190 Объявляет — FUniqueNetIdEOSPtr Result;
192 Если (const FUniqueNetIdEOSRef* FoundEas = bInEpicAccountIdValid ? EasToNetId.Find(InEpicAccountId) : nullptr)
194   Записывает в Result значение *FoundEas
196 Иначе
196   Если (const FUniqueNetIdEOSRef* FoundProd = bInProductUserIdValid ? PuidToNetId.Find(InProductUserId) : nullptr)
198     Записывает в Result значение *FoundProd
201 Если (Result.IsValid())
203   Объявляет — const EOS_EpicAccountId FoundEpicAccountId = Result->GetEpicAccountId();
204   Объявляет — const EOS_ProductUserId FoundProductUserId = Result->GetProductUserId();
205   Объявляет — const bool bFoundEpicAccountIdValid = EOS_EpicAccountId_IsValid(FoundEpicAccountId) == EOS_TRUE;
206   Объявляет — const bool bFoundProductUserIdValid = EOS_ProductUserId_IsValid(FoundProductUserId) == EOS_TRUE;
209   Вызывает check(!bFoundEpicAccountIdValid || !bInEpicAccountIdValid || InEpicAccountId == FoundEpicAccountId)
210   Вызывает check(!bFoundProductUserIdValid || !bInProductUserIdValid || InProductUserId == FoundProductUserId)
211   Записывает в bUpdateEpicAccountId значение !bFoundEpicAccountIdValid && bInEpicAccountIdValid
212   Записывает в bUpdateProductUserId значение !bFoundProductUserIdValid && bInProductUserIdValid
215 Возвращает Result
```

<a id="sym-553546"></a>

## FUniqueNetIdEOSRegistry::FindImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 266 · function

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::FindImpl(EOS_EpicAccountId EpicAccountId)
```

AST · строки 266–271

```
268 Объявляет — FUniqueNetIdEOSRef* Result = EasToNetId.Find(EpicAccountId);
270 Возвращает Result ? FUniqueNetIdEOSPtr(*Result) : nullptr
```

<a id="sym-553547"></a>

## FUniqueNetIdEOSRegistry::FindImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 273 · function

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::FindImpl(EOS_ProductUserId ProductUserId)
```

AST · строки 273–278

```
275 Объявляет — FUniqueNetIdEOSRef* Result = PuidToNetId.Find(ProductUserId);
277 Возвращает Result ? FUniqueNetIdEOSPtr(*Result) : nullptr
```

<a id="sym-553548"></a>

## FUniqueNetIdEOSRegistry::FindCheckedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 280 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindCheckedImpl(EOS_EpicAccountId EpicAccountId)
```

AST · строки 280–293

```
282 Объявляет — FUniqueNetIdEOSRef* Result = EasToNetId.Find(EpicAccountId);
283 Вызывает check(Result != nullptr)
285 Если (Result != nullptr)
287   Возвращает *Result
289 Иначе
291   Возвращает FUniqueNetIdEOS::EmptyId()
```

<a id="sym-553549"></a>

## FUniqueNetIdEOSRegistry::FindCheckedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 295 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindCheckedImpl(EOS_ProductUserId ProductUserId)
```

AST · строки 295–308

```
297 Объявляет — FUniqueNetIdEOSRef* Result = PuidToNetId.Find(ProductUserId);
298 Вызывает check(Result != nullptr)
300 Если (Result != nullptr)
302   Возвращает *Result
304 Иначе
306   Возвращает FUniqueNetIdEOS::EmptyId()
```

<a id="sym-553550"></a>

## OnlineSubsystemEOSTypesPrivate::GetBestDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.cpp, строка 312 · function

```
FString OnlineSubsystemEOSTypesPrivate::GetBestDisplayName(const FOnlineSubsystemEOS & EOSSubsystem,const EOS_EpicAccountId TargetUserId,const FStringView Platform)
```

Возвращает результат EOSSubsystem.UserManager->GetBestDisplayName с аргументами TargetUserId, Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает EOSSubsystem.UserManager->GetBestDisplayName(TargetUserId, Platform)
```

<a id="sym-553551"></a>

## FUniqueNetIdEOS::Cast

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 40 · prototype

```
const FUniqueNetIdEOS & FUniqueNetIdEOS::Cast(const FUniqueNetId & NetId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553525)

<a id="sym-553552"></a>

## FUniqueNetIdEOS::EmptyId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 43 · prototype

```
const FUniqueNetIdEOSRef & FUniqueNetIdEOS::EmptyId()
```

[Разбор связанной реализации](symbols-0554.md#sym-553526)

Комментарий исходника

```
global static instance of invalid (zero) id
```

<a id="sym-553553"></a>

## FUniqueNetIdEOS::DedicatedServerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 44 · prototype

```
const FUniqueNetIdEOSRef & FUniqueNetIdEOS::DedicatedServerId()
```

[Разбор связанной реализации](symbols-0554.md#sym-553527)

<a id="sym-553554"></a>

## FUniqueNetIdEOS::GetTypeStatic

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 46 · prototype

```
FName FUniqueNetIdEOS::GetTypeStatic()
```

[Разбор связанной реализации](symbols-0554.md#sym-553528)

<a id="sym-553555"></a>

## FUniqueNetIdEOS::GetType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 48 · prototype

```
FName FUniqueNetIdEOS::GetType() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553529)

<a id="sym-553556"></a>

## FUniqueNetIdEOS::GetBytes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 49 · prototype

```
const uint8 * FUniqueNetIdEOS::GetBytes() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553530)

<a id="sym-553557"></a>

## FUniqueNetIdEOS::GetSize

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 50 · prototype

```
int32 FUniqueNetIdEOS::GetSize() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553531)

<a id="sym-553558"></a>

## FUniqueNetIdEOS::IsValid

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 52 · prototype

```
bool FUniqueNetIdEOS::IsValid() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553533)

<a id="sym-553559"></a>

## FUniqueNetIdEOS::GetTypeHash

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 53 · prototype

```
uint32 FUniqueNetIdEOS::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553536)

<a id="sym-553560"></a>

## FUniqueNetIdEOS::ToString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 54 · prototype

```
FString FUniqueNetIdEOS::ToString() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553537)

<a id="sym-553561"></a>

## FUniqueNetIdEOS::ToDebugString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 55 · prototype

```
FString FUniqueNetIdEOS::ToDebugString() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553538)

<a id="sym-553562"></a>

## FUniqueNetIdEOS::GetEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 56 · prototype

```
const EOS_EpicAccountId FUniqueNetIdEOS::GetEpicAccountId() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553534)

<a id="sym-553563"></a>

## FUniqueNetIdEOS::GetProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 57 · prototype

```
const EOS_ProductUserId FUniqueNetIdEOS::GetProductUserId() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553535)

<a id="sym-553564"></a>

## FUniqueNetIdEOS::Create

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 67 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOS::Create(TArgs &&...Args)
```

AST · строки 67–70

```
69 Возвращает MakeShareable(new FUniqueNetIdEOS(Forward<TArgs>(Args)...))
```

<a id="sym-553565"></a>

## FUniqueNetIdEOS::FUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 72 · prototype

```
FUniqueNetIdEOS::FUniqueNetIdEOS()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553566"></a>

## FUniqueNetIdEOS::IsDSValue

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 74 · prototype

```
bool FUniqueNetIdEOS::IsDSValue() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553532)

<a id="sym-553567"></a>

## FUniqueNetIdEOS::FUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 75 · prototype

```
FUniqueNetIdEOS::FUniqueNetIdEOS(const uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0554.md#sym-553539)

<a id="sym-553568"></a>

## FUniqueNetIdEOS::FUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 76 · prototype

```
FUniqueNetIdEOS::FUniqueNetIdEOS(EOS_EpicAccountId InEpicAccountId,EOS_ProductUserId InProductUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553540)

<a id="sym-553569"></a>

## FUniqueNetIdEOSRegistry::FindOrAdd

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 82 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAdd(const FString & NetIdStr)
```

AST · строки 82–82

```
82 Возвращает Get().FindOrAddImpl(NetIdStr)
```

<a id="sym-553570"></a>

## FUniqueNetIdEOSRegistry::FindOrAdd

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 83 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAdd(const uint8 * Bytes,int32 Size)
```

AST · строки 83–83

```
83 Возвращает Get().FindOrAddImpl(Bytes, Size)
```

<a id="sym-553571"></a>

## FUniqueNetIdEOSRegistry::FindOrAdd

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 84 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAdd(EOS_EpicAccountId EpicAccountId,EOS_ProductUserId ProductUserId)
```

AST · строки 84–84

```
84 Возвращает Get().FindOrAddImpl(EpicAccountId, ProductUserId)
```

<a id="sym-553572"></a>

## FUniqueNetIdEOSRegistry::Find

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 86 · function

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::Find(EOS_EpicAccountId EpicAccountId)
```

AST · строки 86–86

```
86 Возвращает Get().FindImpl(EpicAccountId)
```

<a id="sym-553573"></a>

## FUniqueNetIdEOSRegistry::Find

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 87 · function

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::Find(EOS_ProductUserId ProductUserId)
```

AST · строки 87–87

```
87 Возвращает Get().FindImpl(ProductUserId)
```

<a id="sym-553574"></a>

## FUniqueNetIdEOSRegistry::FindChecked

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 89 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindChecked(EOS_EpicAccountId EpicAccountId)
```

AST · строки 89–89

```
89 Возвращает Get().FindCheckedImpl(EpicAccountId)
```

<a id="sym-553575"></a>

## FUniqueNetIdEOSRegistry::FindChecked

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 90 · function

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindChecked(EOS_ProductUserId ProductUserId)
```

AST · строки 90–90

```
90 Возвращает Get().FindCheckedImpl(ProductUserId)
```

<a id="sym-553576"></a>

## FUniqueNetIdEOSRegistry::Get

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 97 · prototype

```
FUniqueNetIdEOSRegistry & FUniqueNetIdEOSRegistry::Get()
```

[Разбор связанной реализации](symbols-0554.md#sym-553541)

<a id="sym-553577"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 99 · prototype

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(const FString & NetIdStr)
```

[Разбор связанной реализации](symbols-0554.md#sym-553542)

<a id="sym-553578"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 100 · prototype

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(const uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0554.md#sym-553543)

<a id="sym-553579"></a>

## FUniqueNetIdEOSRegistry::FindOrAddImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 101 · prototype

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindOrAddImpl(EOS_EpicAccountId EpicAccountId,EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553544)

<a id="sym-553580"></a>

## FUniqueNetIdEOSRegistry::FindImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 103 · prototype

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::FindImpl(EOS_EpicAccountId EpicAccountId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553546)

<a id="sym-553581"></a>

## FUniqueNetIdEOSRegistry::FindImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 104 · prototype

```
FUniqueNetIdEOSPtr FUniqueNetIdEOSRegistry::FindImpl(EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553547)

<a id="sym-553582"></a>

## FUniqueNetIdEOSRegistry::FindCheckedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 106 · prototype

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindCheckedImpl(EOS_EpicAccountId EpicAccountId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553548)

<a id="sym-553583"></a>

## FUniqueNetIdEOSRegistry::FindCheckedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 107 · prototype

```
FUniqueNetIdEOSRef FUniqueNetIdEOSRegistry::FindCheckedImpl(EOS_ProductUserId ProductUserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553549)

<a id="sym-553584"></a>

## IAttributeAccessInterface::GetInternalAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 132 · function

```
TMap<FString,FString> IAttributeAccessInterface::GetInternalAttributes() const
```

AST · строки 132–135

```
134 Возвращает TMap<FString, FString>()
```

<a id="sym-553585"></a>

## IAttributeAccessInterface::UpdateInternalAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 137 · function

```
void IAttributeAccessInterface::UpdateInternalAttributes(const TMap<FString,FString> & InternalAttributes)
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-553586"></a>

## IAttributeAccessInterface::SetInternalAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 141 · function

```
void IAttributeAccessInterface::SetInternalAttribute(const FString & AttrName,const FString & AttrValue)
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-553587"></a>

## IAttributeAccessInterface::GetUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 145 · function

```
FUniqueNetIdEOSPtr IAttributeAccessInterface::GetUniqueNetIdEOS() const
```

Возвращает результат FUniqueNetIdEOSPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FUniqueNetIdEOSPtr()
```

<a id="sym-553588"></a>

## OnlineSubsystemEOSTypesPrivate::GetBestDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 156 · prototype

```
FString OnlineSubsystemEOSTypesPrivate::GetBestDisplayName(const FOnlineSubsystemEOS & EOSSubsystem,const EOS_EpicAccountId TargetUserId,const FStringView Platform)
```

[Разбор связанной реализации](symbols-0554.md#sym-553550)

<a id="sym-553589"></a>

## TOnlineUserEOS::TOnlineUserEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 170 · function

```
TOnlineUserEOS::TOnlineUserEOS(const FUniqueNetIdEOSRef & InNetIdRef,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 170–174

```
171 Инициализирует — : UserIdRef(InNetIdRef) , EOSSubsystem(InSubsystem)
173 Пустое тело функции.
```

<a id="sym-553590"></a>

## TOnlineUserEOS::TOnlineUserEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 176 · function

```
TOnlineUserEOS::TOnlineUserEOS(const FUniqueNetIdEOSRef & InNetIdRef,const TMap<FString,FString> & InUserAttributes,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 176–181

```
177 Инициализирует — : UserIdRef(InNetIdRef) , UserAttributes(InUserAttributes) , EOSSubsystem(InSubsystem)
180 Пустое тело функции.
```

<a id="sym-553591"></a>

## TOnlineUserEOS::~TOnlineUserEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 183 · prototype

```
TOnlineUserEOS::~TOnlineUserEOS()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553592"></a>

## TOnlineUserEOS::GetUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 186 · function

```
FUniqueNetIdRef TOnlineUserEOS::GetUserId() const
```

AST · строки 186–189

```
188 Возвращает UserIdRef
```

<a id="sym-553593"></a>

## TOnlineUserEOS::GetRealName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 191 · function

```
FString TOnlineUserEOS::GetRealName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает FString()
```

<a id="sym-553594"></a>

## TOnlineUserEOS::GetDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 196 · function

```
FString TOnlineUserEOS::GetDisplayName(const FString & Platform=FString ()) const
```

AST · строки 196–199

```
198 Возвращает OnlineSubsystemEOSTypesPrivate::GetBestDisplayName(EOSSubsystem, UserIdRef->GetEpicAccountId(), Platform)
```

<a id="sym-553595"></a>

## TOnlineUserEOS::GetUserAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 201 · function

```
bool TOnlineUserEOS::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 201–210

```
203 Объявляет — const FString* FoundAttr = UserAttributes.Find(AttrName);
204 Если (FoundAttr != nullptr)
206   Записывает в OutAttrValue значение *FoundAttr
207   Возвращает true
209 Возвращает false
```

<a id="sym-553596"></a>

## TOnlineUserEOS::GetInternalAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 212 · function

```
TMap<FString,FString> TOnlineUserEOS::GetInternalAttributes() const
```

AST · строки 212–215

```
214 Возвращает UserAttributes
```

<a id="sym-553597"></a>

## TOnlineUserEOS::UpdateInternalAttributes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 217 · function

```
void TOnlineUserEOS::UpdateInternalAttributes(const TMap<FString,FString> & InternalAttributes)
```

Передаёт управление UserAttributes.Append с аргументами InternalAttributes. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает UserAttributes.Append(InternalAttributes)
```

<a id="sym-553598"></a>

## TOnlineUserEOS::SetInternalAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 222 · function

```
void TOnlineUserEOS::SetInternalAttribute(const FString & AttrName,const FString & AttrValue)
```

Передаёт управление UserAttributes.Add с аргументами AttrName, AttrValue. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает UserAttributes.Add(AttrName, AttrValue)
```

<a id="sym-553599"></a>

## TOnlineUserEOS::GetUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 227 · function

```
FUniqueNetIdEOSPtr TOnlineUserEOS::GetUniqueNetIdEOS() const
```

AST · строки 227–230

```
229 Возвращает UserIdRef
```

<a id="sym-553600"></a>

## TUserOnlineAccountEOS::TUserOnlineAccountEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 251 · function

```
TUserOnlineAccountEOS::TUserOnlineAccountEOS(const FUniqueNetIdEOSRef & InNetIdRef,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 251–254

```
252 Инициализирует — : Super(InNetIdRef, InSubsystem)
253 Пустое тело функции.
```

<a id="sym-553601"></a>

## TUserOnlineAccountEOS::GetAccessToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 257 · function

```
FString TUserOnlineAccountEOS::GetAccessToken() const
```

AST · строки 257–268

```
259 Объявляет — FString Token;
261 Если (const IOnlineIdentityPtr Identity = Super::EOSSubsystem.GetIdentityInterface())
263   Объявляет — const int32 LocalUserNum = Identity->GetLocalUserNumFromPlatformUserId(Identity->GetPlatformUserIdFromUniqueNetId(*this->UserIdRef));
264   Записывает в Token значение Identity->GetAuthToken(LocalUserNum)
267 Возвращает Token
```

<a id="sym-553602"></a>

## TUserOnlineAccountEOS::GetAuthAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 270 · function

```
bool TUserOnlineAccountEOS::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 270–279

```
272 Объявляет — const FString* FoundAttr = AdditionalAuthData.Find(AttrName);
273 Если (FoundAttr != nullptr)
275   Записывает в OutAttrValue значение *FoundAttr
276   Возвращает true
278 Возвращает false
```

<a id="sym-553603"></a>

## TUserOnlineAccountEOS::SetUserAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 281 · function

```
bool TUserOnlineAccountEOS::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

AST · строки 281–290

```
283 Объявляет — const FString* FoundAttr = this->UserAttributes.Find(AttrName);
284 Если (FoundAttr == nullptr || *FoundAttr != AttrValue)
286   Вызывает this->UserAttributes.Add(AttrName, AttrValue)
287   Возвращает true
289 Возвращает false
```

<a id="sym-553604"></a>

## TUserOnlineAccountEOS::SetAuthAttribute

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 293 · function

```
void TUserOnlineAccountEOS::SetAuthAttribute(const FString & AttrName,const FString & AttrValue)
```

Передаёт управление AdditionalAuthData.Add с аргументами AttrName, AttrValue. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает AdditionalAuthData.Add(AttrName, AttrValue)
```

<a id="sym-553605"></a>

## TOnlineFriendEOS::TOnlineFriendEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 313 · function

```
TOnlineFriendEOS::TOnlineFriendEOS(const FUniqueNetIdEOSRef & InNetIdRef,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 313–316

```
314 Инициализирует — : TOnlineUserEOS<BaseClass, IAttributeAccessInterface>(InNetIdRef, InSubsystem)
315 Пустое тело функции.
```

<a id="sym-553606"></a>

## TOnlineFriendEOS::TOnlineFriendEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 318 · function

```
TOnlineFriendEOS::TOnlineFriendEOS(const FUniqueNetIdEOSRef & InNetIdRef,const TMap<FString,FString> & InUserAttributes,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 318–321

```
319 Инициализирует — : TOnlineUserEOS<BaseClass, IAttributeAccessInterface>(InNetIdRef, InUserAttributes, InSubsystem)
320 Пустое тело функции.
```

<a id="sym-553607"></a>

## TOnlineFriendEOS::GetInviteStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 327 · function

```
EInviteStatus::Type TOnlineFriendEOS::GetInviteStatus() const
```

AST · строки 327–330

```
329 Возвращает InviteStatus
```

<a id="sym-553608"></a>

## TOnlineFriendEOS::GetPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 335 · function

```
const FOnlineUserPresence & TOnlineFriendEOS::GetPresence() const
```

Границы Ctags · строки 335–338

```
337 Возвращает Presence
```

<a id="sym-553609"></a>

## TOnlineFriendEOS::SetInviteStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 341 · function

```
void TOnlineFriendEOS::SetInviteStatus(EInviteStatus::Type InStatus)
```

Выполняет присваивание InviteStatus из InStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–344

```
343 Записывает в InviteStatus значение InStatus
```

<a id="sym-553610"></a>

## TOnlineFriendEOS::SetPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 346 · function

```
void TOnlineFriendEOS::SetPresence(FOnlineUserPresenceRef InPresence)
```

AST · строки 346–350

```
349 Записывает в Presence значение *InPresence
```

<a id="sym-553611"></a>

## OSSInternalCallback::Create

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 361 · function

```
DelegateType OSSInternalCallback::Create(const TSharedPtr<OwnerType,ESPMode::ThreadSafe> & InOwner,const TFunction<void (CallbackArgs...)> & InUserCallback)
```

AST · строки 361–375

```
364 Объявляет — const DelegateType& CheckOwnerThenExecute = DelegateType::CreateLambda( [WeakOwner = TWeakPtr<OwnerType, ESPMode::ThreadSafe>(InOwner), InUserCallback](CallbackArgs... Payload) { check(IsInGameThread()); TSharedPtr<OwnerType, ESPMode::ThreadSafe> Owner = WeakOwner.Pin(); if (Owner.IsValid()) { InUserCallback(Payload...); } });
374 Возвращает CheckOwnerThenExecute
```

<a id="sym-553612"></a>

## OSSInternalCallback::Create::__anon2873802e0102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 365 · function

```
OSSInternalCallback::Create::__anon2873802e0102(CallbackArgs... Payload)
```

Лямбда AST · строки 365–372

```
365 Захват лямбды — [WeakOwner = TWeakPtr<OwnerType, ESPMode::ThreadSafe>(InOwner), InUserCallback]
366 Вызывает check(IsInGameThread())
367 Объявляет — TSharedPtr<OwnerType, ESPMode::ThreadSafe> Owner = WeakOwner.Pin();
368 Если (Owner.IsValid())
370   Вызывает InUserCallback(Payload...)
```

<a id="sym-553613"></a>

## TEOSCallbackWithNested1::TEOSCallbackWithNested1

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 388 · function

```
TEOSCallbackWithNested1::TEOSCallbackWithNested1(TWeakPtr<OwningType> InOwner)
```

AST · строки 388–391

```
389 Инициализирует — : TEOSCallback<CallbackFuncType, CallbackType, OwningType>(InOwner)
390 Пустое тело функции.
```

<a id="sym-553614"></a>

## TEOSCallbackWithNested1::~TEOSCallbackWithNested1

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 392 · prototype

```
TEOSCallbackWithNested1::~TEOSCallbackWithNested1()
```

Явное объявление · строки 392–392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553615"></a>

## TEOSCallbackWithNested1::GetNested1CallbackPtr

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 395 · function

```
Nested1CallbackFuncType TEOSCallbackWithNested1::GetNested1CallbackPtr()
```

Применяет унарный оператор & к Nested1CallbackImpl и возвращает результат.

AST · строки 395–398

```
397 Возвращает &Nested1CallbackImpl
```

<a id="sym-553616"></a>

## TEOSCallbackWithNested1::SetNested1CallbackLambda

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 400 · function

```
void TEOSCallbackWithNested1::SetNested1CallbackLambda(TFunction<Nested1ReturnType (const Nested1CallbackType *)> InLambda)
```

Выполняет присваивание Nested1CallbackLambda из InLambda. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 400–403

```
402 Записывает в Nested1CallbackLambda значение InLambda
```

<a id="sym-553617"></a>

## TEOSCallbackWithNested1::Nested1CallbackImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 408 · function

```
Nested1ReturnType EOS_CALL TEOSCallbackWithNested1::Nested1CallbackImpl(const Nested1CallbackType * Data)
```

AST · строки 408–421

```
410 Вызывает check(IsInGameThread())
411 Объявляет — TEOSCallbackWithNested1* CallbackThis = (TEOSCallbackWithNested1*)Data->ClientData;
412 Вызывает check(CallbackThis)
414 Если (!CallbackThis->Owner.IsValid())
416   Возвращает Nested1ReturnType()
419 Вызывает check(CallbackThis->CallbackLambda)
420 Возвращает CallbackThis->Nested1CallbackLambda(Data)
```

<a id="sym-553618"></a>

## TEOSCallbackWithNested2::TEOSCallbackWithNested2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 435 · function

```
TEOSCallbackWithNested2::TEOSCallbackWithNested2(TWeakPtr<OwningType> InOwner)
```

AST · строки 435–438

```
436 Инициализирует — : TEOSCallbackWithNested1<CallbackFuncType, CallbackType, OwningType, Nested1CallbackFuncType, Nested1CallbackType, Nested1ReturnType>(InOwner)
437 Пустое тело функции.
```

<a id="sym-553619"></a>

## TEOSCallbackWithNested2::~TEOSCallbackWithNested2

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 439 · prototype

```
TEOSCallbackWithNested2::~TEOSCallbackWithNested2()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553620"></a>

## TEOSCallbackWithNested2::GetNested2CallbackPtr

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 442 · function

```
Nested2CallbackFuncType TEOSCallbackWithNested2::GetNested2CallbackPtr()
```

Применяет унарный оператор & к Nested2CallbackImpl и возвращает результат.

AST · строки 442–445

```
444 Возвращает &Nested2CallbackImpl
```

<a id="sym-553621"></a>

## TEOSCallbackWithNested2::SetNested2CallbackLambda

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 447 · function

```
void TEOSCallbackWithNested2::SetNested2CallbackLambda(TFunction<void (const Nested2CallbackType *)> InLambda)
```

Выполняет присваивание Nested2CallbackLambda из InLambda. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 447–450

```
449 Записывает в Nested2CallbackLambda значение InLambda
```

<a id="sym-553622"></a>

## TEOSCallbackWithNested2::Nested2CallbackImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 455 · function

```
void EOS_CALL TEOSCallbackWithNested2::Nested2CallbackImpl(const Nested2CallbackType * Data)
```

AST · строки 455–466

```
457 Вызывает check(IsInGameThread())
458 Объявляет — TEOSCallbackWithNested2* CallbackThis = (TEOSCallbackWithNested2*)Data->ClientData;
459 Вызывает check(CallbackThis)
461 Если (CallbackThis->Owner.IsValid())
463   Вызывает check(CallbackThis->CallbackLambda)
464   Вызывает CallbackThis->Nested2CallbackLambda(Data)
```

<a id="sym-553623"></a>

## TEOSCallbackWithNested1Param3::TEOSCallbackWithNested1Param3

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 479 · function

```
TEOSCallbackWithNested1Param3::TEOSCallbackWithNested1Param3(TWeakPtr<OwningType> InOwner)
```

AST · строки 479–482

```
480 Инициализирует — : TEOSCallback<CallbackFuncType, CallbackType, OwningType>(InOwner)
481 Пустое тело функции.
```

<a id="sym-553624"></a>

## TEOSCallbackWithNested1Param3::~TEOSCallbackWithNested1Param3

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 483 · prototype

```
TEOSCallbackWithNested1Param3::~TEOSCallbackWithNested1Param3()
```

Явное объявление · строки 483–483

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553625"></a>

## TEOSCallbackWithNested1Param3::GetNested1CallbackPtr

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 486 · function

```
Nested1CallbackFuncType TEOSCallbackWithNested1Param3::GetNested1CallbackPtr()
```

AST · строки 486–489

```
488 Возвращает (Nested1CallbackFuncType)&Nested1CallbackImpl
```

<a id="sym-553626"></a>

## TEOSCallbackWithNested1Param3::SetNested1CallbackLambda

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 491 · function

```
void TEOSCallbackWithNested1Param3::SetNested1CallbackLambda(TFunction<Nested1ReturnType (const Nested1CallbackType *,void *,uint32_t *)> InLambda)
```

Выполняет присваивание Nested1CallbackLambda из InLambda. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 491–494

```
493 Записывает в Nested1CallbackLambda значение InLambda
```

<a id="sym-553627"></a>

## TEOSCallbackWithNested1Param3::Nested1CallbackImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 499 · function

```
Nested1ReturnType EOS_CALL TEOSCallbackWithNested1Param3::Nested1CallbackImpl(const Nested1CallbackType * Data,void * OutDataBuffer,uint32_t * OutDataWritten)
```

AST · строки 499–512

```
501 Вызывает check(IsInGameThread())
502 Объявляет — TEOSCallbackWithNested1Param3* CallbackThis = (TEOSCallbackWithNested1Param3*)Data->ClientData;
503 Вызывает check(CallbackThis)
505 Если (!CallbackThis->Owner.IsValid())
507   Возвращает Nested1ReturnType()
510 Вызывает check(CallbackThis->CallbackLambda)
511 Возвращает CallbackThis->Nested1CallbackLambda(Data, OutDataBuffer, OutDataWritten)
```

<a id="sym-553628"></a>

## TEOSCallbackWithNested2ForNested1Param3::TEOSCallbackWithNested2ForNested1Param3

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 526 · function

```
TEOSCallbackWithNested2ForNested1Param3::TEOSCallbackWithNested2ForNested1Param3(TWeakPtr<OwningType> InOwner)
```

AST · строки 526–529

```
527 Инициализирует — : TEOSCallbackWithNested1Param3<CallbackFuncType, CallbackType, OwningType, Nested1CallbackFuncType, Nested1CallbackType, Nested1ReturnType>(InOwner)
528 Пустое тело функции.
```

<a id="sym-553629"></a>

## TEOSCallbackWithNested2ForNested1Param3::~TEOSCallbackWithNested2ForNested1Param3

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 530 · prototype

```
TEOSCallbackWithNested2ForNested1Param3::~TEOSCallbackWithNested2ForNested1Param3()
```

Явное объявление · строки 530–530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553630"></a>

## TEOSCallbackWithNested2ForNested1Param3::GetNested2CallbackPtr

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 533 · function

```
Nested2CallbackFuncType TEOSCallbackWithNested2ForNested1Param3::GetNested2CallbackPtr()
```

Применяет унарный оператор & к Nested2CallbackImpl и возвращает результат.

AST · строки 533–536

```
535 Возвращает &Nested2CallbackImpl
```

<a id="sym-553631"></a>

## TEOSCallbackWithNested2ForNested1Param3::SetNested2CallbackLambda

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 538 · function

```
void TEOSCallbackWithNested2ForNested1Param3::SetNested2CallbackLambda(TFunction<void (const Nested2CallbackType *)> InLambda)
```

Выполняет присваивание Nested2CallbackLambda из InLambda. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 538–541

```
540 Записывает в Nested2CallbackLambda значение InLambda
```

<a id="sym-553632"></a>

## TEOSCallbackWithNested2ForNested1Param3::Nested2CallbackImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 546 · function

```
void EOS_CALL TEOSCallbackWithNested2ForNested1Param3::Nested2CallbackImpl(const Nested2CallbackType * Data)
```

AST · строки 546–557

```
548 Вызывает check(IsInGameThread())
549 Объявляет — TEOSCallbackWithNested2ForNested1Param3* CallbackThis = (TEOSCallbackWithNested2ForNested1Param3*)Data->ClientData;
550 Вызывает check(CallbackThis)
552 Если (CallbackThis->Owner.IsValid())
554   Вызывает check(CallbackThis->CallbackLambda)
555   Вызывает CallbackThis->Nested2CallbackLambda(Data)
```

<a id="sym-553633"></a>

## FSessionDetailsEOS::FSessionDetailsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 564 · function

```
FSessionDetailsEOS::FSessionDetailsEOS(EOS_HSessionDetails InSessionDetailsHandle)
```

AST · строки 564–567

```
565 Инициализирует — : SessionDetailsHandle(InSessionDetailsHandle)
566 Пустое тело функции.
```

<a id="sym-553634"></a>

## FSessionDetailsEOS::~FSessionDetailsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 569 · function

```
FSessionDetailsEOS::~FSessionDetailsEOS()
```

Передаёт управление EOS_SessionDetails_Release с аргументами SessionDetailsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает EOS_SessionDetails_Release(SessionDetailsHandle)
```

<a id="sym-553635"></a>

## FLobbyDetailsEOS::FLobbyDetailsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 579 · function

```
FLobbyDetailsEOS::FLobbyDetailsEOS(EOS_HLobbyDetails InLobbyDetailsHandle)
```

AST · строки 579–582

```
580 Инициализирует — : LobbyDetailsHandle(InLobbyDetailsHandle)
581 Пустое тело функции.
```

<a id="sym-553636"></a>

## FLobbyDetailsEOS::~FLobbyDetailsEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 584 · function

```
FLobbyDetailsEOS::~FLobbyDetailsEOS()
```

Передаёт управление EOS_LobbyDetails_Release с аргументами LobbyDetailsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 584–587

```
586 Вызывает EOS_LobbyDetails_Release(LobbyDetailsHandle)
```

<a id="sym-553637"></a>

## FOnlineSessionInfoEOS::operator =

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 598 · function

```
FOnlineSessionInfoEOS & FOnlineSessionInfoEOS::operator =(const FOnlineSessionInfoEOS & Src)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 598–601

```
600 Возвращает *this
```

<a id="sym-553638"></a>

## FOnlineSessionInfoEOS::FOnlineSessionInfoEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 607 · prototype

```
FOnlineSessionInfoEOS::FOnlineSessionInfoEOS(const FOnlineSessionInfoEOS &)
```

Явное объявление · строки 607–607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553639"></a>

## FOnlineSessionInfoEOS::Create

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 609 · prototype

```
FOnlineSessionInfoEOS FOnlineSessionInfoEOS::Create(FUniqueNetIdStringRef UniqueNetId)
```

[Разбор связанной реализации](symbols-0553.md#sym-552869)

<a id="sym-553640"></a>

## FOnlineSessionInfoEOS::Create

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 610 · prototype

```
FOnlineSessionInfoEOS FOnlineSessionInfoEOS::Create(FUniqueNetIdStringRef UniqueNetId,const TSharedPtr<FSessionDetailsEOS> & SessionHandle)
```

[Разбор связанной реализации](symbols-0553.md#sym-552870)

<a id="sym-553641"></a>

## FOnlineSessionInfoEOS::Create

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 611 · prototype

```
FOnlineSessionInfoEOS FOnlineSessionInfoEOS::Create(FUniqueNetIdStringRef UniqueNetId,const TSharedPtr<FLobbyDetailsEOS> & LobbyHandle)
```

[Разбор связанной реализации](symbols-0553.md#sym-552871)

<a id="sym-553642"></a>

## FOnlineSessionInfoEOS::InitLAN

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 616 · prototype

```
void FOnlineSessionInfoEOS::InitLAN(FOnlineSubsystemEOS * Subsystem)
```

[Разбор связанной реализации](symbols-0553.md#sym-552872)

Комментарий исходника

```
Initialize LAN session
```

<a id="sym-553643"></a>

## FOnlineSessionInfoEOS::~FOnlineSessionInfoEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 628 · prototype

```
FOnlineSessionInfoEOS::~FOnlineSessionInfoEOS()
```

Явное объявление · строки 628–628

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553644"></a>

## FOnlineSessionInfoEOS::operator ==

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 630 · function

```
bool FOnlineSessionInfoEOS::operator ==(const FOnlineSessionInfoEOS & Other) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 630–633

```
632 Возвращает false
```

<a id="sym-553645"></a>

## FOnlineSessionInfoEOS::GetBytes

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 634 · function

```
const uint8 * FOnlineSessionInfoEOS::GetBytes() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 634–637

```
636 Возвращает nullptr
```

<a id="sym-553646"></a>

## FOnlineSessionInfoEOS::GetSize

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 638 · function

```
int32 FOnlineSessionInfoEOS::GetSize() const
```

AST · строки 638–641

```
640 Возвращает sizeof(uint64) + sizeof(TSharedPtr<class FInternetAddr>)
```

<a id="sym-553647"></a>

## FOnlineSessionInfoEOS::IsValid

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 642 · function

```
bool FOnlineSessionInfoEOS::IsValid() const
```

AST · строки 642–646

```
645 Возвращает HostAddr.IsValid() && HostAddr->IsValid()
```

<a id="sym-553648"></a>

## FOnlineSessionInfoEOS::ToString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 647 · function

```
FString FOnlineSessionInfoEOS::ToString() const
```

Возвращает результат SessionId->ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает SessionId->ToString()
```

<a id="sym-553649"></a>

## FOnlineSessionInfoEOS::ToDebugString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 651 · function

```
FString FOnlineSessionInfoEOS::ToDebugString() const
```

AST · строки 651–656

```
653 Возвращает FString::Printf(TEXT("HostIP: %s SessionId: %s"), HostAddr.IsValid() ? *HostAddr->ToString(true) : TEXT("INVALID"), *SessionId->ToDebugString())
```

<a id="sym-553650"></a>

## FOnlineSessionInfoEOS::GetSessionId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineSubsystemEOSTypes.h, строка 657 · function

```
const FUniqueNetId & FOnlineSessionInfoEOS::GetSessionId() const
```

Границы Ctags · строки 657–660

```
659 Возвращает *SessionId
```

<a id="sym-553651"></a>

## FEOSTitleFile::Unload

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 23 · function

```
void FEOSTitleFile::Unload()
```

AST · строки 23–34

```
25 Если (bIsLoaded)
27   Вызывает Contents.Empty()
28   Записывает в bIsLoaded значение false
30 Иначе
30   Если (bInProgress)
32     Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("Unload() file (%s) is being read"), *Filename)
```

<a id="sym-553652"></a>

## FOnlineTitleFileEOS::GetFileContents

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 36 · function

```
bool FOnlineTitleFileEOS::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 36–67

```
38 Объявляет — FEOSTitleFile* File = FileSet.Find(FileName);
39 Если (File != nullptr)
41   Если (File->bIsLoaded)
43     Записывает в FileContents значение File->Contents
44     Вызывает UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("GetFileContents() got data for (%s), %d bytes"), *FileName, FileContents.Num())
45     Возвращает true
47   Иначе
50     Если (File->bInProgress)
52       Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("GetFileContents() file (%s) is being read"), *FileName)
55     Иначе
57       Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("GetFileContents() file (%s) has not been loaded"), *FileName)
61 Иначе
63   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("GetFileContents() unknown file (%s)"), *FileName)
66 Возвращает false
```

<a id="sym-553653"></a>

## FOnlineTitleFileEOS::ClearFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 69 · function

```
bool FOnlineTitleFileEOS::ClearFiles()
```

AST · строки 69–77

```
71 Перебор — for (TPair<FString, FEOSTitleFile>& TitleFile : FileSet)
73   Объявляет — FEOSTitleFile& File = TitleFile.Value;
74   Вызывает File.Unload()
76 Возвращает true
```

<a id="sym-553654"></a>

## FOnlineTitleFileEOS::ClearFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 79 · function

```
bool FOnlineTitleFileEOS::ClearFile(const FString & FileName)
```

AST · строки 79–88

```
81 Объявляет — FEOSTitleFile* File = FileSet.Find(FileName);
82 Если (File != nullptr)
84   Вызывает File->Unload()
85   Возвращает true
87 Возвращает false
```

<a id="sym-553655"></a>

## FOnlineTitleFileEOS::DeleteCachedFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 90 · function

```
void FOnlineTitleFileEOS::DeleteCachedFiles(bool bSkipEnumerated)
```

AST · строки 90–117

```
92 Если (bSkipEnumerated)
94   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("DeleteCachedFiles() bSkipEnumerated option ignored"))
97 Объявляет — EOS_TitleStorage_DeleteCacheOptions DeleteCacheOptions = { };
98 Записывает в DeleteCacheOptions.ApiVersion значение 1
99 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_DELETECACHEOPTIONS_API_LATEST, 1)
100 Записывает в DeleteCacheOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(EOSSubsystem->UserManager->GetDefaultLocalUser())
102 Объявляет — FDeleteCacheCompleteCallback* CallbackObj = new FDeleteCacheCompleteCallback(FOnlineTitleFileEOSWeakPtr(AsShared()));
103 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_TitleStorage_DeleteCacheCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Deleted cached files")); } else { UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_DeleteCache() failed with error code (%s)"), *LexToString(Data->ResultCode)); } }
116 Вызывает EOS_TitleStorage_DeleteCache(EOSSubsystem->TitleStorageHandle, &DeleteCacheOptions, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553656"></a>

## FOnlineTitleFileEOS::DeleteCachedFiles::__anon19286e070102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 104 · function

```
FOnlineTitleFileEOS::DeleteCachedFiles::__anon19286e070102(const EOS_TitleStorage_DeleteCacheCallbackInfo* Data)
```

Лямбда AST · строки 104–114

```
103 Захват лямбды — [this]
105 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
106 Если (bWasSuccessful)
108   Вызывает UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Deleted cached files"))
110 Иначе
112   Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_DeleteCache() failed with error code (%s)"), *LexToString(Data->ResultCode))
```

<a id="sym-553657"></a>

## FOnlineTitleFileEOS::EnumerateFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 119 · function

```
bool FOnlineTitleFileEOS::EnumerateFiles(const FPagedQuery & Page)
```

AST · строки 119–224

```
121 Объявляет — FString ErrorStr;
122 Объявляет — bool bStarted = true;
123 Объявляет — TArray<FString> TitleStorageTags = UEOSSettings::GetSettings().TitleStorageTags;
125 Если (TitleStorageTags.Num() == 0)
127   Записывает в ErrorStr значение TEXT("No tags defined")
128   Записывает в bStarted значение false
130 Иначе
130   Если (Page.Start >= TitleStorageTags.Num())
132     Записывает в ErrorStr значение FString::Printf(TEXT("Unknown tag page %d"), Page.Start)
133     Записывает в bStarted значение false
136 Если (!bStarted)
138   Вызывает EOSSubsystem->ExecuteNextTick([this, ErrorStr]() { UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EnumerateFiles() %s"), *ErrorStr); TriggerOnEnumerateFilesCompleteDelegates(false, *ErrorStr); })
143   Возвращает true
147 Объявляет — FString& PageTagsRaw = TitleStorageTags[Page.Start];
148 Объявляет — const TCHAR* TagDelims[1] = { TEXT("+") };
149 Объявляет — TArray<FString> PageTags;
150 Вызывает PageTagsRaw.ParseIntoArray(PageTags, TagDelims, 1, false)
152 Объявляет — TArray<FTCHARToUTF8> PageTagsBuffer;
153 Объявляет — TArray<const char*> AnsiTags;
154 Вызывает PageTagsBuffer.Reserve(PageTags.Num())
155 Вызывает AnsiTags.Reserve(PageTags.Num())
157 Цикл — for (int TagIndex = 0; TagIndex < PageTags.Num(); ++TagIndex)
159   Объявляет — const FString& PageTag = PageTags[TagIndex];
160   Объявляет — FTCHARToUTF8& Converter = PageTagsBuffer.Emplace_GetRef(*PageTag);
161   Вызывает AnsiTags.Emplace(Converter.Get())
162   Вызывает UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("EnumerateFiles() using tag (%s)"), *PageTag)
164 Вызывает UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("EnumerateFiles() found %d tags"), AnsiTags.Num())
167 Объявляет — EOS_TitleStorage_QueryFileListOptions QueryFileListOptions = { };
168 Записывает в QueryFileListOptions.ApiVersion значение 1
169 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 1)
170 Записывает в QueryFileListOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(EOSSubsystem->UserManager->GetDefaultLocalUser())
171 Записывает в QueryFileListOptions.ListOfTags значение const_cast<const char**>(AnsiTags.GetData())
172 Записывает в QueryFileListOptions.ListOfTagsCount значение AnsiTags.Num()
174 Объявляет — FQueryFileListCallback* CallbackObj = new FQueryFileListCallback(FOnlineTitleFileEOSWeakPtr(AsShared()));
175 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_TitleStorage_QueryFileListCallbackInfo* Data) { FString ErrorStr; bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { uint32 FileCount = Data->FileCount; UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Found %d files"), FileCount); QueryFileSet.Empty(); for (uint32 Index = 0; Index < FileCount; ++Index) { EOS_TitleStorage_CopyFileMetadataAtIndexOptions CopyFileMetadataAtIndexOptions = { }; CopyFileMetadataAtIndexOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1); CopyFileMetadataAtIndexOptions.LocalUserId = Data->LocalUserId; CopyFileMetadataAtIndexOptions.Index = Index; EOS_TitleStorage_FileMetadata* FileMetadata = nullptr; EOS_EResult Result = EOS_TitleStorage_CopyFileMetadataAtIndex(EOSSubsystem->TitleStorageHandle, &CopyFileMetadataAtIndexOptions, &FileMetadata); if (Result == EOS_EResult::EOS_Success) { if (FileMetadata && FileMetadata->Filename) { QueryFileSet.Emplace(FCloudFileHeader(ANSI_TO_TCHAR(FileMetadata->Filename), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes)); UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("Metadata for (%s), size %d"), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes); } EOS_TitleStorage_FileMetadata_Release(FileMetadata); } else { ErrorStr = LexToString(Result); UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_CopyFileMetadataAtIndex() failed with error code (%s)"), *ErrorStr); } } } else { ErrorStr = LexToString(Data->ResultCode); UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_QueryFileList() failed with error code (%s)"), *ErrorStr); } TriggerOnEnumerateFilesCompleteDelegates(bWasSuccessful, *ErrorStr); }
222 Вызывает EOS_TitleStorage_QueryFileList(EOSSubsystem->TitleStorageHandle, &QueryFileListOptions, CallbackObj, CallbackObj->GetCallbackPtr())
223 Возвращает true
```

<a id="sym-553658"></a>

## FOnlineTitleFileEOS::EnumerateFiles::__anon19286e070202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 139 · function

```
FOnlineTitleFileEOS::EnumerateFiles::__anon19286e070202()
```

Лямбда AST · строки 139–142

```
138 Захват лямбды — [this, ErrorStr]
140 Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EnumerateFiles() %s"), *ErrorStr)
141 Вызывает TriggerOnEnumerateFilesCompleteDelegates(false, *ErrorStr)
```

<a id="sym-553659"></a>

## FOnlineTitleFileEOS::EnumerateFiles::__anon19286e070302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 176 · function

```
FOnlineTitleFileEOS::EnumerateFiles::__anon19286e070302(const EOS_TitleStorage_QueryFileListCallbackInfo* Data)
```

Лямбда AST · строки 176–220

```
175 Захват лямбды — [this]
177 Объявляет — FString ErrorStr;
178 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
179 Если (bWasSuccessful)
181   Объявляет — uint32 FileCount = Data->FileCount;
182   Вызывает UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Found %d files"), FileCount)
184   Вызывает QueryFileSet.Empty()
186   Цикл — for (uint32 Index = 0; Index < FileCount; ++Index)
188     Объявляет — EOS_TitleStorage_CopyFileMetadataAtIndexOptions CopyFileMetadataAtIndexOptions = { };
189     Записывает в CopyFileMetadataAtIndexOptions.ApiVersion значение 1
190     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1)
191     Записывает в CopyFileMetadataAtIndexOptions.LocalUserId значение Data->LocalUserId
192     Записывает в CopyFileMetadataAtIndexOptions.Index значение Index
194     Объявляет — EOS_TitleStorage_FileMetadata* FileMetadata = nullptr;
196     Объявляет — EOS_EResult Result = EOS_TitleStorage_CopyFileMetadataAtIndex(EOSSubsystem->TitleStorageHandle, &CopyFileMetadataAtIndexOptions, &FileMetadata);
197     Если (Result == EOS_EResult::EOS_Success)
199       Если (FileMetadata && FileMetadata->Filename)
201         Вызывает QueryFileSet.Emplace(FCloudFileHeader(ANSI_TO_TCHAR(FileMetadata->Filename), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes))
202         Вызывает UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("Metadata for (%s), size %d"), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes)
204       Вызывает EOS_TitleStorage_FileMetadata_Release(FileMetadata)
206     Иначе
208       Записывает в ErrorStr значение LexToString(Result)
209       Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_CopyFileMetadataAtIndex() failed with error code (%s)"), *ErrorStr)
213 Иначе
215   Записывает в ErrorStr значение LexToString(Data->ResultCode)
216   Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_QueryFileList() failed with error code (%s)"), *ErrorStr)
219 Вызывает TriggerOnEnumerateFilesCompleteDelegates(bWasSuccessful, *ErrorStr)
```

<a id="sym-553660"></a>

## FOnlineTitleFileEOS::GetFileList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 227 · function

```
void FOnlineTitleFileEOS::GetFileList(TArray<FCloudFileHeader> & Files)
```

Выполняет присваивание Files из QueryFileSet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 227–230

```
229 Записывает в Files значение QueryFileSet
```

<a id="sym-553661"></a>

## FOnlineTitleFileEOS::ReadFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 232 · function

```
bool FOnlineTitleFileEOS::ReadFile(const FString & FileName)
```

AST · строки 232–375

```
236 Объявляет — FEOSTitleFile *ExistingTitleFile = FileSet.Find(FileName);
237 Если (ExistingTitleFile != nullptr && ExistingTitleFile->bInProgress)
239   Вызывает EOSSubsystem->ExecuteNextTick([this, FileName]() { UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("ReadFile() already being read (%s)"), *FileName); TriggerOnReadFileCompleteDelegates(false, FileName); })
244   Возвращает true
247 Объявляет — FReadTitleFileCompleteCallback* CallbackObj = new FReadTitleFileCompleteCallback(FOnlineTitleFileEOSWeakPtr(AsShared()));
249 Вызывает CallbackObj->SetNested1CallbackLambda([this](const EOS_TitleStorage_ReadFileDataCallbackInfo* Data) { UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("Read file data (%s) %d bytes"), ANSI_TO_TCHAR(Data->Filename), Data->DataChunkLengthBytes); FEOSTitleFile* TitleFile = FileSet.Find(FString(ANSI_TO_TCHAR(Data->Filename))); if (TitleFile != nullptr) { check(TitleFile->bInProgress); // Is this is the first chunk of data we have received for this file? if (TitleFile->ContentSize == 0 && TitleFile->ContentIndex == 0) { // Store the actual size of the file being read TitleFile->ContentSize = Data->TotalFileSizeBytes; // Is the file being read empty? if (TitleFile->ContentSize == 0) { return EOS_TitleStorage_EReadResult::EOS_TS_RR_ContinueReading; } TitleFile->Contents.AddUninitialized(Data->TotalFileSizeBytes); } if (TitleFile->ContentIndex + Data->DataChunkLengthBytes <= TitleFile->ContentSize) { check(Data->DataChunkLengthBytes > 0); FMemory::Memcpy(TitleFile->Contents.GetData()+ TitleFile->ContentIndex, Data->DataChunk, Data->DataChunkLengthBytes); TitleFile->ContentIndex += Data->DataChunkLengthBytes; return EOS_TitleStorage_EReadResult::EOS_TS_RR_ContinueReading; } else { UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() read size exceeded specified file size (%s)"), ANSI_TO_TCHAR(Data->Filename)); return EOS_TitleStorage_EReadResult::EOS_TS_RR_FailRequest; } } else { UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() unknown file cancelling transfer request (%s)"), ANSI_TO_TCHAR(Data->Filename)); } return EOS_TitleStorage_EReadResult::EOS_TS_RR_CancelRequest; })
292 Вызывает CallbackObj->SetNested2CallbackLambda([this](const EOS_TitleStorage_FileTransferProgressCallbackInfo* Data) { UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("File transfer progress (%s) %d bytes"), ANSI_TO_TCHAR(Data->Filename), Data->BytesTransferred); TriggerOnReadFileProgressDelegates(FString(ANSI_TO_TCHAR(Data->Filename)), Data->BytesTransferred); })
298 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_TitleStorage_ReadFileCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; FEOSTitleFile* TitleFile = FileSet.Find(FString(ANSI_TO_TCHAR(Data->Filename))); if (TitleFile != nullptr) { if (TitleFile->FileTransferRequest != nullptr) { EOS_TitleStorageFileTransferRequest_Release(TitleFile->FileTransferRequest); TitleFile->FileTransferRequest = nullptr; } if (bWasSuccessful) { TitleFile->bIsLoaded = true; TitleFile->bInProgress = false; UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Read (%s), size %zu"), *TitleFile->Filename, TitleFile->ContentSize); } else { // If we fail to complete reading the file, discard it from the known files FileSet.Remove(FString(ANSI_TO_TCHAR(Data->Filename))); UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_ReadFile() failed with error code (%s)"), *LexToString(Data->ResultCode)); } } else { bWasSuccessful = false; UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() unknown transfer request (%s)"), ANSI_TO_TCHAR(Data->Filename)); } TriggerOnReadFileCompleteDelegates(bWasSuccessful, FString(ANSI_TO_TCHAR(Data->Filename))); }
334 Объявляет — FTCHARToUTF8 FileNameConverter(*FileName);
335 Объявляет — const char* AnsiFileName = FileNameConverter.Get();
337 Объявляет — int32 ReadChunkSize = UEOSSettings::GetSettings().TitleStorageReadChunkLength;
338 Если (ReadChunkSize <= 0)
340   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("ReadFile() invalid size TitleStorageReadChunkLength %d"), ReadChunkSize)
341   Записывает в ReadChunkSize значение 16 * 1024
344 Объявляет — EOS_TitleStorage_ReadFileOptions ReadFileOptions = { };
345 Записывает в ReadFileOptions.ApiVersion значение 2
346 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_TITLESTORAGE_READFILEOPTIONS_API_LATEST, 2)
347 Записывает в ReadFileOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(EOSSubsystem->UserManager->GetDefaultLocalUser())
348 Записывает в ReadFileOptions.Filename значение AnsiFileName
349 Записывает в ReadFileOptions.ReadChunkLengthBytes значение (uint32)ReadChunkSize
350 Записывает в ReadFileOptions.ReadFileDataCallback значение CallbackObj->GetNested1CallbackPtr()
351 Записывает в ReadFileOptions.FileTransferProgressCallback значение CallbackObj->GetNested2CallbackPtr()
353 Вызывает UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("ReadFile() reading (%s)"), *FileName)
354 Объявляет — EOS_HTitleStorageFileTransferRequest FileTransferRequest = EOS_TitleStorage_ReadFile(EOSSubsystem->TitleStorageHandle, &ReadFileOptions, CallbackObj, CallbackObj->GetCallbackPtr());
356 Объявляет — bool bStarted = (FileTransferRequest != nullptr);
357 Если (bStarted)
359   Объявляет — FEOSTitleFile TitleFile;
360   Записывает в TitleFile.Filename значение FileName
361   Записывает в TitleFile.FileTransferRequest значение FileTransferRequest
362   Записывает в TitleFile.bInProgress значение true
363   Записывает в FileSet.FindOrAdd(FileName) значение MoveTemp(TitleFile)
365 Иначе
367   Вызывает EOSSubsystem->ExecuteNextTick([this, FileName]() { UE_LOG_ONLINE_TITLEFILE(Error, TEXT("ReadFile() failed to create a transfer request (%s)"), *FileName); TriggerOnReadFileCompleteDelegates(false, FileName); })
374 Возвращает true
```

<a id="sym-553662"></a>

## FOnlineTitleFileEOS::ReadFile::__anon19286e070402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 240 · function

```
FOnlineTitleFileEOS::ReadFile::__anon19286e070402()
```

Лямбда AST · строки 240–243

```
239 Захват лямбды — [this, FileName]
241 Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("ReadFile() already being read (%s)"), *FileName)
242 Вызывает TriggerOnReadFileCompleteDelegates(false, FileName)
```

<a id="sym-553663"></a>

## FOnlineTitleFileEOS::ReadFile::__anon19286e070502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 250 · function

```
FOnlineTitleFileEOS::ReadFile::__anon19286e070502(const EOS_TitleStorage_ReadFileDataCallbackInfo* Data)
```

Лямбда AST · строки 250–290

```
249 Захват лямбды — [this]
251 Вызывает UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("Read file data (%s) %d bytes"), ANSI_TO_TCHAR(Data->Filename), Data->DataChunkLengthBytes)
252 Объявляет — FEOSTitleFile* TitleFile = FileSet.Find(FString(ANSI_TO_TCHAR(Data->Filename)));
253 Если (TitleFile != nullptr)
255   Вызывает check(TitleFile->bInProgress)
257   Если (TitleFile->ContentSize == 0 && TitleFile->ContentIndex == 0)
260     Записывает в TitleFile->ContentSize значение Data->TotalFileSizeBytes
263     Если (TitleFile->ContentSize == 0)
265       Возвращает EOS_TitleStorage_EReadResult::EOS_TS_RR_ContinueReading
268     Вызывает TitleFile->Contents.AddUninitialized(Data->TotalFileSizeBytes)
271   Если (TitleFile->ContentIndex + Data->DataChunkLengthBytes <= TitleFile->ContentSize)
273     Вызывает check(Data->DataChunkLengthBytes > 0)
274     Вызывает FMemory::Memcpy(TitleFile->Contents.GetData()+ TitleFile->ContentIndex, Data->DataChunk, Data->DataChunkLengthBytes)
275     Обновляет TitleFile->ContentIndex операцией += с Data->DataChunkLengthBytes
276     Возвращает EOS_TitleStorage_EReadResult::EOS_TS_RR_ContinueReading
278   Иначе
280     Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() read size exceeded specified file size (%s)"), ANSI_TO_TCHAR(Data->Filename))
281     Возвращает EOS_TitleStorage_EReadResult::EOS_TS_RR_FailRequest
284 Иначе
286   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() unknown file cancelling transfer request (%s)"), ANSI_TO_TCHAR(Data->Filename))
289 Возвращает EOS_TitleStorage_EReadResult::EOS_TS_RR_CancelRequest
```

<a id="sym-553664"></a>

## FOnlineTitleFileEOS::ReadFile::__anon19286e070602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 293 · function

```
FOnlineTitleFileEOS::ReadFile::__anon19286e070602(const EOS_TitleStorage_FileTransferProgressCallbackInfo* Data)
```

Лямбда AST · строки 293–296

```
292 Захват лямбды — [this]
294 Вызывает UE_LOG_ONLINE_TITLEFILE(VeryVerbose, TEXT("File transfer progress (%s) %d bytes"), ANSI_TO_TCHAR(Data->Filename), Data->BytesTransferred)
295 Вызывает TriggerOnReadFileProgressDelegates(FString(ANSI_TO_TCHAR(Data->Filename)), Data->BytesTransferred)
```

<a id="sym-553665"></a>

## FOnlineTitleFileEOS::ReadFile::__anon19286e070702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 299 · function

```
FOnlineTitleFileEOS::ReadFile::__anon19286e070702(const EOS_TitleStorage_ReadFileCallbackInfo* Data)
```

Лямбда AST · строки 299–332

```
298 Захват лямбды — [this]
300 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
302 Объявляет — FEOSTitleFile* TitleFile = FileSet.Find(FString(ANSI_TO_TCHAR(Data->Filename)));
303 Если (TitleFile != nullptr)
305   Если (TitleFile->FileTransferRequest != nullptr)
307     Вызывает EOS_TitleStorageFileTransferRequest_Release(TitleFile->FileTransferRequest)
308     Записывает в TitleFile->FileTransferRequest значение nullptr
311   Если (bWasSuccessful)
313     Записывает в TitleFile->bIsLoaded значение true
314     Записывает в TitleFile->bInProgress значение false
315     Вызывает UE_LOG_ONLINE_TITLEFILE(Verbose, TEXT("Read (%s), size %zu"), *TitleFile->Filename, TitleFile->ContentSize)
317   Иначе
320     Вызывает FileSet.Remove(FString(ANSI_TO_TCHAR(Data->Filename)))
322     Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("EOS_TitleStorage_ReadFile() failed with error code (%s)"), *LexToString(Data->ResultCode))
325 Иначе
327   Записывает в bWasSuccessful значение false
328   Вызывает UE_LOG_ONLINE_TITLEFILE(Warning, TEXT("EOS_TitleStorage_ReadFile() unknown transfer request (%s)"), ANSI_TO_TCHAR(Data->Filename))
331 Вызывает TriggerOnReadFileCompleteDelegates(bWasSuccessful, FString(ANSI_TO_TCHAR(Data->Filename)))
```

<a id="sym-553666"></a>

## FOnlineTitleFileEOS::ReadFile::__anon19286e070802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 368 · function

```
FOnlineTitleFileEOS::ReadFile::__anon19286e070802()
```

Лямбда AST · строки 368–371

```
367 Захват лямбды — [this, FileName]
369 Вызывает UE_LOG_ONLINE_TITLEFILE(Error, TEXT("ReadFile() failed to create a transfer request (%s)"), *FileName)
370 Вызывает TriggerOnReadFileCompleteDelegates(false, FileName)
```

<a id="sym-553667"></a>

## FOnlineTitleFileEOS::HandleTitleFileExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 381 · function

```
bool FOnlineTitleFileEOS::HandleTitleFileExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 381–496

```
383 Если (FParse::Command(&Cmd, TEXT("ENUMERATE")))
385   Объявляет — FString PageString;
386   Объявляет — int32 Page = 0;
388   Если (FParse::Token(Cmd, PageString, false))
390     Записывает в Page значение FCString::Atoi(*PageString)
393   Записывает в OnEnumerateFilesCompleteDelegateHandle значение AddOnEnumerateFilesCompleteDelegate_Handle(FOnEnumerateFilesCompleteDelegate::CreateLambda([this](bool bWasSuccessful, const FString& Error) { UE_LOG_ONLINE(Log, TEXT("EnumerateFiles: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *Error); ClearOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegateHandle); }))
400   Вызывает EnumerateFiles(FPagedQuery(Page))
401   Возвращает true
403 Иначе
403   Если (FParse::Command(&Cmd, TEXT("GETFILELIST")))
405     Объявляет — TArray<FCloudFileHeader> Files;
407     Вызывает GetFileList(Files)
408     Вызывает UE_LOG_ONLINE(Log, TEXT("GetFilesList: %d files last enumerated"), Files.Num())
410     Цикл — for (int32 Index = 0; Index < Files.Num(); ++Index)
412       Вызывает UE_LOG_ONLINE(Log, TEXT("GetFilesList: File (%s), encrypted size %d bytes"), *Files[Index].FileName, Files[Index].FileSize)
415     Возвращает true
417   Иначе
417     Если (FParse::Command(&Cmd, TEXT("READFILE")))
419       Объявляет — FString FileName = FParse::Token(Cmd, false);
420       Если (FileName.IsEmpty())
422         Вызывает UE_LOG_ONLINE(Log, TEXT("ReadFile: Missing filename"))
423         Возвращает true
427       Записывает в OnReadFileProgressDelegateHandle значение AddOnReadFileProgressDelegate_Handle(FOnReadFileProgressDelegate::CreateLambda([this](const FString& FileName, uint64 NumBytes) { UE_LOG_ONLINE(Log, TEXT("ReadFile: Progress (%s) %llu bytes read"), *FileName, NumBytes); }))
432       Записывает в OnReadFileCompleteDelegateHandle значение AddOnReadFileCompleteDelegate_Handle(FOnReadFileCompleteDelegate::CreateLambda([this](bool bWasSuccessful, const FString& Error) { UE_LOG_ONLINE(Log, TEXT("ReadFile: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *Error); ClearOnReadFileProgressDelegate_Handle(OnReadFileProgressDelegateHandle); ClearOnReadFileCompleteDelegate_Handle(OnReadFileCompleteDelegateHandle); }))
440       Вызывает ReadFile(FileName)
441       Возвращает true
443     Иначе
443       Если (FParse::Command(&Cmd, TEXT("GETFILECONTENTS")))
445         Объявляет — FString FileName = FParse::Token(Cmd, false);
446         Если (FileName.IsEmpty())
448           Вызывает UE_LOG_ONLINE(Log, TEXT("GetFileContents: Missing filename"))
449           Возвращает true
452         Объявляет — TArray<uint8> FileContents;
454         Если (GetFileContents(FileName, FileContents))
456           Вызывает UE_LOG_ONLINE(Log, TEXT("GetFileContents: Got contents for (%s), size %d bytes"), *FileName, FileContents.Num())
458         Иначе
460           Вызывает UE_LOG_ONLINE(Log, TEXT("GetFilesContents: Unknown filename or not loaded (%s)"), *FileName)
463         Возвращает true
465       Иначе
465         Если (FParse::Command(&Cmd, TEXT("CLEARFILES")))
467           Вызывает ClearFiles()
468           Возвращает true
470         Иначе
470           Если (FParse::Command(&Cmd, TEXT("CLEARFILE")))
472             Объявляет — FString FileName = FParse::Token(Cmd, false);
473             Если (FileName.IsEmpty())
475               Вызывает UE_LOG_ONLINE(Log, TEXT("ClearFile: Missing filename"))
476               Возвращает true
479             Если (ClearFile(FileName))
481               Вызывает UE_LOG_ONLINE(Log, TEXT("ClearFile: Cleared (%s)"), *FileName)
483             Иначе
485               Вызывает UE_LOG_ONLINE(Log, TEXT("ClearFile: Unknown filename or not loaded (%s)"), *FileName)
488             Возвращает true
490           Иначе
490             Если (FParse::Command(&Cmd, TEXT("DELETECACHEDFILES")))
492               Вызывает DeleteCachedFiles(false)
493               Возвращает true
495 Возвращает false
```

<a id="sym-553668"></a>

## FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 394 · function

```
FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070902(bool bWasSuccessful, const FString& Error)
```

Лямбда AST · строки 394–398

```
393 Захват лямбды — [this]
395 Вызывает UE_LOG_ONLINE(Log, TEXT("EnumerateFiles: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *Error)
397 Вызывает ClearOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegateHandle)
```

<a id="sym-553669"></a>

## FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 428 · function

```
FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070a02(const FString& FileName, uint64 NumBytes)
```

Лямбда AST · строки 428–430

```
427 Захват лямбды — [this]
429 Вызывает UE_LOG_ONLINE(Log, TEXT("ReadFile: Progress (%s) %llu bytes read"), *FileName, NumBytes)
```

<a id="sym-553670"></a>

## FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.cpp, строка 433 · function

```
FOnlineTitleFileEOS::HandleTitleFileExec::__anon19286e070b02(bool bWasSuccessful, const FString& Error)
```

Лямбда AST · строки 433–438

```
432 Захват лямбды — [this]
434 Вызывает UE_LOG_ONLINE(Log, TEXT("ReadFile: %s with error (%s)"), bWasSuccessful ? TEXT("succeeded") : TEXT("failed"), *Error)
436 Вызывает ClearOnReadFileProgressDelegate_Handle(OnReadFileProgressDelegateHandle)
437 Вызывает ClearOnReadFileCompleteDelegate_Handle(OnReadFileCompleteDelegateHandle)
```

<a id="sym-553671"></a>

## FEOSTitleFile::FEOSTitleFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 25 · function

```
FEOSTitleFile::FEOSTitleFile()
```

AST · строки 25–27

```
25 Инициализирует — : ContentSize(0), ContentIndex(0), bIsLoaded(false), bInProgress(false)
26 Пустое тело функции.
```

<a id="sym-553672"></a>

## FEOSTitleFile::Unload

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 29 · prototype

```
void FEOSTitleFile::Unload()
```

[Разбор связанной реализации](symbols-0554.md#sym-553651)

<a id="sym-553673"></a>

## FOnlineTitleFileEOS::FOnlineTitleFileEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 38 · prototype

```
FOnlineTitleFileEOS::FOnlineTitleFileEOS()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553674"></a>

## FOnlineTitleFileEOS::~FOnlineTitleFileEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 39 · prototype

```
FOnlineTitleFileEOS::~FOnlineTitleFileEOS()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553675"></a>

## FOnlineTitleFileEOS::GetFileContents

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 42 · prototype

```
bool FOnlineTitleFileEOS::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0554.md#sym-553652)

Комментарий исходника

```
~IOnlineTitleFile
```

<a id="sym-553676"></a>

## FOnlineTitleFileEOS::ClearFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 43 · prototype

```
bool FOnlineTitleFileEOS::ClearFiles()
```

[Разбор связанной реализации](symbols-0554.md#sym-553653)

<a id="sym-553677"></a>

## FOnlineTitleFileEOS::ClearFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 44 · prototype

```
bool FOnlineTitleFileEOS::ClearFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553654)

<a id="sym-553678"></a>

## FOnlineTitleFileEOS::DeleteCachedFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 45 · prototype

```
void FOnlineTitleFileEOS::DeleteCachedFiles(bool bSkipEnumerated)
```

[Разбор связанной реализации](symbols-0554.md#sym-553655)

<a id="sym-553679"></a>

## FOnlineTitleFileEOS::EnumerateFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 46 · prototype

```
bool FOnlineTitleFileEOS::EnumerateFiles(const FPagedQuery & Page=FPagedQuery ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553657)

<a id="sym-553680"></a>

## FOnlineTitleFileEOS::GetFileList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 47 · prototype

```
void FOnlineTitleFileEOS::GetFileList(TArray<FCloudFileHeader> & Files)
```

[Разбор связанной реализации](symbols-0554.md#sym-553660)

<a id="sym-553681"></a>

## FOnlineTitleFileEOS::ReadFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 48 · prototype

```
bool FOnlineTitleFileEOS::ReadFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553661)

<a id="sym-553682"></a>

## FOnlineTitleFileEOS::FOnlineTitleFileEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 51 · function

```
FOnlineTitleFileEOS::FOnlineTitleFileEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 51–54

```
52 Инициализирует — : EOSSubsystem(InSubsystem)
53 Пустое тело функции.
```

<a id="sym-553683"></a>

## FOnlineTitleFileEOS::HandleTitleFileExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineTitleFileEOS.h, строка 56 · prototype

```
bool FOnlineTitleFileEOS::HandleTitleFileExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553667)

<a id="sym-553684"></a>

## FEOSUserCloudFile::Unload

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 27 · function

```
void FEOSUserCloudFile::Unload()
```

AST · строки 27–38

```
29 Если (bIsLoaded)
31   Вызывает Contents.Empty()
32   Записывает в bIsLoaded значение false
34 Иначе
34   Если (bInProgress)
36     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FEOSUserCloudFile::Unload] Could not unload. File %s is being read or written"), *Filename)
```

<a id="sym-553685"></a>

## FOnlineUserCloudEOS::GetFileContents

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 40 · function

```
bool FOnlineUserCloudEOS::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

AST · строки 40–90

```
42 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
43 Если (!UniqueNetId.IsValid())
45   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetFileContents] Unable to get file contents. User %s is not a local user"), *UserId.ToString())
46   Возвращает false
49 Объявляет — bool bResult = false;
51 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
52 Если (UserCloudFileCollection != nullptr)
54   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
55   Если (UserCloudFile != nullptr)
57     Если (UserCloudFile->bIsLoaded)
59       Записывает в FileContents значение UserCloudFile->Contents
61       Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::GetFileContents] Got data for file %s with a size of %d bytes"), *FileName, FileContents.Num())
63       Записывает в bResult значение true
65     Иначе
68       Если (UserCloudFile->bInProgress)
70         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetFileContents] Unable to get file contents. File %s is being read or written"), *FileName)
73       Иначе
75         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetFileContents] Unable to get file contents. File %s has not been loaded"), *FileName)
79   Иначе
81     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetFileContents] Unable to get file contents. Unknown file %s"), *FileName)
84 Иначе
86   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetFileContents] Unable to get file contents. Unknown user %s"), *UserId.ToString())
89 Возвращает bResult
```

<a id="sym-553686"></a>

## FOnlineUserCloudEOS::ClearFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 92 · function

```
bool FOnlineUserCloudEOS::ClearFiles(const FUniqueNetId & UserId)
```

AST · строки 92–132

```
94 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
95 Если (!UniqueNetId.IsValid())
97   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFiles] Unable to get clear files. User %s is not a local user"), *UserId.ToString())
98   Возвращает false
101 Объявляет — bool bResult = true;
104 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
105 Если (UserCloudFileCollection != nullptr)
107   Перебор — for (TPair<FString, FEOSUserCloudFile>& Entry : *UserCloudFileCollection)
109     Если (Entry.Value.bInProgress)
111       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFiles] Unable to clear files. File %s for user %s is in the process of being read or written"), *Entry.Key, *UserId.ToString())
112       Записывает в bResult значение false
113       Выходит из ближайшего цикла или switch — break;
117 Иначе
119   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFiles] Unable to clear files. Unknown user %s"), *UserId.ToString())
120   Записывает в bResult значение false
124 Если (bResult)
126   Вызывает FileSetsPerUser.Remove(UniqueNetId.ToSharedRef())
128   Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::ClearFiles] Cleared all files for user %s"), *UserId.ToString())
131 Возвращает bResult
```

<a id="sym-553687"></a>

## FOnlineUserCloudEOS::ClearFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 134 · function

```
bool FOnlineUserCloudEOS::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 134–175

```
136 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
137 Если (!UniqueNetId.IsValid())
139   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFile] Unable to get clear file. User %s is not a local user"), *UserId.ToString())
140   Возвращает false
143 Объявляет — bool bResult = false;
145 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
146 Если (UserCloudFileCollection != nullptr)
148   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
149   Если (UserCloudFile != nullptr)
151     Если (UserCloudFile->bInProgress)
153       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFile] Unable to clear file. File %s for user %s is in the process of being read or written"), *FileName, *UserId.ToString())
155     Иначе
157       Вызывает UserCloudFileCollection->Remove(FileName)
159       Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::ClearFile] Cleared file %s for user %s"), *FileName, *UserId.ToString())
161       Записывает в bResult значение true
164   Иначе
166     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFile] Unable to clear file. Unknown file %s"), *FileName)
169 Иначе
171   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ClearFile] Unable to clear file. Unknown user %s"), *UserId.ToString())
174 Возвращает bResult
```

<a id="sym-553688"></a>

## FOnlineUserCloudEOS::EnumerateUserFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 177 · function

```
void FOnlineUserCloudEOS::EnumerateUserFiles(const FUniqueNetId & UserId)
```

AST · строки 177–254

```
179 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
180 Объявляет — const EOS_ProductUserId LocalUserId = UserEOSId.GetProductUserId();
182 Если (LocalUserId == nullptr)
184   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared()]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Could not retrieve EOS_ProductUserId for user %s"), *UserIdRef->ToString()); TriggerOnEnumerateUserFilesCompleteDelegates(false, *UserIdRef); })
189   Завершает вызов без значения
192 Объявляет — EOS_PlayerDataStorage_QueryFileListOptions Options = {};
193 Записывает в Options.ApiVersion значение 2
194 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_QUERYFILELISTOPTIONS_API_LATEST, 2)
195 Записывает в Options.LocalUserId значение LocalUserId
197 Объявляет — FOnQueryFileListCallback* CallbackObj = new FOnQueryFileListCallback(FOnlineUserCloudEOSWeakPtr(AsShared()));
198 Записывает в CallbackObj->CallbackLambda значение [this](const EOS_PlayerDataStorage_QueryFileListCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NotFound; // If the user doesn't have any files yet, we will get a NotFound error, but the query was valid FUniqueNetIdEOSPtr UniqueNetIdPtr = EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(Data->LocalUserId); if (UniqueNetIdPtr.IsValid()) { if (bWasSuccessful) { uint32 FileCount = Data->FileCount; UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Found %d files for user %s"), FileCount, *UniqueNetIdPtr->ToString()); TArray<FCloudFileHeader>& QueryFileSet = QueryFileSetsPerUser.FindOrAdd(UniqueNetIdPtr.ToSharedRef()); QueryFileSet.Empty(); for (uint32 Index = 0; Index < FileCount; ++Index) { EOS_PlayerDataStorage_CopyFileMetadataAtIndexOptions CopyFileMetadataAtIndexOptions = { }; CopyFileMetadataAtIndexOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1); CopyFileMetadataAtIndexOptions.LocalUserId = Data->LocalUserId; CopyFileMetadataAtIndexOptions.Index = Index; EOS_PlayerDataStorage_FileMetadata* FileMetadata = nullptr; EOS_EResult Result = EOS_PlayerDataStorage_CopyFileMetadataAtIndex(EOSSubsystem->PlayerDataStorageHandle, &CopyFileMetadataAtIndexOptions, &FileMetadata); if (Result == EOS_EResult::EOS_Success) { if (FileMetadata && FileMetadata->Filename) { QueryFileSet.Emplace(FCloudFileHeader(ANSI_TO_TCHAR(FileMetadata->Filename), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes)); UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Cached metadata for file %s with size %d"), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes); } EOS_PlayerDataStorage_FileMetadata_Release(FileMetadata); } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] EOS_PlayerDataStorage_CopyFileMetadataAtIndex was not successful. Finished with error %s on file with index %d"), *LexToString(Result), Index); } } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] EOS_PlayerDataStorage_QueryFileList was not successful. Finished with error %s"), *LexToString(Data->ResultCode)); } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] UniqueNetId not found for EOS_ProductUserId %lld"), Data->LocalUserId); } TriggerOnEnumerateUserFilesCompleteDelegates(bWasSuccessful, *UniqueNetIdPtr); }
253 Вызывает EOS_PlayerDataStorage_QueryFileList(EOSSubsystem->PlayerDataStorageHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553689"></a>

## FOnlineUserCloudEOS::EnumerateUserFiles::__anon796cc1bb0102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 184 · function

```
FOnlineUserCloudEOS::EnumerateUserFiles::__anon796cc1bb0102()
```

Лямбда AST · строки 184–187

```
184 Захват лямбды — [this, UserIdRef = UserId.AsShared()]
185 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Could not retrieve EOS_ProductUserId for user %s"), *UserIdRef->ToString())
186 Вызывает TriggerOnEnumerateUserFilesCompleteDelegates(false, *UserIdRef)
```

<a id="sym-553690"></a>

## FOnlineUserCloudEOS::EnumerateUserFiles::__anon796cc1bb0202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 199 · function

```
FOnlineUserCloudEOS::EnumerateUserFiles::__anon796cc1bb0202(const EOS_PlayerDataStorage_QueryFileListCallbackInfo* Data)
```

Лямбда AST · строки 199–251

```
198 Захват лямбды — [this]
200 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success || Data->ResultCode == EOS_EResult::EOS_NotFound;
202 Объявляет — FUniqueNetIdEOSPtr UniqueNetIdPtr = EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(Data->LocalUserId);
203 Если (UniqueNetIdPtr.IsValid())
205   Если (bWasSuccessful)
207     Объявляет — uint32 FileCount = Data->FileCount;
208     Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Found %d files for user %s"), FileCount, *UniqueNetIdPtr->ToString())
210     Объявляет — TArray<FCloudFileHeader>& QueryFileSet = QueryFileSetsPerUser.FindOrAdd(UniqueNetIdPtr.ToSharedRef());
211     Вызывает QueryFileSet.Empty()
213     Цикл — for (uint32 Index = 0; Index < FileCount; ++Index)
215       Объявляет — EOS_PlayerDataStorage_CopyFileMetadataAtIndexOptions CopyFileMetadataAtIndexOptions = { };
216       Записывает в CopyFileMetadataAtIndexOptions.ApiVersion значение 1
217       Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_COPYFILEMETADATAATINDEXOPTIONS_API_LATEST, 1)
218       Записывает в CopyFileMetadataAtIndexOptions.LocalUserId значение Data->LocalUserId
219       Записывает в CopyFileMetadataAtIndexOptions.Index значение Index
221       Объявляет — EOS_PlayerDataStorage_FileMetadata* FileMetadata = nullptr;
222       Объявляет — EOS_EResult Result = EOS_PlayerDataStorage_CopyFileMetadataAtIndex(EOSSubsystem->PlayerDataStorageHandle, &CopyFileMetadataAtIndexOptions, &FileMetadata);
223       Если (Result == EOS_EResult::EOS_Success)
225         Если (FileMetadata && FileMetadata->Filename)
227           Вызывает QueryFileSet.Emplace(FCloudFileHeader(ANSI_TO_TCHAR(FileMetadata->Filename), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes))
229           Вызывает UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] Cached metadata for file %s with size %d"), ANSI_TO_TCHAR(FileMetadata->Filename), FileMetadata->FileSizeBytes)
232         Вызывает EOS_PlayerDataStorage_FileMetadata_Release(FileMetadata)
234       Иначе
236         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] EOS_PlayerDataStorage_CopyFileMetadataAtIndex was not successful. Finished with error %s on file with index %d"), *LexToString(Result), Index)
240   Иначе
242     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] EOS_PlayerDataStorage_QueryFileList was not successful. Finished with error %s"), *LexToString(Data->ResultCode))
245 Иначе
247   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::EnumerateUserFiles] UniqueNetId not found for EOS_ProductUserId %lld"), Data->LocalUserId)
250 Вызывает TriggerOnEnumerateUserFilesCompleteDelegates(bWasSuccessful, *UniqueNetIdPtr)
```

<a id="sym-553691"></a>

## FOnlineUserCloudEOS::GetUserFileList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 256 · function

```
void FOnlineUserCloudEOS::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

AST · строки 256–273

```
258 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
259 Если (!UniqueNetId.IsValid())
261   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetUserFileList] Unable to get user file list. User %s is not a local user"), *UserId.ToString())
262   Завершает вызов без значения
265 Если (const TArray<FCloudFileHeader>* const UserFileSets = QueryFileSetsPerUser.Find(UniqueNetId.ToSharedRef()))
267   Записывает в UserFiles значение *UserFileSets
269 Иначе
271   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::GetUserFileList] User %s doesn't have any cached files."), *UserId.ToString())
```

<a id="sym-553692"></a>

## FOnlineUserCloudEOS::ReadUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 275 · function

```
bool FOnlineUserCloudEOS::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 275–455

```
277 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
278 Если (!UniqueNetId.IsValid())
280   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unable to get read user file. User %s is not a local user"), *UserIdRef->ToString()); TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName); })
285   Возвращает true
288 Объявляет — FUniqueNetIdRef SharedUserId = UniqueNetId.ToSharedRef();
291 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
292 Если (UserCloudFileCollection != nullptr)
294   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
295   Если (UserCloudFile != nullptr && UserCloudFile->bInProgress)
297     Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] File %s for user %s is already in the process of being read or written"), *FileName, *UserIdRef->ToString()); TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName); })
303     Возвращает true
309 Объявляет — FTCHARToUTF8 FileNameUtf8(*FileName);
311 Объявляет — int32 ReadChunkSize = UEOSSettings::GetSettings().TitleStorageReadChunkLength;
312 Если (ReadChunkSize <= 0)
314   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] invalid size TitleStorageReadChunkLength %d. ReadChunkSize set to 16KB by default"), ReadChunkSize)
315   Записывает в ReadChunkSize значение 16 * 1024
318 Объявляет — FReadUserFileCompleteCallback* CallbackObj = new FReadUserFileCompleteCallback(FOnlineUserCloudEOSWeakPtr(AsShared()));
320 Вызывает CallbackObj->SetNested1CallbackLambda([this, SharedUserId, FileName](const EOS_PlayerDataStorage_ReadFileDataCallbackInfo* Data) { UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Reading %d bytes of file %s's data"), Data->DataChunkLengthBytes, *FileName); FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId); if (UserCloudFileCollection != nullptr) { FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName); if (UserCloudFile != nullptr) { check(UserCloudFile->bInProgress); // Is this is the first chunk of data we have received for this file? if (UserCloudFile->ContentSize == 0 && UserCloudFile->ContentIndex == 0) { // Store the actual size of the file being read UserCloudFile->ContentSize = Data->TotalFileSizeBytes; // Is the file being read empty? if (UserCloudFile->ContentSize == 0) { // If the file is empty, we return this value as we would do in the case when we have read the last bytes of a file. The OnReadComplete delegate will trigger immediately after. return EOS_PlayerDataStorage_EReadResult::EOS_RR_ContinueReading; } UserCloudFile->Contents.AddUninitialized(Data->TotalFileSizeBytes); } if (UserCloudFile->ContentIndex + Data->DataChunkLengthBytes <= UserCloudFile->ContentSize) { check(Data->DataChunkLengthBytes > 0); FMemory::Memcpy(UserCloudFile->Contents.GetData() + UserCloudFile->ContentIndex, Data->DataChunk, Data->DataChunkLengthBytes); UserCloudFile->ContentIndex += Data->DataChunkLengthBytes; return EOS_PlayerDataStorage_EReadResult::EOS_RR_ContinueReading; } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Read size exceeded specified file size for file %s"), *FileName); return EOS_PlayerDataStorage_EReadResult::EOS_RR_FailRequest; } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown file %s. Cancelling transfer request"), *FileName); } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown user %s. Cancelling transfer request for file %s"), *SharedUserId->ToString(), *FileName); } return EOS_PlayerDataStorage_EReadResult::EOS_RR_CancelRequest; })
374 Вызывает CallbackObj->SetNested2CallbackLambda([this, SharedUserId, FileName](const _tagEOS_PlayerDataStorage_FileTransferProgressCallbackInfo* Data) { UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] File transfer progress for file %s is %d bytes"), *FileName, Data->BytesTransferred); //TriggerOnReadUserFileProgressDelegates(Data->BytesTransferred, *SharedUserId, FileName); It doesn't exist, maybe we should add it })
380 Записывает в CallbackObj->CallbackLambda значение [this, SharedUserId, FileName](const EOS_PlayerDataStorage_ReadFileCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId); if (UserCloudFileCollection != nullptr) { FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName); if (UserCloudFile != nullptr) { if (UserCloudFile->FileTransferRequest != nullptr) { EOS_PlayerDataStorageFileTransferRequest_Release(UserCloudFile->FileTransferRequest); UserCloudFile->FileTransferRequest = nullptr; } if (bWasSuccessful) { UserCloudFile->bIsLoaded = true; UserCloudFile->bInProgress = false; UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Read file %s with size %zu"), *UserCloudFile->Filename, UserCloudFile->ContentSize); } else { // If we fail to complete reading the file, discard it from the known files FileSetsPerUser.Find(SharedUserId)->Remove(FileName); UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] EOS_PlayerDataStorage_ReadFile was not successful for file %s. Finished with error %s"), *FileName, *LexToString(Data->ResultCode)); } } else { bWasSuccessful = false; UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown transfer request for file %s"), *FileName); } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown user %s for file %s's transfer request"), *SharedUserId->ToString(), *FileName); } TriggerOnReadUserFileCompleteDelegates(bWasSuccessful, *SharedUserId, FileName); }
424 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
426 Объявляет — EOS_PlayerDataStorage_ReadFileOptions ReadFileOptions = {};
427 Записывает в ReadFileOptions.ApiVersion значение 2
428 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_READFILEOPTIONS_API_LATEST, 2)
429 Записывает в ReadFileOptions.LocalUserId значение UserEOSId.GetProductUserId()
430 Записывает в ReadFileOptions.Filename значение FileNameUtf8.Get()
431 Записывает в ReadFileOptions.ReadChunkLengthBytes значение (uint32_t)ReadChunkSize
432 Записывает в ReadFileOptions.ReadFileDataCallback значение CallbackObj->GetNested1CallbackPtr()
433 Записывает в ReadFileOptions.FileTransferProgressCallback значение CallbackObj->GetNested2CallbackPtr()
435 Объявляет — EOS_HPlayerDataStorageFileTransferRequest FileTransferRequest = EOS_PlayerDataStorage_ReadFile(EOSSubsystem->PlayerDataStorageHandle, &ReadFileOptions, CallbackObj, CallbackObj->GetCallbackPtr());
437 Если (FileTransferRequest != nullptr)
439   Объявляет — FEOSUserCloudFile UserCloudFile;
440   Записывает в UserCloudFile.Filename значение FileName
441   Записывает в UserCloudFile.FileTransferRequest значение FileTransferRequest
442   Записывает в UserCloudFile.bInProgress значение true
443   Записывает в FileSetsPerUser.FindOrAdd(SharedUserId).FindOrAdd(FileName) значение MoveTemp(UserCloudFile)
445 Иначе
447   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Failed to create a transfer request for user's %s file with name %s"), *UserIdRef->ToString(), *FileName); TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName); })
454 Возвращает true
```

<a id="sym-553693"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 281 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0302()
```

Лямбда AST · строки 281–284

```
280 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
282 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unable to get read user file. User %s is not a local user"), *UserIdRef->ToString())
283 Вызывает TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553694"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 298 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0402()
```

Лямбда AST · строки 298–301

```
297 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
299 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] File %s for user %s is already in the process of being read or written"), *FileName, *UserIdRef->ToString())
300 Вызывает TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553695"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 321 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0502(const EOS_PlayerDataStorage_ReadFileDataCallbackInfo* Data)
```

Лямбда AST · строки 321–372

```
320 Захват лямбды — [this, SharedUserId, FileName]
322 Вызывает UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Reading %d bytes of file %s's data"), Data->DataChunkLengthBytes, *FileName)
324 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
325 Если (UserCloudFileCollection != nullptr)
327   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
328   Если (UserCloudFile != nullptr)
330     Вызывает check(UserCloudFile->bInProgress)
333     Если (UserCloudFile->ContentSize == 0 && UserCloudFile->ContentIndex == 0)
336       Записывает в UserCloudFile->ContentSize значение Data->TotalFileSizeBytes
339       Если (UserCloudFile->ContentSize == 0)
342         Возвращает EOS_PlayerDataStorage_EReadResult::EOS_RR_ContinueReading
345       Вызывает UserCloudFile->Contents.AddUninitialized(Data->TotalFileSizeBytes)
348     Если (UserCloudFile->ContentIndex + Data->DataChunkLengthBytes <= UserCloudFile->ContentSize)
350       Вызывает check(Data->DataChunkLengthBytes > 0)
351       Вызывает FMemory::Memcpy(UserCloudFile->Contents.GetData() + UserCloudFile->ContentIndex, Data->DataChunk, Data->DataChunkLengthBytes)
352       Обновляет UserCloudFile->ContentIndex операцией += с Data->DataChunkLengthBytes
353       Возвращает EOS_PlayerDataStorage_EReadResult::EOS_RR_ContinueReading
355     Иначе
357       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Read size exceeded specified file size for file %s"), *FileName)
358       Возвращает EOS_PlayerDataStorage_EReadResult::EOS_RR_FailRequest
361   Иначе
363     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown file %s. Cancelling transfer request"), *FileName)
366 Иначе
368   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown user %s. Cancelling transfer request for file %s"), *SharedUserId->ToString(), *FileName)
371 Возвращает EOS_PlayerDataStorage_EReadResult::EOS_RR_CancelRequest
```

<a id="sym-553696"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 375 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0602(const _tagEOS_PlayerDataStorage_FileTransferProgressCallbackInfo* Data)
```

Лямбда AST · строки 375–378

```
374 Захват лямбды — [this, SharedUserId, FileName]
376 Вызывает UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] File transfer progress for file %s is %d bytes"), *FileName, Data->BytesTransferred)
```

<a id="sym-553697"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 381 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0702(const EOS_PlayerDataStorage_ReadFileCallbackInfo* Data)
```

Лямбда AST · строки 381–422

```
380 Захват лямбды — [this, SharedUserId, FileName]
382 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
384 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
385 Если (UserCloudFileCollection != nullptr)
387   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
388   Если (UserCloudFile != nullptr)
390     Если (UserCloudFile->FileTransferRequest != nullptr)
392       Вызывает EOS_PlayerDataStorageFileTransferRequest_Release(UserCloudFile->FileTransferRequest)
393       Записывает в UserCloudFile->FileTransferRequest значение nullptr
396     Если (bWasSuccessful)
398       Записывает в UserCloudFile->bIsLoaded значение true
399       Записывает в UserCloudFile->bInProgress значение false
400       Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Read file %s with size %zu"), *UserCloudFile->Filename, UserCloudFile->ContentSize)
402     Иначе
405       Вызывает FileSetsPerUser.Find(SharedUserId)->Remove(FileName)
407       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] EOS_PlayerDataStorage_ReadFile was not successful for file %s. Finished with error %s"), *FileName, *LexToString(Data->ResultCode))
410   Иначе
412     Записывает в bWasSuccessful значение false
413     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown transfer request for file %s"), *FileName)
416 Иначе
418   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Unknown user %s for file %s's transfer request"), *SharedUserId->ToString(), *FileName)
421 Вызывает TriggerOnReadUserFileCompleteDelegates(bWasSuccessful, *SharedUserId, FileName)
```

<a id="sym-553698"></a>

## FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 448 · function

```
FOnlineUserCloudEOS::ReadUserFile::__anon796cc1bb0802()
```

Лямбда AST · строки 448–451

```
447 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
449 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::ReadUserFile] Failed to create a transfer request for user's %s file with name %s"), *UserIdRef->ToString(), *FileName)
450 Вызывает TriggerOnReadUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553699"></a>

## FOnlineUserCloudEOS::WriteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 457 · function

```
bool FOnlineUserCloudEOS::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload)
```

AST · строки 457–637

```
459 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
460 Если (!UniqueNetId.IsValid())
462   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unable to write file. User %s is not a local user"), *UserIdRef->ToString()); TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName); })
468   Возвращает true
471 Объявляет — FUniqueNetIdRef SharedUserId = UniqueNetId.ToSharedRef();
474 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
475 Если (UserCloudFileCollection != nullptr)
477   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
478   Если (UserCloudFile != nullptr && UserCloudFile->bInProgress)
480     Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] File %s for user %s is already in the process of being read or written."), *FileName, *UserIdRef->ToString()); TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName); })
486     Возвращает true
492 Объявляет — FTCHARToUTF8 FileNameUtf8(*FileName);
495 Объявляет — int32 ReadChunkSize = UEOSSettings::GetSettings().TitleStorageReadChunkLength;
496 Если (ReadChunkSize <= 0)
498   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] invalid size TitleStorageReadChunkLength %d"), ReadChunkSize)
499   Записывает в ReadChunkSize значение 16 * 1024
502 Объявляет — FWriteUserFileCompleteCallback* CallbackObj = new FWriteUserFileCompleteCallback(FOnlineUserCloudEOSWeakPtr(AsShared()));
504 Вызывает CallbackObj->SetNested1CallbackLambda([this, SharedUserId, FileName](const EOS_PlayerDataStorage_WriteFileDataCallbackInfo* Data, void* OutDataBuffer, uint32_t* OutDataWritten) { UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Writing file data for %s"), *FileName); FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId); if (UserCloudFileCollection != nullptr) { FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName); if (UserCloudFile != nullptr) { check(UserCloudFile->bInProgress); size_t BytesToWrite = FMath::Min(Data->DataBufferLengthBytes, (uint32_t)(UserCloudFile->ContentSize - UserCloudFile->ContentIndex)); if (BytesToWrite == 0) { return EOS_PlayerDataStorage_EWriteResult::EOS_WR_CompleteRequest; } if (UserCloudFile->ContentIndex + BytesToWrite <= UserCloudFile->ContentSize) { check(BytesToWrite > 0); FMemory::Memcpy(OutDataBuffer, static_cast<const void*>(&UserCloudFile->Contents[UserCloudFile->ContentIndex]), BytesToWrite); *OutDataWritten = static_cast<uint32_t>(BytesToWrite); UserCloudFile->ContentIndex += (size_t)*OutDataWritten; UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Wrote %zu bytes for file %s"), BytesToWrite, *FileName); return EOS_PlayerDataStorage_EWriteResult::EOS_WR_ContinueWriting; } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Read size exceeded specified file size for file %s"), *FileName); return EOS_PlayerDataStorage_EWriteResult::EOS_WR_FailRequest; } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown file %s. Cancelling transfer request"), *FileName); } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown user %s. Cancelling transfer request for file %s"), *SharedUserId->ToString(), *FileName); } return EOS_PlayerDataStorage_EWriteResult::EOS_WR_CancelRequest; })
553 Вызывает CallbackObj->SetNested2CallbackLambda([this, SharedUserId, FileName](const EOS_PlayerDataStorage_FileTransferProgressCallbackInfo* Data) { UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] File transfer progress for file %s is %d bytes"), *FileName, Data->BytesTransferred); TriggerOnWriteUserFileProgress64Delegates(Data->BytesTransferred, *SharedUserId, FileName); })
560 Записывает в CallbackObj->CallbackLambda значение [this, SharedUserId, FileName](const EOS_PlayerDataStorage_WriteFileCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId); if (UserCloudFileCollection != nullptr) { FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName); if (UserCloudFile != nullptr) { if (UserCloudFile->FileTransferRequest != nullptr) { EOS_PlayerDataStorageFileTransferRequest_Release(UserCloudFile->FileTransferRequest); UserCloudFile->FileTransferRequest = nullptr; } if (bWasSuccessful) { UserCloudFile->bIsLoaded = true; UserCloudFile->bInProgress = false; UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Wrote file %s with size %zu"), *UserCloudFile->Filename, UserCloudFile->ContentSize); } else { // If we fail to complete writing the file, discard it from the known files FileSetsPerUser.Find(SharedUserId)->Remove(FileName); UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] EOS_PlayerDataStorage_WriteFile was not successful. Finished with error %s"), *LexToString(Data->ResultCode)); } } else { bWasSuccessful = false; UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown transfer request for file %s"), *FileName); } } else { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown user %s for file %s's transfer request"), *SharedUserId->ToString(), *FileName); } TriggerOnWriteUserFileCompleteDelegates(bWasSuccessful, *SharedUserId, FileName); }
604 Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
606 Объявляет — EOS_PlayerDataStorage_WriteFileOptions WriteFileOptions = {};
607 Записывает в WriteFileOptions.ApiVersion значение 2
608 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_WRITEFILEOPTIONS_API_LATEST, 2)
609 Записывает в WriteFileOptions.LocalUserId значение UserEOSId.GetProductUserId()
610 Записывает в WriteFileOptions.Filename значение FileNameUtf8.Get()
611 Записывает в WriteFileOptions.ChunkLengthBytes значение (uint32_t)ReadChunkSize
612 Записывает в WriteFileOptions.WriteFileDataCallback значение CallbackObj->GetNested1CallbackPtr()
613 Записывает в WriteFileOptions.FileTransferProgressCallback значение CallbackObj->GetNested2CallbackPtr()
615 Объявляет — EOS_HPlayerDataStorageFileTransferRequest FileTransferRequest = EOS_PlayerDataStorage_WriteFile(EOSSubsystem->PlayerDataStorageHandle, &WriteFileOptions, CallbackObj, CallbackObj->GetCallbackPtr());
617 Если (FileTransferRequest != nullptr)
619   Объявляет — FEOSUserCloudFile UserCloudFile;
620   Записывает в UserCloudFile.Filename значение FileName
621   Записывает в UserCloudFile.FileTransferRequest значение FileTransferRequest
622   Записывает в UserCloudFile.bInProgress значение true
623   Записывает в UserCloudFile.ContentSize значение FileContents.Num()
624   Записывает в UserCloudFile.Contents значение FileContents
625   Записывает в FileSetsPerUser.FindOrAdd(SharedUserId).FindOrAdd(FileName) значение MoveTemp(UserCloudFile)
627 Иначе
629   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Failed to create a transfer request for user's %s file with name %s"), *UserIdRef->ToString(), *FileName); TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName); })
636 Возвращает true
```

<a id="sym-553700"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 463 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0902()
```

Лямбда AST · строки 463–466

```
462 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
464 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unable to write file. User %s is not a local user"), *UserIdRef->ToString())
465 Вызывает TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553701"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 481 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0a02()
```

Лямбда AST · строки 481–484

```
480 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
482 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] File %s for user %s is already in the process of being read or written."), *FileName, *UserIdRef->ToString())
483 Вызывает TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553702"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 505 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0b02(const EOS_PlayerDataStorage_WriteFileDataCallbackInfo* Data, void* OutDataBuffer, uint32_t* OutDataWritten)
```

Лямбда AST · строки 505–551

```
504 Захват лямбды — [this, SharedUserId, FileName]
506 Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Writing file data for %s"), *FileName)
508 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
509 Если (UserCloudFileCollection != nullptr)
511   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
512   Если (UserCloudFile != nullptr)
514     Вызывает check(UserCloudFile->bInProgress)
516     Объявляет — size_t BytesToWrite = FMath::Min(Data->DataBufferLengthBytes, (uint32_t)(UserCloudFile->ContentSize - UserCloudFile->ContentIndex));
518     Если (BytesToWrite == 0)
520       Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_CompleteRequest
522     Если (UserCloudFile->ContentIndex + BytesToWrite <= UserCloudFile->ContentSize)
524       Вызывает check(BytesToWrite > 0)
525       Вызывает FMemory::Memcpy(OutDataBuffer, static_cast<const void*>(&UserCloudFile->Contents[UserCloudFile->ContentIndex]), BytesToWrite)
526       Записывает в *OutDataWritten значение static_cast<uint32_t>(BytesToWrite)
528       Обновляет UserCloudFile->ContentIndex операцией += с (size_t)*OutDataWritten
530       Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Wrote %zu bytes for file %s"), BytesToWrite, *FileName)
532       Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_ContinueWriting
534     Иначе
536       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Read size exceeded specified file size for file %s"), *FileName)
537       Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_FailRequest
540   Иначе
542     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown file %s. Cancelling transfer request"), *FileName)
545 Иначе
547   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown user %s. Cancelling transfer request for file %s"), *SharedUserId->ToString(), *FileName)
550 Возвращает EOS_PlayerDataStorage_EWriteResult::EOS_WR_CancelRequest
```

<a id="sym-553703"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 554 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0c02(const EOS_PlayerDataStorage_FileTransferProgressCallbackInfo* Data)
```

Лямбда AST · строки 554–558

```
553 Захват лямбды — [this, SharedUserId, FileName]
555 Вызывает UE_LOG_ONLINE_CLOUD(VeryVerbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] File transfer progress for file %s is %d bytes"), *FileName, Data->BytesTransferred)
557 Вызывает TriggerOnWriteUserFileProgress64Delegates(Data->BytesTransferred, *SharedUserId, FileName)
```

<a id="sym-553704"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 561 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0d02(const EOS_PlayerDataStorage_WriteFileCallbackInfo* Data)
```

Лямбда AST · строки 561–602

```
560 Захват лямбды — [this, SharedUserId, FileName]
562 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
564 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(SharedUserId);
565 Если (UserCloudFileCollection != nullptr)
567   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
568   Если (UserCloudFile != nullptr)
570     Если (UserCloudFile->FileTransferRequest != nullptr)
572       Вызывает EOS_PlayerDataStorageFileTransferRequest_Release(UserCloudFile->FileTransferRequest)
573       Записывает в UserCloudFile->FileTransferRequest значение nullptr
576     Если (bWasSuccessful)
578       Записывает в UserCloudFile->bIsLoaded значение true
579       Записывает в UserCloudFile->bInProgress значение false
580       Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Wrote file %s with size %zu"), *UserCloudFile->Filename, UserCloudFile->ContentSize)
582     Иначе
585       Вызывает FileSetsPerUser.Find(SharedUserId)->Remove(FileName)
587       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] EOS_PlayerDataStorage_WriteFile was not successful. Finished with error %s"), *LexToString(Data->ResultCode))
590   Иначе
592     Записывает в bWasSuccessful значение false
593     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown transfer request for file %s"), *FileName)
596 Иначе
598   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Unknown user %s for file %s's transfer request"), *SharedUserId->ToString(), *FileName)
601 Вызывает TriggerOnWriteUserFileCompleteDelegates(bWasSuccessful, *SharedUserId, FileName)
```

<a id="sym-553705"></a>

## FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 630 · function

```
FOnlineUserCloudEOS::WriteUserFile::__anon796cc1bb0e02()
```

Лямбда AST · строки 630–633

```
629 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
631 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::WriteUserFile] Failed to create a transfer request for user's %s file with name %s"), *UserIdRef->ToString(), *FileName)
632 Вызывает TriggerOnWriteUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553706"></a>

## FOnlineUserCloudEOS::CancelWriteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 639 · function

```
void FOnlineUserCloudEOS::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 639–694

```
641 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
642 Если (!UniqueNetId.IsValid())
644   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] Unable to cancel file writing. User %s is not a local user"), *UserIdRef->ToString()); TriggerOnWriteUserFileCanceledDelegates(false, *UserIdRef, FileName); })
650   Завершает вызов без значения
653 Объявляет — bool bWasSuccessful = false;
655 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
656 Если (UserCloudFileCollection != nullptr)
658   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
659   Если (UserCloudFile != nullptr)
661     Если (UserCloudFile->bInProgress)
663       Объявляет — EOS_EResult Result = EOS_PlayerDataStorageFileTransferRequest_CancelRequest(UserCloudFile->FileTransferRequest);
664       Записывает в bWasSuccessful значение Result == EOS_EResult::EOS_Success
665       Если (bWasSuccessful)
667         Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] EOS_PlayerDataStorageFileTransferRequest_CancelRequest was successful. Cancelled write operation of file %s for user %s."), *FileName, *UserId.ToString())
669       Иначе
672         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] EOS_PlayerDataStorageFileTransferRequest_CancelRequest was not successful. Finished with error %s"), *LexToString(Result))
675     Иначе
677       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] File %s is not in progress of reading or writing. Unable to cancel."), *FileName)
680   Иначе
682     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] Unknown file %s"), *FileName)
685 Иначе
687   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] Unknown user %s"), *UserId.ToString())
690 Вызывает EOSSubsystem->ExecuteNextTick([this, bWasSuccessful, UserIdRef = UserId.AsShared(), FileName]() { TriggerOnWriteUserFileCanceledDelegates(bWasSuccessful, *UserIdRef, FileName); })
```

<a id="sym-553707"></a>

## FOnlineUserCloudEOS::CancelWriteUserFile::__anon796cc1bb0f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 645 · function

```
FOnlineUserCloudEOS::CancelWriteUserFile::__anon796cc1bb0f02()
```

Лямбда AST · строки 645–648

```
644 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
646 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::CancelWriteUserFile] Unable to cancel file writing. User %s is not a local user"), *UserIdRef->ToString())
647 Вызывает TriggerOnWriteUserFileCanceledDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553708"></a>

## FOnlineUserCloudEOS::CancelWriteUserFile::__anon796cc1bb1002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 691 · function

```
FOnlineUserCloudEOS::CancelWriteUserFile::__anon796cc1bb1002()
```

Лямбда AST · строки 691–693

```
690 Захват лямбды — [this, bWasSuccessful, UserIdRef = UserId.AsShared(), FileName]
692 Вызывает TriggerOnWriteUserFileCanceledDelegates(bWasSuccessful, *UserIdRef, FileName)
```

<a id="sym-553709"></a>

## FOnlineUserCloudEOS::DeleteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 696 · function

```
bool FOnlineUserCloudEOS::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

AST · строки 696–788

```
698 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
699 Если (!UniqueNetId.IsValid())
701   Вызывает EOSSubsystem->ExecuteNextTick([this, UserIdRef = UserId.AsShared(), FileName]() { UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] Unable to delete user file. User %s is not a local user"), *UserIdRef->ToString()); TriggerOnDeleteUserFileCompleteDelegates(false, *UserIdRef, FileName); })
707   Возвращает true
711 Если (bShouldLocallyDelete)
713   Объявляет — bool bWasLocalDeletionSuccessful = false;
715   Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
716   Если (UserCloudFileCollection != nullptr)
718     Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
719     Если (UserCloudFile != nullptr)
722       Если (!UserCloudFile->bInProgress)
724         Вызывает UserCloudFile->Unload()
726         Записывает в bWasLocalDeletionSuccessful значение true
728       Иначе
730         Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] Unable to delete. File %s for user %s is in the process of being read or written."), *FileName, *UserId.ToString())
733     Иначе
735       Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] Unknown file (%s)"), *FileName)
738   Иначе
740     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] Unknown user (%s)"), *UserId.ToString())
743   Если (!bShouldCloudDelete)
745     Вызывает EOSSubsystem->ExecuteNextTick([this, bWasLocalDeletionSuccessful, UserIdRef = UserId.AsShared(), FileName]() { TriggerOnDeleteUserFileCompleteDelegates(bWasLocalDeletionSuccessful, *UserIdRef, FileName); })
750     Возвращает true
755 Если (bShouldCloudDelete)
757   Объявляет — FTCHARToUTF8 FileNameUtf8(*FileName);
759   Объявляет — const FUniqueNetIdEOS& UserEOSId = FUniqueNetIdEOS::Cast(UserId);
761   Объявляет — EOS_PlayerDataStorage_DeleteFileOptions Options = {};
762   Записывает в Options.ApiVersion значение 1
763   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLAYERDATASTORAGE_DELETEFILEOPTIONS_API_LATEST, 1)
764   Записывает в Options.LocalUserId значение UserEOSId.GetProductUserId()
765   Записывает в Options.Filename значение FileNameUtf8.Get()
767   Объявляет — FOnDeleteFileCallback* CallbackObj = new FOnDeleteFileCallback(FOnlineUserCloudEOSWeakPtr(AsShared()));
768   Записывает в CallbackObj->CallbackLambda значение [this, UserIdRef = UserId.AsShared(), FileName](const EOS_PlayerDataStorage_DeleteFileCallbackInfo* Data) { bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (bWasSuccessful) { UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] EOS_PlayerDataStorage_DeleteFile was successful.")); } else { // File deletion operations can fail if the user does not own the file UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] EOS_PlayerDataStorage_DeleteFile was not successful for file %s. Finished with error %s"), *FileName, *LexToString(Data->ResultCode)); } TriggerOnDeleteUserFileCompleteDelegates(bWasSuccessful, *UserIdRef, FileName); }
784   Вызывает EOS_PlayerDataStorage_DeleteFile(EOSSubsystem->PlayerDataStorageHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
787 Возвращает true
```

<a id="sym-553710"></a>

## FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 702 · function

```
FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1102()
```

Лямбда AST · строки 702–705

```
701 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
703 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] Unable to delete user file. User %s is not a local user"), *UserIdRef->ToString())
704 Вызывает TriggerOnDeleteUserFileCompleteDelegates(false, *UserIdRef, FileName)
```

<a id="sym-553711"></a>

## FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 746 · function

```
FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1202()
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — [this, bWasLocalDeletionSuccessful, UserIdRef = UserId.AsShared(), FileName]
747 Вызывает TriggerOnDeleteUserFileCompleteDelegates(bWasLocalDeletionSuccessful, *UserIdRef, FileName)
```

<a id="sym-553712"></a>

## FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 769 · function

```
FOnlineUserCloudEOS::DeleteUserFile::__anon796cc1bb1302(const EOS_PlayerDataStorage_DeleteFileCallbackInfo* Data)
```

Лямбда AST · строки 769–782

```
768 Захват лямбды — [this, UserIdRef = UserId.AsShared(), FileName]
770 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
771 Если (bWasSuccessful)
773   Вызывает UE_LOG_ONLINE_CLOUD(Verbose, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] EOS_PlayerDataStorage_DeleteFile was successful."))
775 Иначе
778   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DeleteUserFile] EOS_PlayerDataStorage_DeleteFile was not successful for file %s. Finished with error %s"), *FileName, *LexToString(Data->ResultCode))
781 Вызывает TriggerOnDeleteUserFileCompleteDelegates(bWasSuccessful, *UserIdRef, FileName)
```

<a id="sym-553713"></a>

## FOnlineUserCloudEOS::RequestUsageInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 790 · function

```
bool FOnlineUserCloudEOS::RequestUsageInfo(const FUniqueNetId & UserId)
```

AST · строки 790–794

```
792 Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::RequestUsageInfo] Not supported by API"))
793 Возвращает false
```

<a id="sym-553714"></a>

## FOnlineUserCloudEOS::DumpCloudState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 796 · function

```
void FOnlineUserCloudEOS::DumpCloudState(const FUniqueNetId & UserId)
```

AST · строки 796–815

```
798 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
799 Если (!UniqueNetId.IsValid())
801   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DumpCloudState] Unable to dump cloud state. User %s is not a local user"), *UserId.ToString())
802   Завершает вызов без значения
806 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
807 Если (UserCloudFileCollection != nullptr)
809   Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("[FOnlineUserCloudEOS::DumpCloudState] User %s has %d files cached."), *UserId.ToString(), UserCloudFileCollection->Num())
811 Иначе
813   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DumpCloudState] Unknown user (%s)"), *UserId.ToString())
```

<a id="sym-553715"></a>

## FOnlineUserCloudEOS::DumpCloudFileState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 817 · function

```
void FOnlineUserCloudEOS::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

AST · строки 817–843

```
819 Объявляет — FUniqueNetIdPtr UniqueNetId = EOSSubsystem->UserManager->GetUniquePlayerId(EOSSubsystem->UserManager->GetLocalUserNumFromUniqueNetId(UserId));
820 Если (!UniqueNetId.IsValid())
822   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DumpCloudFileState] Unable to dump cloud file state. User %s is not a local user"), *UserId.ToString())
823   Завершает вызов без значения
826 Объявляет — FUserCloudFileCollection* UserCloudFileCollection = FileSetsPerUser.Find(UniqueNetId.ToSharedRef());
827 Если (UserCloudFileCollection != nullptr)
829   Объявляет — FEOSUserCloudFile* UserCloudFile = UserCloudFileCollection->Find(FileName);
830   Если (UserCloudFile != nullptr)
832     Вызывает UE_LOG_ONLINE_CLOUD(Log, TEXT("[FOnlineUserCloudEOS::DumpCloudFileState] File %s state: ContentSize (%zu), IsLoaded (%d), InProgress (%d)"), *UserCloudFile->Filename, UserCloudFile->ContentSize, UserCloudFile->bIsLoaded, UserCloudFile->bInProgress)
834   Иначе
836     Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DumpCloudFileState] Unknown file (%s)"), *FileName)
839 Иначе
841   Вызывает UE_LOG_ONLINE_CLOUD(Warning, TEXT("[FOnlineUserCloudEOS::DumpCloudFileState] Unknown user (%s)"), *UserId.ToString())
```

<a id="sym-553716"></a>

## WriteRandomFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 845 · function

```
void WriteRandomFile(TArray<uint8> & Buffer,int32 Size)
```

AST · строки 845–853

```
847 Вызывает Buffer.Empty(Size)
848 Вызывает Buffer.AddUninitialized(Size)
849 Цикл — for (int32 i = 0; i < Size; i++)
851   Записывает в Buffer[i] значение i % 255
```

<a id="sym-553717"></a>

## FOnlineUserCloudEOS::HandleUserCloudExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.cpp, строка 855 · function

```
bool FOnlineUserCloudEOS::HandleUserCloudExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 855–963

```
857 Объявляет — bool bWasHandled = false;
859 Если (FParse::Command(&Cmd, TEXT("ENUMERATEUSERFILES")))
861   Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
863   Вызывает EnumerateUserFiles(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex))
865   Записывает в bWasHandled значение true
867 Иначе
867   Если (FParse::Command(&Cmd, TEXT("GETUSERFILELIST")))
869     Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
871     Объявляет — TArray<FCloudFileHeader> UserFileList;
872     Вызывает GetUserFileList(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), UserFileList)
874     Записывает в bWasHandled значение true
876   Иначе
876     Если (FParse::Command(&Cmd, TEXT("WRITEUSERFILE")))
878       Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
879       Объявляет — FString FileName = FParse::Token(Cmd, false);
880       Объявляет — int32 FileSize = FCString::Atoi(*FParse::Token(Cmd, false));
881       Объявляет — TArray<uint8> FileContents;
882       Вызывает WriteRandomFile(FileContents, FileSize)
884       Вызывает WriteUserFile(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName, FileContents)
886       Записывает в bWasHandled значение true
888     Иначе
888       Если (FParse::Command(&Cmd, TEXT("READUSERFILE")))
890         Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
891         Объявляет — FString FileName = FParse::Token(Cmd, false);
893         Вызывает ReadUserFile(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName)
895         Записывает в bWasHandled значение true
897       Иначе
897         Если (FParse::Command(&Cmd, TEXT("GETFILECONTENTS")))
899           Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
900           Объявляет — FString FileName = FParse::Token(Cmd, false);
902           Объявляет — TArray<uint8> FileContents;
903           Вызывает GetFileContents(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName, FileContents)
905           Записывает в bWasHandled значение true
907         Иначе
907           Если (FParse::Command(&Cmd, TEXT("DELETEUSERFILE")))
909             Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
910             Объявляет — FString FileName = FParse::Token(Cmd, false);
911             Объявляет — bool bShouldCloudDelete = (bool)FCString::Atoi(*FParse::Token(Cmd, false));
912             Объявляет — bool bShouldLocallyDelete = (bool)FCString::Atoi(*FParse::Token(Cmd, false));
914             Вызывает DeleteUserFile(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName, bShouldCloudDelete, bShouldLocallyDelete)
916             Записывает в bWasHandled значение true
918           Иначе
918             Если (FParse::Command(&Cmd, TEXT("CLEARFILES")))
920               Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
922               Вызывает ClearFiles(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex))
924               Записывает в bWasHandled значение true
926             Иначе
926               Если (FParse::Command(&Cmd, TEXT("CLEARFILE")))
928                 Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
929                 Объявляет — FString FileName = FParse::Token(Cmd, false);
931                 Вызывает ClearFile(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName)
933                 Записывает в bWasHandled значение true
935               Иначе
935                 Если (FParse::Command(&Cmd, TEXT("CANCELWRITEUSERFILE")))
937                   Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
938                   Объявляет — FString FileName = FParse::Token(Cmd, false);
940                   Вызывает CancelWriteUserFile(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName)
942                   Записывает в bWasHandled значение true
944                 Иначе
944                   Если (FParse::Command(&Cmd, TEXT("DUMPCLOUDSTATE")))
946                     Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
948                     Вызывает DumpCloudState(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex))
950                     Записывает в bWasHandled значение true
952                   Иначе
952                     Если (FParse::Command(&Cmd, TEXT("DUMPCLOUDFILESTATE")))
954                       Объявляет — int UserIndex = FCString::Atoi(*FParse::Token(Cmd, false));
955                       Объявляет — FString FileName = FParse::Token(Cmd, false);
957                       Вызывает DumpCloudFileState(*EOSSubsystem->UserManager->GetLocalUniqueNetIdEOS(UserIndex), FileName)
959                       Записывает в bWasHandled значение true
962 Возвращает bWasHandled
```

<a id="sym-553718"></a>

## FEOSUserCloudFile::FEOSUserCloudFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 25 · function

```
FEOSUserCloudFile::FEOSUserCloudFile()
```

AST · строки 25–27

```
25 Инициализирует — : ContentSize(0), ContentIndex(0), bIsLoaded(false), bInProgress(false)
26 Пустое тело функции.
```

<a id="sym-553719"></a>

## FEOSUserCloudFile::Unload

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 29 · prototype

```
void FEOSUserCloudFile::Unload()
```

[Разбор связанной реализации](symbols-0554.md#sym-553684)

<a id="sym-553720"></a>

## FOnlineUserCloudEOS::FOnlineUserCloudEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 38 · prototype

```
FOnlineUserCloudEOS::FOnlineUserCloudEOS()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-553721"></a>

## FOnlineUserCloudEOS::~FOnlineUserCloudEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 39 · prototype

```
FOnlineUserCloudEOS::~FOnlineUserCloudEOS()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553722"></a>

## FOnlineUserCloudEOS::GetFileContents

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 42 · prototype

```
bool FOnlineUserCloudEOS::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

[Разбор связанной реализации](symbols-0554.md#sym-553685)

Комментарий исходника

```
~ IOnlineUserCloud
```

<a id="sym-553723"></a>

## FOnlineUserCloudEOS::ClearFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 43 · prototype

```
bool FOnlineUserCloudEOS::ClearFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553686)

<a id="sym-553724"></a>

## FOnlineUserCloudEOS::ClearFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 44 · prototype

```
bool FOnlineUserCloudEOS::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553687)

<a id="sym-553725"></a>

## FOnlineUserCloudEOS::EnumerateUserFiles

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 45 · prototype

```
void FOnlineUserCloudEOS::EnumerateUserFiles(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553688)

<a id="sym-553726"></a>

## FOnlineUserCloudEOS::GetUserFileList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 46 · prototype

```
void FOnlineUserCloudEOS::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

[Разбор связанной реализации](symbols-0554.md#sym-553691)

<a id="sym-553727"></a>

## FOnlineUserCloudEOS::ReadUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 47 · prototype

```
bool FOnlineUserCloudEOS::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553692)

<a id="sym-553728"></a>

## FOnlineUserCloudEOS::WriteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 48 · prototype

```
bool FOnlineUserCloudEOS::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload=false)
```

[Разбор связанной реализации](symbols-0554.md#sym-553699)

<a id="sym-553729"></a>

## FOnlineUserCloudEOS::CancelWriteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 49 · prototype

```
void FOnlineUserCloudEOS::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553706)

<a id="sym-553730"></a>

## FOnlineUserCloudEOS::DeleteUserFile

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 50 · prototype

```
bool FOnlineUserCloudEOS::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

[Разбор связанной реализации](symbols-0554.md#sym-553709)

<a id="sym-553731"></a>

## FOnlineUserCloudEOS::RequestUsageInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 51 · prototype

```
bool FOnlineUserCloudEOS::RequestUsageInfo(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553713)

<a id="sym-553732"></a>

## FOnlineUserCloudEOS::DumpCloudState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 52 · prototype

```
void FOnlineUserCloudEOS::DumpCloudState(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0554.md#sym-553714)

<a id="sym-553733"></a>

## FOnlineUserCloudEOS::DumpCloudFileState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 53 · prototype

```
void FOnlineUserCloudEOS::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553715)

<a id="sym-553734"></a>

## FOnlineUserCloudEOS::FOnlineUserCloudEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 56 · function

```
FOnlineUserCloudEOS::FOnlineUserCloudEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 56–59

```
57 Инициализирует — : EOSSubsystem(InSubsystem)
58 Пустое тело функции.
```

<a id="sym-553735"></a>

## FOnlineUserCloudEOS::HandleUserCloudExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/OnlineUserCloudEOS.h, строка 61 · prototype

```
bool FOnlineUserCloudEOS::HandleUserCloudExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0554.md#sym-553717)

<a id="sym-553736"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::FSocketSubsystemEOSUtils_OnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 10 · function

```
FSocketSubsystemEOSUtils_OnlineSubsystemEOS::FSocketSubsystemEOSUtils_OnlineSubsystemEOS(FOnlineSubsystemEOS & InSubsystemEOS)
```

AST · строки 10–13

```
11 Инициализирует — : SubsystemEOS(InSubsystemEOS)
12 Пустое тело функции.
```

<a id="sym-553737"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::~FSocketSubsystemEOSUtils_OnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 15 · function

```
FSocketSubsystemEOSUtils_OnlineSubsystemEOS::~FSocketSubsystemEOSUtils_OnlineSubsystemEOS()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-553738"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetLocalUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 20 · function

```
EOS_ProductUserId FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetLocalUserId()
```

AST · строки 20–28

```
22 Объявляет — EOS_ProductUserId Result = nullptr;
24 Вызывает check(SubsystemEOS.UserManager)
25 Записывает в Result значение SubsystemEOS.UserManager->GetLocalProductUserId(SubsystemEOS.UserManager->GetDefaultLocalUser())
27 Возвращает Result
```

<a id="sym-553739"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::IsLoggedIn

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 31 · function

```
bool FSocketSubsystemEOSUtils_OnlineSubsystemEOS::IsLoggedIn()
```

AST · строки 31–36

```
33 Вызывает check(SubsystemEOS.UserManager)
34 Объявляет — ELoginStatus::Type LoginStatus = SubsystemEOS.UserManager->GetLoginStatus(SubsystemEOS.UserManager->GetDefaultLocalUser());
35 Возвращает LoginStatus == ELoginStatus::LoggedIn
```

<a id="sym-553740"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSessionId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 38 · function

```
FString FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSessionId()
```

AST · строки 38–52

```
40 Объявляет — FString Result;
42 Объявляет — const IOnlineSessionPtr DefaultSessionInt = SubsystemEOS.GetSessionInterface();
43 Если (DefaultSessionInt.IsValid())
45   Если (const FNamedOnlineSession* const NamedSession = DefaultSessionInt->GetNamedSession(NAME_GameSession))
47     Записывает в Result значение NamedSession->GetSessionIdStr()
51 Возвращает Result
```

<a id="sym-553741"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSubsystemInstanceName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.cpp, строка 54 · function

```
FName FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSubsystemInstanceName()
```

Возвращает результат SubsystemEOS.GetInstanceName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает SubsystemEOS.GetInstanceName()
```

<a id="sym-553742"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::FSocketSubsystemEOSUtils_OnlineSubsystemEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.h, строка 12 · prototype

```
FSocketSubsystemEOSUtils_OnlineSubsystemEOS::FSocketSubsystemEOSUtils_OnlineSubsystemEOS(FOnlineSubsystemEOS & InSubsystemEOS)
```

[Разбор связанной реализации](symbols-0554.md#sym-553736)

<a id="sym-553743"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetLocalUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.h, строка 16 · prototype

```
EOS_ProductUserId FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetLocalUserId()
```

[Разбор связанной реализации](symbols-0554.md#sym-553738)

<a id="sym-553744"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSessionId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.h, строка 18 · prototype

```
FString FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSessionId()
```

[Разбор связанной реализации](symbols-0554.md#sym-553740)

<a id="sym-553745"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSubsystemInstanceName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.h, строка 19 · prototype

```
FName FSocketSubsystemEOSUtils_OnlineSubsystemEOS::GetSubsystemInstanceName()
```

[Разбор связанной реализации](symbols-0554.md#sym-553741)

<a id="sym-553746"></a>

## FSocketSubsystemEOSUtils_OnlineSubsystemEOS::IsLoggedIn

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/SocketSubsystemEOSUtils_OnlineSubsystemEOS.h, строка 20 · prototype

```
bool FSocketSubsystemEOSUtils_OnlineSubsystemEOS::IsLoggedIn()
```

[Разбор связанной реализации](symbols-0554.md#sym-553739)

<a id="sym-553747"></a>

## ToEInviteStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 45 · function

```
EInviteStatus::Type ToEInviteStatus(EOS_EFriendsStatus InStatus)
```

AST · строки 45–63

```
47 Выбор ветви — switch (InStatus)
49   Ветка EOS_EFriendsStatus::EOS_FS_InviteSent
51     Возвращает EInviteStatus::PendingOutbound
53   Ветка EOS_EFriendsStatus::EOS_FS_InviteReceived
55     Возвращает EInviteStatus::PendingInbound
57   Ветка EOS_EFriendsStatus::EOS_FS_Friends
59     Возвращает EInviteStatus::Accepted
62 Возвращает EInviteStatus::Unknown
```

<a id="sym-553748"></a>

## ToEOnlinePresenceState

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 65 · function

```
EOnlinePresenceState::Type ToEOnlinePresenceState(EOS_Presence_EStatus InStatus)
```

AST · строки 65–87

```
67 Выбор ветви — switch (InStatus)
69   Ветка EOS_Presence_EStatus::EOS_PS_Online
71     Возвращает EOnlinePresenceState::Online
73   Ветка EOS_Presence_EStatus::EOS_PS_Away
75     Возвращает EOnlinePresenceState::Away
77   Ветка EOS_Presence_EStatus::EOS_PS_ExtendedAway
79     Возвращает EOnlinePresenceState::ExtendedAway
81   Ветка EOS_Presence_EStatus::EOS_PS_DoNotDisturb
83     Возвращает EOnlinePresenceState::DoNotDisturb
86 Возвращает EOnlinePresenceState::Offline
```

<a id="sym-553749"></a>

## ToEOS_Presence_EStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 89 · function

```
EOS_Presence_EStatus ToEOS_Presence_EStatus(EOnlinePresenceState::Type InStatus)
```

AST · строки 89–111

```
91 Выбор ветви — switch (InStatus)
93   Ветка EOnlinePresenceState::Online
95     Возвращает EOS_Presence_EStatus::EOS_PS_Online
97   Ветка EOnlinePresenceState::Away
99     Возвращает EOS_Presence_EStatus::EOS_PS_Away
101   Ветка EOnlinePresenceState::ExtendedAway
103     Возвращает EOS_Presence_EStatus::EOS_PS_ExtendedAway
105   Ветка EOnlinePresenceState::DoNotDisturb
107     Возвращает EOS_Presence_EStatus::EOS_PS_DoNotDisturb
110 Возвращает EOS_Presence_EStatus::EOS_PS_Offline
```

<a id="sym-553750"></a>

## ToEOS_EExternalCredentialTypeLegacy

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 113 · function

```
EOS_EExternalCredentialType ToEOS_EExternalCredentialTypeLegacy(FName OSSName,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 113–152

```
115 Ветка препроцессора — #if PLATFORM_DESKTOP
116   Если (OSSName == STEAM_SUBSYSTEM)
118     Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
119     Если (Settings.SteamTokenType == TEXT("App"))
121       Возвращает EOS_EExternalCredentialType::EOS_ECT_STEAM_APP_TICKET
124     Возвращает EOS_EExternalCredentialType::EOS_ECT_STEAM_SESSION_TICKET
127 Если (OSSName == PS4_SUBSYSTEM || USE_PSN_ID_TOKEN)
129   Возвращает EOS_EExternalCredentialType::EOS_ECT_PSN_ID_TOKEN
131 Иначе
131   Если (USE_XBL_XSTS_TOKEN)
133     Возвращает EOS_EExternalCredentialType::EOS_ECT_XBL_XSTS_TOKEN
135   Иначе
135     Если (OSSName == NINTENDO_SUBSYSTEM)
137       Если (AccountCredentials.Type == TEXT("NintendoAccount"))
139         Возвращает EOS_EExternalCredentialType::EOS_ECT_NINTENDO_ID_TOKEN
141       Иначе
143         Возвращает EOS_EExternalCredentialType::EOS_ECT_NINTENDO_NSA_ID_TOKEN
146     Иначе
146       Если (OSSName == APPLE_SUBSYSTEM)
148         Возвращает EOS_EExternalCredentialType::EOS_ECT_APPLE_ID_TOKEN
151 Возвращает EOS_EExternalCredentialType::EOS_ECT_OPENID_ACCESS_TOKEN
```

<a id="sym-553751"></a>

## ToEOS_EExternalCredentialType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 154 · function

```
EOS_EExternalCredentialType ToEOS_EExternalCredentialType(FName OSSName)
```

AST · строки 154–194

```
156 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
158 Ветка препроцессора — #if PLATFORM_DESKTOP
159   Если (OSSName == STEAM_SUBSYSTEM)
161     Если (Settings.SteamTokenType == TEXT("App"))
163       Возвращает EOS_EExternalCredentialType::EOS_ECT_STEAM_APP_TICKET
166     Возвращает EOS_EExternalCredentialType::EOS_ECT_STEAM_SESSION_TICKET
169 Если (OSSName == PS4_SUBSYSTEM || OSSName == PS5_SUBSYSTEM)
171   Возвращает EOS_EExternalCredentialType::EOS_ECT_PSN_ID_TOKEN
173 Иначе
173   Если (OSSName == GDK_SUBSYSTEM)
175     Возвращает EOS_EExternalCredentialType::EOS_ECT_XBL_XSTS_TOKEN
177   Иначе
177     Если (OSSName == NINTENDO_SUBSYSTEM)
179       Если (Settings.NintendoTokenType == TEXT("NintendoAccount"))
181         Возвращает EOS_EExternalCredentialType::EOS_ECT_NINTENDO_ID_TOKEN
183       Иначе
185         Возвращает EOS_EExternalCredentialType::EOS_ECT_NINTENDO_NSA_ID_TOKEN
188     Иначе
188       Если (OSSName == APPLE_SUBSYSTEM)
190         Возвращает EOS_EExternalCredentialType::EOS_ECT_APPLE_ID_TOKEN
193 Возвращает EOS_EExternalCredentialType::EOS_ECT_OPENID_ACCESS_TOKEN
```

<a id="sym-553752"></a>

## ToEOS_ELoginCredentialType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 196 · function

```
bool ToEOS_ELoginCredentialType(const FString & InTypeStr,EOS_ELoginCredentialType & OutType)
```

AST · строки 196–236

```
198 Если (InTypeStr == TEXT("exchangecode"))
201   Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_ExchangeCode
203 Иначе
203   Если (InTypeStr == TEXT("developer"))
206     Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_Developer
208   Иначе
208     Если (InTypeStr == TEXT("password"))
211       Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_Password
213     Иначе
213       Если (InTypeStr == TEXT("accountportal"))
216         Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_AccountPortal
218       Иначе
218         Если (InTypeStr == TEXT("persistentauth"))
221           Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_PersistentAuth
223         Иначе
223           Если (InTypeStr == TEXT("externalauth"))
226             Записывает в OutType значение EOS_ELoginCredentialType::EOS_LCT_ExternalAuth
228           Иначе
230             Вызывает UE_LOG_ONLINE(Warning, TEXT("Incorrect auth parameters (Type=%s)"), *InTypeStr)
232             Возвращает false
235 Возвращает true
```

<a id="sym-553753"></a>

## GetPlatformOSS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 238 · function

```
IOnlineSubsystem * GetPlatformOSS()
```

AST · строки 238–248

```
240 Объявляет — IOnlineSubsystem* PlatformOSS = IOnlineSubsystem::GetByPlatform();
241 Если (!PlatformOSS && PLATFORM_DESKTOP)
245   Записывает в PlatformOSS значение IOnlineSubsystem::Get(STEAM_SUBSYSTEM)
247 Возвращает PlatformOSS
```

<a id="sym-553754"></a>

## __anon2870e03a0111::GetAuthScopeFlags

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 252 · function

```
EOS_EAuthScopeFlags __anon2870e03a0111::GetAuthScopeFlags()
```

AST · строки 252–267

```
254 Объявляет — const FEOSSettings& Settings = UEOSSettings::GetSettings();
256 Объявляет — EOS_EAuthScopeFlags ScopeFlags = EOS_EAuthScopeFlags::EOS_AS_NoFlags;
257 Перебор — for (const FString& FlagsStr : Settings.AuthScopeFlags)
259   Объявляет — EOS_EAuthScopeFlags Flags;
260   Если (LexFromString(Flags, FlagsStr))
262     Обновляет ScopeFlags операцией |= с Flags
266 Возвращает ScopeFlags
```

<a id="sym-553755"></a>

## FUserManagerEOS::FUserManagerEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 276 · function

```
FUserManagerEOS::FUserManagerEOS(FOnlineSubsystemEOS * InSubsystem)
```

AST · строки 276–293

```
277 Инициализирует — : TSharedFromThis<FUserManagerEOS, ESPMode::ThreadSafe>() , EOSSubsystem(InSubsystem) , DefaultLocalUser(INVALID_LOCAL_USER) , AuthLoginStatusChangedNotificationId(0) , AuthLoginStatusChangedNotificationCallback(nullptr) , ConnectLoginStatusChangedNotificationId(0) , ConnectLoginStatusChangedNotificationCallback(nullptr) , ConnectLoginExpiredNotificationId(0) , ConnectLoginExpiredNotificationCallback(nullptr) , FriendsNotificationId(0) , FriendsNotificationCallback(nullptr) , PresenceNotificationId(0) , PresenceNotificationCallback(nullptr) , DisplaySettingsUpdatedId(0) , DisplaySettingsUpdatedCallback(nullptr)
292 Пустое тело функции.
```

<a id="sym-553756"></a>

## FUserManagerEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 302 · function

```
void FUserManagerEOS::Init()
```

AST · строки 302–389

```
305 Если (!IsRunningDedicatedServer())
307   Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
309   Если (Settings.bUseEAS)
311     Объявляет — FAuthLoginStatusChangedCallback* AuthLoginStatusCallbackObj = new FAuthLoginStatusChangedCallback(AsWeak());
312     Записывает в AuthLoginStatusChangedNotificationCallback значение AuthLoginStatusCallbackObj
313     Записывает в AuthLoginStatusCallbackObj->CallbackLambda значение [this](const EOS_Auth_LoginStatusChangedCallbackInfo* Data) { AuthLoginStatusChanged(Data); }
318     Объявляет — EOS_Auth_AddNotifyLoginStatusChangedOptions AuthLoginStatusOptions = { };
319     Записывает в AuthLoginStatusOptions.ApiVersion значение 1
320     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_ADDNOTIFYLOGINSTATUSCHANGED_API_LATEST, 1)
321     Записывает в AuthLoginStatusChangedNotificationId значение EOS_Auth_AddNotifyLoginStatusChanged(EOSSubsystem->AuthHandle, &AuthLoginStatusOptions, AuthLoginStatusCallbackObj, AuthLoginStatusCallbackObj->GetCallbackPtr())
323     Объявляет — FFriendsStatusUpdateCallback* FriendsStatusCallbackObj = new FFriendsStatusUpdateCallback(AsWeak());
324     Записывает в FriendsNotificationCallback значение FriendsStatusCallbackObj
325     Записывает в FriendsStatusCallbackObj->CallbackLambda значение [this](const EOS_Friends_OnFriendsUpdateInfo* Data) { FriendStatusChanged(Data); }
330     Объявляет — EOS_Friends_AddNotifyFriendsUpdateOptions FriendsStatusOptions = { };
331     Записывает в FriendsStatusOptions.ApiVersion значение 1
332     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_ADDNOTIFYFRIENDSUPDATE_API_LATEST, 1)
333     Записывает в FriendsNotificationId значение EOS_Friends_AddNotifyFriendsUpdate(EOSSubsystem->FriendsHandle, &FriendsStatusOptions, FriendsStatusCallbackObj, FriendsStatusCallbackObj->GetCallbackPtr())
335     Объявляет — FPresenceChangedCallback* PresenceChangedCallbackObj = new FPresenceChangedCallback(AsWeak());
336     Записывает в PresenceNotificationCallback значение PresenceChangedCallbackObj
337     Записывает в PresenceChangedCallbackObj->CallbackLambda значение [this](const EOS_Presence_PresenceChangedCallbackInfo* Data) { PresenceChanged(Data); }
342     Объявляет — EOS_Presence_AddNotifyOnPresenceChangedOptions PresenceChangedOptions = { };
343     Записывает в PresenceChangedOptions.ApiVersion значение 1
344     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_ADDNOTIFYONPRESENCECHANGED_API_LATEST, 1)
345     Записывает в PresenceNotificationId значение EOS_Presence_AddNotifyOnPresenceChanged(EOSSubsystem->PresenceHandle, &PresenceChangedOptions, PresenceChangedCallbackObj, PresenceChangedCallbackObj->GetCallbackPtr())
347     Объявляет — FOnDisplaySettingsUpdatedCallback* DisplaySettingsUpdatedCallbackObj = new FOnDisplaySettingsUpdatedCallback(AsWeak());
348     Записывает в DisplaySettingsUpdatedCallback значение DisplaySettingsUpdatedCallbackObj
349     Записывает в DisplaySettingsUpdatedCallbackObj->CallbackLambda значение [this](const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo* Data) { const bool bIsExclusiveInput = (bool)Data->bIsExclusiveInput; if (bIsExclusiveInput != bLastReportedExclusiveInput) { bLastReportedExclusiveInput = bIsExclusiveInput; TriggerOnExternalUIChangeDelegates(bIsExclusiveInput); } }
359     Объявляет — EOS_UI_AddNotifyDisplaySettingsUpdatedOptions DisplaySettingsUpdatedOptions = {};
360     Записывает в DisplaySettingsUpdatedOptions.ApiVersion значение 1
361     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_ADDNOTIFYDISPLAYSETTINGSUPDATED_API_LATEST, 1)
362     Записывает в DisplaySettingsUpdatedId значение EOS_UI_AddNotifyDisplaySettingsUpdated(EOSSubsystem->UIHandle, &DisplaySettingsUpdatedOptions, DisplaySettingsUpdatedCallbackObj, DisplaySettingsUpdatedCallbackObj->GetCallbackPtr())
365   Объявляет — FConnectLoginStatusChangedCallback* ConnectLoginStatusCallbackObj = new FConnectLoginStatusChangedCallback(AsWeak());
366   Записывает в ConnectLoginStatusChangedNotificationCallback значение ConnectLoginStatusCallbackObj
367   Записывает в ConnectLoginStatusCallbackObj->CallbackLambda значение [this](const EOS_Connect_LoginStatusChangedCallbackInfo* Data) { ConnectLoginStatusChanged(Data); }
372   Объявляет — EOS_Connect_AddNotifyLoginStatusChangedOptions ConnectLoginStatusOptions = { };
373   Записывает в ConnectLoginStatusOptions.ApiVersion значение 1
374   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_ADDNOTIFYLOGINSTATUSCHANGED_API_LATEST, 1)
375   Записывает в ConnectLoginStatusChangedNotificationId значение EOS_Connect_AddNotifyLoginStatusChanged(EOSSubsystem->ConnectHandle, &ConnectLoginStatusOptions, ConnectLoginStatusCallbackObj, ConnectLoginStatusCallbackObj->GetCallbackPtr())
377   Объявляет — FRefreshAuthCallback* CallbackObj = new FRefreshConnectCallback(AsWeak());
378   Записывает в ConnectLoginExpiredNotificationCallback значение CallbackObj
379   Записывает в CallbackObj->CallbackLambda значение [this](const EOS_Connect_AuthExpirationCallbackInfo* Data) { AutoRefreshConnectLogin(Data); }
384   Объявляет — EOS_Connect_AddNotifyAuthExpirationOptions Options = { };
385   Записывает в Options.ApiVersion значение 1
386   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_ADDNOTIFYAUTHEXPIRATION_API_LATEST, 1)
387   Записывает в ConnectLoginExpiredNotificationId значение EOS_Connect_AddNotifyAuthExpiration(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553757"></a>

## FUserManagerEOS::Init::__anon2870e03a0202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 314 · function

```
FUserManagerEOS::Init::__anon2870e03a0202(const EOS_Auth_LoginStatusChangedCallbackInfo* Data)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [this]
315 Вызывает AuthLoginStatusChanged(Data)
```

<a id="sym-553758"></a>

## FUserManagerEOS::Init::__anon2870e03a0302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 326 · function

```
FUserManagerEOS::Init::__anon2870e03a0302(const EOS_Friends_OnFriendsUpdateInfo* Data)
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — [this]
327 Вызывает FriendStatusChanged(Data)
```

<a id="sym-553759"></a>

## FUserManagerEOS::Init::__anon2870e03a0402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 338 · function

```
FUserManagerEOS::Init::__anon2870e03a0402(const EOS_Presence_PresenceChangedCallbackInfo* Data)
```

Лямбда AST · строки 338–340

```
337 Захват лямбды — [this]
339 Вызывает PresenceChanged(Data)
```

<a id="sym-553760"></a>

## FUserManagerEOS::Init::__anon2870e03a0502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 350 · function

```
FUserManagerEOS::Init::__anon2870e03a0502(const EOS_UI_OnDisplaySettingsUpdatedCallbackInfo* Data)
```

Лямбда AST · строки 350–357

```
349 Захват лямбды — [this]
351 Объявляет — const bool bIsExclusiveInput = (bool)Data->bIsExclusiveInput;
352 Если (bIsExclusiveInput != bLastReportedExclusiveInput)
354   Записывает в bLastReportedExclusiveInput значение bIsExclusiveInput
355   Вызывает TriggerOnExternalUIChangeDelegates(bIsExclusiveInput)
```

<a id="sym-553761"></a>

## FUserManagerEOS::Init::__anon2870e03a0602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 368 · function

```
FUserManagerEOS::Init::__anon2870e03a0602(const EOS_Connect_LoginStatusChangedCallbackInfo* Data)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — [this]
369 Вызывает ConnectLoginStatusChanged(Data)
```

<a id="sym-553762"></a>

## FUserManagerEOS::Init::__anon2870e03a0702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 380 · function

```
FUserManagerEOS::Init::__anon2870e03a0702(const EOS_Connect_AuthExpirationCallbackInfo* Data)
```

Лямбда AST · строки 380–382

```
379 Захват лямбды — [this]
381 Вызывает AutoRefreshConnectLogin(Data)
```

<a id="sym-553763"></a>

## FUserManagerEOS::Shutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 391 · function

```
void FUserManagerEOS::Shutdown()
```

AST · строки 391–449

```
393 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
395 Если (Settings.bUseEAS)
397   Если (AuthLoginStatusChangedNotificationId > 0)
399     Вызывает EOS_Auth_RemoveNotifyLoginStatusChanged(EOSSubsystem->AuthHandle, AuthLoginStatusChangedNotificationId)
401   Операция — delete AuthLoginStatusChangedNotificationCallback
402   Записывает в AuthLoginStatusChangedNotificationCallback значение nullptr
403   Записывает в AuthLoginStatusChangedNotificationId значение 0
405   Если (DisplaySettingsUpdatedId > 0)
408     Вызывает EOS_UI_RemoveNotifyDisplaySettingsUpdated(EOSSubsystem->UIHandle, DisplaySettingsUpdatedId)
410   Операция — delete DisplaySettingsUpdatedCallback
411   Записывает в DisplaySettingsUpdatedCallback значение nullptr
412   Записывает в DisplaySettingsUpdatedId значение 0
414   Если (FriendsNotificationId > 0)
416     Вызывает EOS_Friends_RemoveNotifyFriendsUpdate(EOSSubsystem->FriendsHandle, FriendsNotificationId)
418   Операция — delete FriendsNotificationCallback
419   Записывает в FriendsNotificationCallback значение nullptr
420   Записывает в FriendsNotificationId значение 0
422   Если (PresenceNotificationId > 0)
424     Вызывает EOS_Presence_RemoveNotifyOnPresenceChanged(EOSSubsystem->PresenceHandle, PresenceNotificationId)
427   Операция — delete PresenceNotificationCallback
428   Записывает в PresenceNotificationCallback значение nullptr
429   Записывает в PresenceNotificationId значение 0
432 Если (ConnectLoginStatusChangedNotificationId > 0)
434   Вызывает EOS_Connect_RemoveNotifyLoginStatusChanged(EOSSubsystem->ConnectHandle, ConnectLoginStatusChangedNotificationId)
437 Операция — delete ConnectLoginStatusChangedNotificationCallback
438 Записывает в ConnectLoginStatusChangedNotificationCallback значение nullptr
439 Записывает в ConnectLoginStatusChangedNotificationId значение 0
441 Если (ConnectLoginExpiredNotificationId > 0)
443   Вызывает EOS_Connect_RemoveNotifyAuthExpiration(EOSSubsystem->ConnectHandle, ConnectLoginExpiredNotificationId)
446 Операция — delete ConnectLoginExpiredNotificationCallback
447 Записывает в ConnectLoginExpiredNotificationCallback значение nullptr
448 Записывает в ConnectLoginExpiredNotificationId значение 0
```

<a id="sym-553764"></a>

## FUserManagerEOS::~FUserManagerEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 451 · function

```
FUserManagerEOS::~FUserManagerEOS()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает Shutdown()
```

<a id="sym-553765"></a>

## FUserManagerEOS::AuthLoginStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 458 · function

```
void FUserManagerEOS::AuthLoginStatusChanged(const EOS_Auth_LoginStatusChangedCallbackInfo * Data)
```

AST · строки 458–494

```
460 Объявляет — const int32 LocalUserNum = GetLocalUserNumFromEpicAccountId(Data->LocalUserId);
461 Объявляет — FString EpicAccountIdStr = LexToString(Data->LocalUserId);
462 Объявляет — FString RedactedEpicAccountIdStr = EpicAccountIdStr.Left(3) + TEXT("...") + EpicAccountIdStr.Right(3);
465 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] LocalUserNum=[%d] EpicAccountId=[%s] PreviousStatus=[%s] CurrentStatus=[%s]"), __FUNCTION__, LocalUserNum, *RedactedEpicAccountIdStr, LexToString(Data->PrevStatus), LexToString(Data->CurrentStatus))
467 Если (IsLocalUserValid(LocalUserNum) && Data->CurrentStatus == EOS_ELoginStatus::EOS_LS_NotLoggedIn && Data->PrevStatus == EOS_ELoginStatus::EOS_LS_LoggedIn)
469   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
470   Объявляет — const FUniqueNetIdEOSPtr& UserNetId = LocalUser.UniqueNetId;
474   Объявляет — EOS_ELoginStatus ConnectLoginStatus = EOS_Connect_GetLoginStatus(EOSSubsystem->ConnectHandle, UserNetId->GetProductUserId());
475   Если (ConnectLoginStatus == EOS_ELoginStatus::EOS_LS_LoggedIn && !LocalUser.bIsLoggingOut)
477     Вызывает UE_LOG_ONLINE(Log, TEXT("[%hs] LocalUserNum=[%d] Logged out of EAS, but still logged in Game Service - Logging out of Game Service"), __FUNCTION__, LocalUserNum)
479     Объявляет — FConnectLogoutCallback* CallbackObj = new FConnectLogoutCallback(AsWeak());
480     Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, this](const EOS_Connect_LogoutCallbackInfo* Data) { const bool bWasConnectLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; UE_CLOG_ONLINE(!bWasConnectLogoutSuccessful, Warning, TEXT("EOS_Connect_Logout Result=[%s]"), *LexToString(Data->ResultCode)); }
487     Объявляет — EOS_Connect_LogoutOptions LogoutOptions = { };
488     Записывает в LogoutOptions.ApiVersion значение 1
489     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGOUT_API_LATEST, 1)
490     Записывает в LogoutOptions.LocalUserId значение UserNetId->GetProductUserId()
491     Вызывает EOS_Connect_Logout(EOSSubsystem->ConnectHandle, &LogoutOptions, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553766"></a>

## FUserManagerEOS::AuthLoginStatusChanged::__anon2870e03a0802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 481 · function

```
FUserManagerEOS::AuthLoginStatusChanged::__anon2870e03a0802(const EOS_Connect_LogoutCallbackInfo* Data)
```

Лямбда AST · строки 481–485

```
480 Захват лямбды — [LocalUserNum, this]
482 Объявляет — const bool bWasConnectLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
484 Вызывает UE_CLOG_ONLINE(!bWasConnectLogoutSuccessful, Warning, TEXT("EOS_Connect_Logout Result=[%s]"), *LexToString(Data->ResultCode))
```

<a id="sym-553767"></a>

## FUserManagerEOS::ConnectLoginStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 496 · function

```
void FUserManagerEOS::ConnectLoginStatusChanged(const EOS_Connect_LoginStatusChangedCallbackInfo * Data)
```

AST · строки 496–552

```
498 Объявляет — const int32 LocalUserNum = GetLocalUserNumFromProductUserId(Data->LocalUserId);
500 Объявляет — FString ProductUserIdStr = LexToString(Data->LocalUserId);
501 Объявляет — FString RedactedProductUserIdStr = ProductUserIdStr.Left(3) + TEXT("...") + ProductUserIdStr.Right(3);
504 Вызывает UE_LOG_ONLINE(Verbose, TEXT("[%hs] LocalUserNum=[%d] ProductUserId=[%s] PreviousStatus=[%s] CurrentStatus=[%s]"), __FUNCTION__, LocalUserNum, *RedactedProductUserIdStr, LexToString(Data->PreviousStatus), LexToString(Data->CurrentStatus))
506 Если (IsLocalUserValid(LocalUserNum) && Data->CurrentStatus == EOS_ELoginStatus::EOS_LS_NotLoggedIn && Data->PreviousStatus == EOS_ELoginStatus::EOS_LS_LoggedIn)
508   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
509   Объявляет — const FUniqueNetIdEOSPtr& UserNetId = LocalUser.UniqueNetId;
511   Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
513   Если (Settings.bUseEAS)
516     Объявляет — EOS_ELoginStatus AuthLoginStatus = EOS_Auth_GetLoginStatus(EOSSubsystem->AuthHandle, UserNetId->GetEpicAccountId());
517     Если (AuthLoginStatus == EOS_ELoginStatus::EOS_LS_LoggedIn && !LocalUser.bIsLoggingOut)
519       Если (CVarEOSConnectLogoutCascadesToEAS.GetValueOnAnyThread())
521         Вызывает UE_LOG_ONLINE(Log, TEXT("[%hs] LocalUserNum: %d Logged out of Game Services, but still logged in EAS - Logging out of EAS"), __FUNCTION__, LocalUserNum)
523         Объявляет — FAuthLogoutCallback* CallbackObj = new FAuthLogoutCallback(AsWeak());
524         Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, this](const EOS_Auth_LogoutCallbackInfo* Data) { const bool bWasAuthLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; UE_CLOG_ONLINE(!bWasAuthLogoutSuccessful, Warning, TEXT("EOS_Auth_Logout Result=[%s]"), *LexToString(Data->ResultCode)); }
531         Объявляет — EOS_Auth_LogoutOptions LogoutOptions = { };
532         Записывает в LogoutOptions.ApiVersion значение 1
533         Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_LOGOUT_API_LATEST, 1)
534         Записывает в LogoutOptions.LocalUserId значение UserNetId->GetEpicAccountId()
536         Вызывает EOS_Auth_Logout(EOSSubsystem->AuthHandle, &LogoutOptions, CallbackObj, CallbackObj->GetCallbackPtr())
538       Иначе
542         Вызывает UE_LOG_ONLINE(Log, TEXT("[%hs] LocalUserNum: %d Logged out of Game Services, but still logged in EAS - full logout suppressed by EOS.ConnectLogoutCascadesToEAS=false"), __FUNCTION__, LocalUserNum)
543         Завершает вызов без значения
547   Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::LoggedIn, ELoginStatus::NotLoggedIn, *UserNetId)
550   Вызывает RemoveLocalUser(LocalUserNum)
```

<a id="sym-553768"></a>

## FUserManagerEOS::ConnectLoginStatusChanged::__anon2870e03a0902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 525 · function

```
FUserManagerEOS::ConnectLoginStatusChanged::__anon2870e03a0902(const EOS_Auth_LogoutCallbackInfo* Data)
```

Лямбда AST · строки 525–529

```
524 Захват лямбды — [LocalUserNum, this]
526 Объявляет — const bool bWasAuthLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
528 Вызывает UE_CLOG_ONLINE(!bWasAuthLogoutSuccessful, Warning, TEXT("EOS_Auth_Logout Result=[%s]"), *LexToString(Data->ResultCode))
```

<a id="sym-553769"></a>

## FUserManagerEOS::GetPlatformAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 554 · function

```
void FUserManagerEOS::GetPlatformAuthToken(int32 LocalUserNum,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

AST · строки 554–621

```
556 Объявляет — IOnlineSubsystem* PlatformOSS = GetPlatformOSS();
557 Если (PlatformOSS == nullptr)
559   Вызывает UE_LOG_ONLINE(Error, TEXT("[%hs] for user %d failed due to no platform OSS"), __FUNCTION__, LocalUserNum)
560   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
561   Завершает вызов без значения
564 Если (PlatformOSS->GetSubsystemName() == EOS_SUBSYSTEM)
566   Вызывает UE_LOG_ONLINE(Error, TEXT("[%hs] EOS is the platform OSS, call GetLinkedAccountAuthToken instead"), __FUNCTION__)
567   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
568   Завершает вызов без значения
571 Объявляет — IOnlineIdentityPtr PlatformIdentity = PlatformOSS->GetIdentityInterface();
572 Если (!PlatformIdentity.IsValid())
574   Вызывает UE_LOG_ONLINE(Error, TEXT("[%hs] for user %d failed due to no platform OSS identity interface"), __FUNCTION__, LocalUserNum)
575   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
576   Завершает вызов без значения
579 Если (PlatformIdentity->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
581   Объявляет — FString TokenType;
582   Если (PlatformOSS->GetSubsystemName() == STEAM_SUBSYSTEM)
584     Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
585     Записывает в TokenType значение Settings.SteamTokenType
589   Вызывает PlatformIdentity->GetLinkedAccountAuthToken(LocalUserNum, TokenType, Delegate)
591 Иначе
595   Объявляет — TSharedRef<FDelegateHandle> DelegateHandleRef = MakeShared<FDelegateHandle>();
596   Записывает в *DelegateHandleRef значение PlatformIdentity->AddOnLoginCompleteDelegate_Handle(LocalUserNum, FOnLoginCompleteDelegate::CreateLambda([PlatformOSS, PlatformIdentity, Delegate, DelegateHandleRef](int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error) { if (bWasSuccessful) { FString TokenType; if (PlatformOSS->GetSubsystemName() == STEAM_SUBSYSTEM) { FEOSSettings Settings = UEOSSettings::GetSettings(); TokenType = Settings.SteamTokenType; } // Request the auth token from the platform PlatformIdentity->GetLinkedAccountAuthToken(LocalUserNum, TokenType, Delegate); } else { UE_LOG_ONLINE(Warning, TEXT("[%hs] for user %d failed a login attempt in the platform OSS identity interface"), __FUNCTION__, LocalUserNum); Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken()); } PlatformIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandleRef); }))
619   Вызывает PlatformIdentity->AutoLogin(LocalUserNum)
```

<a id="sym-553770"></a>

## FUserManagerEOS::GetPlatformAuthToken::__anon2870e03a0a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 597 · function

```
FUserManagerEOS::GetPlatformAuthToken::__anon2870e03a0a02(int32 LocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error)
```

Лямбда AST · строки 597–617

```
596 Захват лямбды — [PlatformOSS, PlatformIdentity, Delegate, DelegateHandleRef]
598 Если (bWasSuccessful)
600   Объявляет — FString TokenType;
601   Если (PlatformOSS->GetSubsystemName() == STEAM_SUBSYSTEM)
603     Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
604     Записывает в TokenType значение Settings.SteamTokenType
608   Вызывает PlatformIdentity->GetLinkedAccountAuthToken(LocalUserNum, TokenType, Delegate)
610 Иначе
612   Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] for user %d failed a login attempt in the platform OSS identity interface"), __FUNCTION__, LocalUserNum)
613   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FExternalAuthToken())
616 Вызывает PlatformIdentity->ClearOnLoginCompleteDelegate_Handle(LocalUserNum, *DelegateHandleRef)
```

<a id="sym-553771"></a>

## FUserManagerEOS::GetPlatformDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 623 · function

```
FString FUserManagerEOS::GetPlatformDisplayName(int32 LocalUserNum) const
```

AST · строки 623–643

```
625 Объявляет — FString Result;
627 Объявляет — IOnlineSubsystem* PlatformOSS = GetPlatformOSS();
628 Если (PlatformOSS == nullptr)
630   Вызывает UE_LOG_ONLINE(Warning, TEXT("GetPlatformDisplayName(%d) failed due to no platform OSS"), LocalUserNum)
631   Возвращает Result
633 Объявляет — IOnlineIdentityPtr PlatformIdentity = PlatformOSS->GetIdentityInterface();
634 Если (!PlatformIdentity.IsValid())
636   Вызывает UE_LOG_ONLINE(Warning, TEXT("GetPlatformDisplayName(%d) failed due to no platform OSS identity interface"), LocalUserNum)
637   Возвращает Result
640 Записывает в Result значение PlatformIdentity->GetPlayerNickname(LocalUserNum)
642 Возвращает Result
```

<a id="sym-553772"></a>

## FUserManagerEOS::Login

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 649 · function

```
bool FUserManagerEOS::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

AST · строки 649–686

```
651 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
653 Если (!Settings.bUseEAS && !Settings.bUseEOSConnect)
655   Вызывает UE_LOG_ONLINE(Warning, TEXT("Neither EAS or EOS are configured to be used. Failed to login in user (%d)"), LocalUserNum)
656   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Not configured")))
657   Возвращает true
660 Объявляет — FLocalUserEOS& LocalUser = AddLocalUser(LocalUserNum);
663 Если (!Settings.bUseEAS && Settings.bUseEOSConnect)
665   Если (!AccountCredentials.Token.IsEmpty())
668     Записывает в LocalUser.UserProvidedConnectAuthToken значение AccountCredentials.Token
671   Вызывает CallEOSConnectLogin(LocalUserNum, AccountCredentials)
672   Возвращает true
676 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
678   Вызывает UE_LOG_ONLINE(Warning, TEXT("User (%d) already logged in."), LocalUserNum)
679   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Already logged in")))
680   Возвращает true
684 Вызывает CallEOSAuthLogin(LocalUserNum, AccountCredentials, false)
685 Возвращает true
```

<a id="sym-553773"></a>

## FUserManagerEOS::GetEOSAuthTokenFilename

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 701 · function

```
FString FUserManagerEOS::GetEOSAuthTokenFilename()
```

AST · строки 701–704

```
703 Возвращает EOSSubsystem->ProductId + TEXT("_") + EOS_EPIC_AUTH_TOKEN_FILENAME_SUFFIX
```

<a id="sym-553774"></a>

## FUserManagerEOS::LoginViaPersistentAuth

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 706 · function

```
void FUserManagerEOS::LoginViaPersistentAuth(int32 LocalUserNum)
```

AST с фрагментами · строки 706–764

```
708 Объявляет — FPlatformEOSHelpersPtr EOSHelpers = EOSSubsystem->GetEOSHelpers();
710 Ветка препроцессора — #if EOS_AUTH_TOKEN_SAVEGAME_STORAGE
711   Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
713   Объявляет — FString SavedEOSAuthTokenFilename = GetEOSAuthTokenFilename();
715   Если (SaveGameSystem->DoesSaveGameExist(*SavedEOSAuthTokenFilename, LocalUserNum))
717     Объявляет — TArray<uint8> SavedEOSAuthTokenData;
719     Если (SaveGameSystem->LoadGame(false, *SavedEOSAuthTokenFilename, LocalUserNum, SavedEOSAuthTokenData))
721       Объявляет — const FString SavedEOSAuthTokenStr = BytesToString(SavedEOSAuthTokenData.GetData(), SavedEOSAuthTokenData.Num());
723       Объявляет — FSavedEOSAuthToken SavedEOSAuthToken;
724       Вызывает SavedEOSAuthToken.FromJson(SavedEOSAuthTokenStr)
726       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Loaded Saved EOS Auth Token from File [%s]. Contents: [%s]"), *SavedEOSAuthTokenFilename, UE_BUILD_SHIPPING ? TEXT("<redacted>") : *SavedEOSAuthTokenStr)
729       Если (SavedEOSAuthToken.ExpirationDate > FDateTime::Now())
732         Операция — #endif
734         Объявляет — FOnlineAccountCredentials Credentials;
735         Записывает в Credentials.Type значение TEXT("persistentauth")
736         Ветка препроцессора — #if EOS_AUTH_TOKEN_SAVEGAME_STORAGE
737           Записывает в Credentials.Token значение SavedEOSAuthToken.Token
739         Вызывает CallEOSAuthLogin(LocalUserNum, Credentials, true)
740         Завершает вызов без значения
742         Ветка препроцессора — #if EOS_AUTH_TOKEN_SAVEGAME_STORAGE
744       Иначе
747         Если (!SaveGameSystem->DeleteGame(false, *SavedEOSAuthTokenFilename, LocalUserNum))
749           Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to delete Saved EOS Auth Token [%s] for LocalUserNum [%d]"), *SavedEOSAuthTokenFilename, LocalUserNum)
753     Иначе
755       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to load Saved EOS Auth Token [%s] for LocalUserNum [%d]"), *SavedEOSAuthTokenFilename, LocalUserNum)
760   Объявляет — FOnlineAccountCredentials Credentials;
761   Записывает в Credentials.Type значение TEXT("accountportal")
762   Вызывает CallEOSAuthLogin(LocalUserNum, Credentials, true)
```

<a id="sym-553775"></a>

## ToHexString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 769 · function

```
FString ToHexString(const TArray<uint8> & InToken)
```

AST · строки 769–776

```
771 Объявляет — char TokenAnsi[EOS_MAX_TOKEN_SIZE];
772 Объявляет — uint32_t InOutBufferLength = EOS_MAX_TOKEN_SIZE;
773 Вызывает EOS_ByteArray_ToString(InToken.GetData(), InToken.Num(), TokenAnsi, &InOutBufferLength)
775 Возвращает FString(TokenAnsi)
```

<a id="sym-553776"></a>

## FUserManagerEOS::LoginViaExternalAuth

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 778 · function

```
void FUserManagerEOS::LoginViaExternalAuth(int32 LocalUserNum)
```

AST · строки 778–815

```
780 Вызывает GetPlatformAuthToken(LocalUserNum, FOnGetLinkedAccountAuthTokenCompleteDelegate::CreateLambda([this, WeakThis = AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken) mutable { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { if (!bWasSuccessful || !AuthToken.IsValid()) { UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d) due to an empty platform auth token"), LocalUserNum); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Missing platform auth token"))); return; } FOnlineAccountCredentials AccountCredentials; AccountCredentials.Type = FString(TEXT("externalauth:")) + LexToString(ToEOS_EExternalCredentialType(GetPlatformOSS()->GetSubsystemName())); if (AuthToken.HasTokenData()) { AccountCredentials.Token = ToHexString(AuthToken.TokenData); } else if (AuthToken.HasTokenString()) { AccountCredentials.Token = AuthToken.TokenString; } else { UE_LOG_ONLINE(Error, TEXT("FAuthCredentials object cannot be constructed with invalid FExternalAuthToken parameter")); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Invalid platform auth token"))); return; } CallEOSAuthLogin(LocalUserNum, AccountCredentials, true); } }))
```

<a id="sym-553777"></a>

## FUserManagerEOS::LoginViaExternalAuth::__anon2870e03a0b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 782 · function

```
FUserManagerEOS::LoginViaExternalAuth::__anon2870e03a0b02(int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken)
```

Лямбда AST · строки 782–814

```
781 Захват лямбды — [this, WeakThis = AsWeak()]
783 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
785   Если (!bWasSuccessful || !AuthToken.IsValid())
787     Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d) due to an empty platform auth token"), LocalUserNum)
788     Вызывает RemoveLocalUser(LocalUserNum)
789     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Missing platform auth token")))
790     Завершает вызов без значения
793   Объявляет — FOnlineAccountCredentials AccountCredentials;
794   Записывает в AccountCredentials.Type значение FString(TEXT("externalauth:")) + LexToString(ToEOS_EExternalCredentialType(GetPlatformOSS()->GetSubsystemName()))
796   Если (AuthToken.HasTokenData())
798     Записывает в AccountCredentials.Token значение ToHexString(AuthToken.TokenData)
800   Иначе
800     Если (AuthToken.HasTokenString())
802       Записывает в AccountCredentials.Token значение AuthToken.TokenString
804     Иначе
806       Вызывает UE_LOG_ONLINE(Error, TEXT("FAuthCredentials object cannot be constructed with invalid FExternalAuthToken parameter"))
807       Вызывает RemoveLocalUser(LocalUserNum)
808       Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Invalid platform auth token")))
809       Завершает вызов без значения
812   Вызывает CallEOSAuthLogin(LocalUserNum, AccountCredentials, true)
```

<a id="sym-553778"></a>

## FUserManagerEOS::IsLocalUserValid

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 817 · function

```
bool FUserManagerEOS::IsLocalUserValid(int32 LocalUserNum) const
```

Возвращает результат LocalUsers.IsValidIndex с аргументами LocalUserNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает LocalUsers.IsValidIndex(LocalUserNum)
```

<a id="sym-553779"></a>

## FUserManagerEOS::GetLocalUserChecked

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 822 · function

```
FLocalUserEOS & FUserManagerEOS::GetLocalUserChecked(int32 LocalUserNum)
```

Границы Ctags · строки 822–826

```
824 Вызывает check(IsLocalUserValid(LocalUserNum))
825 Возвращает LocalUsers[LocalUserNum]
```

<a id="sym-553780"></a>

## FUserManagerEOS::CallEOSAuthLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 828 · function

```
void FUserManagerEOS::CallEOSAuthLogin(int32 LocalUserNum,const FOnlineAccountCredentials & Credentials,bool bIsAutoLogin)
```

AST · строки 828–893

```
831 Объявляет — EOS_Auth_Credentials EOSCredentials = {};
833 Объявляет — TArray<FString> CredentialsTypeStrParams;
834 Вызывает Credentials.Type.ParseIntoArray(CredentialsTypeStrParams, TEXT(":"))
835 Объявляет — FString CredentialsType = !CredentialsTypeStrParams.IsEmpty() ? CredentialsTypeStrParams[0] : FString();
837 Если (!ToEOS_ELoginCredentialType(CredentialsType, EOSCredentials.Type))
839   Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d) due to missing auth parameters"), LocalUserNum)
840   Вызывает RemoveLocalUser(LocalUserNum)
841   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Missing auth parameters")))
842   Завершает вызов без значения
845 Записывает в EOSCredentials.ApiVersion значение 4
846 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_CREDENTIALS_API_LATEST, 4)
848 Объявляет — auto IdConverter = StringCast<UTF8CHAR>(*Credentials.Id);
849 Записывает в EOSCredentials.Id значение IdConverter.Length() ? (const char*)IdConverter.Get() : nullptr
850 Объявляет — auto TokenConverter = StringCast<UTF8CHAR>(*Credentials.Token);
851 Записывает в EOSCredentials.Token значение TokenConverter.Length() ? (const char*)TokenConverter.Get() : nullptr
853 Если (EOSCredentials.Type == EOS_ELoginCredentialType::EOS_LCT_ExternalAuth)
855   Если (CredentialsTypeStrParams.IsValidIndex(1))
857     Объявляет — FString CredentialsTokenType = CredentialsTypeStrParams[1];
858     Если (!LexFromString(EOSCredentials.ExternalType, *CredentialsTokenType))
860       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d). External Auth Token Type not valid."), LocalUserNum)
861       Вызывает RemoveLocalUser(LocalUserNum)
862       Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("External Auth Token Type not valid")))
863       Завершает вызов без значения
866   Иначе
868     Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d). External Auth Token Type not specified."), LocalUserNum)
869     Вызывает RemoveLocalUser(LocalUserNum)
870     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("External Auth Token Type not specified")))
871     Завершает вызов без значения
876 Объявляет — EOS_Auth_LoginOptions LoginOptions = { };
877 Записывает в LoginOptions.ApiVersion значение 3
878 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_LOGIN_API_LATEST, 3)
879 Записывает в LoginOptions.ScopeFlags значение GetAuthScopeFlags()
880 Записывает в LoginOptions.Credentials значение &EOSCredentials
882 Объявляет — FPlatformEOSHelpersPtr EOSHelpers = EOSSubsystem->GetEOSHelpers();
883 Вызывает EOSHelpers->GetSystemAuthCredentialsOptions(EOSCredentials.SystemAuthCredentialsOptions)
885 Объявляет — FLoginCallback* CallbackObj = new FLoginCallback(AsWeak());
886 Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum, LoginCredentialType = EOSCredentials.Type, bIsAutoLogin](const EOS_Auth_LoginCallbackInfo* Data) { OnEOSAuthLoginComplete(LocalUserNum, LoginCredentialType, bIsAutoLogin, Data); }
892 Вызывает EOS_Auth_Login(EOSSubsystem->AuthHandle, &LoginOptions, (void*)CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553781"></a>

## FUserManagerEOS::CallEOSAuthLogin::__anon2870e03a0c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 887 · function

```
FUserManagerEOS::CallEOSAuthLogin::__anon2870e03a0c02(const EOS_Auth_LoginCallbackInfo* Data)
```

Лямбда AST · строки 887–889

```
886 Захват лямбды — [this, LocalUserNum, LoginCredentialType = EOSCredentials.Type, bIsAutoLogin]
888 Вызывает OnEOSAuthLoginComplete(LocalUserNum, LoginCredentialType, bIsAutoLogin, Data)
```

<a id="sym-553782"></a>

## FUserManagerEOS::CopyAndSaveEpicAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 895 · function

```
void FUserManagerEOS::CopyAndSaveEpicAuthToken(int32 LocalUserNum,const EOS_EpicAccountId & EpicAccountId)
```

AST · строки 895–938

```
897 Объявляет — EOS_Auth_Token* AuthToken = nullptr;
898 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyOptions = { };
899 Записывает в CopyOptions.ApiVersion значение 1
900 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST, 1)
902 Объявляет — EOS_EResult CopyResult = EOS_Auth_CopyUserAuthToken(EOSSubsystem->AuthHandle, &CopyOptions, EpicAccountId, &AuthToken);
903 Если (CopyResult == EOS_EResult::EOS_Success)
905   Объявляет — FSavedEOSAuthToken SavedEOSAuthToken;
906   Записывает в SavedEOSAuthToken.Token значение StringCast<TCHAR>(AuthToken->RefreshToken).Get()
907   Объявляет — const FString RefreshExpiresAtTCHARPtr = StringCast<TCHAR>(AuthToken->RefreshExpiresAt).Get();
908   Если (FDateTime::ParseIso8601(*RefreshExpiresAtTCHARPtr, SavedEOSAuthToken.ExpirationDate))
910     Объявляет — FString SavedEOSAuthTokenStr = SavedEOSAuthToken.ToJson(false);
912     Объявляет — TArray<uint8> SavedEOSAuthTokenData;
913     Вызывает SavedEOSAuthTokenData.SetNumUninitialized(SavedEOSAuthTokenStr.Len())
914     Вызывает StringToBytes(SavedEOSAuthTokenStr, SavedEOSAuthTokenData.GetData(), SavedEOSAuthTokenStr.Len())
916     Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
918     Объявляет — FString SavedEOSAuthTokenFilename = GetEOSAuthTokenFilename();
920     Если (SaveGameSystem->SaveGame(false, *SavedEOSAuthTokenFilename, LocalUserNum, SavedEOSAuthTokenData))
922       Вызывает UE_LOG_ONLINE(Verbose, TEXT("Saved EOS Auth Token to File [%s]. Contents: [%s]"), *SavedEOSAuthTokenFilename, UE_BUILD_SHIPPING ? TEXT("<redacted>") : *SavedEOSAuthTokenStr)
924     Иначе
926       Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to save EOS Auth Token [%s] for LocalUserNum [%d]"), *SavedEOSAuthTokenFilename, LocalUserNum)
929   Иначе
931     Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to parse RefreshExpiresAt for FSavedEOSAuthToken. EOS Auth Token for user [%d] was not saved"), LocalUserNum)
934 Иначе
936   Вызывает UE_LOG_ONLINE(Warning, TEXT("EOS_Auth_CopyUserAuthToken failed with result [%s]"), *LexToString(CopyResult))
```

<a id="sym-553783"></a>

## FUserManagerEOS::OnEOSAuthLoginComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 940 · function

```
void FUserManagerEOS::OnEOSAuthLoginComplete(int32 LocalUserNum,const EOS_ELoginCredentialType LoginCredentialType,const bool bIsAutoLogin,const EOS_Auth_LoginCallbackInfo * Data)
```

AST · строки 940–1028

```
942 Если (Data->ResultCode == EOS_EResult::EOS_Success)
944   Объявляет — const bool bShouldSaveToken = LoginCredentialType == EOS_ELoginCredentialType::EOS_LCT_PersistentAuth || LoginCredentialType == EOS_ELoginCredentialType::EOS_LCT_AccountPortal;
948   Если (bShouldSaveToken)
950     Ветка препроцессора — #if EOS_AUTH_TOKEN_SAVEGAME_STORAGE
951       Вызывает CopyAndSaveEpicAuthToken(LocalUserNum, Data->LocalUserId)
953     Вызывает EOSSubsystem->GetEOSHelpers()->AddExternalAccountMapping(EOSSubsystem->GetEOSPlatformHandle(), Data->LocalUserId, LocalUserNum)
957   Вызывает ConnectLoginEAS(LocalUserNum, Data->LocalUserId)
959 Иначе
959   Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
962     Вызывает LinkEAS(LocalUserNum, Data->ContinuanceToken)
964   Иначе
964     Если (Data->ResultCode == EOS_EResult::EOS_InvalidAuth && LoginCredentialType == EOS_ELoginCredentialType::EOS_LCT_PersistentAuth && bIsAutoLogin)
969       Объявляет — FOnlineAccountCredentials Credentials;
970       Записывает в Credentials.Type значение TEXT("accountportal")
971       Вызывает CallEOSAuthLogin(LocalUserNum, Credentials, true)
973     Иначе
973       Если (Data->ResultCode == EOS_EResult::EOS_Auth_PinGrantPending)
975         Объявляет — FString PendingMessage = FString::Printf(TEXT("Login(%d) Auth attempt already pending (%s)"), LocalUserNum, *LexToString(Data->ResultCode));
976         Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *PendingMessage)
978       Иначе
980         Объявляет — auto TriggerLoginFailure = [this, LocalUserNum, LoginResultCode = Data->ResultCode]() { FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(LoginResultCode)); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); };
988         Объявляет — const bool bIsCachedTokenFailure = Data->ResultCode == EOS_EResult::EOS_AccessDenied || Data->ResultCode == EOS_EResult::EOS_Auth_InvalidToken;
992         Объявляет — const bool bShouldRemoveCachedToken = LoginCredentialType == EOS_ELoginCredentialType::EOS_LCT_PersistentAuth && bIsCachedTokenFailure;
996         Если (bShouldRemoveCachedToken)
998           Объявляет — FDeletePersistentAuthCallback* DeleteAuthCallbackObj = new FDeletePersistentAuthCallback(AsWeak());
999           Записывает в DeleteAuthCallbackObj->CallbackLambda значение [this, LocalUserNum, TriggerLoginFailure](const EOS_Auth_DeletePersistentAuthCallbackInfo* Data) { // Deleting the auth token is best effort. TriggerLoginFailure(); }
1005           Объявляет — EOS_Auth_DeletePersistentAuthOptions DeletePersistentAuthOptions;
1006           Записывает в DeletePersistentAuthOptions.ApiVersion значение 2
1007           Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_DELETEPERSISTENTAUTH_API_LATEST, 2)
1008           Записывает в DeletePersistentAuthOptions.RefreshToken значение nullptr
1009           Вызывает EOS_Auth_DeletePersistentAuth(EOSSubsystem->AuthHandle, &DeletePersistentAuthOptions, (void*)DeleteAuthCallbackObj, DeleteAuthCallbackObj->GetCallbackPtr())
1011           Ветка препроцессора — #if EOS_AUTH_TOKEN_SAVEGAME_STORAGE
1013             Объявляет — ISaveGameSystem* SaveGameSystem = IPlatformFeaturesModule::Get().GetSaveGameSystem();
1015             Объявляет — FString SavedEOSAuthTokenFilename = GetEOSAuthTokenFilename();
1017             Если (!SaveGameSystem->DeleteGame(false, *SavedEOSAuthTokenFilename, LocalUserNum))
1019               Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to delete Saved EOS Auth Token [%s] for LocalUserNum [%d]"), *SavedEOSAuthTokenFilename, LocalUserNum)
1023         Иначе
1025           Вызывает TriggerLoginFailure()
```

<a id="sym-553784"></a>

## FUserManagerEOS::OnEOSAuthLoginComplete::__anon2870e03a0d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 981 · function

```
FUserManagerEOS::OnEOSAuthLoginComplete::__anon2870e03a0d02()
```

Лямбда AST · строки 981–986

```
980 Захват лямбды — [this, LocalUserNum, LoginResultCode = Data->ResultCode]
982 Объявляет — FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(LoginResultCode));
983 Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
984 Вызывает RemoveLocalUser(LocalUserNum)
985 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
```

<a id="sym-553785"></a>

## FUserManagerEOS::OnEOSAuthLoginComplete::__anon2870e03a0e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1000 · function

```
FUserManagerEOS::OnEOSAuthLoginComplete::__anon2870e03a0e02(const EOS_Auth_DeletePersistentAuthCallbackInfo* Data)
```

Лямбда AST · строки 1000–1003

```
999 Захват лямбды — [this, LocalUserNum, TriggerLoginFailure]
1002 Вызывает TriggerLoginFailure()
```

<a id="sym-553786"></a>

## FLinkAccountOptions::FLinkAccountOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1033 · function

```
FLinkAccountOptions::FLinkAccountOptions(EOS_ContinuanceToken Token)
```

AST · строки 1033–1039

```
1034 Инициализирует — : EOS_Auth_LinkAccountOptions()
1036 Записывает в ApiVersion значение 1
1037 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_LINKACCOUNT_API_LATEST, 1)
1038 Записывает в ContinuanceToken значение Token
```

<a id="sym-553787"></a>

## FUserManagerEOS::LinkEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1044 · function

```
void FUserManagerEOS::LinkEAS(int32 LocalUserNum,EOS_ContinuanceToken Token)
```

AST · строки 1044–1064

```
1046 Объявляет — FLinkAccountOptions Options(Token);
1047 Объявляет — FLinkAccountCallback* CallbackObj = new FLinkAccountCallback(AsWeak());
1048 Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum](const EOS_Auth_LinkAccountCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { // Continue the login process by getting the product user id ConnectLoginEAS(LocalUserNum, Data->LocalUserId); } else { FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); } }
1063 Вызывает EOS_Auth_LinkAccount(EOSSubsystem->AuthHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553788"></a>

## FUserManagerEOS::LinkEAS::__anon2870e03a0f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1049 · function

```
FUserManagerEOS::LinkEAS::__anon2870e03a0f02(const EOS_Auth_LinkAccountCallbackInfo* Data)
```

Лямбда AST · строки 1049–1062

```
1048 Захват лямбды — [this, LocalUserNum]
1050 Если (Data->ResultCode == EOS_EResult::EOS_Success)
1053   Вызывает ConnectLoginEAS(LocalUserNum, Data->LocalUserId)
1055 Иначе
1057   Объявляет — FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode));
1058   Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
1059   Вызывает RemoveLocalUser(LocalUserNum)
1060   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
```

<a id="sym-553789"></a>

## FConnectCredentials::FConnectCredentials

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1069 · function

```
FConnectCredentials::FConnectCredentials(EOS_EExternalCredentialType InType,const FString & TokenString)
```

AST · строки 1069–1078

```
1069 Инициализирует — : EOS_Connect_Credentials()
1072 Записывает в ApiVersion значение 1
1073 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREDENTIALS_API_LATEST, 1)
1074 Записывает в Token значение TokenUtf8
1075 Записывает в Type значение InType
1077 Вызывает FCStringAnsi::Strncpy(TokenUtf8, TCHAR_TO_UTF8(*TokenString), TokenString.Len() + 1)
```

<a id="sym-553790"></a>

## ConvertExternalAuthTokenToFString

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1083 · function

```
FString ConvertExternalAuthTokenToFString(const FExternalAuthToken & AuthToken)
```

AST · строки 1083–1101

```
1085 Объявляет — FString Result;
1087 Если (AuthToken.HasTokenData())
1089   Записывает в Result значение ToHexString(AuthToken.TokenData)
1091 Иначе
1091   Если (AuthToken.HasTokenString())
1093     Записывает в Result значение AuthToken.TokenString
1095   Иначе
1097     Вызывает UE_LOG_ONLINE(Error, TEXT("FAuthTokenConverter object cannot be constructed with invalid FExternalAuthToken parameter"))
1100 Возвращает Result
```

<a id="sym-553791"></a>

## FUserManagerEOS::CallEOSConnectLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1103 · function

```
void FUserManagerEOS::CallEOSConnectLogin(int32 LocalUserNum,const FOnlineAccountCredentials & Credentials)
```

AST · строки 1103–1171

```
1106 Объявляет — TArray<FString> CredentialsTypeStrParams;
1107 Вызывает Credentials.Type.ParseIntoArray(CredentialsTypeStrParams, TEXT(":"))
1109 Объявляет — EOS_EExternalCredentialType ExternalCredentialType;
1111 Если (CredentialsTypeStrParams.IsValidIndex(1))
1113   Объявляет — FString CredentialsTokenType = CredentialsTypeStrParams[1];
1114   Если (!LexFromString(ExternalCredentialType, *CredentialsTokenType))
1116     Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d). External Auth Token Type not valid."), LocalUserNum)
1117     Вызывает RemoveLocalUser(LocalUserNum)
1118     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("External Auth Token Type not valid")))
1119     Завершает вызов без значения
1122 Иначе
1124   Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to Login() user (%d). External Auth Token Type not specified."), LocalUserNum)
1125   Вызывает RemoveLocalUser(LocalUserNum)
1126   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("External Auth Token Type not specified")))
1127   Завершает вызов без значения
1130 Объявляет — FConnectCredentials ConnectCredentials(ExternalCredentialType, Credentials.Token);
1132 Объявляет — EOS_Connect_LoginOptions Options = { };
1133 Записывает в Options.ApiVersion значение 2
1134 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2)
1135 Записывает в Options.Credentials значение &ConnectCredentials
1137 Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1138   Объявляет — EOS_Connect_UserLoginInfo UserLoginInfo = {};
1139   Записывает в UserLoginInfo.ApiVersion значение 2
1140   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2)
1141   Объявляет — const FTCHARToUTF8 DisplayNameUtf8(*GetPlatformDisplayName(LocalUserNum));
1142   Записывает в UserLoginInfo.DisplayName значение DisplayNameUtf8.Get()
1143   Записывает в UserLoginInfo.NsaIdToken значение nullptr
1145   Записывает в Options.UserLoginInfo значение &UserLoginInfo
1148 Объявляет — FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak());
1149 Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum](const EOS_Connect_LoginCallbackInfo* Data) { FEOSSettings Settings = UEOSSettings::GetSettings(); if (Data->ResultCode == EOS_EResult::EOS_Success) { // We have an account mapping to the platform account, skip to final login FullLoginCallback(LocalUserNum, nullptr, Data->LocalUserId); } else if (Data->ResultCode == EOS_EResult::EOS_InvalidUser) { // We need to create the platform account mapping for this user using the continuation token CreateConnectedLogin(LocalUserNum, nullptr, Data->ContinuanceToken); } else { const FString ErrorString = FString::Printf(TEXT("ConnectLoginNoEAS(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); } }
1170 Вызывает EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553792"></a>

## FUserManagerEOS::CallEOSConnectLogin::__anon2870e03a1002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1150 · function

```
FUserManagerEOS::CallEOSConnectLogin::__anon2870e03a1002(const EOS_Connect_LoginCallbackInfo* Data)
```

Лямбда AST · строки 1150–1169

```
1149 Захват лямбды — [this, LocalUserNum]
1151 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
1152 Если (Data->ResultCode == EOS_EResult::EOS_Success)
1155   Вызывает FullLoginCallback(LocalUserNum, nullptr, Data->LocalUserId)
1157 Иначе
1157   Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
1160     Вызывает CreateConnectedLogin(LocalUserNum, nullptr, Data->ContinuanceToken)
1162   Иначе
1164     Объявляет — const FString ErrorString = FString::Printf(TEXT("ConnectLoginNoEAS(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode));
1165     Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
1166     Вызывает RemoveLocalUser(LocalUserNum)
1167     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
```

<a id="sym-553793"></a>

## FUserManagerEOS::ConnectLoginNoEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1173 · function

```
bool FUserManagerEOS::ConnectLoginNoEAS(int32 LocalUserNum)
```

AST · строки 1173–1196

```
1175 Вызывает GetPlatformAuthToken(LocalUserNum, FOnGetLinkedAccountAuthTokenCompleteDelegate::CreateLambda([this, WeakThis = AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken) { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { if (!bWasSuccessful || !AuthToken.IsValid()) { const FString ErrorString = FString::Printf(TEXT("ConnectLoginNoEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); return; } // Now login into our EOS account FString ExternalCredentialTypeStr = FString(TEXT("externalauth:")) + FString(LexToString(ToEOS_EExternalCredentialType(GetPlatformOSS()->GetSubsystemName()))); CallEOSConnectLogin(LocalUserNum, FOnlineAccountCredentials(ExternalCredentialTypeStr, FString(), ConvertExternalAuthTokenToFString(AuthToken))); } }))
1195 Возвращает true
```

<a id="sym-553794"></a>

## FUserManagerEOS::ConnectLoginNoEAS::__anon2870e03a1102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1177 · function

```
FUserManagerEOS::ConnectLoginNoEAS::__anon2870e03a1102(int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken)
```

Лямбда AST · строки 1177–1193

```
1176 Захват лямбды — [this, WeakThis = AsWeak()]
1178 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
1180   Если (!bWasSuccessful || !AuthToken.IsValid())
1182     Объявляет — const FString ErrorString = FString::Printf(TEXT("ConnectLoginNoEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum);
1183     Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
1184     Вызывает RemoveLocalUser(LocalUserNum)
1185     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
1186     Завершает вызов без значения
1190   Объявляет — FString ExternalCredentialTypeStr = FString(TEXT("externalauth:")) + FString(LexToString(ToEOS_EExternalCredentialType(GetPlatformOSS()->GetSubsystemName())));
1191   Вызывает CallEOSConnectLogin(LocalUserNum, FOnlineAccountCredentials(ExternalCredentialTypeStr, FString(), ConvertExternalAuthTokenToFString(AuthToken)))
```

<a id="sym-553795"></a>

## FUserManagerEOS::ConnectLoginEAS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1198 · function

```
bool FUserManagerEOS::ConnectLoginEAS(int32 LocalUserNum,EOS_EpicAccountId AccountId)
```

AST с фрагментами · строки 1198–1283

```
1200 Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1201   Вызывает GetPlatformAuthToken(LocalUserNum, FOnGetLinkedAccountAuthTokenCompleteDelegate::CreateLambda([this, WeakThis = AsWeak(), AccountId](int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken) { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { if (!bWasSuccessful || !AuthToken.IsValid()) { const FString ErrorString = FString::Printf(TEXT("ConnectLoginEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); return; } #endif EOS_Auth_Token* EOSAuthToken = nullptr; EOS_Auth_CopyUserAuthTokenOptions CopyOptions = { }; CopyOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST, 1); EOS_EResult CopyResult = EOS_Auth_CopyUserAuthToken(EOSSubsystem->AuthHandle, &CopyOptions, AccountId, &EOSAuthToken); if (CopyResult == EOS_EResult::EOS_Success) { EOS_Connect_Credentials Credentials = { }; Credentials.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREDENTIALS_API_LATEST, 1); Credentials.Type = EOS_EExternalCredentialType::EOS_ECT_EPIC; Credentials.Token = EOSAuthToken->AccessToken; #if ADD_USER_LOGIN_INFO EOS_Connect_UserLoginInfo UserLoginInfo = {}; UserLoginInfo.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2); auto AuthTokenConverter = StringCast<UTF8CHAR>(*AuthToken.TokenString); UserLoginInfo.NsaIdToken = (const char*)AuthTokenConverter.Get(); // UserLoginInfo.DisplayName should not be set when the Credentials Type is EPIC #endif EOS_Connect_LoginOptions Options = { }; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2); Options.Credentials = &Credentials; #if ADD_USER_LOGIN_INFO Options.UserLoginInfo = &UserLoginInfo; #else Options.UserLoginInfo = nullptr; #endif FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak()); CallbackObj->CallbackLambda = [LocalUserNum, AccountId, this](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { // We have an account mapping, skip to final login FullLoginCallback(LocalUserNum, AccountId, Data->LocalUserId); } else if (Data->ResultCode == EOS_EResult::EOS_InvalidUser) { // We need to create the mapping for this user using the continuation token CreateConnectedLogin(LocalUserNum, AccountId, Data->ContinuanceToken); } else { UE_LOG_ONLINE(Error, TEXT("ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }; EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr()); EOS_Auth_Token_Release(EOSAuthToken); } else { UE_LOG_ONLINE(Error, TEXT("ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(CopyResult)); Logout(LocalUserNum); } #if ADD_USER_LOGIN_INFO } }))
1282 Возвращает true
```

<a id="sym-553796"></a>

## FUserManagerEOS::ConnectLoginEAS::__anon2870e03a1202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1203 · function

```
FUserManagerEOS::ConnectLoginEAS::__anon2870e03a1202(int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken)
```

Лямбда AST с фрагментами · строки 1203–1279

```
1202 Захват лямбды — [this, WeakThis = AsWeak(), AccountId]
1204 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
1206   Если (!bWasSuccessful || !AuthToken.IsValid())
1208     Объявляет — const FString ErrorString = FString::Printf(TEXT("ConnectLoginEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum);
1209     Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
1210     Вызывает RemoveLocalUser(LocalUserNum)
1211     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
1212     Завершает вызов без значения
1214   Операция — #endif
1216   Объявляет — EOS_Auth_Token* EOSAuthToken = nullptr;
1217   Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyOptions = { };
1218   Записывает в CopyOptions.ApiVersion значение 1
1219   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST, 1)
1221   Объявляет — EOS_EResult CopyResult = EOS_Auth_CopyUserAuthToken(EOSSubsystem->AuthHandle, &CopyOptions, AccountId, &EOSAuthToken);
1222   Если (CopyResult == EOS_EResult::EOS_Success)
1224     Объявляет — EOS_Connect_Credentials Credentials = { };
1225     Записывает в Credentials.ApiVersion значение 1
1226     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREDENTIALS_API_LATEST, 1)
1227     Записывает в Credentials.Type значение EOS_EExternalCredentialType::EOS_ECT_EPIC
1228     Записывает в Credentials.Token значение EOSAuthToken->AccessToken
1230     Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1231       Объявляет — EOS_Connect_UserLoginInfo UserLoginInfo = {};
1232       Записывает в UserLoginInfo.ApiVersion значение 2
1233       Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2)
1234       Объявляет — auto AuthTokenConverter = StringCast<UTF8CHAR>(*AuthToken.TokenString);
1235       Записывает в UserLoginInfo.NsaIdToken значение (const char*)AuthTokenConverter.Get()
1239     Объявляет — EOS_Connect_LoginOptions Options = { };
1240     Записывает в Options.ApiVersion значение 2
1241     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2)
1242     Записывает в Options.Credentials значение &Credentials
1243     Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1244       Записывает в Options.UserLoginInfo значение &UserLoginInfo
1245       Ветка препроцессора — #else
1246         Записывает в Options.UserLoginInfo значение nullptr
1249     Объявляет — FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak());
1250     Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, AccountId, this](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { // We have an account mapping, skip to final login FullLoginCallback(LocalUserNum, AccountId, Data->LocalUserId); } else if (Data->ResultCode == EOS_EResult::EOS_InvalidUser) { // We need to create the mapping for this user using the continuation token CreateConnectedLogin(LocalUserNum, AccountId, Data->ContinuanceToken); } else { UE_LOG_ONLINE(Error, TEXT("ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }
1268     Вызывает EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
1270     Вызывает EOS_Auth_Token_Release(EOSAuthToken)
1272   Иначе
1274     Вызывает UE_LOG_ONLINE(Error, TEXT("ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(CopyResult))
1275     Вызывает Logout(LocalUserNum)
1277   Ветка препроцессора — #if ADD_USER_LOGIN_INFO
```

<a id="sym-553797"></a>

## FUserManagerEOS::ConnectLoginEAS::__anon2870e03a1202::__anon2870e03a1302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1251 · function

```
FUserManagerEOS::ConnectLoginEAS::__anon2870e03a1202::__anon2870e03a1302(const EOS_Connect_LoginCallbackInfo* Data)
```

Лямбда AST · строки 1251–1267

```
1250 Захват лямбды — [LocalUserNum, AccountId, this]
1252 Если (Data->ResultCode == EOS_EResult::EOS_Success)
1255   Вызывает FullLoginCallback(LocalUserNum, AccountId, Data->LocalUserId)
1257 Иначе
1257   Если (Data->ResultCode == EOS_EResult::EOS_InvalidUser)
1260     Вызывает CreateConnectedLogin(LocalUserNum, AccountId, Data->ContinuanceToken)
1262   Иначе
1264     Вызывает UE_LOG_ONLINE(Error, TEXT("ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode))
1265     Вызывает Logout(LocalUserNum)
```

<a id="sym-553798"></a>

## FUserManagerEOS::AutoRefreshConnectLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1285 · function

```
void FUserManagerEOS::AutoRefreshConnectLogin(const EOS_Connect_AuthExpirationCallbackInfo * Data)
```

AST с фрагментами · строки 1285–1461

```
1287 Объявляет — const int32 LocalUserNum = GetLocalUserNumFromProductUserId(Data->LocalUserId);
1289 Если (IsLocalUserValid(LocalUserNum))
1291   Объявляет — const FEOSSettings Settings = UEOSSettings::GetSettings();
1292   Если (Settings.bUseEAS)
1294     Объявляет — const EOS_EpicAccountId AccountId = GetLocalEpicAccountId(LocalUserNum);
1295     Если (!AccountId)
1297       Вызывает UE_LOG_ONLINE(Error, TEXT("Can't refresh ConnectLogin(%d) since (%d) is not logged in"), LocalUserNum, LocalUserNum)
1298       Завершает вызов без значения
1300     Объявляет — const FString AccessToken = GetAuthToken(LocalUserNum);
1301     Если (!AccessToken.IsEmpty())
1303       Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1304         Вызывает GetPlatformAuthToken(LocalUserNum, FOnGetLinkedAccountAuthTokenCompleteDelegate::CreateLambda([this, WeakThis = AsWeak(), AccessToken, AccountId](int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken) { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { if (!bWasSuccessful || !AuthToken.IsValid()) { const FString ErrorString = FString::Printf(TEXT("ConnectLoginEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum); UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); return; } #endif // We update the auth token cached in the user account, along with the user information const FUserOnlineAccountEOSRef UserAccountRef = GetLocalUserChecked(LocalUserNum).UserOnlineAccount.ToSharedRef(); UpdateUserInfo(UserAccountRef, AccountId, AccountId); EOS_Connect_Credentials Credentials = { }; Credentials.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREDENTIALS_API_LATEST, 1); Credentials.Type = EOS_EExternalCredentialType::EOS_ECT_EPIC; auto AccessTokenConverter = StringCast<UTF8CHAR>(*AccessToken); Credentials.Token = (const char*)AccessTokenConverter.Get(); EOS_Connect_LoginOptions Options = { }; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2); Options.Credentials = &Credentials; #if ADD_USER_LOGIN_INFO EOS_Connect_UserLoginInfo UserLoginInfo = {}; UserLoginInfo.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2); auto AuthTokenConverter = StringCast<UTF8CHAR>(*AuthToken.TokenString); UserLoginInfo.NsaIdToken = (const char*)AuthTokenConverter.Get(); // UserLoginInfo.DisplayName should not be set when the Credentials Type is EPIC Options.UserLoginInfo = &UserLoginInfo; #endif FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak()); CallbackObj->CallbackLambda = [LocalUserNum, AccountId, this](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }; EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr()); #if ADD_USER_LOGIN_INFO } }))
1361     Иначе
1363       Вызывает UE_LOG_ONLINE(Error, TEXT("[FUserManagerEOS::AutoRefreshConnectLogin] AccessToken for user [%d] is empty"), LocalUserNum)
1364       Вызывает Logout(LocalUserNum)
1367   Иначе
1369     Если (IsLocalUserValid(LocalUserNum))
1371       Объявляет — const FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
1374       Если (LocalUser.UserProvidedConnectAuthToken.IsSet())
1376         Объявляет — IOnlineSubsystem* PlatformOSS = GetPlatformOSS();
1377         Объявляет — EOS_EExternalCredentialType CredType = ToEOS_EExternalCredentialType(PlatformOSS ? PlatformOSS->GetSubsystemName() : EOSSubsystem->GetSubsystemName());
1379         Объявляет — FConnectCredentials Credentials(CredType, *LocalUser.UserProvidedConnectAuthToken);
1381         Объявляет — EOS_Connect_LoginOptions Options = { };
1382         Записывает в Options.ApiVersion значение 2
1383         Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2)
1384         Записывает в Options.Credentials значение &Credentials
1386         Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1387           Объявляет — EOS_Connect_UserLoginInfo UserLoginInfo = {};
1388           Записывает в UserLoginInfo.ApiVersion значение 2
1389           Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2)
1390           Объявляет — const FTCHARToUTF8 DisplayNameUtf8(*GetPlatformDisplayName(LocalUserNum));
1391           Записывает в UserLoginInfo.DisplayName значение DisplayNameUtf8.Get()
1392           Записывает в UserLoginInfo.NsaIdToken значение nullptr
1394           Записывает в Options.UserLoginInfo значение &UserLoginInfo
1396         Объявляет — FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak());
1397         Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin for user %d. Failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); TriggerOnAuthAboutToExpireDelegates(LocalUserNum); } }
1407         Вызывает EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
1409       Иначе
1411         Вызывает GetPlatformAuthToken(LocalUserNum, FOnGetLinkedAccountAuthTokenCompleteDelegate::CreateLambda([this, WeakThis = AsWeak()](int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken) { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { if (!bWasSuccessful || !AuthToken.IsValid()) { UE_LOG_ONLINE(Error, TEXT("AutoRefreshConnectLogin(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum); Logout(LocalUserNum); return; } // Now login into our EOS account IOnlineSubsystem* PlatformOSS = GetPlatformOSS(); FEOSSettings Settings = UEOSSettings::GetSettings(); EOS_EExternalCredentialType CredType = ToEOS_EExternalCredentialType(PlatformOSS ? PlatformOSS->GetSubsystemName() : EOSSubsystem->GetSubsystemName()); FConnectCredentials Credentials(CredType, ConvertExternalAuthTokenToFString(AuthToken)); EOS_Connect_LoginOptions Options = { }; Options.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2); Options.Credentials = &Credentials; #if ADD_USER_LOGIN_INFO EOS_Connect_UserLoginInfo UserLoginInfo = {}; UserLoginInfo.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2); const FTCHARToUTF8 DisplayNameUtf8(*GetPlatformDisplayName(LocalUserNum)); UserLoginInfo.DisplayName = DisplayNameUtf8.Get(); UserLoginInfo.NsaIdToken = nullptr; // Not set when EAS is not used Options.UserLoginInfo = &UserLoginInfo; #endif FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak()); CallbackObj->CallbackLambda = [this, LocalUserNum](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }; EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr()); } }))
```

<a id="sym-553799"></a>

## FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1306 · function

```
FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1402(int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken)
```

Лямбда AST с фрагментами · строки 1306–1358

```
1305 Захват лямбды — [this, WeakThis = AsWeak(), AccessToken, AccountId]
1307 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
1309   Если (!bWasSuccessful || !AuthToken.IsValid())
1311     Объявляет — const FString ErrorString = FString::Printf(TEXT("ConnectLoginEAS(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum);
1312     Вызывает UE_LOG_ONLINE(Warning, TEXT("%s"), *ErrorString)
1313     Вызывает RemoveLocalUser(LocalUserNum)
1314     Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
1315     Завершает вызов без значения
1317   Операция — #endif
1319   Объявляет — const FUserOnlineAccountEOSRef UserAccountRef = GetLocalUserChecked(LocalUserNum).UserOnlineAccount.ToSharedRef();
1320   Вызывает UpdateUserInfo(UserAccountRef, AccountId, AccountId)
1322   Объявляет — EOS_Connect_Credentials Credentials = { };
1323   Записывает в Credentials.ApiVersion значение 1
1324   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREDENTIALS_API_LATEST, 1)
1325   Записывает в Credentials.Type значение EOS_EExternalCredentialType::EOS_ECT_EPIC
1326   Объявляет — auto AccessTokenConverter = StringCast<UTF8CHAR>(*AccessToken);
1327   Записывает в Credentials.Token значение (const char*)AccessTokenConverter.Get()
1329   Объявляет — EOS_Connect_LoginOptions Options = { };
1330   Записывает в Options.ApiVersion значение 2
1331   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2)
1332   Записывает в Options.Credentials значение &Credentials
1334   Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1335     Объявляет — EOS_Connect_UserLoginInfo UserLoginInfo = {};
1336     Записывает в UserLoginInfo.ApiVersion значение 2
1337     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2)
1338     Объявляет — auto AuthTokenConverter = StringCast<UTF8CHAR>(*AuthToken.TokenString);
1339     Записывает в UserLoginInfo.NsaIdToken значение (const char*)AuthTokenConverter.Get()
1342     Записывает в Options.UserLoginInfo значение &UserLoginInfo
1345   Объявляет — FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak());
1346   Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, AccountId, this](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }
1354   Вызывает EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
1356   Ветка препроцессора — #if ADD_USER_LOGIN_INFO
```

<a id="sym-553800"></a>

## FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1402::__anon2870e03a1502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1347 · function

```
FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1402::__anon2870e03a1502(const EOS_Connect_LoginCallbackInfo* Data)
```

Лямбда AST · строки 1347–1353

```
1346 Захват лямбды — [LocalUserNum, AccountId, this]
1348 Если (Data->ResultCode != EOS_EResult::EOS_Success)
1350   Вызывает UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode))
1351   Вызывает Logout(LocalUserNum)
```

<a id="sym-553801"></a>

## FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1398 · function

```
FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1602(const EOS_Connect_LoginCallbackInfo* Data)
```

Лямбда AST · строки 1398–1405

```
1397 Захват лямбды — [this, LocalUserNum]
1399 Если (Data->ResultCode != EOS_EResult::EOS_Success)
1401   Вызывает UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin for user %d. Failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode))
1403   Вызывает TriggerOnAuthAboutToExpireDelegates(LocalUserNum)
```

<a id="sym-553802"></a>

## FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1413 · function

```
FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1702(int32 LocalUserNum, bool bWasSuccessful, const FExternalAuthToken& AuthToken)
```

Лямбда AST · строки 1413–1456

```
1412 Захват лямбды — [this, WeakThis = AsWeak()]
1414 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
1416   Если (!bWasSuccessful || !AuthToken.IsValid())
1418     Вызывает UE_LOG_ONLINE(Error, TEXT("AutoRefreshConnectLogin(%d) failed due to the platform OSS giving an empty auth token"), LocalUserNum)
1419     Вызывает Logout(LocalUserNum)
1420     Завершает вызов без значения
1425   Объявляет — IOnlineSubsystem* PlatformOSS = GetPlatformOSS();
1426   Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
1427   Объявляет — EOS_EExternalCredentialType CredType = ToEOS_EExternalCredentialType(PlatformOSS ? PlatformOSS->GetSubsystemName() : EOSSubsystem->GetSubsystemName());
1428   Объявляет — FConnectCredentials Credentials(CredType, ConvertExternalAuthTokenToFString(AuthToken));
1430   Объявляет — EOS_Connect_LoginOptions Options = { };
1431   Записывает в Options.ApiVersion значение 2
1432   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGIN_API_LATEST, 2)
1433   Записывает в Options.Credentials значение &Credentials
1435   Ветка препроцессора — #if ADD_USER_LOGIN_INFO
1436     Объявляет — EOS_Connect_UserLoginInfo UserLoginInfo = {};
1437     Записывает в UserLoginInfo.ApiVersion значение 2
1438     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_USERLOGININFO_API_LATEST, 2)
1439     Объявляет — const FTCHARToUTF8 DisplayNameUtf8(*GetPlatformDisplayName(LocalUserNum));
1440     Записывает в UserLoginInfo.DisplayName значение DisplayNameUtf8.Get()
1441     Записывает в UserLoginInfo.NsaIdToken значение nullptr
1443     Записывает в Options.UserLoginInfo значение &UserLoginInfo
1445   Объявляет — FConnectLoginCallback* CallbackObj = new FConnectLoginCallback(AsWeak());
1446   Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum](const EOS_Connect_LoginCallbackInfo* Data) { if (Data->ResultCode != EOS_EResult::EOS_Success) { UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); Logout(LocalUserNum); } }
1454   Вызывает EOS_Connect_Login(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553803"></a>

## FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1702::__anon2870e03a1802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1447 · function

```
FUserManagerEOS::AutoRefreshConnectLogin::__anon2870e03a1702::__anon2870e03a1802(const EOS_Connect_LoginCallbackInfo* Data)
```

Лямбда AST · строки 1447–1453

```
1446 Захват лямбды — [this, LocalUserNum]
1448 Если (Data->ResultCode != EOS_EResult::EOS_Success)
1450   Вызывает UE_LOG_ONLINE(Error, TEXT("Failed to refresh ConnectLogin(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode))
1451   Вызывает Logout(LocalUserNum)
```

<a id="sym-553804"></a>

## FUserManagerEOS::CreateConnectedLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1465 · function

```
void FUserManagerEOS::CreateConnectedLogin(int32 LocalUserNum,EOS_EpicAccountId AccountId,EOS_ContinuanceToken Token)
```

AST · строки 1465–1488

```
1467 Объявляет — EOS_Connect_CreateUserOptions Options = { };
1468 Записывает в Options.ApiVersion значение 1
1469 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_CREATEUSER_API_LATEST, 1)
1470 Записывает в Options.ContinuanceToken значение Token
1472 Объявляет — FCreateUserCallback* CallbackObj = new FCreateUserCallback(AsWeak());
1473 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, AccountId, this](const EOS_Connect_CreateUserCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { FullLoginCallback(LocalUserNum, AccountId, Data->LocalUserId); } else { // @todo joeg - logout? FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode)); RemoveLocalUser(LocalUserNum); TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString); } }
1487 Вызывает EOS_Connect_CreateUser(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553805"></a>

## FUserManagerEOS::CreateConnectedLogin::__anon2870e03a1902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1474 · function

```
FUserManagerEOS::CreateConnectedLogin::__anon2870e03a1902(const EOS_Connect_CreateUserCallbackInfo* Data)
```

Лямбда AST · строки 1474–1486

```
1473 Захват лямбды — [LocalUserNum, AccountId, this]
1475 Если (Data->ResultCode == EOS_EResult::EOS_Success)
1477   Вызывает FullLoginCallback(LocalUserNum, AccountId, Data->LocalUserId)
1479 Иначе
1482   Объявляет — FString ErrorString = FString::Printf(TEXT("Login(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Data->ResultCode));
1483   Вызывает RemoveLocalUser(LocalUserNum)
1484   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), ErrorString)
```

<a id="sym-553806"></a>

## FUserManagerEOS::FullLoginCallback

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1490 · function

```
void FUserManagerEOS::FullLoginCallback(int32 LocalUserNum,EOS_EpicAccountId AccountId,EOS_ProductUserId UserId)
```

AST · строки 1490–1500

```
1493 Вызывает EOSSubsystem->GetEOSHelpers()->AddProductUserIdMapping(EOSSubsystem->GetEOSPlatformHandle(), UserId, LocalUserNum)
1496 Объявляет — FLocalUserEOS& LocalUser = UpdateLocalUser(LocalUserNum, AccountId, UserId);
1498 Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, true, *LocalUser.UniqueNetId, FString())
1499 Вызывает TriggerOnLoginStatusChangedDelegates(LocalUserNum, ELoginStatus::NotLoggedIn, ELoginStatus::LoggedIn, *LocalUser.UniqueNetId)
```

<a id="sym-553807"></a>

## FUserManagerEOS::Logout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1502 · function

```
bool FUserManagerEOS::Logout(int32 LocalUserNum)
```

AST · строки 1502–1527

```
1504 Объявляет — FUniqueNetIdEOSPtr UserId = GetLocalUniqueNetIdEOS(LocalUserNum);
1505 Если (!UserId.IsValid())
1507   Вызывает UE_LOG_ONLINE(Warning, TEXT("No logged in user found for LocalUserNum=%d."), LocalUserNum)
1509   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
1510   Возвращает false
1512 Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
1513 Записывает в LocalUser.bIsLoggingOut значение true
1515 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
1517 Если (Settings.bUseEAS)
1519   Вызывает CallEOSAuthLogout(LocalUserNum, UserId)
1521 Иначе
1523   Вызывает CallEOSConnectLogout(LocalUserNum, UserId)
1526 Возвращает true
```

<a id="sym-553808"></a>

## FUserManagerEOS::CallEOSAuthLogout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1529 · function

```
void FUserManagerEOS::CallEOSAuthLogout(int32 LocalUserNum,FUniqueNetIdEOSPtr UserId)
```

AST · строки 1529–1565

```
1531 Объявляет — FAuthLogoutCallback* CallbackObj = new FAuthLogoutCallback(AsWeak());
1532 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, UserId, this](const EOS_Auth_LogoutCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { FDeletePersistentAuthCallback* DeleteAuthCallbackObj = new FDeletePersistentAuthCallback(AsWeak()); DeleteAuthCallbackObj->CallbackLambda = [this, LocalUserNum, UserId](const EOS_Auth_DeletePersistentAuthCallbackInfo* Data) { UE_LOG_ONLINE(Verbose, TEXT("EOS_Auth_DeletePersistentAuth Result=[%s]"), *LexToString(Data->ResultCode)); CallEOSConnectLogout(LocalUserNum, UserId); }; EOS_Auth_DeletePersistentAuthOptions DeletePersistentAuthOptions; DeletePersistentAuthOptions.ApiVersion = 2; UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_DELETEPERSISTENTAUTH_API_LATEST, 2); DeletePersistentAuthOptions.RefreshToken = nullptr; EOS_Auth_DeletePersistentAuth(EOSSubsystem->AuthHandle, &DeletePersistentAuthOptions, (void*)DeleteAuthCallbackObj, DeleteAuthCallbackObj->GetCallbackPtr()); } else { // EOS_Auth_DeletePersistentAuth and EOS_Connect_Logout are not called on failure. The game should attempt to logout again UE_LOG_ONLINE(Warning, TEXT("EOS_Auth_Logout Result=[%s]"), *LexToString(Data->ResultCode)); FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum); LocalUser.bIsLoggingOut = false; TriggerOnLogoutCompleteDelegates(LocalUserNum, false); } }
1559 Объявляет — EOS_Auth_LogoutOptions LogoutOptions = { };
1560 Записывает в LogoutOptions.ApiVersion значение 1
1561 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_LOGOUT_API_LATEST, 1)
1562 Записывает в LogoutOptions.LocalUserId значение UserId->GetEpicAccountId()
1564 Вызывает EOS_Auth_Logout(EOSSubsystem->AuthHandle, &LogoutOptions, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553809"></a>

## FUserManagerEOS::CallEOSAuthLogout::__anon2870e03a1a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1533 · function

```
FUserManagerEOS::CallEOSAuthLogout::__anon2870e03a1a02(const EOS_Auth_LogoutCallbackInfo* Data)
```

Лямбда AST · строки 1533–1557

```
1532 Захват лямбды — [LocalUserNum, UserId, this]
1534 Если (Data->ResultCode == EOS_EResult::EOS_Success)
1536   Объявляет — FDeletePersistentAuthCallback* DeleteAuthCallbackObj = new FDeletePersistentAuthCallback(AsWeak());
1537   Записывает в DeleteAuthCallbackObj->CallbackLambda значение [this, LocalUserNum, UserId](const EOS_Auth_DeletePersistentAuthCallbackInfo* Data) { UE_LOG_ONLINE(Verbose, TEXT("EOS_Auth_DeletePersistentAuth Result=[%s]"), *LexToString(Data->ResultCode)); CallEOSConnectLogout(LocalUserNum, UserId); }
1543   Объявляет — EOS_Auth_DeletePersistentAuthOptions DeletePersistentAuthOptions;
1544   Записывает в DeletePersistentAuthOptions.ApiVersion значение 2
1545   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_DELETEPERSISTENTAUTH_API_LATEST, 2)
1546   Записывает в DeletePersistentAuthOptions.RefreshToken значение nullptr
1547   Вызывает EOS_Auth_DeletePersistentAuth(EOSSubsystem->AuthHandle, &DeletePersistentAuthOptions, (void*)DeleteAuthCallbackObj, DeleteAuthCallbackObj->GetCallbackPtr())
1549 Иначе
1552   Вызывает UE_LOG_ONLINE(Warning, TEXT("EOS_Auth_Logout Result=[%s]"), *LexToString(Data->ResultCode))
1553   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
1554   Записывает в LocalUser.bIsLoggingOut значение false
1555   Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, false)
```

<a id="sym-553810"></a>

## FUserManagerEOS::CallEOSAuthLogout::__anon2870e03a1a02::__anon2870e03a1b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1538 · function

```
FUserManagerEOS::CallEOSAuthLogout::__anon2870e03a1a02::__anon2870e03a1b02(const EOS_Auth_DeletePersistentAuthCallbackInfo* Data)
```

Лямбда AST · строки 1538–1541

```
1537 Захват лямбды — [this, LocalUserNum, UserId]
1539 Вызывает UE_LOG_ONLINE(Verbose, TEXT("EOS_Auth_DeletePersistentAuth Result=[%s]"), *LexToString(Data->ResultCode))
1540 Вызывает CallEOSConnectLogout(LocalUserNum, UserId)
```

<a id="sym-553811"></a>

## FUserManagerEOS::CallEOSConnectLogout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1567 · function

```
void FUserManagerEOS::CallEOSConnectLogout(int32 LocalUserNum,FUniqueNetIdEOSPtr UserId)
```

AST · строки 1567–1590

```
1569 Объявляет — FConnectLogoutCallback* CallbackObj = new FConnectLogoutCallback(AsWeak());
1570 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, this](const EOS_Connect_LogoutCallbackInfo* Data) { const bool bWasConnectLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; UE_CLOG_ONLINE(!bWasConnectLogoutSuccessful, Warning, TEXT("EOS_Connect_Logout Result=[%s]"), *LexToString(Data->ResultCode)); if (IsLocalUserValid(LocalUserNum)) { FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum); LocalUser.bIsLoggingOut = false; } TriggerOnLogoutCompleteDelegates(LocalUserNum, bWasConnectLogoutSuccessful); }
1584 Объявляет — EOS_Connect_LogoutOptions LogoutOptions = { };
1585 Записывает в LogoutOptions.ApiVersion значение 1
1586 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_LOGOUT_API_LATEST, 1)
1587 Записывает в LogoutOptions.LocalUserId значение UserId->GetProductUserId()
1589 Вызывает EOS_Connect_Logout(EOSSubsystem->ConnectHandle, &LogoutOptions, CallbackObj, CallbackObj->GetCallbackPtr())
```

<a id="sym-553812"></a>

## FUserManagerEOS::CallEOSConnectLogout::__anon2870e03a1c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1571 · function

```
FUserManagerEOS::CallEOSConnectLogout::__anon2870e03a1c02(const EOS_Connect_LogoutCallbackInfo* Data)
```

Лямбда AST · строки 1571–1582

```
1570 Захват лямбды — [LocalUserNum, this]
1572 Объявляет — const bool bWasConnectLogoutSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
1573 Вызывает UE_CLOG_ONLINE(!bWasConnectLogoutSuccessful, Warning, TEXT("EOS_Connect_Logout Result=[%s]"), *LexToString(Data->ResultCode))
1575 Если (IsLocalUserValid(LocalUserNum))
1577   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
1578   Записывает в LocalUser.bIsLoggingOut значение false
1581 Вызывает TriggerOnLogoutCompleteDelegates(LocalUserNum, bWasConnectLogoutSuccessful)
```

<a id="sym-553813"></a>

## FUserManagerEOS::AutoLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1592 · function

```
bool FUserManagerEOS::AutoLogin(int32 LocalUserNum)
```

AST · строки 1592–1661

```
1594 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
1597 Объявляет — FOnlineAccountCredentials AccountCredentials;
1599 Объявляет — FString LoginId;
1600 Объявляет — FString Password;
1601 Объявляет — FString AuthType;
1603 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_LOGIN="), LoginId)
1604 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_PASSWORD="), Password)
1605 Вызывает FParse::Value(FCommandLine::Get(), TEXT("AUTH_TYPE="), AuthType)
1607 Если (!AuthType.IsEmpty())
1609   Записывает в AccountCredentials.Type значение AuthType
1610   Записывает в AccountCredentials.Id значение LoginId
1611   Записывает в AccountCredentials.Token значение Password
1613   Возвращает Login(LocalUserNum, AccountCredentials)
1619 Если (!Settings.bUseEAS && !Settings.bUseEOSConnect)
1621   Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] Neither EAS nor EOS are configured to be used. Failed to login in user (%d)"), __FUNCTION__, LocalUserNum)
1622   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Not configured")))
1623   Возвращает true
1627 Если (GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
1629   Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] User (%d) already logged in."), __FUNCTION__, LocalUserNum)
1630   Вызывает TriggerOnLoginCompleteDelegates(LocalUserNum, false, *FUniqueNetIdEOS::EmptyId(), FString(TEXT("Already logged in")))
1631   Возвращает true
1634 Вызывает AddLocalUser(LocalUserNum)
1637 Если (Settings.bUseEAS && Settings.bPreferPersistentAuth)
1639   Вызывает LoginViaPersistentAuth(LocalUserNum)
1640   Возвращает true
1644 Объявляет — bool bPlatformOSSNotEOS = GetPlatformOSS() != nullptr ? GetPlatformOSS()->GetSubsystemName() != EOS_SUBSYSTEM : false;
1645 Если (Settings.bUseEAS && bPlatformOSSNotEOS)
1647   Вызывает LoginViaExternalAuth(LocalUserNum)
1648   Возвращает true
1651 Если (!Settings.bUseEAS && Settings.bUseEOSConnect)
1653   Вызывает ConnectLoginNoEAS(LocalUserNum)
1654   Возвращает true
1657 Вызывает RemoveLocalUser(LocalUserNum)
1659 Вызывает UE_LOG_ONLINE(Warning, TEXT("Unable to AutoLogin user (%d). No valid configuration for AutoLogin."), LocalUserNum)
1660 Возвращает false
```

<a id="sym-553814"></a>

## FUserManagerEOS::UpdateLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1663 · function

```
FLocalUserEOS & FUserManagerEOS::UpdateLocalUser(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,EOS_ProductUserId UserId)
```

Границы Ctags · строки 1663–1683

```
1665 Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
1667 Объявляет — FUniqueNetIdEOSRef UserNetId = FUniqueNetIdEOSRegistry::FindOrAdd(EpicAccountId, UserId);
1668 Записывает в LocalUser.UniqueNetId значение UserNetId
1670 Объявляет — FUserOnlineAccountEOSRef UserAccountRef(new FUserOnlineAccountEOS(UserNetId, *EOSSubsystem));
1671 Записывает в LocalUser.UserOnlineAccount значение UserAccountRef
1673 Объявляет — const FOnlineUserEOSRef UserRef(new FOnlineUserEOS(UserNetId, *EOSSubsystem));
1674 Вызывает UniqueNetIdToUserRefMap.Emplace(UserNetId, UserRef)
1677 Вызывает ReadFriendsList(LocalUserNum, FString())
1680 Вызывает UpdateUserInfo(UserAccountRef, EpicAccountId, EpicAccountId)
1682 Возвращает LocalUser
```

<a id="sym-553815"></a>

## FUserManagerEOS::GetBestDisplayName

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1685 · function

```
FString FUserManagerEOS::GetBestDisplayName(EOS_EpicAccountId TargetUserId,const FStringView & RequestedPlatform) const
```

AST · строки 1685–1729

```
1687 Объявляет — FString Result;
1689 Объявляет — EOS_UserInfo_BestDisplayName* EosBestDisplayName = nullptr;
1690 Объявляет — EOS_EResult BestDisplayNameResult = EOS_EResult::EOS_Success;
1692 Объявляет — const EOS_EpicAccountId LocalUserId = GetLocalEpicAccountId(GetDefaultLocalUser());
1694 Если (RequestedPlatform.IsEmpty())
1696   Объявляет — EOS_UserInfo_CopyBestDisplayNameOptions BestDisplayNameOptions = { };
1697   Записывает в BestDisplayNameOptions.ApiVersion значение 1
1698   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYBESTDISPLAYNAME_API_LATEST, 1)
1699   Записывает в BestDisplayNameOptions.LocalUserId значение LocalUserId
1700   Записывает в BestDisplayNameOptions.TargetUserId значение TargetUserId
1702   Записывает в BestDisplayNameResult значение EOS_UserInfo_CopyBestDisplayName(EOSSubsystem->UserInfoHandle, &BestDisplayNameOptions, &EosBestDisplayName)
1705 Если (!RequestedPlatform.IsEmpty() || BestDisplayNameResult == EOS_EResult::EOS_UserInfo_BestDisplayNameIndeterminate)
1707   Объявляет — EOS_UserInfo_CopyBestDisplayNameWithPlatformOptions BestDisplayNameWithPlatformOptions = {};
1708   Записывает в BestDisplayNameWithPlatformOptions.ApiVersion значение 1
1709   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYBESTDISPLAYNAMEWITHPLATFORM_API_LATEST, 1)
1710   Записывает в BestDisplayNameWithPlatformOptions.LocalUserId значение LocalUserId
1711   Записывает в BestDisplayNameWithPlatformOptions.TargetUserId значение TargetUserId
1713   Записывает в BestDisplayNameWithPlatformOptions.TargetPlatformType значение EOS_OPT_Epic
1714   Если (!RequestedPlatform.IsEmpty())
1716     Записывает в BestDisplayNameWithPlatformOptions.TargetPlatformType значение EOSOnlinePlatformTypeFromString(RequestedPlatform)
1719   Записывает в BestDisplayNameResult значение EOS_UserInfo_CopyBestDisplayNameWithPlatform(EOSSubsystem->UserInfoHandle, &BestDisplayNameWithPlatformOptions, &EosBestDisplayName)
1722 Если (EosBestDisplayName)
1724   Записывает в Result значение GetBestDisplayNameStr(*EosBestDisplayName)
1725   Вызывает EOS_UserInfo_BestDisplayName_Release(EosBestDisplayName)
1728 Возвращает Result
```

<a id="sym-553816"></a>

## FUserManagerEOS::UpdateUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1731 · function

```
void FUserManagerEOS::UpdateUserInfo(IAttributeAccessInterfaceRef AttributeAccessRef,EOS_EpicAccountId LocalId,EOS_EpicAccountId AccountId)
```

AST · строки 1731–1749

```
1733 Объявляет — EOS_UserInfo_CopyUserInfoOptions Options = { };
1734 Записывает в Options.ApiVersion значение 3
1735 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_COPYUSERINFO_API_LATEST, 3)
1736 Записывает в Options.LocalUserId значение LocalId
1737 Записывает в Options.TargetUserId значение AccountId
1739 Объявляет — EOS_UserInfo* UserInfo = nullptr;
1741 Объявляет — const EOS_EResult CopyResult = EOS_UserInfo_CopyUserInfo(EOSSubsystem->UserInfoHandle, &Options, &UserInfo);
1742 Вызывает UE_CLOG_ONLINE(CopyResult != EOS_EResult::EOS_Success, Warning, TEXT("%hs Result=[%s]"), __FUNCTION__, *LexToString(CopyResult))
1743 Если (CopyResult == EOS_EResult::EOS_Success)
1745   Вызывает AttributeAccessRef->SetInternalAttribute(USER_ATTR_COUNTRY, UTF8_TO_TCHAR(UserInfo->Country))
1746   Вызывает AttributeAccessRef->SetInternalAttribute(USER_ATTR_LANG, UTF8_TO_TCHAR(UserInfo->PreferredLanguage))
1747   Вызывает EOS_UserInfo_Release(UserInfo)
```

<a id="sym-553817"></a>

## FUserManagerEOS::GetUserAccount

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1751 · function

```
TSharedPtr<FUserOnlineAccount> FUserManagerEOS::GetUserAccount(const FUniqueNetId & UserId) const
```

AST · строки 1751–1769

```
1753 Объявляет — TSharedPtr<FUserOnlineAccount> Result;
1755 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
1757   Если (LocalUsers.IsValidIndex(Index))
1759     Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[Index];
1761     Если (*LocalUser.UniqueNetId == UserId && LocalUser.UserOnlineAccount.IsValid())
1763       Записывает в Result значение LocalUser.UserOnlineAccount
1768 Возвращает Result
```

<a id="sym-553818"></a>

## FUserManagerEOS::GetAllUserAccounts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1771 · function

```
TArray<TSharedPtr<FUserOnlineAccount>> FUserManagerEOS::GetAllUserAccounts() const
```

AST · строки 1771–1787

```
1773 Объявляет — TArray<TSharedPtr<FUserOnlineAccount>> Result;
1775 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
1777   Если (LocalUsers.IsValidIndex(Index))
1779     Если (const FUserOnlineAccountEOSPtr& UserOnlineAccount = LocalUsers[Index].UserOnlineAccount)
1781       Вызывает Result.Add(UserOnlineAccount)
1786 Возвращает Result
```

<a id="sym-553819"></a>

## FUserManagerEOS::GetUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1789 · function

```
FUniqueNetIdPtr FUserManagerEOS::GetUniquePlayerId(int32 LocalUserNum) const
```

Возвращает результат GetLocalUniqueNetIdEOS с аргументами LocalUserNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1789–1792

```
1791 Возвращает GetLocalUniqueNetIdEOS(LocalUserNum)
```

<a id="sym-553820"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1794 · function

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(int32 LocalUserNum) const
```

AST · строки 1794–1807

```
1796 Если (LocalUsers.IsValidIndex(LocalUserNum))
1798   Возвращает LocalUsers[LocalUserNum].UniqueNetId
1801 Если (IsRunningDedicatedServer())
1803   Возвращает FUniqueNetIdEOS::EmptyId()
1806 Возвращает nullptr
```

<a id="sym-553821"></a>

## FUserManagerEOS::GetLocalEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1809 · function

```
EOS_EpicAccountId FUserManagerEOS::GetLocalEpicAccountId(int32 LocalUserNum) const
```

AST · строки 1809–1817

```
1811 Если (FUniqueNetIdEOSPtr UniqueNetId = GetLocalUniqueNetIdEOS(LocalUserNum))
1813   Возвращает UniqueNetId->GetEpicAccountId()
1816 Возвращает nullptr
```

<a id="sym-553822"></a>

## FUserManagerEOS::GetLocalProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1819 · function

```
EOS_ProductUserId FUserManagerEOS::GetLocalProductUserId(int32 LocalUserNum) const
```

AST · строки 1819–1827

```
1821 Если (FUniqueNetIdEOSPtr UniqueNetId = GetLocalUniqueNetIdEOS(LocalUserNum))
1823   Возвращает UniqueNetId->GetProductUserId()
1826 Возвращает nullptr
```

<a id="sym-553823"></a>

## FUserManagerEOS::GetLocalUserNumFromUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1829 · function

```
int32 FUserManagerEOS::GetLocalUserNumFromUniqueNetId(const FUniqueNetId & NetId) const
```

AST · строки 1829–1847

```
1831 Объявляет — const FUniqueNetIdEOS& EosId = FUniqueNetIdEOS::Cast(NetId);
1833 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalUsers.GetMaxIndex(); LocalUserNum++)
1835   Если (LocalUsers.IsValidIndex(LocalUserNum))
1837     Объявляет — const FUniqueNetIdEOSPtr& Entry = LocalUsers[LocalUserNum].UniqueNetId;
1839     Если (*Entry == EosId)
1841       Возвращает LocalUserNum
1846 Возвращает INVALID_LOCAL_USER
```

<a id="sym-553824"></a>

## FUserManagerEOS::GetLocalUserNumFromEpicAccountId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1849 · function

```
int32 FUserManagerEOS::GetLocalUserNumFromEpicAccountId(const EOS_EpicAccountId & EpicAccountId) const
```

AST · строки 1849–1868

```
1851 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalUsers.GetMaxIndex(); LocalUserNum++)
1853   Если (LocalUsers.IsValidIndex(LocalUserNum))
1855     Объявляет — const FUniqueNetIdEOSPtr& Entry = LocalUsers[LocalUserNum].UniqueNetId;
1857     Если (Entry.IsValid())
1859       Если (Entry->GetEpicAccountId() == EpicAccountId)
1861         Возвращает LocalUserNum
1867 Возвращает INVALID_LOCAL_USER
```

<a id="sym-553825"></a>

## FUserManagerEOS::GetLocalUserNumFromProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1870 · function

```
int32 FUserManagerEOS::GetLocalUserNumFromProductUserId(const EOS_ProductUserId & ProductUserId) const
```

AST · строки 1870–1889

```
1872 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalUsers.GetMaxIndex(); LocalUserNum++)
1874   Если (LocalUsers.IsValidIndex(LocalUserNum))
1876     Объявляет — const FUniqueNetIdEOSPtr& Entry = LocalUsers[LocalUserNum].UniqueNetId;
1878     Если (Entry.IsValid())
1880       Если (Entry->GetProductUserId() == ProductUserId)
1882         Возвращает LocalUserNum
1888 Возвращает INVALID_LOCAL_USER
```

<a id="sym-553826"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1891 · function

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(const EOS_EpicAccountId & EpicAccountId) const
```

AST · строки 1891–1910

```
1893 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalUsers.GetMaxIndex(); LocalUserNum++)
1895   Если (LocalUsers.IsValidIndex(LocalUserNum))
1897     Объявляет — const FUniqueNetIdEOSPtr& Entry = LocalUsers[LocalUserNum].UniqueNetId;
1899     Если (Entry.IsValid())
1901       Если (Entry->GetEpicAccountId() == EpicAccountId)
1903         Возвращает Entry
1909 Возвращает nullptr
```

<a id="sym-553827"></a>

## FUserManagerEOS::GetLocalUniqueNetIdEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1912 · function

```
const FUniqueNetIdEOSPtr FUserManagerEOS::GetLocalUniqueNetIdEOS(const EOS_ProductUserId & ProductUserId) const
```

AST · строки 1912–1931

```
1914 Цикл — for (int32 LocalUserNum = 0; LocalUserNum < LocalUsers.GetMaxIndex(); LocalUserNum++)
1916   Если (LocalUsers.IsValidIndex(LocalUserNum))
1918     Объявляет — const FUniqueNetIdEOSPtr& Entry = LocalUsers[LocalUserNum].UniqueNetId;
1920     Если (Entry.IsValid())
1922       Если (Entry->GetProductUserId() == ProductUserId)
1924         Возвращает Entry
1930 Возвращает nullptr
```

<a id="sym-553828"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1933 · function

```
bool FUserManagerEOS::IsLocalUser(const FUniqueNetId & NetId) const
```

AST · строки 1933–1936

```
1935 Возвращает GetLocalUserNumFromUniqueNetId(NetId) != INVALID_LOCAL_USER
```

<a id="sym-553829"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1938 · function

```
bool FUserManagerEOS::IsLocalUser(const EOS_EpicAccountId & EpicAccountId) const
```

AST · строки 1938–1941

```
1940 Возвращает GetLocalUserNumFromEpicAccountId(EpicAccountId) != INVALID_LOCAL_USER
```

<a id="sym-553830"></a>

## FUserManagerEOS::IsLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1943 · function

```
bool FUserManagerEOS::IsLocalUser(const EOS_ProductUserId & ProductUserId) const
```

AST · строки 1943–1946

```
1945 Возвращает GetLocalUserNumFromProductUserId(ProductUserId) != INVALID_LOCAL_USER
```

<a id="sym-553831"></a>

## FUserManagerEOS::GetEpicAccountIdFromProductUserId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1958 · function

```
bool FUserManagerEOS::GetEpicAccountIdFromProductUserId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,EOS_EpicAccountId & OutEpicAccountId,FOnlineError & Error) const
```

AST · строки 1958–1986

```
1960 Объявляет — bool bResult = false;
1962 Объявляет — char EpicIdStr[EOS_CONNECT_EXTERNAL_ACCOUNT_ID_MAX_LENGTH+1];
1963 Объявляет — int32 EpicIdStrSize = sizeof(EpicIdStr);
1965 Объявляет — EOS_Connect_GetProductUserIdMappingOptions Options = { };
1966 Записывает в Options.ApiVersion значение 1
1967 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_GETPRODUCTUSERIDMAPPING_API_LATEST, 1)
1968 Записывает в Options.AccountIdType значение EOS_EExternalAccountType::EOS_EAT_EPIC
1969 Записывает в Options.LocalUserId значение GetLocalProductUserId(LocalUserNum)
1970 Записывает в Options.TargetProductUserId значение ProductUserId
1972 Объявляет — EOS_EResult Result = EOS_Connect_GetProductUserIdMapping(EOSSubsystem->ConnectHandle, &Options, EpicIdStr, &EpicIdStrSize);
1973 Если (Result == EOS_EResult::EOS_Success)
1975   Записывает в OutEpicAccountId значение EOS_EpicAccountId_FromString(EpicIdStr)
1976   Записывает в bResult значение true
1978 Иначе
1980   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FUserManagerEOS::GetEpicAccountIdFromProductUserId] EOS_Connect_GetProductUserIdMapping not successful for ProductUserId (%s). Finished with EOS_EResult %s"), *LexToString(ProductUserId), *LexToString(Result))
1982   Записывает в Error значение FOnlineError(LexToString(Result))
1985 Возвращает bResult
```

<a id="sym-553832"></a>

## FUserManagerEOS::ResolveUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1988 · function

```
void FUserManagerEOS::ResolveUniqueNetId(int32 LocalUserNum,const EOS_ProductUserId & ProductUserId,const FResolveUniqueNetIdCallback & Callback) const
```

AST · строки 1988–1997

```
1990 Объявляет — TArray<EOS_ProductUserId> ProductUserIds = { const_cast<EOS_ProductUserId>(ProductUserId) };
1992 Объявляет — FResolveUniqueNetIdsCallback GroupCallback = [ProductUserId, OriginalCallback = Callback](TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error) { OriginalCallback(ResolvedUniqueNetIds[ProductUserId], Error); };
1996 Вызывает ResolveUniqueNetIds(LocalUserNum, ProductUserIds, GroupCallback)
```

<a id="sym-553833"></a>

## FUserManagerEOS::ResolveUniqueNetId::__anon2870e03a1d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1992 · function

```
FUserManagerEOS::ResolveUniqueNetId::__anon2870e03a1d02(TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error)
```

Лямбда AST · строки 1992–1994

```
1992 Захват лямбды — [ProductUserId, OriginalCallback = Callback]
1993 Вызывает OriginalCallback(ResolvedUniqueNetIds[ProductUserId], Error)
```

<a id="sym-553834"></a>

## FUserManagerEOS::ResolveUniqueNetIds

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 1999 · function

```
void FUserManagerEOS::ResolveUniqueNetIds(int32 LocalUserNum,const TArray<EOS_ProductUserId> & ProductUserIds,const FResolveUniqueNetIdsCallback & Callback) const
```

AST · строки 1999–2066

```
2001 Объявляет — TMap<EOS_ProductUserId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds;
2002 Объявляет — TArray<EOS_ProductUserId> ProductUserIdsToResolve;
2004 Объявляет — FOnlineError Error;
2006 Перебор — for (const EOS_ProductUserId& ProductUserId : ProductUserIds)
2008   Объявляет — EOS_EpicAccountId EpicAccountId;
2011   Если (GetEpicAccountIdFromProductUserId(LocalUserNum, ProductUserId, EpicAccountId, Error))
2013     Объявляет — const FUniqueNetIdEOSRef UniqueNetId = FUniqueNetIdEOSRegistry::FindOrAdd(EpicAccountId, ProductUserId);
2015     Вызывает ResolvedUniqueNetIds.Add(ProductUserId, UniqueNetId)
2017   Иначе
2020     Вызывает ProductUserIdsToResolve.Add(ProductUserId)
2024 Если (!ProductUserIdsToResolve.IsEmpty())
2026   Объявляет — EOS_Connect_QueryProductUserIdMappingsOptions QueryProductUserIdMappingsOptions = {};
2027   Записывает в QueryProductUserIdMappingsOptions.ApiVersion значение 2
2028   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_QUERYPRODUCTUSERIDMAPPINGS_API_LATEST, 2)
2029   Записывает в QueryProductUserIdMappingsOptions.LocalUserId значение EOSSubsystem->UserManager->GetLocalProductUserId(0)
2030   Записывает в QueryProductUserIdMappingsOptions.ProductUserIds значение ProductUserIdsToResolve.GetData()
2031   Записывает в QueryProductUserIdMappingsOptions.ProductUserIdCount значение ProductUserIdsToResolve.Num()
2033   Объявляет — FConnectQueryProductUserIdMappingsCallback* CallbackObj = new FConnectQueryProductUserIdMappingsCallback(FUserManagerEOSConstWeakPtr(AsShared()));
2034   Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum, ProductUserIdsToResolve, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds), Callback, Error](const EOS_Connect_QueryProductUserIdMappingsCallbackInfo* Data) mutable { if (Data->ResultCode != EOS_EResult::EOS_Success) { Error = FOnlineError(LexToString(Data->ResultCode)); UE_LOG_ONLINE(Verbose, TEXT("[FUserManagerEOS::ResolveUniqueNetIds] EOS_Connect_QueryProductUserIdMappings not successful for user (%s). Finished with EOS_EResult %s."), *LexToString(Data->LocalUserId), *LexToString(Data->ResultCode)); } for (const EOS_ProductUserId& ProductUserId : ProductUserIdsToResolve) { EOS_EpicAccountId EpicAccountId = nullptr; GetEpicAccountIdFromProductUserId(LocalUserNum, ProductUserId, EpicAccountId, Error); const FUniqueNetIdEOSRef UniqueNetId = FUniqueNetIdEOSRegistry::FindOrAdd(EpicAccountId, ProductUserId); ResolvedUniqueNetIds.Add(ProductUserId, UniqueNetId); } Callback(ResolvedUniqueNetIds, Error); }
2057   Вызывает EOS_Connect_QueryProductUserIdMappings(EOSSubsystem->ConnectHandle, &QueryProductUserIdMappingsOptions, CallbackObj, CallbackObj->GetCallbackPtr())
2059 Иначе
2061   Вызывает EOSSubsystem->ExecuteNextTick([Callback, ResolvedUniqueNetIds, Error]() { Callback(ResolvedUniqueNetIds, Error); })
```

<a id="sym-553835"></a>

## FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a1e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2035 · function

```
FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a1e02(const EOS_Connect_QueryProductUserIdMappingsCallbackInfo* Data)
```

Лямбда AST · строки 2035–2055

```
2034 Захват лямбды — [this, LocalUserNum, ProductUserIdsToResolve, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds), Callback, Error]
2036 Если (Data->ResultCode != EOS_EResult::EOS_Success)
2038   Записывает в Error значение FOnlineError(LexToString(Data->ResultCode))
2040   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FUserManagerEOS::ResolveUniqueNetIds] EOS_Connect_QueryProductUserIdMappings not successful for user (%s). Finished with EOS_EResult %s."), *LexToString(Data->LocalUserId), *LexToString(Data->ResultCode))
2043 Перебор — for (const EOS_ProductUserId& ProductUserId : ProductUserIdsToResolve)
2045   Объявляет — EOS_EpicAccountId EpicAccountId = nullptr;
2047   Вызывает GetEpicAccountIdFromProductUserId(LocalUserNum, ProductUserId, EpicAccountId, Error)
2049   Объявляет — const FUniqueNetIdEOSRef UniqueNetId = FUniqueNetIdEOSRegistry::FindOrAdd(EpicAccountId, ProductUserId);
2051   Вызывает ResolvedUniqueNetIds.Add(ProductUserId, UniqueNetId)
2054 Вызывает Callback(ResolvedUniqueNetIds, Error)
```

<a id="sym-553836"></a>

## FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a1f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2062 · function

```
FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a1f02()
```

Лямбда AST · строки 2062–2064

```
2061 Захват лямбды — [Callback, ResolvedUniqueNetIds, Error]
2063 Вызывает Callback(ResolvedUniqueNetIds, Error)
```

<a id="sym-553837"></a>

## FUserManagerEOS::ResolveUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2068 · function

```
void FUserManagerEOS::ResolveUniqueNetId(int32 LocalUserNum,const EOS_EpicAccountId & EpicAccountId,const FResolveUniqueNetIdCallback & Callback)
```

AST · строки 2068–2083

```
2070 Объявляет — const FResolveEpicAccountIdsCallback GroupCallback = [LocalUserNum, EpicAccountId, OriginalCallback = Callback](bool bWasSuccessful, TMap<EOS_EpicAccountId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error) { if (bWasSuccessful) { OriginalCallback(ResolvedUniqueNetIds[EpicAccountId], Error); } else { UE_LOG_ONLINE(Error, TEXT("Unable to ResolveUniqueNetId for %d  %s"), LocalUserNum, *Error.ToLogString()); OriginalCallback(FUniqueNetIdEOS::EmptyId(), Error); } };
2082 Вызывает ResolveUniqueNetIds(LocalUserNum, { EpicAccountId }, GroupCallback)
```

<a id="sym-553838"></a>

## FUserManagerEOS::ResolveUniqueNetId::__anon2870e03a2002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2070 · function

```
FUserManagerEOS::ResolveUniqueNetId::__anon2870e03a2002(bool bWasSuccessful, TMap<EOS_EpicAccountId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error)
```

Лямбда AST · строки 2070–2080

```
2070 Захват лямбды — [LocalUserNum, EpicAccountId, OriginalCallback = Callback]
2071 Если (bWasSuccessful)
2073   Вызывает OriginalCallback(ResolvedUniqueNetIds[EpicAccountId], Error)
2075 Иначе
2077   Вызывает UE_LOG_ONLINE(Error, TEXT("Unable to ResolveUniqueNetId for %d  %s"), LocalUserNum, *Error.ToLogString())
2078   Вызывает OriginalCallback(FUniqueNetIdEOS::EmptyId(), Error)
```

<a id="sym-553839"></a>

## FUserManagerEOS::ResolveUniqueNetIds

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2085 · function

```
void FUserManagerEOS::ResolveUniqueNetIds(int32 LocalUserNum,const TArray<EOS_EpicAccountId> & EpicAccountIds,const FResolveEpicAccountIdsCallback & Callback)
```

AST · строки 2085–2135

```
2087 Объявляет — TMap<EOS_EpicAccountId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds;
2088 Объявляет — TArray<FString> EpicAccountIdsToResolve;
2090 Перебор — for (const EOS_EpicAccountId& EpicAccountId : EpicAccountIds)
2092   Если (ensure(EOS_EpicAccountId_IsValid(EpicAccountId) == EOS_TRUE))
2095     Если (FUniqueNetIdEOSPtr UniqueNetId = FUniqueNetIdEOSRegistry::Find(EpicAccountId))
2097       Вызывает ResolvedUniqueNetIds.Add(EpicAccountId, UniqueNetId.ToSharedRef())
2099     Иначе
2102       Вызывает EpicAccountIdsToResolve.Add(LexToString(EpicAccountId))
2107 Если (!EpicAccountIdsToResolve.IsEmpty())
2109   Вызывает QueryExternalIdMappings(*GetLocalUniqueNetIdEOS(LocalUserNum), FExternalIdQueryOptions(TEXT("Epic"), false), EpicAccountIdsToResolve, FOnQueryExternalIdMappingsComplete::CreateLambda([this, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds), Callback](bool bWasSuccessful, const FUniqueNetId& UserId, const FExternalIdQueryOptions& QueryOptions, const TArray<FString>& ExternalIds, const FString& Error) mutable { if (bWasSuccessful) { for (const FString& ExternalId : ExternalIds) { EOS_EpicAccountId AccountId; LexFromString(AccountId, *ExternalId); if (EOS_EpicAccountId_IsValid(AccountId) == EOS_TRUE) { ResolvedUniqueNetIds.Add(AccountId, FUniqueNetIdEOSRegistry::FindChecked(AccountId)); } } } Callback(bWasSuccessful, ResolvedUniqueNetIds, FOnlineError(Error)); }))
2128 Иначе
2130   Вызывает EOSSubsystem->ExecuteNextTick([Callback, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds)]() { Callback(true, ResolvedUniqueNetIds, FOnlineError(EOnlineErrorResult::InvalidCreds)); })
```

<a id="sym-553840"></a>

## FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a2102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2110 · function

```
FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a2102(bool bWasSuccessful, const FUniqueNetId& UserId, const FExternalIdQueryOptions& QueryOptions, const TArray<FString>& ExternalIds, const FString& Error)
```

Лямбда AST · строки 2110–2126

```
2109 Захват лямбды — [this, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds), Callback]
2111 Если (bWasSuccessful)
2113   Перебор — for (const FString& ExternalId : ExternalIds)
2115     Объявляет — EOS_EpicAccountId AccountId;
2116     Вызывает LexFromString(AccountId, *ExternalId)
2118     Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_TRUE)
2120       Вызывает ResolvedUniqueNetIds.Add(AccountId, FUniqueNetIdEOSRegistry::FindChecked(AccountId))
2125 Вызывает Callback(bWasSuccessful, ResolvedUniqueNetIds, FOnlineError(Error))
```

<a id="sym-553841"></a>

## FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a2202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2131 · function

```
FUserManagerEOS::ResolveUniqueNetIds::__anon2870e03a2202()
```

Лямбда AST · строки 2131–2133

```
2130 Захват лямбды — [Callback, ResolvedUniqueNetIds = MoveTemp(ResolvedUniqueNetIds)]
2132 Вызывает Callback(true, ResolvedUniqueNetIds, FOnlineError(EOnlineErrorResult::InvalidCreds))
```

<a id="sym-553842"></a>

## FUserManagerEOS::GetLocalOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2137 · function

```
FOnlineUserPtr FUserManagerEOS::GetLocalOnlineUser(int32 LocalUserNum) const
```

AST · строки 2137–2152

```
2139 Объявляет — FOnlineUserPtr OnlineUser;
2141 Если (LocalUsers.IsValidIndex(LocalUserNum))
2143   Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[LocalUserNum];
2145   Если (LocalUser.UserOnlineAccount.IsValid())
2147     Записывает в OnlineUser значение LocalUser.UserOnlineAccount
2151 Возвращает OnlineUser
```

<a id="sym-553843"></a>

## FUserManagerEOS::GetOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2154 · function

```
FOnlineUserPtr FUserManagerEOS::GetOnlineUser(EOS_ProductUserId UserId) const
```

AST · строки 2154–2172

```
2156 Объявляет — FOnlineUserPtr OnlineUser;
2158 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
2160   Если (LocalUsers.IsValidIndex(Index))
2162     Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[Index];
2164     Если (LocalUser.UniqueNetId->GetProductUserId() == UserId && LocalUser.UserOnlineAccount.IsValid())
2166       Записывает в OnlineUser значение LocalUser.UserOnlineAccount
2171 Возвращает OnlineUser
```

<a id="sym-553844"></a>

## FUserManagerEOS::GetOnlineUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2174 · function

```
FOnlineUserPtr FUserManagerEOS::GetOnlineUser(EOS_EpicAccountId AccountId) const
```

AST · строки 2174–2192

```
2176 Объявляет — FOnlineUserPtr OnlineUser;
2178 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
2180   Если (LocalUsers.IsValidIndex(Index))
2182     Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[Index];
2184     Если (LocalUser.UniqueNetId->GetEpicAccountId() == AccountId && LocalUser.UserOnlineAccount.IsValid())
2186       Записывает в OnlineUser значение LocalUser.UserOnlineAccount
2191 Возвращает OnlineUser
```

<a id="sym-553845"></a>

## FUserManagerEOS::AddLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2194 · function

```
FLocalUserEOS & FUserManagerEOS::AddLocalUser(int32 LocalUserNum)
```

Границы Ctags · строки 2194–2209

```
2197 Если (DefaultLocalUser == INVALID_LOCAL_USER)
2199   Записывает в DefaultLocalUser значение LocalUserNum
2203 Если (!LocalUsers.IsValidIndex(LocalUserNum))
2205   Вызывает LocalUsers.Insert(LocalUserNum, FLocalUserEOS())
2208 Возвращает GetLocalUserChecked(LocalUserNum)
```

<a id="sym-553846"></a>

## FUserManagerEOS::RemoveLocalUser

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2211 · function

```
void FUserManagerEOS::RemoveLocalUser(int32 LocalUserNum)
```

AST · строки 2211–2236

```
2213 Если (LocalUsers.IsValidIndex(LocalUserNum))
2215   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
2217   Если (LocalUser.UniqueNetId.IsValid())
2219     Вызывает EOSSubsystem->ReleaseVoiceChatUserInterface(*LocalUser.UniqueNetId)
2222   Перебор — for (const ReadUserListInfo& CachedInfo : LocalUser.CachedReadUserListInfo)
2224     Вызывает CachedInfo.ExecuteDelegateIfBound(false, TEXT("User has been removed"))
2226   Вызывает LocalUser.CachedReadUserListInfo.Empty()
2228   Вызывает LocalUsers.RemoveAt(LocalUserNum)
2232 Если (LocalUserNum == DefaultLocalUser)
2234   Записывает в DefaultLocalUser значение INVALID_LOCAL_USER
```

<a id="sym-553847"></a>

## FUserManagerEOS::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2238 · function

```
FUniqueNetIdPtr FUserManagerEOS::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

Возвращает результат FUniqueNetIdEOSRegistry::FindOrAdd с аргументами Bytes, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2238–2241

```
2240 Возвращает FUniqueNetIdEOSRegistry::FindOrAdd(Bytes, Size)
```

<a id="sym-553848"></a>

## FUserManagerEOS::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2243 · function

```
FUniqueNetIdPtr FUserManagerEOS::CreateUniquePlayerId(const FString & InStr)
```

Возвращает результат FUniqueNetIdEOSRegistry::FindOrAdd с аргументами InStr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2243–2246

```
2245 Возвращает FUniqueNetIdEOSRegistry::FindOrAdd(InStr)
```

<a id="sym-553849"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2248 · function

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(int32 LocalUserNum) const
```

AST · строки 2248–2256

```
2250 Объявляет — FUniqueNetIdEOSPtr UserId = GetLocalUniqueNetIdEOS(LocalUserNum);
2251 Если (UserId.IsValid())
2253   Возвращает GetLoginStatus(*UserId)
2255 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-553850"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2258 · function

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(const FUniqueNetIdEOS & UserId) const
```

AST · строки 2258–2301

```
2260 Объявляет — FEOSSettings Settings = UEOSSettings::GetSettings();
2262 Если (!Settings.bUseEAS)
2264   Объявляет — const EOS_ProductUserId ProductUserId = UserId.GetProductUserId();
2265   Если (ProductUserId == nullptr)
2267     Возвращает ELoginStatus::NotLoggedIn
2269   Объявляет — EOS_ELoginStatus LoginStatus = EOS_Connect_GetLoginStatus(EOSSubsystem->ConnectHandle, ProductUserId);
2272   Если (LoginStatus == EOS_ELoginStatus::EOS_LS_LoggedIn)
2274     Возвращает ELoginStatus::LoggedIn
2276   Иначе
2278     Возвращает ELoginStatus::NotLoggedIn
2282 Объявляет — const EOS_EpicAccountId AccountId = UserId.GetEpicAccountId();
2283 Если (AccountId == nullptr)
2285   Возвращает ELoginStatus::NotLoggedIn
2288 Объявляет — EOS_ELoginStatus LoginStatus = EOS_Auth_GetLoginStatus(EOSSubsystem->AuthHandle, AccountId);
2289 Выбор ветви — switch (LoginStatus)
2291   Ветка EOS_ELoginStatus::EOS_LS_LoggedIn
2293     Возвращает ELoginStatus::LoggedIn
2295   Ветка EOS_ELoginStatus::EOS_LS_UsingLocalProfile
2297     Возвращает ELoginStatus::UsingLocalProfile
2300 Возвращает ELoginStatus::NotLoggedIn
```

<a id="sym-553851"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2303 · function

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(const FUniqueNetId & UserId) const
```

AST · строки 2303–2307

```
2305 Объявляет — const FUniqueNetIdEOS& EosId = FUniqueNetIdEOS::Cast(UserId);
2306 Возвращает GetLoginStatus(EosId)
```

<a id="sym-553852"></a>

## FUserManagerEOS::GetPlayerNickname

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2309 · function

```
FString FUserManagerEOS::GetPlayerNickname(int32 LocalUserNum) const
```

AST · строки 2309–2318

```
2311 Объявляет — const FUniqueNetIdEOSPtr UserId = GetLocalUniqueNetIdEOS(LocalUserNum);
2312 Если (UserId.IsValid())
2314   Возвращает GetPlayerNickname(*UserId)
2317 Возвращает FString()
```

<a id="sym-553853"></a>

## FUserManagerEOS::GetPlayerNickname

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2320 · function

```
FString FUserManagerEOS::GetPlayerNickname(const FUniqueNetId & UserId) const
```

AST · строки 2320–2335

```
2323 Объявляет — const TSharedPtr<FUserOnlineAccount> LocalUserAccount = GetUserAccount(UserId);
2324 Если (LocalUserAccount.IsValid())
2326   Возвращает LocalUserAccount->GetDisplayName()
2329 Если (const FOnlineUserEOSRef* RemoteUserRef = UniqueNetIdToUserRefMap.Find(UserId.AsShared()))
2331   Возвращает RemoteUserRef->Get().GetDisplayName()
2334 Возвращает FString()
```

<a id="sym-553854"></a>

## FUserManagerEOS::GetAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2337 · function

```
FString FUserManagerEOS::GetAuthToken(int32 LocalUserNum) const
```

AST · строки 2337–2360

```
2339 Объявляет — const EOS_EpicAccountId AccountId = GetLocalEpicAccountId(LocalUserNum);
2341 Объявляет — EOS_Auth_Token* AuthToken = nullptr;
2342 Объявляет — EOS_Auth_CopyUserAuthTokenOptions CopyOptions = { };
2343 Записывает в CopyOptions.ApiVersion значение 1
2344 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_AUTH_COPYUSERAUTHTOKEN_API_LATEST, 1)
2346 Объявляет — const EOS_EResult CopyResult = EOS_Auth_CopyUserAuthToken(EOSSubsystem->AuthHandle, &CopyOptions, AccountId, &AuthToken);
2347 Если (CopyResult == EOS_EResult::EOS_Success)
2349   Объявляет — const FString AuthTokenStr(UTF8_TO_TCHAR(AuthToken->AccessToken));
2350   Вызывает EOS_Auth_Token_Release(AuthToken)
2352   Возвращает AuthTokenStr
2354 Иначе
2356   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FUserManagerEOS::GetAuthToken] EOS_Auth_CopyUserAuthToken failed with EOS result code (%s) for user (%d)"), *LexToString(CopyResult), LocalUserNum)
2359 Возвращает FString()
```

<a id="sym-553855"></a>

## FUserManagerEOS::RevokeAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2362 · function

```
void FUserManagerEOS::RevokeAuthToken(const FUniqueNetId & LocalUserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

AST · строки 2362–2365

```
2364 Вызывает Delegate.ExecuteIfBound(LocalUserId, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-553856"></a>

## FUserManagerEOS::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2367 · function

```
FPlatformUserId FUserManagerEOS::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

AST · строки 2367–2370

```
2369 Возвращает GetPlatformUserIdFromLocalUserNum(GetLocalUserNumFromUniqueNetId(UniqueNetId))
```

<a id="sym-553857"></a>

## FUserManagerEOS::GetLinkedAccountAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2372 · function

```
void FUserManagerEOS::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString &,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

AST · строки 2372–2377

```
2374 Объявляет — FExternalAuthToken ExternalToken;
2375 Записывает в ExternalToken.TokenString значение GetAuthToken(LocalUserNum)
2376 Вызывает Delegate.ExecuteIfBound(LocalUserNum, ExternalToken.IsValid(), ExternalToken)
```

<a id="sym-553858"></a>

## FUserManagerEOS::GetUserPrivilege

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2379 · function

```
void FUserManagerEOS::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI)
```

AST · строки 2379–2382

```
2381 Вызывает Delegate.ExecuteIfBound(UserId, Privilege, (uint32)EPrivilegeResults::NoFailures)
```

<a id="sym-553859"></a>

## FUserManagerEOS::GetAuthType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2384 · function

```
FString FUserManagerEOS::GetAuthType() const
```

Возвращает результат TEXT с аргументами "epic". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2384–2387

```
2386 Возвращает TEXT("epic")
```

<a id="sym-553860"></a>

## FUserManagerEOS::ShowLoginUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2391 · function

```
bool FUserManagerEOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate)
```

AST · строки 2391–2397

```
2393 Объявляет — FPlatformEOSHelpersPtr EOSHelpers = EOSSubsystem->GetEOSHelpers();
2394 Вызывает EOSHelpers->PlatformTriggerLoginUI(EOSSubsystem, ControllerIndex, bShowOnlineOnly, bShowSkipButton, Delegate)
2396 Возвращает true
```

<a id="sym-553861"></a>

## FUserManagerEOS::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2399 · function

```
bool FUserManagerEOS::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate)
```

AST · строки 2399–2409

```
2401 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowAccountCreationUI] This method is not implemented."))
2403 Вызывает EOSSubsystem->ExecuteNextTick([ControllerIndex, Delegate]() { Delegate.ExecuteIfBound(ControllerIndex, FOnlineAccountCredentials(), FOnlineError(EOnlineErrorResult::NotImplemented)); })
2408 Возвращает true
```

<a id="sym-553862"></a>

## FUserManagerEOS::ShowAccountCreationUI::__anon2870e03a2302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2404 · function

```
FUserManagerEOS::ShowAccountCreationUI::__anon2870e03a2302()
```

Лямбда AST · строки 2404–2406

```
2403 Захват лямбды — [ControllerIndex, Delegate]
2405 Вызывает Delegate.ExecuteIfBound(ControllerIndex, FOnlineAccountCredentials(), FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-553863"></a>

## FUserManagerEOS::ShowFriendsUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2413 · function

```
bool FUserManagerEOS::ShowFriendsUI(int32 LocalUserNum)
```

AST · строки 2413–2436

```
2415 Объявляет — EOS_UI_ShowFriendsOptions Options = {};
2416 Записывает в Options.ApiVersion значение 1
2417 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_UI_SHOWFRIENDS_API_LATEST, 1)
2418 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
2420 Объявляет — FOnShowFriendsCallback* CallbackObj = new FOnShowFriendsCallback(AsWeak());
2421 Записывает в CallbackObj->CallbackLambda значение [](const EOS_UI_ShowFriendsCallbackInfo* Data) { if (Data->ResultCode == EOS_EResult::EOS_Success) { UE_LOG_ONLINE_EXTERNALUI(VeryVerbose, TEXT("[FUserManagerEOS::ShowFriendsUI] EOS_UI_ShowFriends was successful.")); } else { UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowFriendsUI] EOS_UI_ShowFriends was not successful. Finished with error %s"), *LexToString(Data->ResultCode)); } }
2433 Вызывает EOS_UI_ShowFriends(EOSSubsystem->UIHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
2435 Возвращает true
```

<a id="sym-553864"></a>

## FUserManagerEOS::ShowFriendsUI::__anon2870e03a2402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2422 · function

```
FUserManagerEOS::ShowFriendsUI::__anon2870e03a2402(const EOS_UI_ShowFriendsCallbackInfo* Data)
```

Лямбда AST · строки 2422–2431

```
2421 Захват лямбды — []
2423 Если (Data->ResultCode == EOS_EResult::EOS_Success)
2425   Вызывает UE_LOG_ONLINE_EXTERNALUI(VeryVerbose, TEXT("[FUserManagerEOS::ShowFriendsUI] EOS_UI_ShowFriends was successful."))
2427 Иначе
2429   Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowFriendsUI] EOS_UI_ShowFriends was not successful. Finished with error %s"), *LexToString(Data->ResultCode))
```

<a id="sym-553865"></a>

## FUserManagerEOS::ShowInviteUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2439 · function

```
bool FUserManagerEOS::ShowInviteUI(int32 LocalUserNum,FName SessionName)
```

AST · строки 2439–2444

```
2441 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowInviteUI] This method is not implemented."))
2443 Возвращает false
```

<a id="sym-553866"></a>

## FUserManagerEOS::ShowAchievementsUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2446 · function

```
bool FUserManagerEOS::ShowAchievementsUI(int32 LocalUserNum)
```

AST · строки 2446–2451

```
2448 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowAchievementsUI] This method is not implemented."))
2450 Возвращает false
```

<a id="sym-553867"></a>

## FUserManagerEOS::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2453 · function

```
bool FUserManagerEOS::ShowLeaderboardUI(const FString & LeaderboardName)
```

AST · строки 2453–2458

```
2455 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowLeaderboardUI] This method is not implemented."))
2457 Возвращает false
```

<a id="sym-553868"></a>

## FUserManagerEOS::ShowWebURL

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2460 · function

```
bool FUserManagerEOS::ShowWebURL(const FString & Url,const FShowWebUrlParams & ShowParams,const FOnShowWebUrlClosedDelegate & Delegate)
```

AST · строки 2460–2473

```
2462 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowWebURL] This method is not implemented."))
2464 Если (Delegate.IsBound())
2466   Вызывает EOSSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(FString()); })
2470   Возвращает true
2472 Возвращает false
```

<a id="sym-553869"></a>

## FUserManagerEOS::ShowWebURL::__anon2870e03a2502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2467 · function

```
FUserManagerEOS::ShowWebURL::__anon2870e03a2502()
```

Лямбда AST · строки 2467–2469

```
2466 Захват лямбды — [Delegate]
2468 Вызывает Delegate.ExecuteIfBound(FString())
```

<a id="sym-553870"></a>

## FUserManagerEOS::CloseWebURL

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2475 · function

```
bool FUserManagerEOS::CloseWebURL()
```

AST · строки 2475–2480

```
2477 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::CloseWebURL] This method is not implemented."))
2479 Возвращает false
```

<a id="sym-553871"></a>

## FUserManagerEOS::ShowProfileUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2482 · function

```
bool FUserManagerEOS::ShowProfileUI(const FUniqueNetId & Requestor,const FUniqueNetId & Requestee,const FOnProfileUIClosedDelegate & Delegate)
```

AST · строки 2482–2495

```
2484 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowProfileUI] This method is not implemented."))
2486 Если (Delegate.IsBound())
2488   Вызывает EOSSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(); })
2492   Возвращает true
2494 Возвращает false
```

<a id="sym-553872"></a>

## FUserManagerEOS::ShowProfileUI::__anon2870e03a2602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2489 · function

```
FUserManagerEOS::ShowProfileUI::__anon2870e03a2602()
```

Лямбда AST · строки 2489–2491

```
2488 Захват лямбды — [Delegate]
2490 Вызывает Delegate.ExecuteIfBound()
```

<a id="sym-553873"></a>

## FUserManagerEOS::ShowAccountUpgradeUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2497 · function

```
bool FUserManagerEOS::ShowAccountUpgradeUI(const FUniqueNetId & UniqueId)
```

AST · строки 2497–2502

```
2499 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowAccountUpgradeUI] This method is not implemented."))
2501 Возвращает false
```

<a id="sym-553874"></a>

## FUserManagerEOS::ShowStoreUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2504 · function

```
bool FUserManagerEOS::ShowStoreUI(int32 LocalUserNum,const FShowStoreParams & ShowParams,const FOnShowStoreUIClosedDelegate & Delegate)
```

AST · строки 2504–2517

```
2506 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowStoreUI] This method is not implemented."))
2508 Если (Delegate.IsBound())
2510   Вызывает EOSSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(false); })
2514   Возвращает true
2516 Возвращает false
```

<a id="sym-553875"></a>

## FUserManagerEOS::ShowStoreUI::__anon2870e03a2702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2511 · function

```
FUserManagerEOS::ShowStoreUI::__anon2870e03a2702()
```

Лямбда AST · строки 2511–2513

```
2510 Захват лямбды — [Delegate]
2512 Вызывает Delegate.ExecuteIfBound(false)
```

<a id="sym-553876"></a>

## FUserManagerEOS::ShowSendMessageUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2519 · function

```
bool FUserManagerEOS::ShowSendMessageUI(int32 LocalUserNum,const FShowSendMessageParams & ShowParams,const FOnShowSendMessageUIClosedDelegate & Delegate)
```

AST · строки 2519–2532

```
2521 Вызывает UE_LOG_ONLINE_EXTERNALUI(Warning, TEXT("[FUserManagerEOS::ShowSendMessageUI] This method is not implemented."))
2523 Если (Delegate.IsBound())
2525   Вызывает EOSSubsystem->ExecuteNextTick([Delegate]() { Delegate.ExecuteIfBound(false); })
2529   Возвращает true
2531 Возвращает false
```

<a id="sym-553877"></a>

## FUserManagerEOS::ShowSendMessageUI::__anon2870e03a2802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2526 · function

```
FUserManagerEOS::ShowSendMessageUI::__anon2870e03a2802()
```

Лямбда AST · строки 2526–2528

```
2525 Захват лямбды — [Delegate]
2527 Вызывает Delegate.ExecuteIfBound(false)
```

<a id="sym-553878"></a>

## FUserManagerEOS::FriendStatusChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2538 · function

```
void FUserManagerEOS::FriendStatusChanged(const EOS_Friends_OnFriendsUpdateInfo * Data)
```

AST · строки 2538–2561

```
2540 Если (IsLocalUser(Data->LocalUserId))
2542   Объявляет — const int32 LocalUserNum = GetLocalUserNumFromEpicAccountId(Data->LocalUserId);
2545   Объявляет — FUniqueNetIdEOSPtr NetId = FUniqueNetIdEOSRegistry::Find(Data->TargetUserId);
2546   Объявляет — bool bIsNetIdRegistered = NetId.IsValid() ? UniqueNetIdToUserRefMap.Contains(NetId.ToSharedRef()) : false;
2547   Если (!bIsNetIdRegistered)
2549     Объявляет — FRemoteUserProcessedCallback Callback = [this, LocalUserId = Data->LocalUserId, TargetUserId = Data->TargetUserId, PreviousStatus = Data->PreviousStatus, CurrentStatus = Data->CurrentStatus](bool bWasSuccessful, FUniqueNetIdEOSRef RemotePlayerNetId, const FString& ErrorStr) { FriendStatusChangedImpl(LocalUserId, TargetUserId, PreviousStatus, CurrentStatus); };
2554     Вызывает AddRemotePlayer(LocalUserNum, Data->TargetUserId, Callback)
2556   Иначе
2558     Вызывает FriendStatusChangedImpl(Data->LocalUserId, Data->TargetUserId, Data->PreviousStatus, Data->CurrentStatus)
```

<a id="sym-553879"></a>

## FUserManagerEOS::FriendStatusChanged::__anon2870e03a2902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2550 · function

```
FUserManagerEOS::FriendStatusChanged::__anon2870e03a2902(bool bWasSuccessful, FUniqueNetIdEOSRef RemotePlayerNetId, const FString& ErrorStr)
```

Лямбда AST · строки 2550–2552

```
2549 Захват лямбды — [this, LocalUserId = Data->LocalUserId, TargetUserId = Data->TargetUserId, PreviousStatus = Data->PreviousStatus, CurrentStatus = Data->CurrentStatus]
2551 Вызывает FriendStatusChangedImpl(LocalUserId, TargetUserId, PreviousStatus, CurrentStatus)
```

<a id="sym-553880"></a>

## FUserManagerEOS::FriendStatusChangedImpl

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2563 · function

```
void FUserManagerEOS::FriendStatusChangedImpl(EOS_EpicAccountId LocalUserId,EOS_EpicAccountId TargetUserId,EOS_EFriendsStatus PreviousStatus,EOS_EFriendsStatus CurrentStatus)
```

AST · строки 2563–2643

```
2565 Объявляет — const int32 LocalUserNum = GetLocalUserNumFromEpicAccountId(LocalUserId);
2567 Объявляет — FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList;
2568 Если (!FriendsListPtr.IsValid())
2570   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("FriendStatusChangedImpl: Friend list still has not been queried for local user [%d]. Friends status change event will be dropped."), LocalUserNum)
2571   Завершает вызов без значения
2574 Объявляет — const FUniqueNetIdEOSRef LocalEOSID = GetLocalUserChecked(LocalUserNum).UniqueNetId.ToSharedRef();
2575 Объявляет — const FUniqueNetIdEOSRef& FriendEOSId = FUniqueNetIdEOSRegistry::FindChecked(TargetUserId);
2577 Выбор ветви — switch (CurrentStatus)
2579   Ветка EOS_EFriendsStatus::EOS_FS_NotFriends
2582     Объявляет — FOnlineFriendEOSPtr Friend = FriendsListPtr->GetByNetId(FriendEOSId);
2583     Если (Friend.IsValid())
2585       Вызывает FriendsListPtr->Remove(FriendEOSId, Friend.ToSharedRef())
2586       Вызывает Friend->SetInviteStatus(EInviteStatus::Unknown)
2588       Если (PreviousStatus == EOS_EFriendsStatus::EOS_FS_Friends)
2590         Вызывает TriggerOnFriendRemovedDelegates(*LocalEOSID, *FriendEOSId)
2592       Иначе
2592         Если (PreviousStatus == EOS_EFriendsStatus::EOS_FS_InviteSent || PreviousStatus == EOS_EFriendsStatus::EOS_FS_InviteReceived)
2594           Вызывает TriggerOnInviteRejectedDelegates(*LocalEOSID, *FriendEOSId)
2597     Иначе
2599       Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("Friend status notification received for user [%d], but remote user [%s] was not previously registered as a friend"), LocalUserNum, *FriendEOSId->ToString())
2602     Выходит из ближайшего цикла или switch — break;
2604   Ветка EOS_EFriendsStatus::EOS_FS_InviteSent
2607     Вызывает check(PreviousStatus == EOS_EFriendsStatus::EOS_FS_NotFriends)
2609     Объявляет — FOnlineFriendEOSRef FriendRef = AddFriend(LocalUserNum, *FriendEOSId);
2611     Вызывает FriendRef->SetInviteStatus(EInviteStatus::PendingOutbound)
2612     Вызывает TriggerOnOutgoingInviteSentDelegates(LocalUserNum)
2614     Выходит из ближайшего цикла или switch — break;
2616   Ветка EOS_EFriendsStatus::EOS_FS_InviteReceived
2619     Вызывает check(PreviousStatus == EOS_EFriendsStatus::EOS_FS_NotFriends)
2621     Объявляет — FOnlineFriendEOSRef FriendRef = AddFriend(LocalUserNum, *FriendEOSId);
2623     Вызывает FriendRef->SetInviteStatus(EInviteStatus::PendingInbound)
2624     Вызывает TriggerOnInviteReceivedDelegates(*LocalEOSID, *FriendEOSId)
2626     Выходит из ближайшего цикла или switch — break;
2628   Ветка EOS_EFriendsStatus::EOS_FS_Friends
2630     Объявляет — FOnlineFriendEOSRef FriendRef = AddFriend(LocalUserNum, *FriendEOSId);
2632     Вызывает FriendRef->SetInviteStatus(EInviteStatus::Accepted)
2633     Вызывает TriggerOnInviteAcceptedDelegates(*LocalEOSID, *FriendEOSId)
2635     Выходит из ближайшего цикла или switch — break;
2637   Ветка default
2638     Вызывает checkNoEntry()
2639     Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::FriendStatusChanged] Unsupported status received as CurrentStatus"))
2642 Вызывает TriggerOnFriendsChangeDelegates(LocalUserNum)
```

<a id="sym-553881"></a>

## FUserManagerEOS::AddFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2645 · function

```
FOnlineFriendEOSRef FUserManagerEOS::AddFriend(int32 LocalUserNum,const FUniqueNetIdEOS & FriendNetId)
```

AST · строки 2645–2674

```
2647 Объявляет — const FOnlineUserEOSRef UserRef = UniqueNetIdToUserRefMap[FriendNetId.AsShared()];
2648 Объявляет — const FUniqueNetIdEOSRef FriendNetIdEOSRef = StaticCastSharedRef<const FUniqueNetIdEOS>(FriendNetId.AsShared());
2649 Объявляет — const FOnlineFriendEOSRef FriendRef = MakeShareable(new FOnlineFriendEOS(FriendNetIdEOSRef, UserRef->UserAttributes, *EOSSubsystem));
2652 Объявляет — FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList;
2653 Вызывает check(FriendsListPtr)
2654 Вызывает FriendsListPtr->Add(FriendNetId.AsShared(), FriendRef)
2656 Объявляет — EOS_Friends_GetStatusOptions Options = { };
2657 Записывает в Options.ApiVersion значение 1
2658 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETSTATUS_API_LATEST, 1)
2659 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
2660 Записывает в Options.TargetUserId значение FriendNetId.GetEpicAccountId()
2661 Объявляет — EOS_EFriendsStatus Status = EOS_Friends_GetStatus(EOSSubsystem->FriendsHandle, &Options);
2663 Вызывает FriendRef->SetInviteStatus(ToEInviteStatus(Status))
2668 Если (Status == EOS_EFriendsStatus::EOS_FS_Friends)
2670   Вызывает QueryPresence(FriendNetId, IgnoredPresenceDelegate)
2673 Возвращает FriendRef
```

<a id="sym-553882"></a>

## FUserManagerEOS::AddRemotePlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2676 · function

```
void FUserManagerEOS::AddRemotePlayer(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,const FRemoteUserProcessedCallback & Callback)
```

AST · строки 2676–2689

```
2678 Объявляет — const FResolveUniqueNetIdCallback IdResolutionCallback = [this, LocalUserNum, EpicAccountId, Callback](FUniqueNetIdEOSRef ResolvedUniqueNetId, const FOnlineError& Error) mutable { const FOnlineUserEOSRef AttributeRef = MakeShareable(new FOnlineUserEOS(ResolvedUniqueNetId, *EOSSubsystem)); UniqueNetIdToUserRefMap.Emplace(ResolvedUniqueNetId, AttributeRef); // Read the user info for this player ReadUserInfo(LocalUserNum, EpicAccountId, Callback); };
2688 Вызывает ResolveUniqueNetId(LocalUserNum, EpicAccountId, IdResolutionCallback)
```

<a id="sym-553883"></a>

## FUserManagerEOS::AddRemotePlayer::__anon2870e03a2a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2679 · function

```
FUserManagerEOS::AddRemotePlayer::__anon2870e03a2a02(FUniqueNetIdEOSRef ResolvedUniqueNetId, const FOnlineError& Error)
```

Лямбда AST · строки 2679–2686

```
2678 Захват лямбды — [this, LocalUserNum, EpicAccountId, Callback]
2680 Объявляет — const FOnlineUserEOSRef AttributeRef = MakeShareable(new FOnlineUserEOS(ResolvedUniqueNetId, *EOSSubsystem));
2682 Вызывает UniqueNetIdToUserRefMap.Emplace(ResolvedUniqueNetId, AttributeRef)
2685 Вызывает ReadUserInfo(LocalUserNum, EpicAccountId, Callback)
```

<a id="sym-553884"></a>

## FUserManagerEOS::AddRemotePlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2691 · function

```
void FUserManagerEOS::AddRemotePlayers(int32 LocalUserNum,TArray<EOS_EpicAccountId> EpicAccountIds,const FRemoteUsersProcessedCallback & Callback)
```

AST · строки 2691–2738

```
2693 Объявляет — const FResolveEpicAccountIdsCallback IdResolutionCallback = [this, LocalUserNum, EpicAccountIds, Callback](bool bWasSuccessful, TMap<EOS_EpicAccountId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error) mutable { if (!ResolvedUniqueNetIds.IsEmpty()) { for (const TPair<EOS_EpicAccountId, FUniqueNetIdEOSRef>& Entry : ResolvedUniqueNetIds) { const FOnlineUserEOSRef AttributeRef = MakeShareable(new FOnlineUserEOS(Entry.Value, *EOSSubsystem)); UniqueNetIdToUserRefMap.Emplace(Entry.Value, AttributeRef); const FRemoteUserProcessedCallback ReadUserInfoCallback = [this, LocalUserNum, Callback](bool bWasSuccessful, FUniqueNetIdEOSRef UserNetId, const FString& ErrorStr) mutable { FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum); LocalUser.OngoingQueryUserInfoResults.ProcessedIds.Add(UserNetId); LocalUser.OngoingQueryUserInfoResults.bAllWasSuccessful &= bWasSuccessful; if (!ErrorStr.IsEmpty()) { LocalUser.OngoingQueryUserInfoResults.AllErrorStr += TEXT("/n") + ErrorStr; } if (LocalUser.OngoingQueryUserInfoAccounts.IsEmpty()) { FLocalUserEOS::FReadUserInfoResults Results = LocalUser.OngoingQueryUserInfoResults; LocalUser.OngoingQueryUserInfoResults.Reset(); Callback(Results.bAllWasSuccessful, Results.ProcessedIds, Results.AllErrorStr); } }; // Read the user info for this player ReadUserInfo(LocalUserNum, Entry.Key, ReadUserInfoCallback); } } else { // If the list is empty, we still need to execute the callback TArray<FUniqueNetIdEOSRef> EmptyIdArray; Callback(bWasSuccessful, EmptyIdArray, Error.ToLogString()); } };
2737 Вызывает ResolveUniqueNetIds(LocalUserNum, EpicAccountIds, IdResolutionCallback)
```

<a id="sym-553885"></a>

## FUserManagerEOS::AddRemotePlayers::__anon2870e03a2b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2694 · function

```
FUserManagerEOS::AddRemotePlayers::__anon2870e03a2b02(bool bWasSuccessful, TMap<EOS_EpicAccountId, FUniqueNetIdEOSRef> ResolvedUniqueNetIds, const FOnlineError& Error)
```

Лямбда AST · строки 2694–2735

```
2693 Захват лямбды — [this, LocalUserNum, EpicAccountIds, Callback]
2695 Если (!ResolvedUniqueNetIds.IsEmpty())
2697   Перебор — for (const TPair<EOS_EpicAccountId, FUniqueNetIdEOSRef>& Entry : ResolvedUniqueNetIds)
2699     Объявляет — const FOnlineUserEOSRef AttributeRef = MakeShareable(new FOnlineUserEOS(Entry.Value, *EOSSubsystem));
2701     Вызывает UniqueNetIdToUserRefMap.Emplace(Entry.Value, AttributeRef)
2703     Объявляет — const FRemoteUserProcessedCallback ReadUserInfoCallback = [this, LocalUserNum, Callback](bool bWasSuccessful, FUniqueNetIdEOSRef UserNetId, const FString& ErrorStr) mutable { FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum); LocalUser.OngoingQueryUserInfoResults.ProcessedIds.Add(UserNetId); LocalUser.OngoingQueryUserInfoResults.bAllWasSuccessful &= bWasSuccessful; if (!ErrorStr.IsEmpty()) { LocalUser.OngoingQueryUserInfoResults.AllErrorStr += TEXT("/n") + ErrorStr; } if (LocalUser.OngoingQueryUserInfoAccounts.IsEmpty()) { FLocalUserEOS::FReadUserInfoResults Results = LocalUser.OngoingQueryUserInfoResults; LocalUser.OngoingQueryUserInfoResults.Reset(); Callback(Results.bAllWasSuccessful, Results.ProcessedIds, Results.AllErrorStr); } };
2726     Вызывает ReadUserInfo(LocalUserNum, Entry.Key, ReadUserInfoCallback)
2729 Иначе
2732   Объявляет — TArray<FUniqueNetIdEOSRef> EmptyIdArray;
2733   Вызывает Callback(bWasSuccessful, EmptyIdArray, Error.ToLogString())
```

<a id="sym-553886"></a>

## FUserManagerEOS::AddRemotePlayers::__anon2870e03a2b02::__anon2870e03a2c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2704 · function

```
FUserManagerEOS::AddRemotePlayers::__anon2870e03a2b02::__anon2870e03a2c02(bool bWasSuccessful, FUniqueNetIdEOSRef UserNetId, const FString& ErrorStr)
```

Лямбда AST · строки 2704–2723

```
2703 Захват лямбды — [this, LocalUserNum, Callback]
2705 Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
2707 Вызывает LocalUser.OngoingQueryUserInfoResults.ProcessedIds.Add(UserNetId)
2709 Обновляет LocalUser.OngoingQueryUserInfoResults.bAllWasSuccessful операцией &= с bWasSuccessful
2711 Если (!ErrorStr.IsEmpty())
2713   Обновляет LocalUser.OngoingQueryUserInfoResults.AllErrorStr операцией += с TEXT("/n") + ErrorStr
2716 Если (LocalUser.OngoingQueryUserInfoAccounts.IsEmpty())
2718   Объявляет — FLocalUserEOS::FReadUserInfoResults Results = LocalUser.OngoingQueryUserInfoResults;
2719   Вызывает LocalUser.OngoingQueryUserInfoResults.Reset()
2721   Вызывает Callback(Results.bAllWasSuccessful, Results.ProcessedIds, Results.AllErrorStr)
```

<a id="sym-553887"></a>

## FUserManagerEOS::ReadFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2742 · function

```
bool FUserManagerEOS::ReadFriendsList(int32 LocalUserNum,const FString & ListName,const FOnReadFriendsListComplete & Delegate)
```

AST · строки 2742–2855

```
2744 Если (!LocalUsers.IsValidIndex(LocalUserNum))
2746   Объявляет — const FString ErrorStr = FString::Printf(TEXT("Can't ReadFriendsList() for user (%d) since they are not logged in"), LocalUserNum);
2747   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("%s"), *ErrorStr)
2748   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, ErrorStr)
2749   Возвращает false
2753 Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
2754 Объявляет — const bool bIsReadFriendsListOngoing = !LocalUser.CachedReadUserListInfo.IsEmpty();
2755 Вызывает LocalUser.CachedReadUserListInfo.Add(ReadUserListInfo(LocalUserNum, ListName, Delegate))
2757 Если (bIsReadFriendsListOngoing)
2759   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("A ReadFriendsList() operation for user (%d) is already running, we'll save its information and launch it automatically later."), LocalUserNum)
2760   Возвращает true
2763 Объявляет — EOS_Friends_QueryFriendsOptions Options = { };
2764 Записывает в Options.ApiVersion значение 1
2765 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_QUERYFRIENDS_API_LATEST, 1)
2766 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
2768 Объявляет — FReadFriendsCallback* CallbackObj = new FReadFriendsCallback(AsWeak());
2769 Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum, ListName](const EOS_Friends_QueryFriendsCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (FUniqueNetIdEOSPtr UserId = GetLocalUniqueNetIdEOS(LocalUserNum)) { if (GetLoginStatus(*UserId) != ELoginStatus::LoggedIn) { // Handle the user logging out while a read is in progress Result = EOS_EResult::EOS_InvalidUser; } } else { UE_LOG_ONLINE_FRIEND(Verbose, TEXT("[FUserManagerEOS::ReadFriendsList] User is no longer available. Abandoning callback.")); return; } bool bWasSuccessful = Result == EOS_EResult::EOS_Success; if (bWasSuccessful) { EOS_Friends_GetFriendsCountOptions Options = { }; Options.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDSCOUNT_API_LATEST, 1); Options.LocalUserId = GetLocalEpicAccountId(LocalUserNum); int32 FriendCount = EOS_Friends_GetFriendsCount(EOSSubsystem->FriendsHandle, &Options); TArray<EOS_EpicAccountId> FriendEasIds; FriendEasIds.Reserve(FriendCount); // Process each friend returned for (int32 Index = 0; Index < FriendCount; Index++) { EOS_Friends_GetFriendAtIndexOptions FriendIndexOptions = { }; FriendIndexOptions.ApiVersion = 1; UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDATINDEX_API_LATEST, 1); FriendIndexOptions.Index = Index; FriendIndexOptions.LocalUserId = Options.LocalUserId; EOS_EpicAccountId FriendEpicAccountId = EOS_Friends_GetFriendAtIndex(EOSSubsystem->FriendsHandle, &FriendIndexOptions); if (EOS_EpicAccountId_IsValid(FriendEpicAccountId) == EOS_TRUE) { FriendEasIds.Add(FriendEpicAccountId); } } const FRemoteUsersProcessedCallback Callback = [this, LocalUserNum, FriendCount](bool bWasSuccessful, TArray<FUniqueNetIdEOSRef> RemoteUserNetIds, const FString& ErrorStr) { if (IsLocalUserValid(LocalUserNum)) { if (bWasSuccessful) { FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList; if (FriendsListPtr) { FriendsListPtr->Empty(FriendCount); } else { GetLocalUserChecked(LocalUserNum).FriendsList = MakeShared<FFriendsListEOS>(LocalUserNum, GetLocalUniqueNetIdEOS(LocalUserNum).ToSharedRef()); } for (const FUniqueNetIdEOSRef& RemoteUserNetId : RemoteUserNetIds) { AddFriend(LocalUserNum, *RemoteUserNetId); } } // We trigger all the corresponding delegates ProcessReadFriendsListComplete(LocalUserNum, bWasSuccessful, ErrorStr); } else { UE_LOG_ONLINE_FRIEND(Verbose, TEXT("[FUserManagerEOS::ReadFriendsList] User is no longer valid. Abandoning callback.")); } }; AddRemotePlayers(LocalUserNum, FriendEasIds, Callback); } else { const FString ErrorString = FString::Printf(TEXT("ReadFriendsList(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Result)); ProcessReadFriendsListComplete(LocalUserNum, false, ErrorString); } }
2852 Вызывает EOS_Friends_QueryFriends(EOSSubsystem->FriendsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
2854 Возвращает true
```

<a id="sym-553888"></a>

## FUserManagerEOS::ReadFriendsList::__anon2870e03a2d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2770 · function

```
FUserManagerEOS::ReadFriendsList::__anon2870e03a2d02(const EOS_Friends_QueryFriendsCallbackInfo* Data)
```

Лямбда AST · строки 2770–2850

```
2769 Захват лямбды — [this, LocalUserNum, ListName]
2771 Объявляет — EOS_EResult Result = Data->ResultCode;
2772 Если (FUniqueNetIdEOSPtr UserId = GetLocalUniqueNetIdEOS(LocalUserNum))
2774   Если (GetLoginStatus(*UserId) != ELoginStatus::LoggedIn)
2777     Записывает в Result значение EOS_EResult::EOS_InvalidUser
2780 Иначе
2782   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("[FUserManagerEOS::ReadFriendsList] User is no longer available. Abandoning callback."))
2783   Завершает вызов без значения
2786 Объявляет — bool bWasSuccessful = Result == EOS_EResult::EOS_Success;
2787 Если (bWasSuccessful)
2789   Объявляет — EOS_Friends_GetFriendsCountOptions Options = { };
2790   Записывает в Options.ApiVersion значение 1
2791   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDSCOUNT_API_LATEST, 1)
2792   Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
2793   Объявляет — int32 FriendCount = EOS_Friends_GetFriendsCount(EOSSubsystem->FriendsHandle, &Options);
2795   Объявляет — TArray<EOS_EpicAccountId> FriendEasIds;
2796   Вызывает FriendEasIds.Reserve(FriendCount)
2798   Цикл — for (int32 Index = 0; Index < FriendCount; Index++)
2800     Объявляет — EOS_Friends_GetFriendAtIndexOptions FriendIndexOptions = { };
2801     Записывает в FriendIndexOptions.ApiVersion значение 1
2802     Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_GETFRIENDATINDEX_API_LATEST, 1)
2803     Записывает в FriendIndexOptions.Index значение Index
2804     Записывает в FriendIndexOptions.LocalUserId значение Options.LocalUserId
2805     Объявляет — EOS_EpicAccountId FriendEpicAccountId = EOS_Friends_GetFriendAtIndex(EOSSubsystem->FriendsHandle, &FriendIndexOptions);
2806     Если (EOS_EpicAccountId_IsValid(FriendEpicAccountId) == EOS_TRUE)
2808       Вызывает FriendEasIds.Add(FriendEpicAccountId)
2812   Объявляет — const FRemoteUsersProcessedCallback Callback = [this, LocalUserNum, FriendCount](bool bWasSuccessful, TArray<FUniqueNetIdEOSRef> RemoteUserNetIds, const FString& ErrorStr) { if (IsLocalUserValid(LocalUserNum)) { if (bWasSuccessful) { FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList; if (FriendsListPtr) { FriendsListPtr->Empty(FriendCount); } else { GetLocalUserChecked(LocalUserNum).FriendsList = MakeShared<FFriendsListEOS>(LocalUserNum, GetLocalUniqueNetIdEOS(LocalUserNum).ToSharedRef()); } for (const FUniqueNetIdEOSRef& RemoteUserNetId : RemoteUserNetIds) { AddFriend(LocalUserNum, *RemoteUserNetId); } } // We trigger all the corresponding delegates ProcessReadFriendsListComplete(LocalUserNum, bWasSuccessful, ErrorStr); } else { UE_LOG_ONLINE_FRIEND(Verbose, TEXT("[FUserManagerEOS::ReadFriendsList] User is no longer valid. Abandoning callback.")); } };
2843   Вызывает AddRemotePlayers(LocalUserNum, FriendEasIds, Callback)
2845 Иначе
2847   Объявляет — const FString ErrorString = FString::Printf(TEXT("ReadFriendsList(%d) failed with EOS result code (%s)"), LocalUserNum, *LexToString(Result));
2848   Вызывает ProcessReadFriendsListComplete(LocalUserNum, false, ErrorString)
```

<a id="sym-553889"></a>

## FUserManagerEOS::ReadFriendsList::__anon2870e03a2d02::__anon2870e03a2e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2813 · function

```
FUserManagerEOS::ReadFriendsList::__anon2870e03a2d02::__anon2870e03a2e02(bool bWasSuccessful, TArray<FUniqueNetIdEOSRef> RemoteUserNetIds, const FString& ErrorStr)
```

Лямбда AST · строки 2813–2841

```
2812 Захват лямбды — [this, LocalUserNum, FriendCount]
2814 Если (IsLocalUserValid(LocalUserNum))
2816   Если (bWasSuccessful)
2818     Объявляет — FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList;
2819     Если (FriendsListPtr)
2821       Вызывает FriendsListPtr->Empty(FriendCount)
2823     Иначе
2825       Записывает в GetLocalUserChecked(LocalUserNum).FriendsList значение MakeShared<FFriendsListEOS>(LocalUserNum, GetLocalUniqueNetIdEOS(LocalUserNum).ToSharedRef())
2828     Перебор — for (const FUniqueNetIdEOSRef& RemoteUserNetId : RemoteUserNetIds)
2830       Вызывает AddFriend(LocalUserNum, *RemoteUserNetId)
2835   Вызывает ProcessReadFriendsListComplete(LocalUserNum, bWasSuccessful, ErrorStr)
2837 Иначе
2839   Вызывает UE_LOG_ONLINE_FRIEND(Verbose, TEXT("[FUserManagerEOS::ReadFriendsList] User is no longer valid. Abandoning callback."))
```

<a id="sym-553890"></a>

## FUserManagerEOS::IsFriendQueryUserInfoOngoing

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2857 · function

```
bool FUserManagerEOS::IsFriendQueryUserInfoOngoing(int32 LocalUserNum)
```

AST · строки 2857–2873

```
2859 Объявляет — const FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
2862 Если (LocalUser.OngoingQueryUserInfoAccounts.Num() > 0)
2864   Возвращает true
2867 Если (LocalUser.OngoingPlayerQueryExternalMappings.Num() > 0)
2869   Возвращает true
2872 Возвращает false
```

<a id="sym-553891"></a>

## FUserManagerEOS::ProcessReadFriendsListComplete

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2875 · function

```
void FUserManagerEOS::ProcessReadFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ErrorStr)
```

AST · строки 2875–2891

```
2878 Если (!IsFriendQueryUserInfoOngoing(LocalUserNum))
2880   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
2883   Перебор — for (const ReadUserListInfo& CachedInfo : LocalUsers[LocalUserNum].CachedReadUserListInfo)
2885     Вызывает CachedInfo.ExecuteDelegateIfBound(bWasSuccessful, ErrorStr)
2887   Вызывает LocalUser.CachedReadUserListInfo.Empty()
2889   Вызывает TriggerOnFriendsChangeDelegates(LocalUserNum)
```

<a id="sym-553892"></a>

## FUserManagerEOS::SetFriendAlias

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2893 · function

```
void FUserManagerEOS::SetFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FString & Alias,const FOnSetFriendAliasComplete & Delegate)
```

AST · строки 2893–2901

```
2895 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::SetFriendAlias] This method is not supported."))
2897 Вызывает EOSSubsystem->ExecuteNextTick([LocalUserNum, FriendId = FriendId.AsShared(), ListName, Delegate]() { Delegate.ExecuteIfBound(LocalUserNum, *FriendId, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-553893"></a>

## FUserManagerEOS::SetFriendAlias::__anon2870e03a2f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2898 · function

```
FUserManagerEOS::SetFriendAlias::__anon2870e03a2f02()
```

Лямбда AST · строки 2898–2900

```
2897 Захват лямбды — [LocalUserNum, FriendId = FriendId.AsShared(), ListName, Delegate]
2899 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendId, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-553894"></a>

## FUserManagerEOS::DeleteFriendAlias

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2903 · function

```
void FUserManagerEOS::DeleteFriendAlias(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnDeleteFriendAliasComplete & Delegate)
```

AST · строки 2903–2911

```
2905 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::DeleteFriendAlias] This method is not supported."))
2907 Вызывает EOSSubsystem->ExecuteNextTick([LocalUserNum, FriendId = FriendId.AsShared(), ListName, Delegate]() { Delegate.ExecuteIfBound(LocalUserNum, *FriendId, ListName, FOnlineError(EOnlineErrorResult::NotImplemented)); })
```

<a id="sym-553895"></a>

## FUserManagerEOS::DeleteFriendAlias::__anon2870e03a3002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2908 · function

```
FUserManagerEOS::DeleteFriendAlias::__anon2870e03a3002()
```

Лямбда AST · строки 2908–2910

```
2907 Захват лямбды — [LocalUserNum, FriendId = FriendId.AsShared(), ListName, Delegate]
2909 Вызывает Delegate.ExecuteIfBound(LocalUserNum, *FriendId, ListName, FOnlineError(EOnlineErrorResult::NotImplemented))
```

<a id="sym-553896"></a>

## FUserManagerEOS::DeleteFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2913 · function

```
bool FUserManagerEOS::DeleteFriendsList(int32 LocalUserNum,const FString & ListName,const FOnDeleteFriendsListComplete & Delegate)
```

AST · строки 2913–2923

```
2915 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::DeleteFriendsList] This method is not supported."))
2917 Вызывает EOSSubsystem->ExecuteNextTick([LocalUserNum, ListName, Delegate]() { Delegate.ExecuteIfBound(LocalUserNum, false, ListName, TEXT("This method is not supported.")); })
2922 Возвращает true
```

<a id="sym-553897"></a>

## FUserManagerEOS::DeleteFriendsList::__anon2870e03a3102

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2918 · function

```
FUserManagerEOS::DeleteFriendsList::__anon2870e03a3102()
```

Лямбда AST · строки 2918–2920

```
2917 Захват лямбды — [LocalUserNum, ListName, Delegate]
2919 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, ListName, TEXT("This method is not supported."))
```

<a id="sym-553898"></a>

## FUserManagerEOS::SendInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2927 · function

```
bool FUserManagerEOS::SendInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnSendInviteComplete & Delegate)
```

AST · строки 2927–2968

```
2929 Если (!LocalUsers.IsValidIndex(LocalUserNum))
2931   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't SendInvite() for user (%d) since they are not logged in"), LocalUserNum)
2932   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString::Printf(TEXT("Can't SendInvite() for user (%d) since they are not logged in"), LocalUserNum))
2933   Возвращает false
2936 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(FriendId);
2937 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
2938 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
2940   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't SendInvite() for user (%d) since the potential player id is unknown"), LocalUserNum)
2941   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString::Printf(TEXT("Can't SendInvite() for user (%d) since the player id is unknown"), LocalUserNum))
2942   Возвращает false
2945 Объявляет — FSendInviteCallback* CallbackObj = new FSendInviteCallback(AsWeak());
2946 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, ListName, this, Delegate](const EOS_Friends_SendInviteCallbackInfo* Data) { const FUniqueNetIdEOSRef NetIdRef = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId); FString ErrorString; bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (!bWasSuccessful) { ErrorString = FString::Printf(TEXT("Failed to send invite for user (%d) to player (%s) with result code (%s)"), LocalUserNum, *NetIdRef->ToString(), *LexToString(Data->ResultCode)); } Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, *NetIdRef, ListName, ErrorString); }
2960 Объявляет — EOS_Friends_SendInviteOptions Options = { };
2961 Записывает в Options.ApiVersion значение 1
2962 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_SENDINVITE_API_LATEST, 1)
2963 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
2964 Записывает в Options.TargetUserId значение AccountId
2965 Вызывает EOS_Friends_SendInvite(EOSSubsystem->FriendsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
2967 Возвращает true
```

<a id="sym-553899"></a>

## FUserManagerEOS::SendInvite::__anon2870e03a3202

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2947 · function

```
FUserManagerEOS::SendInvite::__anon2870e03a3202(const EOS_Friends_SendInviteCallbackInfo* Data)
```

Лямбда AST · строки 2947–2958

```
2946 Захват лямбды — [LocalUserNum, ListName, this, Delegate]
2948 Объявляет — const FUniqueNetIdEOSRef NetIdRef = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId);
2950 Объявляет — FString ErrorString;
2951 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
2952 Если (!bWasSuccessful)
2954   Записывает в ErrorString значение FString::Printf(TEXT("Failed to send invite for user (%d) to player (%s) with result code (%s)"), LocalUserNum, *NetIdRef->ToString(), *LexToString(Data->ResultCode))
2957 Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, *NetIdRef, ListName, ErrorString)
```

<a id="sym-553900"></a>

## FUserManagerEOS::AcceptInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2972 · function

```
bool FUserManagerEOS::AcceptInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName,const FOnAcceptInviteComplete & Delegate)
```

AST · строки 2972–3011

```
2974 Если (!LocalUsers.IsValidIndex(LocalUserNum))
2976   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't AcceptInvite() for user (%d) since they are not logged in"), LocalUserNum)
2977   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString::Printf(TEXT("Can't AcceptInvite() for user (%d) since they are not logged in"), LocalUserNum))
2978   Возвращает false
2981 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(FriendId);
2982 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
2983 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
2985   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't AcceptInvite() for user (%d) since the friend is not in their list"), LocalUserNum)
2986   Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, FriendId, ListName, FString::Printf(TEXT("Can't AcceptInvite() for user (%d) since the friend is not in their list"), LocalUserNum))
2987   Возвращает false
2990 Объявляет — FAcceptInviteCallback* CallbackObj = new FAcceptInviteCallback(AsWeak());
2991 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, ListName, this, Delegate](const EOS_Friends_AcceptInviteCallbackInfo* Data) { const FUniqueNetIdEOSRef NetIdRef = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId); FString ErrorString; bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; if (!bWasSuccessful) { ErrorString = FString::Printf(TEXT("Failed to accept invite for user (%d) from friend (%s) with result code (%s)"), LocalUserNum, *NetIdRef->ToString(), *LexToString(Data->ResultCode)); } Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, *NetIdRef, ListName, ErrorString); }
3004 Объявляет — EOS_Friends_AcceptInviteOptions Options = { };
3005 Записывает в Options.ApiVersion значение 1
3006 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_ACCEPTINVITE_API_LATEST, 1)
3007 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
3008 Записывает в Options.TargetUserId значение AccountId
3009 Вызывает EOS_Friends_AcceptInvite(EOSSubsystem->FriendsHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3010 Возвращает true
```

<a id="sym-553901"></a>

## FUserManagerEOS::AcceptInvite::__anon2870e03a3302

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 2992 · function

```
FUserManagerEOS::AcceptInvite::__anon2870e03a3302(const EOS_Friends_AcceptInviteCallbackInfo* Data)
```

Лямбда AST · строки 2992–3002

```
2991 Захват лямбды — [LocalUserNum, ListName, this, Delegate]
2993 Объявляет — const FUniqueNetIdEOSRef NetIdRef = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId);
2995 Объявляет — FString ErrorString;
2996 Объявляет — bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
2997 Если (!bWasSuccessful)
2999   Записывает в ErrorString значение FString::Printf(TEXT("Failed to accept invite for user (%d) from friend (%s) with result code (%s)"), LocalUserNum, *NetIdRef->ToString(), *LexToString(Data->ResultCode))
3001 Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, *NetIdRef, ListName, ErrorString)
```

<a id="sym-553902"></a>

## EOSRejectInviteCallback

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3013 · function

```
void EOS_CALL EOSRejectInviteCallback(const EOS_Friends_RejectInviteCallbackInfo * Data)
```

AST · строки 3013–3016

```
3014 Пустое тело функции.
```

<a id="sym-553903"></a>

## FUserManagerEOS::RejectInvite

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3018 · function

```
bool FUserManagerEOS::RejectInvite(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 3018–3041

```
3020 Если (!LocalUsers.IsValidIndex(LocalUserNum))
3022   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't RejectInvite() for user (%d) since they are not logged in"), LocalUserNum)
3023   Возвращает false
3026 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(FriendId);
3027 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3028 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
3030   Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Can't RejectInvite() for user (%d) since the friend is not in their list"), LocalUserNum)
3031   Возвращает false
3034 Объявляет — EOS_Friends_RejectInviteOptions Options{ 0 };
3035 Записывает в Options.ApiVersion значение 1
3036 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_FRIENDS_REJECTINVITE_API_LATEST, 1)
3037 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
3038 Записывает в Options.TargetUserId значение AccountId
3039 Вызывает EOS_Friends_RejectInvite(EOSSubsystem->FriendsHandle, &Options, nullptr, &EOSRejectInviteCallback)
3040 Возвращает true
```

<a id="sym-553904"></a>

## FUserManagerEOS::DeleteFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3043 · function

```
bool FUserManagerEOS::DeleteFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 3043–3056

```
3045 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::DeleteFriend] Friends may only be deleted via the Epic Games Launcher."))
3047 Вызывает EOSSubsystem->ExecuteNextTick([this, WeakThis = AsWeak(), LocalUserNum, FriendId = FriendId.AsShared(), ListName]() { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, *FriendId, ListName, TEXT("[FUserManagerEOS::DeleteFriend] Friends may only be deleted via the Epic Games Launcher.")); } })
3055 Возвращает true
```

<a id="sym-553905"></a>

## FUserManagerEOS::DeleteFriend::__anon2870e03a3402

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3048 · function

```
FUserManagerEOS::DeleteFriend::__anon2870e03a3402()
```

Лямбда AST · строки 3048–3053

```
3047 Захват лямбды — [this, WeakThis = AsWeak(), LocalUserNum, FriendId = FriendId.AsShared(), ListName]
3049 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
3051   Вызывает TriggerOnDeleteFriendCompleteDelegates(LocalUserNum, false, *FriendId, ListName, TEXT("[FUserManagerEOS::DeleteFriend] Friends may only be deleted via the Epic Games Launcher."))
```

<a id="sym-553906"></a>

## FUserManagerEOS::GetFriendsList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3058 · function

```
bool FUserManagerEOS::GetFriendsList(int32 LocalUserNum,const FString & ListName,TArray<TSharedRef<FOnlineFriend>> & OutFriends)
```

AST · строки 3058–3121

```
3060 Если (!IsLocalUserValid(LocalUserNum))
3062   Возвращает false
3065 Объявляет — EFriendsLists::Type FriendsListType;
3066 Если (!EFriendsLists::FromString(FriendsListType, *ListName))
3068   Возвращает false
3071 Объявляет — const FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList;
3072 Если (FriendsListPtr == nullptr)
3074   Возвращает false
3077 Вызывает OutFriends.Reset()
3079 Перебор — for (FOnlineFriendEOSRef Friend : FriendsListPtr->GetList())
3081   Объявляет — const FOnlineUserPresence& Presence = Friend->GetPresence();
3083   Если (FriendsListType == EFriendsLists::OnlinePlayers && !Presence.bIsOnline)
3085     Переходит к следующей итерации — continue;
3088   Иначе
3088     Если (FriendsListType == EFriendsLists::InGamePlayers && !Presence.bIsPlayingThisGame)
3090       Переходит к следующей итерации — continue;
3092   Вызывает OutFriends.Add(Friend)
3096 Вызывает OutFriends.Sort([](TSharedRef<FOnlineFriend> A, TSharedRef<FOnlineFriend> B) { const FOnlineUserPresence& APres = A->GetPresence(); const FOnlineUserPresence& BPres = B->GetPresence(); // If they are the same, then check playing this game if (APres.bIsOnline == BPres.bIsOnline) { // If they are the same, then sort by name if (APres.bIsPlayingThisGame == BPres.bIsPlayingThisGame) { const EInviteStatus::Type AFriendStatus = A->GetInviteStatus(); const EInviteStatus::Type BFriendStatus = B->GetInviteStatus(); // Sort pending friends below accepted friends if (AFriendStatus == BFriendStatus && AFriendStatus == EInviteStatus::Accepted) { const FString& AName = A->GetDisplayName(); const FString& BName = B->GetDisplayName(); return AName < BName; } } } return false; })
3120 Возвращает true
```

<a id="sym-553907"></a>

## FUserManagerEOS::GetFriendsList::__anon2870e03a3502

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3097 · function

```
FUserManagerEOS::GetFriendsList::__anon2870e03a3502(TSharedRef<FOnlineFriend> A, TSharedRef<FOnlineFriend> B)
```

Лямбда AST · строки 3097–3118

```
3096 Захват лямбды — []
3098 Объявляет — const FOnlineUserPresence& APres = A->GetPresence();
3099 Объявляет — const FOnlineUserPresence& BPres = B->GetPresence();
3101 Если (APres.bIsOnline == BPres.bIsOnline)
3104   Если (APres.bIsPlayingThisGame == BPres.bIsPlayingThisGame)
3106     Объявляет — const EInviteStatus::Type AFriendStatus = A->GetInviteStatus();
3107     Объявляет — const EInviteStatus::Type BFriendStatus = B->GetInviteStatus();
3109     Если (AFriendStatus == BFriendStatus && AFriendStatus == EInviteStatus::Accepted)
3111       Объявляет — const FString& AName = A->GetDisplayName();
3112       Объявляет — const FString& BName = B->GetDisplayName();
3113       Возвращает AName < BName
3117 Возвращает false
```

<a id="sym-553908"></a>

## FUserManagerEOS::GetFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3123 · function

```
TSharedPtr<FOnlineFriend> FUserManagerEOS::GetFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 3123–3149

```
3125 Объявляет — FFriendsListEOSPtr FriendsListPtr = GetLocalUserChecked(LocalUserNum).FriendsList;
3126 Если (FriendsListPtr)
3128   Объявляет — const FUniqueNetIdEOS& EosId = FUniqueNetIdEOS::Cast(FriendId);
3129   Объявляет — FOnlineFriendEOSPtr FoundFriend = FriendsListPtr->GetByNetId(EosId.AsShared());
3130   Если (FoundFriend.IsValid())
3132     Объявляет — const FOnlineUserPresence& Presence = FoundFriend->GetPresence();
3134     Если (ListName == EFriendsLists::ToString(EFriendsLists::OnlinePlayers) && !Presence.bIsOnline)
3136       Возвращает TSharedPtr<FOnlineFriend>()
3139     Иначе
3139       Если (ListName == EFriendsLists::ToString(EFriendsLists::InGamePlayers) && !Presence.bIsPlayingThisGame)
3141         Возвращает TSharedPtr<FOnlineFriend>()
3144     Возвращает FoundFriend
3148 Возвращает TSharedPtr<FOnlineFriend>()
```

<a id="sym-553909"></a>

## FUserManagerEOS::IsFriend

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3151 · function

```
bool FUserManagerEOS::IsFriend(int32 LocalUserNum,const FUniqueNetId & FriendId,const FString & ListName)
```

AST · строки 3151–3154

```
3153 Возвращает GetFriend(LocalUserNum, FriendId, ListName).IsValid()
```

<a id="sym-553910"></a>

## FUserManagerEOS::QueryRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3156 · function

```
bool FUserManagerEOS::QueryRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace)
```

AST · строки 3156–3169

```
3158 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::QueryRecentPlayers] This method is not supported."))
3160 Вызывает EOSSubsystem->ExecuteNextTick([this, WeakThis = AsWeak(), UserId = UserId.AsShared(), Namespace]() { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { TriggerOnQueryRecentPlayersCompleteDelegates(*UserId, Namespace, false, TEXT("This method is not supported.")); } })
3168 Возвращает true
```

<a id="sym-553911"></a>

## FUserManagerEOS::QueryRecentPlayers::__anon2870e03a3602

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3161 · function

```
FUserManagerEOS::QueryRecentPlayers::__anon2870e03a3602()
```

Лямбда AST · строки 3161–3166

```
3160 Захват лямбды — [this, WeakThis = AsWeak(), UserId = UserId.AsShared(), Namespace]
3162 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
3164   Вызывает TriggerOnQueryRecentPlayersCompleteDelegates(*UserId, Namespace, false, TEXT("This method is not supported."))
```

<a id="sym-553912"></a>

## FUserManagerEOS::GetRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3171 · function

```
bool FUserManagerEOS::GetRecentPlayers(const FUniqueNetId & UserId,const FString & Namespace,TArray<TSharedRef<FOnlineRecentPlayer>> & OutRecentPlayers)
```

AST · строки 3171–3176

```
3173 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::GetRecentPlayers] This method is not supported."))
3175 Возвращает false
```

<a id="sym-553913"></a>

## FUserManagerEOS::BlockPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3178 · function

```
bool FUserManagerEOS::BlockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

AST · строки 3178–3191

```
3180 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::BlockPlayer] This method is not supported."))
3182 Вызывает EOSSubsystem->ExecuteNextTick([this, WeakThis = AsWeak(), LocalUserNum, PlayerId = PlayerId.AsShared()]() { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { TriggerOnBlockedPlayerCompleteDelegates(LocalUserNum, false, *PlayerId, TEXT(""), TEXT("This method is not supported")); } })
3190 Возвращает true
```

<a id="sym-553914"></a>

## FUserManagerEOS::BlockPlayer::__anon2870e03a3702

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3183 · function

```
FUserManagerEOS::BlockPlayer::__anon2870e03a3702()
```

Лямбда AST · строки 3183–3188

```
3182 Захват лямбды — [this, WeakThis = AsWeak(), LocalUserNum, PlayerId = PlayerId.AsShared()]
3184 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
3186   Вызывает TriggerOnBlockedPlayerCompleteDelegates(LocalUserNum, false, *PlayerId, TEXT(""), TEXT("This method is not supported"))
```

<a id="sym-553915"></a>

## FUserManagerEOS::UnblockPlayer

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3193 · function

```
bool FUserManagerEOS::UnblockPlayer(int32 LocalUserNum,const FUniqueNetId & PlayerId)
```

AST · строки 3193–3206

```
3195 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::UnblockPlayer] This method is not supported."))
3197 Вызывает EOSSubsystem->ExecuteNextTick([this, WeakThis = AsWeak(), LocalUserNum, PlayerId = PlayerId.AsShared()]() { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { TriggerOnUnblockedPlayerCompleteDelegates(LocalUserNum, false, *PlayerId, TEXT(""), TEXT("This method is not supported")); } })
3205 Возвращает true
```

<a id="sym-553916"></a>

## FUserManagerEOS::UnblockPlayer::__anon2870e03a3802

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3198 · function

```
FUserManagerEOS::UnblockPlayer::__anon2870e03a3802()
```

Лямбда AST · строки 3198–3203

```
3197 Захват лямбды — [this, WeakThis = AsWeak(), LocalUserNum, PlayerId = PlayerId.AsShared()]
3199 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
3201   Вызывает TriggerOnUnblockedPlayerCompleteDelegates(LocalUserNum, false, *PlayerId, TEXT(""), TEXT("This method is not supported"))
```

<a id="sym-553917"></a>

## FUserManagerEOS::QueryBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3208 · function

```
bool FUserManagerEOS::QueryBlockedPlayers(const FUniqueNetId & UserId)
```

AST · строки 3208–3221

```
3210 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::QueryBlockedPlayers] This method is not supported."))
3212 Вызывает EOSSubsystem->ExecuteNextTick([this, WeakThis = AsWeak(), UserId = UserId.AsShared()]() { if (FUserManagerEOSPtr StrongThis = WeakThis.Pin()) { TriggerOnQueryBlockedPlayersCompleteDelegates(*UserId, false, TEXT("This method is not supported")); } })
3220 Возвращает true
```

<a id="sym-553918"></a>

## FUserManagerEOS::QueryBlockedPlayers::__anon2870e03a3902

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3213 · function

```
FUserManagerEOS::QueryBlockedPlayers::__anon2870e03a3902()
```

Лямбда AST · строки 3213–3218

```
3212 Захват лямбды — [this, WeakThis = AsWeak(), UserId = UserId.AsShared()]
3214 Если (FUserManagerEOSPtr StrongThis = WeakThis.Pin())
3216   Вызывает TriggerOnQueryBlockedPlayersCompleteDelegates(*UserId, false, TEXT("This method is not supported"))
```

<a id="sym-553919"></a>

## FUserManagerEOS::GetBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3223 · function

```
bool FUserManagerEOS::GetBlockedPlayers(const FUniqueNetId & UserId,TArray<TSharedRef<FOnlineBlockedPlayer>> & OutBlockedPlayers)
```

AST · строки 3223–3228

```
3225 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::GetBlockedPlayers] This method is not supported."))
3227 Возвращает false
```

<a id="sym-553920"></a>

## FUserManagerEOS::DumpBlockedPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3230 · function

```
void FUserManagerEOS::DumpBlockedPlayers() const
```

AST · строки 3230–3233

```
3232 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::DumpBlockedPlayers] This method is not supported."))
```

<a id="sym-553921"></a>

## FUserManagerEOS::DumpRecentPlayers

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3235 · function

```
void FUserManagerEOS::DumpRecentPlayers() const
```

AST · строки 3235–3238

```
3237 Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("[FUserManagerEOS::DumpRecentPlayers] This method is not supported."))
```

<a id="sym-553922"></a>

## FUserManagerEOS::HandleFriendsExec

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3240 · function

```
bool FUserManagerEOS::HandleFriendsExec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 3240–3328

```
3242 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3244   Объявляет — bool bWasHandled = true;
3245   Если (FParse::Command(&Cmd, TEXT("ReadFriendsList")))
3247     Объявляет — int LocalUserNum = FCString::Atoi(*FParse::Token(Cmd, false));
3249     Объявляет — FString FriendsList = FParse::Token(Cmd, false);
3251     Вызывает ReadFriendsList(LocalUserNum, FriendsList, FOnReadFriendsListComplete())
3253   Иначе
3253     Если (FParse::Command(&Cmd, TEXT("GetFriendsList")))
3255       Объявляет — int LocalUserNum = FCString::Atoi(*FParse::Token(Cmd, false));
3257       Объявляет — FString FriendsList = FParse::Token(Cmd, false);
3259       Объявляет — TArray< TSharedRef<FOnlineFriend> > Friends;
3261       Если (GetFriendsList(LocalUserNum, FriendsList, Friends))
3263         Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("FUserManagerEOS::GetFriendsList returned %d friends"), Friends.Num())
3266         Цикл — for (int32 Index = 0; Index < Friends.Num(); Index++)
3268           Объявляет — const FOnlineFriend& Friend = *Friends[Index];
3269           Объявляет — const FOnlineUserPresence& Presence = Friend.GetPresence();
3270           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t%s has unique id (%s)"), *Friend.GetDisplayName(), *Friend.GetUserId()->ToDebugString())
3271           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Invite status (%s)"), EInviteStatus::ToString(Friend.GetInviteStatus()))
3272           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Presence: %s"), *Presence.Status.StatusStr)
3273           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t State: %s"), EOnlinePresenceState::ToString(Presence.Status.State))
3274           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsOnline (%s)"), Presence.bIsOnline ? TEXT("true") : TEXT("false"))
3275           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlaying (%s)"), Presence.bIsPlaying ? TEXT("true") : TEXT("false"))
3276           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlayingThisGame (%s)"), Presence.bIsPlayingThisGame ? TEXT("true") : TEXT("false"))
3277           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsJoinable (%s)"), Presence.bIsJoinable ? TEXT("true") : TEXT("false"))
3278           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bHasVoiceSupport (%s)"), Presence.bHasVoiceSupport ? TEXT("true") : TEXT("false"))
3282     Иначе
3282       Если (FParse::Command(&Cmd, TEXT("GetFriend")))
3284         Объявляет — int LocalUserNum = FCString::Atoi(*FParse::Token(Cmd, false));
3286         Объявляет — FString FriendUserIdStr = FParse::Token(Cmd, false);
3287         Объявляет — FUniqueNetIdEOSRef FriendEosId = FUniqueNetIdEOSRegistry::FindOrAdd(FriendUserIdStr);
3289         Объявляет — FString FriendsList = FParse::Token(Cmd, false);
3291         Объявляет — TSharedPtr<FOnlineFriend> Friend = GetFriend(LocalUserNum, *FriendEosId, FriendsList);
3292         Если (Friend.IsValid())
3294           Объявляет — const FOnlineUserPresence& Presence = Friend->GetPresence();
3295           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t%s has unique id (%s)"), *Friend->GetDisplayName(), *Friend->GetUserId()->ToDebugString())
3296           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Invite status (%s)"), EInviteStatus::ToString(Friend->GetInviteStatus()))
3297           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t Presence: %s"), *Presence.Status.StatusStr)
3298           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t State: %s"), EOnlinePresenceState::ToString(Presence.Status.State))
3299           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsOnline (%s)"), Presence.bIsOnline ? TEXT("true") : TEXT("false"))
3300           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlaying (%s)"), Presence.bIsPlaying ? TEXT("true") : TEXT("false"))
3301           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsPlayingThisGame (%s)"), Presence.bIsPlayingThisGame ? TEXT("true") : TEXT("false"))
3302           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bIsJoinable (%s)"), Presence.bIsJoinable ? TEXT("true") : TEXT("false"))
3303           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("\t\t bHasVoiceSupport (%s)"), Presence.bHasVoiceSupport ? TEXT("true") : TEXT("false"))
3306       Иначе
3306         Если (FParse::Command(&Cmd, TEXT("IsFriend")))
3308           Объявляет — int LocalUserNum = FCString::Atoi(*FParse::Token(Cmd, false));
3310           Объявляет — FString FriendUserIdStr = FParse::Token(Cmd, false);
3311           Объявляет — FUniqueNetIdEOSRef FriendEosId = FUniqueNetIdEOSRegistry::FindOrAdd(FriendUserIdStr);
3313           Объявляет — FString FriendsList = FParse::Token(Cmd, false);
3315           Объявляет — bool bIsFriend = IsFriend(LocalUserNum, *FriendEosId, FriendsList);
3316           Вызывает UE_LOG_ONLINE_FRIEND(Log, TEXT("UserId=%s bIsFriend=%s"), *FriendUserIdStr, *LexToString(bIsFriend))
3318         Иначе
3320           Вызывает UE_LOG_ONLINE_FRIEND(Warning, TEXT("Unknown FRIENDS command: %s"), *FParse::Token(Cmd, true))
3321           Записывает в bWasHandled значение false
3324   Возвращает bWasHandled
3325   Ветка препроцессора — #else
3326     Возвращает false
```

<a id="sym-553923"></a>

## FPresenceStrings::FPresenceStrings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3334 · function

```
FPresenceStrings::FPresenceStrings(const FString & InKey,const FString & InValue)
```

AST · строки 3334–3337

```
3335 Инициализирует — : Key(*InKey), Value(*InValue)
3336 Пустое тело функции.
```

<a id="sym-553924"></a>

## FRichTextOptions::FRichTextOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3345 · function

```
FRichTextOptions::FRichTextOptions()
```

AST · строки 3345–3351

```
3345 Инициализирует — : EOS_PresenceModification_SetRawRichTextOptions()
3348 Записывает в ApiVersion значение 1
3349 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_SETRAWRICHTEXT_API_LATEST, 1)
3350 Записывает в RichText значение RichTextAnsi
```

<a id="sym-553925"></a>

## FUserManagerEOS::SetPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3357 · function

```
void FUserManagerEOS::SetPresence(const FUniqueNetId & UserId,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 3357–3443

```
3359 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(UserId);
3360 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3361 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
3363   Вызывает UE_LOG_ONLINE(Error, TEXT("Can't SetPresence() for user (%s) since they are not logged in"), *EOSID.ToDebugString())
3364   Завершает вызов без значения
3367 Объявляет — EOS_HPresenceModification ChangeHandle = nullptr;
3368 Объявляет — EOS_Presence_CreatePresenceModificationOptions Options = { };
3369 Записывает в Options.ApiVersion значение 1
3370 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_CREATEPRESENCEMODIFICATION_API_LATEST, 1)
3371 Записывает в Options.LocalUserId значение AccountId
3372 Вызывает EOS_Presence_CreatePresenceModification(EOSSubsystem->PresenceHandle, &Options, &ChangeHandle)
3373 Если (ChangeHandle == nullptr)
3375   Вызывает UE_LOG_ONLINE(Error, TEXT("Failed to create a modification handle for setting presence"))
3376   Завершает вызов без значения
3379 Объявляет — EOS_PresenceModification_SetStatusOptions StatusOptions = { };
3380 Записывает в StatusOptions.ApiVersion значение 1
3381 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_SETSTATUS_API_LATEST, 1)
3382 Записывает в StatusOptions.Status значение ToEOS_Presence_EStatus(Status.State)
3383 Объявляет — EOS_EResult SetStatusResult = EOS_PresenceModification_SetStatus(ChangeHandle, &StatusOptions);
3384 Если (SetStatusResult != EOS_EResult::EOS_Success)
3386   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_PresenceModification_SetStatus() failed with result code (%d)"), (int32)SetStatusResult)
3390 Объявляет — FRichTextOptions TextOptions;
3391 Вызывает FCStringAnsi::Strncpy(TextOptions.RichTextAnsi, TCHAR_TO_UTF8(*Status.StatusStr), EOS_PRESENCE_RICH_TEXT_MAX_VALUE_LENGTH)
3392 Объявляет — EOS_EResult SetRichTextResult = EOS_PresenceModification_SetRawRichText(ChangeHandle, &TextOptions);
3393 Если (SetRichTextResult != EOS_EResult::EOS_Success)
3395   Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_PresenceModification_SetRawRichText() failed with result code (%s)"), *LexToString(SetRichTextResult))
3398 Объявляет — TArray<FPresenceStrings, TInlineAllocator<EOS_PRESENCE_DATA_MAX_KEYS>> RawStrings;
3399 Объявляет — TArray<EOS_Presence_DataRecord, TInlineAllocator<EOS_PRESENCE_DATA_MAX_KEYS>> Records;
3400 Объявляет — int32 CurrentIndex = 0;
3402 Цикл — for (FPresenceProperties::TConstIterator It(Status.Properties); It && CurrentIndex < EOS_PRESENCE_DATA_MAX_KEYS; ++It, ++CurrentIndex)
3404   Объявляет — const FPresenceStrings& RawString = RawStrings.Emplace_GetRef(It.Key(), It.Value().ToString());
3406   Объявляет — EOS_Presence_DataRecord& Record = Records.Emplace_GetRef();
3407   Записывает в Record.ApiVersion значение 1
3408   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_DATARECORD_API_LATEST, 1)
3409   Записывает в Record.Key значение RawString.Key.Get()
3410   Записывает в Record.Value значение RawString.Value.Get()
3413 Если (Records.Num() > 0)
3415   Объявляет — EOS_PresenceModification_SetDataOptions DataOptions = { };
3416   Записывает в DataOptions.ApiVersion значение 1
3417   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_SETDATA_API_LATEST, 1)
3418   Записывает в DataOptions.RecordsCount значение Records.Num()
3419   Записывает в DataOptions.Records значение Records.GetData()
3420   Объявляет — EOS_EResult SetDataResult = EOS_PresenceModification_SetData(ChangeHandle, &DataOptions);
3421   Если (SetDataResult != EOS_EResult::EOS_Success)
3423     Вызывает UE_LOG_ONLINE(Error, TEXT("EOS_PresenceModification_SetData() failed with result code (%s)"), *LexToString(SetDataResult))
3427 Объявляет — FSetPresenceCallback* CallbackObj = new FSetPresenceCallback(AsWeak());
3428 Записывает в CallbackObj->CallbackLambda значение [this, Delegate](const EOS_Presence_SetPresenceCallbackInfo* Data) { const bool bSuccess = Data->ResultCode == EOS_EResult::EOS_Success; UE_CLOG_ONLINE(!bSuccess, Error, TEXT("SetPresence() failed with result code (%s)"), *LexToString(Data->ResultCode)); Delegate.ExecuteIfBound(*GetLocalUniqueNetIdEOS(Data->LocalUserId), bSuccess); }
3435 Объявляет — EOS_Presence_SetPresenceOptions PresOptions = { };
3436 Записывает в PresOptions.ApiVersion значение 1
3437 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_SETPRESENCE_API_LATEST, 1)
3438 Записывает в PresOptions.LocalUserId значение AccountId
3439 Записывает в PresOptions.PresenceModificationHandle значение ChangeHandle
3441 Вызывает EOS_Presence_SetPresence(EOSSubsystem->PresenceHandle, &PresOptions, CallbackObj, CallbackObj->GetCallbackPtr())
3442 Вызывает EOS_PresenceModification_Release(ChangeHandle)
```

<a id="sym-553926"></a>

## FUserManagerEOS::SetPresence::__anon2870e03a3a02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3429 · function

```
FUserManagerEOS::SetPresence::__anon2870e03a3a02(const EOS_Presence_SetPresenceCallbackInfo* Data)
```

Лямбда AST · строки 3429–3433

```
3428 Захват лямбды — [this, Delegate]
3430 Объявляет — const bool bSuccess = Data->ResultCode == EOS_EResult::EOS_Success;
3431 Вызывает UE_CLOG_ONLINE(!bSuccess, Error, TEXT("SetPresence() failed with result code (%s)"), *LexToString(Data->ResultCode))
3432 Вызывает Delegate.ExecuteIfBound(*GetLocalUniqueNetIdEOS(Data->LocalUserId), bSuccess)
```

<a id="sym-553927"></a>

## FUserManagerEOS::QueryPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3447 · function

```
void FUserManagerEOS::QueryPresence(const FUniqueNetId & UserId,const FOnPresenceTaskCompleteDelegate & Delegate)
```

AST · строки 3447–3506

```
3449 Если (DefaultLocalUser < 0)
3451   Вызывает UE_LOG_ONLINE(Error, TEXT("Can't QueryPresence() due to no users being signed in"))
3452   Вызывает Delegate.ExecuteIfBound(UserId, false)
3453   Завершает вызов без значения
3456 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(UserId);
3457 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3458 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
3460   Вызывает UE_LOG_ONLINE(Error, TEXT("Can't QueryPresence(%s) for unknown unique net id"), *EOSID.ToDebugString())
3461   Вызывает Delegate.ExecuteIfBound(UserId, false)
3462   Завершает вызов без значения
3465 Объявляет — EOS_Presence_HasPresenceOptions HasOptions = { };
3466 Записывает в HasOptions.ApiVersion значение 1
3467 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_HASPRESENCE_API_LATEST, 1)
3468 Записывает в HasOptions.LocalUserId значение GetLocalEpicAccountId(DefaultLocalUser)
3469 Записывает в HasOptions.TargetUserId значение AccountId
3470 Объявляет — EOS_Bool bHasPresence = EOS_Presence_HasPresence(EOSSubsystem->PresenceHandle, &HasOptions);
3471 Если (bHasPresence == EOS_FALSE)
3473   Объявляет — FQueryPresenceCallback* CallbackObj = new FQueryPresenceCallback(AsWeak());
3474   Записывает в CallbackObj->CallbackLambda значение [this, Delegate](const EOS_Presence_QueryPresenceCallbackInfo* Data) { // If we were able to retrieve a UniqueNetId to pass to this method, it must already be registered const FUniqueNetIdEOSRef NetIdPtr = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId); if (Data->ResultCode == EOS_EResult::EOS_Success) { // Update the presence data to the most recent UpdatePresence(DefaultLocalUser, Data->TargetUserId); Delegate.ExecuteIfBound(*NetIdPtr, true); } else { UE_LOG_ONLINE(Error, TEXT("QueryPresence() for user (%s) failed with result code (%s)"), *NetIdPtr->ToString(), *LexToString(Data->ResultCode)); Delegate.ExecuteIfBound(*FUniqueNetIdEOS::EmptyId(), false); } }
3493   Объявляет — EOS_Presence_QueryPresenceOptions Options = { };
3494   Записывает в Options.ApiVersion значение 1
3495   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_QUERYPRESENCE_API_LATEST, 1)
3496   Записывает в Options.LocalUserId значение HasOptions.LocalUserId
3497   Записывает в Options.TargetUserId значение HasOptions.TargetUserId
3498   Вызывает EOS_Presence_QueryPresence(EOSSubsystem->PresenceHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3499   Завершает вызов без значения
3503 Вызывает UpdatePresence(DefaultLocalUser, HasOptions.TargetUserId)
3505 Вызывает Delegate.ExecuteIfBound(UserId, true)
```

<a id="sym-553928"></a>

## FUserManagerEOS::QueryPresence::__anon2870e03a3b02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3475 · function

```
FUserManagerEOS::QueryPresence::__anon2870e03a3b02(const EOS_Presence_QueryPresenceCallbackInfo* Data)
```

Лямбда AST · строки 3475–3490

```
3474 Захват лямбды — [this, Delegate]
3477 Объявляет — const FUniqueNetIdEOSRef NetIdPtr = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId);
3479 Если (Data->ResultCode == EOS_EResult::EOS_Success)
3482   Вызывает UpdatePresence(DefaultLocalUser, Data->TargetUserId)
3483   Вызывает Delegate.ExecuteIfBound(*NetIdPtr, true)
3485 Иначе
3487   Вызывает UE_LOG_ONLINE(Error, TEXT("QueryPresence() for user (%s) failed with result code (%s)"), *NetIdPtr->ToString(), *LexToString(Data->ResultCode))
3488   Вызывает Delegate.ExecuteIfBound(*FUniqueNetIdEOS::EmptyId(), false)
```

<a id="sym-553929"></a>

## FUserManagerEOS::PresenceChanged

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3508 · function

```
void FUserManagerEOS::PresenceChanged(const EOS_Presence_PresenceChangedCallbackInfo * Data)
```

AST · строки 3508–3519

```
3510 Объявляет — const int32 LocalUserNum = GetLocalUserNumFromEpicAccountId(Data->LocalUserId);
3512 Если (IsLocalUserValid(LocalUserNum))
3514   Если (FUniqueNetIdEOSRegistry::Find(Data->PresenceUserId))
3516     Вызывает UpdatePresence(LocalUserNum, Data->PresenceUserId)
```

<a id="sym-553930"></a>

## FUserManagerEOS::UpdatePresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3521 · function

```
void FUserManagerEOS::UpdatePresence(int32 LocalUserNum,EOS_EpicAccountId AccountId)
```

AST · строки 3521–3573

```
3523 Объявляет — EOS_Presence_Info* PresenceInfo = nullptr;
3524 Объявляет — EOS_Presence_CopyPresenceOptions Options = { };
3525 Записывает в Options.ApiVersion значение 3
3526 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PRESENCE_COPYPRESENCE_API_LATEST, 3)
3527 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
3528 Записывает в Options.TargetUserId значение AccountId
3529 Объявляет — EOS_EResult CopyResult = EOS_Presence_CopyPresence(EOSSubsystem->PresenceHandle, &Options, &PresenceInfo);
3530 Если (CopyResult == EOS_EResult::EOS_Success)
3532   Объявляет — const FUniqueNetIdEOSRef& NetId = FUniqueNetIdEOSRegistry::FindChecked(AccountId);
3535   Если (!UniqueNetIdToOnlineUserPresenceMap.Contains(NetId))
3537     Объявляет — FOnlineUserPresenceRef PresenceRef = MakeShareable(new FOnlineUserPresence());
3538     Вызывает UniqueNetIdToOnlineUserPresenceMap.Emplace(NetId, PresenceRef)
3541   Объявляет — FOnlineUserPresenceRef PresenceRef = UniqueNetIdToOnlineUserPresenceMap[NetId];
3542   Объявляет — const FString ProductId(UTF8_TO_TCHAR(PresenceInfo->ProductId));
3543   Объявляет — const FString ProdVersion(UTF8_TO_TCHAR(PresenceInfo->ProductVersion));
3544   Объявляет — const FString Platform(UTF8_TO_TCHAR(PresenceInfo->Platform));
3546   Записывает в PresenceRef->Status.State значение ToEOnlinePresenceState(PresenceInfo->Status)
3547   Записывает в PresenceRef->Status.StatusStr значение UTF8_TO_TCHAR(PresenceInfo->RichText)
3548   Записывает в PresenceRef->bIsOnline значение PresenceRef->Status.State == EOnlinePresenceState::Online
3549   Записывает в PresenceRef->bIsPlaying значение !ProductId.IsEmpty()
3550   Записывает в PresenceRef->bIsPlayingThisGame значение ProductId == EOSSubsystem->ProductId && ProdVersion == EOSSubsystem->EOSSDKManager->GetProductVersion()
3553   Вызывает PresenceRef->Status.Properties.Add(TEXT("ProductId"), ProductId)
3554   Вызывает PresenceRef->Status.Properties.Add(TEXT("ProductVersion"), ProdVersion)
3555   Вызывает PresenceRef->Status.Properties.Add(TEXT("Platform"), Platform)
3556   Цикл — for (int32 Index = 0; Index < PresenceInfo->RecordsCount; Index++)
3558     Объявляет — const EOS_Presence_DataRecord& Record = PresenceInfo->Records[Index];
3559     Вызывает PresenceRef->Status.Properties.Add(Record.Key, UTF8_TO_TCHAR(Record.Value))
3563   Вызывает UpdateFriendPresence(NetId, PresenceRef)
3565   Вызывает TriggerOnPresenceReceivedDelegates(*NetId, PresenceRef)
3567   Вызывает EOS_Presence_Info_Release(PresenceInfo)
3569 Иначе
3571   Вызывает UE_LOG_ONLINE(Error, TEXT("Failed to copy presence data with error code (%s)"), *LexToString(CopyResult))
```

<a id="sym-553931"></a>

## FUserManagerEOS::UpdateFriendPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3575 · function

```
void FUserManagerEOS::UpdateFriendPresence(const FUniqueNetIdEOSRef & FriendId,FOnlineUserPresenceRef Presence)
```

AST · строки 3575–3593

```
3577 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
3579   Если (LocalUsers.IsValidIndex(Index))
3581     Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[Index];
3583     Если (FFriendsListEOSPtr FriendsList = LocalUser.FriendsList)
3585       Объявляет — FOnlineFriendEOSPtr Friend = FriendsList->GetByNetId(FriendId);
3586       Если (Friend.IsValid())
3588         Вызывает Friend->SetPresence(Presence)
```

<a id="sym-553932"></a>

## FUserManagerEOS::GetCachedPresence

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3595 · function

```
EOnlineCachedResult::Type FUserManagerEOS::GetCachedPresence(const FUniqueNetId & UserId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

AST · строки 3595–3604

```
3597 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(UserId);
3598 Если (UniqueNetIdToOnlineUserPresenceMap.Contains(EOSID.AsShared()))
3600   Записывает в OutPresence значение UniqueNetIdToOnlineUserPresenceMap[EOSID.AsShared()]
3601   Возвращает EOnlineCachedResult::Success
3603 Возвращает EOnlineCachedResult::NotFound
```

<a id="sym-553933"></a>

## FUserManagerEOS::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3606 · function

```
EOnlineCachedResult::Type FUserManagerEOS::GetCachedPresenceForApp(const FUniqueNetId &,const FUniqueNetId & UserId,const FString &,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

Возвращает результат GetCachedPresence с аргументами UserId, OutPresence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3606–3609

```
3608 Возвращает GetCachedPresence(UserId, OutPresence)
```

<a id="sym-553934"></a>

## FUserManagerEOS::QueryUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3611 · function

```
bool FUserManagerEOS::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

AST · строки 3611–3668

```
3613 Объявляет — const FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
3614 Если (!LocalUser.OngoingQueryUserInfoAccounts.IsEmpty())
3616   Вызывает UE_LOG_ONLINE(Verbose, TEXT("[FUserManagerEOS::QueryUserInfo] User Info query already ongoing for local user %d"), LocalUserNum)
3617   Вызывает TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, false, TArray<FUniqueNetIdRef>(), FString())
3620 Объявляет — TArray<FString> UserEasIdsNeedingExternalMappings;
3621 Вызывает UserEasIdsNeedingExternalMappings.Reserve(UserIds.Num())
3624 Перебор — for (const FUniqueNetIdRef& NetId : UserIds)
3626   Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(*NetId);
3629   Если (IsLocalUser(EOSID))
3631     Переходит к следующей итерации — continue;
3635   Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3636   Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_TRUE)
3638     Объявляет — const FRemoteUserProcessedCallback Callback = [this, LocalUserNum](bool bWasSuccessful, FUniqueNetIdEOSRef RemoteUserNetId, const FString& ErrorStr) { static TArray<FUniqueNetIdRef> ProcessedIds; ProcessedIds.Add(RemoteUserNetId); if(GetLocalUserChecked(LocalUserNum).OngoingQueryUserInfoAccounts.IsEmpty()) { TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, bWasSuccessful, ProcessedIds, ErrorStr); ProcessedIds.Empty(); } };
3652     Если (UniqueNetIdToUserRefMap.Contains(EOSID.AsShared()))
3654       Вызывает ReadUserInfo(LocalUserNum, AccountId, Callback)
3656     Иначе
3659       Вызывает UserEasIdsNeedingExternalMappings.Add(LexToString(AccountId))
3662       Вызывает AddRemotePlayer(LocalUserNum, AccountId, Callback)
3667 Возвращает true
```

<a id="sym-553935"></a>

## FUserManagerEOS::QueryUserInfo::__anon2870e03a3c02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3639 · function

```
FUserManagerEOS::QueryUserInfo::__anon2870e03a3c02(bool bWasSuccessful, FUniqueNetIdEOSRef RemoteUserNetId, const FString& ErrorStr)
```

Лямбда AST · строки 3639–3649

```
3638 Захват лямбды — [this, LocalUserNum]
3640 Объявляет — static TArray<FUniqueNetIdRef> ProcessedIds;
3641 Вызывает ProcessedIds.Add(RemoteUserNetId)
3643 Если (GetLocalUserChecked(LocalUserNum).OngoingQueryUserInfoAccounts.IsEmpty())
3645   Вызывает TriggerOnQueryUserInfoCompleteDelegates(LocalUserNum, bWasSuccessful, ProcessedIds, ErrorStr)
3647   Вызывает ProcessedIds.Empty()
```

<a id="sym-553936"></a>

## FUserManagerEOS::ReadUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3672 · function

```
void FUserManagerEOS::ReadUserInfo(int32 LocalUserNum,EOS_EpicAccountId EpicAccountId,const FRemoteUserProcessedCallback & Callback)
```

AST · строки 3672–3710

```
3674 Объявляет — FReadUserInfoCallback* CallbackObj = new FReadUserInfoCallback(AsWeak());
3675 Записывает в CallbackObj->CallbackLambda значение [this, LocalUserNum, EpicAccountId, Callback](const EOS_UserInfo_QueryUserInfoCallbackInfo* Data) { const FUniqueNetIdEOSRef EOSId = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId); const bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success; FString ErrorStr; if (bWasSuccessful) { IAttributeAccessInterfaceRef AttributeAccessRef = UniqueNetIdToUserRefMap[EOSId]; UpdateUserInfo(AttributeAccessRef, Data->LocalUserId, Data->TargetUserId); } else { ErrorStr = LexToString(Data->ResultCode); } // We mark this player as processed if it exists if(IsLocalUserValid(LocalUserNum)) { GetLocalUserChecked(LocalUserNum).OngoingQueryUserInfoAccounts.RemoveSwap(EpicAccountId, EAllowShrinking::No); } Callback(bWasSuccessful, EOSId, ErrorStr); }
3701 Объявляет — EOS_UserInfo_QueryUserInfoOptions Options = { };
3702 Записывает в Options.ApiVersion значение 1
3703 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_QUERYUSERINFO_API_LATEST, 1)
3704 Записывает в Options.LocalUserId значение GetLocalEpicAccountId(LocalUserNum)
3705 Записывает в Options.TargetUserId значение EpicAccountId
3706 Вызывает EOS_UserInfo_QueryUserInfo(EOSSubsystem->UserInfoHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3709 Вызывает GetLocalUserChecked(LocalUserNum).OngoingQueryUserInfoAccounts.Add(EpicAccountId)
```

<a id="sym-553937"></a>

## FUserManagerEOS::ReadUserInfo::__anon2870e03a3d02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3676 · function

```
FUserManagerEOS::ReadUserInfo::__anon2870e03a3d02(const EOS_UserInfo_QueryUserInfoCallbackInfo* Data)
```

Лямбда AST · строки 3676–3699

```
3675 Захват лямбды — [this, LocalUserNum, EpicAccountId, Callback]
3677 Объявляет — const FUniqueNetIdEOSRef EOSId = FUniqueNetIdEOSRegistry::FindChecked(Data->TargetUserId);
3679 Объявляет — const bool bWasSuccessful = Data->ResultCode == EOS_EResult::EOS_Success;
3680 Объявляет — FString ErrorStr;
3682 Если (bWasSuccessful)
3684   Объявляет — IAttributeAccessInterfaceRef AttributeAccessRef = UniqueNetIdToUserRefMap[EOSId];
3685   Вызывает UpdateUserInfo(AttributeAccessRef, Data->LocalUserId, Data->TargetUserId)
3687 Иначе
3689   Записывает в ErrorStr значение LexToString(Data->ResultCode)
3693 Если (IsLocalUserValid(LocalUserNum))
3695   Вызывает GetLocalUserChecked(LocalUserNum).OngoingQueryUserInfoAccounts.RemoveSwap(EpicAccountId, EAllowShrinking::No)
3698 Вызывает Callback(bWasSuccessful, EOSId, ErrorStr)
```

<a id="sym-553938"></a>

## FUserManagerEOS::GetAllUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3712 · function

```
bool FUserManagerEOS::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<FOnlineUser>> & OutUsers)
```

AST · строки 3712–3728

```
3714 Вызывает OutUsers.Reset()
3716 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
3718   Если (LocalUsers.IsValidIndex(Index))
3720     Если (const FUserOnlineAccountEOSPtr UserOnlineAccount = LocalUsers[Index].UserOnlineAccount)
3722       Вызывает OutUsers.Add(UserOnlineAccount.ToSharedRef())
3727 Возвращает true
```

<a id="sym-553939"></a>

## FUserManagerEOS::GetUserInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3730 · function

```
TSharedPtr<FOnlineUser> FUserManagerEOS::GetUserInfo(int32 LocalUserNum,const FUniqueNetId & UserId)
```

AST · строки 3730–3748

```
3732 Объявляет — TSharedPtr<FOnlineUser> OnlineUser;
3734 Цикл — for (int32 Index = 0; Index < LocalUsers.GetMaxIndex(); Index++)
3736   Если (LocalUsers.IsValidIndex(Index))
3738     Объявляет — const FLocalUserEOS& LocalUser = LocalUsers[Index];
3740     Если (*LocalUser.UniqueNetId == UserId && LocalUser.UserOnlineAccount.IsValid())
3742       Записывает в OnlineUser значение LocalUser.UserOnlineAccount
3747 Возвращает OnlineUser
```

<a id="sym-553940"></a>

## FQueryByDisplayNameOptions::FQueryByDisplayNameOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3753 · function

```
FQueryByDisplayNameOptions::FQueryByDisplayNameOptions()
```

AST · строки 3753–3759

```
3753 Инициализирует — : EOS_UserInfo_QueryUserInfoByDisplayNameOptions()
3756 Записывает в ApiVersion значение 1
3757 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_USERINFO_QUERYUSERINFOBYDISPLAYNAME_API_LATEST, 1)
3758 Записывает в DisplayName значение DisplayNameAnsi
```

<a id="sym-553941"></a>

## FUserManagerEOS::QueryUserIdMapping

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3765 · function

```
bool FUserManagerEOS::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate)
```

AST · строки 3765–3817

```
3767 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(UserId);
3768 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3769 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
3771   Вызывает UE_LOG_ONLINE(Error, TEXT("Specified local user (%s) is not known"), *EOSID.ToDebugString())
3772   Вызывает Delegate.ExecuteIfBound(false, UserId, DisplayNameOrEmail, *FUniqueNetIdEOS::EmptyId(), FString::Printf(TEXT("Specified local user (%s) is not known"), *EOSID.ToDebugString()))
3773   Возвращает false
3775 Объявляет — int32 LocalUserNum = GetLocalUserNumFromUniqueNetId(UserId);
3777 Объявляет — FQueryInfoByNameCallback* CallbackObj = new FQueryInfoByNameCallback(AsWeak());
3778 Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, DisplayNameOrEmail, this, Delegate](const EOS_UserInfo_QueryUserInfoByDisplayNameCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (GetLoginStatus(LocalUserNum) != ELoginStatus::LoggedIn) { // Handle the user logging out while a read is in progress Result = EOS_EResult::EOS_InvalidUser; } FString ErrorString; bool bWasSuccessful = Result == EOS_EResult::EOS_Success; if (bWasSuccessful) { FUniqueNetIdEOSPtr NetId = FUniqueNetIdEOSRegistry::Find(Data->TargetUserId); bool bIsNetIdRegistered = NetId.IsValid() ? UniqueNetIdToUserRefMap.Contains(NetId.ToSharedRef()) : false; if (!bIsNetIdRegistered) { const FRemoteUserProcessedCallback Callback = [this, LocalUserNum, DisplayNameOrEmail, Delegate](bool bWasSuccessful, FUniqueNetIdEOSRef RemotePlayerNetId, const FString& ErrorStr) { Delegate.ExecuteIfBound(bWasSuccessful, *GetLocalUserChecked(LocalUserNum).UniqueNetId, DisplayNameOrEmail, *RemotePlayerNetId, ErrorStr); }; // Registering the player will also query the presence/user info data AddRemotePlayer(LocalUserNum, Data->TargetUserId, Callback); } } else { ErrorString = FString::Printf(TEXT("QueryUserIdMapping(%d, '%s') failed with EOS result code (%s)"), DefaultLocalUser, *DisplayNameOrEmail, *LexToString(Result)); } Delegate.ExecuteIfBound(false, *FUniqueNetIdEOS::EmptyId(), DisplayNameOrEmail, *FUniqueNetIdEOS::EmptyId(), ErrorString); }
3811 Объявляет — FQueryByDisplayNameOptions Options;
3812 Вызывает FCStringAnsi::Strncpy(Options.DisplayNameAnsi, TCHAR_TO_UTF8(*DisplayNameOrEmail), EOS_OSS_STRING_BUFFER_LENGTH)
3813 Записывает в Options.LocalUserId значение AccountId
3814 Вызывает EOS_UserInfo_QueryUserInfoByDisplayName(EOSSubsystem->UserInfoHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3816 Возвращает true
```

<a id="sym-553942"></a>

## FUserManagerEOS::QueryUserIdMapping::__anon2870e03a3e02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3779 · function

```
FUserManagerEOS::QueryUserIdMapping::__anon2870e03a3e02(const EOS_UserInfo_QueryUserInfoByDisplayNameCallbackInfo* Data)
```

Лямбда AST · строки 3779–3809

```
3778 Захват лямбды — [LocalUserNum, DisplayNameOrEmail, this, Delegate]
3780 Объявляет — EOS_EResult Result = Data->ResultCode;
3781 Если (GetLoginStatus(LocalUserNum) != ELoginStatus::LoggedIn)
3784   Записывает в Result значение EOS_EResult::EOS_InvalidUser
3787 Объявляет — FString ErrorString;
3788 Объявляет — bool bWasSuccessful = Result == EOS_EResult::EOS_Success;
3789 Если (bWasSuccessful)
3791   Объявляет — FUniqueNetIdEOSPtr NetId = FUniqueNetIdEOSRegistry::Find(Data->TargetUserId);
3792   Объявляет — bool bIsNetIdRegistered = NetId.IsValid() ? UniqueNetIdToUserRefMap.Contains(NetId.ToSharedRef()) : false;
3793   Если (!bIsNetIdRegistered)
3795     Объявляет — const FRemoteUserProcessedCallback Callback = [this, LocalUserNum, DisplayNameOrEmail, Delegate](bool bWasSuccessful, FUniqueNetIdEOSRef RemotePlayerNetId, const FString& ErrorStr) { Delegate.ExecuteIfBound(bWasSuccessful, *GetLocalUserChecked(LocalUserNum).UniqueNetId, DisplayNameOrEmail, *RemotePlayerNetId, ErrorStr); };
3801     Вызывает AddRemotePlayer(LocalUserNum, Data->TargetUserId, Callback)
3804 Иначе
3806   Записывает в ErrorString значение FString::Printf(TEXT("QueryUserIdMapping(%d, '%s') failed with EOS result code (%s)"), DefaultLocalUser, *DisplayNameOrEmail, *LexToString(Result))
3808 Вызывает Delegate.ExecuteIfBound(false, *FUniqueNetIdEOS::EmptyId(), DisplayNameOrEmail, *FUniqueNetIdEOS::EmptyId(), ErrorString)
```

<a id="sym-553943"></a>

## FUserManagerEOS::QueryUserIdMapping::__anon2870e03a3e02::__anon2870e03a3f02

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3796 · function

```
FUserManagerEOS::QueryUserIdMapping::__anon2870e03a3e02::__anon2870e03a3f02(bool bWasSuccessful, FUniqueNetIdEOSRef RemotePlayerNetId, const FString& ErrorStr)
```

Лямбда AST · строки 3796–3798

```
3795 Захват лямбды — [this, LocalUserNum, DisplayNameOrEmail, Delegate]
3797 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, *GetLocalUserChecked(LocalUserNum).UniqueNetId, DisplayNameOrEmail, *RemotePlayerNetId, ErrorStr)
```

<a id="sym-553944"></a>

## FQueryByStringIdsOptions::FQueryByStringIdsOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3822 · function

```
FQueryByStringIdsOptions::FQueryByStringIdsOptions(const uint32 InNumStringIds,EOS_ProductUserId InLocalUserId,FString InAccountIdTypeStr)
```

AST · строки 3822–3839

```
3822 Инициализирует — : EOS_Connect_QueryExternalAccountMappingsOptions()
3825 Вызывает PointerArray.AddZeroed(InNumStringIds)
3826 Цикл — for (int32 Index = 0; Index < PointerArray.Num(); Index++)
3828   Записывает в PointerArray[Index] значение new char[EOS_CONNECT_EXTERNAL_ACCOUNT_ID_MAX_LENGTH+1]
3830 Записывает в ApiVersion значение 1
3831 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_QUERYEXTERNALACCOUNTMAPPINGS_API_LATEST, 1)
3832 Если (!LexFromString(AccountIdType, *InAccountIdTypeStr))
3834   Вызывает UE_LOG_ONLINE(Warning, TEXT("[%hs] Unable to parse AccountIdType [%s]"), __FUNCTION__, *InAccountIdTypeStr)
3836 Записывает в ExternalAccountIds значение (const char**)PointerArray.GetData()
3837 Записывает в ExternalAccountIdCount значение InNumStringIds
3838 Записывает в LocalUserId значение InLocalUserId
```

<a id="sym-553945"></a>

## FQueryByStringIdsOptions::~FQueryByStringIdsOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3841 · function

```
FQueryByStringIdsOptions::~FQueryByStringIdsOptions()
```

AST · строки 3841–3847

```
3843 Цикл — for (int32 Index = 0; Index < PointerArray.Num(); Index++)
3845   Операция — delete [] PointerArray[Index]
```

<a id="sym-553946"></a>

## FGetAccountMappingOptions::FGetAccountMappingOptions

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3854 · function

```
FGetAccountMappingOptions::FGetAccountMappingOptions()
```

AST · строки 3854–3861

```
3854 Инициализирует — : EOS_Connect_GetExternalAccountMappingsOptions()
3857 Записывает в ApiVersion значение 1
3858 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_CONNECT_GETEXTERNALACCOUNTMAPPINGS_API_LATEST, 1)
3859 Записывает в AccountIdType значение EOS_EExternalAccountType::EOS_EAT_EPIC
3860 Записывает в TargetExternalUserId значение AccountId
```

<a id="sym-553947"></a>

## FUserManagerEOS::QueryExternalIdMappings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3867 · function

```
bool FUserManagerEOS::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate)
```

AST · строки 3867–3957

```
3869 Объявляет — const FUniqueNetIdEOS& EOSID = FUniqueNetIdEOS::Cast(UserId);
3870 Объявляет — const EOS_EpicAccountId AccountId = EOSID.GetEpicAccountId();
3871 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_FALSE)
3873   Вызывает Delegate.ExecuteIfBound(false, UserId, QueryOptions, ExternalIds, FString::Printf(TEXT("User (%s) is not logged in, so can't query external account ids"), *EOSID.ToDebugString()))
3874   Возвращает false
3877 Если (ExternalIds.IsEmpty())
3879   Вызывает Delegate.ExecuteIfBound(false, UserId, QueryOptions, ExternalIds, FString::Printf(TEXT("List of ids to query is empty for User (%s), so can't query external account ids"), *EOSID.ToDebugString()))
3880   Возвращает false
3883 Объявляет — int32 LocalUserNum = GetLocalUserNumFromUniqueNetId(UserId);
3886 Вызывает GetLocalUserChecked(LocalUserNum).OngoingPlayerQueryExternalMappings.Append(ExternalIds)
3888 Объявляет — const EOS_ProductUserId LocalUserId = EOSID.GetProductUserId();
3889 Объявляет — const uint32 MaxBatchSize = EOS_CONNECT_QUERYEXTERNALACCOUNTMAPPINGS_MAX_ACCOUNT_IDS;
3890 Объявляет — const uint32 NumBatches = FMath::DivideAndRoundUp<uint32>(ExternalIds.Num(), MaxBatchSize);
3892 Цикл — for (uint32 BatchIdx = 0; BatchIdx < NumBatches; BatchIdx++)
3894   Объявляет — const uint32 BatchSrcOffset = BatchIdx * MaxBatchSize;
3895   Объявляет — const uint32 BatchSize = FMath::Min(ExternalIds.Num() - BatchSrcOffset, MaxBatchSize);
3898   Объявляет — FQueryByStringIdsOptions Options(BatchSize, LocalUserId, QueryOptions.AuthType);
3899   Цикл — for (uint32 DestIdx = 0, SrcIdx = BatchSrcOffset; DestIdx < BatchSize; DestIdx++, SrcIdx++)
3901     Вызывает FCStringAnsi::Strncpy(Options.PointerArray[DestIdx], TCHAR_TO_UTF8(*ExternalIds[SrcIdx]), EOS_CONNECT_EXTERNAL_ACCOUNT_ID_MAX_LENGTH+1)
3904   Объявляет — TArray<FString> BatchIds(ExternalIds.GetData() + BatchSrcOffset, BatchSize);
3905   Объявляет — FQueryByStringIdsCallback* CallbackObj = new FQueryByStringIdsCallback(AsWeak());
3906   Записывает в CallbackObj->CallbackLambda значение [LocalUserNum, QueryOptions, BatchIds = MoveTemp(BatchIds), this, Delegate](const EOS_Connect_QueryExternalAccountMappingsCallbackInfo* Data) { EOS_EResult Result = Data->ResultCode; if (GetLoginStatus(LocalUserNum) != ELoginStatus::LoggedIn) { // Handle the user logging out while a read is in progress Result = EOS_EResult::EOS_InvalidUser; } FString ErrorString; FUniqueNetIdEOSPtr EOSID = FUniqueNetIdEOS::EmptyId(); if (Result == EOS_EResult::EOS_Success) { EOSID = GetLocalUserChecked(LocalUserNum).UniqueNetId; FGetAccountMappingOptions Options; Options.LocalUserId = GetLocalProductUserId(LocalUserNum); // Get the product id for each epic account passed in for (const FString& StringId : BatchIds) { FCStringAnsi::Strncpy(Options.AccountId, TCHAR_TO_UTF8(*StringId), EOS_CONNECT_EXTERNAL_ACCOUNT_ID_MAX_LENGTH + 1); EOS_ProductUserId ProductUserId = EOS_Connect_GetExternalAccountMapping(EOSSubsystem->ConnectHandle, &Options); // Even if the ProductUserId retrieved above is null, we'll still add it to the registry, as that just means that the EAS account does not have a linked EOS account yet EOS_EpicAccountId AccountId = EOS_EpicAccountId_FromString(Options.AccountId); FUniqueNetIdEOSRegistry::FindOrAdd(AccountId, ProductUserId); } } else { ErrorString = FString::Printf(TEXT("EOS_Connect_QueryExternalAccountMappings() failed with result code (%s)"), *LexToString(Result)); } // Mark all queries as complete if (IsLocalUserValid(LocalUserNum)) { FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum); for (const FString& StringId : BatchIds) { LocalUser.OngoingPlayerQueryExternalMappings.RemoveSwap(StringId, EAllowShrinking::No); } } const bool bWasSuccessful = Result == EOS_EResult::EOS_Success; Delegate.ExecuteIfBound(bWasSuccessful, *EOSID, QueryOptions, BatchIds, ErrorString); }
3954   Вызывает EOS_Connect_QueryExternalAccountMappings(EOSSubsystem->ConnectHandle, &Options, CallbackObj, CallbackObj->GetCallbackPtr())
3956 Возвращает true
```

<a id="sym-553948"></a>

## FUserManagerEOS::QueryExternalIdMappings::__anon2870e03a4002

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3907 · function

```
FUserManagerEOS::QueryExternalIdMappings::__anon2870e03a4002(const EOS_Connect_QueryExternalAccountMappingsCallbackInfo* Data)
```

Лямбда AST · строки 3907–3952

```
3906 Захват лямбды — [LocalUserNum, QueryOptions, BatchIds = MoveTemp(BatchIds), this, Delegate]
3909 Объявляет — EOS_EResult Result = Data->ResultCode;
3910 Если (GetLoginStatus(LocalUserNum) != ELoginStatus::LoggedIn)
3913   Записывает в Result значение EOS_EResult::EOS_InvalidUser
3916 Объявляет — FString ErrorString;
3917 Объявляет — FUniqueNetIdEOSPtr EOSID = FUniqueNetIdEOS::EmptyId();
3918 Если (Result == EOS_EResult::EOS_Success)
3920   Записывает в EOSID значение GetLocalUserChecked(LocalUserNum).UniqueNetId
3922   Объявляет — FGetAccountMappingOptions Options;
3923   Записывает в Options.LocalUserId значение GetLocalProductUserId(LocalUserNum)
3925   Перебор — for (const FString& StringId : BatchIds)
3927     Вызывает FCStringAnsi::Strncpy(Options.AccountId, TCHAR_TO_UTF8(*StringId), EOS_CONNECT_EXTERNAL_ACCOUNT_ID_MAX_LENGTH + 1)
3928     Объявляет — EOS_ProductUserId ProductUserId = EOS_Connect_GetExternalAccountMapping(EOSSubsystem->ConnectHandle, &Options);
3931     Объявляет — EOS_EpicAccountId AccountId = EOS_EpicAccountId_FromString(Options.AccountId);
3932     Вызывает FUniqueNetIdEOSRegistry::FindOrAdd(AccountId, ProductUserId)
3935 Иначе
3937   Записывает в ErrorString значение FString::Printf(TEXT("EOS_Connect_QueryExternalAccountMappings() failed with result code (%s)"), *LexToString(Result))
3941 Если (IsLocalUserValid(LocalUserNum))
3943   Объявляет — FLocalUserEOS& LocalUser = GetLocalUserChecked(LocalUserNum);
3944   Перебор — for (const FString& StringId : BatchIds)
3946     Вызывает LocalUser.OngoingPlayerQueryExternalMappings.RemoveSwap(StringId, EAllowShrinking::No)
3950 Объявляет — const bool bWasSuccessful = Result == EOS_EResult::EOS_Success;
3951 Вызывает Delegate.ExecuteIfBound(bWasSuccessful, *EOSID, QueryOptions, BatchIds, ErrorString)
```

<a id="sym-553949"></a>

## FUserManagerEOS::GetExternalIdMappings

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3959 · function

```
void FUserManagerEOS::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

AST · строки 3959–3966

```
3961 Вызывает OutIds.Reset()
3962 Перебор — for (const FString& AccountIdStr : ExternalIds)
3964   Вызывает OutIds.Add(GetExternalIdMapping(QueryOptions, AccountIdStr))
```

<a id="sym-553950"></a>

## FUserManagerEOS::GetExternalIdMapping

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.cpp, строка 3968 · function

```
FUniqueNetIdPtr FUserManagerEOS::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

AST · строки 3968–3977

```
3970 Объявляет — FUniqueNetIdPtr NetId;
3971 Объявляет — EOS_EpicAccountId AccountId = EOS_EpicAccountId_FromString(TCHAR_TO_UTF8(*ExternalId));
3972 Если (EOS_EpicAccountId_IsValid(AccountId) == EOS_TRUE)
3974   Возвращает FUniqueNetIdEOSRegistry::Find(AccountId)
3976 Возвращает NetId
```

<a id="sym-553951"></a>

## FOnlineUserEOS::FOnlineUserEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 33 · function

```
FOnlineUserEOS::FOnlineUserEOS(FUniqueNetIdEOSRef InUserId,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 33–36

```
33 Инициализирует — : TOnlineUserEOS<FOnlineUser, IAttributeAccessInterface>(InUserId, InSubsystem)
35 Пустое тело функции.
```

<a id="sym-553952"></a>

## FOnlineUserEOS::~FOnlineUserEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 37 · prototype

```
FOnlineUserEOS::~FOnlineUserEOS()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553953"></a>

## FUserOnlineAccountEOS::FUserOnlineAccountEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 50 · function

```
FUserOnlineAccountEOS::FUserOnlineAccountEOS(FUniqueNetIdEOSRef InUserId,FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 50–53

```
51 Инициализирует — : TUserOnlineAccountEOS<FUserOnlineAccount>(InUserId, InSubsystem)
52 Пустое тело функции.
```

<a id="sym-553954"></a>

## FUserOnlineAccountEOS::~FUserOnlineAccountEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 54 · prototype

```
FUserOnlineAccountEOS::~FUserOnlineAccountEOS()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553955"></a>

## FOnlineFriendEOS::FOnlineFriendEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 67 · function

```
FOnlineFriendEOS::FOnlineFriendEOS(FUniqueNetIdEOSRef InUserId,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 67–70

```
67 Инициализирует — : TOnlineFriendEOS<FOnlineFriend>(InUserId, InSubsystem)
69 Пустое тело функции.
```

<a id="sym-553956"></a>

## FOnlineFriendEOS::FOnlineFriendEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 72 · function

```
FOnlineFriendEOS::FOnlineFriendEOS(FUniqueNetIdEOSRef InUserId,const TMap<FString,FString> & InUserAttributes,const FOnlineSubsystemEOS & InSubsystem)
```

AST · строки 72–75

```
72 Инициализирует — : TOnlineFriendEOS<FOnlineFriend>(InUserId, InUserAttributes, InSubsystem)
74 Пустое тело функции.
```

<a id="sym-553957"></a>

## FOnlineFriendEOS::~FOnlineFriendEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 77 · prototype

```
FOnlineFriendEOS::~FOnlineFriendEOS()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553958"></a>

## TOnlinePlayerList::TOnlinePlayerList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 96 · function

```
TOnlinePlayerList::TOnlinePlayerList(int32 InLocalUserNum,FUniqueNetIdEOSRef InOwningNetId)
```

AST · строки 96–100

```
97 Инициализирует — : LocalUserNum(InLocalUserNum) , OwningNetId(InOwningNetId)
99 Пустое тело функции.
```

<a id="sym-553959"></a>

## TOnlinePlayerList::GetList

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 102 · function

```
const TArray<ListClass> & TOnlinePlayerList::GetList()
```

Границы Ctags · строки 102–105

```
104 Возвращает ListEntries
```

<a id="sym-553960"></a>

## TOnlinePlayerList::Add

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 107 · function

```
void TOnlinePlayerList::Add(const FUniqueNetIdRef & InNetId,ListClass InListEntry)
```

AST · строки 107–111

```
109 Вызывает ListEntries.Add(InListEntry)
110 Вызывает UniqueIdToListEntryMap.Add(InNetId, InListEntry)
```

<a id="sym-553961"></a>

## TOnlinePlayerList::Remove

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 113 · function

```
void TOnlinePlayerList::Remove(const FUniqueNetIdRef & InNetId,ListClass InListEntry)
```

AST · строки 113–117

```
115 Вызывает UniqueIdToListEntryMap.Remove(InNetId)
116 Вызывает ListEntries.Remove(InListEntry)
```

<a id="sym-553962"></a>

## TOnlinePlayerList::Empty

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 119 · function

```
void TOnlinePlayerList::Empty(int32 Slack=0)
```

AST · строки 119–123

```
121 Вызывает ListEntries.Empty(Slack)
122 Вызывает UniqueIdToListEntryMap.Empty(Slack)
```

<a id="sym-553963"></a>

## TOnlinePlayerList::GetByIndex

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 125 · function

```
ListClassReturnType TOnlinePlayerList::GetByIndex(int32 Index)
```

AST · строки 125–132

```
127 Если (ListEntries.IsValidIndex(Index))
129   Возвращает ListEntries[Index]
131 Возвращает ListClassReturnType()
```

<a id="sym-553964"></a>

## TOnlinePlayerList::GetByNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 134 · function

```
ListClassReturnType TOnlinePlayerList::GetByNetId(const FUniqueNetIdRef & NetId)
```

AST · строки 134–142

```
136 Объявляет — const ListClass* Found = UniqueIdToListEntryMap.Find(NetId);
137 Если (Found != nullptr)
139   Возвращает *Found
141 Возвращает ListClassReturnType()
```

<a id="sym-553965"></a>

## FFriendsListEOS::FFriendsListEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 149 · function

```
FFriendsListEOS::FFriendsListEOS(int32 InLocalUserNum,FUniqueNetIdEOSRef InOwningNetId)
```

AST · строки 149–152

```
150 Инициализирует — : TOnlinePlayerList<FOnlineFriendEOSRef, FOnlineFriendEOSPtr>(InLocalUserNum, InOwningNetId)
151 Пустое тело функции.
```

<a id="sym-553966"></a>

## FFriendsListEOS::~FFriendsListEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 153 · prototype

```
FFriendsListEOS::~FFriendsListEOS()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-553967"></a>

## FNotificationIdCallbackPair::FNotificationIdCallbackPair

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 163 · function

```
FNotificationIdCallbackPair::FNotificationIdCallbackPair()
```

AST · строки 163–167

```
164 Инициализирует — : NotificationId(EOS_INVALID_NOTIFICATIONID) , Callback(nullptr)
166 Пустое тело функции.
```

<a id="sym-553968"></a>

## FNotificationIdCallbackPair::~FNotificationIdCallbackPair

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 169 · function

```
FNotificationIdCallbackPair::~FNotificationIdCallbackPair()
```

AST · строки 169–172

```
171 Операция — delete Callback
```

<a id="sym-553969"></a>

## ReadUserListInfo::ReadUserListInfo

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 182 · function

```
ReadUserListInfo::ReadUserListInfo(int32 InLocalUserNum,const FString & InListName,FOnReadFriendsListComplete InDelegate)
```

AST · строки 182–185

```
183 Инициализирует — : LocalUserNum(InLocalUserNum), ListName(InListName), Delegate(MoveTemp(InDelegate))
184 Пустое тело функции.
```

<a id="sym-553970"></a>

## ReadUserListInfo::ExecuteDelegateIfBound

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 187 · function

```
void ReadUserListInfo::ExecuteDelegateIfBound(bool bWasSuccessful,const FString & ErrorStr) const
```

Передаёт управление Delegate.ExecuteIfBound с аргументами LocalUserNum, bWasSuccessful, ListName, ErrorStr. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает Delegate.ExecuteIfBound(LocalUserNum, bWasSuccessful, ListName, ErrorStr)
```

<a id="sym-553971"></a>

## FLocalUserEOS::FReadUserInfoResults::Reset

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 219 · function

```
void FLocalUserEOS::FReadUserInfoResults::Reset()
```

AST · строки 219–224

```
221 Вызывает ProcessedIds.Empty()
222 Записывает в bAllWasSuccessful значение true
223 Вызывает AllErrorStr.Empty()
```

<a id="sym-553972"></a>

## FUserManagerEOS::FUserManagerEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 262 · prototype

```
FUserManagerEOS::FUserManagerEOS(FOnlineSubsystemEOS * InSubsystem)
```

[Разбор связанной реализации](symbols-0554.md#sym-553755)

Комментарий исходника

```
Constructor

@param InSubsystem online subsystem being used
```

<a id="sym-553973"></a>

## FUserManagerEOS::~FUserManagerEOS

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 267 · prototype

```
FUserManagerEOS::~FUserManagerEOS()
```

[Разбор связанной реализации](symbols-0554.md#sym-553764)

Комментарий исходника

```
Destructor
```

<a id="sym-553974"></a>

## FUserManagerEOS::Init

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 269 · prototype

```
void FUserManagerEOS::Init()
```

[Разбор связанной реализации](symbols-0554.md#sym-553756)

<a id="sym-553975"></a>

## FUserManagerEOS::Shutdown

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 270 · prototype

```
void FUserManagerEOS::Shutdown()
```

[Разбор связанной реализации](symbols-0554.md#sym-553763)

<a id="sym-553976"></a>

## FUserManagerEOS::Login

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 273 · prototype

```
bool FUserManagerEOS::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0554.md#sym-553772)

Комментарий исходника

```
IOnlineIdentity Interface
```

<a id="sym-553977"></a>

## FUserManagerEOS::Logout

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 274 · prototype

```
bool FUserManagerEOS::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553807)

<a id="sym-553978"></a>

## FUserManagerEOS::AutoLogin

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 275 · prototype

```
bool FUserManagerEOS::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553813)

<a id="sym-553979"></a>

## FUserManagerEOS::GetUserAccount

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 276 · prototype

```
TSharedPtr<FUserOnlineAccount> FUserManagerEOS::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553817)

<a id="sym-553980"></a>

## FUserManagerEOS::GetAllUserAccounts

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 277 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FUserManagerEOS::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553818)

<a id="sym-553981"></a>

## FUserManagerEOS::GetUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 278 · prototype

```
FUniqueNetIdPtr FUserManagerEOS::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553819)

<a id="sym-553982"></a>

## FUserManagerEOS::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 279 · prototype

```
FUniqueNetIdPtr FUserManagerEOS::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0554.md#sym-553847)

<a id="sym-553983"></a>

## FUserManagerEOS::CreateUniquePlayerId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 280 · prototype

```
FUniqueNetIdPtr FUserManagerEOS::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0554.md#sym-553848)

<a id="sym-553984"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 281 · prototype

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553849)

<a id="sym-553985"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 282 · prototype

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553851)

<a id="sym-553986"></a>

## FUserManagerEOS::GetPlayerNickname

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 283 · prototype

```
FString FUserManagerEOS::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553852)

<a id="sym-553987"></a>

## FUserManagerEOS::GetPlayerNickname

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 284 · prototype

```
FString FUserManagerEOS::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553853)

<a id="sym-553988"></a>

## FUserManagerEOS::GetAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 285 · prototype

```
FString FUserManagerEOS::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553854)

<a id="sym-553989"></a>

## FUserManagerEOS::GetUserPrivilege

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 286 · prototype

```
void FUserManagerEOS::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0554.md#sym-553858)

<a id="sym-553990"></a>

## FUserManagerEOS::GetAuthType

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 287 · prototype

```
FString FUserManagerEOS::GetAuthType() const
```

[Разбор связанной реализации](symbols-0554.md#sym-553859)

<a id="sym-553991"></a>

## FUserManagerEOS::RevokeAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 288 · prototype

```
void FUserManagerEOS::RevokeAuthToken(const FUniqueNetId & LocalUserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0554.md#sym-553855)

<a id="sym-553992"></a>

## FUserManagerEOS::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 289 · prototype

```
FPlatformUserId FUserManagerEOS::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553856)

<a id="sym-553993"></a>

## FUserManagerEOS::GetLinkedAccountAuthToken

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 290 · prototype

```
void FUserManagerEOS::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString & TokenType,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553857)

<a id="sym-553994"></a>

## FUserManagerEOS::GetLoginStatus

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 293 · prototype

```
ELoginStatus::Type FUserManagerEOS::GetLoginStatus(const FUniqueNetIdEOS & UserId) const
```

[Разбор связанной реализации](symbols-0554.md#sym-553850)

<a id="sym-553995"></a>

## FUserManagerEOS::ShowLoginUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 296 · prototype

```
bool FUserManagerEOS::ShowLoginUI(const int ControllerIndex,bool bShowOnlineOnly,bool bShowSkipButton,const FOnLoginUIClosedDelegate & Delegate=FOnLoginUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553860)

Комментарий исходника

```
IOnlineExternalUI Interface
```

<a id="sym-553996"></a>

## FUserManagerEOS::ShowAccountCreationUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 297 · prototype

```
bool FUserManagerEOS::ShowAccountCreationUI(const int ControllerIndex,const FOnAccountCreationUIClosedDelegate & Delegate=FOnAccountCreationUIClosedDelegate ())
```

[Разбор связанной реализации](symbols-0554.md#sym-553861)

<a id="sym-553997"></a>

## FUserManagerEOS::ShowFriendsUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 298 · prototype

```
bool FUserManagerEOS::ShowFriendsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553863)

<a id="sym-553998"></a>

## FUserManagerEOS::ShowInviteUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 299 · prototype

```
bool FUserManagerEOS::ShowInviteUI(int32 LocalUserNum,FName SessionName=NAME_GameSession)
```

[Разбор связанной реализации](symbols-0554.md#sym-553865)

<a id="sym-553999"></a>

## FUserManagerEOS::ShowAchievementsUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 300 · prototype

```
bool FUserManagerEOS::ShowAchievementsUI(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0554.md#sym-553866)

<a id="sym-554000"></a>

## FUserManagerEOS::ShowLeaderboardUI

Plugins/Online/OnlineSubsystemEOS/Source/OnlineSubsystemEOS/Private/UserManagerEOS.h, строка 301 · prototype

```
bool FUserManagerEOS::ShowLeaderboardUI(const FString & LeaderboardName)
```

[Разбор связанной реализации](symbols-0554.md#sym-553867)

