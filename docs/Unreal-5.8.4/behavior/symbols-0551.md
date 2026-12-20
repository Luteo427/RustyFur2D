# Записи 550001–551000

[По модулям](README.md) · [Предыдущий том](symbols-0550.md) · [Следующий том](symbols-0552.md)

<a id="sym-550001"></a>

## IOnlineGroups::QueryConfigMembership

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 808 · prototype

```
void IOnlineGroups::QueryConfigMembership(const FUniqueNetId & ContextUserId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 808–808

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550002"></a>

## IOnlineGroups::GetCachedConfigInt

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 814 · prototype

```
TSharedPtr<const FGroupConfigEntryInt> IOnlineGroups::GetCachedConfigInt(const FString & Key)
```

Явное объявление · строки 814–814

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550003"></a>

## IOnlineGroups::GetCachedConfigBool

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 820 · prototype

```
TSharedPtr<const FGroupConfigEntryBool> IOnlineGroups::GetCachedConfigBool(const FString & Key)
```

Явное объявление · строки 820–820

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550004"></a>

## IOnlineGroups::TransferGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 835 · prototype

```
void IOnlineGroups::TransferGroup(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FUniqueNetId & NewOwnerId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 835–835

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550005"></a>

## IOnlineGroups::DeleteGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 845 · prototype

```
void IOnlineGroups::DeleteGroup(const FUniqueNetId & ContextUserId,const FUniqueNetId & GroupId,const FOnGroupsRequestCompleted & OnCompleted)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550006"></a>

## IOnlineGroups::IOnlineGroups

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 848 · function

```
IOnlineGroups::IOnlineGroups()
```

AST · строки 848–848

```
848 Пустое тело функции.
```

<a id="sym-550007"></a>

## IOnlineGroups::~IOnlineGroups

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 850 · prototype

```
IOnlineGroups::~IOnlineGroups()
```

Явное объявление · строки 850–850

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550008"></a>

## IOnlineGroups::SetNamespace

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 852 · prototype

```
void IOnlineGroups::SetNamespace(const FString & Ns)
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550009"></a>

## IOnlineGroups::GetNamespace

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineGroupsInterface.h, строка 853 · prototype

```
const FString & IOnlineGroups::GetNamespace() const
```

Явное объявление · строки 853–853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550010"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineIdentity,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550011"></a>

## FOnlineAccountCredentials::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 41 · function

```
bool FOnlineAccountCredentials::operator ==(const FOnlineAccountCredentials & Other) const
```

AST · строки 41–45

```
43 Возвращает Other.Type == Type && Other.Id == Id
```

<a id="sym-550012"></a>

## FOnlineAccountCredentials::FOnlineAccountCredentials

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 50 · function

```
FOnlineAccountCredentials::FOnlineAccountCredentials(const FString & InType,const FString & InId,const FString & InToken)
```

AST · строки 50–55

```
50 Инициализирует — : Type(InType), Id(InId), Token(InToken)
54 Пустое тело функции.
```

<a id="sym-550013"></a>

## FOnlineAccountCredentials::FOnlineAccountCredentials

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 60 · function

```
FOnlineAccountCredentials::FOnlineAccountCredentials()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-550014"></a>

## FOnlineAccountCredentials::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 64 · function

```
FString FOnlineAccountCredentials::ToDebugString() const
```

AST · строки 64–67

```
66 Возвращает FString::Printf(TEXT("{Id: %s, Token: %s, Type: %s}"), *Id, OSS_REDACT(*Token), *Type)
```

<a id="sym-550015"></a>

## FControllerPairingChangedUserInfo::FControllerPairingChangedUserInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 115 · function

```
FControllerPairingChangedUserInfo::FControllerPairingChangedUserInfo(const FUniqueNetId & InUser,int32 InControllersRemaining)
```

AST · строки 115–119

```
116 Инициализирует — : User(InUser) , ControllersRemaining(InControllersRemaining)
118 Пустое тело функции.
```

<a id="sym-550016"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 128 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLoginChanged,int32)
```

Явное объявление · строки 128–128

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginChanged,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550017"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 139 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnLoginStatusChanged,int32,ELoginStatus::Type,ELoginStatus::Type,const FUniqueNetId &)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginStatusChanged,int32,ELoginStatus::Type,ELoginStatus::Type,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550018"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 148 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAuthAboutToExpire,int32)
```

Явное объявление · строки 148–148

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAuthAboutToExpire,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550019"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 158 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnControllerPairingChanged,int,FControllerPairingChangedUserInfo,FControllerPairingChangedUserInfo)
```

Явное объявление · строки 158–158

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerPairingChanged,int,FControllerPairingChangedUserInfo,FControllerPairingChangedUserInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550020"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 169 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnLoginComplete,int32,bool,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 169–169

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginComplete,int32,bool,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550021"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 179 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLogoutComplete,int32,bool)
```

Явное объявление · строки 179–179

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLogoutComplete,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550022"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 187 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLoginFlowLogout,const TArray<FString> &)
```

Явное объявление · строки 187–187

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLoginFlowLogout,const TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550023"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 196 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRevokeAuthTokenCompleteDelegate,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 196–196

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRevokeAuthTokenCompleteDelegate,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550024"></a>

## FExternalAuthToken::HasTokenData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 206 · function

```
bool FExternalAuthToken::HasTokenData() const
```

AST · строки 206–209

```
208 Возвращает TokenData.Num() > 0
```

<a id="sym-550025"></a>

## FExternalAuthToken::HasTokenString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 211 · function

```
bool FExternalAuthToken::HasTokenString() const
```

AST · строки 211–214

```
213 Возвращает !TokenString.IsEmpty()
```

<a id="sym-550026"></a>

## FExternalAuthToken::IsValid

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 216 · function

```
bool FExternalAuthToken::IsValid() const
```

AST · строки 216–219

```
218 Возвращает HasTokenData() || HasTokenString()
```

<a id="sym-550027"></a>

## IOnlineIdentity::IOnlineIdentity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 229 · function

```
IOnlineIdentity::IOnlineIdentity()
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-550028"></a>

## IOnlineIdentity::~IOnlineIdentity

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 261 · prototype

```
IOnlineIdentity::~IOnlineIdentity()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550029"></a>

## IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 268 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnLoginChanged,int32)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate called when a player logs in/out

@param LocalUserNum the player that logged in/out
```

<a id="sym-550030"></a>

## IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 278 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM(MAX_LOCAL_PLAYERS,OnLoginStatusChanged,ELoginStatus::Type,ELoginStatus::Type,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-441)

Комментарий исходника

```
Delegate called when a player's login status changes but doesn't change identity

@param LocalUserNum the controller number of the associated user
@param OldStatus the previous status of the user
@param NewStatus the new login status for the user
@param NewId the new id to associate with the user
```

<a id="sym-550031"></a>

## IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 286 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnAuthAboutToExpire,int32)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate called when an auth session is about to expire and a new auth token is needed.
The code bound to it is expected to respond by getting a new auth token and use it to re-call Login to refresh auth and keep the player logged in.

param LocalUserNum the controller number of the user whose auth is about to expire
```

<a id="sym-550032"></a>

## IOnlineIdentity::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 295 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnControllerPairingChanged,int,FControllerPairingChangedUserInfo,FControllerPairingChangedUserInfo)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate called when a controller-user pairing changes

@param LocalUserNum the controller number whose pairing changed
@param PreviousUser the previous user associated with the controller
@param NewUser the new user associated with the controller
```

<a id="sym-550033"></a>

## IOnlineIdentity::Login

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 306 · prototype

```
bool IOnlineIdentity::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550034"></a>

## IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 316 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM(MAX_LOCAL_PLAYERS,OnLoginComplete,bool,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-441)

Комментарий исходника

```
Called when user account login has completed after calling Login() or AutoLogin()

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true if server was contacted and a valid result received
@param UserId the user id received from the server on successful login
@param Error string representing the error condition
```

<a id="sym-550035"></a>

## IOnlineIdentity::Logout

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 326 · prototype

```
bool IOnlineIdentity::Logout(int32 LocalUserNum)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550036"></a>

## IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 334 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnLogoutComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Delegate used in notifying the that manual logout completed

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful whether the async call completed properly or not
```

<a id="sym-550037"></a>

## IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 341 · prototype

```
IOnlineIdentity::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnLoginFlowLogout,const TArray<FString> &)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate called when the online subsystem requires the login flow to logout and cleanup

@param LoginDomains login domains to be cleaned up
```

<a id="sym-550038"></a>

## IOnlineIdentity::AutoLogin

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 353 · prototype

```
bool IOnlineIdentity::AutoLogin(int32 LocalUserNum)
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550039"></a>

## IOnlineIdentity::GetUserAccount

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 362 · prototype

```
TSharedPtr<FUserOnlineAccount> IOnlineIdentity::GetUserAccount(const FUniqueNetId & UserId) const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550040"></a>

## IOnlineIdentity::GetAllUserAccounts

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 369 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> IOnlineIdentity::GetAllUserAccounts() const
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550041"></a>

## IOnlineIdentity::GetUniquePlayerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 378 · prototype

```
FUniqueNetIdPtr IOnlineIdentity::GetUniquePlayerId(int32 LocalUserNum) const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550042"></a>

## IOnlineIdentity::GetSponsorUniquePlayerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 387 · function

```
FUniqueNetIdPtr IOnlineIdentity::GetSponsorUniquePlayerId(int32 LocalUserNum) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 387–387

```
387 Возвращает nullptr
```

<a id="sym-550043"></a>

## IOnlineIdentity::CreateUniquePlayerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 397 · prototype

```
FUniqueNetIdPtr IOnlineIdentity::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550044"></a>

## IOnlineIdentity::CreateUniquePlayerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 406 · prototype

```
FUniqueNetIdPtr IOnlineIdentity::CreateUniquePlayerId(const FString & Str)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550045"></a>

## IOnlineIdentity::GetLoginStatus

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 415 · prototype

```
ELoginStatus::Type IOnlineIdentity::GetLoginStatus(int32 LocalUserNum) const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550046"></a>

## IOnlineIdentity::GetLoginStatus

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 424 · prototype

```
ELoginStatus::Type IOnlineIdentity::GetLoginStatus(const FUniqueNetId & UserId) const
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550047"></a>

## IOnlineIdentity::GetPlayerNickname

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 434 · prototype

```
FString IOnlineIdentity::GetPlayerNickname(int32 LocalUserNum) const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550048"></a>

## IOnlineIdentity::GetPlayerNickname

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 444 · prototype

```
FString IOnlineIdentity::GetPlayerNickname(const FUniqueNetId & UserId) const
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550049"></a>

## IOnlineIdentity::GetAuthToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 454 · prototype

```
FString IOnlineIdentity::GetAuthToken(int32 LocalUserNum) const
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550050"></a>

## IOnlineIdentity::RevokeAuthToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 462 · prototype

```
void IOnlineIdentity::RevokeAuthToken(const FUniqueNetId & LocalUserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550051"></a>

## IOnlineIdentity::ClearCachedAuthToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 474 · function

```
void IOnlineIdentity::ClearCachedAuthToken(const FUniqueNetId & UserId)
```

Границы Ctags · строки 474–474

```
474 Пустое тело функции.
```

<a id="sym-550052"></a>

## IOnlineIdentity::DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 483 · prototype

```
IOnlineIdentity::DECLARE_DELEGATE_ThreeParams(FOnGetLinkedAccountAuthTokenCompleteDelegate,int32,bool,const FExternalAuthToken &)
```

Явное объявление · строки 483–483

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetLinkedAccountAuthTokenCompleteDelegate,int32,bool,const FExternalAuthToken &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550053"></a>

## IOnlineIdentity::GetLinkedAccountAuthToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 492 · function

```
void IOnlineIdentity::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString & TokenType,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

AST · строки 492–496

```
494 Объявляет — FExternalAuthToken EmptyToken;
495 Вызывает Delegate.ExecuteIfBound(LocalUserNum, false, EmptyToken)
```

<a id="sym-550054"></a>

## IOnlineIdentity::DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 505 · prototype

```
IOnlineIdentity::DECLARE_DELEGATE_ThreeParams(FOnGetUserPrivilegeCompleteDelegate,const FUniqueNetId &,EUserPrivileges::Type,uint32)
```

Явное объявление · строки 505–505

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGetUserPrivilegeCompleteDelegate,const FUniqueNetId &,EUserPrivileges::Type,uint32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550055"></a>

## IOnlineIdentity::GetUserPrivilege

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 515 · prototype

```
void IOnlineIdentity::GetUserPrivilege(const FUniqueNetId & LocalUserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

Явное объявление · строки 515–515

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550056"></a>

## IOnlineIdentity::GetPlatformUserIdFromUniqueNetId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 524 · prototype

```
FPlatformUserId IOnlineIdentity::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550057"></a>

## IOnlineIdentity::GetPlatformUserIdFromLocalUserNum

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 533 · prototype

```
FPlatformUserId IOnlineIdentity::GetPlatformUserIdFromLocalUserNum(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549297)

Комментарий исходника

```
Converts from a local user num used by the online system to a PlatformUserId used by application code

@param LocalUserNum the controller number of the associated user

@return The corresponding id or PLATFORMID_NONE if invalid
```

<a id="sym-550058"></a>

## IOnlineIdentity::GetLocalUserNumFromPlatformUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 542 · prototype

```
int32 IOnlineIdentity::GetLocalUserNumFromPlatformUserId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549298)

Комментарий исходника

```
Converts from a PlatformUserId used by application code to a local user num used by the online system

@param PlatformUserId The application-level platform user id

@return The corresponding user number of INDEX_NONE if invalid
```

<a id="sym-550059"></a>

## IOnlineIdentity::GetAuthType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 549 · prototype

```
FString IOnlineIdentity::GetAuthType() const
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550060"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 554 · prototype

```
FString ToDebugString(IOnlineIdentity::EPrivilegeResults PrivilegeResult)
```

[Разбор связанной реализации](symbols-0550.md#sym-549294)

<a id="sym-550061"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 556 · prototype

```
FString ToDebugString(EUserPrivileges::Type UserPrivilege)
```

[Разбор связанной реализации](symbols-0550.md#sym-549295)

<a id="sym-550062"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineIdentityInterface.h, строка 558 · prototype

```
FString ToDebugString(const FControllerPairingChangedUserInfo & ControllerPairingChangedUserInfo)
```

[Разбор связанной реализации](symbols-0550.md#sym-549296)

<a id="sym-550063"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineLeaderboard,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550064"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnLeaderboardReadComplete,bool)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLeaderboardReadComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550065"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnLeaderboardFlushComplete,const FName,bool)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLeaderboardFlushComplete,const FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550066"></a>

## IOnlineLeaderboards::IOnlineLeaderboards

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 43 · function

```
IOnlineLeaderboards::IOnlineLeaderboards()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-550067"></a>

## IOnlineLeaderboards::~IOnlineLeaderboards

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 46 · prototype

```
IOnlineLeaderboards::~IOnlineLeaderboards()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550068"></a>

## IOnlineLeaderboards::ReadLeaderboards

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 57 · prototype

```
bool IOnlineLeaderboards::ReadLeaderboards(const TArray<FUniqueNetIdRef> & Players,FOnlineLeaderboardReadRef & ReadObject)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550069"></a>

## IOnlineLeaderboards::ReadLeaderboardsForFriends

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 70 · prototype

```
bool IOnlineLeaderboards::ReadLeaderboardsForFriends(int32 LocalUserNum,FOnlineLeaderboardReadRef & ReadObject)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550070"></a>

## IOnlineLeaderboards::ReadLeaderboardsAroundRank

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 83 · prototype

```
bool IOnlineLeaderboards::ReadLeaderboardsAroundRank(int32 Rank,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550071"></a>

## IOnlineLeaderboards::ReadLeaderboardsAroundUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 96 · prototype

```
bool IOnlineLeaderboards::ReadLeaderboardsAroundUser(FUniqueNetIdRef Player,uint32 Range,FOnlineLeaderboardReadRef & ReadObject)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550072"></a>

## IOnlineLeaderboards::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 103 · prototype

```
IOnlineLeaderboards::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnLeaderboardReadComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Notifies the interested party that the last stats read has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550073"></a>

## IOnlineLeaderboards::FreeStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 110 · prototype

```
void IOnlineLeaderboards::FreeStats(FOnlineLeaderboardRead & ReadObject)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550074"></a>

## IOnlineLeaderboards::WriteLeaderboards

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 125 · prototype

```
bool IOnlineLeaderboards::WriteLeaderboards(const FName & SessionName,const FUniqueNetId & Player,FOnlineLeaderboardWrite & WriteObject)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550075"></a>

## IOnlineLeaderboards::FlushLeaderboards

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 134 · prototype

```
bool IOnlineLeaderboards::FlushLeaderboards(const FName & SessionName)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550076"></a>

## IOnlineLeaderboards::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 142 · prototype

```
IOnlineLeaderboards::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnLeaderboardFlushComplete,const FName &,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when the stats flush operation has completed

@param SessionName the name of the session having stats flushed
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550077"></a>

## IOnlineLeaderboards::WriteOnlinePlayerRatings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineLeaderboardInterface.h, строка 153 · prototype

```
bool IOnlineLeaderboards::WriteOnlinePlayerRatings(const FName & SessionName,int32 LeaderboardId,const TArray<FOnlinePlayerScore> & PlayerScores)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550078"></a>

## FOnlineMessagePayload::FOnlineMessagePayload

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 33 · function

```
FOnlineMessagePayload::FOnlineMessagePayload()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-550079"></a>

## FOnlineMessagePayload::ToBytes

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 42 · prototype

```
UE_API void FOnlineMessagePayload::ToBytes(TArray<uint8> & OutBytes) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549353)

Комментарий исходника

```
Convert the key value data to byte array

@param OutBytes [out] array of bytes to serialize to
```

<a id="sym-550080"></a>

## FOnlineMessagePayload::FromBytes

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 49 · prototype

```
UE_API void FOnlineMessagePayload::FromBytes(const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0550.md#sym-549354)

Комментарий исходника

```
Convert byte array to key value data 

@param InBytes array of bytes to serialize from
```

<a id="sym-550081"></a>

## FOnlineMessagePayload::ToJson

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 56 · prototype

```
UE_API void FOnlineMessagePayload::ToJson(FJsonObject & OutJsonObject) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549355)

Комментарий исходника

```
Convert key/val properties to json

@param OutJsonObject resulting json object
```

<a id="sym-550082"></a>

## FOnlineMessagePayload::ToJsonStr

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 63 · prototype

```
UE_API FString FOnlineMessagePayload::ToJsonStr() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549356)

Комментарий исходника

```
Convert key/val properties to json str

@return resulting json string
```

<a id="sym-550083"></a>

## FOnlineMessagePayload::FromJson

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 70 · prototype

```
UE_API void FOnlineMessagePayload::FromJson(const FJsonObject & JsonObject)
```

[Разбор связанной реализации](symbols-0550.md#sym-549357)

Комментарий исходника

```
Convert json to key/val properties

@param JsonObject json object to convert
```

<a id="sym-550084"></a>

## FOnlineMessagePayload::FromJsonStr

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 77 · prototype

```
UE_API void FOnlineMessagePayload::FromJsonStr(const FString & JsonStr)
```

[Разбор связанной реализации](symbols-0550.md#sym-549358)

Комментарий исходника

```
Convert json string to key/val properties

@param JsonStr json string to convert
```

<a id="sym-550085"></a>

## FOnlineMessagePayload::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 87 · prototype

```
UE_API bool FOnlineMessagePayload::GetAttribute(const FString & AttrName,FVariantData & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549359)

Комментарий исходника

```
Find an attribute by name and get its value

@param AttrName name of attribute entry to find
@param OutAttrValue [out] attribute value to write to

@return true if attribute was found
```

<a id="sym-550086"></a>

## FOnlineMessagePayload::SetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 95 · prototype

```
UE_API void FOnlineMessagePayload::SetAttribute(const FString & AttrName,const FVariantData & AttrValue)
```

[Разбор связанной реализации](symbols-0550.md#sym-549360)

Комментарий исходника

```
Set an attribute value by name

@param AttrName name of attribute entry to set
@param AttrValue attribute value to set
```

<a id="sym-550087"></a>

## FOnlineMessageHeader::FOnlineMessageHeader

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 114 · function

```
FOnlineMessageHeader::FOnlineMessageHeader(const FUniqueNetIdRef & InFromUserId,const FUniqueMessageIdRef & InMessageId)
```

AST · строки 114–118

```
115 Инициализирует — : FromUserId(InFromUserId) , MessageId(InMessageId)
117 Пустое тело функции.
```

<a id="sym-550088"></a>

## FOnlineMessage::FOnlineMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 141 · function

```
FOnlineMessage::FOnlineMessage(FUniqueMessageIdRef InMessageId)
```

AST · строки 141–144

```
142 Инициализирует — : MessageId(InMessageId)
143 Пустое тело функции.
```

<a id="sym-550089"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 159 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnEnumerateMessagesComplete,int32,bool,const FString &)
```

Явное объявление · строки 159–159

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnumerateMessagesComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550090"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 170 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnReadMessageComplete,int32,bool,const FUniqueMessageId &,const FString &)
```

Явное объявление · строки 170–170

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadMessageComplete,int32,bool,const FUniqueMessageId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550091"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 183 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSendMessageComplete,int32,bool,const FString &)
```

Явное объявление · строки 183–183

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSendMessageComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550092"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 194 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnDeleteMessageComplete,int32,bool,const FUniqueMessageId &,const FString &)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteMessageComplete,int32,bool,const FUniqueMessageId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550093"></a>

## IOnlineMessage::~IOnlineMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 205 · prototype

```
IOnlineMessage::~IOnlineMessage()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550094"></a>

## IOnlineMessage::EnumerateMessages

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 214 · prototype

```
bool IOnlineMessage::EnumerateMessages(int32 LocalUserNum)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550095"></a>

## IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 223 · prototype

```
IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM(MAX_LOCAL_PLAYERS,OnEnumerateMessagesComplete,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-442)

Комментарий исходника

```
Delegate used when the enumeration of message headers has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ErrorStr string representing the error condition
```

<a id="sym-550096"></a>

## IOnlineMessage::GetMessageHeaders

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 233 · prototype

```
bool IOnlineMessage::GetMessageHeaders(int32 LocalUserNum,TArray<TSharedRef<class FOnlineMessageHeader>> & OutHeaders)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550097"></a>

## IOnlineMessage::ClearMessageHeaders

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 242 · prototype

```
bool IOnlineMessage::ClearMessageHeaders(int32 LocalUserNum)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550098"></a>

## IOnlineMessage::ReadMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 252 · prototype

```
bool IOnlineMessage::ReadMessage(int32 LocalUserNum,const FUniqueMessageId & MessageId)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550099"></a>

## IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 262 · prototype

```
IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM(MAX_LOCAL_PLAYERS,OnReadMessageComplete,bool,const FUniqueMessageId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-441)

Комментарий исходника

```
Delegate used when downloading of message contents has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param MessageId unique id of the message downloaded
@param ErrorStr string representing the error condition
```

<a id="sym-550100"></a>

## IOnlineMessage::GetMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 272 · prototype

```
TSharedPtr<class FOnlineMessage> IOnlineMessage::GetMessage(int32 LocalUserNum,const FUniqueMessageId & MessageId)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550101"></a>

## IOnlineMessage::ClearMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 281 · prototype

```
bool IOnlineMessage::ClearMessage(int32 LocalUserNum,const FUniqueMessageId & MessageId)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550102"></a>

## IOnlineMessage::ClearMessages

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 290 · prototype

```
bool IOnlineMessage::ClearMessages(int32 LocalUserNum)
```

Явное объявление · строки 290–290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550103"></a>

## IOnlineMessage::SendMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 302 · prototype

```
bool IOnlineMessage::SendMessage(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & RecipientIds,const FString & MessageType,const FOnlineMessagePayload & Payload)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550104"></a>

## IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 311 · prototype

```
IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM(MAX_LOCAL_PLAYERS,OnSendMessageComplete,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-442)

Комментарий исходника

```
Delegate used when sending of message has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ErrorStr string representing the error condition
```

<a id="sym-550105"></a>

## IOnlineMessage::DeleteMessage

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 321 · prototype

```
bool IOnlineMessage::DeleteMessage(int32 LocalUserNum,const FUniqueMessageId & MessageId)
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550106"></a>

## IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineMessageInterface.h, строка 331 · prototype

```
IOnlineMessage::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM(MAX_LOCAL_PLAYERS,OnDeleteMessageComplete,bool,const FUniqueMessageId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-441)

Комментарий исходника

```
Delegate used when deleting a message has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param MessageId unique id of the message deleted
@param ErrorStr string representing the error condition
```

<a id="sym-550107"></a>

## IOnlineNotificationTransport::IOnlineNotificationTransport

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 24 · function

```
IOnlineNotificationTransport::IOnlineNotificationTransport(IOnlineSubsystem * InOnlineSubsystemInstance,FNotificationTransportId InTransportId)
```

AST · строки 24–27

```
25 Инициализирует — : OnlineSubsystemInstance(InOnlineSubsystemInstance),Id(InTransportId)
26 Пустое тело функции.
```

<a id="sym-550108"></a>

## IOnlineNotificationTransport::~IOnlineNotificationTransport

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 29 · prototype

```
IOnlineNotificationTransport::~IOnlineNotificationTransport()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550109"></a>

## IOnlineNotificationTransport::GetNotificationTransportId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 39 · function

```
const FNotificationTransportId & IOnlineNotificationTransport::GetNotificationTransportId() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Id
```

<a id="sym-550110"></a>

## IOnlineNotificationTransport::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 47 · function

```
bool IOnlineNotificationTransport::operator ==(const IOnlineNotificationTransport & Other) const
```

AST · строки 47–50

```
49 Возвращает Other.GetNotificationTransportId() == Id
```

<a id="sym-550111"></a>

## IOnlineNotificationTransport::Convert

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 52 · prototype

```
const IOnlineNotificationTransportMessage * IOnlineNotificationTransport::Convert(const FOnlineNotification & Notification)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550112"></a>

## IOnlineNotificationTransport::Convert

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 54 · prototype

```
const FOnlineNotification & IOnlineNotificationTransport::Convert(const IOnlineNotificationTransportMessage * TransportMessage)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550113"></a>

## IOnlineNotificationTransport::SendNotification

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 57 · prototype

```
bool IOnlineNotificationTransport::SendNotification(const FOnlineNotification & Notification)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550114"></a>

## IOnlineNotificationTransport::ReceiveNotification

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 60 · prototype

```
bool IOnlineNotificationTransport::ReceiveNotification(const IOnlineNotificationTransportMessage & TransportMessage)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550115"></a>

## FOnlineTransportTapHandle::FOnlineTransportTapHandle

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 73 · function

```
FOnlineTransportTapHandle::FOnlineTransportTapHandle()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-550116"></a>

## FOnlineTransportTapHandle::operator bool

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 75 · function

```
FOnlineTransportTapHandle::operator bool() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда -1.

Границы Ctags · строки 75–78

```
77 Возвращает Handle != -1
```

<a id="sym-550117"></a>

## operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 80 · function

```
bool operator ==(FOnlineTransportTapHandle Lhs,FOnlineTransportTapHandle Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Handle и правого операнда Rhs.Handle.

AST · строки 80–83

```
82 Возвращает Lhs.Handle == Rhs.Handle
```

<a id="sym-550118"></a>

## operator !=

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 85 · function

```
bool operator !=(FOnlineTransportTapHandle Lhs,FOnlineTransportTapHandle Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Handle и правого операнда Rhs.Handle.

AST · строки 85–88

```
87 Возвращает Lhs.Handle != Rhs.Handle
```

<a id="sym-550119"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineNotificationTransportInterface.h, строка 94 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTapStateChanged,bool)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTapStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550120"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineParty,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550121"></a>

## FOnlinePartyMember::DECLARE_EVENT_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 74 · prototype

```
FOnlinePartyMember::DECLARE_EVENT_FourParams(FOnlinePartyMember,FOnMemberAttributeChanged,const FUniqueNetId &,const FString &,const FString &,const FString &)
```

Явное объявление · строки 74–74

```
Объявляет событие. Аргументы объявления — (FOnlinePartyMember,FOnMemberAttributeChanged,const FUniqueNetId &,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550122"></a>

## FOnlinePartyMember::OnMemberAttributeChanged

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 75 · function

```
FOnMemberAttributeChanged & FOnlinePartyMember::OnMemberAttributeChanged() const
```

Границы Ctags · строки 75–75

```
75 Возвращает OnMemberAttributeChangedEvent
```

<a id="sym-550123"></a>

## FOnlinePartyMember::DECLARE_EVENT_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 83 · prototype

```
FOnlinePartyMember::DECLARE_EVENT_ThreeParams(FOnlinePartyMember,FOnMemberConnectionStatusChanged,const FUniqueNetId &,const EMemberConnectionStatus,const EMemberConnectionStatus)
```

Явное объявление · строки 83–83

```
Объявляет событие. Аргументы объявления — (FOnlinePartyMember,FOnMemberConnectionStatusChanged,const FUniqueNetId &,const EMemberConnectionStatus,const EMemberConnectionStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550124"></a>

## FOnlinePartyMember::OnMemberConnectionStatusChanged

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 84 · function

```
FOnMemberConnectionStatusChanged & FOnlinePartyMember::OnMemberConnectionStatusChanged() const
```

Границы Ctags · строки 84–84

```
84 Возвращает OnMemberConnectionStatusChangedEvent
```

<a id="sym-550125"></a>

## FOnlinePartyMember::SetMemberConnectionStatus

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 86 · function

```
void FOnlinePartyMember::SetMemberConnectionStatus(EMemberConnectionStatus NewMemberConnectionStatus)
```

AST · строки 86–94

```
88 Если (NewMemberConnectionStatus != MemberConnectionStatus)
90   Записывает в PreviousMemberConnectionStatus значение MemberConnectionStatus
91   Записывает в MemberConnectionStatus значение NewMemberConnectionStatus
92   Вызывает OnMemberConnectionStatusChangedEvent.Broadcast(*GetUserId(), MemberConnectionStatus, PreviousMemberConnectionStatus)
```

<a id="sym-550126"></a>

## FOnlinePartyData::FOnlinePartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 113 · prototype

```
FOnlinePartyData::FOnlinePartyData()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550127"></a>

## FOnlinePartyData::~FOnlinePartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 114 · prototype

```
FOnlinePartyData::~FOnlinePartyData()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550128"></a>

## FOnlinePartyData::FOnlinePartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 116 · prototype

```
FOnlinePartyData::FOnlinePartyData(const FOnlinePartyData &)
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550129"></a>

## FOnlinePartyData::operator =

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 117 · prototype

```
FOnlinePartyData & FOnlinePartyData::operator =(const FOnlinePartyData &)
```

Явное объявление · строки 117–117

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-550130"></a>

## FOnlinePartyData::FOnlinePartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 119 · prototype

```
FOnlinePartyData::FOnlinePartyData(FOnlinePartyData &&)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550131"></a>

## FOnlinePartyData::operator =

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 120 · prototype

```
FOnlinePartyData & FOnlinePartyData::operator =(FOnlinePartyData &&)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-550132"></a>

## FOnlinePartyData::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 128 · prototype

```
UE_API bool FOnlinePartyData::operator ==(const FOnlinePartyData & Other) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549383)

Комментарий исходника

```
Equality operator

@param Other the FOnlinePartyData to compare against
@return true if considered equal, false otherwise
```

<a id="sym-550133"></a>

## FOnlinePartyData::operator !=

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 135 · prototype

```
UE_API bool FOnlinePartyData::operator !=(const FOnlinePartyData & Other) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549384)

Комментарий исходника

```
Inequality operator

@param Other the FOnlinePartyData to compare against
@return true if considered not equal, false otherwise
```

<a id="sym-550134"></a>

## FOnlinePartyData::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 145 · function

```
bool FOnlinePartyData::GetAttribute(const FString & AttrName,FVariantData & OutAttrValue) const
```

AST · строки 145–157

```
147 Объявляет — bool bResult = false;
149 Объявляет — const FVariantData* FoundValuePtr = KeyValAttrs.Find(AttrName);
150 Если (FoundValuePtr != nullptr)
152   Записывает в OutAttrValue значение *FoundValuePtr
153   Возвращает true
156 Возвращает bResult
```

<a id="sym-550135"></a>

## FOnlinePartyData::SetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 165 · function

```
void FOnlinePartyData::SetAttribute(const FString & AttrName,const FVariantData & AttrValue)
```

AST · строки 165–168

```
167 Вызывает SetAttribute(CopyTemp(AttrName), CopyTemp(AttrValue))
```

<a id="sym-550136"></a>

## FOnlinePartyData::SetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 176 · function

```
void FOnlinePartyData::SetAttribute(FString && AttrName,FVariantData && AttrValue)
```

AST · строки 176–184

```
178 Объявляет — FVariantData& NewAttrValue = KeyValAttrs.FindOrAdd(AttrName);
179 Если (NewAttrValue != AttrValue)
181   Записывает в NewAttrValue значение MoveTemp(AttrValue)
182   Вызывает DirtyKeys.Emplace(MoveTemp(AttrName))
```

<a id="sym-550137"></a>

## FOnlinePartyData::RemoveAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 191 · function

```
void FOnlinePartyData::RemoveAttribute(const FString & AttrName)
```

AST · строки 191–194

```
193 Возвращает RemoveAttribute(CopyTemp(AttrName))
```

<a id="sym-550138"></a>

## FOnlinePartyData::RemoveAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 201 · function

```
void FOnlinePartyData::RemoveAttribute(FString && AttrName)
```

AST · строки 201–207

```
203 Если (KeyValAttrs.Remove(AttrName) > 0)
205   Вызывает DirtyKeys.Emplace(MoveTemp(AttrName))
```

<a id="sym-550139"></a>

## FOnlinePartyData::MarkAttributeDirty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 214 · function

```
void FOnlinePartyData::MarkAttributeDirty(FString && AttrName)
```

AST · строки 214–217

```
216 Вызывает DirtyKeys.Emplace(MoveTemp(AttrName))
```

<a id="sym-550140"></a>

## FOnlinePartyData::HasDirtyKeys

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 224 · function

```
bool FOnlinePartyData::HasDirtyKeys() const
```

AST · строки 224–227

```
226 Возвращает DirtyKeys.Num() > 0
```

<a id="sym-550141"></a>

## FOnlinePartyData::GetDirtyKeyValAttrs

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 235 · prototype

```
UE_API void FOnlinePartyData::GetDirtyKeyValAttrs(FOnlineKeyValuePairs<FString,FVariantData> & OutDirtyAttrs,TArray<FString> & OutRemovedAttrs) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549385)

Комментарий исходника

```
Get the dirty and removed key-value attributes

@param OutDirtyAttrs the dirty attributes
@param OutRemovedAttrs the removed attributes
```

<a id="sym-550142"></a>

## FOnlinePartyData::ClearAttributes

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 240 · function

```
void FOnlinePartyData::ClearAttributes()
```

AST · строки 240–244

```
242 Вызывает KeyValAttrs.Empty()
243 Вызывает DirtyKeys.Empty()
```

<a id="sym-550143"></a>

## FOnlinePartyData::ClearDirty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 249 · function

```
void FOnlinePartyData::ClearDirty()
```

Передаёт управление DirtyKeys.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает DirtyKeys.Empty()
```

<a id="sym-550144"></a>

## FOnlinePartyData::OnPacketSent

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 261 · function

```
void FOnlinePartyData::OnPacketSent(int32 PacketSize,int32 NumRecipients,bool bIncrementRevision) const
```

AST · строки 261–270

```
263 Операция — TotalPackets++
264 Обновляет TotalBytes операцией += с PacketSize
265 Обновляет TotalEffectiveBytes операцией += с PacketSize * NumRecipients
266 Если (bIncrementRevision)
268   Операция — ++RevisionCount
```

<a id="sym-550145"></a>

## FOnlinePartyData::ToJsonFull

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 277 · prototype

```
UE_API void FOnlinePartyData::ToJsonFull(FString & JsonString) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549386)

Комментарий исходника

```
Generate a JSON packet containing all key-value attributes

@param JsonString - [out] string containing the resulting JSON output
```

<a id="sym-550146"></a>

## FOnlinePartyData::ToJsonDirty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 284 · prototype

```
UE_API void FOnlinePartyData::ToJsonDirty(FString & JsonString) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549387)

Комментарий исходника

```
Generate a JSON packet containing only the dirty key-value attributes for a delta update

@param JsonString - [out] string containing the resulting JSON output
```

<a id="sym-550147"></a>

## FOnlinePartyData::GetAllAttributesAsJsonObject

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 290 · prototype

```
UE_API TSharedRef<FJsonObject> FOnlinePartyData::GetAllAttributesAsJsonObject() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549388)

Комментарий исходника

```
Create a JSON object containing all key-value attributes
@return a JSON object containing all key-value attributes
```

<a id="sym-550148"></a>

## FOnlinePartyData::GetAllAttributesAsJsonObjectString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 296 · prototype

```
UE_API FString FOnlinePartyData::GetAllAttributesAsJsonObjectString() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549389)

Комментарий исходника

```
Create a string representing a JSON object containing all key-value attributes
@return a string representing a JSON object containing all key-value attributes
```

<a id="sym-550149"></a>

## FOnlinePartyData::FromJson

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 303 · prototype

```
UE_API void FOnlinePartyData::FromJson(const FString & JsonString)
```

[Разбор связанной реализации](symbols-0550.md#sym-549390)

Комментарий исходника

```
Update attributes from a JSON packet

@param JsonString - string containing the JSON packet
```

<a id="sym-550150"></a>

## FOnlinePartyData::GetKeyValAttrs

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 306 · function

```
FOnlineKeyValuePairs<FString,FVariantData> & FOnlinePartyData::GetKeyValAttrs()
```

Границы Ctags · строки 306–306

```
306 Возвращает KeyValAttrs
```

<a id="sym-550151"></a>

## FOnlinePartyData::GetKeyValAttrs

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 307 · function

```
const FOnlineKeyValuePairs<FString,FVariantData> & FOnlinePartyData::GetKeyValAttrs() const
```

Границы Ctags · строки 307–307

```
307 Возвращает KeyValAttrs
```

<a id="sym-550152"></a>

## IOnlinePartyUserPendingJoinRequestInfo::~IOnlinePartyUserPendingJoinRequestInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 339 · prototype

```
IOnlinePartyUserPendingJoinRequestInfo::~IOnlinePartyUserPendingJoinRequestInfo()
```

Явное объявление · строки 339–339

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550153"></a>

## IOnlinePartyUserPendingJoinRequestInfo::GetUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 345 · prototype

```
const FUniqueNetIdRef & IOnlinePartyUserPendingJoinRequestInfo::GetUserId() const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550154"></a>

## IOnlinePartyUserPendingJoinRequestInfo::GetDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 351 · prototype

```
const FString & IOnlinePartyUserPendingJoinRequestInfo::GetDisplayName() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550155"></a>

## IOnlinePartyUserPendingJoinRequestInfo::GetPlatform

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 357 · prototype

```
const FString & IOnlinePartyUserPendingJoinRequestInfo::GetPlatform() const
```

Явное объявление · строки 357–357

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550156"></a>

## IOnlinePartyUserPendingJoinRequestInfo::GetJoinData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 363 · prototype

```
TSharedRef<const FOnlinePartyData> IOnlinePartyUserPendingJoinRequestInfo::GetJoinData() const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550157"></a>

## IOnlinePartyPendingJoinRequestInfo::IOnlinePartyPendingJoinRequestInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 376 · prototype

```
IOnlinePartyPendingJoinRequestInfo::IOnlinePartyPendingJoinRequestInfo()
```

Явное объявление · строки 376–376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550158"></a>

## IOnlinePartyPendingJoinRequestInfo::~IOnlinePartyPendingJoinRequestInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 377 · prototype

```
IOnlinePartyPendingJoinRequestInfo::~IOnlinePartyPendingJoinRequestInfo()
```

Явное объявление · строки 377–377

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550159"></a>

## IOnlinePartyPendingJoinRequestInfo::GetSenderId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 383 · function

```
const FUniqueNetIdRef & IOnlinePartyPendingJoinRequestInfo::GetSenderId() const
```

Границы Ctags · строки 383–389

```
385 Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> Users;
386 Вызывает GetUsers(Users)
387 Вызывает check(Users.Num() > 0)
388 Возвращает Users[0]->GetUserId()
```

<a id="sym-550160"></a>

## IOnlinePartyPendingJoinRequestInfo::GetSenderDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 395 · function

```
const FString & IOnlinePartyPendingJoinRequestInfo::GetSenderDisplayName() const
```

Границы Ctags · строки 395–401

```
397 Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> Users;
398 Вызывает GetUsers(Users)
399 Вызывает check(Users.Num() > 0)
400 Возвращает Users[0]->GetDisplayName()
```

<a id="sym-550161"></a>

## IOnlinePartyPendingJoinRequestInfo::GetSenderPlatform

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 407 · function

```
const FString & IOnlinePartyPendingJoinRequestInfo::GetSenderPlatform() const
```

Границы Ctags · строки 407–413

```
409 Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> Users;
410 Вызывает GetUsers(Users)
411 Вызывает check(Users.Num() > 0)
412 Возвращает Users[0]->GetPlatform()
```

<a id="sym-550162"></a>

## IOnlinePartyPendingJoinRequestInfo::GetSenderJoinData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 419 · function

```
TSharedRef<const FOnlinePartyData> IOnlinePartyPendingJoinRequestInfo::GetSenderJoinData() const
```

AST · строки 419–425

```
421 Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> Users;
422 Вызывает GetUsers(Users)
423 Вызывает check(Users.Num() > 0)
424 Возвращает Users[0]->GetJoinData()
```

<a id="sym-550163"></a>

## IOnlinePartyPendingJoinRequestInfo::GetUsers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 431 · prototype

```
void IOnlinePartyPendingJoinRequestInfo::GetUsers(TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> & OutUsers) const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550164"></a>

## IOnlinePartyJoinInfo::IOnlinePartyJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 444 · function

```
IOnlinePartyJoinInfo::IOnlinePartyJoinInfo()
```

AST · строки 444–444

```
444 Пустое тело функции.
```

<a id="sym-550165"></a>

## IOnlinePartyJoinInfo::~IOnlinePartyJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 445 · prototype

```
IOnlinePartyJoinInfo::~IOnlinePartyJoinInfo()
```

Явное объявление · строки 445–445

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550166"></a>

## IOnlinePartyJoinInfo::IsValid

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 447 · prototype

```
bool IOnlinePartyJoinInfo::IsValid() const
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550167"></a>

## IOnlinePartyJoinInfo::GetPartyId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 452 · prototype

```
TSharedRef<const FOnlinePartyId> IOnlinePartyJoinInfo::GetPartyId() const
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550168"></a>

## IOnlinePartyJoinInfo::GetPartyTypeId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 457 · prototype

```
FOnlinePartyTypeId IOnlinePartyJoinInfo::GetPartyTypeId() const
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550169"></a>

## IOnlinePartyJoinInfo::GetSourceUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 462 · prototype

```
FUniqueNetIdRef IOnlinePartyJoinInfo::GetSourceUserId() const
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550170"></a>

## IOnlinePartyJoinInfo::GetSourceDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 467 · prototype

```
const FString & IOnlinePartyJoinInfo::GetSourceDisplayName() const
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550171"></a>

## IOnlinePartyJoinInfo::GetSourcePlatform

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 472 · prototype

```
const FString & IOnlinePartyJoinInfo::GetSourcePlatform() const
```

Явное объявление · строки 472–472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550172"></a>

## IOnlinePartyJoinInfo::GetPlatformData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 477 · prototype

```
const FString & IOnlinePartyJoinInfo::GetPlatformData() const
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550173"></a>

## IOnlinePartyJoinInfo::HasKey

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 482 · prototype

```
bool IOnlinePartyJoinInfo::HasKey() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550174"></a>

## IOnlinePartyJoinInfo::HasPassword

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 487 · prototype

```
bool IOnlinePartyJoinInfo::HasPassword() const
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550175"></a>

## IOnlinePartyJoinInfo::IsAcceptingMembers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 492 · prototype

```
bool IOnlinePartyJoinInfo::IsAcceptingMembers() const
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550176"></a>

## IOnlinePartyJoinInfo::IsPartyOfOne

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 497 · prototype

```
bool IOnlinePartyJoinInfo::IsPartyOfOne() const
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550177"></a>

## IOnlinePartyJoinInfo::GetNotAcceptingReason

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 502 · prototype

```
int32 IOnlinePartyJoinInfo::GetNotAcceptingReason() const
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550178"></a>

## IOnlinePartyJoinInfo::GetAppId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 507 · prototype

```
const FString & IOnlinePartyJoinInfo::GetAppId() const
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550179"></a>

## IOnlinePartyJoinInfo::GetBuildId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 512 · prototype

```
const FString & IOnlinePartyJoinInfo::GetBuildId() const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550180"></a>

## IOnlinePartyJoinInfo::CanJoin

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 517 · prototype

```
bool IOnlinePartyJoinInfo::CanJoin() const
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550181"></a>

## IOnlinePartyJoinInfo::CanJoinWithPassword

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 522 · prototype

```
bool IOnlinePartyJoinInfo::CanJoinWithPassword() const
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550182"></a>

## IOnlinePartyJoinInfo::CanRequestAnInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 527 · prototype

```
bool IOnlinePartyJoinInfo::CanRequestAnInvite() const
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550183"></a>

## IOnlinePartyJoinInfo::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 529 · prototype

```
UE_API FString IOnlinePartyJoinInfo::ToDebugString() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549417)

<a id="sym-550184"></a>

## FPartyConfiguration::FPartyConfiguration

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 569 · function

```
FPartyConfiguration::FPartyConfiguration()
```

AST · строки 569–578

```
570 Инициализирует — : JoinRequestAction(EJoinRequestAction::Manual) , PresencePermissions(PartySystemPermissions::EPermissionType::Anyone) , InvitePermissions(PartySystemPermissions::EPermissionType::Leader) , bChatEnabled(true) , bShouldRemoveOnDisconnection(false) , bIsAcceptingMembers(false) , NotAcceptingMembersReason(0) , MaxMembers(0)
578 Пустое тело функции.
```

<a id="sym-550185"></a>

## FPartyConfiguration::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 586 · prototype

```
UE_API bool FPartyConfiguration::operator ==(const FPartyConfiguration & Other) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549392)

Комментарий исходника

```
Equality operator

@param Other the FPartyConfiguration to compare against
@return true if considered equal, false otherwise
```

<a id="sym-550186"></a>

## FPartyConfiguration::operator !=

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 593 · prototype

```
UE_API bool FPartyConfiguration::operator !=(const FPartyConfiguration & Other) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549393)

Комментарий исходника

```
Inequality operator

@param Other the FPartyConfiguration to compare against
@return true if considered not equal, false otherwise
```

<a id="sym-550187"></a>

## FOnlineParty::FOnlineParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 638 · prototype

```
FOnlineParty::FOnlineParty()
```

Явное объявление · строки 638–638

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-550188"></a>

## FOnlineParty::FOnlineParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 640 · function

```
FOnlineParty::FOnlineParty(const TSharedRef<const FOnlinePartyId> & InPartyId,const FOnlinePartyTypeId InPartyTypeId)
```

AST · строки 640–645

```
641 Инициализирует — : PartyId(InPartyId) , PartyTypeId(InPartyTypeId) , State(EPartyState::None) , PreviousState(EPartyState::None)
645 Пустое тело функции.
```

<a id="sym-550189"></a>

## FOnlineParty::~FOnlineParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 648 · prototype

```
FOnlineParty::~FOnlineParty()
```

Явное объявление · строки 648–648

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550190"></a>

## FOnlineParty::CanLocalUserInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 656 · prototype

```
bool FOnlineParty::CanLocalUserInvite(const FUniqueNetId & LocalUserId) const
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550191"></a>

## FOnlineParty::IsJoinable

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 663 · prototype

```
bool FOnlineParty::IsJoinable() const
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550192"></a>

## FOnlineParty::SetState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 664 · function

```
void FOnlineParty::SetState(EPartyState InState)
```

AST · строки 664–668

```
666 Записывает в PreviousState значение State
667 Записывает в State значение InState
```

<a id="sym-550193"></a>

## FOnlineParty::GetConfiguration

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 675 · prototype

```
TSharedRef<const FPartyConfiguration> FOnlineParty::GetConfiguration() const
```

Явное объявление · строки 675–675

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550194"></a>

## FPartyInvitationRecipient::FPartyInvitationRecipient

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 722 · function

```
FPartyInvitationRecipient::FPartyInvitationRecipient(const FUniqueNetIdRef & InId)
```

AST · строки 722–724

```
723 Инициализирует — : Id(InId)
724 Пустое тело функции.
```

<a id="sym-550195"></a>

## FPartyInvitationRecipient::FPartyInvitationRecipient

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 727 · function

```
FPartyInvitationRecipient::FPartyInvitationRecipient(const FUniqueNetId & InId)
```

AST · строки 727–729

```
728 Инициализирует — : Id(InId.AsShared())
729 Пустое тело функции.
```

<a id="sym-550196"></a>

## FPartyInvitationRecipient::FPartyInvitationRecipient

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 732 · function

```
FPartyInvitationRecipient::FPartyInvitationRecipient(const FUniqueNetId & InId,const FString & InMetaData)
```

AST · строки 732–735

```
733 Инициализирует — : Id(InId.AsShared()) , PlatformData(InMetaData)
735 Пустое тело функции.
```

<a id="sym-550197"></a>

## FPartyInvitationRecipient::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 743 · prototype

```
FString FPartyInvitationRecipient::ToDebugString() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549391)

Комментарий исходника

```
Get a string representation suitable for logging
```

<a id="sym-550198"></a>

## IOnlinePartyRequestToJoinInfo::IOnlinePartyRequestToJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 775 · prototype

```
IOnlinePartyRequestToJoinInfo::IOnlinePartyRequestToJoinInfo()
```

Явное объявление · строки 775–775

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550199"></a>

## IOnlinePartyRequestToJoinInfo::~IOnlinePartyRequestToJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 776 · prototype

```
IOnlinePartyRequestToJoinInfo::~IOnlinePartyRequestToJoinInfo()
```

Явное объявление · строки 776–776

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550200"></a>

## IOnlinePartyRequestToJoinInfo::GetUserId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 782 · prototype

```
const FUniqueNetIdPtr IOnlinePartyRequestToJoinInfo::GetUserId() const
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550201"></a>

## IOnlinePartyRequestToJoinInfo::GetDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 788 · prototype

```
const FString & IOnlinePartyRequestToJoinInfo::GetDisplayName() const
```

Явное объявление · строки 788–788

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550202"></a>

## IOnlinePartyRequestToJoinInfo::GetPlatformData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 794 · prototype

```
const FString & IOnlinePartyRequestToJoinInfo::GetPlatformData() const
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550203"></a>

## IOnlinePartyRequestToJoinInfo::GetExpirationTime

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 800 · prototype

```
const FDateTime & IOnlinePartyRequestToJoinInfo::GetExpirationTime() const
```

Явное объявление · строки 800–800

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550204"></a>

## IOnlinePartyRequestToJoinInfo::GetPartyTypeId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 806 · prototype

```
const FOnlinePartyTypeId IOnlinePartyRequestToJoinInfo::GetPartyTypeId() const
```

Явное объявление · строки 806–806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550205"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 822 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRestorePartiesComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 822–822

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRestorePartiesComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550206"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 829 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRestoreInvitesComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 829–829

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRestoreInvitesComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550207"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 836 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnCleanupPartiesComplete,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 836–836

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCleanupPartiesComplete,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550208"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 844 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnCreatePartyComplete,const FUniqueNetId &,const TSharedPtr<const FOnlinePartyId> &,const ECreatePartyCompletionResult)
```

Явное объявление · строки 844–844

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCreatePartyComplete,const FUniqueNetId &,const TSharedPtr<const FOnlinePartyId> &,const ECreatePartyCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550209"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 853 · prototype

```
DECLARE_DELEGATE_FourParams(FOnJoinPartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const EJoinPartyCompletionResult,const int32)
```

Явное объявление · строки 853–853

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnJoinPartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const EJoinPartyCompletionResult,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550210"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 861 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryPartyJoinabilityCompleteEx,const FUniqueNetId &,const FOnlinePartyId &,const FQueryPartyJoinabilityResult &)
```

Явное объявление · строки 861–861

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryPartyJoinabilityCompleteEx,const FUniqueNetId &,const FOnlinePartyId &,const FQueryPartyJoinabilityResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550211"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 869 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnLeavePartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const ELeavePartyCompletionResult)
```

Явное объявление · строки 869–869

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLeavePartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const ELeavePartyCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550212"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 877 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnUpdatePartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const EUpdateConfigCompletionResult)
```

Явное объявление · строки 877–877

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdatePartyComplete,const FUniqueNetId &,const FOnlinePartyId &,const EUpdateConfigCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550213"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 885 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnRequestPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const ERequestPartyInvitationCompletionResult)
```

Явное объявление · строки 885–885

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const ERequestPartyInvitationCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550214"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 894 · prototype

```
DECLARE_DELEGATE_FourParams(FOnSendPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const ESendPartyInvitationCompletionResult)
```

Явное объявление · строки 894–894

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSendPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const ESendPartyInvitationCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550215"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 903 · prototype

```
DECLARE_DELEGATE_FourParams(FOnCancelPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FOnlineError &)
```

Явное объявление · строки 903–903

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnCancelPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550216"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 911 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnAcceptPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const EAcceptPartyInvitationCompletionResult)
```

Явное объявление · строки 911–911

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAcceptPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const EAcceptPartyInvitationCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550217"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 920 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnRejectPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const ERejectPartyInvitationCompletionResult)
```

Явное объявление · строки 920–920

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRejectPartyInvitationComplete,const FUniqueNetId &,const FOnlinePartyId &,const ERejectPartyInvitationCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550218"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 929 · prototype

```
DECLARE_DELEGATE_FourParams(FOnKickPartyMemberComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EKickMemberCompletionResult)
```

Явное объявление · строки 929–929

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnKickPartyMemberComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EKickMemberCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550219"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 938 · prototype

```
DECLARE_DELEGATE_FourParams(FOnPromotePartyMemberComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EPromoteMemberCompletionResult)
```

Явное объявление · строки 938–938

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPromotePartyMemberComplete,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EPromoteMemberCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550220"></a>

## DECLARE_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 947 · prototype

```
DECLARE_DELEGATE_FourParams(FOnRequestToJoinPartyComplete,const FUniqueNetId &,const FUniqueNetId &,const FDateTime &,const ERequestToJoinPartyCompletionResult)
```

Явное объявление · строки 947–947

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestToJoinPartyComplete,const FUniqueNetId &,const FUniqueNetId &,const FDateTime &,const ERequestToJoinPartyCompletionResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550221"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 962 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(F_PREFIX (OnPartyJoined),const FUniqueNetId &,const FOnlinePartyId &)
```

Явное объявление · строки 962–962

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyJoined),const FUniqueNetId &,const FOnlinePartyId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550222"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 963 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyJoined)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550223"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 970 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(F_PREFIX (OnPartyExited),const FUniqueNetId &,const FOnlinePartyId &)
```

Явное объявление · строки 970–970

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyExited),const FUniqueNetId &,const FOnlinePartyId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550224"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 971 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyExited)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550225"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 980 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyStateChanged),const FUniqueNetId &,const FOnlinePartyId &,EPartyState,EPartyState)
```

Явное объявление · строки 980–980

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyStateChanged),const FUniqueNetId &,const FOnlinePartyId &,EPartyState,EPartyState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550226"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 981 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550227"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 989 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyPromotionLockoutChanged),const FUniqueNetId &,const FOnlinePartyId &,const bool)
```

Явное объявление · строки 989–989

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyPromotionLockoutChanged),const FUniqueNetId &,const FOnlinePartyId &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550228"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 990 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyPromotionLockoutChanged)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550229"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 998 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyConfigChanged),const FUniqueNetId &,const FOnlinePartyId &,const FPartyConfiguration &)
```

Явное объявление · строки 998–998

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyConfigChanged),const FUniqueNetId &,const FOnlinePartyId &,const FPartyConfiguration &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550230"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 999 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyConfigChanged)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550231"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1008 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyDataReceived),const FUniqueNetId &,const FOnlinePartyId &,const FName &,const FOnlinePartyData &)
```

Явное объявление · строки 1008–1008

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyDataReceived),const FUniqueNetId &,const FOnlinePartyId &,const FName &,const FOnlinePartyData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550232"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1009 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyDataReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550233"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1017 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyMemberPromoted),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &)
```

Явное объявление · строки 1017–1017

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyMemberPromoted),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550234"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1018 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyMemberPromoted)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550235"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1027 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyMemberExited),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EMemberExitedReason)
```

Явное объявление · строки 1027–1027

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyMemberExited),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EMemberExitedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550236"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1028 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyMemberExited)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550237"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1036 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyMemberJoined),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &)
```

Явное объявление · строки 1036–1036

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyMemberJoined),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550238"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1037 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyMemberJoined)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550239"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1047 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(F_PREFIX (OnPartyMemberDataReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FName &,const FOnlinePartyData &)
```

Явное объявление · строки 1047–1047

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyMemberDataReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FName &,const FOnlinePartyData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-550240"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1048 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyMemberDataReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550241"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1054 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(F_PREFIX (OnPartyInvitesChanged),const FUniqueNetId &)
```

Явное объявление · строки 1054–1054

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyInvitesChanged),const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550242"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1055 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyInvitesChanged)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550243"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1064 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyInviteRequestReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FUniqueNetId &)
```

Явное объявление · строки 1064–1064

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyInviteRequestReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550244"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1065 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyInviteRequestReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550245"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1072 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(F_PREFIX (OnPartyInviteReceivedEx),const FUniqueNetId &,const IOnlinePartyJoinInfo &)
```

Явное объявление · строки 1072–1072

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyInviteReceivedEx),const FUniqueNetId &,const IOnlinePartyJoinInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550246"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1073 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyInviteReceivedEx)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550247"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1081 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyInviteRemovedEx),const FUniqueNetId &,const IOnlinePartyJoinInfo &,EPartyInvitationRemovedReason)
```

Явное объявление · строки 1081–1081

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyInviteRemovedEx),const FUniqueNetId &,const IOnlinePartyJoinInfo &,EPartyInvitationRemovedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550248"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1082 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyInviteRemovedEx)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550249"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1091 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyInviteResponseReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EInvitationResponse)
```

Явное объявление · строки 1091–1091

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyInviteResponseReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EInvitationResponse). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550250"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1092 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyInviteResponseReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550251"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1100 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyJoinRequestReceived),const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &)
```

Явное объявление · строки 1100–1100

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyJoinRequestReceived),const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550252"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1101 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyJoinRequestReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550253"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1109 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnQueryPartyJoinabilityReceived),const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &)
```

Явное объявление · строки 1109–1109

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnQueryPartyJoinabilityReceived),const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550254"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1110 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnQueryPartyJoinabilityReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550255"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1118 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnFillPartyJoinRequestData),const FUniqueNetId &,const FOnlinePartyId &,FOnlinePartyData &)
```

Явное объявление · строки 1118–1118

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnFillPartyJoinRequestData),const FUniqueNetId &,const FOnlinePartyId &,FOnlinePartyData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550256"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1119 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnFillPartyJoinRequestData)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550257"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1127 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(F_PREFIX (OnPartyAnalyticsEvent),const FUniqueNetId &,const FString &,const TArray<FAnalyticsEventAttribute> &)
```

Явное объявление · строки 1127–1127

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyAnalyticsEvent),const FUniqueNetId &,const FString &,const TArray<FAnalyticsEventAttribute> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550258"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1128 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyAnalyticsEvent)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550259"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1134 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(F_PREFIX (OnPartySystemStateChange),EPartySystemState)
```

Явное объявление · строки 1134–1134

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartySystemStateChange),EPartySystemState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550260"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1135 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartySystemStateChange)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550261"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1144 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(F_PREFIX (OnPartyRequestToJoinReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &)
```

Явное объявление · строки 1144–1144

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyRequestToJoinReceived),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550262"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1145 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyRequestToJoinReceived)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550263"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1155 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(F_PREFIX (OnPartyRequestToJoinRemoved),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &,EPartyRequestToJoinRemovedReason)
```

Явное объявление · строки 1155–1155

```
Объявляет многоадресный делегат. Аргументы объявления — (F_PREFIX (OnPartyRequestToJoinRemoved),const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &,EPartyRequestToJoinRemovedReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-550264"></a>

## PARTY_DECLARE_DELEGATETYPE

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1156 · prototype

```
PARTY_DECLARE_DELEGATETYPE(OnPartyRequestToJoinRemoved)
```

[Одноимённые определения макроса](macros.md#macro-1627)

<a id="sym-550265"></a>

## IOnlinePartySystem::IOnlinePartySystem

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1165 · prototype

```
IOnlinePartySystem::IOnlinePartySystem()
```

Явное объявление · строки 1165–1165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550266"></a>

## IOnlinePartySystem::~IOnlinePartySystem

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1168 · prototype

```
IOnlinePartySystem::~IOnlinePartySystem()
```

Явное объявление · строки 1168–1168

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550267"></a>

## IOnlinePartySystem::RestoreParties

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1176 · prototype

```
void IOnlinePartySystem::RestoreParties(const FUniqueNetId & LocalUserId,const FOnRestorePartiesComplete & CompletionDelegate)
```

Явное объявление · строки 1176–1176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550268"></a>

## IOnlinePartySystem::RestoreInvites

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1184 · prototype

```
void IOnlinePartySystem::RestoreInvites(const FUniqueNetId & LocalUserId,const FOnRestoreInvitesComplete & CompletionDelegate)
```

Явное объявление · строки 1184–1184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550269"></a>

## IOnlinePartySystem::CleanupParties

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1192 · prototype

```
void IOnlinePartySystem::CleanupParties(const FUniqueNetId & LocalUserId,const FOnCleanupPartiesComplete & CompletionDelegate)
```

Явное объявление · строки 1192–1192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550270"></a>

## IOnlinePartySystem::CreateParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1204 · prototype

```
bool IOnlinePartySystem::CreateParty(const FUniqueNetId & LocalUserId,const FOnlinePartyTypeId PartyTypeId,const FPartyConfiguration & PartyConfig,const FOnCreatePartyComplete & Delegate=FOnCreatePartyComplete ())
```

Явное объявление · строки 1204–1204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550271"></a>

## IOnlinePartySystem::UpdateParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1215 · prototype

```
bool IOnlinePartySystem::UpdateParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FPartyConfiguration & PartyConfig,bool bShouldRegenerateReservationKey=false,const FOnUpdatePartyComplete & Delegate=FOnUpdatePartyComplete ())
```

Явное объявление · строки 1215–1215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550272"></a>

## IOnlinePartySystem::JoinParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1226 · prototype

```
bool IOnlinePartySystem::JoinParty(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & OnlinePartyJoinInfo,const FOnJoinPartyComplete & Delegate=FOnJoinPartyComplete ())
```

Явное объявление · строки 1226–1226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550273"></a>

## IOnlinePartySystem::RequestToJoinParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1236 · prototype

```
void IOnlinePartySystem::RequestToJoinParty(const FUniqueNetId & LocalUserId,const FOnlinePartyTypeId PartyTypeId,const FPartyInvitationRecipient & Recipient,const FOnRequestToJoinPartyComplete & Delegate=FOnRequestToJoinPartyComplete ())
```

Явное объявление · строки 1236–1236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550274"></a>

## IOnlinePartySystem::ClearRequestToJoinParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1246 · prototype

```
void IOnlinePartySystem::ClearRequestToJoinParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & Sender,EPartyRequestToJoinRemovedReason Reason)
```

Явное объявление · строки 1246–1246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550275"></a>

## IOnlinePartySystem::QueryPartyJoinability

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1257 · prototype

```
void IOnlinePartySystem::QueryPartyJoinability(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & OnlinePartyJoinInfo,const FOnQueryPartyJoinabilityCompleteEx & Delegate)
```

Явное объявление · строки 1257–1257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550276"></a>

## IOnlinePartySystem::LeaveParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1270 · prototype

```
bool IOnlinePartySystem::LeaveParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,bool bSynchronizeLeave,const FOnLeavePartyComplete & Delegate=FOnLeavePartyComplete ())
```

Явное объявление · строки 1270–1270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550277"></a>

## IOnlinePartySystem::ApproveJoinRequest

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1283 · prototype

```
bool IOnlinePartySystem::ApproveJoinRequest(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RecipientId,bool bIsApproved,int32 DeniedResultCode=0)
```

Явное объявление · строки 1283–1283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550278"></a>

## IOnlinePartySystem::RespondToQueryJoinability

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1295 · prototype

```
void IOnlinePartySystem::RespondToQueryJoinability(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & RecipientId,bool bCanJoin,int32 DeniedResultCode,FOnlinePartyDataConstPtr PartyData)
```

Явное объявление · строки 1295–1295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550279"></a>

## IOnlinePartySystem::SendInvitation

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1308 · prototype

```
bool IOnlinePartySystem::SendInvitation(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FPartyInvitationRecipient & Recipient,const FOnSendPartyInvitationComplete & Delegate=FOnSendPartyInvitationComplete ())
```

Явное объявление · строки 1308–1308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550280"></a>

## IOnlinePartySystem::CancelInvitation

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1318 · prototype

```
void IOnlinePartySystem::CancelInvitation(const FUniqueNetId & LocalUserId,const FUniqueNetId & TargetUserId,const FOnlinePartyId & PartyId,const FOnCancelPartyInvitationComplete & Delegate=FOnCancelPartyInvitationComplete ())
```

Явное объявление · строки 1318–1318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550281"></a>

## IOnlinePartySystem::RejectInvitation

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1328 · prototype

```
bool IOnlinePartySystem::RejectInvitation(const FUniqueNetId & LocalUserId,const FUniqueNetId & SenderId)
```

Явное объявление · строки 1328–1328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550282"></a>

## IOnlinePartySystem::ClearInvitations

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1339 · prototype

```
void IOnlinePartySystem::ClearInvitations(const FUniqueNetId & LocalUserId,const FUniqueNetId & SenderId,const FOnlinePartyId * PartyId=nullptr)
```

Явное объявление · строки 1339–1339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550283"></a>

## IOnlinePartySystem::KickMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1352 · prototype

```
bool IOnlinePartySystem::KickMember(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & TargetMemberId,const FOnKickPartyMemberComplete & Delegate=FOnKickPartyMemberComplete ())
```

Явное объявление · строки 1352–1352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550284"></a>

## IOnlinePartySystem::PromoteMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1365 · prototype

```
bool IOnlinePartySystem::PromoteMember(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & TargetMemberId,const FOnPromotePartyMemberComplete & Delegate=FOnPromotePartyMemberComplete ())
```

Явное объявление · строки 1365–1365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550285"></a>

## IOnlinePartySystem::UpdatePartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1380 · prototype

```
bool IOnlinePartySystem::UpdatePartyData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyData)
```

Явное объявление · строки 1380–1380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550286"></a>

## IOnlinePartySystem::UpdatePartyMemberData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1395 · prototype

```
bool IOnlinePartySystem::UpdatePartyMemberData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyMemberData)
```

Явное объявление · строки 1395–1395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550287"></a>

## IOnlinePartySystem::IsMemberLeader

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1405 · prototype

```
bool IOnlinePartySystem::IsMemberLeader(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId) const
```

Явное объявление · строки 1405–1405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550288"></a>

## IOnlinePartySystem::GetPartyMemberCount

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1414 · prototype

```
uint32 IOnlinePartySystem::GetPartyMemberCount(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId) const
```

Явное объявление · строки 1414–1414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550289"></a>

## IOnlinePartySystem::GetParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1424 · prototype

```
FOnlinePartyConstPtr IOnlinePartySystem::GetParty(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId) const
```

Явное объявление · строки 1424–1424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550290"></a>

## IOnlinePartySystem::GetParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1434 · prototype

```
FOnlinePartyConstPtr IOnlinePartySystem::GetParty(const FUniqueNetId & LocalUserId,const FOnlinePartyTypeId & PartyTypeId) const
```

Явное объявление · строки 1434–1434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550291"></a>

## IOnlinePartySystem::GetPartyMember

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1445 · prototype

```
FOnlinePartyMemberConstPtr IOnlinePartySystem::GetPartyMember(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId) const
```

Явное объявление · строки 1445–1445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550292"></a>

## IOnlinePartySystem::GetPartyData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1457 · prototype

```
FOnlinePartyDataConstPtr IOnlinePartySystem::GetPartyData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace) const
```

Явное объявление · строки 1457–1457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550293"></a>

## IOnlinePartySystem::GetPartyMemberData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1470 · prototype

```
FOnlinePartyDataConstPtr IOnlinePartySystem::GetPartyMemberData(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,const FName & Namespace) const
```

Явное объявление · строки 1470–1470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550294"></a>

## IOnlinePartySystem::GetAdvertisedParty

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1481 · prototype

```
IOnlinePartyJoinInfoConstPtr IOnlinePartySystem::GetAdvertisedParty(const FUniqueNetId & LocalUserId,const FUniqueNetId & UserId,const FOnlinePartyTypeId PartyTypeId) const
```

Явное объявление · строки 1481–1481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550295"></a>

## IOnlinePartySystem::GetJoinedParties

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1491 · prototype

```
bool IOnlinePartySystem::GetJoinedParties(const FUniqueNetId & LocalUserId,TArray<TSharedRef<const FOnlinePartyId>> & OutPartyIdArray) const
```

Явное объявление · строки 1491–1491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550296"></a>

## IOnlinePartySystem::GetPartyMembers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1502 · prototype

```
bool IOnlinePartySystem::GetPartyMembers(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,TArray<FOnlinePartyMemberConstRef> & OutPartyMembersArray) const
```

Явное объявление · строки 1502–1502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550297"></a>

## IOnlinePartySystem::GetPendingInvites

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1512 · prototype

```
bool IOnlinePartySystem::GetPendingInvites(const FUniqueNetId & LocalUserId,TArray<IOnlinePartyJoinInfoConstRef> & OutPendingInvitesArray) const
```

Явное объявление · строки 1512–1512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550298"></a>

## IOnlinePartySystem::GetPendingJoinRequests

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1523 · prototype

```
bool IOnlinePartySystem::GetPendingJoinRequests(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,TArray<IOnlinePartyPendingJoinRequestInfoConstRef> & OutPendingJoinRequestArray) const
```

Явное объявление · строки 1523–1523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550299"></a>

## IOnlinePartySystem::GetPendingInvitedUsers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1534 · prototype

```
bool IOnlinePartySystem::GetPendingInvitedUsers(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,TArray<FUniqueNetIdRef> & OutPendingInvitedUserArray) const
```

Явное объявление · строки 1534–1534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550300"></a>

## IOnlinePartySystem::GetPendingRequestsToJoin

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1544 · prototype

```
bool IOnlinePartySystem::GetPendingRequestsToJoin(const FUniqueNetId & LocalUserId,TArray<IOnlinePartyRequestToJoinInfoConstRef> & OutRequestsToJoin) const
```

Явное объявление · строки 1544–1544

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550301"></a>

## IOnlinePartySystem::GetPrimaryPartyTypeId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1550 · function

```
const FOnlinePartyTypeId IOnlinePartySystem::GetPrimaryPartyTypeId()
```

Возвращает результат FOnlinePartyTypeId с аргументами PrimaryPartyTypeIdValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1550–1550

```
1550 Возвращает FOnlinePartyTypeId(PrimaryPartyTypeIdValue)
```

<a id="sym-550302"></a>

## IOnlinePartySystem::MakePartyTypeId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1555 · function

```
const FOnlinePartyTypeId IOnlinePartySystem::MakePartyTypeId(const FOnlinePartyTypeId::TInternalType InTypeId)
```

AST · строки 1555–1555

```
1555 Вызывает ensure(InTypeId != PrimaryPartyTypeIdValue)
1555 Возвращает FOnlinePartyTypeId(InTypeId)
```

<a id="sym-550303"></a>

## IOnlinePartySystem::MakeJoinInfoJson

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1564 · prototype

```
FString IOnlinePartySystem::MakeJoinInfoJson(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId)
```

Явное объявление · строки 1564–1564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550304"></a>

## IOnlinePartySystem::MakeJoinInfoFromJson

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1572 · prototype

```
IOnlinePartyJoinInfoConstPtr IOnlinePartySystem::MakeJoinInfoFromJson(const FString & JoinInfoJson)
```

Явное объявление · строки 1572–1572

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550305"></a>

## IOnlinePartySystem::MakeTokenFromJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1581 · prototype

```
FString IOnlinePartySystem::MakeTokenFromJoinInfo(const IOnlinePartyJoinInfo & JoinInfo) const
```

Явное объявление · строки 1581–1581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550306"></a>

## IOnlinePartySystem::MakeJoinInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1590 · prototype

```
IOnlinePartyJoinInfoConstPtr IOnlinePartySystem::MakeJoinInfo(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId)
```

Явное объявление · строки 1590–1590

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550307"></a>

## IOnlinePartySystem::MakeJoinInfoFromToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1599 · prototype

```
IOnlinePartyJoinInfoConstPtr IOnlinePartySystem::MakeJoinInfoFromToken(const FString & Token) const
```

Явное объявление · строки 1599–1599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550308"></a>

## IOnlinePartySystem::ConsumePendingCommandLineInvite

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1606 · prototype

```
IOnlinePartyJoinInfoConstPtr IOnlinePartySystem::ConsumePendingCommandLineInvite()
```

Явное объявление · строки 1606–1606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550309"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1640 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPartyJoined,const FUniqueNetId &,const FOnlinePartyId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
notification of when a party is joined
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
```

<a id="sym-550310"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1647 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPartyExited,const FUniqueNetId &,const FOnlinePartyId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
notification of when a party is exited
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
```

<a id="sym-550311"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1656 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyStateChanged,const FUniqueNetId &,const FOnlinePartyId &,EPartyState,EPartyState)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when a party's state has changed
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param State - state of the party
@param PreviousState - previous state of the party
```

<a id="sym-550312"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1664 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyPromotionLockoutChanged,const FUniqueNetId &,const FOnlinePartyId &,const bool)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when player promotion is locked out.

@param PartyId - id associated with the party
@param bLockoutState - if promotion is currently locked out
```

<a id="sym-550313"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1672 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyConfigChanged,const FUniqueNetId &,const FOnlinePartyId &,const FPartyConfiguration &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when party data is updated
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param PartyConfig - party whose config was updated
```

<a id="sym-550314"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1681 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyDataReceived,const FUniqueNetId &,const FOnlinePartyId &,const FName &,const FOnlinePartyData &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when party data is updated
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param Namespace - namespace the party data is associated with
@param PartyData - party data that was updated
```

<a id="sym-550315"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1689 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyMemberPromoted,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when a member is promoted in a party
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param NewLeaderId - id of member that was promoted
```

<a id="sym-550316"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1698 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyMemberExited,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EMemberExitedReason)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when a member exits a party
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param MemberId - id of member that joined
@param Reason - why the member was removed
```

<a id="sym-550317"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1706 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyMemberJoined,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when a member joins the party
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param MemberId - id of member that joined
```

<a id="sym-550318"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FIVE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1716 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FIVE_PARAM(OnPartyMemberDataReceived,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FName &,const FOnlinePartyData &)
```

[Одноимённые определения макроса](macros.md#macro-433)

Комментарий исходника

```
Notification when party member data is updated
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param MemberId - id of member that had updated data
@param Namespace - namespace the party data is associated with
@param PartyMemberData - party member data that was updated
```

<a id="sym-550319"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1722 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnPartyInvitesChanged,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Notification when an invite list has changed for a party
@param LocalUserId - user that is associated with this notification
```

<a id="sym-550320"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1731 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyInviteRequestReceived,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when a request for an invite has been received
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param SenderId - id of user that sent the invite
@param RequestForId - id of user that sender is requesting the invite for - invalid if the sender is requesting the invite
```

<a id="sym-550321"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1738 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPartyInviteReceivedEx,const FUniqueNetId &,const IOnlinePartyJoinInfo &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Notification when a new invite is received
@param LocalUserId - id associated with this notification
@param Invitation - the invitation that was received
```

<a id="sym-550322"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1746 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyInviteRemovedEx,const FUniqueNetId &,const IOnlinePartyJoinInfo &,EPartyInvitationRemovedReason)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when an invite has been removed
@param LocalUserId id associated with this notification
@param Invitation the invitation that was removed
@param Reason reason the invitation was removed
```

<a id="sym-550323"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1755 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyInviteResponseReceived,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const EInvitationResponse)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when an invitation response is received
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param SenderId - id of user that responded to an invite
@param Response - the response
```

<a id="sym-550324"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1764 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyJoinRequestReceived,const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when a new reservation request is received
Subscriber is expected to call ApproveJoinRequest
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param JoinRequestInfo - data about users that are joining
```

<a id="sym-550325"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1773 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnQueryPartyJoinabilityReceived,const FUniqueNetId &,const FOnlinePartyId &,const IOnlinePartyPendingJoinRequestInfo &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when a player wants to know if the party is in a joinable state
Subscriber is expected to call RespondToQueryJoinability
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param JoinRequestInfo - data about users that are joining
```

<a id="sym-550326"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1782 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnFillPartyJoinRequestData,const FUniqueNetId &,const FOnlinePartyId &,FOnlinePartyData &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when a player wants to know if the party is in a joinable state
Subscriber is expected to call RespondToQueryJoinability
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param PartyData - data provided by the sender for the leader to use to determine joinability
```

<a id="sym-550327"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1791 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnPartyAnalyticsEvent,const FUniqueNetId &,const FString &,const TArray<FAnalyticsEventAttribute> &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Notification when an analytics event needs to be recorded
Subscriber is expected to record the event
@param LocalUserId - id associated with this event
@param EventName - name of the event
@param Attributes - attributes for the event
```

<a id="sym-550328"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1797 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnPartySystemStateChange,EPartySystemState)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Notification of party system state change
@param NewState - new state this partysystem is in
```

<a id="sym-550329"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1806 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnPartyRequestToJoinReceived,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Notification when a new party join request is received
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param RequesterId - id of player who requested to join
@param Request - request to join information
```

<a id="sym-550330"></a>

## IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FIVE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1816 · prototype

```
IOnlinePartySystem::DEFINE_ONLINE_DELEGATE_FIVE_PARAM(OnPartyRequestToJoinRemoved,const FUniqueNetId &,const FOnlinePartyId &,const FUniqueNetId &,const IOnlinePartyRequestToJoinInfo &,EPartyRequestToJoinRemovedReason)
```

[Одноимённые определения макроса](macros.md#macro-433)

Комментарий исходника

```
Notification when a new party join request is removed
@param LocalUserId - id associated with this notification
@param PartyId - id associated with the party
@param RequesterId - id of player who requested to join
@param Request - request to join information
@param Reason - the reason why the request was removed
```

<a id="sym-550331"></a>

## IOnlinePartySystem::DumpPartyState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 1821 · prototype

```
void IOnlinePartySystem::DumpPartyState()
```

Явное объявление · строки 1821–1821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550332"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2044 · prototype

```
const TCHAR * ToString(const EPartyState Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549394)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550333"></a>

## EPartyStateFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2046 · prototype

```
EPartyState EPartyStateFromString(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549395)

Комментарий исходника

```
@return the enum version of the string passed in
```

<a id="sym-550334"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2049 · prototype

```
const TCHAR * ToString(const EMemberConnectionStatus Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549396)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550335"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2051 · prototype

```
const TCHAR * ToString(const EMemberExitedReason Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549397)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550336"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2053 · prototype

```
const TCHAR * ToString(const EPartyInvitationRemovedReason Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549398)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550337"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2055 · prototype

```
const TCHAR * ToString(const EPartyRequestToJoinRemovedReason Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549399)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550338"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2057 · prototype

```
const TCHAR * ToString(const ECreatePartyCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549400)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550339"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2059 · prototype

```
const TCHAR * ToString(const ESendPartyInvitationCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549401)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550340"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2061 · prototype

```
const TCHAR * ToString(const EJoinPartyCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549402)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550341"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2063 · prototype

```
const TCHAR * ToString(const ELeavePartyCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549403)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550342"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2065 · prototype

```
const TCHAR * ToString(const EUpdateConfigCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549404)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550343"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2067 · prototype

```
const TCHAR * ToString(const EKickMemberCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549405)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550344"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2069 · prototype

```
const TCHAR * ToString(const EPromoteMemberCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549406)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550345"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2071 · prototype

```
const TCHAR * ToString(const EInvitationResponse Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549407)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550346"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2073 · prototype

```
const TCHAR * ToString(const ERequestToJoinPartyCompletionResult Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549411)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550347"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2076 · prototype

```
const TCHAR * ToString(const PartySystemPermissions::EPermissionType Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549408)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550348"></a>

## PartySystemPermissionTypeFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2078 · prototype

```
PartySystemPermissions::EPermissionType PartySystemPermissionTypeFromString(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549409)

Комментарий исходника

```
@return the enum version of the string passed in
```

<a id="sym-550349"></a>

## ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2081 · prototype

```
const TCHAR * ToString(const EJoinRequestAction Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549410)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550350"></a>

## JoinRequestActionFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2083 · prototype

```
EJoinRequestAction JoinRequestActionFromString(const TCHAR * Value)
```

[Разбор связанной реализации](symbols-0550.md#sym-549412)

Комментарий исходника

```
@return the enum version of the string passed in
```

<a id="sym-550351"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2086 · prototype

```
FString ToDebugString(const FPartyConfiguration & PartyConfiguration)
```

[Разбор связанной реализации](symbols-0550.md#sym-549413)

Комментарий исходника

```
Dump party configuration for debugging
```

<a id="sym-550352"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2088 · prototype

```
FString ToDebugString(const IOnlinePartyJoinInfo & JoinInfo)
```

[Разбор связанной реализации](symbols-0550.md#sym-549414)

Комментарий исходника

```
Dump join info for debugging
```

<a id="sym-550353"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2090 · prototype

```
FString ToDebugString(const FOnlineKeyValuePairs<FString,FVariantData> & KeyValAttrs)
```

[Разбор связанной реализации](symbols-0550.md#sym-549415)

Комментарий исходника

```
Dump key/value pairs for debugging
```

<a id="sym-550354"></a>

## ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePartyInterface.h, строка 2092 · prototype

```
FString ToDebugString(const FOnlinePartyData & PartyData)
```

[Разбор связанной реализации](symbols-0550.md#sym-549416)

Комментарий исходника

```
Dump state about the party data for debugging
```

<a id="sym-550355"></a>

## DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_SixParams(FWarnUserPlayTime,const FUniqueNetId &,int32,float,const FString &,const FString &,const FString &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FWarnUserPlayTime,const FUniqueNetId &,int32,float,const FString &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-550356"></a>

## IOnlinePlayTimeLimit::~IOnlinePlayTimeLimit

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 28 · prototype

```
IOnlinePlayTimeLimit::~IOnlinePlayTimeLimit()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550357"></a>

## IOnlinePlayTimeLimit::GetModularFeatureName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 34 · function

```
FName IOnlinePlayTimeLimit::GetModularFeatureName()
```

AST · строки 34–38

```
36 Объявляет — static FName FeatureName = FName(TEXT("OnlinePlayTimeLimit"));
37 Возвращает FeatureName
```

<a id="sym-550358"></a>

## IOnlinePlayTimeLimit::HasTimeLimit

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 45 · prototype

```
bool IOnlinePlayTimeLimit::HasTimeLimit(const FUniqueNetId & UserId)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550359"></a>

## IOnlinePlayTimeLimit::GetPlayTimeMinutes

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 52 · prototype

```
int32 IOnlinePlayTimeLimit::GetPlayTimeMinutes(const FUniqueNetId & UserId)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550360"></a>

## IOnlinePlayTimeLimit::GetRewardRate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 60 · prototype

```
float IOnlinePlayTimeLimit::GetRewardRate(const FUniqueNetId & UserId)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550361"></a>

## IOnlinePlayTimeLimit::GetWarnUserPlayTimeDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePlayTimeLimit.h, строка 65 · prototype

```
FWarnUserPlayTime & IOnlinePlayTimeLimit::GetWarnUserPlayTimeDelegate()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550362"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlinePresence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550363"></a>

## EOnlinePresenceState::ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 70 · prototype

```
const TCHAR * EOnlinePresenceState::ToString(EOnlinePresenceState::Type EnumVal)
```

[Разбор связанной реализации](symbols-0550.md#sym-549418)

Комментарий исходника

```
@return the stringified version of the enum passed in
```

<a id="sym-550364"></a>

## EOnlinePresenceState::FromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 75 · prototype

```
EOnlinePresenceState::Type EOnlinePresenceState::FromString(const TCHAR * StringVal)
```

[Разбор связанной реализации](symbols-0550.md#sym-549419)

Комментарий исходника

```
@return EOnlinePresenceState from the string passed in
```

<a id="sym-550365"></a>

## EOnlinePresenceState::ToLocText

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 91 · prototype

```
const FText EOnlinePresenceState::ToLocText(EOnlinePresenceState::Type EnumVal)
```

[Разбор связанной реализации](symbols-0550.md#sym-549420)

Комментарий исходника

```
@return the loc text version of the enum passed in
```

<a id="sym-550366"></a>

## FOnlineUserPresenceStatus::FOnlineUserPresenceStatus

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 101 · function

```
FOnlineUserPresenceStatus::FOnlineUserPresenceStatus()
```

AST · строки 101–104

```
102 Инициализирует — : State(EOnlinePresenceState::Offline)
103 Пустое тело функции.
```

<a id="sym-550367"></a>

## FOnlineUserPresenceStatus::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 106 · function

```
FString FOnlineUserPresenceStatus::ToDebugString() const
```

AST · строки 106–114

```
108 Объявляет — FString PropertiesStr;
109 Перебор — for (const TPair<FPresenceKey, FVariantData>& Pair : Properties)
111   Обновляет PropertiesStr операцией += с FString::Printf(TEXT("\n%s : %s"), *Pair.Key, *Pair.Value.ToString())
113 Возвращает FString::Printf(TEXT("FOnlineUserPresenceStatus {State: %s, Status: %s, Properties: %s}"), EOnlinePresenceState::ToString(State), *StatusStr, *PropertiesStr)
```

<a id="sym-550368"></a>

## FOnlinePresenceSetPresenceParameters::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 130 · function

```
FString FOnlinePresenceSetPresenceParameters::ToDebugString() const
```

AST · строки 130–148

```
132 Объявляет — FString PropertiesStr;
133 Если (Properties.IsSet())
135   Перебор — for (const TPair<FPresenceKey, FVariantData>& Pair : Properties.GetValue())
137     Обновляет PropertiesStr операцией += с FString::Printf(TEXT("\n%s : %s"), *Pair.Key, *Pair.Value.ToString())
140 Иначе
142   Записывает в PropertiesStr значение TEXT("Unset")
144 Возвращает FString::Printf(TEXT("FOnlinePresenceSetPresenceParameters {State: %s, Status: %s, Properties: %s}"), State.IsSet() ? EOnlinePresenceState::ToString(State.GetValue()) : TEXT("Unset"), StatusStr.IsSet() ? *StatusStr.GetValue() : TEXT("Unset"), *PropertiesStr)
```

<a id="sym-550369"></a>

## FOnlineUserPresence::FOnlineUserPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 167 · function

```
FOnlineUserPresence::FOnlineUserPresence()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает Reset()
```

<a id="sym-550370"></a>

## FOnlineUserPresence::Reset

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 172 · function

```
void FOnlineUserPresence::Reset()
```

AST · строки 172–182

```
174 Записывает в SessionId значение nullptr
175 Записывает в bIsOnline значение 0
176 Записывает в bIsPlaying значение 0
177 Записывает в bIsPlayingThisGame значение 0
178 Записывает в bIsJoinable значение 0
179 Записывает в bHasVoiceSupport значение 0
180 Записывает в Status значение FOnlineUserPresenceStatus()
181 Записывает в LastOnline значение FDateTime::MaxValue()
```

<a id="sym-550371"></a>

## FOnlineUserPresence::GetPlatform

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 184 · function

```
const FString FOnlineUserPresence::GetPlatform() const
```

AST · строки 184–193

```
186 Объявляет — FString ParsedOnlinePlatform = TEXT("");
187 Объявляет — const FVariantData* VariantOnlinePlatform = Status.Properties.Find(DefaultPlatformKey);
188 Если (VariantOnlinePlatform != nullptr && VariantOnlinePlatform->GetType() == EOnlineKeyValuePairDataType::String)
190   Вызывает VariantOnlinePlatform->GetValue(ParsedOnlinePlatform)
192 Возвращает ParsedOnlinePlatform
```

<a id="sym-550372"></a>

## FOnlineUserPresence::GetAppId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 195 · function

```
const FString FOnlineUserPresence::GetAppId() const
```

AST · строки 195–209

```
197 Объявляет — FString Result = TEXT("");
198 Объявляет — const FVariantData* AppId = Status.Properties.Find(DefaultAppIdKey);
199 Объявляет — const FVariantData* OverrideAppId = Status.Properties.Find(OverrideAppIdKey);
200 Если (OverrideAppId != nullptr && OverrideAppId->GetType() == EOnlineKeyValuePairDataType::String)
202   Вызывает OverrideAppId->GetValue(Result)
204 Иначе
204   Если (AppId != nullptr && AppId->GetType() == EOnlineKeyValuePairDataType::String)
206     Вызывает AppId->GetValue(Result)
208 Возвращает Result
```

<a id="sym-550373"></a>

## FOnlineUserPresence::ToDebugString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 211 · function

```
FString FOnlineUserPresence::ToDebugString() const
```

AST · строки 211–214

```
213 Возвращает FString::Printf(TEXT("FOnlineUserPresence {Online: %d Playing: %d ThisGame: %d Joinable: %d VoiceSupport: %d SessionId: %s Status: %s"), bIsOnline, bIsPlaying, bIsPlayingThisGame, bIsJoinable, bHasVoiceSupport, SessionId.IsValid() ? *SessionId->ToDebugString() : TEXT("NULL"), *Status.ToDebugString())
```

<a id="sym-550374"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 223 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresenceReceived,const class FUniqueNetId &,const TSharedRef<FOnlineUserPresence> &)
```

Явное объявление · строки 223–223

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresenceReceived,const class FUniqueNetId &,const TSharedRef<FOnlineUserPresence> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550375"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 232 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPresenceArrayUpdated,const class FUniqueNetId &,const TArray<TSharedRef<FOnlineUserPresence>> &)
```

Явное объявление · строки 232–232

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPresenceArrayUpdated,const class FUniqueNetId &,const TArray<TSharedRef<FOnlineUserPresence>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550376"></a>

## IOnlinePresence::~IOnlinePresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 242 · prototype

```
IOnlinePresence::~IOnlinePresence()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550377"></a>

## IOnlinePresence::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 250 · prototype

```
IOnlinePresence::DECLARE_DELEGATE_TwoParams(FOnPresenceTaskCompleteDelegate,const class FUniqueNetId &,const bool)
```

Явное объявление · строки 250–250

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPresenceTaskCompleteDelegate,const class FUniqueNetId &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550378"></a>

## IOnlinePresence::SetPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 259 · prototype

```
void IOnlinePresence::SetPresence(const FUniqueNetId & User,const FOnlineUserPresenceStatus & Status,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550379"></a>

## IOnlinePresence::SetPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 268 · prototype

```
UE_API void IOnlinePresence::SetPresence(const FUniqueNetId & User,FOnlinePresenceSetPresenceParameters && Parameters,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

[Разбор связанной реализации](symbols-0550.md#sym-549421)

Комментарий исходника

```
Starts an async task that sets presence information for the user.

@param User The unique id of the user whose presence is being set.
@param Status The collection of state and key/value pairs to set as the user's presence data.
@param Delegate The delegate to be executed when the potentially asynchronous set operation completes.
```

<a id="sym-550380"></a>

## IOnlinePresence::QueryPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 277 · prototype

```
void IOnlinePresence::QueryPresence(const FUniqueNetId & User,const FOnPresenceTaskCompleteDelegate & Delegate=FOnPresenceTaskCompleteDelegate ())
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550381"></a>

## IOnlinePresence::QueryPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 287 · function

```
void IOnlinePresence::QueryPresence(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & UserIds,const FOnPresenceTaskCompleteDelegate & Delegate)
```

Границы Ctags · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-550382"></a>

## IOnlinePresence::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 295 · prototype

```
IOnlinePresence::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPresenceReceived,const class FUniqueNetId &,const TSharedRef<FOnlineUserPresence> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate executed when new presence data is available for a user.

@param UserId The unique id of the user whose presence was received.
@param Presence The presence that was received.
```

<a id="sym-550383"></a>

## IOnlinePresence::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 303 · prototype

```
IOnlinePresence::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPresenceArrayUpdated,const class FUniqueNetId &,const TArray<TSharedRef<FOnlineUserPresence>> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate executed when the array of presence data for a user changes.

@param UserId The unique id of the user whose presence was received.
@param PresenceArray The updated presence array
```

<a id="sym-550384"></a>

## IOnlinePresence::GetCachedPresence

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 312 · prototype

```
EOnlineCachedResult::Type IOnlinePresence::GetCachedPresence(const FUniqueNetId & User,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550385"></a>

## IOnlinePresence::GetCachedPresenceForApp

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePresenceInterface.h, строка 323 · prototype

```
EOnlineCachedResult::Type IOnlinePresence::GetCachedPresenceForApp(const FUniqueNetId & LocalUserId,const FUniqueNetId & User,const FString & AppId,TSharedPtr<FOnlineUserPresence> & OutPresence)
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550386"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlinePurchase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550387"></a>

## FPurchaseCheckoutRequest::AddPurchaseOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 41 · function

```
void FPurchaseCheckoutRequest::AddPurchaseOffer(const FOfferNamespace & InNamespace,const FUniqueOfferId & InOfferId,int32 InQuantity,bool bInIsConsumable=true)
```

AST · строки 41–44

```
43 Вызывает PurchaseOffers.Add(FPurchaseOfferEntry(InNamespace, InOfferId, InQuantity, bInIsConsumable))
```

<a id="sym-550388"></a>

## FPurchaseCheckoutRequest::FPurchaseOfferEntry::FPurchaseOfferEntry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 50 · function

```
FPurchaseCheckoutRequest::FPurchaseOfferEntry::FPurchaseOfferEntry(const FOfferNamespace & InOfferNamespace,const FUniqueOfferId & InOfferId,int32 InQuantity,bool bInIsConsumable)
```

AST · строки 50–54

```
51 Инициализирует — : OfferNamespace(InOfferNamespace) , OfferId(InOfferId) , Quantity(InQuantity)
54 Пустое тело функции.
```

<a id="sym-550389"></a>

## FPurchaseReceipt::FPurchaseReceipt

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 106 · function

```
FPurchaseReceipt::FPurchaseReceipt()
```

AST · строки 106–109

```
107 Инициализирует — : TransactionState(EPurchaseTransactionState::NotStarted)
108 Пустое тело функции.
```

<a id="sym-550390"></a>

## FPurchaseReceipt::FLineItemInfo::IsRedeemable

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 123 · function

```
bool FPurchaseReceipt::FLineItemInfo::IsRedeemable() const
```

AST · строки 123–123

```
123 Возвращает !ValidationInfo.IsEmpty()
```

<a id="sym-550391"></a>

## FPurchaseReceipt::FReceiptOfferEntry::FReceiptOfferEntry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 138 · function

```
FPurchaseReceipt::FReceiptOfferEntry::FReceiptOfferEntry()
```

AST · строки 138–141

```
139 Инициализирует — : Quantity(0)
140 Пустое тело функции.
```

<a id="sym-550392"></a>

## FPurchaseReceipt::FReceiptOfferEntry::FReceiptOfferEntry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 143 · function

```
FPurchaseReceipt::FReceiptOfferEntry::FReceiptOfferEntry(const FOfferNamespace & InNamespace,const FUniqueOfferId & InOfferId,int32 InQuantity)
```

AST · строки 143–148

```
144 Инициализирует — : Namespace(InNamespace) , OfferId(InOfferId) , Quantity(InQuantity)
147 Пустое тело функции.
```

<a id="sym-550393"></a>

## FPurchaseReceipt::AddReceiptOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 172 · function

```
void FPurchaseReceipt::AddReceiptOffer(const FOfferNamespace & InNamespace,const FUniqueOfferId & InOfferId,int32 InQuantity)
```

AST · строки 172–175

```
174 Вызывает ReceiptOffers.Add(FReceiptOfferEntry(InNamespace, InOfferId, InQuantity))
```

<a id="sym-550394"></a>

## FPurchaseReceipt::AddReceiptOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 177 · function

```
void FPurchaseReceipt::AddReceiptOffer(const FReceiptOfferEntry & ReceiptOffer)
```

Передаёт управление ReceiptOffers.Add с аргументами ReceiptOffer. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает ReceiptOffers.Add(ReceiptOffer)
```

<a id="sym-550395"></a>

## FPurchaseReceipt::AddReceiptOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 182 · function

```
void FPurchaseReceipt::AddReceiptOffer(FReceiptOfferEntry && ReceiptOffer)
```

AST · строки 182–185

```
184 Вызывает ReceiptOffers.Add(MoveTemp(ReceiptOffer))
```

<a id="sym-550396"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 221 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnPurchaseCheckoutComplete,const FOnlineError &,const TSharedRef<FPurchaseReceipt> &)
```

Явное объявление · строки 221–221

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPurchaseCheckoutComplete,const FOnlineError &,const TSharedRef<FPurchaseReceipt> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550397"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 226 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPurchaseReceiptlessCheckoutComplete,const FOnlineError &)
```

Явное объявление · строки 226–226

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPurchaseReceiptlessCheckoutComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550398"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 231 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnPurchaseRedeemCodeComplete,const FOnlineError &,const TSharedRef<FPurchaseReceipt> &)
```

Явное объявление · строки 231–231

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPurchaseRedeemCodeComplete,const FOnlineError &,const TSharedRef<FPurchaseReceipt> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550399"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 236 · prototype

```
DECLARE_DELEGATE_OneParam(FOnQueryReceiptsComplete,const FOnlineError &)
```

Явное объявление · строки 236–236

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryReceiptsComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550400"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 241 · prototype

```
DECLARE_DELEGATE_OneParam(FOnShowAlternativeBillingInformationDialogComplete,const FOnlineError &)
```

Явное объявление · строки 241–241

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShowAlternativeBillingInformationDialogComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550401"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 246 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnFinalizeReceiptValidationInfoComplete,const FOnlineError &,const FString &)
```

Явное объявление · строки 246–246

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFinalizeReceiptValidationInfoComplete,const FOnlineError &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550402"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 251 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnUnexpectedPurchaseReceipt,const FUniqueNetId &)
```

Явное объявление · строки 251–251

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnexpectedPurchaseReceipt,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550403"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 258 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRequestExternalPurchaseTokenComplete,bool,FString)
```

Явное объявление · строки 258–258

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestExternalPurchaseTokenComplete,bool,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550404"></a>

## IOnlinePurchase::~IOnlinePurchase

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 267 · prototype

```
IOnlinePurchase::~IOnlinePurchase()
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550405"></a>

## IOnlinePurchase::IsAllowedToPurchase

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 276 · prototype

```
bool IOnlinePurchase::IsAllowedToPurchase(const FUniqueNetId & UserId)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550406"></a>

## IOnlinePurchase::IsAllowedToPurchase

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 287 · prototype

```
bool IOnlinePurchase::IsAllowedToPurchase(const FUniqueNetId & UserId,FOnlineError & Error)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550407"></a>

## IOnlinePurchase::Checkout

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 296 · prototype

```
void IOnlinePurchase::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseCheckoutComplete & Delegate)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550408"></a>

## IOnlinePurchase::Checkout

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 307 · prototype

```
void IOnlinePurchase::Checkout(const FUniqueNetId & UserId,const FPurchaseCheckoutRequest & CheckoutRequest,const FOnPurchaseReceiptlessCheckoutComplete & Delegate)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550409"></a>

## IOnlinePurchase::FinalizePurchase

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 316 · prototype

```
void IOnlinePurchase::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550410"></a>

## IOnlinePurchase::FinalizePurchase

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 326 · function

```
void IOnlinePurchase::FinalizePurchase(const FUniqueNetId & UserId,const FString & ReceiptId,const FString & ReceiptInfo)
```

Передаёт управление FinalizePurchase с аргументами UserId, ReceiptId. Сам вызов записан как отдельная инструкция.

AST · строки 326–330

```
329 Вызывает FinalizePurchase(UserId, ReceiptId)
```

<a id="sym-550411"></a>

## IOnlinePurchase::RedeemCode

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 339 · prototype

```
void IOnlinePurchase::RedeemCode(const FUniqueNetId & UserId,const FRedeemCodeRequest & RedeemCodeRequest,const FOnPurchaseRedeemCodeComplete & Delegate)
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550412"></a>

## IOnlinePurchase::QueryReceipts

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 348 · prototype

```
void IOnlinePurchase::QueryReceipts(const FUniqueNetId & UserId,bool bRestoreReceipts,const FOnQueryReceiptsComplete & Delegate)
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550413"></a>

## IOnlinePurchase::GetReceipts

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 356 · prototype

```
void IOnlinePurchase::GetReceipts(const FUniqueNetId & UserId,TArray<FPurchaseReceipt> & OutReceipts) const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550414"></a>

## IOnlinePurchase::FinalizeReceiptValidationInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 358 · prototype

```
void IOnlinePurchase::FinalizeReceiptValidationInfo(const FUniqueNetId & UserId,FString & InReceiptValidationInfo,const FOnFinalizeReceiptValidationInfoComplete & Delegate)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550415"></a>

## IOnlinePurchase::ShowAlternativeBillingInformationDialog

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 365 · function

```
void IOnlinePurchase::ShowAlternativeBillingInformationDialog(const FOnShowAlternativeBillingInformationDialogComplete & Delegate)
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-550416"></a>

## IOnlinePurchase::RequestExternalPurchaseToken

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 373 · function

```
void IOnlinePurchase::RequestExternalPurchaseToken(const FOnRequestExternalPurchaseTokenComplete & Delegate) const
```

Передаёт управление Delegate.ExecuteIfBound с аргументами false, "". Сам вызов записан как отдельная инструкция.

AST · строки 373–373

```
373 Вызывает Delegate.ExecuteIfBound(false, "")
```

<a id="sym-550417"></a>

## IOnlinePurchase::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 383 · prototype

```
IOnlinePurchase::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnUnexpectedPurchaseReceipt,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when the local system tells us of a new completed purchase we may not have initiated in-game.
Use this to know about new pending receipts in instances the local client did not start a purchase,
such as when the application is in the background.

@param UserId The beneficiary of this new receipt
```

<a id="sym-550418"></a>

## IOnlinePurchase::OnRedirectToCheckoutComplete

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 386 · prototype

```
void IOnlinePurchase::OnRedirectToCheckoutComplete(const FOnlineError & ErrorResult,const TSharedRef<FPurchaseReceipt> & Receipt,const FOnPurchaseReceiptlessCheckoutComplete Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-550419"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlinePurchaseInterface.h, строка 389 · function

```
const TCHAR * LexToString(EPurchaseTransactionState State)
```

AST · строки 389–404

```
391 Выбор ветви — switch (State)
393   Ветка EPurchaseTransactionState::NotStarted
393     Возвращает TEXT("NotStarted")
394   Ветка EPurchaseTransactionState::Processing
394     Возвращает TEXT("Processing")
395   Ветка EPurchaseTransactionState::Purchased
395     Возвращает TEXT("Purchased")
396   Ветка EPurchaseTransactionState::Failed
396     Возвращает TEXT("Failed")
397   Ветка EPurchaseTransactionState::Deferred
397     Возвращает TEXT("Deferred")
398   Ветка EPurchaseTransactionState::Canceled
398     Возвращает TEXT("Canceled")
399   Ветка EPurchaseTransactionState::Restored
399     Возвращает TEXT("Restored")
400   Ветка EPurchaseTransactionState::NotAllowed
400     Возвращает TEXT("NotAllowed")
401   Ветка EPurchaseTransactionState::Invalid
401     Возвращает TEXT("Invalid")
402   Ветка default
402     Возвращает TEXT("Unknown")
```

<a id="sym-550420"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 13 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCreateSessionComplete,FName,bool)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCreateSessionComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550421"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStartSessionComplete,FName,bool)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStartSessionComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550422"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 31 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateSessionComplete,FName,bool)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateSessionComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550423"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 40 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEndSessionComplete,FName,bool)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndSessionComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550424"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 49 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDestroySessionComplete,FName,bool)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDestroySessionComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550425"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnMatchmakingComplete,FName,bool)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMatchmakingComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550426"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 69 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnStartMatchmakingComplete,FName,const struct FOnlineError &,const struct FSessionMatchmakingResults &)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStartMatchmakingComplete,FName,const struct FOnlineError &,const struct FSessionMatchmakingResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550427"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 77 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCancelMatchmakingComplete,FName,bool)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCancelMatchmakingComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550428"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 85 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnFindSessionsComplete,bool)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindSessionsComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550429"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionDelegates.h, строка 93 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnCancelFindSessionsComplete,bool)
```

Явное объявление · строки 93–93

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCancelFindSessionsComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550430"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineSession,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550431"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 48 · function

```
const TCHAR * LexToString(const EOnJoinSessionCompleteResult::Type Value)
```

AST · строки 48–67

```
50 Выбор ветви — switch (Value)
52   Ветка EOnJoinSessionCompleteResult::Success
53     Возвращает TEXT("Success")
54   Ветка EOnJoinSessionCompleteResult::SessionIsFull
55     Возвращает TEXT("SessionIsFull")
56   Ветка EOnJoinSessionCompleteResult::SessionDoesNotExist
57     Возвращает TEXT("SessionDoesNotExist")
58   Ветка EOnJoinSessionCompleteResult::CouldNotRetrieveAddress
59     Возвращает TEXT("CouldNotRetrieveAddress")
60   Ветка EOnJoinSessionCompleteResult::AlreadyInSession
61     Возвращает TEXT("AlreadyInSession")
62   Ветка EOnJoinSessionCompleteResult::UnknownError
63     Операция — ;
66 Возвращает TEXT("UnknownError")
```

<a id="sym-550432"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 75 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnJoinSessionComplete,FName,EOnJoinSessionCompleteResult::Type)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnJoinSessionComplete,FName,EOnJoinSessionCompleteResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550433"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 84 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSessionParticipantJoined,FName,const FUniqueNetId &)
```

Явное объявление · строки 84–84

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionParticipantJoined,FName,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550434"></a>

## ToLogString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 100 · prototype

```
const TCHAR * ToLogString(EOnSessionParticipantLeftReason LeaveReason)
```

[Разбор связанной реализации](symbols-0550.md#sym-549422)

<a id="sym-550435"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSessionParticipantLeft,FName,const FUniqueNetId &,EOnSessionParticipantLeftReason)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionParticipantLeft,FName,const FUniqueNetId &,EOnSessionParticipantLeftReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550436"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 116 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnQosDataRequested,FName)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQosDataRequested,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550437"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 124 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSessionSettingsUpdated,FName,const FOnlineSessionSettings &)
```

Явное объявление · строки 124–124

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionSettingsUpdated,FName,const FOnlineSessionSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550438"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 133 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSessionParticipantSettingsUpdated,FName,const FUniqueNetId &,const FOnlineSessionSettings &)
```

Явное объявление · строки 133–133

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionParticipantSettingsUpdated,FName,const FUniqueNetId &,const FOnlineSessionSettings &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550439"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 144 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnSingleSessionResultComplete,int32,bool,const FOnlineSessionSearchResult &)
```

Явное объявление · строки 144–144

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSingleSessionResultComplete,int32,bool,const FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550440"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 155 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnFindFriendSessionComplete,int32,bool,const TArray<FOnlineSessionSearchResult> &)
```

Явное объявление · строки 155–155

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFindFriendSessionComplete,int32,bool,const TArray<FOnlineSessionSearchResult> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550441"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 163 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnPingSearchResultsComplete,bool)
```

Явное объявление · строки 163–163

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPingSearchResultsComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550442"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 176 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnSessionUserInviteAccepted,const bool,const int32,FUniqueNetIdPtr,const FOnlineSessionSearchResult &)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionUserInviteAccepted,const bool,const int32,FUniqueNetIdPtr,const FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550443"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 188 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnSessionInviteReceived,const FUniqueNetId &,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult &)
```

Явное объявление · строки 188–188

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionInviteReceived,const FUniqueNetId &,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550444"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 198 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnRegisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool)
```

Явное объявление · строки 198–198

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRegisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550445"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 208 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnUnregisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool)
```

Явное объявление · строки 208–208

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUnregisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550446"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 214 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnRegisterLocalPlayerCompleteDelegate,const FUniqueNetId &,EOnJoinSessionCompleteResult::Type)
```

Явное объявление · строки 214–214

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRegisterLocalPlayerCompleteDelegate,const FUniqueNetId &,EOnJoinSessionCompleteResult::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550447"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 219 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnUnregisterLocalPlayerCompleteDelegate,const FUniqueNetId &,const bool)
```

Явное объявление · строки 219–219

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUnregisterLocalPlayerCompleteDelegate,const FUniqueNetId &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550448"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 232 · function

```
const TCHAR * LexToString(const ESessionFailure::Type Value)
```

AST · строки 232–241

```
234 Выбор ветви — switch (Value)
236   Ветка ESessionFailure::ServiceConnectionLost
237     Возвращает TEXT("ServiceConnectionLost")
240 Возвращает TEXT("UnknownError")
```

<a id="sym-550449"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 249 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSessionFailure,const FUniqueNetId &,ESessionFailure::Type)
```

Явное объявление · строки 249–249

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSessionFailure,const FUniqueNetId &,ESessionFailure::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550450"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 259 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDestroySessionRequested,int32,FName)
```

Явное объявление · строки 259–259

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDestroySessionRequested,int32,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550451"></a>

## IOnlineSession::IOnlineSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 287 · function

```
IOnlineSession::IOnlineSession()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-550452"></a>

## IOnlineSession::AddNamedSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 297 · prototype

```
class:FNamedOnlineSession * IOnlineSession::AddNamedSession(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550453"></a>

## IOnlineSession::AddNamedSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 307 · prototype

```
class:FNamedOnlineSession * IOnlineSession::AddNamedSession(FName SessionName,const FOnlineSession & Session)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550454"></a>

## IOnlineSession::~IOnlineSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 310 · prototype

```
IOnlineSession::~IOnlineSession()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550455"></a>

## IOnlineSession::CreateSessionIdFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 317 · prototype

```
FUniqueNetIdPtr IOnlineSession::CreateSessionIdFromString(const FString & SessionIdStr)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550456"></a>

## IOnlineSession::GetNamedSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 326 · prototype

```
class:FNamedOnlineSession * IOnlineSession::GetNamedSession(FName SessionName)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550457"></a>

## IOnlineSession::RemoveNamedSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 333 · prototype

```
void IOnlineSession::RemoveNamedSession(FName SessionName)
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550458"></a>

## IOnlineSession::HasPresenceSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 338 · prototype

```
bool IOnlineSession::HasPresenceSession()
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550459"></a>

## IOnlineSession::GetSessionState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 347 · prototype

```
EOnlineSessionState::Type IOnlineSession::GetSessionState(FName SessionName) const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550460"></a>

## IOnlineSession::CreateSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 360 · prototype

```
bool IOnlineSession::CreateSession(int32 HostingPlayerNum,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550461"></a>

## IOnlineSession::CreateSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 373 · prototype

```
bool IOnlineSession::CreateSession(const FUniqueNetId & HostingPlayerId,FName SessionName,const FOnlineSessionSettings & NewSessionSettings)
```

Явное объявление · строки 373–373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550462"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 381 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnCreateSessionComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a session create request has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550463"></a>

## IOnlineSession::StartSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 390 · prototype

```
bool IOnlineSession::StartSession(FName SessionName)
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550464"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 398 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnStartSessionComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the online session has transitioned to the started state

@param SessionName the name of the session the that has transitioned to started
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550465"></a>

## IOnlineSession::UpdateSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 409 · prototype

```
bool IOnlineSession::UpdateSession(FName SessionName,FOnlineSessionSettings & UpdatedSessionSettings,bool bShouldRefreshOnlineData=true)
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550466"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 417 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnUpdateSessionComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a update request has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550467"></a>

## IOnlineSession::EndSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 426 · prototype

```
bool IOnlineSession::EndSession(FName SessionName)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550468"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 434 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnEndSessionComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the online session has transitioned to the ending state

@param SessionName the name of the session the that was ended
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550469"></a>

## IOnlineSession::DestroySession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 445 · prototype

```
bool IOnlineSession::DestroySession(FName SessionName,const FOnDestroySessionCompleteDelegate & CompletionDelegate=FOnDestroySessionCompleteDelegate ())
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550470"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 453 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnDestroySessionComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a destroying an online session has completed

@param SessionName the name of the session this callback is for
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550471"></a>

## IOnlineSession::IsPlayerInSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 461 · prototype

```
bool IOnlineSession::IsPlayerInSession(FName SessionName,const FUniqueNetId & UniqueId)
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550472"></a>

## IOnlineSession::StartMatchmaking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 473 · prototype

```
bool IOnlineSession::StartMatchmaking(const TArray<FUniqueNetIdRef> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Явное объявление · строки 473–473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550473"></a>

## IOnlineSession::StartMatchmaking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 485 · prototype

```
bool IOnlineSession::StartMatchmaking(const TArray<FSessionMatchmakingUser> & LocalPlayers,FName SessionName,const FOnlineSessionSettings & NewSessionSettings,TSharedRef<FOnlineSessionSearch> & SearchSettings,const FOnStartMatchmakingComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0550.md#sym-549424)

Комментарий исходника

```
Begins cloud based matchmaking for a session

@param LocalPlayers the ids of all local players that will participate in the match
@param SessionName the name of the session to use, usually will be GAME_SESSION_NAME
@param NewSessionSettings the desired settings to match against or create with when forming new sessions
@param SearchSettings the desired settings that the matched session will have

@return true if successful searching for sessions, false otherwise
```

<a id="sym-550474"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 493 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnMatchmakingComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the cloud matchmaking has completed

@param SessionName The name of the session that was found via matchmaking
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550475"></a>

## IOnlineSession::CancelMatchmaking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 501 · prototype

```
bool IOnlineSession::CancelMatchmaking(int32 SearchingPlayerNum,FName SessionName)
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550476"></a>

## IOnlineSession::CancelMatchmaking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 509 · prototype

```
bool IOnlineSession::CancelMatchmaking(const FUniqueNetId & SearchingPlayerId,FName SessionName)
```

Явное объявление · строки 509–509

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550477"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 517 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnCancelMatchmakingComplete,FName,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the cloud matchmaking has been canceled

@param SessionName the name of the session that was canceled
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550478"></a>

## IOnlineSession::FindSessions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 527 · prototype

```
bool IOnlineSession::FindSessions(int32 SearchingPlayerNum,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550479"></a>

## IOnlineSession::FindSessions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 537 · prototype

```
bool IOnlineSession::FindSessions(const FUniqueNetId & SearchingPlayerId,const TSharedRef<FOnlineSessionSearch> & SearchSettings)
```

Явное объявление · строки 537–537

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550480"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 544 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnFindSessionsComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when the search for an online session has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550481"></a>

## IOnlineSession::FindSessionById

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 557 · prototype

```
bool IOnlineSession::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550482"></a>

## IOnlineSession::FindSessionById

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 571 · function

```
bool IOnlineSession::FindSessionById(const FUniqueNetId & SearchingUserId,const FUniqueNetId & SessionId,const FUniqueNetId & FriendId,const FString & UserData,const FOnSingleSessionResultCompleteDelegate & CompletionDelegate)
```

Возвращает результат FindSessionById с аргументами SearchingUserId, SessionId, FriendId, CompletionDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает FindSessionById(SearchingUserId, SessionId, FriendId, CompletionDelegate)
```

<a id="sym-550483"></a>

## IOnlineSession::CancelFindSessions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 581 · prototype

```
bool IOnlineSession::CancelFindSessions()
```

Явное объявление · строки 581–581

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550484"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 588 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnCancelFindSessionsComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when the cancellation of a search for an online session has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550485"></a>

## IOnlineSession::PingSearchResults

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 598 · prototype

```
bool IOnlineSession::PingSearchResults(const FOnlineSessionSearchResult & SearchResult)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550486"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 605 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnPingSearchResultsComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when an individual server's query has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550487"></a>

## IOnlineSession::JoinSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 616 · prototype

```
bool IOnlineSession::JoinSession(int32 LocalUserNum,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

Явное объявление · строки 616–616

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550488"></a>

## IOnlineSession::JoinSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 627 · prototype

```
bool IOnlineSession::JoinSession(const FUniqueNetId & LocalUserId,FName SessionName,const FOnlineSessionSearchResult & DesiredSession)
```

Явное объявление · строки 627–627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550489"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 636 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnJoinSessionComplete,FName,EOnJoinSessionCompleteResult::Type)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the process for a local user joining an online session has completed

@param SessionName the name of the session this callback is for
@param Result EOnJoinSessionCompleteResult describing the outcome of the call
```

<a id="sym-550490"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 643 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnSessionParticipantJoined,FName,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a player joins a session
@param SessionName The name of the session
@param UniqueId The ID of the user who joined
```

<a id="sym-550491"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 651 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnSessionParticipantLeft,FName,const FUniqueNetId &,EOnSessionParticipantLeftReason)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a player leaves a session
@param SessionName The name of the session
@param UniqueId The ID of the user who left
@param LeaveReason An enum defining the motive for the participant's leave
```

<a id="sym-550492"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 657 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnQosDataRequested,FName)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when session is requesting QOS measurements
@param The name of the session for which the measurements need to be made
```

<a id="sym-550493"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 665 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnSessionSettingsUpdated,FName,const FOnlineSessionSettings &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a session's settings have changed

@param SessionName The name of the session that had its settings changed
@param SessionSettings The updated session settings
```

<a id="sym-550494"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 674 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnSessionParticipantSettingsUpdated,FName,const FUniqueNetId &,const FOnlineSessionSettings &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a session's member settings have changed

@param SessionName The name of the session that had a member's settings changed
@param TargetUniqueNetId The UniqueNetId of the member whose settings changed
@param SessionSettings The updated member settings
```

<a id="sym-550495"></a>

## IOnlineSession::FindFriendSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 684 · prototype

```
bool IOnlineSession::FindFriendSession(int32 LocalUserNum,const FUniqueNetId & Friend)
```

Явное объявление · строки 684–684

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550496"></a>

## IOnlineSession::FindFriendSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 694 · prototype

```
bool IOnlineSession::FindFriendSession(const FUniqueNetId & LocalUserId,const FUniqueNetId & Friend)
```

Явное объявление · строки 694–694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550497"></a>

## IOnlineSession::FindFriendSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 704 · prototype

```
bool IOnlineSession::FindFriendSession(const FUniqueNetId & LocalUserId,const TArray<FUniqueNetIdRef> & FriendList)
```

Явное объявление · строки 704–704

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550498"></a>

## IOnlineSession::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 714 · prototype

```
IOnlineSession::DEFINE_ONLINE_PLAYER_DELEGATE_TWO_PARAM(MAX_LOCAL_PLAYERS,OnFindFriendSessionComplete,bool,const TArray<FOnlineSessionSearchResult> &)
```

[Одноимённые определения макроса](macros.md#macro-442)

Комментарий исходника

```
Delegate fired once the find friend task has completed
Session has not been joined at this point, and still requires a call to JoinSession()

@param LocalUserNum the controller number of the accepting user
@param bWasSuccessful the session was found and is joinable, false otherwise
@param FriendSearchResult the search/settings for the session we're attempting to join
```

<a id="sym-550499"></a>

## IOnlineSession::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 725 · prototype

```
bool IOnlineSession::SendSessionInviteToFriend(int32 LocalUserNum,FName SessionName,const FUniqueNetId & Friend)
```

Явное объявление · строки 725–725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550500"></a>

## IOnlineSession::SendSessionInviteToFriend

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 736 · prototype

```
bool IOnlineSession::SendSessionInviteToFriend(const FUniqueNetId & LocalUserId,FName SessionName,const FUniqueNetId & Friend)
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550501"></a>

## IOnlineSession::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 747 · prototype

```
bool IOnlineSession::SendSessionInviteToFriends(int32 LocalUserNum,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550502"></a>

## IOnlineSession::SendSessionInviteToFriends

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 758 · prototype

```
bool IOnlineSession::SendSessionInviteToFriends(const FUniqueNetId & LocalUserId,FName SessionName,const TArray<FUniqueNetIdRef> & Friends)
```

Явное объявление · строки 758–758

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550503"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 770 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnSessionUserInviteAccepted,const bool,const int32,FUniqueNetIdPtr,const FOnlineSessionSearchResult &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Called when a user accepts a session invitation. Allows the game code a chance
to clean up any existing state before accepting the invite. The invite must be
accepted by calling JoinSession() after clean up has completed

@param bWasSuccessful true if the async action completed without error, false if there was an error
@param ControllerId the controller number of the accepting user
@param UserId the user being invited
@param InviteResult the search/settings for the session we're joining via invite
```

<a id="sym-550504"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 781 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnSessionInviteReceived,const FUniqueNetId &,const FUniqueNetId &,const FString &,const FOnlineSessionSearchResult &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Called when a user receives a session invitation. Allows the game code to decide
on accepting the invite. The invite can be accepted by calling JoinSession()

@param UserId the user being invited
@param FromId the user that sent the invite
@param AppId the id of the client/app user was in when sending hte game invite
@param InviteResult the search/settings for the session we're joining via invite
```

<a id="sym-550505"></a>

## IOnlineSession::GetResolvedConnectString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 793 · prototype

```
bool IOnlineSession::GetResolvedConnectString(FName SessionName,FString & ConnectInfo,FName PortType=NAME_GamePort)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550506"></a>

## IOnlineSession::GetResolvedConnectString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 804 · prototype

```
bool IOnlineSession::GetResolvedConnectString(const class FOnlineSessionSearchResult & SearchResult,FName PortType,FString & ConnectInfo)
```

Явное объявление · строки 804–804

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550507"></a>

## IOnlineSession::GetSessionSettings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 813 · prototype

```
FOnlineSessionSettings * IOnlineSession::GetSessionSettings(FName SessionName)
```

Явное объявление · строки 813–813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550508"></a>

## IOnlineSession::GetVoiceChatRoomName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 823 · prototype

```
FString IOnlineSession::GetVoiceChatRoomName(int32 LocalUserNum,const FName & SessionName)
```

[Разбор связанной реализации](symbols-0550.md#sym-549425)

Комментарий исходника

```
Returns the name for the Voice Chat room, if any were created by setting bUseLobbiesVoiceChatIfAvailable to true during session creation

@param LocalUserNum the user asking for the room name
@param SessionName the name of the related session

@return the name for the corresponding Voice Chat room, or an empty FString if there is none
```

<a id="sym-550509"></a>

## IOnlineSession::RegisterPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 834 · prototype

```
bool IOnlineSession::RegisterPlayer(FName SessionName,const FUniqueNetId & PlayerId,bool bWasInvited)
```

Явное объявление · строки 834–834

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550510"></a>

## IOnlineSession::RegisterPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 845 · prototype

```
bool IOnlineSession::RegisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players,bool bWasInvited=false)
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550511"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 854 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnRegisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when the session registration process has completed

@param SessionName the name of the session the player joined or not
@param PlayerId the player that was registered in the online service
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550512"></a>

## IOnlineSession::UnregisterPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 864 · prototype

```
bool IOnlineSession::UnregisterPlayer(FName SessionName,const FUniqueNetId & PlayerId)
```

Явное объявление · строки 864–864

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550513"></a>

## IOnlineSession::UnregisterPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 874 · prototype

```
bool IOnlineSession::UnregisterPlayers(FName SessionName,const TArray<FUniqueNetIdRef> & Players)
```

Явное объявление · строки 874–874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550514"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 883 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnUnregisterPlayersComplete,FName,const TArray<FUniqueNetIdRef> &,bool)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when the un-registration process has completed

@param SessionName the name of the session the player left
@param PlayerId the player that was unregistered from the online service
@param bWasSuccessful true if the async action completed without error, false if there was an error
```

<a id="sym-550515"></a>

## IOnlineSession::RegisterLocalPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 892 · prototype

```
void IOnlineSession::RegisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnRegisterLocalPlayerCompleteDelegate & Delegate)
```

Явное объявление · строки 892–892

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550516"></a>

## IOnlineSession::UnregisterLocalPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 901 · prototype

```
void IOnlineSession::UnregisterLocalPlayer(const FUniqueNetId & PlayerId,FName SessionName,const FOnUnregisterLocalPlayerCompleteDelegate & Delegate)
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550517"></a>

## IOnlineSession::RemovePlayerFromSession

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 910 · prototype

```
void IOnlineSession::RemovePlayerFromSession(int32 LocalUserNum,FName SessionName,const FUniqueNetId & TargetPlayerId)
```

[Разбор связанной реализации](symbols-0550.md#sym-549426)

Комментарий исходника

```
Removes a player from the session.

@param LocalUserNum the user that is starting the removal
@param SessionName the session in which to unregister the player
@param TargetPlayerId the player to remove
```

<a id="sym-550518"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 918 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnSessionFailure,const FUniqueNetId &,ESessionFailure::Type)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when an unexpected error occurs that impacts session connectivity or use

@param PlayerId The player impacted by the failure (may be empty if unknown, or if all players are affected)
@param FailureType What kind of failure occured
```

<a id="sym-550519"></a>

## IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 920 · prototype

```
IOnlineSession::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnDestroySessionRequested,int32,FName)
```

[Одноимённые определения макроса](macros.md#macro-437)

<a id="sym-550520"></a>

## IOnlineSession::GetNumSessions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 925 · prototype

```
int32 IOnlineSession::GetNumSessions()
```

Явное объявление · строки 925–925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550521"></a>

## IOnlineSession::DumpSessionState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSessionInterface.h, строка 930 · prototype

```
void IOnlineSession::DumpSessionState()
```

Явное объявление · строки 930–930

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550522"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadSharedFileComplete,bool,const FSharedContentHandle &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadSharedFileComplete,bool,const FSharedContentHandle &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550523"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 28 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnWriteSharedFileComplete,bool,const FUniqueNetId &,const FString &,const TSharedRef<FSharedContentHandle> &)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteSharedFileComplete,bool,const FUniqueNetId &,const FString &,const TSharedRef<FSharedContentHandle> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550524"></a>

## IOnlineSharedCloud::IOnlineSharedCloud

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 38 · function

```
IOnlineSharedCloud::IOnlineSharedCloud()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-550525"></a>

## IOnlineSharedCloud::~IOnlineSharedCloud

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 41 · prototype

```
IOnlineSharedCloud::~IOnlineSharedCloud()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550526"></a>

## IOnlineSharedCloud::GetSharedFileContents

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 51 · prototype

```
bool IOnlineSharedCloud::GetSharedFileContents(const FSharedContentHandle & SharedHandle,TArray<uint8> & FileContents)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550527"></a>

## IOnlineSharedCloud::ClearSharedFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 58 · prototype

```
bool IOnlineSharedCloud::ClearSharedFiles()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550528"></a>

## IOnlineSharedCloud::ClearSharedFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 67 · prototype

```
bool IOnlineSharedCloud::ClearSharedFile(const FSharedContentHandle & SharedHandle)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550529"></a>

## IOnlineSharedCloud::ReadSharedFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 76 · prototype

```
bool IOnlineSharedCloud::ReadSharedFile(const FSharedContentHandle & SharedHandle)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550530"></a>

## IOnlineSharedCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 84 · prototype

```
IOnlineSharedCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnReadSharedFileComplete,bool,const FSharedContentHandle &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a shared file read from the network platform's storage is complete

@param bWasSuccessful whether the content read was successful or not
@param SharedHandle the handle of the read content
```

<a id="sym-550531"></a>

## IOnlineSharedCloud::WriteSharedFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 95 · prototype

```
bool IOnlineSharedCloud::WriteSharedFile(const FUniqueNetId & UserId,const FString & Filename,TArray<uint8> & Contents)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550532"></a>

## IOnlineSharedCloud::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 105 · prototype

```
IOnlineSharedCloud::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnWriteSharedFileComplete,bool,const FUniqueNetId &,const FString &,const TSharedRef<FSharedContentHandle> &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate fired when a shared file write to the network platform's storage is complete

@param bWasSuccessful whether the file Write was successful or not
@param UserId User owning the storage
@param Filename the name of the file this was for
@param SharedHandle the handle to the shared file, may be platform dependent
```

<a id="sym-550533"></a>

## IOnlineSharedCloud::GetDummySharedHandlesForTest

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharedCloudInterface.h, строка 108 · prototype

```
void IOnlineSharedCloud::GetDummySharedHandlesForTest(TArray<TSharedRef<FSharedContentHandle>> & OutHandles)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550534"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineSharing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550535"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 26 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnSharePostComplete,int32,bool)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSharePostComplete,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550536"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 36 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadNewsFeedComplete,int32,bool)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadNewsFeedComplete,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550537"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRequestNewReadPermissionsComplete,int32,bool)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestNewReadPermissionsComplete,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550538"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 56 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRequestNewPublishPermissionsComplete,int32,bool)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestNewPublishPermissionsComplete,int32,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550539"></a>

## FOnlineStatusUpdate::FOnlineStatusUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 83 · function

```
FOnlineStatusUpdate::FOnlineStatusUpdate()
```

AST · строки 83–87

```
84 Инициализирует — : Type(TEXT("Default")) , Image(NULL) , PostPrivacy(EOnlineStatusUpdatePrivacy::OnlyMe)
87 Пустое тело функции.
```

<a id="sym-550540"></a>

## FSharingPermission::FSharingPermission

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 105 · function

```
FSharingPermission::FSharingPermission()
```

AST · строки 105–109

```
106 Инициализирует — : Type(EOnlineSharingCategory::None) , Status(EOnlineSharingPermissionState::Unknown)
108 Пустое тело функции.
```

<a id="sym-550541"></a>

## FSharingPermission::FSharingPermission

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 111 · function

```
FSharingPermission::FSharingPermission(const FString & InName,EOnlineSharingCategory InType)
```

AST · строки 111–116

```
112 Инициализирует — : Name(InName) , Type(InType) , Status(EOnlineSharingPermissionState::Unknown)
115 Пустое тело функции.
```

<a id="sym-550542"></a>

## FSharingPermission::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 118 · function

```
bool FSharingPermission::operator ==(const FSharingPermission & Other) const
```

AST · строки 118–121

```
120 Возвращает (Status == Other.Status) && (Type == Other.Type) && (Name == Other.Name)
```

<a id="sym-550543"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 131 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnRequestCurrentPermissionsComplete,int32,bool,const TArray<FSharingPermission> &)
```

Явное объявление · строки 131–131

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestCurrentPermissionsComplete,int32,bool,const TArray<FSharingPermission> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550544"></a>

## IOnlineSharing::~IOnlineSharing

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 139 · prototype

```
IOnlineSharing::~IOnlineSharing()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550545"></a>

## IOnlineSharing::RequestCurrentPermissions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 150 · prototype

```
void IOnlineSharing::RequestCurrentPermissions(int32 LocalUserNum,FOnRequestCurrentPermissionsComplete & CompletionDelegate)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550546"></a>

## IOnlineSharing::GetCurrentPermissions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 155 · prototype

```
void IOnlineSharing::GetCurrentPermissions(int32 LocalUserNum,TArray<FSharingPermission> & OutPermissions)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550547"></a>

## IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 163 · prototype

```
IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnRequestNewReadPermissionsComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Called when we have successfully/failed to read a news feed from the server

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true if server was contacted and the feed was read
```

<a id="sym-550548"></a>

## IOnlineSharing::RequestNewReadPermissions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 172 · prototype

```
bool IOnlineSharing::RequestNewReadPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550549"></a>

## IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 180 · prototype

```
IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnRequestNewPublishPermissionsComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Called when we have successfully/failed to read a news feed from the server

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true if server was contacted and the feed was read
```

<a id="sym-550550"></a>

## IOnlineSharing::RequestNewPublishPermissions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 189 · prototype

```
bool IOnlineSharing::RequestNewPublishPermissions(int32 LocalUserNum,EOnlineSharingCategory NewPermissions,EOnlineStatusUpdatePrivacy Privacy)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550551"></a>

## IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 203 · prototype

```
IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnReadNewsFeedComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Called when we have successfully/failed to read a news feed from the server

@param LocalUserNum the controller number of the associated user
@param bWasSuccessful true if server was contacted and the feed was read
```

<a id="sym-550552"></a>

## IOnlineSharing::ReadNewsFeed

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 213 · prototype

```
bool IOnlineSharing::ReadNewsFeed(int32 LocalUserNum,int32 NumPostsToRead=50)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550553"></a>

## IOnlineSharing::GetCachedNewsFeed

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 225 · prototype

```
EOnlineCachedResult::Type IOnlineSharing::GetCachedNewsFeed(int32 LocalUserNum,int32 NewsFeedIdx,FOnlineStatusUpdate & OutNewsFeed)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550554"></a>

## IOnlineSharing::GetCachedNewsFeeds

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 236 · prototype

```
EOnlineCachedResult::Type IOnlineSharing::GetCachedNewsFeeds(int32 LocalUserNum,TArray<FOnlineStatusUpdate> & OutNewsFeeds)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550555"></a>

## IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 250 · prototype

```
IOnlineSharing::DEFINE_ONLINE_PLAYER_DELEGATE_ONE_PARAM(MAX_LOCAL_PLAYERS,OnSharePostComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-440)

Комментарий исходника

```
Called when we have successfully/failed to post a status update to the server

@param LocalUserNum		- The controller number of the associated user
@param bWasSuccessful	- True if a post was successfully added to the server
```

<a id="sym-550556"></a>

## IOnlineSharing::ShareStatusUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineSharingInterface.h, строка 261 · prototype

```
bool IOnlineSharing::ShareStatusUpdate(int32 LocalUserNum,const FOnlineStatusUpdate & StatusUpdate)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineStats,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550558"></a>

## FOnlineStatUpdate::FOnlineStatUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 38 · function

```
FOnlineStatUpdate::FOnlineStatUpdate()
```

AST · строки 38–42

```
39 Инициализирует — : NewValue(0) , ModificationType(EOnlineStatModificationType::Unknown)
41 Пустое тело функции.
```

<a id="sym-550559"></a>

## FOnlineStatUpdate::FOnlineStatUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 45 · function

```
FOnlineStatUpdate::FOnlineStatUpdate(const FOnlineStatValue & InNewValue,const EOnlineStatModificationType InModificationType)
```

AST · строки 45–49

```
46 Инициализирует — : NewValue(InNewValue) , ModificationType(InModificationType)
48 Пустое тело функции.
```

<a id="sym-550560"></a>

## FOnlineStatUpdate::FOnlineStatUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 51 · function

```
FOnlineStatUpdate::FOnlineStatUpdate(FOnlineStatValue && InNewValue,const EOnlineStatModificationType InModificationType)
```

AST · строки 51–55

```
52 Инициализирует — : NewValue(MoveTemp(InNewValue)) , ModificationType(InModificationType)
54 Пустое тело функции.
```

<a id="sym-550561"></a>

## FOnlineStatUpdate::FOnlineStatUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 58 · prototype

```
FOnlineStatUpdate::FOnlineStatUpdate(FOnlineStatUpdate && Other)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550562"></a>

## FOnlineStatUpdate::FOnlineStatUpdate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 59 · prototype

```
FOnlineStatUpdate::FOnlineStatUpdate(const FOnlineStatUpdate & Other)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550563"></a>

## FOnlineStatUpdate::operator =

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 60 · prototype

```
FOnlineStatUpdate & FOnlineStatUpdate::operator =(FOnlineStatUpdate && Other)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-550564"></a>

## FOnlineStatUpdate::operator =

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 61 · prototype

```
FOnlineStatUpdate & FOnlineStatUpdate::operator =(const FOnlineStatUpdate & Other)
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-550565"></a>

## FOnlineStatUpdate::Set

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 64 · function

```
void FOnlineStatUpdate::Set(const FOnlineStatValue & InNewValue,const EOnlineStatModificationType InModificationType)
```

AST · строки 64–68

```
66 Записывает в NewValue значение InNewValue
67 Записывает в ModificationType значение InModificationType
```

<a id="sym-550566"></a>

## FOnlineStatUpdate::Set

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 70 · function

```
void FOnlineStatUpdate::Set(FOnlineStatValue && InNewValue,const EOnlineStatModificationType InModificationType)
```

AST · строки 70–74

```
72 Записывает в NewValue значение MoveTemp(InNewValue)
73 Записывает в ModificationType значение InModificationType
```

<a id="sym-550567"></a>

## FOnlineStatUpdate::GetValue

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 77 · function

```
const FOnlineStatValue & FOnlineStatUpdate::GetValue() const
```

Границы Ctags · строки 77–80

```
79 Возвращает NewValue
```

<a id="sym-550568"></a>

## FOnlineStatUpdate::GetModificationType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 83 · function

```
EOnlineStatModificationType FOnlineStatUpdate::GetModificationType() const
```

AST · строки 83–86

```
85 Возвращает ModificationType
```

<a id="sym-550569"></a>

## FOnlineStatUpdate::GetType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 89 · function

```
EOnlineKeyValuePairDataType::Type FOnlineStatUpdate::GetType() const
```

Возвращает результат NewValue.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает NewValue.GetType()
```

<a id="sym-550570"></a>

## FOnlineStatUpdate::ToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 95 · function

```
FString FOnlineStatUpdate::ToString() const
```

Возвращает результат NewValue.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает NewValue.ToString()
```

<a id="sym-550571"></a>

## FOnlineStatUpdate::IsNumeric

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 101 · function

```
bool FOnlineStatUpdate::IsNumeric() const
```

Возвращает результат NewValue.IsNumeric без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает NewValue.IsNumeric()
```

<a id="sym-550572"></a>

## FOnlineStatUpdate::SwitchOnNumeric

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 108 · function

```
T FOnlineStatUpdate::SwitchOnNumeric(const T & Left,const T & Right,EOnlineStatModificationType ModType) const
```

AST · строки 108–124

```
110 Выбор ветви — switch (ModificationType)
112   Ветка EOnlineStatModificationType::Sum
113     Возвращает Left + Right
114   Ветка EOnlineStatModificationType::Set
115     Возвращает Right
116   Ветка EOnlineStatModificationType::Largest
117     Возвращает (Left > Right) ? Left : Right
118   Ветка EOnlineStatModificationType::Smallest
119     Возвращает (Left > Right) ? Right : Left
120   Ветка EOnlineStatModificationType::Unknown
121   Ветка default
122     Возвращает Right
```

<a id="sym-550573"></a>

## FOnlineStatUpdate::GetResult

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 128 · function

```
FOnlineStatValue FOnlineStatUpdate::GetResult(const FOnlineStatValue & Other) const
```

AST · строки 128–203

```
130 Если (Other.GetType() != NewValue.GetType())
133   Возвращает NewValue
136 Выбор ветви — switch(Other.GetType())
138   Ветка EOnlineKeyValuePairDataType::Int32
140     Объявляет — int32 Old, New;
141     Вызывает Other.GetValue(Old)
142     Вызывает NewValue.GetValue(New)
144     Объявляет — FVariantData ReturnData;
145     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old, New, ModificationType))
146     Возвращает ReturnData
148   Ветка EOnlineKeyValuePairDataType::Int64
150     Объявляет — int64 Old, New;
151     Вызывает Other.GetValue(Old)
152     Вызывает NewValue.GetValue(New)
154     Объявляет — FVariantData ReturnData;
155     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old,New, ModificationType))
156     Возвращает ReturnData
158   Ветка EOnlineKeyValuePairDataType::UInt32
160     Объявляет — uint32 Old, New;
161     Вызывает Other.GetValue(Old)
162     Вызывает NewValue.GetValue(New)
164     Объявляет — FVariantData ReturnData;
165     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old, New, ModificationType))
166     Возвращает ReturnData
168   Ветка EOnlineKeyValuePairDataType::UInt64
170     Объявляет — uint64 Old, New;
171     Вызывает Other.GetValue(Old)
172     Вызывает NewValue.GetValue(New)
173     Объявляет — FVariantData ReturnData;
174     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old, New, ModificationType))
175     Возвращает ReturnData
177   Ветка EOnlineKeyValuePairDataType::Float
179     Объявляет — float Old, New;
180     Вызывает Other.GetValue(Old)
181     Вызывает NewValue.GetValue(New)
183     Объявляет — FVariantData ReturnData;
184     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old, New, ModificationType))
185     Возвращает ReturnData
187   Ветка EOnlineKeyValuePairDataType::Double
189     Объявляет — double Old, New;
190     Вызывает Other.GetValue(Old)
191     Вызывает NewValue.GetValue(New)
193     Объявляет — FVariantData ReturnData;
194     Вызывает ReturnData.SetValue(SwitchOnNumeric(Old, New, ModificationType))
195     Возвращает ReturnData
197   Ветка EOnlineKeyValuePairDataType::String
198   Ветка default
200     Возвращает NewValue
```

<a id="sym-550574"></a>

## FOnlineUserStatsPair::FOnlineUserStatsPair

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 214 · function

```
FOnlineUserStatsPair::FOnlineUserStatsPair(const FUniqueNetIdRef InAccount)
```

AST · строки 214–218

```
215 Инициализирует — : Account(InAccount)
217 Вызывает check(Account->IsValid())
```

<a id="sym-550575"></a>

## FOnlineUserStatsPair::FOnlineUserStatsPair

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 220 · function

```
FOnlineUserStatsPair::FOnlineUserStatsPair(const FUniqueNetIdRef InAccount,const TMap<FString,TStatType> & InStats)
```

AST · строки 220–225

```
221 Инициализирует — : Account(InAccount) , Stats(InStats)
224 Вызывает check(Account->IsValid())
```

<a id="sym-550576"></a>

## FOnlineUserStatsPair::FOnlineUserStatsPair

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 227 · function

```
FOnlineUserStatsPair::FOnlineUserStatsPair(const FUniqueNetIdRef InAccount,TMap<FString,TStatType> && InStats)
```

AST · строки 227–232

```
228 Инициализирует — : Account(InAccount) , Stats(MoveTemp(InStats))
231 Вызывает check(Account->IsValid())
```

<a id="sym-550577"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 242 · prototype

```
DECLARE_DELEGATE_OneParam(FOnlineStatsUpdateStatsComplete,const FOnlineError &)
```

Явное объявление · строки 242–242

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineStatsUpdateStatsComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550578"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 248 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineStatsQueryUserStatsComplete,const FOnlineError &,const TSharedPtr<const FOnlineStatsUserStats> &)
```

Явное объявление · строки 248–248

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineStatsQueryUserStatsComplete,const FOnlineError &,const TSharedPtr<const FOnlineStatsUserStats> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550579"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 251 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineStatsQueryUsersStatsComplete,const FOnlineError &,const TArray<TSharedRef<const FOnlineStatsUserStats>> &)
```

Явное объявление · строки 251–251

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineStatsQueryUsersStatsComplete,const FOnlineError &,const TArray<TSharedRef<const FOnlineStatsUserStats>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550580"></a>

## IOnlineStats::~IOnlineStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 261 · prototype

```
IOnlineStats::~IOnlineStats()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550581"></a>

## IOnlineStats::QueryStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 271 · prototype

```
void IOnlineStats::QueryStats(const FUniqueNetIdRef LocalUserId,const FUniqueNetIdRef StatsUser,const FOnlineStatsQueryUserStatsComplete & Delegate)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550582"></a>

## IOnlineStats::QueryStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 281 · prototype

```
void IOnlineStats::QueryStats(const FUniqueNetIdRef LocalUserId,const TArray<FUniqueNetIdRef> & StatUsers,const TArray<FString> & StatNames,const FOnlineStatsQueryUsersStatsComplete & Delegate)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550583"></a>

## IOnlineStats::GetStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 289 · prototype

```
TSharedPtr<const FOnlineStatsUserStats> IOnlineStats::GetStats(const FUniqueNetIdRef StatsUserId) const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550584"></a>

## IOnlineStats::UpdateStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 298 · prototype

```
void IOnlineStats::UpdateStats(const FUniqueNetIdRef LocalUserId,const TArray<FOnlineStatsUserUpdatedStats> & UpdatedUserStats,const FOnlineStatsUpdateStatsComplete & Delegate)
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550585"></a>

## IOnlineStats::ResetStats

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStatsInterface.h, строка 306 · prototype

```
void IOnlineStats::ResetStats(const FUniqueNetIdRef StatsUserId)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550586"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineStoreV2,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550587"></a>

## EOnlineStoreOfferDiscount::FromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 60 · function

```
EOnlineStoreOfferDiscountType EOnlineStoreOfferDiscount::FromString(const TCHAR * const String)
```

AST · строки 60–78

```
62 Если (FCString::Stricmp(String, TEXT("Percentage")) == 0)
64   Возвращает EOnlineStoreOfferDiscountType::Percentage
66 Иначе
66   Если (FCString::Stricmp(String, TEXT("DiscountAmount")) == 0)
68     Возвращает EOnlineStoreOfferDiscountType::DiscountAmount
70   Иначе
70     Если (FCString::Stricmp(String, TEXT("PayAmount")) == 0)
72       Возвращает EOnlineStoreOfferDiscountType::PayAmount
74     Иначе
76       Возвращает EOnlineStoreOfferDiscountType::NotOnSale
```

<a id="sym-550588"></a>

## FOnlineStoreOffer::FOnlineStoreOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 87 · function

```
FOnlineStoreOffer::FOnlineStoreOffer()
```

AST · строки 87–94

```
88 Инициализирует — : RegularPrice(-1) , NumericPrice(-1) , ReleaseDate(0) , ExpirationDate(FDateTime::MaxValue()) , DiscountType(EOnlineStoreOfferDiscountType::NotOnSale)
93 Пустое тело функции.
```

<a id="sym-550589"></a>

## FOnlineStoreOffer::~FOnlineStoreOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 96 · prototype

```
FOnlineStoreOffer::~FOnlineStoreOffer()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550590"></a>

## FOnlineStoreOffer::GetDisplayRegularPrice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 131 · function

```
FText FOnlineStoreOffer::GetDisplayRegularPrice() const
```

AST · строки 131–141

```
133 Если (!RegularPriceText.IsEmpty())
135   Возвращает RegularPriceText
137 Иначе
139   Возвращает FText::AsCurrencyBase(RegularPrice, CurrencyCode)
```

<a id="sym-550591"></a>

## FOnlineStoreOffer::GetDisplayPrice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 144 · function

```
FText FOnlineStoreOffer::GetDisplayPrice() const
```

AST · строки 144–154

```
146 Если (!PriceText.IsEmpty())
148   Возвращает PriceText
150 Иначе
152   Возвращает FText::AsCurrencyBase(NumericPrice, CurrencyCode)
```

<a id="sym-550592"></a>

## FOnlineStoreOffer::IsPurchaseable

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 157 · function

```
bool FOnlineStoreOffer::IsPurchaseable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–160

```
159 Возвращает true
```

<a id="sym-550593"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 195 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnQueryOnlineStoreCategoriesComplete,bool,const FString &)
```

Явное объявление · строки 195–195

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryOnlineStoreCategoriesComplete,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550594"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 200 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnQueryOnlineStoreOffersComplete,bool,const TArray<FUniqueOfferId> &,const FString &)
```

Явное объявление · строки 200–200

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryOnlineStoreOffersComplete,bool,const TArray<FUniqueOfferId> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550595"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 208 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnQueryForAvailablePurchasesComplete,bool)
```

Явное объявление · строки 208–208

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryForAvailablePurchasesComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550596"></a>

## IOnlineStoreV2::~IOnlineStoreV2

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 218 · prototype

```
IOnlineStoreV2::~IOnlineStoreV2()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550597"></a>

## IOnlineStoreV2::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 223 · prototype

```
IOnlineStoreV2::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnQueryForAvailablePurchasesComplete,bool)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate which is executed when QueryForAvailablePurchases completes
```

<a id="sym-550598"></a>

## IOnlineStoreV2::QueryCategories

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 231 · prototype

```
void IOnlineStoreV2::QueryCategories(const FUniqueNetId & UserId,const FOnQueryOnlineStoreCategoriesComplete & Delegate=FOnQueryOnlineStoreCategoriesComplete ())
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550599"></a>

## IOnlineStoreV2::GetCategories

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 238 · prototype

```
void IOnlineStoreV2::GetCategories(TArray<FOnlineStoreCategory> & OutCategories) const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550600"></a>

## IOnlineStoreV2::QueryOffersByFilter

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 247 · prototype

```
void IOnlineStoreV2::QueryOffersByFilter(const FUniqueNetId & UserId,const FOnlineStoreFilter & Filter,const FOnQueryOnlineStoreOffersComplete & Delegate=FOnQueryOnlineStoreOffersComplete ())
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550601"></a>

## IOnlineStoreV2::QueryOffersById

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 258 · prototype

```
void IOnlineStoreV2::QueryOffersById(const FUniqueNetId & UserId,const TArray<FUniqueOfferId> & OfferIds,const FOnQueryOnlineStoreOffersComplete & Delegate=FOnQueryOnlineStoreOffersComplete ())
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550602"></a>

## IOnlineStoreV2::GetOffers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 265 · prototype

```
void IOnlineStoreV2::GetOffers(TArray<FOnlineStoreOfferRef> & OutOffers) const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550603"></a>

## IOnlineStoreV2::GetOffer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 274 · prototype

```
TSharedPtr<FOnlineStoreOffer> IOnlineStoreV2::GetOffer(const FUniqueOfferId & OfferId) const
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550604"></a>

## IOnlineStoreV2::GetStoreCountry

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineStoreInterfaceV2.h, строка 279 · function

```
FString IOnlineStoreV2::GetStoreCountry() const
```

AST · строки 279–279

```
279 Возвращает ""
```

<a id="sym-550605"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnQueryServerUtcTimeComplete,bool,const FString &,const FString &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryServerUtcTimeComplete,bool,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550606"></a>

## IOnlineTime::IOnlineTime

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 25 · function

```
IOnlineTime::IOnlineTime()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-550607"></a>

## IOnlineTime::~IOnlineTime

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 28 · prototype

```
IOnlineTime::~IOnlineTime()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550608"></a>

## IOnlineTime::QueryServerUtcTime

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 35 · prototype

```
bool IOnlineTime::QueryServerUtcTime()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550609"></a>

## IOnlineTime::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 44 · prototype

```
IOnlineTime::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnQueryServerUtcTimeComplete,bool,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Called when the time request from the server is complete

@param bWasSuccessful true if server was contacted and a valid result received
@param DateTimeStr string representing UTC server time (yyyy.MM.dd-HH.mm.ss)
@param Error string representing the error condition
```

<a id="sym-550610"></a>

## IOnlineTime::GetLastServerUtcTime

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTimeInterface.h, строка 51 · prototype

```
FString IOnlineTime::GetLastServerUtcTime()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550611"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineTitleFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550612"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEnumerateFilesComplete,bool,const FString &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnumerateFilesComplete,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550613"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 38 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadFileProgress,const FString &,uint64)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadFileProgress,const FString &,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550614"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 48 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReadFileComplete,bool,const FString &)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadFileComplete,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550615"></a>

## IOnlineTitleFile::IOnlineTitleFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 63 · function

```
IOnlineTitleFile::IOnlineTitleFile()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-550616"></a>

## IOnlineTitleFile::~IOnlineTitleFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 66 · prototype

```
IOnlineTitleFile::~IOnlineTitleFile()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550617"></a>

## IOnlineTitleFile::GetFileContents

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 76 · prototype

```
bool IOnlineTitleFile::GetFileContents(const FString & FileName,TArray<uint8> & FileContents)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550618"></a>

## IOnlineTitleFile::ClearFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 83 · prototype

```
bool IOnlineTitleFile::ClearFiles()
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550619"></a>

## IOnlineTitleFile::ClearFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 92 · prototype

```
bool IOnlineTitleFile::ClearFile(const FString & FileName)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550620"></a>

## IOnlineTitleFile::DeleteCachedFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 99 · prototype

```
void IOnlineTitleFile::DeleteCachedFiles(bool bSkipEnumerated)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550621"></a>

## IOnlineTitleFile::EnumerateFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 108 · prototype

```
bool IOnlineTitleFile::EnumerateFiles(const FPagedQuery & Page=FPagedQuery ())
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550622"></a>

## IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 117 · prototype

```
IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnEnumerateFilesComplete,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the list of files has been returned from the network store

@param bWasSuccessful whether the file list was successful or not
@param Error string representing the error condition
```

<a id="sym-550623"></a>

## IOnlineTitleFile::GetFileList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 125 · prototype

```
void IOnlineTitleFile::GetFileList(TArray<FCloudFileHeader> & Files)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550624"></a>

## IOnlineTitleFile::ReadFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 134 · prototype

```
bool IOnlineTitleFile::ReadFile(const FString & FileName)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550625"></a>

## IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 143 · prototype

```
IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnReadFileComplete,bool,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when a file read from the network platform's storage is complete

@param bWasSuccessful whether the file read was successful or not
@param FileName the name of the file this was for
```

<a id="sym-550626"></a>

## IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTitleFileInterface.h, строка 151 · prototype

```
IOnlineTitleFile::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnReadFileProgress,const FString &,uint64)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when as file read from the network platform's storage progresses

@param FileName the name of the file this was for
@param NumBytes the number of bytes read so far
```

<a id="sym-550627"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineTournament,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550628"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 63 · function

```
void LexFromString(TOptional<EOnlineTournamentFormat> & Format,const TCHAR * const String)
```

AST · строки 63–89

```
65 Если (FCString::Stricmp(String, TEXT("SingleElimination")) == 0)
67   Записывает в Format значение EOnlineTournamentFormat::SingleElimination
69 Иначе
69   Если (FCString::Stricmp(String, TEXT("DoubleElimination")) == 0)
71     Записывает в Format значение EOnlineTournamentFormat::DoubleElimination
73   Иначе
73     Если (FCString::Stricmp(String, TEXT("Swiss")) == 0)
75       Записывает в Format значение EOnlineTournamentFormat::Swiss
77     Иначе
77       Если (FCString::Stricmp(String, TEXT("RoundRobin")) == 0)
79         Записывает в Format значение EOnlineTournamentFormat::RoundRobin
81       Иначе
81         Если (FCString::Stricmp(String, TEXT("Custom")) == 0)
83           Записывает в Format значение EOnlineTournamentFormat::Custom
85         Иначе
87           Записывает в Format значение TOptional<EOnlineTournamentFormat>()
```

<a id="sym-550629"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 91 · function

```
FString LexToString(const EOnlineTournamentFormat Format)
```

AST · строки 91–109

```
93 Выбор ветви — switch (Format)
95   Ветка EOnlineTournamentFormat::SingleElimination
96     Возвращает TEXT("SingleElimination")
97   Ветка EOnlineTournamentFormat::DoubleElimination
98     Возвращает TEXT("DoubleElimination")
99   Ветка EOnlineTournamentFormat::Swiss
100     Возвращает TEXT("Swiss")
101   Ветка EOnlineTournamentFormat::RoundRobin
102     Возвращает TEXT("RoundRobin")
103   Ветка EOnlineTournamentFormat::Custom
104     Возвращает TEXT("Custom")
107 Вызывает checkNoEntry()
108 Возвращает FString()
```

<a id="sym-550630"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 130 · function

```
void LexFromString(TOptional<EOnlineTournamentState> & State,const TCHAR * const String)
```

AST · строки 130–160

```
132 Если (FCString::Stricmp(String, TEXT("Created")) == 0)
134   Записывает в State значение EOnlineTournamentState::Created
136 Иначе
136   Если (FCString::Stricmp(String, TEXT("OpenRegistration")) == 0)
138     Записывает в State значение EOnlineTournamentState::OpenRegistration
140   Иначе
140     Если (FCString::Stricmp(String, TEXT("ClosedRegistration")) == 0)
142       Записывает в State значение EOnlineTournamentState::ClosedRegistration
144     Иначе
144       Если (FCString::Stricmp(String, TEXT("InProgress")) == 0)
146         Записывает в State значение EOnlineTournamentState::InProgress
148       Иначе
148         Если (FCString::Stricmp(String, TEXT("Finished")) == 0)
150           Записывает в State значение EOnlineTournamentState::Finished
152         Иначе
152           Если (FCString::Stricmp(String, TEXT("Cancelled")) == 0)
154             Записывает в State значение EOnlineTournamentState::Cancelled
156           Иначе
158             Записывает в State значение TOptional<EOnlineTournamentState>()
```

<a id="sym-550631"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 162 · function

```
FString LexToString(const EOnlineTournamentState State)
```

AST · строки 162–182

```
164 Выбор ветви — switch (State)
166   Ветка EOnlineTournamentState::Created
167     Возвращает TEXT("Created")
168   Ветка EOnlineTournamentState::OpenRegistration
169     Возвращает TEXT("OpenRegistration")
170   Ветка EOnlineTournamentState::ClosedRegistration
171     Возвращает TEXT("ClosedRegistration")
172   Ветка EOnlineTournamentState::InProgress
173     Возвращает TEXT("InProgress")
174   Ветка EOnlineTournamentState::Finished
175     Возвращает TEXT("Finished")
176   Ветка EOnlineTournamentState::Cancelled
177     Возвращает TEXT("Cancelled")
180 Вызывает checkNoEntry()
181 Возвращает FString()
```

<a id="sym-550632"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 195 · function

```
void LexFromString(TOptional<EOnlineTournamentParticipantType> & State,const TCHAR * const String)
```

AST · строки 195–209

```
197 Если (FCString::Stricmp(String, TEXT("Individual")) == 0)
199   Записывает в State значение EOnlineTournamentParticipantType::Individual
201 Иначе
201   Если (FCString::Stricmp(String, TEXT("Team")) == 0)
203     Записывает в State значение EOnlineTournamentParticipantType::Team
205   Иначе
207     Записывает в State значение TOptional<EOnlineTournamentParticipantType>()
```

<a id="sym-550633"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 211 · function

```
FString LexToString(const EOnlineTournamentParticipantType ParticipantType)
```

AST · строки 211–223

```
213 Выбор ветви — switch (ParticipantType)
215   Ветка EOnlineTournamentParticipantType::Individual
216     Возвращает TEXT("Individual")
217   Ветка EOnlineTournamentParticipantType::Team
218     Возвращает TEXT("Team")
221 Вызывает checkNoEntry()
222 Возвращает FString()
```

<a id="sym-550634"></a>

## FOnlineTournamentScore::~FOnlineTournamentScore

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 263 · prototype

```
FOnlineTournamentScore::~FOnlineTournamentScore()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550635"></a>

## FOnlineTournamentScore::FOnlineTournamentScore

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 265 · function

```
FOnlineTournamentScore::FOnlineTournamentScore(const FOnlineTournamentParticipantIdRef & InParticipantId,const EOnlineTournamentParticipantType InParticipantType,const FVariantData & InScore)
```

AST · строки 265–270

```
266 Инициализирует — : ParticipantId(InParticipantId) , ParticipantType(InParticipantType) , Score(InScore)
269 Пустое тело функции.
```

<a id="sym-550636"></a>

## FOnlineTournamentMatchResults::FOnlineTournamentScreenshotData::FOnlineTournamentScreenshotData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 287 · function

```
FOnlineTournamentMatchResults::FOnlineTournamentScreenshotData::FOnlineTournamentScreenshotData(const FString & InScreenshotFormat,const TArray<uint8> & InScreenshotData)
```

AST · строки 287–291

```
288 Инициализирует — : ScreenshotFormat(InScreenshotFormat) , ScreenshotData(InScreenshotData)
290 Пустое тело функции.
```

<a id="sym-550637"></a>

## FOnlineTournamentMatchResults::FOnlineTournamentScreenshotData::FOnlineTournamentScreenshotData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 293 · function

```
FOnlineTournamentMatchResults::FOnlineTournamentScreenshotData::FOnlineTournamentScreenshotData(FString && InScreenshotFormat,TArray<uint8> && InScreenshotData)
```

AST · строки 293–297

```
294 Инициализирует — : ScreenshotFormat(MoveTemp(InScreenshotFormat)) , ScreenshotData(MoveTemp(InScreenshotData))
296 Пустое тело функции.
```

<a id="sym-550638"></a>

## IOnlineTournamentTeamDetails::~IOnlineTournamentTeamDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 320 · prototype

```
IOnlineTournamentTeamDetails::~IOnlineTournamentTeamDetails()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550639"></a>

## IOnlineTournamentTeamDetails::GetTeamId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 323 · prototype

```
FOnlineTournamentTeamIdRef IOnlineTournamentTeamDetails::GetTeamId() const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550640"></a>

## IOnlineTournamentTeamDetails::GetPlayerIds

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 325 · prototype

```
TOptional<TArray<FUniqueNetIdRef>> IOnlineTournamentTeamDetails::GetPlayerIds() const
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550641"></a>

## IOnlineTournamentTeamDetails::GetDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 327 · prototype

```
FString IOnlineTournamentTeamDetails::GetDisplayName() const
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550642"></a>

## IOnlineTournamentTeamDetails::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 329 · prototype

```
TOptional<FVariantData> IOnlineTournamentTeamDetails::GetAttribute(const FName AttributeName) const
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550643"></a>

## FOnlineTournamentParticipantQueryFilter::FOnlineTournamentParticipantQueryFilter

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 337 · function

```
FOnlineTournamentParticipantQueryFilter::FOnlineTournamentParticipantQueryFilter(const EOnlineTournamentParticipantType InParticipantType)
```

AST · строки 337–340

```
338 Инициализирует — : ParticipantType(InParticipantType)
339 Пустое тело функции.
```

<a id="sym-550644"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 359 · function

```
void LexFromString(TOptional<EOnlineTournamentParticipantState> & State,const TCHAR * const String)
```

AST · строки 359–381

```
361 Если (FCString::Stricmp(String, TEXT("Registered")) == 0)
363   Записывает в State значение EOnlineTournamentParticipantState::Registered
365 Иначе
365   Если (FCString::Stricmp(String, TEXT("CheckedIn")) == 0)
367     Записывает в State значение EOnlineTournamentParticipantState::CheckedIn
369   Иначе
369     Если (FCString::Stricmp(String, TEXT("Present")) == 0)
371       Записывает в State значение EOnlineTournamentParticipantState::Present
373     Иначе
373       Если (FCString::Stricmp(String, TEXT("Absent")) == 0)
375         Записывает в State значение EOnlineTournamentParticipantState::Absent
377       Иначе
379         Записывает в State значение TOptional<EOnlineTournamentParticipantState>()
```

<a id="sym-550645"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 383 · function

```
FString LexToString(const EOnlineTournamentParticipantState ParticipantType)
```

AST · строки 383–399

```
385 Выбор ветви — switch (ParticipantType)
387   Ветка EOnlineTournamentParticipantState::Registered
388     Возвращает TEXT("Registered")
389   Ветка EOnlineTournamentParticipantState::CheckedIn
390     Возвращает TEXT("CheckedIn")
391   Ветка EOnlineTournamentParticipantState::Present
392     Возвращает TEXT("Present")
393   Ветка EOnlineTournamentParticipantState::Absent
394     Возвращает TEXT("Absent")
397 Вызывает checkNoEntry()
398 Возвращает FString()
```

<a id="sym-550646"></a>

## IOnlineTournamentParticipantDetails::~IOnlineTournamentParticipantDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 407 · prototype

```
IOnlineTournamentParticipantDetails::~IOnlineTournamentParticipantDetails()
```

Явное объявление · строки 407–407

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550647"></a>

## IOnlineTournamentParticipantDetails::GetTournamentId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 410 · prototype

```
FOnlineTournamentIdRef IOnlineTournamentParticipantDetails::GetTournamentId() const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550648"></a>

## IOnlineTournamentParticipantDetails::GetPlayerId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 412 · prototype

```
FUniqueNetIdPtr IOnlineTournamentParticipantDetails::GetPlayerId() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550649"></a>

## IOnlineTournamentParticipantDetails::GetTeamId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 414 · prototype

```
FOnlineTournamentTeamIdPtr IOnlineTournamentParticipantDetails::GetTeamId() const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550650"></a>

## IOnlineTournamentParticipantDetails::GetDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 416 · prototype

```
const FString & IOnlineTournamentParticipantDetails::GetDisplayName() const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550651"></a>

## IOnlineTournamentParticipantDetails::GetState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 418 · prototype

```
EOnlineTournamentParticipantState IOnlineTournamentParticipantDetails::GetState() const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550652"></a>

## IOnlineTournamentParticipantDetails::GetPosition

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 420 · prototype

```
TOptional<int32> IOnlineTournamentParticipantDetails::GetPosition() const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550653"></a>

## IOnlineTournamentParticipantDetails::GetScore

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 422 · prototype

```
TOptional<FVariantData> IOnlineTournamentParticipantDetails::GetScore() const
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550654"></a>

## IOnlineTournamentParticipantDetails::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 424 · prototype

```
TOptional<FVariantData> IOnlineTournamentParticipantDetails::GetAttribute(const FName AttributeName) const
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550655"></a>

## LexFromString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 437 · function

```
void LexFromString(TOptional<EOnlineTournamentMatchState> & State,const TCHAR * const String)
```

AST · строки 437–455

```
439 Если (FCString::Stricmp(String, TEXT("Created")) == 0)
441   Записывает в State значение EOnlineTournamentMatchState::Created
443 Иначе
443   Если (FCString::Stricmp(String, TEXT("InProgress")) == 0)
445     Записывает в State значение EOnlineTournamentMatchState::InProgress
447   Иначе
447     Если (FCString::Stricmp(String, TEXT("Finished")) == 0)
449       Записывает в State значение EOnlineTournamentMatchState::Finished
451     Иначе
453       Записывает в State значение TOptional<EOnlineTournamentMatchState>()
```

<a id="sym-550656"></a>

## LexToString

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 457 · function

```
FString LexToString(const EOnlineTournamentMatchState ParticipantType)
```

AST · строки 457–471

```
459 Выбор ветви — switch (ParticipantType)
461   Ветка EOnlineTournamentMatchState::Created
462     Возвращает TEXT("Created")
463   Ветка EOnlineTournamentMatchState::InProgress
464     Возвращает TEXT("InProgress")
465   Ветка EOnlineTournamentMatchState::Finished
466     Возвращает TEXT("Finished")
469 Вызывает checkNoEntry()
470 Возвращает FString()
```

<a id="sym-550657"></a>

## IOnlineTournamentMatchDetails::~IOnlineTournamentMatchDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 479 · prototype

```
IOnlineTournamentMatchDetails::~IOnlineTournamentMatchDetails()
```

Явное объявление · строки 479–479

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550658"></a>

## IOnlineTournamentMatchDetails::GetMatchId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 482 · prototype

```
FOnlineTournamentMatchIdRef IOnlineTournamentMatchDetails::GetMatchId() const
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550659"></a>

## IOnlineTournamentMatchDetails::GetParticipantType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 484 · prototype

```
EOnlineTournamentParticipantType IOnlineTournamentMatchDetails::GetParticipantType() const
```

Явное объявление · строки 484–484

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550660"></a>

## IOnlineTournamentMatchDetails::GetMatchState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 486 · prototype

```
EOnlineTournamentMatchState IOnlineTournamentMatchDetails::GetMatchState() const
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550661"></a>

## IOnlineTournamentMatchDetails::GetBracket

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 488 · prototype

```
TOptional<FString> IOnlineTournamentMatchDetails::GetBracket() const
```

Явное объявление · строки 488–488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550662"></a>

## IOnlineTournamentMatchDetails::GetRound

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 490 · prototype

```
TOptional<int32> IOnlineTournamentMatchDetails::GetRound() const
```

Явное объявление · строки 490–490

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550663"></a>

## IOnlineTournamentMatchDetails::GetStartDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 492 · prototype

```
TOptional<FDateTime> IOnlineTournamentMatchDetails::GetStartDateUTC() const
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550664"></a>

## IOnlineTournamentMatchDetails::GetParticipants

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 494 · prototype

```
TArray<TSharedRef<const IOnlineTournamentParticipantDetails>> IOnlineTournamentMatchDetails::GetParticipants() const
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550665"></a>

## IOnlineTournamentMatchDetails::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 496 · prototype

```
TOptional<FVariantData> IOnlineTournamentMatchDetails::GetAttribute(const FName AttributeName) const
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550666"></a>

## IOnlineTournamentDetails::~IOnlineTournamentDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 505 · prototype

```
IOnlineTournamentDetails::~IOnlineTournamentDetails()
```

Явное объявление · строки 505–505

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550667"></a>

## IOnlineTournamentDetails::GetTournamentId

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 508 · prototype

```
FOnlineTournamentIdRef IOnlineTournamentDetails::GetTournamentId() const
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550668"></a>

## IOnlineTournamentDetails::GetTitle

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 510 · prototype

```
const FString & IOnlineTournamentDetails::GetTitle() const
```

Явное объявление · строки 510–510

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550669"></a>

## IOnlineTournamentDetails::GetDescription

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 512 · prototype

```
const FString & IOnlineTournamentDetails::GetDescription() const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550670"></a>

## IOnlineTournamentDetails::GetState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 514 · prototype

```
EOnlineTournamentState IOnlineTournamentDetails::GetState() const
```

Явное объявление · строки 514–514

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550671"></a>

## IOnlineTournamentDetails::GetFormat

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 516 · prototype

```
EOnlineTournamentFormat IOnlineTournamentDetails::GetFormat() const
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550672"></a>

## IOnlineTournamentDetails::GetParticipantType

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 518 · prototype

```
EOnlineTournamentParticipantType IOnlineTournamentDetails::GetParticipantType() const
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550673"></a>

## IOnlineTournamentDetails::GetParticipants

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 520 · prototype

```
const TArray<TSharedRef<const IOnlineTournamentParticipantDetails>> & IOnlineTournamentDetails::GetParticipants() const
```

Явное объявление · строки 520–520

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550674"></a>

## IOnlineTournamentDetails::GetRegistrationStartDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 522 · prototype

```
TOptional<FDateTime> IOnlineTournamentDetails::GetRegistrationStartDateUTC() const
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550675"></a>

## IOnlineTournamentDetails::GetRegistrationEndDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 524 · prototype

```
TOptional<FDateTime> IOnlineTournamentDetails::GetRegistrationEndDateUTC() const
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550676"></a>

## IOnlineTournamentDetails::GetStartDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 526 · prototype

```
TOptional<FDateTime> IOnlineTournamentDetails::GetStartDateUTC() const
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550677"></a>

## IOnlineTournamentDetails::GetCheckInTimespan

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 528 · prototype

```
TOptional<FTimespan> IOnlineTournamentDetails::GetCheckInTimespan() const
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550678"></a>

## IOnlineTournamentDetails::GetEndDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 530 · prototype

```
TOptional<FDateTime> IOnlineTournamentDetails::GetEndDateUTC() const
```

Явное объявление · строки 530–530

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550679"></a>

## IOnlineTournamentDetails::GetLastUpdatedDateUTC

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 532 · prototype

```
TOptional<FDateTime> IOnlineTournamentDetails::GetLastUpdatedDateUTC() const
```

Явное объявление · строки 532–532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550680"></a>

## IOnlineTournamentDetails::RequiresPremiumSubscription

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 534 · prototype

```
TOptional<bool> IOnlineTournamentDetails::RequiresPremiumSubscription() const
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550681"></a>

## IOnlineTournamentDetails::GetAttribute

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 536 · prototype

```
TOptional<FVariantData> IOnlineTournamentDetails::GetAttribute(const FName AttributeName) const
```

Явное объявление · строки 536–536

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550682"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 545 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineTournamentQueryTournamentListComplete,const FOnlineError &,const TOptional<TArray<FOnlineTournamentIdRef>> &)
```

Явное объявление · строки 545–545

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryTournamentListComplete,const FOnlineError &,const TOptional<TArray<FOnlineTournamentIdRef>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550683"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 553 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineTournamentQueryTournamentDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentDetails>>> &)
```

Явное объявление · строки 553–553

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryTournamentDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentDetails>>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550684"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 561 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineTournamentQueryMatchListComplete,const FOnlineError &,const TOptional<TArray<FOnlineTournamentMatchIdRef>> &)
```

Явное объявление · строки 561–561

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryMatchListComplete,const FOnlineError &,const TOptional<TArray<FOnlineTournamentMatchIdRef>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550685"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 569 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineTournamentQueryMatchDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentMatchDetails>>> &)
```

Явное объявление · строки 569–569

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryMatchDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentMatchDetails>>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550686"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 578 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnlineTournamentQueryParticipantListComplete,const FOnlineError &,const TOptional<uint32>,const TOptional<TArray<TSharedRef<const IOnlineTournamentParticipantDetails>>> &)
```

Явное объявление · строки 578–578

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryParticipantListComplete,const FOnlineError &,const TOptional<uint32>,const TOptional<TArray<TSharedRef<const IOnlineTournamentParticipantDetails>>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550687"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 586 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineTournamentQueryTeamDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentTeamDetails>>> &)
```

Явное объявление · строки 586–586

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentQueryTeamDetailsComplete,const FOnlineError &,const TOptional<TArray<TSharedRef<const IOnlineTournamentTeamDetails>>> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550688"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 593 · prototype

```
DECLARE_DELEGATE_OneParam(FOnlineTournamentSubmitMatchResultsComplete,const FOnlineError &)
```

Явное объявление · строки 593–593

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineTournamentSubmitMatchResultsComplete,const FOnlineError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550689"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 605 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnOnlineTournamentTournamentJoined,const FUniqueNetIdRef,const FOnlineTournamentIdRef,const FAdditionalMetaDataMap &)
```

Явное объявление · строки 605–605

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlineTournamentTournamentJoined,const FUniqueNetIdRef,const FOnlineTournamentIdRef,const FAdditionalMetaDataMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550690"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 615 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnOnlineTournamentMatchJoined,const FUniqueNetIdRef,const FOnlineTournamentMatchIdRef,const FAdditionalMetaDataMap &)
```

Явное объявление · строки 615–615

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlineTournamentMatchJoined,const FUniqueNetIdRef,const FOnlineTournamentMatchIdRef,const FAdditionalMetaDataMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550691"></a>

## IOnlineTournament::~IOnlineTournament

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 625 · prototype

```
IOnlineTournament::~IOnlineTournament()
```

Явное объявление · строки 625–625

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550692"></a>

## IOnlineTournament::QueryTournamentList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 634 · prototype

```
void IOnlineTournament::QueryTournamentList(const FUniqueNetIdRef UserId,const FOnlineTournamentQueryFilter & QueryFilter,const FOnlineTournamentQueryTournamentListComplete & Delegate)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550693"></a>

## IOnlineTournament::GetTournamentList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 642 · prototype

```
TArray<FOnlineTournamentIdRef> IOnlineTournament::GetTournamentList(const FUniqueNetIdRef UserId) const
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550694"></a>

## IOnlineTournament::QueryTournamentDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 651 · prototype

```
void IOnlineTournament::QueryTournamentDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentIdRef> & TournamentIds,const FOnlineTournamentQueryTournamentDetailsComplete & Delegate)
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550695"></a>

## IOnlineTournament::GetTournamentDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 660 · prototype

```
TSharedPtr<const IOnlineTournamentDetails> IOnlineTournament::GetTournamentDetails(const FUniqueNetIdRef UserId,const FOnlineTournamentIdRef TournamentId) const
```

Явное объявление · строки 660–660

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550696"></a>

## IOnlineTournament::GetTournamentDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 669 · prototype

```
TArray<TSharedPtr<const IOnlineTournamentDetails>> IOnlineTournament::GetTournamentDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentIdRef> & TournamentIds) const
```

Явное объявление · строки 669–669

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550697"></a>

## IOnlineTournament::QueryMatchList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 678 · prototype

```
void IOnlineTournament::QueryMatchList(const FUniqueNetIdRef UserId,const FOnlineTournamentIdRef TournamentId,const FOnlineTournamentQueryMatchListComplete & Delegate)
```

Явное объявление · строки 678–678

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550698"></a>

## IOnlineTournament::GetMatchList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 687 · prototype

```
TArray<FOnlineTournamentMatchIdRef> IOnlineTournament::GetMatchList(const FUniqueNetIdRef UserId,const FOnlineTournamentIdRef TournamentId) const
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550699"></a>

## IOnlineTournament::QueryMatchDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 696 · prototype

```
void IOnlineTournament::QueryMatchDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentMatchIdRef> & MatchIds,const FOnlineTournamentQueryMatchDetailsComplete & Delegate)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550700"></a>

## IOnlineTournament::GetMatchDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 705 · prototype

```
TSharedPtr<const IOnlineTournamentMatchDetails> IOnlineTournament::GetMatchDetails(const FUniqueNetIdRef UserId,const FOnlineTournamentMatchIdRef MatchId) const
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550701"></a>

## IOnlineTournament::GetMatchDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 714 · prototype

```
TArray<TSharedPtr<const IOnlineTournamentMatchDetails>> IOnlineTournament::GetMatchDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentMatchIdRef> & MatchIds) const
```

Явное объявление · строки 714–714

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550702"></a>

## IOnlineTournament::QueryParticipantList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 726 · prototype

```
void IOnlineTournament::QueryParticipantList(const FUniqueNetIdRef UserId,const FOnlineTournamentIdRef TournamentId,const FOnlineTournamentParticipantQueryFilter & QueryFilter,const FOnlineTournamentQueryParticipantListComplete & Delegate)
```

Явное объявление · строки 726–726

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550703"></a>

## IOnlineTournament::GetParticipantList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 736 · prototype

```
TArray<TSharedRef<const IOnlineTournamentParticipantDetails>> IOnlineTournament::GetParticipantList(const FUniqueNetIdRef UserId,const FOnlineTournamentIdRef TournamentId,const EOnlineTournamentParticipantType ParticipantType) const
```

Явное объявление · строки 736–736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550704"></a>

## IOnlineTournament::QueryTeamDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 745 · prototype

```
void IOnlineTournament::QueryTeamDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentTeamIdRef> & TeamIds,const FOnlineTournamentQueryTeamDetailsComplete & Delegate)
```

Явное объявление · строки 745–745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550705"></a>

## IOnlineTournament::GetTeamDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 754 · prototype

```
TSharedPtr<const IOnlineTournamentTeamDetails> IOnlineTournament::GetTeamDetails(const FUniqueNetIdRef UserId,const FOnlineTournamentTeamIdRef TeamId) const
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550706"></a>

## IOnlineTournament::GetTeamDetails

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 763 · prototype

```
TArray<TSharedPtr<const IOnlineTournamentTeamDetails>> IOnlineTournament::GetTeamDetails(const FUniqueNetIdRef UserId,const TArray<FOnlineTournamentTeamIdRef> & TeamIds) const
```

Явное объявление · строки 763–763

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550707"></a>

## IOnlineTournament::SubmitMatchResults

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 773 · prototype

```
void IOnlineTournament::SubmitMatchResults(const FUniqueNetIdRef UserId,const FOnlineTournamentMatchIdRef MatchId,const FOnlineTournamentMatchResults & MatchResults,const FOnlineTournamentSubmitMatchResultsComplete & Delegate)
```

Явное объявление · строки 773–773

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550708"></a>

## IOnlineTournament::AddOnOnlineTournamentTournamentJoined

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 780 · prototype

```
FDelegateHandle IOnlineTournament::AddOnOnlineTournamentTournamentJoined(const FOnOnlineTournamentTournamentJoinedDelegate & Delegate)
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550709"></a>

## IOnlineTournament::RemoveOnOnlineTournamentTournamentJoined

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 787 · prototype

```
void IOnlineTournament::RemoveOnOnlineTournamentTournamentJoined(const FDelegateHandle & DelegateHandle)
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550710"></a>

## IOnlineTournament::AddOnOnlineTournamentMatchJoinedDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 794 · prototype

```
FDelegateHandle IOnlineTournament::AddOnOnlineTournamentMatchJoinedDelegate(const FOnOnlineTournamentMatchJoinedDelegate & Delegate)
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550711"></a>

## IOnlineTournament::RemoveOnOnlineTournamentMatchJoinedDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 801 · prototype

```
void IOnlineTournament::RemoveOnOnlineTournamentMatchJoinedDelegate(const FDelegateHandle & DelegateHandle)
```

Явное объявление · строки 801–801

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550712"></a>

## IOnlineTournament::DumpCachedTournamentInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 805 · prototype

```
void IOnlineTournament::DumpCachedTournamentInfo(const FUniqueNetIdRef UserId) const
```

Явное объявление · строки 805–805

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550713"></a>

## IOnlineTournament::DumpCachedMatchInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 807 · prototype

```
void IOnlineTournament::DumpCachedMatchInfo(const FUniqueNetIdRef UserId) const
```

Явное объявление · строки 807–807

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550714"></a>

## IOnlineTournament::DumpCachedParticipantInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 809 · prototype

```
void IOnlineTournament::DumpCachedParticipantInfo(const FUniqueNetIdRef UserId) const
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550715"></a>

## IOnlineTournament::DumpCachedTeamInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTournamentInterface.h, строка 811 · prototype

```
void IOnlineTournament::DumpCachedTeamInfo(const FUniqueNetIdRef UserId) const
```

Явное объявление · строки 811–811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550716"></a>

## IOnlineTracing::StartContext

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 27 · prototype

```
UE_API void IOnlineTracing::StartContext(FName ContextName)
```

[Разбор связанной реализации](symbols-0550.md#sym-549619)

<a id="sym-550717"></a>

## IOnlineTracing::EndContext

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 34 · prototype

```
UE_API void IOnlineTracing::EndContext(FName ContextName)
```

[Разбор связанной реализации](symbols-0550.md#sym-549620)

Комментарий исходника

```
Ends a context

@param ContextName user-specified context name.
```

<a id="sym-550718"></a>

## IOnlineTracing::GetUncompressedTracingLog

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 36 · prototype

```
bool IOnlineTracing::GetUncompressedTracingLog(TArray<uint8> & OutLog)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550719"></a>

## IOnlineTracing::GetFilename

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 38 · prototype

```
FString IOnlineTracing::GetFilename()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550720"></a>

## IOnlineTracing::GetTracingHelper

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 40 · prototype

```
UE_API IOnlineTracing * IOnlineTracing::GetTracingHelper()
```

[Разбор связанной реализации](symbols-0550.md#sym-549618)

<a id="sym-550721"></a>

## IOnlineTracing::StartContextImpl

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 43 · prototype

```
void IOnlineTracing::StartContextImpl(FName ContextName)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550722"></a>

## IOnlineTracing::EndContextImpl

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTracingInterface.h, строка 45 · prototype

```
void IOnlineTracing::EndContextImpl(FName ContextName)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550723"></a>

## FTurnBasedMatchRequest::FTurnBasedMatchRequest

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 13 · function

```
FTurnBasedMatchRequest::FTurnBasedMatchRequest()
```

AST · строки 13–18

```
14 Инициализирует — : MinNumberOfPlayers(0) , MaxNumberOfPlayers(0) , PlayerGroup(0) , ShowExistingMatches(false)
18 Пустое тело функции.
```

<a id="sym-550724"></a>

## FTurnBasedMatchRequest::FTurnBasedMatchRequest

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 20 · function

```
FTurnBasedMatchRequest::FTurnBasedMatchRequest(int32 InMinNumberOfPlayers,int32 InMaxNumberOfPlayers,uint32 InPlayerGroup,bool InShowExistingMatches)
```

AST · строки 20–25

```
21 Инициализирует — : MinNumberOfPlayers(InMinNumberOfPlayers) , MaxNumberOfPlayers(InMaxNumberOfPlayers) , PlayerGroup(InPlayerGroup) , ShowExistingMatches(InShowExistingMatches)
25 Пустое тело функции.
```

<a id="sym-550725"></a>

## FTurnBasedMatchRequest::SetMinNumberOfPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 27 · function

```
void FTurnBasedMatchRequest::SetMinNumberOfPlayers(int32 InMinNumberOfPlayers)
```

Выполняет присваивание MinNumberOfPlayers из InMinNumberOfPlayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 27–27

```
27 Записывает в MinNumberOfPlayers значение InMinNumberOfPlayers
```

<a id="sym-550726"></a>

## FTurnBasedMatchRequest::GetMinNumberOfPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 28 · function

```
int32 FTurnBasedMatchRequest::GetMinNumberOfPlayers() const
```

AST · строки 28–28

```
28 Возвращает MinNumberOfPlayers
```

<a id="sym-550727"></a>

## FTurnBasedMatchRequest::SetMaxNumberOfPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 30 · function

```
void FTurnBasedMatchRequest::SetMaxNumberOfPlayers(int32 InMaxNumberOfPlayers)
```

Выполняет присваивание MaxNumberOfPlayers из InMaxNumberOfPlayers. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в MaxNumberOfPlayers значение InMaxNumberOfPlayers
```

<a id="sym-550728"></a>

## FTurnBasedMatchRequest::GetMaxNumberOfPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 31 · function

```
int32 FTurnBasedMatchRequest::GetMaxNumberOfPlayers() const
```

AST · строки 31–31

```
31 Возвращает MaxNumberOfPlayers
```

<a id="sym-550729"></a>

## FTurnBasedMatchRequest::SetPlayerGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 33 · function

```
void FTurnBasedMatchRequest::SetPlayerGroup(uint32 InPlayerGroup)
```

Выполняет присваивание PlayerGroup из InPlayerGroup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в PlayerGroup значение InPlayerGroup
```

<a id="sym-550730"></a>

## FTurnBasedMatchRequest::GetPlayerGroup

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 34 · function

```
uint32 FTurnBasedMatchRequest::GetPlayerGroup() const
```

AST · строки 34–34

```
34 Возвращает PlayerGroup
```

<a id="sym-550731"></a>

## FTurnBasedMatchRequest::SetShowExistingMatches

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 36 · function

```
void FTurnBasedMatchRequest::SetShowExistingMatches(bool InShowExistingMatches)
```

Выполняет присваивание ShowExistingMatches из InShowExistingMatches. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в ShowExistingMatches значение InShowExistingMatches
```

<a id="sym-550732"></a>

## FTurnBasedMatchRequest::GetShowExistingMatches

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 37 · function

```
bool FTurnBasedMatchRequest::GetShowExistingMatches() const
```

AST · строки 37–37

```
37 Возвращает ShowExistingMatches
```

<a id="sym-550733"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 55 · prototype

```
DECLARE_DELEGATE_TwoParams(FQuitMatchSignature,FString,bool)
```

Явное объявление · строки 55–55

```
Объявляет одноадресный делегат. Аргументы объявления — (FQuitMatchSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550734"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 56 · prototype

```
DECLARE_DELEGATE_TwoParams(FRemoveMatchSignature,FString,bool)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FRemoveMatchSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550735"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 57 · prototype

```
DECLARE_DELEGATE_TwoParams(FUploadMatchDataSignature,FString,bool)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FUploadMatchDataSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550736"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 58 · prototype

```
DECLARE_DELEGATE_TwoParams(FDownloadMatchDataSignature,FString,bool)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FDownloadMatchDataSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550737"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 59 · prototype

```
DECLARE_DELEGATE_TwoParams(FEndMatchSignature,FString,bool)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (FEndMatchSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550738"></a>

## FTurnBasedMatch::~FTurnBasedMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 88 · prototype

```
FTurnBasedMatch::~FTurnBasedMatch()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550739"></a>

## FTurnBasedMatch::GetNumberOfPlayers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 91 · function

```
int32 FTurnBasedMatch::GetNumberOfPlayers() const
```

AST · строки 91–91

```
91 Возвращает 2
```

<a id="sym-550740"></a>

## FTurnBasedMatch::GetPlayerDisplayName

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 94 · function

```
bool FTurnBasedMatch::GetPlayerDisplayName(int32 PlayerIndex,FString & Name) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-550741"></a>

## FTurnBasedMatch::ReloadMatchData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 97 · function

```
void FTurnBasedMatch::ReloadMatchData(FDownloadMatchDataSignature DownloadCallback)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-550742"></a>

## FTurnBasedMatch::HasMatchData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 100 · function

```
bool FTurnBasedMatch::HasMatchData() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–100

```
100 Возвращает false
```

<a id="sym-550743"></a>

## FTurnBasedMatch::GetMatchData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 103 · function

```
bool FTurnBasedMatch::GetMatchData(TArray<uint8> & OutMatchData) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-550744"></a>

## FTurnBasedMatch::SetMatchData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 106 · function

```
void FTurnBasedMatch::SetMatchData(const TArray<uint8> & NewMatchData,FUploadMatchDataSignature EndTurnCallback)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-550745"></a>

## FTurnBasedMatch::GetMatchID

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 109 · function

```
FString FTurnBasedMatch::GetMatchID() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает FString()
```

<a id="sym-550746"></a>

## FTurnBasedMatch::GetLocalPlayerIndex

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 112 · function

```
int32 FTurnBasedMatch::GetLocalPlayerIndex() const
```

AST · строки 112–112

```
112 Возвращает 0
```

<a id="sym-550747"></a>

## FTurnBasedMatch::GetCurrentPlayerIndex

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 115 · function

```
int32 FTurnBasedMatch::GetCurrentPlayerIndex() const
```

AST · строки 115–115

```
115 Возвращает 0
```

<a id="sym-550748"></a>

## FTurnBasedMatch::GetMatchOutcomeForPlayer

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 118 · function

```
EMPMatchOutcome::Outcome FTurnBasedMatch::GetMatchOutcomeForPlayer(int32 PlayerIndex) const
```

AST · строки 118–118

```
118 Возвращает EMPMatchOutcome::None
```

<a id="sym-550749"></a>

## FTurnBasedMatch::EndTurnWithMatchData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 121 · function

```
void FTurnBasedMatch::EndTurnWithMatchData(const TArray<uint8> & MatchData,int32 TurnTimeoutInSeconds,FUploadMatchDataSignature EndTurnCallback)
```

AST · строки 121–121

```
121 Пустое тело функции.
```

<a id="sym-550750"></a>

## FTurnBasedMatch::QuitMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 124 · function

```
void FTurnBasedMatch::QuitMatch(EMPMatchOutcome::Outcome Outcome,int32 TurnTimeoutInSeconds,FQuitMatchSignature QuitMatchCallback)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-550751"></a>

## FTurnBasedMatch::EndMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 127 · function

```
void FTurnBasedMatch::EndMatch(FEndMatchSignature QuitMatchCallback,EMPMatchOutcome::Outcome LocalPlayerOutcome,EMPMatchOutcome::Outcome OtherPlayersOutcome)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-550752"></a>

## FTurnBasedMatchmakerDelegate::~FTurnBasedMatchmakerDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 139 · prototype

```
FTurnBasedMatchmakerDelegate::~FTurnBasedMatchmakerDelegate()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550753"></a>

## FTurnBasedMatchmakerDelegate::OnMatchmakerCancelled

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 142 · function

```
void FTurnBasedMatchmakerDelegate::OnMatchmakerCancelled()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-550754"></a>

## FTurnBasedMatchmakerDelegate::OnMatchmakerFailed

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 145 · function

```
void FTurnBasedMatchmakerDelegate::OnMatchmakerFailed()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-550755"></a>

## FTurnBasedMatchmakerDelegate::OnMatchFound

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 148 · function

```
void FTurnBasedMatchmakerDelegate::OnMatchFound(FTurnBasedMatchRef Match)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-550756"></a>

## FTurnBasedEventDelegate::~FTurnBasedEventDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 161 · prototype

```
FTurnBasedEventDelegate::~FTurnBasedEventDelegate()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550757"></a>

## FTurnBasedEventDelegate::OnMatchEnded

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 164 · function

```
void FTurnBasedEventDelegate::OnMatchEnded(FString MatchID)
```

AST · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-550758"></a>

## FTurnBasedEventDelegate::OnMatchReceivedTurnEvent

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 167 · function

```
void FTurnBasedEventDelegate::OnMatchReceivedTurnEvent(FString MatchID,bool BecameActive,void * Match)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-550759"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 170 · prototype

```
DECLARE_DELEGATE_TwoParams(FLoadTurnBasedMatchesSignature,const TArray<FString> &,bool)
```

Явное объявление · строки 170–170

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoadTurnBasedMatchesSignature,const TArray<FString> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550760"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 171 · prototype

```
DECLARE_DELEGATE_TwoParams(FLoadTurnBasedMatchWithIDSignature,FString,bool)
```

Явное объявление · строки 171–171

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoadTurnBasedMatchWithIDSignature,FString,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550761"></a>

## IOnlineTurnBased::~IOnlineTurnBased

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 183 · prototype

```
IOnlineTurnBased::~IOnlineTurnBased()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550762"></a>

## IOnlineTurnBased::SetMatchmakerDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 186 · function

```
void IOnlineTurnBased::SetMatchmakerDelegate(FTurnBasedMatchmakerDelegatePtr Delegate)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-550763"></a>

## IOnlineTurnBased::ShowMatchmaker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 189 · function

```
void IOnlineTurnBased::ShowMatchmaker(const FTurnBasedMatchRequest & MatchRequest)
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-550764"></a>

## IOnlineTurnBased::SetEventDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 192 · function

```
void IOnlineTurnBased::SetEventDelegate(FTurnBasedEventDelegateWeakPtr Delegate)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-550765"></a>

## IOnlineTurnBased::GetEventDelegate

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 193 · function

```
FTurnBasedEventDelegateWeakPtr IOnlineTurnBased::GetEventDelegate() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 193–193

```
193 Возвращает nullptr
```

<a id="sym-550766"></a>

## IOnlineTurnBased::LoadAllMatches

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 196 · function

```
void IOnlineTurnBased::LoadAllMatches(FLoadTurnBasedMatchesSignature MatchesLoadedCallback)
```

AST · строки 196–196

```
196 Пустое тело функции.
```

<a id="sym-550767"></a>

## IOnlineTurnBased::LoadMatchWithID

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 199 · function

```
void IOnlineTurnBased::LoadMatchWithID(FString MatchID,FLoadTurnBasedMatchWithIDSignature MatchesLoadedCallback)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-550768"></a>

## IOnlineTurnBased::GetMatchWithID

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 202 · function

```
FTurnBasedMatchPtr IOnlineTurnBased::GetMatchWithID(FString MatchID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 202–202

```
202 Возвращает nullptr
```

<a id="sym-550769"></a>

## IOnlineTurnBased::RemoveMatch

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 205 · function

```
void IOnlineTurnBased::RemoveMatch(FTurnBasedMatchRef Match,FRemoveMatchSignature RemoveMatchCallback)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-550770"></a>

## IOnlineTurnBased::RegisterTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 209 · function

```
void IOnlineTurnBased::RegisterTurnBasedMatchInterfaceObject(UObject * Object)
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-550771"></a>

## IOnlineTurnBased::GetTurnBasedMatchInterfaceObject

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 210 · function

```
UObject * IOnlineTurnBased::GetTurnBasedMatchInterfaceObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 210–210

```
210 Возвращает nullptr
```

<a id="sym-550772"></a>

## IOnlineTurnBased::GetMatchDataSize

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineTurnBasedInterface.h, строка 213 · function

```
int32 IOnlineTurnBased::GetMatchDataSize()
```

AST · строки 213–213

```
213 Возвращает 0
```

<a id="sym-550773"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineCloud,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550774"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEnumerateUserFilesComplete,bool,const FUniqueNetId &)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnumerateUserFilesComplete,bool,const FUniqueNetId &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550775"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 44 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWriteUserFileProgress64,uint64,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteUserFileProgress64,uint64,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550776"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWriteUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteUserFileComplete,bool,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550777"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWriteUserFileCanceled,bool,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteUserFileCanceled,bool,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550778"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 77 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnReadUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReadUserFileComplete,bool,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550779"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 87 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnDeleteUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDeleteUserFileComplete,bool,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-550780"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 98 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnRequestUsageInfoComplete,bool,const FUniqueNetId &,int64,const TOptional<int64> &)
```

Явное объявление · строки 98–98

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRequestUsageInfoComplete,bool,const FUniqueNetId &,int64,const TOptional<int64> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550781"></a>

## IOnlineUserCloud::IOnlineUserCloud

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 118 · prototype

```
IOnlineUserCloud::IOnlineUserCloud()
```

[Разбор связанной реализации](symbols-0550.md#sym-549621)

<a id="sym-550782"></a>

## IOnlineUserCloud::~IOnlineUserCloud

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 121 · prototype

```
IOnlineUserCloud::~IOnlineUserCloud()
```

[Разбор связанной реализации](symbols-0550.md#sym-549622)

<a id="sym-550783"></a>

## IOnlineUserCloud::GetFileContents

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 132 · prototype

```
bool IOnlineUserCloud::GetFileContents(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550784"></a>

## IOnlineUserCloud::ClearFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 141 · prototype

```
bool IOnlineUserCloud::ClearFiles(const FUniqueNetId & UserId)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550785"></a>

## IOnlineUserCloud::ClearFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 151 · prototype

```
bool IOnlineUserCloud::ClearFile(const FUniqueNetId & UserId,const FString & FileName)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550786"></a>

## IOnlineUserCloud::EnumerateUserFiles

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 159 · prototype

```
void IOnlineUserCloud::EnumerateUserFiles(const FUniqueNetId & UserId)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550787"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 168 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnEnumerateUserFilesComplete,bool,const FUniqueNetId &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when the list of files has been returned from the network store

@param bWasSuccessful whether the file list was successful or not
@param UserId User owning the storage
```

<a id="sym-550788"></a>

## IOnlineUserCloud::GetUserFileList

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 177 · prototype

```
void IOnlineUserCloud::GetUserFileList(const FUniqueNetId & UserId,TArray<FCloudFileHeader> & UserFiles)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550789"></a>

## IOnlineUserCloud::ReadUserFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 187 · prototype

```
bool IOnlineUserCloud::ReadUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550790"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 197 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnReadUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a user file read from the network platform's storage is complete

@param bWasSuccessful whether the file read was successful or not
@param UserId User owning the storage
@param FileName the name of the file this was for
```

<a id="sym-550791"></a>

## IOnlineUserCloud::WriteUserFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 209 · prototype

```
bool IOnlineUserCloud::WriteUserFile(const FUniqueNetId & UserId,const FString & FileName,TArray<uint8> & FileContents,bool bCompressBeforeUpload=false)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550792"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 219 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnWriteUserFileProgress64,uint64,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired at intervals during a user file write to the network platform's storage

@param BytesWritten the number of bytes written so far
@param UserId User owning the storage
@param FileName the name of the file this was for
```

<a id="sym-550793"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 229 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnWriteUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a user file write to the network platform's storage is complete

@param bWasSuccessful whether the file Write was successful or not
@param UserId User owning the storage
@param FileName the name of the file this was for
```

<a id="sym-550794"></a>

## IOnlineUserCloud::CancelWriteUserFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 237 · prototype

```
void IOnlineUserCloud::CancelWriteUserFile(const FUniqueNetId & UserId,const FString & FileName)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550795"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 247 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnWriteUserFileCanceled,bool,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a user file write to the network platform's storage is canceled

@param bWasSuccessful whether the file upload cancellations was successful or not
@param UserId User owning the storage
@param FileName the name of the file this was for
```

<a id="sym-550796"></a>

## IOnlineUserCloud::DeleteUserFile

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 259 · prototype

```
bool IOnlineUserCloud::DeleteUserFile(const FUniqueNetId & UserId,const FString & FileName,bool bShouldCloudDelete,bool bShouldLocallyDelete)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550797"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 268 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_THREE_PARAM(OnDeleteUserFileComplete,bool,const FUniqueNetId &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-436)

Комментарий исходника

```
Delegate fired when a user file delete from the network platform's storage is complete

@param bWasSuccessful whether the file delete was successful or not
@param UserId User owning the storage
@param FileName the name of the file this was for
```

<a id="sym-550798"></a>

## IOnlineUserCloud::RequestUsageInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 277 · prototype

```
bool IOnlineUserCloud::RequestUsageInfo(const FUniqueNetId & UserId)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550799"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 287 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnRequestUsageInfoComplete,bool,const FUniqueNetId &,int64,const TOptional<int64> &)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate fired when getting usage statistics from the network platform's storage is complete

@param bWasSuccessful  Whether the operation was successful or not
@param UserId          User owning the storage
@param BytesUsed       Will be set to the total number of bytes used by the user
@param TotalQuota      The total number of bytes the user is entitled to write
```

<a id="sym-550800"></a>

## IOnlineUserCloud::DumpCloudState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 294 · prototype

```
void IOnlineUserCloud::DumpCloudState(const FUniqueNetId & UserId)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550801"></a>

## IOnlineUserCloud::DumpCloudFileState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 302 · prototype

```
void IOnlineUserCloud::DumpCloudFileState(const FUniqueNetId & UserId,const FString & FileName)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550802"></a>

## IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserCloudInterface.h, строка 310 · prototype

```
IOnlineUserCloud::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnUserCloudAnalyticsEvent,const FString &,const TArray<FAnalyticsEventAttribute> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired when we would like to report an event to an analytics provider.

@param EventName the name of the event
@param Attributes the key/value pairs of analytics event attributes to include with the event
```

<a id="sym-550803"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineUser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550804"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 29 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnQueryUserInfoComplete,int32,bool,const TArray<FUniqueNetIdRef> &,const FString &)
```

Явное объявление · строки 29–29

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnQueryUserInfoComplete,int32,bool,const TArray<FUniqueNetIdRef> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-550805"></a>

## FExternalIdQueryOptions::FExternalIdQueryOptions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 34 · function

```
FExternalIdQueryOptions::FExternalIdQueryOptions()
```

AST · строки 34–37

```
35 Инициализирует — : bLookupByDisplayName(false)
36 Пустое тело функции.
```

<a id="sym-550806"></a>

## FExternalIdQueryOptions::FExternalIdQueryOptions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 39 · function

```
FExternalIdQueryOptions::FExternalIdQueryOptions(const FString & InAuthType,const bool bInLookupByDisplayName)
```

AST · строки 39–43

```
40 Инициализирует — : AuthType(InAuthType) , bLookupByDisplayName(bInLookupByDisplayName)
42 Пустое тело функции.
```

<a id="sym-550807"></a>

## FExternalIdQueryOptions::FExternalIdQueryOptions

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 45 · function

```
FExternalIdQueryOptions::FExternalIdQueryOptions(FString && InAuthType,const bool bInLookupByDisplayName)
```

AST · строки 45–49

```
46 Инициализирует — : AuthType(MoveTemp(InAuthType)) , bLookupByDisplayName(bInLookupByDisplayName)
48 Пустое тело функции.
```

<a id="sym-550808"></a>

## IOnlineUser::~IOnlineUser

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 63 · prototype

```
IOnlineUser::~IOnlineUser()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550809"></a>

## IOnlineUser::QueryUserInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 73 · prototype

```
bool IOnlineUser::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550810"></a>

## IOnlineUser::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 83 · prototype

```
IOnlineUser::DEFINE_ONLINE_PLAYER_DELEGATE_THREE_PARAM(MAX_LOCAL_PLAYERS,OnQueryUserInfoComplete,bool,const TArray<FUniqueNetIdRef> &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-441)

Комментарий исходника

```
Delegate used when the user query request has completed

@param LocalUserNum the controller number of the associated user that made the request
@param bWasSuccessful true if the async action completed without error, false if there was an error
@param UserIds list of user ids that were queried
@param ErrorStr string representing the error condition
```

<a id="sym-550811"></a>

## IOnlineUser::GetAllUserInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 93 · prototype

```
bool IOnlineUser::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<class FOnlineUser>> & OutUsers)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550812"></a>

## IOnlineUser::GetUserInfo

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 103 · prototype

```
TSharedPtr<FOnlineUser> IOnlineUser::GetUserInfo(int32 LocalUserNum,const class FUniqueNetId & UserId)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550813"></a>

## IOnlineUser::DECLARE_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 114 · prototype

```
IOnlineUser::DECLARE_DELEGATE_FiveParams(FOnQueryUserMappingComplete,bool,const FUniqueNetId &,const FString &,const FUniqueNetId &,const FString &)
```

Явное объявление · строки 114–114

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryUserMappingComplete,bool,const FUniqueNetId &,const FString &,const FUniqueNetId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-550814"></a>

## IOnlineUser::QueryUserIdMapping

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 124 · prototype

```
bool IOnlineUser::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate=FOnQueryUserMappingComplete ())
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550815"></a>

## IOnlineUser::DECLARE_DELEGATE_FiveParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 135 · prototype

```
IOnlineUser::DECLARE_DELEGATE_FiveParams(FOnQueryExternalIdMappingsComplete,bool,const FUniqueNetId &,const FExternalIdQueryOptions &,const TArray<FString> &,const FString &)
```

Явное объявление · строки 135–135

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueryExternalIdMappingsComplete,bool,const FUniqueNetId &,const FExternalIdQueryOptions &,const TArray<FString> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-550816"></a>

## IOnlineUser::QueryExternalIdMappings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 146 · prototype

```
bool IOnlineUser::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate=FOnQueryExternalIdMappingsComplete ())
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550817"></a>

## IOnlineUser::GetExternalIdMappings

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 155 · prototype

```
void IOnlineUser::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550818"></a>

## IOnlineUser::GetExternalIdMapping

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/OnlineUserInterface.h, строка 165 · prototype

```
FUniqueNetIdPtr IOnlineUser::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550819"></a>

## ITurnBasedMatchInterface::OnMatchReceivedTurn

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/TurnBasedMatchInterface.h, строка 20 · prototype

```
void ITurnBasedMatchInterface::OnMatchReceivedTurn(const FString & Match,bool bDidBecomeActive)
```

Явное объявление · строки 20–20

```
20 Объявляет событие ITurnBasedMatchInterface::OnMatchReceivedTurn для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-550820"></a>

## ITurnBasedMatchInterface::OnMatchEnded

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/TurnBasedMatchInterface.h, строка 23 · prototype

```
void ITurnBasedMatchInterface::OnMatchEnded(const FString & Match)
```

Явное объявление · строки 23–23

```
23 Объявляет событие ITurnBasedMatchInterface::OnMatchEnded для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-550821"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVoiceEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550822"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 23 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineVoice,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-550823"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 45 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlayerTalkingStateChanged,FUniqueNetIdRef,bool)
```

Явное объявление · строки 45–45

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerTalkingStateChanged,FUniqueNetIdRef,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-550824"></a>

## IVoiceEngine::Init

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 63 · prototype

```
bool IVoiceEngine::Init(int32 MaxLocalTalkers,int32 MaxRemoteTalkers)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550825"></a>

## IVoiceEngine::~IVoiceEngine

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 67 · prototype

```
IVoiceEngine::~IVoiceEngine()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550826"></a>

## IVoiceEngine::StartLocalVoiceProcessing

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 76 · prototype

```
uint32 IVoiceEngine::StartLocalVoiceProcessing(uint32 LocalUserNum)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550827"></a>

## IVoiceEngine::StopLocalVoiceProcessing

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 85 · prototype

```
uint32 IVoiceEngine::StopLocalVoiceProcessing(uint32 LocalUserNum)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550828"></a>

## IVoiceEngine::StartRemoteVoiceProcessing

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 94 · prototype

```
uint32 IVoiceEngine::StartRemoteVoiceProcessing(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550829"></a>

## IVoiceEngine::StopRemoteVoiceProcessing

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 103 · prototype

```
uint32 IVoiceEngine::StopRemoteVoiceProcessing(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550830"></a>

## IVoiceEngine::RegisterLocalTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 112 · prototype

```
uint32 IVoiceEngine::RegisterLocalTalker(uint32 LocalUserNum)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550831"></a>

## IVoiceEngine::UnregisterLocalTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 121 · prototype

```
uint32 IVoiceEngine::UnregisterLocalTalker(uint32 LocalUserNum)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550832"></a>

## IVoiceEngine::RegisterRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 130 · prototype

```
uint32 IVoiceEngine::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550833"></a>

## IVoiceEngine::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 139 · prototype

```
uint32 IVoiceEngine::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550834"></a>

## IVoiceEngine::IsHeadsetPresent

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 148 · prototype

```
bool IVoiceEngine::IsHeadsetPresent(uint32 LocalUserNum)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550835"></a>

## IVoiceEngine::IsLocalPlayerTalking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 157 · prototype

```
bool IVoiceEngine::IsLocalPlayerTalking(uint32 LocalUserNum)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550836"></a>

## IVoiceEngine::IsRemotePlayerTalking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 166 · prototype

```
bool IVoiceEngine::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550837"></a>

## IVoiceEngine::GetVoiceDataReadyFlags

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 173 · prototype

```
uint32 IVoiceEngine::GetVoiceDataReadyFlags() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550838"></a>

## IVoiceEngine::SetPlaybackPriority

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 187 · prototype

```
uint32 IVoiceEngine::SetPlaybackPriority(uint32 LocalUserNum,const FUniqueNetId & RemoteTalkerId,uint32 Priority)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550839"></a>

## IVoiceEngine::ReadLocalVoiceData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 202 · prototype

```
uint32 IVoiceEngine::ReadLocalVoiceData(uint32 LocalUserNum,uint8 * Data,uint32 * Size)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550840"></a>

## IVoiceEngine::ReadLocalVoiceData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 203 · function

```
uint32 IVoiceEngine::ReadLocalVoiceData(uint32 LocalUserNum,uint8 * Data,uint32 * Size,uint64 * OutSampleCount)
```

Возвращает результат ReadLocalVoiceData с аргументами LocalUserNum, Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает ReadLocalVoiceData(LocalUserNum, Data, Size)
```

<a id="sym-550841"></a>

## IVoiceEngine::SubmitRemoteVoiceData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 219 · prototype

```
uint32 IVoiceEngine::SubmitRemoteVoiceData(const FUniqueNetId & RemoteTalkerId,uint8 * Data,uint32 * Size)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550842"></a>

## IVoiceEngine::SubmitRemoteVoiceData

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 220 · function

```
uint32 IVoiceEngine::SubmitRemoteVoiceData(const FUniqueNetIdWrapper & RemoteTalkerId,uint8 * Data,uint32 * Size,uint64 & InSampleCount)
```

Возвращает результат SubmitRemoteVoiceData с аргументами *RemoteTalkerId, Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает SubmitRemoteVoiceData(*RemoteTalkerId, Data, Size)
```

<a id="sym-550843"></a>

## IVoiceEngine::SetRemoteVoiceAmplitude

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 230 · function

```
uint32 IVoiceEngine::SetRemoteVoiceAmplitude(const FUniqueNetIdWrapper & RemoteTalkerId,float InAmplitude)
```

AST · строки 230–230

```
230 Возвращает INDEX_NONE
```

<a id="sym-550844"></a>

## IVoiceEngine::Tick

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 237 · prototype

```
void IVoiceEngine::Tick(float DeltaTime)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550845"></a>

## IVoiceEngine::GetVoiceDebugState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 242 · prototype

```
FString IVoiceEngine::GetVoiceDebugState() const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550846"></a>

## IVoiceEngine::GetMicrophoneOutput

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 250 · function

```
Audio::FPatchOutputStrongPtr IVoiceEngine::GetMicrophoneOutput()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 250–253

```
252 Возвращает nullptr
```

<a id="sym-550847"></a>

## IVoiceEngine::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 261 · function

```
Audio::FPatchOutputStrongPtr IVoiceEngine::GetRemoteTalkerOutput()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 261–264

```
263 Возвращает nullptr
```

<a id="sym-550848"></a>

## IVoiceEngine::GetMicrophoneAmplitude

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 270 · function

```
float IVoiceEngine::GetMicrophoneAmplitude(int32 LocalUserNum)
```

AST · строки 270–273

```
272 Возвращает -1.0f
```

<a id="sym-550849"></a>

## IVoiceEngine::GetIncomingAudioAmplitude

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 279 · function

```
float IVoiceEngine::GetIncomingAudioAmplitude(const FUniqueNetIdWrapper & RemoteUserId)
```

AST · строки 279–282

```
281 Возвращает -1.0f
```

<a id="sym-550850"></a>

## IVoiceEngine::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 289 · function

```
bool IVoiceEngine::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 289–292

```
291 Возвращает false
```

<a id="sym-550851"></a>

## IVoiceEngine::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 298 · function

```
bool IVoiceEngine::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 298–301

```
300 Возвращает false
```

<a id="sym-550852"></a>

## IVoiceEngine::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 306 · function

```
void IVoiceEngine::DisconnectAllEndpoints()
```

AST · строки 306–308

```
307 Пустое тело функции.
```

<a id="sym-550853"></a>

## IOnlineVoice::IOnlineVoice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 321 · function

```
IOnlineVoice::IOnlineVoice()
```

AST · строки 321–321

```
321 Пустое тело функции.
```

<a id="sym-550854"></a>

## IOnlineVoice::ProcessMuteChangeNotification

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 331 · prototype

```
void IOnlineVoice::ProcessMuteChangeNotification()
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550855"></a>

## IOnlineVoice::Shutdown

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 334 · function

```
void IOnlineVoice::Shutdown()
```

AST · строки 334–334

```
334 Пустое тело функции.
```

<a id="sym-550856"></a>

## IOnlineVoice::Init

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 339 · function

```
bool IOnlineVoice::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 339–339

```
339 Возвращает true
```

<a id="sym-550857"></a>

## IOnlineVoice::~IOnlineVoice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 342 · prototype

```
IOnlineVoice::~IOnlineVoice()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550858"></a>

## IOnlineVoice::StartNetworkedVoice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 350 · prototype

```
void IOnlineVoice::StartNetworkedVoice(uint8 LocalUserNum)
```

Явное объявление · строки 350–350

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550859"></a>

## IOnlineVoice::StopNetworkedVoice

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 358 · prototype

```
void IOnlineVoice::StopNetworkedVoice(uint8 LocalUserNum)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550860"></a>

## IOnlineVoice::RegisterLocalTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 367 · prototype

```
bool IOnlineVoice::RegisterLocalTalker(uint32 LocalUserNum)
```

Явное объявление · строки 367–367

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550861"></a>

## IOnlineVoice::RegisterLocalTalkers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 372 · prototype

```
void IOnlineVoice::RegisterLocalTalkers()
```

Явное объявление · строки 372–372

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550862"></a>

## IOnlineVoice::UnregisterLocalTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 381 · prototype

```
bool IOnlineVoice::UnregisterLocalTalker(uint32 LocalUserNum)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550863"></a>

## IOnlineVoice::UnregisterLocalTalkers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 386 · prototype

```
void IOnlineVoice::UnregisterLocalTalkers()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550864"></a>

## IOnlineVoice::RegisterRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 395 · prototype

```
bool IOnlineVoice::RegisterRemoteTalker(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550865"></a>

## IOnlineVoice::UnregisterRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 404 · prototype

```
bool IOnlineVoice::UnregisterRemoteTalker(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550866"></a>

## IOnlineVoice::RemoveAllRemoteTalkers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 410 · prototype

```
void IOnlineVoice::RemoveAllRemoteTalkers()
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550867"></a>

## IOnlineVoice::IsHeadsetPresent

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 419 · prototype

```
bool IOnlineVoice::IsHeadsetPresent(uint32 LocalUserNum)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550868"></a>

## IOnlineVoice::IsLocalPlayerTalking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 428 · prototype

```
bool IOnlineVoice::IsLocalPlayerTalking(uint32 LocalUserNum)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550869"></a>

## IOnlineVoice::IsRemotePlayerTalking

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 437 · prototype

```
bool IOnlineVoice::IsRemotePlayerTalking(const FUniqueNetId & UniqueId)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550870"></a>

## IOnlineVoice::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 446 · prototype

```
IOnlineVoice::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnPlayerTalkingStateChanged,FUniqueNetIdRef,bool)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate called when a player is talking either remotely or locally
Called once for each active talker each frame

@param TalkerId the player whose talking state has changed
@param bIsTalking if true, player is now talking, otherwise they have now stopped
```

<a id="sym-550871"></a>

## IOnlineVoice::IsMuted

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 456 · prototype

```
bool IOnlineVoice::IsMuted(uint32 LocalUserNum,const FUniqueNetId & UniqueId) const
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550872"></a>

## IOnlineVoice::MuteRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 468 · prototype

```
bool IOnlineVoice::MuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550873"></a>

## IOnlineVoice::UnmuteRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 480 · prototype

```
bool IOnlineVoice::UnmuteRemoteTalker(uint8 LocalUserNum,const FUniqueNetId & PlayerId,bool bIsSystemWide)
```

Явное объявление · строки 480–480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550874"></a>

## IOnlineVoice::SerializeRemotePacket

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 487 · prototype

```
TSharedPtr<class FVoicePacket> IOnlineVoice::SerializeRemotePacket(FArchive & Ar)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550875"></a>

## IOnlineVoice::GetLocalPacket

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 494 · prototype

```
TSharedPtr<class FVoicePacket> IOnlineVoice::GetLocalPacket(uint32 LocalUserNum)
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550876"></a>

## IOnlineVoice::GetNumLocalTalkers

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 499 · prototype

```
int32 IOnlineVoice::GetNumLocalTalkers()
```

Явное объявление · строки 499–499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550877"></a>

## IOnlineVoice::ClearVoicePackets

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 504 · prototype

```
void IOnlineVoice::ClearVoicePackets()
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550878"></a>

## IOnlineVoice::Tick

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 511 · prototype

```
void IOnlineVoice::Tick(float DeltaTime)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550879"></a>

## IOnlineVoice::GetVoiceDebugState

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 516 · prototype

```
FString IOnlineVoice::GetVoiceDebugState() const
```

Явное объявление · строки 516–516

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550880"></a>

## IOnlineVoice::GetMicrophoneOutput

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 524 · function

```
Audio::FPatchOutputStrongPtr IOnlineVoice::GetMicrophoneOutput()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 524–527

```
526 Возвращает nullptr
```

<a id="sym-550881"></a>

## IOnlineVoice::GetRemoteTalkerOutput

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 535 · function

```
Audio::FPatchOutputStrongPtr IOnlineVoice::GetRemoteTalkerOutput()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 535–538

```
537 Возвращает nullptr
```

<a id="sym-550882"></a>

## IOnlineVoice::GetAmplitudeOfRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 544 · function

```
float IOnlineVoice::GetAmplitudeOfRemoteTalker(const FUniqueNetId & PlayerId)
```

AST · строки 544–547

```
546 Возвращает -1.0f
```

<a id="sym-550883"></a>

## IOnlineVoice::PatchRemoteTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 554 · function

```
bool IOnlineVoice::PatchRemoteTalkerOutputToEndpoint(const FString & InDeviceName,bool bMuteInGameOutput=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 554–557

```
556 Возвращает false
```

<a id="sym-550884"></a>

## IOnlineVoice::PatchLocalTalkerOutputToEndpoint

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 563 · function

```
bool IOnlineVoice::PatchLocalTalkerOutputToEndpoint(const FString & InDeviceName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 563–566

```
565 Возвращает false
```

<a id="sym-550885"></a>

## IOnlineVoice::DisconnectAllEndpoints

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 572 · function

```
void IOnlineVoice::DisconnectAllEndpoints()
```

AST · строки 572–574

```
573 Пустое тело функции.
```

<a id="sym-550886"></a>

## FLocalTalker::FLocalTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 596 · function

```
FLocalTalker::FLocalTalker()
```

AST · строки 596–602

```
596 Инициализирует — : bIsRegistered(false), bHasNetworkedVoice(false), LastNotificationTime(0.0f), bWasTalking(false), bIsTalking(false)
602 Пустое тело функции.
```

<a id="sym-550887"></a>

## FRemoteTalker::FRemoteTalker

Plugins/Online/OnlineSubsystem/Source/Public/Interfaces/VoiceInterface.h, строка 620 · function

```
FRemoteTalker::FRemoteTalker()
```

AST · строки 620–625

```
620 Инициализирует — : TalkerId(NULL), LastNotificationTime(0.0f), bWasTalking(false), bIsTalking(false)
625 Пустое тело функции.
```

<a id="sym-550888"></a>

## FNamedInterface::FNamedInterface

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 17 · function

```
GENERATED_USTRUCT_BODY () FNamedInterface::FNamedInterface()
```

AST · строки 17–21

```
17 Инициализирует — : InterfaceName(NAME_None), InterfaceObject(NULL)
20 Пустое тело функции.
```

<a id="sym-550889"></a>

## FNamedInterfaceDef::FNamedInterfaceDef

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 37 · function

```
GENERATED_USTRUCT_BODY () FNamedInterfaceDef::FNamedInterfaceDef()
```

AST · строки 37–40

```
37 Инициализирует — : InterfaceName(NAME_None)
39 Пустое тело функции.
```

<a id="sym-550890"></a>

## UNamedInterfaces::DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 61 · prototype

```
UNamedInterfaces::DECLARE_MULTICAST_DELEGATE(FOnCleanup)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCleanup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-550891"></a>

## UNamedInterfaces::BeginDestroy

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 64 · prototype

```
void UNamedInterfaces::BeginDestroy()
```

[Разбор связанной реализации](symbols-0550.md#sym-549253)

Комментарий исходника

```
UObject interface begin
```

<a id="sym-550892"></a>

## UNamedInterfaces::Initialize

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 70 · prototype

```
void UNamedInterfaces::Initialize()
```

[Разбор связанной реализации](symbols-0550.md#sym-549254)

Комментарий исходника

```
Initialize the named interface and create any predefined interfaces
```

<a id="sym-550893"></a>

## UNamedInterfaces::GetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 73 · prototype

```
class:UObject * UNamedInterfaces::GetNamedInterface(FName InterfaceName) const
```

[Разбор связанной реализации](symbols-0550.md#sym-549255)

Комментарий исходника

```
@return an interface stored by name
```

<a id="sym-550894"></a>

## UNamedInterfaces::SetNamedInterface

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 76 · prototype

```
void UNamedInterfaces::SetNamedInterface(FName InterfaceName,class UObject * NewInterface)
```

[Разбор связанной реализации](symbols-0550.md#sym-549256)

Комментарий исходника

```
set an interface stored by name, replacing any existing
```

<a id="sym-550895"></a>

## UNamedInterfaces::GetNumInterfaces

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 79 · function

```
int32 UNamedInterfaces::GetNumInterfaces()
```

Возвращает результат NamedInterfaces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает NamedInterfaces.Num()
```

<a id="sym-550896"></a>

## UNamedInterfaces::OnCleanup

Plugins/Online/OnlineSubsystem/Source/Public/NamedInterfaces.h, строка 82 · function

```
FOnCleanup & UNamedInterfaces::OnCleanup()
```

Границы Ctags · строки 82–82

```
82 Возвращает CleanupDelegates
```

<a id="sym-550897"></a>

## FNboSerializeToBufferOSS::FNboSerializeToBufferOSS

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 16 · function

```
FNboSerializeToBufferOSS::FNboSerializeToBufferOSS()
```

AST · строки 16–19

```
16 Инициализирует — : FNboSerializeToBuffer(512)
18 Пустое тело функции.
```

<a id="sym-550898"></a>

## FNboSerializeToBufferOSS::FNboSerializeToBufferOSS

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 22 · function

```
FNboSerializeToBufferOSS::FNboSerializeToBufferOSS(uint32 Size)
```

AST · строки 22–25

```
22 Инициализирует — : FNboSerializeToBuffer(Size)
24 Пустое тело функции.
```

<a id="sym-550899"></a>

## operator <<

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 31 · function

```
FNboSerializeToBufferOSS & operator <<(FNboSerializeToBufferOSS & Ar,const FOnlineKeyValuePairs<KeyType,ValueType> & KeyValuePairs)
```

Границы Ctags · строки 31–40

```
33 Операция — ((FNboSerializeToBuffer&)Ar) << KeyValuePairs.Num()
34 Цикл — for (typename FOnlineKeyValuePairs<KeyType,ValueType>::TConstIterator It(KeyValuePairs); It; ++It)
36   Операция — ((FNboSerializeToBuffer&)Ar) << It.Key()
37   Операция — Ar << It.Value()
39 Возвращает Ar
```

<a id="sym-550900"></a>

## operator <<

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 45 · function

```
FNboSerializeToBufferOSS & operator <<(FNboSerializeToBufferOSS & Ar,const FVariantData & KeyValuePair)
```

Границы Ctags · строки 45–116

```
48 Объявляет — uint8 Type = KeyValuePair.GetType();
49 Операция — ((FNboSerializeToBuffer&)Ar) << Type
51 Выбор ветви — switch (KeyValuePair.GetType())
53   Ветка EOnlineKeyValuePairDataType::Float
55     Объявляет — float Value;
56     Вызывает KeyValuePair.GetValue(Value)
57     Операция — ((FNboSerializeToBuffer&)Ar) << Value
58     Выходит из ближайшего цикла или switch — break;
60   Ветка EOnlineKeyValuePairDataType::Int32
62     Объявляет — int32 Value;
63     Вызывает KeyValuePair.GetValue(Value)
64     Операция — ((FNboSerializeToBuffer&)Ar) << Value
65     Выходит из ближайшего цикла или switch — break;
67   Ветка EOnlineKeyValuePairDataType::Int64
69     Объявляет — uint64 Value;
70     Вызывает KeyValuePair.GetValue(Value)
71     Операция — ((FNboSerializeToBuffer&)Ar) << Value
72     Выходит из ближайшего цикла или switch — break;
74   Ветка EOnlineKeyValuePairDataType::Double
76     Объявляет — double Value;
77     Вызывает KeyValuePair.GetValue(Value)
78     Операция — ((FNboSerializeToBuffer&)Ar) << Value
79     Выходит из ближайшего цикла или switch — break;
81   Ветка EOnlineKeyValuePairDataType::Blob
83     Объявляет — TArray<uint8> Value;
84     Вызывает KeyValuePair.GetValue(Value)
87     Операция — ((FNboSerializeToBuffer&)Ar) << Value.Num()
89     Цикл — for (int32 Index = 0; Index < Value.Num(); Index++)
91       Операция — ((FNboSerializeToBuffer&)Ar) << Value[Index]
93     Выходит из ближайшего цикла или switch — break;
95   Ветка EOnlineKeyValuePairDataType::String
97     Объявляет — FString Value;
98     Вызывает KeyValuePair.GetValue(Value)
100     Операция — ((FNboSerializeToBuffer&)Ar) << *Value
101     Выходит из ближайшего цикла или switch — break;
103   Ветка EOnlineKeyValuePairDataType::Bool
105     Объявляет — bool Value;
106     Вызывает KeyValuePair.GetValue(Value)
107     Операция — ((FNboSerializeToBuffer&)Ar) << (uint8)(Value ? 1 : 0)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка EOnlineKeyValuePairDataType::Empty
111     Выходит из ближайшего цикла или switch — break;
112   Ветка default
113     Вызывает checkfSlow(false, TEXT("Unsupported EOnlineKeyValuePairDataType: %d"), Type)
115 Возвращает Ar
```

<a id="sym-550901"></a>

## operator <<

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 121 · function

```
FNboSerializeToBufferOSS & operator <<(FNboSerializeToBufferOSS & Ar,const FOnlineSessionSetting & Setting)
```

Границы Ctags · строки 121–130

```
123 Операция — Ar << Setting.Data
125 Объявляет — uint8 Type;
126 Записывает в Type значение Setting.AdvertisementType
127 Операция — ((FNboSerializeToBuffer&)Ar) << Type
129 Возвращает Ar
```

<a id="sym-550902"></a>

## FNboSerializeFromBufferOSS::FNboSerializeFromBufferOSS

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 142 · function

```
FNboSerializeFromBufferOSS::FNboSerializeFromBufferOSS(const uint8 * Packet,int32 Length)
```

AST · строки 142–145

```
142 Инициализирует — : FNboSerializeFromBuffer(Packet,Length)
144 Пустое тело функции.
```

<a id="sym-550903"></a>

## operator >>

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 151 · function

```
FNboSerializeFromBufferOSS & operator >>(FNboSerializeFromBufferOSS & Ar,FOnlineKeyValuePairs<KeyType,ValueType> & KeyValuePairs)
```

Границы Ctags · строки 151–165

```
153 Объявляет — int32 NumValues;
154 Операция — Ar >> NumValues
155 Цикл — for (int32 Idx=0; Idx < NumValues; Idx++)
157   Объявляет — KeyType Key;
158   Объявляет — ValueType Value;
159   Операция — Ar >> Key
160   Операция — Ar >> Value
162   Вызывает KeyValuePairs.Add(Key,Value)
164 Возвращает Ar
```

<a id="sym-550904"></a>

## operator >>

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 170 · function

```
FNboSerializeFromBufferOSS & operator >>(FNboSerializeFromBufferOSS & Ar,FVariantData & KeyValuePair)
```

Границы Ctags · строки 170–251

```
172 Если (!Ar.HasOverflow())
175   Объявляет — uint8 Type;
176   Операция — Ar >> Type
179   Выбор ветви — switch ((EOnlineKeyValuePairDataType::Type)Type)
181     Ветка EOnlineKeyValuePairDataType::Float
183       Объявляет — float Value;
184       Операция — Ar >> Value
185       Вызывает KeyValuePair.SetValue(Value)
186       Выходит из ближайшего цикла или switch — break;
188     Ветка EOnlineKeyValuePairDataType::Int32
190       Объявляет — int32 Value;
191       Операция — Ar >> Value
192       Вызывает KeyValuePair.SetValue(Value)
193       Выходит из ближайшего цикла или switch — break;
195     Ветка EOnlineKeyValuePairDataType::Int64
197       Объявляет — uint64 Value;
198       Операция — Ar >> Value
199       Вызывает KeyValuePair.SetValue(Value)
200       Выходит из ближайшего цикла или switch — break;
202     Ветка EOnlineKeyValuePairDataType::Double
204       Объявляет — double Value;
205       Операция — Ar >> Value
206       Вызывает KeyValuePair.SetValue(Value)
207       Выходит из ближайшего цикла или switch — break;
209     Ветка EOnlineKeyValuePairDataType::Blob
211       Объявляет — int32 Length;
212       Операция — Ar >> Length
215       Объявляет — const bool bSizeOk = (Length >= 0) && (Length <= (Ar.NumBytes - Ar.CurrentOffset));
216       Если (!Ar.HasOverflow() && bSizeOk)
219         Вызывает KeyValuePair.SetValue(Length, &Ar.Data[Ar.CurrentOffset])
220         Обновляет Ar.CurrentOffset операцией += с Length
222       Иначе
224         Записывает в Ar.bHasOverflowed значение true
227       Выходит из ближайшего цикла или switch — break;
229     Ветка EOnlineKeyValuePairDataType::String
231       Объявляет — FString Value;
232       Операция — Ar >> Value
233       Вызывает KeyValuePair.SetValue(Value)
234       Выходит из ближайшего цикла или switch — break;
236     Ветка EOnlineKeyValuePairDataType::Bool
238       Объявляет — uint8 Value;
239       Операция — Ar >> Value
240       Вызывает KeyValuePair.SetValue(Value != 0)
241       Выходит из ближайшего цикла или switch — break;
243     Ветка EOnlineKeyValuePairDataType::Empty
244       Выходит из ближайшего цикла или switch — break;
245     Ветка default
246       Вызывает checkfSlow(false, TEXT("Unsupported EOnlineKeyValuePairDataType: %d"), Type)
250 Возвращает Ar
```

<a id="sym-550905"></a>

## operator >>

Plugins/Online/OnlineSubsystem/Source/Public/NboSerializerOSS.h, строка 256 · function

```
FNboSerializeFromBufferOSS & operator >>(FNboSerializeFromBufferOSS & Ar,FOnlineSessionSetting & Setting)
```

Границы Ctags · строки 256–268

```
258 Операция — Ar >> Setting.Data
260 Если (!Ar.HasOverflow())
262   Объявляет — uint8 Type;
263   Операция — Ar >> Type
264   Записывает в Setting.AdvertisementType значение (EOnlineDataAdvertisementType::Type) Type
267 Возвращает Ar
```

<a id="sym-550906"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 40 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Session)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the session services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate session service
```

<a id="sym-550907"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 47 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Party)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the party services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate party service
```

<a id="sym-550908"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 54 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Chat)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the chat services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate party service
```

<a id="sym-550909"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 61 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Friends)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the player friends services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate friend service
```

<a id="sym-550910"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 68 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(User)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing user information by uniqueid
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate user service
```

<a id="sym-550911"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 74 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(SharedCloud)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for sharing user files in the cloud
@return Interface pointer for the appropriate cloud service
```

<a id="sym-550912"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 80 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(UserCloud)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing user files in the cloud
@return Interface pointer for the appropriate cloud service
```

<a id="sym-550913"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 87 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Voice)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing voice services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate voice service
```

<a id="sym-550914"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 94 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(ExternalUI)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the external UIs of a service
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate external UI service
```

<a id="sym-550915"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 101 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Time)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the server time from an online service
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate server time service
```

<a id="sym-550916"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 108 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Identity)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing identity online services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate identity service
```

<a id="sym-550917"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 115 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(TitleFile)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing title file online services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate service
```

<a id="sym-550918"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 122 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Entitlements)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing entitlements online services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate service
```

<a id="sym-550919"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 129 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Leaderboards)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing platform leaderboards
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate leaderboard service
```

<a id="sym-550920"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 136 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Achievements)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing entitlements online services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate service
```

<a id="sym-550921"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 143 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Events)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing online events
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate service
```

<a id="sym-550922"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 150 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Presence)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing rich presence online services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate service
```

<a id="sym-550923"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 157 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Stats)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the stats services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate party service
```

<a id="sym-550924"></a>

## Online::IMPLEMENT_GET_INTERFACE

Plugins/Online/OnlineSubsystem/Source/Public/Online.h, строка 164 · prototype

```
Online::IMPLEMENT_GET_INTERFACE(Purchase)
```

[Одноимённые определения макроса](macros.md#macro-645)

Комментарий исходника

```
Get the interface for accessing the purchasing services
@param SubsystemName - Name of the requested online service
@return Interface pointer for the appropriate party service
```

<a id="sym-550925"></a>

## FOnlineAsyncItem::FOnlineAsyncItem

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 28 · function

```
FOnlineAsyncItem::FOnlineAsyncItem()
```

AST · строки 28–31

```
30 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-550926"></a>

## FOnlineAsyncItem::~FOnlineAsyncItem

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 35 · prototype

```
FOnlineAsyncItem::~FOnlineAsyncItem()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550927"></a>

## FOnlineAsyncItem::ToString

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 40 · prototype

```
FString FOnlineAsyncItem::ToString() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550928"></a>

## FOnlineAsyncItem::GetElapsedTime

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 45 · function

```
double FOnlineAsyncItem::GetElapsedTime()
```

AST · строки 45–48

```
47 Возвращает FPlatformTime::Seconds() - StartTime
```

<a id="sym-550929"></a>

## FOnlineAsyncItem::Finalize

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 54 · function

```
void FOnlineAsyncItem::Finalize()
```

AST · строки 54–58

```
57 Вызывает check(IsInGameThread())
```

<a id="sym-550930"></a>

## FOnlineAsyncItem::TriggerDelegates

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 63 · function

```
void FOnlineAsyncItem::TriggerDelegates()
```

AST · строки 63–67

```
66 Вызывает check(IsInGameThread())
```

<a id="sym-550931"></a>

## FOnlineAsyncEvent::FOnlineAsyncEvent

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 83 · function

```
FOnlineAsyncEvent::FOnlineAsyncEvent()
```

AST · строки 83–86

```
83 Инициализирует — : Subsystem(nullptr)
85 Пустое тело функции.
```

<a id="sym-550932"></a>

## FOnlineAsyncEvent::FOnlineAsyncEvent

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 90 · function

```
FOnlineAsyncEvent::FOnlineAsyncEvent(T * InSubsystem)
```

AST · строки 90–93

```
91 Инициализирует — : Subsystem(InSubsystem)
92 Пустое тело функции.
```

<a id="sym-550933"></a>

## FOnlineAsyncTask::FOnlineAsyncTask

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 105 · function

```
FOnlineAsyncTask::FOnlineAsyncTask()
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-550934"></a>

## FOnlineAsyncTask::~FOnlineAsyncTask

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 111 · prototype

```
FOnlineAsyncTask::~FOnlineAsyncTask()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550935"></a>

## FOnlineAsyncTask::Initialize

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 116 · function

```
void FOnlineAsyncTask::Initialize()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-550936"></a>

## FOnlineAsyncTask::IsDone

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 122 · prototype

```
bool FOnlineAsyncTask::IsDone() const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550937"></a>

## FOnlineAsyncTask::WasSuccessful

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 128 · prototype

```
bool FOnlineAsyncTask::WasSuccessful() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550938"></a>

## FOnlineAsyncTask::Tick

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 134 · function

```
void FOnlineAsyncTask::Tick()
```

AST · строки 134–138

```
137 Вызывает check(!IsInGameThread() || !FPlatformProcess::SupportsMultithreading())
```

<a id="sym-550939"></a>

## FOnlineAsyncTask::CancelWhenTimeout

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 144 · function

```
void FOnlineAsyncTask::CancelWhenTimeout()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-550940"></a>

## FOnlineAsyncTaskGenericCallable::FOnlineAsyncTaskGenericCallable

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 163 · function

```
FOnlineAsyncTaskGenericCallable::FOnlineAsyncTaskGenericCallable(const CallableType & InCallable)
```

AST · строки 163–164

```
164 Инициализирует — : CallableObject(InCallable)
164 Пустое тело функции.
```

<a id="sym-550941"></a>

## FOnlineAsyncTaskGenericCallable::Finalize

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 166 · function

```
void FOnlineAsyncTaskGenericCallable::Finalize()
```

Передаёт управление CallableObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает CallableObject()
```

<a id="sym-550942"></a>

## FOnlineAsyncTaskGenericCallable::ToString

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 171 · function

```
FString FOnlineAsyncTaskGenericCallable::ToString() const
```

Возвращает результат FString с аргументами "FOnlineAsyncTaskGenericCallable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает FString("FOnlineAsyncTaskGenericCallable")
```

<a id="sym-550943"></a>

## FOnlineAsyncTaskGenericCallable::IsDone

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 173 · function

```
bool FOnlineAsyncTaskGenericCallable::IsDone() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–173

```
173 Возвращает true
```

<a id="sym-550944"></a>

## FOnlineAsyncTaskGenericCallable::WasSuccessful

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 174 · function

```
bool FOnlineAsyncTaskGenericCallable::WasSuccessful() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-550945"></a>

## FOnlineAsyncTaskThreadedGenericCallable::FOnlineAsyncTaskThreadedGenericCallable

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 195 · function

```
FOnlineAsyncTaskThreadedGenericCallable::FOnlineAsyncTaskThreadedGenericCallable(const FString & InCallableName,const CallableType & InCallable)
```

AST · строки 195–200

```
196 Инициализирует — : bHasTicked(false) , CallableObject(InCallable) , CallableName(InCallableName)
199 Пустое тело функции.
```

<a id="sym-550946"></a>

## FOnlineAsyncTaskThreadedGenericCallable::Tick

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 202 · function

```
void FOnlineAsyncTaskThreadedGenericCallable::Tick()
```

AST · строки 202–206

```
204 Вызывает CallableObject()
205 Записывает в bHasTicked значение true
```

<a id="sym-550947"></a>

## FOnlineAsyncTaskThreadedGenericCallable::ToString

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 208 · function

```
FString FOnlineAsyncTaskThreadedGenericCallable::ToString() const
```

AST · строки 208–208

```
208 Возвращает FString::Printf(TEXT("FOnlineAsyncTaskThreadedGenericCallable (%s)"), *CallableName)
```

<a id="sym-550948"></a>

## FOnlineAsyncTaskThreadedGenericCallable::IsDone

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 210 · function

```
bool FOnlineAsyncTaskThreadedGenericCallable::IsDone() const
```

AST · строки 210–210

```
210 Возвращает bHasTicked
```

<a id="sym-550949"></a>

## FOnlineAsyncTaskThreadedGenericCallable::WasSuccessful

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 211 · function

```
bool FOnlineAsyncTaskThreadedGenericCallable::WasSuccessful() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 211–211

```
211 Возвращает true
```

<a id="sym-550950"></a>

## FOnlineAsyncTaskBasic::FOnlineAsyncTaskBasic

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 235 · function

```
FOnlineAsyncTaskBasic::FOnlineAsyncTaskBasic()
```

AST · строки 235–240

```
236 Инициализирует — : Subsystem(nullptr) , bIsComplete(false) , bWasSuccessful(false)
239 Пустое тело функции.
```

<a id="sym-550951"></a>

## FOnlineAsyncTaskBasic::FOnlineAsyncTaskBasic

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 244 · function

```
FOnlineAsyncTaskBasic::FOnlineAsyncTaskBasic(T * const InSubsystem)
```

AST · строки 244–249

```
245 Инициализирует — : Subsystem(InSubsystem) , bIsComplete(false) , bWasSuccessful(false)
248 Пустое тело функции.
```

<a id="sym-550952"></a>

## FOnlineAsyncTaskBasic::~FOnlineAsyncTaskBasic

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 251 · prototype

```
FOnlineAsyncTaskBasic::~FOnlineAsyncTaskBasic()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-550953"></a>

## FOnlineAsyncTaskBasic::operator =

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 257 · function

```
FOnlineAsyncTaskBasic & FOnlineAsyncTaskBasic::operator =(const FOnlineAsyncTaskBasic & Other)
```

Границы Ctags · строки 257–267

```
259 Если (this != &Other)
261   Записывает в Subsystem значение Other.Subsystem
262   Записывает в bIsComplete значение !!Other.bIsComplete
263   Записывает в bWasSuccessful значение !!Other.bWasSuccessful
266 Возвращает *this
```

<a id="sym-550954"></a>

## FOnlineAsyncTaskBasic::IsDone

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 273 · function

```
bool FOnlineAsyncTaskBasic::IsDone() const
```

AST · строки 273–276

```
275 Возвращает bIsComplete
```

<a id="sym-550955"></a>

## FOnlineAsyncTaskBasic::WasSuccessful

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 282 · function

```
bool FOnlineAsyncTaskBasic::WasSuccessful() const
```

AST · строки 282–285

```
284 Возвращает bWasSuccessful
```

<a id="sym-550956"></a>

## FOnlineAsyncTaskManager::RemoveFromParallelTasks

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 377 · prototype

```
UE_API void FOnlineAsyncTaskManager::RemoveFromParallelTasks(FOnlineAsyncTask * OldTask)
```

[Разбор связанной реализации](symbols-0550.md#sym-549266)

Комментарий исходника

```
Remove a parallel async task from the parallel queue
@param OldTask - some request of the online services
```

<a id="sym-550957"></a>

## FOnlineAsyncTaskManager::FOnlineAsyncTaskManager

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 386 · prototype

```
UE_API FOnlineAsyncTaskManager::FOnlineAsyncTaskManager()
```

[Разбор связанной реализации](symbols-0550.md#sym-549257)

<a id="sym-550958"></a>

## FOnlineAsyncTaskManager::~FOnlineAsyncTaskManager

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 387 · prototype

```
UE_API FOnlineAsyncTaskManager::~FOnlineAsyncTaskManager()
```

[Разбор связанной реализации](symbols-0550.md#sym-549258)

<a id="sym-550959"></a>

## FOnlineAsyncTaskManager::Init

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 394 · prototype

```
UE_API bool FOnlineAsyncTaskManager::Init()
```

Комментарий исходника

```
Init the online async task manager

@return True if initialization was successful, false otherwise
```

<a id="sym-550960"></a>

## FOnlineAsyncTaskManager::Run

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 402 · prototype

```
UE_API uint32 FOnlineAsyncTaskManager::Run()
```

Комментарий исходника

```
This is where all per object thread work is done. This is only called
if the initialization was successful.

@return The exit code of the runnable object
```

<a id="sym-550961"></a>

## FOnlineAsyncTaskManager::Stop

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 407 · prototype

```
UE_API void FOnlineAsyncTaskManager::Stop()
```

Комментарий исходника

```
This is called if a thread is requested to terminate early
```

<a id="sym-550962"></a>

## FOnlineAsyncTaskManager::Exit

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 412 · prototype

```
UE_API void FOnlineAsyncTaskManager::Exit()
```

Комментарий исходника

```
Called in the context of the aggregating thread to perform any cleanup.
```

<a id="sym-550963"></a>

## FOnlineAsyncTaskManager::GetSingleThreadInterface

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 418 · function

```
class:FSingleThreadRunnable * FOnlineAsyncTaskManager::GetSingleThreadInterface()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 418–418

```
418 Возвращает this
```

<a id="sym-550964"></a>

## FOnlineAsyncTaskManager::AddToInQueue

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 424 · prototype

```
UE_API void FOnlineAsyncTaskManager::AddToInQueue(FOnlineAsyncTask * NewTask)
```

[Разбор связанной реализации](symbols-0550.md#sym-549263)

Комментарий исходника

```
Add online async tasks that need processing onto the incoming queue
@param NewTask - some request of the online services
```

<a id="sym-550965"></a>

## FOnlineAsyncTaskManager::AddToOutQueue

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 430 · prototype

```
UE_API void FOnlineAsyncTaskManager::AddToOutQueue(FOnlineAsyncItem * CompletedItem)
```

[Разбор связанной реализации](symbols-0550.md#sym-549264)

Комментарий исходника

```
Add completed online async tasks that need processing onto the queue
@param CompletedItem - some finished request of the online services
```

<a id="sym-550966"></a>

## FOnlineAsyncTaskManager::AddGenericToOutQueue

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 440 · function

```
void FOnlineAsyncTaskManager::AddGenericToOutQueue(const CallableType & InCallable)
```

AST · строки 440–443

```
442 Вызывает AddToOutQueue(new FOnlineAsyncTaskGenericCallable<CallableType>(InCallable))
```

<a id="sym-550967"></a>

## FOnlineAsyncTaskManager::AddGenericToInQueue

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 456 · function

```
void FOnlineAsyncTaskManager::AddGenericToInQueue(const CallableType & InCallable)
```

AST · строки 456–459

```
458 Вызывает AddToInQueue(new FOnlineAsyncTaskGenericCallable<CallableType>(InCallable))
```

<a id="sym-550968"></a>

## FOnlineAsyncTaskManager::AddGenericToInQueueOnlineThread

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 472 · function

```
void FOnlineAsyncTaskManager::AddGenericToInQueueOnlineThread(const FString & CallableName,const CallableType & InCallable)
```

AST · строки 472–475

```
474 Вызывает AddToInQueue(new FOnlineAsyncTaskThreadedGenericCallable<CallableType>(CallableName, InCallable))
```

<a id="sym-550969"></a>

## FOnlineAsyncTaskManager::AddToParallelTasks

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 481 · prototype

```
UE_API void FOnlineAsyncTaskManager::AddToParallelTasks(FOnlineAsyncTask * NewTask)
```

[Разбор связанной реализации](symbols-0550.md#sym-549265)

Комментарий исходника

```
Add a new online async task that is safe to run in parallel
@param NewTask - some request of the online services
```

<a id="sym-550970"></a>

## FOnlineAsyncTaskManager::GameTick

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 488 · prototype

```
UE_API void FOnlineAsyncTaskManager::GameTick()
```

[Разбор связанной реализации](symbols-0550.md#sym-549267)

Комментарий исходника

```
** CALL ONLY FROM GAME THREAD **
Give the completed async tasks a chance to marshal their data back onto the game thread
Calling delegates where appropriate
```

<a id="sym-550971"></a>

## FOnlineAsyncTaskManager::OnlineTick

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 494 · prototype

```
void FOnlineAsyncTaskManager::OnlineTick()
```

Явное объявление · строки 494–494

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-550972"></a>

## FOnlineAsyncTaskManager::Tick

Plugins/Online/OnlineSubsystem/Source/Public/OnlineAsyncTaskManager.h, строка 500 · prototype

```
UE_API void FOnlineAsyncTaskManager::Tick()
```

[Разбор связанной реализации](symbols-0550.md#sym-549268)

Комментарий исходника

```
Tick() is called by both multithreaded and single threaded runnable
```

<a id="sym-550973"></a>

## FOnlineSubsystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/OnlineDelegates.h, строка 23 · prototype

```
FOnlineSubsystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOnlineSubsystemCreated,class IOnlineSubsystem *)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlineSubsystemCreated,class IOnlineSubsystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550974"></a>

## FOnlineSubsystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineSubsystem/Source/Public/OnlineDelegates.h, строка 31 · prototype

```
FOnlineSubsystemDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDefaultOnlineSubsystemPreReloaded,class IOnlineSubsystem *)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDefaultOnlineSubsystemPreReloaded,class IOnlineSubsystem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-550975"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 76 · prototype

```
UE_API FOnlineError::FOnlineError(EOnlineErrorResult InResult,const FString & InErrorCode,const FText & InErrorMessage)
```

[Разбор связанной реализации](symbols-0550.md#sym-549275)

<a id="sym-550976"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 81 · prototype

```
UE_API FOnlineError::FOnlineError(const TCHAR * const ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549270)

<a id="sym-550977"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 82 · prototype

```
UE_API FOnlineError::FOnlineError(const int32 ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549271)

<a id="sym-550978"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 83 · prototype

```
UE_API void FOnlineError::SetFromErrorCode(const int32 ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549272)

<a id="sym-550979"></a>

## FOnlineError::SetFromErrorMessage

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 84 · prototype

```
UE_API void FOnlineError::SetFromErrorMessage(const FText & ErrorMessage,const int32 ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549273)

<a id="sym-550980"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 87 · prototype

```
UE_API FOnlineError::FOnlineError(EOnlineErrorResult InResult=EOnlineErrorResult::Unknown)
```

[Разбор связанной реализации](symbols-0550.md#sym-549274)

<a id="sym-550981"></a>

## FOnlineError::CreateError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 90 · prototype

```
UE_API FOnlineError FOnlineError::CreateError(const FString & ErrorNamespace,EOnlineErrorResult Result,const FString & ErrorCode,const FText & ErrorMessage=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0550.md#sym-549291)

Комментарий исходника

```
Create factory for proper namespacing. Use ONLINE_ERROR macro
```

<a id="sym-550982"></a>

## FOnlineError::CreateError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 93 · prototype

```
UE_API FOnlineError FOnlineError::CreateError(const FString & ErrorNamespace,EOnlineErrorResult Result)
```

[Разбор связанной реализации](symbols-0550.md#sym-549290)

Комментарий исходника

```
Use a default error code / display text
```

<a id="sym-550983"></a>

## FOnlineError::Success

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 96 · prototype

```
UE_API const FOnlineError & FOnlineError::Success()
```

[Разбор связанной реализации](symbols-0550.md#sym-549269)

Комментарий исходника

```
helpers for the most common error types
```

<a id="sym-550984"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 98 · prototype

```
UE_API FOnlineError::FOnlineError(bool bSucceeded)
```

[Разбор связанной реализации](symbols-0550.md#sym-549279)

<a id="sym-550985"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 99 · prototype

```
UE_API FOnlineError::FOnlineError(const FString & ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549280)

<a id="sym-550986"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 100 · prototype

```
UE_API FOnlineError::FOnlineError(FString && ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549281)

<a id="sym-550987"></a>

## FOnlineError::FOnlineError

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 101 · prototype

```
UE_API FOnlineError::FOnlineError(const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0550.md#sym-549282)

<a id="sym-550988"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 104 · prototype

```
UE_API void FOnlineError::SetFromErrorCode(const FString & ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549283)

Комментарий исходника

```
Same as the Ctors but can be called any time (does NOT set bSucceeded to false)
```

<a id="sym-550989"></a>

## FOnlineError::SetFromErrorCode

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 105 · prototype

```
UE_API void FOnlineError::SetFromErrorCode(FString && ErrorCode)
```

[Разбор связанной реализации](symbols-0550.md#sym-549284)

<a id="sym-550990"></a>

## FOnlineError::SetFromErrorMessage

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 106 · prototype

```
UE_API void FOnlineError::SetFromErrorMessage(const FText & ErrorMessage)
```

[Разбор связанной реализации](symbols-0550.md#sym-549285)

<a id="sym-550991"></a>

## FOnlineError::GetErrorResult

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 109 · function

```
EOnlineErrorResult FOnlineError::GetErrorResult() const
```

AST · строки 109–109

```
109 Возвращает Result
```

<a id="sym-550992"></a>

## FOnlineError::GetErrorMessage

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 110 · function

```
const FText & FOnlineError::GetErrorMessage() const
```

Границы Ctags · строки 110–110

```
110 Возвращает ErrorMessage
```

<a id="sym-550993"></a>

## FOnlineError::GetErrorRaw

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 111 · function

```
const FString & FOnlineError::GetErrorRaw() const
```

Границы Ctags · строки 111–111

```
111 Возвращает ErrorRaw
```

<a id="sym-550994"></a>

## FOnlineError::GetErrorCode

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 112 · function

```
const FString & FOnlineError::GetErrorCode() const
```

Границы Ctags · строки 112–112

```
112 Возвращает ErrorCode
```

<a id="sym-550995"></a>

## FOnlineError::WasSuccessful

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 113 · function

```
bool FOnlineError::WasSuccessful() const
```

AST · строки 113–113

```
113 Возвращает bSucceeded || Result == EOnlineErrorResult::Success
```

<a id="sym-550996"></a>

## FOnlineError::SetErrorRaw

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 116 · function

```
FOnlineError & FOnlineError::SetErrorRaw(const FString & Val)
```

Границы Ctags · строки 116–116

```
116 Записывает в ErrorRaw значение Val
116 Возвращает *this
```

<a id="sym-550997"></a>

## FOnlineError::GetGenericErrorCode

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 119 · prototype

```
UE_API const FString FOnlineError::GetGenericErrorCode()
```

[Разбор связанной реализации](symbols-0550.md#sym-549286)

Комментарий исходника

```
Code useful when all you have is raw error info from old APIs
```

<a id="sym-550998"></a>

## FOnlineError::GetErrorLegacy

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 122 · prototype

```
UE_API FString FOnlineError::GetErrorLegacy()
```

[Разбор связанной реализации](symbols-0550.md#sym-549293)

Комментарий исходника

```
prints out everything, need something like this!!!
```

<a id="sym-550999"></a>

## FOnlineError::ToLogString

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 124 · prototype

```
UE_API FString FOnlineError::ToLogString() const
```

[Разбор связанной реализации](symbols-0550.md#sym-549287)

Комментарий исходника

```
Call this if you want to log this out (will pick the best string representation)
```

<a id="sym-551000"></a>

## FOnlineError::operator ==

Plugins/Online/OnlineSubsystem/Source/Public/OnlineError.h, строка 126 · function

```
bool FOnlineError::operator ==(const FOnlineError & Other) const
```

AST · строки 126–129

```
128 Возвращает Result == Other.Result && ErrorCode == Other.ErrorCode
```

