# Записи 541001–542000

[По модулям](README.md) · [Предыдущий том](symbols-0541.md) · [Следующий том](symbols-0543.md)

<a id="sym-541001"></a>

## FSimpleTokenParser::ExpectToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.cpp, строка 367 · function

```
bool FSimpleTokenParser::ExpectToken(FSimpleToken & Token,TCHAR * Expected)
```

AST · строки 367–380

```
369 Если ( !GetToken( Token ) )
371   Возвращает false
374 Если ( !Token.Matches( Expected ) )
376   Возвращает false
379 Возвращает true
```

<a id="sym-541002"></a>

## FSimpleToken::FSimpleToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 52 · function

```
FSimpleToken::FSimpleToken()
```

Передаёт управление InitToken с аргументами  CPT_None . Сам вызов записан как отдельная инструкция.

AST · строки 52–52

```
52 Вызывает InitToken( CPT_None )
```

<a id="sym-541003"></a>

## FSimpleToken::InitToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 55 · function

```
void FSimpleToken::InitToken(EPropertyType InType)
```

AST · строки 55–63

```
57 Записывает в PropertyType значение InType
58 Записывает в TokenType значение TOKEN_None
59 Записывает в StartPos значение 0
60 Записывает в StartLine значение 0
61 Записывает в *Identifier значение 0
62 Вызывает FMemory::Memzero(String, sizeof(Identifier))
```

<a id="sym-541004"></a>

## FSimpleToken::Matches

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 64 · function

```
bool FSimpleToken::Matches(const TCHAR * Str,ESearchCase::Type SearchCase=ESearchCase::IgnoreCase) const
```

AST · строки 64–67

```
66 Возвращает ( TokenType==TOKEN_Identifier || TokenType==TOKEN_Symbol ) && ( ( SearchCase == ESearchCase::CaseSensitive ) ? !FCString::Strcmp( Identifier, Str ) : !FCString::Stricmp( Identifier, Str ) )
```

<a id="sym-541005"></a>

## FSimpleToken::StartsWith

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 68 · function

```
bool FSimpleToken::StartsWith(const TCHAR * Str,bool bCaseSensitive=false) const
```

AST · строки 68–72

```
70 Объявляет — const int32 StrLength = FCString::Strlen( Str );
71 Возвращает ( TokenType==TOKEN_Identifier || TokenType==TOKEN_Symbol ) && ( bCaseSensitive ? ( !FCString::Strncmp( Identifier, Str, StrLength ) ) : ( !FCString::Strnicmp( Identifier, Str, StrLength ) ) )
```

<a id="sym-541006"></a>

## FSimpleToken::IsBool

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 73 · function

```
bool FSimpleToken::IsBool() const
```

AST · строки 73–76

```
75 Возвращает PropertyType == CPT_Bool || PropertyType == CPT_Bool8 || PropertyType == CPT_Bool16 || PropertyType == CPT_Bool32 || PropertyType == CPT_Bool64
```

<a id="sym-541007"></a>

## FSimpleToken::SetConstInt

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 80 · function

```
void FSimpleToken::SetConstInt(int32 InInt)
```

AST · строки 80–85

```
82 Записывает в PropertyType значение CPT_Int
83 Записывает в Int значение InInt
84 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-541008"></a>

## FSimpleToken::SetConstBool

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 87 · function

```
void FSimpleToken::SetConstBool(bool InBool)
```

AST · строки 87–92

```
89 Записывает в PropertyType значение CPT_Bool
90 Записывает в NativeBool значение InBool
91 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-541009"></a>

## FSimpleToken::SetConstFloat

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 94 · function

```
void FSimpleToken::SetConstFloat(float InFloat)
```

AST · строки 94–99

```
96 Записывает в PropertyType значение CPT_Float
97 Записывает в Float значение InFloat
98 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-541010"></a>

## FSimpleToken::SetConstString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 101 · function

```
void FSimpleToken::SetConstString(TCHAR * InString,int32 MaxLength=MAX_STRING_CONST_SIZE)
```

AST · строки 101–110

```
103 Вызывает check(MaxLength>0)
104 Записывает в PropertyType значение CPT_String
105 Если ( InString != String )
107   Вызывает FCString::Strncpy( String, InString, MaxLength )
109 Записывает в TokenType значение TOKEN_Const
```

<a id="sym-541011"></a>

## FSimpleTokenParser::FSimpleTokenParser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 119 · prototype

```
FSimpleTokenParser::FSimpleTokenParser()
```

[Разбор связанной реализации](symbols-0541.md#sym-540991)

<a id="sym-541012"></a>

## FSimpleTokenParser::ResetParser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 121 · prototype

```
void FSimpleTokenParser::ResetParser(const TCHAR * SourceBuffer,int32 StartingLineNumber)
```

[Разбор связанной реализации](symbols-0541.md#sym-540992)

<a id="sym-541013"></a>

## FSimpleTokenParser::PeekChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 122 · prototype

```
TCHAR FSimpleTokenParser::PeekChar()
```

[Разбор связанной реализации](symbols-0541.md#sym-540994)

<a id="sym-541014"></a>

## FSimpleTokenParser::UngetChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 123 · prototype

```
void FSimpleTokenParser::UngetChar()
```

[Разбор связанной реализации](symbols-0541.md#sym-540995)

<a id="sym-541015"></a>

## FSimpleTokenParser::IsEOL

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 124 · prototype

```
bool FSimpleTokenParser::IsEOL(TCHAR c)
```

[Разбор связанной реализации](symbols-0541.md#sym-540996)

<a id="sym-541016"></a>

## FSimpleTokenParser::IsWhitespace

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 125 · prototype

```
bool FSimpleTokenParser::IsWhitespace(TCHAR c)
```

[Разбор связанной реализации](symbols-0541.md#sym-540997)

<a id="sym-541017"></a>

## FSimpleTokenParser::GetChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 126 · prototype

```
TCHAR FSimpleTokenParser::GetChar(bool bLiteral=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-540998)

<a id="sym-541018"></a>

## FSimpleTokenParser::GetLeadingChar

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 127 · prototype

```
TCHAR FSimpleTokenParser::GetLeadingChar()
```

[Разбор связанной реализации](symbols-0541.md#sym-540999)

<a id="sym-541019"></a>

## FSimpleTokenParser::ClearComment

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 128 · prototype

```
void FSimpleTokenParser::ClearComment()
```

[Разбор связанной реализации](symbols-0541.md#sym-540993)

<a id="sym-541020"></a>

## FSimpleTokenParser::GetToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 129 · prototype

```
bool FSimpleTokenParser::GetToken(FSimpleToken & Token,bool bNoConsts=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-541000)

<a id="sym-541021"></a>

## FSimpleTokenParser::ExpectToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/SimpleTokenParser.h, строка 130 · prototype

```
bool FSimpleTokenParser::ExpectToken(FSimpleToken & Token,TCHAR * Expected)
```

[Разбор связанной реализации](symbols-0542.md#sym-541001)

<a id="sym-541022"></a>

## FVoicePacketGDK::FVoicePacketGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.cpp, строка 10 · function

```
FVoicePacketGDK::FVoicePacketGDK(const FVoicePacketGDK & Other)
```

AST · строки 10–22

```
11 Инициализирует — : FVoicePacket(Other) , Sender(Other.Sender) , TargetList(Other.TargetList) , Length(Other.Length) , PacketIndex(Other.PacketIndex) , bIsReliable(Other.bIsReliable)
19 Вызывает Buffer.Empty(Other.Length)
20 Вызывает Buffer.AddUninitialized(Other.Length)
21 Вызывает FMemory::Memcpy(Buffer.GetData(), Other.Buffer.GetData(), Other.Length)
```

<a id="sym-541023"></a>

## FVoicePacketGDK::GetTotalPacketSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.cpp, строка 24 · function

```
uint16 FVoicePacketGDK::GetTotalPacketSize()
```

AST · строки 24–32

```
26 Объявляет — uint16 TargetListSize = sizeof(uint8);
27 Перебор — for (const FUniqueNetIdRef& Target : TargetList)
29   Обновляет TargetListSize операцией += с Target->GetSize()
31 Возвращает sizeof(bIsReliable) + TargetListSize + Sender->GetSize() + sizeof(Length) + Length + sizeof(PacketIndex)
```

<a id="sym-541024"></a>

## FVoicePacketGDK::GetBufferSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.cpp, строка 34 · function

```
uint16 FVoicePacketGDK::GetBufferSize()
```

AST · строки 34–37

```
36 Возвращает Length
```

<a id="sym-541025"></a>

## FVoicePacketGDK::GetSender

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.cpp, строка 39 · function

```
FUniqueNetIdPtr FVoicePacketGDK::GetSender()
```

AST · строки 39–42

```
41 Возвращает Sender
```

<a id="sym-541026"></a>

## FVoicePacketGDK::Serialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.cpp, строка 44 · function

```
void FVoicePacketGDK::Serialize(FArchive & Ar)
```

AST · строки 44–106

```
47 Если (Ar.IsLoading())
49   Операция — Ar << bIsReliable
51   Объявляет — FString SenderUID;
52   Операция — Ar << SenderUID
53   Записывает в Sender значение FUniqueNetIdGDK::Create(MoveTemp(SenderUID))
55   Объявляет — uint8 TargetLength;
56   Операция — Ar << TargetLength
57   Цикл — for (uint8 Index = 0u; Index < TargetLength; ++Index)
59     Объявляет — FString TargetUID;
60     Операция — Ar << TargetUID
61     Вызывает TargetList.Emplace(FUniqueNetIdGDK::Create(MoveTemp(TargetUID)))
64   Операция — Ar << Length
67   Вызывает check(Length <= MAX_VOICE_DATA_SIZE)
70   Вызывает Buffer.Empty(Length)
71   Вызывает Buffer.AddUninitialized(Length)
73   Вызывает Ar.Serialize(Buffer.GetData(), Length)
75   Операция — Ar << PacketIndex
77 Иначе
79   Операция — Ar << bIsReliable
81   Объявляет — FString SenderString = Sender->ToString();
82   Операция — Ar << SenderString
85   Объявляет — uint32 TargetLength32 = TargetList.Num();
88   Вызывает check(TargetLength32 <= TNumericLimits<uint8>::Max())
91   Объявляет — uint8 TargetLength = static_cast<uint8>(TargetLength32);
92   Операция — Ar << TargetLength
93   Перебор — for (const FUniqueNetIdRef& Target : TargetList)
95     Объявляет — FString TargetString = Target->ToString();
96     Операция — Ar << TargetString
99   Операция — Ar << Length
102   Вызывает Ar.Serialize(Buffer.GetData(), Length)
104   Операция — Ar << PacketIndex
```

<a id="sym-541027"></a>

## FVoicePacketGDK::FVoicePacketGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 28 · function

```
FVoicePacketGDK::FVoicePacketGDK()
```

AST · строки 28–34

```
29 Инициализирует — : Length(0u) , PacketIndex(0u) , bIsReliable(false)
33 Вызывает Buffer.Empty(MAX_VOICE_DATA_SIZE)
```

<a id="sym-541028"></a>

## FVoicePacketGDK::~FVoicePacketGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 37 · prototype

```
FVoicePacketGDK::~FVoicePacketGDK()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541029"></a>

## FVoicePacketGDK::FVoicePacketGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 45 · prototype

```
FVoicePacketGDK::FVoicePacketGDK(const FVoicePacketGDK & Other)
```

[Разбор связанной реализации](symbols-0542.md#sym-541022)

Комментарий исходника

```
Copies another packet and inits the ref count

@param Other packet to copy
@param InRefCount the starting ref count to use
```

<a id="sym-541030"></a>

## FVoicePacketGDK::GetTotalPacketSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 48 · prototype

```
uint16 FVoicePacketGDK::GetTotalPacketSize()
```

[Разбор связанной реализации](symbols-0542.md#sym-541023)

Комментарий исходника

```
Returns the amount of space this packet will consume in a buffer
```

<a id="sym-541031"></a>

## FVoicePacketGDK::GetBufferSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 51 · prototype

```
uint16 FVoicePacketGDK::GetBufferSize()
```

[Разбор связанной реализации](symbols-0542.md#sym-541024)

Комментарий исходника

```
@return the amount of space used by the internal voice buffer
```

<a id="sym-541032"></a>

## FVoicePacketGDK::GetSender

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 54 · prototype

```
FUniqueNetIdPtr FVoicePacketGDK::GetSender()
```

[Разбор связанной реализации](symbols-0542.md#sym-541025)

Комментарий исходника

```
@return the sender of this voice packet
```

<a id="sym-541033"></a>

## FVoicePacketGDK::IsReliable

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 56 · function

```
bool FVoicePacketGDK::IsReliable()
```

AST · строки 56–56

```
56 Возвращает bIsReliable
```

<a id="sym-541034"></a>

## FVoicePacketGDK::Serialize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Private/VoicePacketGDK.h, строка 63 · prototype

```
void FVoicePacketGDK::Serialize(class FArchive & Ar)
```

[Разбор связанной реализации](symbols-0542.md#sym-541026)

Комментарий исходника

```
Serialize the voice packet data to a buffer

@param Ar buffer to write into
```

<a id="sym-541035"></a>

## OnlineIdentityGDK::Errors::HResultError

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 21 · function

```
FOnlineError OnlineIdentityGDK::Errors::HResultError(int32 InCode)
```

AST · строки 21–21

```
21 Возвращает ONLINE_ERROR(EOnlineErrorResult::FailExtended, FString::Printf(TEXT("0x%08X"), InCode))
```

<a id="sym-541036"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 33 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnPIEUsersRefreshed)
```

Явное объявление · строки 33–33

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPIEUsersRefreshed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-541037"></a>

## FOnlineIdentityGDK::~FOnlineIdentityGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 54 · prototype

```
FOnlineIdentityGDK::~FOnlineIdentityGDK()
```

[Разбор связанной реализации](symbols-0540.md#sym-539767)

<a id="sym-541038"></a>

## FOnlineIdentityGDK::Login

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 58 · prototype

```
bool FOnlineIdentityGDK::Login(int32 LocalUserNum,const FOnlineAccountCredentials & AccountCredentials)
```

[Разбор связанной реализации](symbols-0540.md#sym-539770)

<a id="sym-541039"></a>

## FOnlineIdentityGDK::Logout

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 59 · prototype

```
bool FOnlineIdentityGDK::Logout(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0540.md#sym-539772)

<a id="sym-541040"></a>

## FOnlineIdentityGDK::AutoLogin

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 60 · prototype

```
bool FOnlineIdentityGDK::AutoLogin(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0540.md#sym-539773)

<a id="sym-541041"></a>

## FOnlineIdentityGDK::GetUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 61 · prototype

```
TSharedPtr<FUserOnlineAccount> FOnlineIdentityGDK::GetUserAccount(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539768)

<a id="sym-541042"></a>

## FOnlineIdentityGDK::GetAllUserAccounts

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 62 · prototype

```
TArray<TSharedPtr<FUserOnlineAccount>> FOnlineIdentityGDK::GetAllUserAccounts() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539769)

<a id="sym-541043"></a>

## FOnlineIdentityGDK::GetUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 63 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGDK::GetUniquePlayerId(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539776)

<a id="sym-541044"></a>

## FOnlineIdentityGDK::CreateUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 65 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGDK::CreateUniquePlayerId(uint8 * Bytes,int32 Size)
```

[Разбор связанной реализации](symbols-0540.md#sym-539777)

Комментарий исходника

```
virtual FUniqueNetIdPtr GetSponsorUniquePlayerId(int32 LocalUserNum) const override;
```

<a id="sym-541045"></a>

## FOnlineIdentityGDK::CreateUniquePlayerId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 66 · prototype

```
FUniqueNetIdPtr FOnlineIdentityGDK::CreateUniquePlayerId(const FString & Str)
```

[Разбор связанной реализации](symbols-0540.md#sym-539778)

<a id="sym-541046"></a>

## FOnlineIdentityGDK::GetLoginStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 67 · prototype

```
ELoginStatus::Type FOnlineIdentityGDK::GetLoginStatus(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539774)

<a id="sym-541047"></a>

## FOnlineIdentityGDK::GetLoginStatus

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 68 · prototype

```
ELoginStatus::Type FOnlineIdentityGDK::GetLoginStatus(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539775)

<a id="sym-541048"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 69 · prototype

```
FString FOnlineIdentityGDK::GetPlayerNickname(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539779)

<a id="sym-541049"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 70 · prototype

```
FString FOnlineIdentityGDK::GetPlayerNickname(const FUniqueNetId & UserId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539780)

<a id="sym-541050"></a>

## FOnlineIdentityGDK::GetAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 71 · prototype

```
FString FOnlineIdentityGDK::GetAuthToken(int32 LocalUserNum) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539782)

<a id="sym-541051"></a>

## FOnlineIdentityGDK::RevokeAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 72 · prototype

```
void FOnlineIdentityGDK::RevokeAuthToken(const FUniqueNetId & UserId,const FOnRevokeAuthTokenCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0540.md#sym-539783)

<a id="sym-541052"></a>

## FOnlineIdentityGDK::GetUserPrivilege

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 73 · prototype

```
void FOnlineIdentityGDK::GetUserPrivilege(const FUniqueNetId & UserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate,EShowPrivilegeResolveUI ShowResolveUI=EShowPrivilegeResolveUI::Default)
```

[Разбор связанной реализации](symbols-0540.md#sym-539799)

<a id="sym-541053"></a>

## FOnlineIdentityGDK::GetPlatformUserIdFromUniqueNetId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 74 · prototype

```
FPlatformUserId FOnlineIdentityGDK::GetPlatformUserIdFromUniqueNetId(const FUniqueNetId & UniqueNetId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539800)

<a id="sym-541054"></a>

## FOnlineIdentityGDK::GetAuthType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 75 · prototype

```
FString FOnlineIdentityGDK::GetAuthType() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539801)

<a id="sym-541055"></a>

## FOnlineIdentityGDK::GetLinkedAccountAuthToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 76 · prototype

```
void FOnlineIdentityGDK::GetLinkedAccountAuthToken(int32 LocalUserNum,const FString & TokenType,const FOnGetLinkedAccountAuthTokenCompleteDelegate & Delegate) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539802)

<a id="sym-541056"></a>

## FOnlineIdentityGDK::SetUserXSTSToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 81 · prototype

```
void FOnlineIdentityGDK::SetUserXSTSToken(FGDKUserHandle User,const FString & AuthToken)
```

[Разбор связанной реализации](symbols-0540.md#sym-539793)

Комментарий исходника

```
Sets a user's XSTS token (adding the user to the internal map if they're not already in it)
```

<a id="sym-541057"></a>

## FOnlineIdentityGDK::ResolvePrivilegeWithUIComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 83 · prototype

```
void FOnlineIdentityGDK::ResolvePrivilegeWithUIComplete(bool bWasSuccessful,const FUniqueNetIdGDKRef GDKUserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-541058"></a>

## FOnlineIdentityGDK::CheckForGDKPackageUpdate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 84 · prototype

```
void FOnlineIdentityGDK::CheckForGDKPackageUpdate(XUserPrivilegeDenyReason DenyReason,const FUniqueNetIdGDKRef & GDKUserId,EUserPrivileges::Type Privilege,const FOnGetUserPrivilegeCompleteDelegate & Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-541059"></a>

## FOnlineIdentityGDK::PatchCheckCompletion

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 85 · prototype

```
void FOnlineIdentityGDK::PatchCheckCompletion(const FOnlineError & ErrorResult,const TOptional<ECheckForPackageUpdateResult> OptionalPatchCheckResult,const FUniqueNetIdGDKRef GDKUserId,EUserPrivileges::Type Privilege,XUserPrivilegeDenyReason DenyReason,const FOnGetUserPrivilegeCompleteDelegate Delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-541060"></a>

## FOnlineIdentityGDK::GetPrivilegeCheckDelay

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 87 · function

```
float FOnlineIdentityGDK::GetPrivilegeCheckDelay()
```

AST · строки 87–87

```
87 Возвращает PendingPrivilegeCheckDelay
```

<a id="sym-541061"></a>

## FOnlineIdentityGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 88 · prototype

```
void FOnlineIdentityGDK::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0540.md#sym-539810)

<a id="sym-541062"></a>

## FOnlineIdentityGDK::DEFINE_ONLINE_DELEGATE

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 91 · prototype

```
FOnlineIdentityGDK::DEFINE_ONLINE_DELEGATE(OnPIEUsersRefreshed)
```

[Одноимённые определения макроса](macros.md#macro-432)

<a id="sym-541063"></a>

## FOnlineIdentityGDK::HookGDKEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 100 · prototype

```
void FOnlineIdentityGDK::HookGDKEvents()
```

[Разбор связанной реализации](symbols-0540.md#sym-539797)

Комментарий исходника

```
Sets up event handlers for Xbox system events about users changing so that the
user cache is updated accordingly
```

<a id="sym-541064"></a>

## FOnlineIdentityGDK::UnhookGDKEvents

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 105 · prototype

```
void FOnlineIdentityGDK::UnhookGDKEvents()
```

[Разбор связанной реализации](symbols-0540.md#sym-539798)

Комментарий исходника

```
Removes the event handlers that were set up in HookGDKEvents()
```

<a id="sym-541065"></a>

## FOnlineIdentityGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 110 · prototype

```
void FOnlineIdentityGDK::HandleAppResume()
```

[Разбор связанной реализации](symbols-0540.md#sym-539794)

Комментарий исходника

```
Delegate called when app resumes from suspend.
```

<a id="sym-541066"></a>

## FOnlineIdentityGDK::GetUserForUniqueNetId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 120 · prototype

```
FGDKUserHandle FOnlineIdentityGDK::GetUserForUniqueNetId(const FUniqueNetIdGDK & UniqueId) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539785)

Комментарий исходника

```
Searches the cache of Users for one that matches the UniqueId and returns it if found.

@param UniqueId The unique net id to look for.
@return A FGDKUserHandle* matching UniqueId if found, nullptr if a user was not found.
```

<a id="sym-541067"></a>

## FOnlineIdentityGDK::GetUserForPlatformUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 129 · prototype

```
FGDKUserHandle FOnlineIdentityGDK::GetUserForPlatformUserId(int32 ControllerIndex) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539786)

Комментарий исходника

```
Helper method to translate Controller Index request to User

@param ControllerIndex the controller index to use

@return The FGDKUserHandle* associated with the controller index, or nullptr if no users are found
```

<a id="sym-541068"></a>

## FOnlineIdentityGDK::GetPlatformUserIdFromGDKUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 138 · prototype

```
FPlatformUserId FOnlineIdentityGDK::GetPlatformUserIdFromGDKUser(FGDKUserHandle InUser) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539787)

Комментарий исходника

```
Helper method to translate an GDK User to PlatformUserId

@param InUser the user to look up

@return The platform user id associated with the user, or PLATFORMUSERID_NONE if not found.
```

<a id="sym-541069"></a>

## FOnlineIdentityGDK::GetPlayerNickname

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 147 · prototype

```
FString FOnlineIdentityGDK::GetPlayerNickname(const FGDKUserHandle RequestedUser) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539781)

Комментарий исходника

```
Helper method to get a player's nickname from an FGDKUserHandle 

@param RequestedUser the user to look up

@return The platform user id associated with the user, or PLATFORMUSERID_NONE if not found.
```

<a id="sym-541070"></a>

## FOnlineIdentityGDK::RefreshGamepadsAndUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 158 · prototype

```
void FOnlineIdentityGDK::RefreshGamepadsAndUsers()
```

[Разбор связанной реализации](symbols-0540.md#sym-539791)

Комментарий исходника

```
Refresh cached Gamepads and Users when GDK events fire
```

<a id="sym-541071"></a>

## FOnlineIdentityGDK::GetCachedUsers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 166 · prototype

```
TArray<FGDKUserHandle> & FOnlineIdentityGDK::GetCachedUsers()
```

[Разбор связанной реализации](symbols-0540.md#sym-539788)

Комментарий исходника

```
Windows::Foundation::Collections::IVectorView<FGDKUserHandle*>^ GetCachedUsers() const;
```

<a id="sym-541072"></a>

## FOnlineIdentityGDK::OnEngineInitComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 172 · prototype

```
void FOnlineIdentityGDK::OnEngineInitComplete()
```

[Разбор связанной реализации](symbols-0540.md#sym-539795)

Комментарий исходника

```
Hook into engine initialization completion to add input delegates
```

<a id="sym-541073"></a>

## FOnlineIdentityGDK::OnPostPIEStarted

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 178 · prototype

```
void FOnlineIdentityGDK::OnPostPIEStarted(bool bIsSimulatingInEditor)
```

[Разбор связанной реализации](symbols-0540.md#sym-539796)

Комментарий исходника

```
Hook into the editor's post PIE started event
```

<a id="sym-541074"></a>

## FOnlineIdentityGDK::AddUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 182 · prototype

```
bool FOnlineIdentityGDK::AddUserAccount(FGDKUserHandle InUser)
```

[Разбор связанной реализации](symbols-0540.md#sym-539789)

Комментарий исходника

```
Create an FUserOnlineAccount for a GDK User
```

<a id="sym-541075"></a>

## FOnlineIdentityGDK::RemoveUserAccount

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 185 · prototype

```
bool FOnlineIdentityGDK::RemoveUserAccount(FGDKUserHandle InUser)
```

[Разбор связанной реализации](symbols-0540.md#sym-539790)

Комментарий исходника

```
Remove an FUserOnlineAccount for a GDK User
```

<a id="sym-541076"></a>

## FOnlineIdentityGDK::OnUserAdded

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 192 · prototype

```
void FOnlineIdentityGDK::OnUserAdded(FGDKUserHandle InUserAdded)
```

[Разбор связанной реализации](symbols-0540.md#sym-539804)

Комментарий исходника

```
Delegate fired when the input system adds a new user

@param InUserAdded pointer to GDK user added to the system
```

<a id="sym-541077"></a>

## FOnlineIdentityGDK::OnUserRemoved

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 199 · prototype

```
void FOnlineIdentityGDK::OnUserRemoved(FGDKUserHandle InUserRemoved)
```

[Разбор связанной реализации](symbols-0540.md#sym-539805)

Комментарий исходника

```
Delegate fired when the input system adds a new user

@param InUserRemoved pointer to GDK user removed from the system
```

<a id="sym-541078"></a>

## FOnlineIdentityGDK::OnInputDeviceConnectionChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 208 · prototype

```
void FOnlineIdentityGDK::OnInputDeviceConnectionChange(EInputDeviceConnectionState NewConnectionState,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539806)

Комментарий исходника

```
Callback for handling an Input Device's connection state change.

@param NewConnectionState	The new connection state of this device
@param FPlatformUserId		The User ID whose input device has changed
@param FInputDeviceId		The Input Device ID that has changed connection
```

<a id="sym-541079"></a>

## FOnlineIdentityGDK::OnInputDevicePairingChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 219 · prototype

```
void FOnlineIdentityGDK::OnInputDevicePairingChange(FInputDeviceId InputDeviceId,FPlatformUserId NewUserPlatformId,FPlatformUserId OldUserPlatformId)
```

[Разбор связанной реализации](symbols-0540.md#sym-539807)

Комментарий исходника

```
Delegate fired when the input system notes a controller pairing change
Can be multiple firings for one "action"  (olduser->null) then (null->newuser)
User can be the same user (when connecting the USB cable for instance)

@param FInputDeviceId	Input device ID
@param FPlatformUserId	The NewUserPlatformId
@param FPlatformUserId	The OldUserPlatformId
```

<a id="sym-541080"></a>

## FOnlineIdentityGDK::OnReputationQueryComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 227 · prototype

```
void FOnlineIdentityGDK::OnReputationQueryComplete(const TUniqueNetIdMap<bool> & UserIsBadMap)
```

[Разбор связанной реализации](symbols-0540.md#sym-539792)

Комментарий исходника

```
Callback for querying the bOverallReputationIsBad state for our local users.
If the user's bool is true, they are considered a bad user.

@param UserIsBadMap A Map of GDK net ids to a bool if they are bad or not
```

<a id="sym-541081"></a>

## FUserOnlineAccountGDK::GetAccessToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 269 · prototype

```
FString FUserOnlineAccountGDK::GetAccessToken() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539811)

Комментарий исходника

```
@return Access token which is provided to user once authenticated by the online service
```

<a id="sym-541082"></a>

## FUserOnlineAccountGDK::GetAuthAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 273 · prototype

```
bool FUserOnlineAccountGDK::GetAuthAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539815)

Комментарий исходника

```
@return Any additional auth data associated with a registered user
```

<a id="sym-541083"></a>

## FUserOnlineAccountGDK::SetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 277 · prototype

```
bool FUserOnlineAccountGDK::SetUserAttribute(const FString & AttrName,const FString & AttrValue)
```

[Разбор связанной реализации](symbols-0540.md#sym-539816)

Комментарий исходника

```
@return True, if the data has been changed
```

<a id="sym-541084"></a>

## FUserOnlineAccountGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 281 · prototype

```
FUniqueNetIdRef FUserOnlineAccountGDK::GetUserId() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539817)

Комментарий исходника

```
Id associated with the user account provided by the online service during registration
```

<a id="sym-541085"></a>

## FUserOnlineAccountGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 283 · prototype

```
FString FUserOnlineAccountGDK::GetRealName() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539818)

Комментарий исходника

```
Real name for the user if known
```

<a id="sym-541086"></a>

## FUserOnlineAccountGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 285 · prototype

```
FString FUserOnlineAccountGDK::GetDisplayName(const FString & Platform=FString ()) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539819)

Комментарий исходника

```
Nickname of the user if known
```

<a id="sym-541087"></a>

## FUserOnlineAccountGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 287 · prototype

```
bool FUserOnlineAccountGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

[Разбор связанной реализации](symbols-0540.md#sym-539820)

Комментарий исходника

```
Additional user data associated with a registered user
```

<a id="sym-541088"></a>

## FUserOnlineAccountGDK::SetAccessToken

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 289 · prototype

```
void FUserOnlineAccountGDK::SetAccessToken(const FString & AuthToken)
```

[Разбор связанной реализации](symbols-0540.md#sym-539812)

Комментарий исходника

```
Sets the user's access token, used to verify their authentication
```

<a id="sym-541089"></a>

## FUserOnlineAccountGDK::SetBadReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 292 · prototype

```
void FUserOnlineAccountGDK::SetBadReputation(const bool bIsBadReputation)
```

[Разбор связанной реализации](symbols-0540.md#sym-539813)

Комментарий исходника

```
Set if this user has bad reputation or not
```

<a id="sym-541090"></a>

## FUserOnlineAccountGDK::GetIsBadReputation

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 295 · prototype

```
TOptional<bool> FUserOnlineAccountGDK::GetIsBadReputation() const
```

[Разбор связанной реализации](symbols-0540.md#sym-539814)

Комментарий исходника

```
Check if this user has their reputation state set, and if so, what the value is
```

<a id="sym-541091"></a>

## FUserOnlineAccountGDK::GetUserHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 297 · function

```
FGDKUserHandle FUserOnlineAccountGDK::GetUserHandle()
```

AST · строки 297–297

```
297 Возвращает UserData
```

<a id="sym-541092"></a>

## FUserOnlineAccountGDK::FUserOnlineAccountGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 302 · function

```
FUserOnlineAccountGDK::FUserOnlineAccountGDK(FGDKUserHandle InUser,TSharedPtr<FOnlineIdentityGDK> InIdentityInterface)
```

AST · строки 302–313

```
303 Инициализирует — : UserData(InUser) , IdentityInterfaceWeakPtr(InIdentityInterface)
306 Объявляет — uint64 GDKUserId;
307 Вызывает ensure(SUCCEEDED(XUserGetId(InUser, &GDKUserId)))
308 Записывает в UserId значение FUniqueNetIdGDK::Create(GDKUserId)
312 Вызывает UserAttributes.Emplace(USER_ATTR_ID, UserId->ToString())
```

<a id="sym-541093"></a>

## FUserOnlineAccountGDK::~FUserOnlineAccountGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineIdentityInterfaceGDK.h, строка 318 · prototype

```
FUserOnlineAccountGDK::~FUserOnlineAccountGDK()
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541094"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 46 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDTLSCertificateReceived,FGuid,const TArray<uint8>)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDTLSCertificateReceived,FGuid,const TArray<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541095"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 51 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnNetworkRequestDTLSCertificate,FGuid,const FOnDTLSCertificateReceived)
```

Явное объявление · строки 51–51

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNetworkRequestDTLSCertificate,FGuid,const FOnDTLSCertificateReceived). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541096"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 56 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnNetworkGeneratedDTLSCertificate,FGuid,const TArray<uint8>)
```

Явное объявление · строки 56–56

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnNetworkGeneratedDTLSCertificate,FGuid,const TArray<uint8>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541097"></a>

## UserContextWrapper::UserContextWrapper

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 67 · function

```
UserContextWrapper::UserContextWrapper(TWeakPtr<FOnlineSubsystemGDK,ESPMode::ThreadSafe> InSys,uint64 InUserId)
```

AST · строки 67–71

```
69 Записывает в Sys значение InSys
70 Записывает в UserId значение InUserId
```

<a id="sym-541098"></a>

## FOnlineSubsystemGDK::GetSessionInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 89 · prototype

```
UE_API IOnlineSessionPtr FOnlineSubsystemGDK::GetSessionInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540693)

Комментарий исходника

```
IOnlineSubsystem
```

<a id="sym-541099"></a>

## FOnlineSubsystemGDK::GetFriendsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 90 · prototype

```
UE_API IOnlineFriendsPtr FOnlineSubsystemGDK::GetFriendsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540694)

<a id="sym-541100"></a>

## FOnlineSubsystemGDK::GetMessageSanitizer

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 91 · prototype

```
UE_API IMessageSanitizerPtr FOnlineSubsystemGDK::GetMessageSanitizer(int32 LocalUserNum,FString & OutAuthTypeToExclude) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540695)

<a id="sym-541101"></a>

## FOnlineSubsystemGDK::GetPartyInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 92 · prototype

```
UE_API IOnlinePartyPtr FOnlineSubsystemGDK::GetPartyInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540696)

<a id="sym-541102"></a>

## FOnlineSubsystemGDK::GetGroupsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 93 · prototype

```
UE_API IOnlineGroupsPtr FOnlineSubsystemGDK::GetGroupsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540697)

<a id="sym-541103"></a>

## FOnlineSubsystemGDK::GetSharedCloudInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 94 · prototype

```
UE_API IOnlineSharedCloudPtr FOnlineSubsystemGDK::GetSharedCloudInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540698)

<a id="sym-541104"></a>

## FOnlineSubsystemGDK::GetUserCloudInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 95 · prototype

```
UE_API IOnlineUserCloudPtr FOnlineSubsystemGDK::GetUserCloudInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540699)

<a id="sym-541105"></a>

## FOnlineSubsystemGDK::GetEntitlementsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 96 · prototype

```
UE_API IOnlineEntitlementsPtr FOnlineSubsystemGDK::GetEntitlementsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540700)

<a id="sym-541106"></a>

## FOnlineSubsystemGDK::GetLeaderboardsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 97 · prototype

```
UE_API IOnlineLeaderboardsPtr FOnlineSubsystemGDK::GetLeaderboardsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540701)

<a id="sym-541107"></a>

## FOnlineSubsystemGDK::GetVoiceInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 98 · prototype

```
UE_API IOnlineVoicePtr FOnlineSubsystemGDK::GetVoiceInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540702)

<a id="sym-541108"></a>

## FOnlineSubsystemGDK::GetExternalUIInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 99 · prototype

```
UE_API IOnlineExternalUIPtr FOnlineSubsystemGDK::GetExternalUIInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540703)

<a id="sym-541109"></a>

## FOnlineSubsystemGDK::GetTimeInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 100 · prototype

```
UE_API IOnlineTimePtr FOnlineSubsystemGDK::GetTimeInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540704)

<a id="sym-541110"></a>

## FOnlineSubsystemGDK::GetIdentityInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 101 · prototype

```
UE_API IOnlineIdentityPtr FOnlineSubsystemGDK::GetIdentityInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540705)

<a id="sym-541111"></a>

## FOnlineSubsystemGDK::GetTitleFileInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 102 · prototype

```
UE_API IOnlineTitleFilePtr FOnlineSubsystemGDK::GetTitleFileInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540706)

<a id="sym-541112"></a>

## FOnlineSubsystemGDK::GetStoreV2Interface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 103 · prototype

```
UE_API IOnlineStoreV2Ptr FOnlineSubsystemGDK::GetStoreV2Interface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540707)

<a id="sym-541113"></a>

## FOnlineSubsystemGDK::GetPurchaseInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 104 · prototype

```
UE_API IOnlinePurchasePtr FOnlineSubsystemGDK::GetPurchaseInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540708)

<a id="sym-541114"></a>

## FOnlineSubsystemGDK::GetEventsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 105 · prototype

```
UE_API IOnlineEventsPtr FOnlineSubsystemGDK::GetEventsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540709)

<a id="sym-541115"></a>

## FOnlineSubsystemGDK::GetAchievementsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 106 · prototype

```
UE_API IOnlineAchievementsPtr FOnlineSubsystemGDK::GetAchievementsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540710)

<a id="sym-541116"></a>

## FOnlineSubsystemGDK::GetSharingInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 107 · prototype

```
UE_API IOnlineSharingPtr FOnlineSubsystemGDK::GetSharingInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540711)

<a id="sym-541117"></a>

## FOnlineSubsystemGDK::GetUserInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 108 · prototype

```
UE_API IOnlineUserPtr FOnlineSubsystemGDK::GetUserInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540712)

<a id="sym-541118"></a>

## FOnlineSubsystemGDK::GetMessageInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 109 · prototype

```
UE_API IOnlineMessagePtr FOnlineSubsystemGDK::GetMessageInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540713)

<a id="sym-541119"></a>

## FOnlineSubsystemGDK::GetPresenceInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 110 · prototype

```
UE_API IOnlinePresencePtr FOnlineSubsystemGDK::GetPresenceInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540714)

<a id="sym-541120"></a>

## FOnlineSubsystemGDK::GetChatInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 111 · prototype

```
UE_API IOnlineChatPtr FOnlineSubsystemGDK::GetChatInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540715)

<a id="sym-541121"></a>

## FOnlineSubsystemGDK::GetStatsInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 112 · prototype

```
UE_API IOnlineStatsPtr FOnlineSubsystemGDK::GetStatsInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540716)

<a id="sym-541122"></a>

## FOnlineSubsystemGDK::GetTurnBasedInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 113 · prototype

```
UE_API IOnlineTurnBasedPtr FOnlineSubsystemGDK::GetTurnBasedInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540717)

<a id="sym-541123"></a>

## FOnlineSubsystemGDK::GetMatchmakingInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 114 · prototype

```
UE_API FOnlineMatchmakingInterfaceGDKPtr FOnlineSubsystemGDK::GetMatchmakingInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540718)

<a id="sym-541124"></a>

## FOnlineSubsystemGDK::GetTournamentInterface

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 115 · prototype

```
UE_API IOnlineTournamentPtr FOnlineSubsystemGDK::GetTournamentInterface() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540719)

<a id="sym-541125"></a>

## FOnlineSubsystemGDK::GetOnlineEnvironment

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 117 · prototype

```
UE_API EOnlineEnvironment::Type FOnlineSubsystemGDK::GetOnlineEnvironment() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540792)

<a id="sym-541126"></a>

## FOnlineSubsystemGDK::GetSessionInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 120 · function

```
FOnlineSessionGDKPtr FOnlineSubsystemGDK::GetSessionInterfaceGDK() const
```

AST · строки 120–120

```
120 Возвращает SessionInterface
```

<a id="sym-541127"></a>

## FOnlineSubsystemGDK::GetIdentityGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 121 · function

```
FOnlineIdentityGDKPtr FOnlineSubsystemGDK::GetIdentityGDK() const
```

AST · строки 121–121

```
121 Возвращает IdentityInterface
```

<a id="sym-541128"></a>

## FOnlineSubsystemGDK::GetStoreGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 122 · function

```
FOnlineStoreGDKPtr FOnlineSubsystemGDK::GetStoreGDK() const
```

AST · строки 122–122

```
122 Возвращает StoreInterface
```

<a id="sym-541129"></a>

## FOnlineSubsystemGDK::GetPurchaseGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 123 · function

```
FOnlinePurchaseGDKPtr FOnlineSubsystemGDK::GetPurchaseGDK() const
```

AST · строки 123–123

```
123 Возвращает PurchaseInterface
```

<a id="sym-541130"></a>

## FOnlineSubsystemGDK::GetPresenceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 124 · function

```
FOnlinePresenceGDKPtr FOnlineSubsystemGDK::GetPresenceGDK() const
```

AST · строки 124–124

```
124 Возвращает PresenceInterface
```

<a id="sym-541131"></a>

## FOnlineSubsystemGDK::GetLeaderboardsInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 125 · function

```
FOnlineLeaderboardsGDKPtr FOnlineSubsystemGDK::GetLeaderboardsInterfaceGDK() const
```

AST · строки 125–125

```
125 Возвращает LeaderboardsInterface
```

<a id="sym-541132"></a>

## FOnlineSubsystemGDK::GetMatchmakingInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 126 · function

```
FOnlineMatchmakingInterfaceGDKPtr FOnlineSubsystemGDK::GetMatchmakingInterfaceGDK() const
```

AST · строки 126–126

```
126 Возвращает MatchmakingInterfaceGDK
```

<a id="sym-541133"></a>

## FOnlineSubsystemGDK::GetSessionMessageRouter

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 127 · function

```
FSessionMessageRouterPtr FOnlineSubsystemGDK::GetSessionMessageRouter() const
```

AST · строки 127–127

```
127 Возвращает SessionMessageRouterInterface
```

<a id="sym-541134"></a>

## FOnlineSubsystemGDK::GetFriendsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 128 · function

```
FOnlineFriendsGDKPtr FOnlineSubsystemGDK::GetFriendsGDK() const
```

AST · строки 128–128

```
128 Возвращает FriendInterface
```

<a id="sym-541135"></a>

## FOnlineSubsystemGDK::GetUsersGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 129 · function

```
FOnlineUserGDKPtr FOnlineSubsystemGDK::GetUsersGDK() const
```

AST · строки 129–129

```
129 Возвращает UserInterface
```

<a id="sym-541136"></a>

## FOnlineSubsystemGDK::GetStatsGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 130 · function

```
FOnlineStatsGDKPtr FOnlineSubsystemGDK::GetStatsGDK() const
```

AST · строки 130–130

```
130 Возвращает StatsInterface
```

<a id="sym-541137"></a>

## FOnlineSubsystemGDK::GetAchievementsInterfaceGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 131 · function

```
FOnlineAchievementsGDKPtr FOnlineSubsystemGDK::GetAchievementsInterfaceGDK() const
```

AST · строки 131–131

```
131 Возвращает AchievementInterface
```

<a id="sym-541138"></a>

## FOnlineSubsystemGDK::Init

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 133 · prototype

```
UE_API bool FOnlineSubsystemGDK::Init()
```

[Разбор связанной реализации](symbols-0541.md#sym-540722)

<a id="sym-541139"></a>

## FOnlineSubsystemGDK::Shutdown

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 134 · prototype

```
UE_API bool FOnlineSubsystemGDK::Shutdown()
```

[Разбор связанной реализации](symbols-0541.md#sym-540752)

<a id="sym-541140"></a>

## FOnlineSubsystemGDK::IsEnabled

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 135 · prototype

```
UE_API bool FOnlineSubsystemGDK::IsEnabled() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540692)

<a id="sym-541141"></a>

## FOnlineSubsystemGDK::GetAppId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 136 · prototype

```
UE_API FString FOnlineSubsystemGDK::GetAppId() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540753)

<a id="sym-541142"></a>

## FOnlineSubsystemGDK::Exec

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 137 · prototype

```
UE_API bool FOnlineSubsystemGDK::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0541.md#sym-540754)

<a id="sym-541143"></a>

## FOnlineSubsystemGDK::GetOnlineServiceName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 138 · prototype

```
UE_API FText FOnlineSubsystemGDK::GetOnlineServiceName() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540759)

<a id="sym-541144"></a>

## FOnlineSubsystemGDK::GetSocialPlatformName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 139 · prototype

```
UE_API FText FOnlineSubsystemGDK::GetSocialPlatformName() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540760)

<a id="sym-541145"></a>

## FOnlineSubsystemGDK::Tick

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 142 · prototype

```
UE_API bool FOnlineSubsystemGDK::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0541.md#sym-540720)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-541146"></a>

## FOnlineSubsystemGDK::IsXBLGoldRequired

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 147 · prototype

```
UE_API bool FOnlineSubsystemGDK::IsXBLGoldRequired()
```

[Разбор связанной реализации](symbols-0541.md#sym-540721)

Комментарий исходника

```
@return true if XBox Live Gold is required for online play
```

<a id="sym-541147"></a>

## FOnlineSubsystemGDK::FOnlineSubsystemGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 153 · function

```
FOnlineSubsystemGDK::FOnlineSubsystemGDK(FName InInstanceName)
```

AST · строки 153–159

```
154 Инициализирует — : FOnlineSubsystemImpl(GDK_SUBSYSTEM, InInstanceName) , ConvertedNetworkConnectivityLevel(EOnlineServerConnectionStatus::Normal) , bHasCalledNetworkStatusChangedAtLeastOnce(false) , TitleId(0)
158 Пустое тело функции.
```

<a id="sym-541148"></a>

## FOnlineSubsystemGDK::~FOnlineSubsystemGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 161 · function

```
FOnlineSubsystemGDK::~FOnlineSubsystemGDK()
```

AST · строки 161–164

```
163 Вызывает check(CachedGDKContexts.Num() == 0)
```

<a id="sym-541149"></a>

## FOnlineSubsystemGDK::GetTitleProductId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 167 · prototype

```
UE_API const FString & FOnlineSubsystemGDK::GetTitleProductId() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540761)

Комментарий исходника

```
Get title's product id if one is configured
```

<a id="sym-541150"></a>

## FOnlineSubsystemGDK::GetAsyncTaskManager

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 169 · prototype

```
UE_API FOnlineAsyncTaskManagerGDK * FOnlineSubsystemGDK::GetAsyncTaskManager()
```

[Разбор связанной реализации](symbols-0541.md#sym-540762)

<a id="sym-541151"></a>

## FOnlineSubsystemGDK::QueueAsyncTask

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 172 · prototype

```
UE_API void FOnlineSubsystemGDK::QueueAsyncTask(FOnlineAsyncTask * const AsyncTask,const bool bCanRunInParallel=false)
```

[Разбор связанной реализации](symbols-0541.md#sym-540763)

Комментарий исходника

```
Helpers to manage queuing already created FOnlineAsyncItem
```

<a id="sym-541152"></a>

## FOnlineSubsystemGDK::QueueAsyncEvent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 173 · prototype

```
UE_API void FOnlineSubsystemGDK::QueueAsyncEvent(FOnlineAsyncEvent<FOnlineSubsystemGDK> * const AsyncEvent)
```

[Разбор связанной реализации](symbols-0541.md#sym-540764)

<a id="sym-541153"></a>

## FOnlineSubsystemGDK::CreateAndDispatchAsyncTaskParallel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 177 · function

```
void FOnlineSubsystemGDK::CreateAndDispatchAsyncTaskParallel(TArguments &&...Arguments)
```

AST · строки 177–186

```
180 Операция — static_assert(TIsDerivedFrom<TOnlineAsyncTask, FOnlineAsyncTask>::IsDerived, "Argument TOnlineAsyncTask must derive from FOnlineAsyncTask");
182 Вызывает check(OnlineAsyncTaskThreadRunnable.IsValid())
184 Объявляет — TOnlineAsyncTask* NewTask = new TOnlineAsyncTask(Forward<TArguments>(Arguments)...);
185 Вызывает OnlineAsyncTaskThreadRunnable->AddToParallelTasks(NewTask)
```

<a id="sym-541154"></a>

## FOnlineSubsystemGDK::CreateAndDispatchAsyncTaskSerial

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 190 · function

```
void FOnlineSubsystemGDK::CreateAndDispatchAsyncTaskSerial(TArguments &&...Arguments)
```

AST · строки 190–199

```
193 Операция — static_assert(TIsDerivedFrom<TOnlineAsyncTask, FOnlineAsyncTask>::IsDerived, "Argument TOnlineAsyncTask must derive from FOnlineAsyncTask");
195 Вызывает check(OnlineAsyncTaskThreadRunnable.IsValid())
197 Объявляет — TOnlineAsyncTask* NewTask = new TOnlineAsyncTask(Forward<TArguments>(Arguments)...);
198 Вызывает OnlineAsyncTaskThreadRunnable->AddToInQueue(NewTask)
```

<a id="sym-541155"></a>

## FOnlineSubsystemGDK::CreateAndDispatchAsyncEvent

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 203 · function

```
void FOnlineSubsystemGDK::CreateAndDispatchAsyncEvent(TArguments &&...Arguments)
```

AST · строки 203–212

```
206 Операция — static_assert(TIsDerivedFrom<TOnlineAsyncEvent, FOnlineAsyncEvent<FOnlineSubsystemGDK>>::IsDerived, "Argument TOnlineAsyncEvent must derive from FOnlineAsyncEvent");
208 Вызывает check(OnlineAsyncTaskThreadRunnable.IsValid())
210 Объявляет — TOnlineAsyncEvent* NewEvent = new TOnlineAsyncEvent(Forward<TArguments>(Arguments)...);
211 Вызывает OnlineAsyncTaskThreadRunnable->AddToOutQueue(NewEvent)
```

<a id="sym-541156"></a>

## FOnlineSubsystemGDK::CreateGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 214 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::CreateGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540770)

<a id="sym-541157"></a>

## FOnlineSubsystemGDK::DeleteGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 215 · prototype

```
UE_API void FOnlineSubsystemGDK::DeleteGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540748)

<a id="sym-541158"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 218 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(int32 LocalUserNum)
```

[Разбор связанной реализации](symbols-0541.md#sym-540765)

Комментарий исходника

```
Returns the GDK context for the given user, or null if the input could not be found/was invalid.
```

<a id="sym-541159"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 219 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(const FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540767)

<a id="sym-541160"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 220 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(FGDKMultiplayerSessionHandle Session)
```

[Разбор связанной реализации](symbols-0541.md#sym-540768)

<a id="sym-541161"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 221 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(uint64 GDKUserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540766)

<a id="sym-541162"></a>

## FOnlineSubsystemGDK::GetGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 224 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetGDKContext(FGDKUserHandle GDKUser)
```

[Разбор связанной реализации](symbols-0541.md#sym-540769)

Комментарий исходника

```
Returns the cached GDK context for the given user. Creates and caches a new one if necessary. Session subscriptions require that you preserve the context.
```

<a id="sym-541163"></a>

## FOnlineSubsystemGDK::GetFirstValidContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 226 · prototype

```
UE_API FGDKContextHandle FOnlineSubsystemGDK::GetFirstValidContext()
```

[Разбор связанной реализации](symbols-0541.md#sym-540779)

<a id="sym-541164"></a>

## FOnlineSubsystemGDK::CacheGDKSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 232 · prototype

```
UE_API void FOnlineSubsystemGDK::CacheGDKSession(const FName & SessionName,FGDKMultiplayerSessionHandle LatestSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540780)

Комментарий исходника

```
Updates our local caches with updated session info
```

<a id="sym-541165"></a>

## FOnlineSubsystemGDK::SetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 235 · prototype

```
UE_API void FOnlineSubsystemGDK::SetLastDiffedSession(const FName & SessionName,FGDKMultiplayerSessionHandle LatestSession)
```

[Разбор связанной реализации](symbols-0541.md#sym-540781)

Комментарий исходника

```
Updates our local caches to specify this session was the latest seen
```

<a id="sym-541166"></a>

## FOnlineSubsystemGDK::GetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 238 · prototype

```
UE_API FGDKMultiplayerSessionHandle FOnlineSubsystemGDK::GetLastDiffedSession(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0541.md#sym-540782)

Комментарий исходника

```
Return the last seen session by a provided Name
```

<a id="sym-541167"></a>

## FOnlineSubsystemGDK::AreSessionReferencesEqual

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 241 · prototype

```
UE_API bool FOnlineSubsystemGDK::AreSessionReferencesEqual(const XblMultiplayerSessionReference * First,const XblMultiplayerSessionReference * Second)
```

[Разбор связанной реализации](symbols-0541.md#sym-540783)

Комментарий исходника

```
Helper to compare two sessions to see if they're the same underlying session
```

<a id="sym-541168"></a>

## FOnlineSubsystemGDK::RefreshNetworkConnectivityLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 243 · prototype

```
UE_API void FOnlineSubsystemGDK::RefreshNetworkConnectivityLevel()
```

[Разбор связанной реализации](symbols-0541.md#sym-540789)

<a id="sym-541169"></a>

## FOnlineSubsystemGDK::OnNetworkConnectivityHintChanged

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 244 · prototype

```
UE_API void FOnlineSubsystemGDK::OnNetworkConnectivityHintChanged(const XNetworkingConnectivityHint & ConnectivityHint)
```

[Разбор связанной реализации](symbols-0541.md#sym-540730)

<a id="sym-541170"></a>

## FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 245 · prototype

```
UE_API void FOnlineSubsystemGDK::ApplyNetworkConnectivityLevel(const XNetworkingConnectivityHint & ConnectivityHint)
```

[Разбор связанной реализации](symbols-0541.md#sym-540790)

<a id="sym-541171"></a>

## FOnlineSubsystemGDK::OnUserLoginChange

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 246 · prototype

```
UE_API void FOnlineSubsystemGDK::OnUserLoginChange(bool bIsSignIn,int32 PlatformUserId,int32 UserIndex)
```

[Разбор связанной реализации](symbols-0541.md#sym-540750)

<a id="sym-541172"></a>

## FOnlineSubsystemGDK::HandleAppResume

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 247 · prototype

```
UE_API void FOnlineSubsystemGDK::HandleAppResume()
```

[Разбор связанной реализации](symbols-0541.md#sym-540751)

<a id="sym-541173"></a>

## FOnlineSubsystemGDK::HandleNetworkRequestDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 248 · prototype

```
UE_API void FOnlineSubsystemGDK::HandleNetworkRequestDTLSCertificate(FGuid ConnectionId,FOnDTLSCertificateReceived Delegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540735)

<a id="sym-541174"></a>

## FOnlineSubsystemGDK::HandleNetworkGeneratedDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 249 · prototype

```
UE_API void FOnlineSubsystemGDK::HandleNetworkGeneratedDTLSCertificate(FGuid ConnectionId,const TArray<uint8> Thumbprint,bool WriteToService)
```

[Разбор связанной реализации](symbols-0541.md#sym-540737)

<a id="sym-541175"></a>

## FOnlineSubsystemGDK::HandleNetworkRecievedDTLSCertificate

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 250 · prototype

```
UE_API void FOnlineSubsystemGDK::HandleNetworkRecievedDTLSCertificate(FGuid ConnectionId,const TArray<uint8> Thumbprint)
```

[Разбор связанной реализации](symbols-0541.md#sym-540736)

<a id="sym-541176"></a>

## FOnlineSubsystemGDK::GetCertificateDictionary

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 251 · prototype

```
UE_API TMap<FGuid,TArray<uint8>> FOnlineSubsystemGDK::GetCertificateDictionary() const
```

[Разбор связанной реализации](symbols-0541.md#sym-540747)

<a id="sym-541177"></a>

## FOnlineSubsystemGDK::RecreateGDKContextOnSubscriptionLost

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 253 · prototype

```
UE_API void FOnlineSubsystemGDK::RecreateGDKContextOnSubscriptionLost()
```

[Разбор связанной реализации](symbols-0541.md#sym-540738)

<a id="sym-541178"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 255 · prototype

```
UE_API void FOnlineSubsystemGDK::EnableSessionEventHandlers(FGDKContextHandle & GDKContext)
```

[Разбор связанной реализации](symbols-0541.md#sym-540739)

<a id="sym-541179"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringExecCommands

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 269 · prototype

```
UE_API bool FOnlineSubsystemGDK::HandleSanitizeStringExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0541.md#sym-540755)

Комментарий исходника

```
Exec function handling for Exec() call above
```

<a id="sym-541180"></a>

## FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 270 · prototype

```
UE_API bool FOnlineSubsystemGDK::HandleSanitizeStringsExecCommands(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0541.md#sym-540757)

<a id="sym-541181"></a>

## FOnlineSubsystemGDK::InitializeXblByConfig

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 272 · prototype

```
UE_API void FOnlineSubsystemGDK::InitializeXblByConfig()
```

[Разбор связанной реализации](symbols-0541.md#sym-540734)

<a id="sym-541182"></a>

## FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 274 · prototype

```
UE_API void FOnlineSubsystemGDK::CleanupGDKContextForNetworkConnectivityLoss()
```

[Разбор связанной реализации](symbols-0541.md#sym-540731)

<a id="sym-541183"></a>

## FOnlineSubsystemGDK::ReinitializeGDKContextForNetworkConnectivityRestored

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 275 · prototype

```
UE_API void FOnlineSubsystemGDK::ReinitializeGDKContextForNetworkConnectivityRestored()
```

[Разбор связанной реализации](symbols-0541.md#sym-540733)

<a id="sym-541184"></a>

## FOnlineSubsystemGDK::FGDKContextInfo::FGDKContextInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 336 · function

```
FOnlineSubsystemGDK::FGDKContextInfo::FGDKContextInfo(FGDKContextHandle & InHandle)
```

AST · строки 336–336

```
336 Инициализирует — : Handle(InHandle)
336 Пустое тело функции.
```

<a id="sym-541185"></a>

## FOnlineSubsystemGDK::DeleteGDKContextInternal

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 348 · prototype

```
UE_API void FOnlineSubsystemGDK::DeleteGDKContextInternal(uint64 Xuid,FGDKContextInfo & GDKContext) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540749)

<a id="sym-541186"></a>

## FOnlineSubsystemGDK::EnableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 350 · prototype

```
UE_API void FOnlineSubsystemGDK::EnableSessionEventHandlers(FGDKContextInfo & ContextInfo)
```

[Разбор связанной реализации](symbols-0541.md#sym-540740)

<a id="sym-541187"></a>

## FOnlineSubsystemGDK::DisableSessionEventHandlers

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDK.h, строка 351 · prototype

```
UE_API void FOnlineSubsystemGDK::DisableSessionEventHandlers(FGDKContextInfo & ContextInfo) const
```

[Разбор связанной реализации](symbols-0541.md#sym-540746)

<a id="sym-541188"></a>

## SETHANDLETYPETRAITS

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 35 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END SETHANDLETYPETRAITS(XblContextHandle,XblContextDuplicateHandle,XblContextCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-541189"></a>

## SETHANDLETYPETRAITS

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 36 · prototype

```
SETHANDLETYPETRAITS(XblPresenceRecordHandle,XblPresenceRecordDuplicateHandle,XblPresenceRecordCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-541190"></a>

## SETHANDLETYPETRAITS

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 37 · prototype

```
SETHANDLETYPETRAITS(XblMultiplayerSessionHandle,XblMultiplayerSessionDuplicateHandle,XblMultiplayerSessionCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-541191"></a>

## SETHANDLETYPETRAITS

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 38 · prototype

```
SETHANDLETYPETRAITS(XblMultiplayerSearchHandle,XblMultiplayerSearchHandleDuplicateHandle,XblMultiplayerSearchHandleCloseHandle)
```

[Одноимённые определения макроса](macros.md#macro-1777)

<a id="sym-541192"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 66 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK()
```

AST · строки 66–69

```
66 Инициализирует — : UniqueNetId(0)
68 Пустое тело функции.
```

<a id="sym-541193"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 76 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(const FUniqueNetIdGDK & Src)
```

AST · строки 76–79

```
76 Инициализирует — : UniqueNetId(Src.UniqueNetId)
78 Пустое тело функции.
```

<a id="sym-541194"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 86 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(uint64 InUniqueNetId)
```

AST · строки 86–89

```
86 Инициализирует — : UniqueNetId(InUniqueNetId)
88 Пустое тело функции.
```

<a id="sym-541195"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 96 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(const FString & Str)
```

AST · строки 96–100

```
96 Инициализирует — : UniqueNetId(FCString::Atoi64(*Str))
99 Вызывает check(Str.IsEmpty() || IsValid())
```

<a id="sym-541196"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 107 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(const FUniqueNetId & InUniqueNetId)
```

AST · строки 107–110

```
109 Записывает в *this значение *Cast(InUniqueNetId)
```

<a id="sym-541197"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 117 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(const FGDKUserHandle & InUserHandle)
```

AST · строки 117–125

```
119 Объявляет — const bool bSucceeded = InUserHandle.IsValid() && SUCCEEDED(XUserGetId(InUserHandle, &UniqueNetId));
120 Если (!bSucceeded)
122   Записывает в UniqueNetId значение 0
124 Вызывает check(bSucceeded && IsValid())
```

<a id="sym-541198"></a>

## FUniqueNetIdGDK::FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 132 · function

```
FUniqueNetIdGDK::FUniqueNetIdGDK(const FGDKContextHandle & InContextHandle)
```

AST · строки 132–140

```
134 Объявляет — const bool bSucceeded = InContextHandle.IsValid() && SUCCEEDED(XblContextGetXboxUserId(InContextHandle, &UniqueNetId));
135 Если (!bSucceeded)
137   Записывает в UniqueNetId значение 0
139 Вызывает check(bSucceeded && IsValid())
```

<a id="sym-541199"></a>

## FUniqueNetIdGDK::Create

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 145 · function

```
FUniqueNetIdGDKRef FUniqueNetIdGDK::Create(TArgs &&...Args)
```

AST · строки 145–148

```
147 Возвращает MakeShareable(new FUniqueNetIdGDK(Forward<TArgs>(Args)...))
```

<a id="sym-541200"></a>

## FUniqueNetIdGDK::Cast

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 150 · function

```
FUniqueNetIdGDKRef FUniqueNetIdGDK::Cast(const FUniqueNetId & InUniqueNetId)
```

AST · строки 150–157

```
152 Если (ensure(InUniqueNetId.GetType() == GDK_SUBSYSTEM))
154   Возвращает StaticCastSharedRef<const FUniqueNetIdGDK>(InUniqueNetId.AsShared())
156 Возвращает EmptyId()
```

<a id="sym-541201"></a>

## FUniqueNetIdGDK::GetType

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 159 · function

```
FName FUniqueNetIdGDK::GetType() const
```

AST · строки 159–162

```
161 Возвращает GDK_SUBSYSTEM
```

<a id="sym-541202"></a>

## FUniqueNetIdGDK::GetBytes

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 170 · function

```
const uint8 * FUniqueNetIdGDK::GetBytes() const
```

AST · строки 170–173

```
172 Возвращает (uint8*)&UniqueNetId
```

<a id="sym-541203"></a>

## FUniqueNetIdGDK::GetSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 180 · function

```
int32 FUniqueNetIdGDK::GetSize() const
```

Возвращает результат sizeof с аргументами uint64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает sizeof(uint64)
```

<a id="sym-541204"></a>

## FUniqueNetIdGDK::IsValid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 186 · function

```
bool FUniqueNetIdGDK::IsValid() const
```

Результат определяет оператор != для левого операнда UniqueNetId и правого операнда 0.

AST · строки 186–189

```
188 Возвращает UniqueNetId != 0
```

<a id="sym-541205"></a>

## FUniqueNetIdGDK::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 196 · function

```
FString FUniqueNetIdGDK::ToString() const
```

AST · строки 196–199

```
198 Возвращает IsValid() ? FString::Printf(TEXT("%llu"), UniqueNetId) : TEXT("<invalid>")
```

<a id="sym-541206"></a>

## FUniqueNetIdGDK::ToUint64

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 206 · function

```
uint64 FUniqueNetIdGDK::ToUint64() const
```

AST · строки 206–210

```
208 Вызывает check(IsValid())
209 Возвращает UniqueNetId
```

<a id="sym-541207"></a>

## FUniqueNetIdGDK::ToDebugString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 218 · function

```
FString FUniqueNetIdGDK::ToDebugString() const
```

AST · строки 218–229

```
220 Если (IsValid())
222   Объявляет — const FString UniqueNetIdStr = ToString();
223   Возвращает OSS_UNIQUEID_REDACT(*this, UniqueNetIdStr)
225 Иначе
227   Возвращает TEXT("INVALID")
```

<a id="sym-541208"></a>

## FUniqueNetIdGDK::GetTypeHash

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 231 · function

```
uint32 FUniqueNetIdGDK::GetTypeHash() const
```

AST · строки 231–234

```
233 Возвращает ::GetTypeHash(UniqueNetId)
```

<a id="sym-541209"></a>

## FUniqueNetIdGDK::EmptyId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 237 · function

```
const FUniqueNetIdGDKRef & FUniqueNetIdGDK::EmptyId()
```

Границы Ctags · строки 237–241

```
239 Объявляет — static const FUniqueNetIdGDKRef EmptyId(Create());
240 Возвращает EmptyId
```

<a id="sym-541210"></a>

## FUniqueNetIdGDK::operator ==

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 243 · function

```
bool FUniqueNetIdGDK::operator ==(uint64 RawGDKId) const
```

AST · строки 243–246

```
245 Возвращает RawGDKId && UniqueNetId == RawGDKId
```

<a id="sym-541211"></a>

## FUniqueNetIdGDK::~FUniqueNetIdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 248 · prototype

```
FUniqueNetIdGDK::~FUniqueNetIdGDK()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541212"></a>

## operator <<

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 250 · function

```
FArchive & operator <<(FArchive & Ar,FUniqueNetIdGDK & UserId)
```

Границы Ctags · строки 250–253

```
252 Возвращает Ar << UserId.UniqueNetId
```

<a id="sym-541213"></a>

## FOnlineMatchTicketInfo::FOnlineMatchTicketInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 277 · function

```
FOnlineMatchTicketInfo::FOnlineMatchTicketInfo()
```

AST · строки 277–281

```
278 Инициализирует — : EstimatedWaitTimeInSeconds(0.0f) , SessionReference(nullptr)
280 Пустое тело функции.
```

<a id="sym-541214"></a>

## FOnlineMatchTicketInfo::FOnlineMatchTicketInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 283 · function

```
FOnlineMatchTicketInfo::FOnlineMatchTicketInfo(const FString & InHopperName,const FString & InTicketID,float InWaitTimeInSeconds)
```

AST · строки 283–294

```
288 Инициализирует — : HopperName( InHopperName ) , TicketId( InTicketID ) , EstimatedWaitTimeInSeconds( InWaitTimeInSeconds ) , SessionReference(nullptr) , MatchmakingState(EOnlineGDKMatchmakingState::None)
293 Пустое тело функции.
```

<a id="sym-541215"></a>

## FOnlineMatchTicketInfo::GetHostUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 319 · function

```
FGDKUserHandle FOnlineMatchTicketInfo::GetHostUser() const
```

AST · строки 319–322

```
321 Возвращает HostUser
```

<a id="sym-541216"></a>

## FOnlineMatchTicketInfo::SetHostUser

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 324 · function

```
void FOnlineMatchTicketInfo::SetHostUser(FGDKUserHandle InHostUser)
```

Выполняет присваивание HostUser из InHostUser. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–327

```
326 Записывает в HostUser значение InHostUser
```

<a id="sym-541217"></a>

## FOnlineMatchTicketInfo::GetGDKSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 330 · function

```
const FGDKMultiplayerSessionHandle FOnlineMatchTicketInfo::GetGDKSession() const
```

AST · строки 330–333

```
332 Возвращает GDKSession
```

<a id="sym-541218"></a>

## FOnlineMatchTicketInfo::GetGDKSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 336 · function

```
const XblMultiplayerSessionReference * FOnlineMatchTicketInfo::GetGDKSessionRef() const
```

AST · строки 336–339

```
338 Возвращает SessionReference
```

<a id="sym-541219"></a>

## FOnlineMatchTicketInfo::GetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 341 · function

```
const FGDKMultiplayerSessionHandle FOnlineMatchTicketInfo::GetLastDiffedSession() const
```

AST · строки 341–344

```
343 Возвращает LastDiffedGDKSession
```

<a id="sym-541220"></a>

## FOnlineMatchTicketInfo::SetLastDiffedSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 347 · function

```
void FOnlineMatchTicketInfo::SetLastDiffedSession(FGDKMultiplayerSessionHandle LatestSession)
```

Выполняет присваивание LastDiffedGDKSession из LatestSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–350

```
349 Записывает в LastDiffedGDKSession значение LatestSession
```

<a id="sym-541221"></a>

## FOnlineMatchTicketInfo::RefreshGDKInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 352 · function

```
void FOnlineMatchTicketInfo::RefreshGDKInfo(FGDKMultiplayerSessionHandle LatestSession)
```

AST · строки 352–364

```
354 Записывает в GDKSession значение LatestSession
355 Если (LatestSession)
357   Записывает в SessionReference значение XblMultiplayerSessionSessionReference(LatestSession)
360 Если (!LastDiffedGDKSession)
362   Записывает в LastDiffedGDKSession значение LatestSession
```

<a id="sym-541222"></a>

## FOnlineMatchTicketInfo::RefreshGDKInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 366 · function

```
void FOnlineMatchTicketInfo::RefreshGDKInfo(const XblMultiplayerSessionReference * LatestSessionRef)
```

AST · строки 366–374

```
368 Вызывает GDKSession.Clear()
369 Вызывает LastDiffedGDKSession.Clear()
370 Если (LatestSessionRef)
372   Записывает в SessionReference значение LatestSessionRef
```

<a id="sym-541223"></a>

## FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 389 · function

```
FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK()
```

AST · строки 389–396

```
390 Инициализирует — : IsReady(false) , GDKSession(nullptr) , GDKSessionRef(nullptr) , LastDiffedGameSession(nullptr) , SessionId(FUniqueNetIdString::Create(TEXT(""), GDK_SUBSYSTEM))
395 Пустое тело функции.
```

<a id="sym-541224"></a>

## FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 403 · function

```
FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK(FGDKMultiplayerSearchHandle InGDKSearchResult)
```

AST · строки 403–425

```
404 Инициализирует — : IsReady(false) , GDKSession(nullptr) , GDKSearchResult(InGDKSearchResult) , LastDiffedGameSession(nullptr) , SessionId(FUniqueNetIdString::Create(TEXT(""), GDK_SUBSYSTEM))
410 Если (GDKSearchResult)
412   Объявляет — HRESULT result = XblMultiplayerSearchHandleGetSessionReference(GDKSearchResult, &GDKSessionRefInternal);
413   Записывает в GDKSessionRef значение &GDKSessionRefInternal
415   Объявляет — FString UriPath;
416   Обновляет UriPath операцией += с TEXT("/serviceconfigs/")
417   Обновляет UriPath операцией += с GDKSessionRef->Scid
418   Обновляет UriPath операцией += с TEXT("/sessiontemplates/")
419   Обновляет UriPath операцией += с GDKSessionRef->SessionTemplateName
420   Обновляет UriPath операцией += с TEXT("/sessions/")
421   Обновляет UriPath операцией += с GDKSessionRef->SessionName
423   Записывает в const_cast<FUniqueNetIdString&>(*SessionId).UniqueNetIdStr значение MoveTemp(UriPath)
```

<a id="sym-541225"></a>

## FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 432 · function

```
FOnlineSessionInfoMpsdGDK::FOnlineSessionInfoMpsdGDK(FGDKMultiplayerSessionHandle InGDKSession)
```

AST · строки 432–452

```
433 Инициализирует — : IsReady(false) , GDKSession(InGDKSession) , LastDiffedGameSession(InGDKSession) , SessionId(FUniqueNetIdString::Create(TEXT(""), GDK_SUBSYSTEM))
438 Если (InGDKSession)
440   Записывает в GDKSessionRef значение XblMultiplayerSessionSessionReference(InGDKSession)
442   Объявляет — FString UriPath;
443   Обновляет UriPath операцией += с TEXT("/serviceconfigs/")
444   Обновляет UriPath операцией += с GDKSessionRef->Scid
445   Обновляет UriPath операцией += с TEXT("/sessiontemplates/")
446   Обновляет UriPath операцией += с GDKSessionRef->SessionTemplateName
447   Обновляет UriPath операцией += с TEXT("/sessions/")
448   Обновляет UriPath операцией += с GDKSessionRef->SessionName
450   Записывает в const_cast<FUniqueNetIdString&>(*SessionId).UniqueNetIdStr значение MoveTemp(UriPath)
```

<a id="sym-541226"></a>

## FOnlineSessionInfoMpsdGDK::~FOnlineSessionInfoMpsdGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 455 · prototype

```
FOnlineSessionInfoMpsdGDK::~FOnlineSessionInfoMpsdGDK()
```

Явное объявление · строки 455–455

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541227"></a>

## FOnlineSessionInfoMpsdGDK::GetBytes

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 457 · function

```
const uint8 * FOnlineSessionInfoMpsdGDK::GetBytes() const
```

AST · строки 457–461

```
459 Вызывает check(false)
460 Возвращает NULL
```

<a id="sym-541228"></a>

## FOnlineSessionInfoMpsdGDK::GetSize

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 463 · function

```
int32 FOnlineSessionInfoMpsdGDK::GetSize() const
```

Возвращает результат sizeof с аргументами FOnlineSessionInfoMpsdGDK. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает sizeof(FOnlineSessionInfoMpsdGDK)
```

<a id="sym-541229"></a>

## FOnlineSessionInfoMpsdGDK::IsValid

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 468 · function

```
bool FOnlineSessionInfoMpsdGDK::IsValid() const
```

AST · строки 468–471

```
470 Возвращает (GDKSessionRef != nullptr)
```

<a id="sym-541230"></a>

## FOnlineSessionInfoMpsdGDK::ToString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 473 · function

```
FString FOnlineSessionInfoMpsdGDK::ToString() const
```

AST · строки 473–477

```
475 Возвращает FString::Printf(TEXT("[Game session ref: %ls]"), GDKSessionRef == nullptr ? L"NULL" : UTF8_TO_TCHAR(GDKSessionRef->SessionName))
```

<a id="sym-541231"></a>

## FOnlineSessionInfoMpsdGDK::ToDebugString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 479 · function

```
FString FOnlineSessionInfoMpsdGDK::ToDebugString() const
```

AST · строки 479–483

```
481 Возвращает FString::Printf(TEXT("[Game session ref: %ls]"), GDKSessionRef == nullptr ? L"NULL" : UTF8_TO_TCHAR(GDKSessionRef->SessionName))
```

<a id="sym-541232"></a>

## FOnlineSessionInfoMpsdGDK::GetSessionId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 485 · function

```
const FUniqueNetId & FOnlineSessionInfoMpsdGDK::GetSessionId() const
```

Границы Ctags · строки 485–488

```
487 Возвращает *SessionId
```

<a id="sym-541233"></a>

## FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 495 · function

```
const FGDKMultiplayerSessionHandle FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSession() const
```

AST · строки 495–498

```
497 Возвращает GDKSession
```

<a id="sym-541234"></a>

## FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSearchHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 501 · function

```
const FGDKMultiplayerSearchHandle FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSearchHandle() const
```

AST · строки 501–504

```
503 Возвращает GDKSearchResult
```

<a id="sym-541235"></a>

## FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSessionRef

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 507 · function

```
const XblMultiplayerSessionReference * FOnlineSessionInfoMpsdGDK::GetGDKMultiplayerSessionRef() const
```

AST · строки 507–510

```
509 Возвращает GDKSessionRef
```

<a id="sym-541236"></a>

## FOnlineSessionInfoMpsdGDK::RefreshGDKInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 518 · function

```
void FOnlineSessionInfoMpsdGDK::RefreshGDKInfo(FGDKMultiplayerSessionHandle LatestSession)
```

AST · строки 518–545

```
520 Записывает в GDKSession значение LatestSession
521 Если (LatestSession.IsValid())
523   Записывает в GDKSessionRef значение XblMultiplayerSessionSessionReference(LatestSession)
525   Объявляет — FString UriPath;
526   Обновляет UriPath операцией += с TEXT("/serviceconfigs/")
527   Обновляет UriPath операцией += с GDKSessionRef->Scid
528   Обновляет UriPath операцией += с TEXT("/sessiontemplates/")
529   Обновляет UriPath операцией += с GDKSessionRef->SessionTemplateName
530   Обновляет UriPath операцией += с TEXT("/sessions/")
531   Обновляет UriPath операцией += с GDKSessionRef->SessionName
533   Записывает в SessionId значение FUniqueNetIdString::Create(UriPath, GDK_SUBSYSTEM)
535 Иначе
537   Записывает в GDKSessionRef значение nullptr
538   Записывает в SessionId значение FUniqueNetIdString::Create(TEXT(""), GDK_SUBSYSTEM)
541 Если (!LastDiffedGameSession)
543   Записывает в LastDiffedGameSession значение LatestSession
```

<a id="sym-541237"></a>

## FOnlineSessionInfoMpsdGDK::GetLastDiffedMultiplayerSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 554 · function

```
const FGDKMultiplayerSessionHandle FOnlineSessionInfoMpsdGDK::GetLastDiffedMultiplayerSession() const
```

AST · строки 554–557

```
556 Возвращает LastDiffedGameSession
```

<a id="sym-541238"></a>

## FOnlineSessionInfoMpsdGDK::SetLastDiffedMultiplayerSession

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 560 · function

```
void FOnlineSessionInfoMpsdGDK::SetLastDiffedMultiplayerSession(FGDKMultiplayerSessionHandle LatestSession)
```

Выполняет присваивание LastDiffedGameSession из LatestSession. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в LastDiffedGameSession значение LatestSession
```

<a id="sym-541239"></a>

## FOnlineSessionInfoMpsdGDK::GetHostAddr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 566 · function

```
TSharedPtr<class FInternetAddr> FOnlineSessionInfoMpsdGDK::GetHostAddr() const
```

AST · строки 566–569

```
568 Возвращает HostAddr
```

<a id="sym-541240"></a>

## FOnlineSessionInfoMpsdGDK::SetHostAddr

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 572 · function

```
void FOnlineSessionInfoMpsdGDK::SetHostAddr(TSharedPtr<class FInternetAddr> InAddr)
```

Выполняет присваивание HostAddr из InAddr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 572–575

```
574 Записывает в HostAddr значение InAddr
```

<a id="sym-541241"></a>

## FOnlineSessionInfoMpsdGDK::GetRoundId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 577 · function

```
FGuid FOnlineSessionInfoMpsdGDK::GetRoundId() const
```

AST · строки 577–580

```
579 Возвращает RoundId
```

<a id="sym-541242"></a>

## FOnlineSessionInfoMpsdGDK::SetRoundId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 582 · function

```
void FOnlineSessionInfoMpsdGDK::SetRoundId(const FGuid & InRoundId)
```

Выполняет присваивание RoundId из InRoundId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в RoundId значение InRoundId
```

<a id="sym-541243"></a>

## FOnlineSessionInfoMpsdGDK::IsSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 587 · function

```
bool FOnlineSessionInfoMpsdGDK::IsSessionReady() const
```

AST · строки 587–590

```
589 Возвращает IsReady
```

<a id="sym-541244"></a>

## FOnlineSessionInfoMpsdGDK::SetSessionReady

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 592 · function

```
void FOnlineSessionInfoMpsdGDK::SetSessionReady()
```

Выполняет присваивание IsReady из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в IsReady значение true
```

<a id="sym-541245"></a>

## FOnlineSessionInfoMpsdGDK::SetSessionInviteHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 597 · function

```
void FOnlineSessionInfoMpsdGDK::SetSessionInviteHandle(const XblMultiplayerInviteHandle & InSessionHandle)
```

Выполняет присваивание SessionInviteHandle из InSessionHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 597–600

```
599 Записывает в SessionInviteHandle значение InSessionHandle
```

<a id="sym-541246"></a>

## FOnlineSessionInfoMpsdGDK::GetSessionInviteHandle

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 602 · function

```
const TOptional<XblMultiplayerInviteHandle> & FOnlineSessionInfoMpsdGDK::GetSessionInviteHandle() const
```

Границы Ctags · строки 602–605

```
604 Возвращает SessionInviteHandle
```

<a id="sym-541247"></a>

## FOnlineSessionInfoMpsdGDK::GetSessionInviteHandleString

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 607 · function

```
const TOptional<FString> FOnlineSessionInfoMpsdGDK::GetSessionInviteHandleString() const
```

AST · строки 607–615

```
609 Если (SessionInviteHandle.IsSet())
611   Возвращает TOptional<FString>(FString(UTF8_TO_TCHAR(SessionInviteHandle.GetValue().Data)))
614 Возвращает TOptional<FString>()
```

<a id="sym-541248"></a>

## FOnlineUserInfoGDK::GetUserId

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 657 · function

```
FUniqueNetIdRef FOnlineUserInfoGDK::GetUserId() const
```

AST · строки 657–660

```
659 Возвращает UserId
```

<a id="sym-541249"></a>

## FOnlineUserInfoGDK::GetRealName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 662 · function

```
FString FOnlineUserInfoGDK::GetRealName() const
```

Возвращает результат FilterPlayerName с аргументами UserProfile->gameDisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает FilterPlayerName(UserProfile->gameDisplayName)
```

<a id="sym-541250"></a>

## FOnlineUserInfoGDK::GetDisplayName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 667 · function

```
FString FOnlineUserInfoGDK::GetDisplayName(const FString & Platform=FString ()) const
```

AST · строки 667–670

```
669 Возвращает FilterPlayerName(GetGamertag(*UserProfile))
```

<a id="sym-541251"></a>

## FOnlineUserInfoGDK::GetUserAttribute

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 672 · function

```
bool FOnlineUserInfoGDK::GetUserAttribute(const FString & AttrName,FString & OutAttrValue) const
```

AST · строки 672–683

```
674 Объявляет — const FString* const FoundUserAttribute = UserAttributes.Find(AttrName);
675 Если (FoundUserAttribute == nullptr)
677   Вызывает OutAttrValue.Empty()
678   Возвращает false
681 Записывает в OutAttrValue значение *FoundUserAttribute
682 Возвращает true
```

<a id="sym-541252"></a>

## FOnlineUserInfoGDK::~FOnlineUserInfoGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 699 · prototype

```
FOnlineUserInfoGDK::~FOnlineUserInfoGDK()
```

Явное объявление · строки 699–699

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541253"></a>

## FOnlineUserInfoGDK::FilterPlayerName

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 701 · function

```
FString FOnlineUserInfoGDK::FilterPlayerName(const FString & InPlayerName)
```

AST · строки 701–726

```
703 Объявляет — FString OutName(InPlayerName);
706 Объявляет — TSharedRef<IBreakIterator> GraphemeBreakIterator = FBreakIterator::CreateCharacterBoundaryIterator();
707 Вызывает GraphemeBreakIterator->SetString(InPlayerName)
708 Вызывает GraphemeBreakIterator->ResetToBeginning()
709 Объявляет — int32 GraphemeCount = 0;
710 Цикл — for (int32 CurrentCharIndex = GraphemeBreakIterator->MoveToNext(); CurrentCharIndex != INDEX_NONE; CurrentCharIndex = GraphemeBreakIterator->MoveToNext())
712   Операция — GraphemeCount++
715 Объявляет — const int32 SizeOverage = GraphemeCount - GDK_MAX_PLAYER_NAME_LENGTH;
717 Если (SizeOverage > 0)
720   Вызывает OutName.RemoveAt(GDK_MAX_PLAYER_NAME_LENGTH, SizeOverage, EAllowShrinking::No)
722   Вызывает OutName.AppendChar(L'\u2026')
725 Возвращает OutName
```

<a id="sym-541254"></a>

## FOnlineUserInfoGDK::GetGamertag

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineSubsystemGDKTypes.h, строка 728 · function

```
FString FOnlineUserInfoGDK::GetGamertag(const XblUserProfile & InUserProfile)
```

AST · строки 728–752

```
730 Объявляет — FString Gamertag;
732 Выбор ветви — switch (IGDKRuntimeModule::Get().GetDefaultGamertagComponent())
734   Ветка XUserGamertagComponent::Classic
735     Записывает в Gamertag значение InUserProfile.gamertag
736     Выходит из ближайшего цикла или switch — break;
737   Ветка XUserGamertagComponent::Modern
738     Записывает в Gamertag значение InUserProfile.modernGamertag
739     Выходит из ближайшего цикла или switch — break;
740   Ветка XUserGamertagComponent::ModernSuffix
741     Записывает в Gamertag значение InUserProfile.modernGamertagSuffix
742     Выходит из ближайшего цикла или switch — break;
743   Ветка XUserGamertagComponent::UniqueModern
744     Записывает в Gamertag значение InUserProfile.uniqueModernGamertag
745     Выходит из ближайшего цикла или switch — break;
746   Ветка default
747     Вызывает checkNoEntry()
748     Выходит из ближайшего цикла или switch — break;
751 Возвращает Gamertag
```

<a id="sym-541255"></a>

## OnlineUserGDK::Errors::NoGDKContext

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 26 · function

```
FOnlineError OnlineUserGDK::Errors::NoGDKContext()
```

AST · строки 26–26

```
26 Возвращает ONLINE_ERROR(EOnlineErrorResult::InvalidParams, TEXT("no_GDK_context"))
```

<a id="sym-541256"></a>

## DECLARE_DELEGATE_ThreeParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 58 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnGDKCommunicationPermissionsQueryComplete,const FOnlineError &,const FUniqueNetIdRef &,const FCommunicationPermissionResultsMap &)
```

Явное объявление · строки 58–58

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKCommunicationPermissionsQueryComplete,const FOnlineError &,const FUniqueNetIdRef &,const FCommunicationPermissionResultsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-541257"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 66 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnGDKAnonymousUserCommunicationPermissionsQueryComplete,const FOnlineError &,const FAnonymousUserCommunicationPermissionResultsMap &)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGDKAnonymousUserCommunicationPermissionsQueryComplete,const FOnlineError &,const FAnonymousUserCommunicationPermissionResultsMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541258"></a>

## FOnlineUserGDK::QueryUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 80 · prototype

```
bool FOnlineUserGDK::QueryUserInfo(int32 LocalUserNum,const TArray<FUniqueNetIdRef> & UserIds)
```

[Разбор связанной реализации](symbols-0541.md#sym-540832)

Комментарий исходника

```
IOnlineUser
```

<a id="sym-541259"></a>

## FOnlineUserGDK::GetAllUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 81 · prototype

```
bool FOnlineUserGDK::GetAllUserInfo(int32 LocalUserNum,TArray<TSharedRef<class FOnlineUser>> & OutUsers)
```

[Разбор связанной реализации](symbols-0541.md#sym-540834)

<a id="sym-541260"></a>

## FOnlineUserGDK::GetUserInfo

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 82 · prototype

```
TSharedPtr<FOnlineUser> FOnlineUserGDK::GetUserInfo(int32 LocalUserNum,const class FUniqueNetId & UserId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540835)

<a id="sym-541261"></a>

## FOnlineUserGDK::QueryUserIdMapping

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 83 · prototype

```
bool FOnlineUserGDK::QueryUserIdMapping(const FUniqueNetId & UserId,const FString & DisplayNameOrEmail,const FOnQueryUserMappingComplete & Delegate=FOnQueryUserMappingComplete ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540836)

<a id="sym-541262"></a>

## FOnlineUserGDK::QueryExternalIdMappings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 84 · prototype

```
bool FOnlineUserGDK::QueryExternalIdMappings(const FUniqueNetId & UserId,const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,const FOnQueryExternalIdMappingsComplete & Delegate=FOnQueryExternalIdMappingsComplete ())
```

[Разбор связанной реализации](symbols-0541.md#sym-540838)

<a id="sym-541263"></a>

## FOnlineUserGDK::GetExternalIdMappings

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 85 · prototype

```
void FOnlineUserGDK::GetExternalIdMappings(const FExternalIdQueryOptions & QueryOptions,const TArray<FString> & ExternalIds,TArray<FUniqueNetIdPtr> & OutIds)
```

[Разбор связанной реализации](symbols-0541.md#sym-540840)

<a id="sym-541264"></a>

## FOnlineUserGDK::GetExternalIdMapping

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 86 · prototype

```
FUniqueNetIdPtr FOnlineUserGDK::GetExternalIdMapping(const FExternalIdQueryOptions & QueryOptions,const FString & ExternalId)
```

[Разбор связанной реализации](symbols-0541.md#sym-540841)

<a id="sym-541265"></a>

## FOnlineUserGDK::FOnlineUserGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 89 · function

```
FOnlineUserGDK::FOnlineUserGDK(FOnlineSubsystemGDK * const InGDKSubsystem)
```

AST · строки 89–93

```
90 Инициализирует — : GDKSubsystem(InGDKSubsystem)
92 Вызывает check(GDKSubsystem)
```

<a id="sym-541266"></a>

## FOnlineUserGDK::~FOnlineUserGDK

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 95 · prototype

```
FOnlineUserGDK::~FOnlineUserGDK()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541267"></a>

## FOnlineUserGDK::QueryUserCommunicationPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 106 · prototype

```
void FOnlineUserGDK::QueryUserCommunicationPermissions(const FUniqueNetId & UserId,const TArray<FUniqueNetIdRef> & UsersToQuery,const TArray<XblPermission> & PermissionsToQuery,const FOnGDKCommunicationPermissionsQueryComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540842)

Комментарий исходника

```
Query GDK for permission status between a local user and a list of remote GDK users

@param UserId local user to query status
@param UsersToQuery array of remote users to query relationship with
@param PermissionsToQuery types of permissions to query
@param CompletionDelegate delegate to fire when query is complete
```

<a id="sym-541268"></a>

## FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 117 · prototype

```
void FOnlineUserGDK::QueryAnonymousUserCommunicationPermissions(const FUniqueNetId & UserId,const TArray<XblAnonymousUserType> & UserTypesToQuery,const TArray<XblPermission> & PermissionsToQuery,const FOnGDKAnonymousUserCommunicationPermissionsQueryComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-0541.md#sym-540845)

Комментарий исходника

```
Query GDK for permission status between a local user and types of remote crossplay users

@param UserId local user to query status
@param UserTypesToQuery array of user types to query relationship with
@param PermissionsToQuery types of permissions to query
@param CompletionDelegate delegate to fire when query is complete
```

<a id="sym-541269"></a>

## FOnlineUserGDK::OnQueryUserCommunicationPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 120 · prototype

```
void FOnlineUserGDK::OnQueryUserCommunicationPermissionsComplete(const FOnlineError & RequestStatus,const FUniqueNetIdRef & RequestingUser,const FPrivacyPermissionsResultsMap & Results,const FOnGDKCommunicationPermissionsQueryComplete CompletionDelegate,const TArray<XblPermission> PermissionsToQuery)
```

[Разбор связанной реализации](symbols-0541.md#sym-540844)

<a id="sym-541270"></a>

## FOnlineUserGDK::OnQueryAnonymousUserCommunicationPermissionsComplete

Plugins/Online/Microsoft/OnlineSubsystemGDK/Source/Public/OnlineUserInterfaceGDK.h, строка 122 · prototype

```
void FOnlineUserGDK::OnQueryAnonymousUserCommunicationPermissionsComplete(const FOnlineError & RequestStatus,const FAnonymousUserPrivacyPermissionsResultsMap & Results,const FOnGDKAnonymousUserCommunicationPermissionsQueryComplete CompletionDelegate,const TArray<XblPermission> PermissionsToQuery)
```

[Разбор связанной реализации](symbols-0541.md#sym-540847)

<a id="sym-541271"></a>

## GetPFManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabInterface.cpp, строка 16 · function

```
TSharedPtr<FPlayFabPartyManager,ESPMode::ThreadSafe> & GetPFManager()
```

Границы Ctags · строки 16–23

```
18 Если (!PFManager)
20   Записывает в PFManager значение FPlayFabPartyModule::Get().PlayFabPartySocketSubsystem->GetPlayFabPartyManager()
22 Возвращает PFManager
```

<a id="sym-541272"></a>

## HaveEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabInterface.cpp, строка 26 · function

```
bool HaveEntityIdForXuid(const uint64 Xuid)
```

AST · строки 26–33

```
28 Если (GetPFManager())
30   Возвращает GetPFManager().Get()->HaveEntityIdForXuid(Xuid)
32 Возвращает false
```

<a id="sym-541273"></a>

## GetEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabInterface.cpp, строка 35 · function

```
const char * GetEntityIdForXuid(const uint64 Xuid)
```

AST · строки 35–42

```
37 Если (GetPFManager())
39   Возвращает (const char*)GetPFManager().Get()->GetEntityIdForXuid(Xuid)
41 Возвращает nullptr
```

<a id="sym-541274"></a>

## GetEntityTokenForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabInterface.cpp, строка 44 · function

```
const char * GetEntityTokenForXuid(const uint64 Xuid)
```

AST · строки 44–51

```
46 Если (GetPFManager())
48   Возвращает (const char*)GetPFManager().Get()->GetEntityTokenForXuid(Xuid)
50 Возвращает nullptr
```

<a id="sym-541275"></a>

## GetPlayFabPartyErrorMessage

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabParty.cpp, строка 12 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FString GetPlayFabPartyErrorMessage(const PartyError ErrorCode)
```

AST · строки 12–25

```
14 Объявляет — PartyString ErrorString = nullptr;
16 Объявляет — const PartyError GetErrorResultCode = Party::PartyManager::GetErrorMessage(ErrorCode, &ErrorString);
17 Если (PARTY_FAILED(GetErrorResultCode))
19   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to get error message for error code %u due to %u", ErrorCode, GetErrorResultCode)
21   Возвращает FString(TEXT("Unknown Error"))
24 Возвращает FString(ANSI_TO_TCHAR(ErrorString))
```

<a id="sym-541276"></a>

## GetPlayFabPartyErrorMessage

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabParty.h, строка 15 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END FString GetPlayFabPartyErrorMessage(const PartyError ErrorCode)
```

[Разбор связанной реализации](symbols-0542.md#sym-541275)

<a id="sym-541277"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 12 · function

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-541278"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 16 · function

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const FString & NetworkIdentifier)
```

AST · строки 16–20

```
18 Объявляет — bool bUnused = false;
19 Вызывает SetIp(*NetworkIdentifier, bUnused)
```

<a id="sym-541279"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 22 · function

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const Party::PartyEndpoint & PlayFabEndpoint)
```

AST · строки 22–52

```
24 Объявляет — Party::PartyNetwork* Network = nullptr;
26 Объявляет — const PartyError GetNetworkError = PlayFabEndpoint.GetNetwork(&Network);
27 Если (PARTY_FAILED(GetNetworkError))
29   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Unable to retrieve network from endpoint. Error=[%ls]", *GetPlayFabPartyErrorMessage(GetNetworkError))
30   Завершает вызов без значения
32 Вызывает check(Network)
34 Объявляет — TUniquePtr<Party::PartyNetworkDescriptor> NewNetworkDescriptor = MakeUnique<Party::PartyNetworkDescriptor>();
35 Объявляет — const PartyError GetNetworkDescriptorError = Network->GetNetworkDescriptor(NewNetworkDescriptor.Get());
36 Если (PARTY_FAILED(GetNetworkDescriptorError))
38   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Unable to get network descriptor from network. Error=[%ls]", *GetPlayFabPartyErrorMessage(GetNetworkDescriptorError))
39   Завершает вызов без значения
42 Объявляет — uint16 UniqueIdentifier = 0;
43 Объявляет — const PartyError GetUniqueIdError = PlayFabEndpoint.GetUniqueIdentifier(&UniqueIdentifier);
44 Если (PARTY_FAILED(GetUniqueIdError))
46   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Unable to get network unique identifier from endpoint. Error=[%ls]", *GetPlayFabPartyErrorMessage(GetUniqueIdError))
47   Завершает вызов без значения
50 Записывает в NetworkDescriptor значение MoveTemp(NewNetworkDescriptor)
51 Записывает в Port значение UniqueIdentifier
```

<a id="sym-541280"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 54 · function

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const FPlayFabPartyInternetAddr & Other)
```

AST · строки 54–61

```
55 Инициализирует — : Port(Other.Port)
57 Если (Other.NetworkDescriptor.IsValid())
59   Записывает в NetworkDescriptor значение MakeUnique<Party::PartyNetworkDescriptor>(*Other.NetworkDescriptor)
```

<a id="sym-541281"></a>

## FPlayFabPartyInternetAddr::operator =

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 63 · function

```
FPlayFabPartyInternetAddr & FPlayFabPartyInternetAddr::operator =(const FPlayFabPartyInternetAddr & Other)
```

Границы Ctags · строки 63–80

```
65 Если (this != &Other)
67   Если (Other.NetworkDescriptor.IsValid())
69     Записывает в NetworkDescriptor значение MakeUnique<Party::PartyNetworkDescriptor>(*Other.NetworkDescriptor)
71   Иначе
73     Вызывает NetworkDescriptor.Reset()
76   Записывает в Port значение Other.Port
79 Возвращает *this
```

<a id="sym-541282"></a>

## FPlayFabPartyInternetAddr::SetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 82 · function

```
void FPlayFabPartyInternetAddr::SetIp(uint32 InAddr)
```

Передаёт управление UE_LOGF с аргументами LogPlayFabParty, Warning, "Calls to FPlayFabPartyInternetAddr::SetIp are not valid". Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает UE_LOGF(LogPlayFabParty, Warning, "Calls to FPlayFabPartyInternetAddr::SetIp are not valid")
```

<a id="sym-541283"></a>

## FPlayFabPartyInternetAddr::SetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 87 · function

```
void FPlayFabPartyInternetAddr::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

AST · строки 87–152

```
89 Объявляет — const int32 MaxNetworkLength = Party::c_maxSerializedNetworkDescriptorStringLength;
90 Объявляет — const int32 SizeOfSeperator = 1;
91 Объявляет — const int32 MaxCharsForUint16 = 5;
92 Объявляет — const int32 SizeOfNullTerminator = 1;
93 Объявляет — const int32 StringSize = MaxNetworkLength + SizeOfSeperator + MaxCharsForUint16 + SizeOfNullTerminator;
95 Объявляет — ANSICHAR Buffer[StringSize];
96 Вызывает FCStringAnsi::Strncpy(Buffer, TCHAR_TO_ANSI(InAddr), StringSize)
99 Объявляет — TOptional<uint16> FoundPort;
100 Если (ANSICHAR* PortCharPtr = FCStringAnsi::Strrchr(&Buffer[0], UE_PLAYFABPARTY_ENDPOINTID_SPLIT_CHAR))
103   Объявляет — const int32 TempPort = FCStringAnsi::Atoi(PortCharPtr);
104   Если (TempPort >= 0 && TempPort <= TNumericLimits<uint16>::Max())
106     Записывает в FoundPort значение static_cast<uint16>(TempPort)
108   Иначе
110     Вызывает UE_LOGF(LogPlayFabParty, Warning, "SetIp failed due to invalid port value. Port=[%d]", TempPort)
111     Записывает в bIsValid значение false
112     Завершает вызов без значения
116   Записывает в *PortCharPtr значение '\0'
120 Цикл — for (int32 Index = 0; Index < sizeof(Buffer); ++Index)
122   Объявляет — ANSICHAR& Char = Buffer[Index];
123   Если (Char == '\0')
125     Выходит из ближайшего цикла или switch — break;
128   Если (Char == '-')
130     Записывает в Char значение '+'
132   Иначе
132     Если (Char == '_')
134       Записывает в Char значение '/'
139 Объявляет — TUniquePtr<Party::PartyNetworkDescriptor> NewNetworkDescriptor = MakeUnique<Party::PartyNetworkDescriptor>();
140 Объявляет — const PartyError ResultCode = Party::PartyManager::DeserializeNetworkDescriptor(&Buffer[0], NewNetworkDescriptor.Get());
141 Если (PARTY_FAILED(ResultCode))
143   Вызывает UE_LOGF(LogPlayFabParty, Warning, "SetIp failed to deserialize PlayFab network descriptor: %ls", *GetPlayFabPartyErrorMessage(ResultCode))
144   Записывает в bIsValid значение false
145   Завершает вызов без значения
149 Записывает в NetworkDescriptor значение MoveTemp(NewNetworkDescriptor)
150 Записывает в Port значение FoundPort
151 Записывает в bIsValid значение true
```

<a id="sym-541284"></a>

## FPlayFabPartyInternetAddr::GetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 154 · function

```
void FPlayFabPartyInternetAddr::GetIp(uint32 & OutAddr) const
```

Передаёт управление UE_LOGF с аргументами LogPlayFabParty, Warning, "Calls to FPlayFabPartyInternetAddr::GetIp are not valid". Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает UE_LOGF(LogPlayFabParty, Warning, "Calls to FPlayFabPartyInternetAddr::GetIp are not valid")
```

<a id="sym-541285"></a>

## FPlayFabPartyInternetAddr::SetPort

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 159 · function

```
void FPlayFabPartyInternetAddr::SetPort(int32 InPort)
```

AST · строки 159–169

```
161 Если (InPort >= 0 && InPort <= TNumericLimits<uint16>::Max())
163   Записывает в Port значение static_cast<uint16>(InPort)
165 Иначе
167   Вызывает Port.Reset()
```

<a id="sym-541286"></a>

## FPlayFabPartyInternetAddr::GetPort

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 171 · function

```
int32 FPlayFabPartyInternetAddr::GetPort() const
```

AST · строки 171–174

```
173 Возвращает Port.IsSet() ? Port.GetValue() : -1
```

<a id="sym-541287"></a>

## FPlayFabPartyInternetAddr::SetRawIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 176 · function

```
void FPlayFabPartyInternetAddr::SetRawIp(const TArray<uint8> & RawAddr)
```

AST · строки 176–182

```
178 Объявляет — const auto ConvertedString = StringCast<TCHAR>(reinterpret_cast<const ANSICHAR*>(RawAddr.GetData()));
180 Объявляет — bool bUnused = true;
181 Вызывает SetIp(ConvertedString.Get(), bUnused)
```

<a id="sym-541288"></a>

## FPlayFabPartyInternetAddr::GetRawIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 184 · function

```
TArray<uint8> FPlayFabPartyInternetAddr::GetRawIp() const
```

AST · строки 184–192

```
186 Объявляет — const FString AddrAsString = ToString(true);
187 Объявляет — const auto ConvertedString = StringCast<ANSICHAR>(*AddrAsString);
189 Объявляет — TArray<uint8> Result;
190 Вызывает Result.Append(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length())
191 Возвращает Result
```

<a id="sym-541289"></a>

## FPlayFabPartyInternetAddr::SetAnyAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 194 · function

```
void FPlayFabPartyInternetAddr::SetAnyAddress()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–200

```
197 Вызывает Clear()
```

<a id="sym-541290"></a>

## FPlayFabPartyInternetAddr::SetBroadcastAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 202 · function

```
void FPlayFabPartyInternetAddr::SetBroadcastAddress()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 202–208

```
205 Вызывает Clear()
```

<a id="sym-541291"></a>

## FPlayFabPartyInternetAddr::SetLoopbackAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 210 · function

```
void FPlayFabPartyInternetAddr::SetLoopbackAddress()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 210–216

```
213 Вызывает Clear()
```

<a id="sym-541292"></a>

## FPlayFabPartyInternetAddr::ToString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 218 · function

```
FString FPlayFabPartyInternetAddr::ToString(bool bAppendPort) const
```

AST · строки 218–272

```
220 Объявляет — FString Result;
222 Если (!NetworkDescriptor.IsValid())
224   Возвращает Result
227 Объявляет — char Buffer[Party::c_maxSerializedNetworkDescriptorStringLength + 1];
228 Объявляет — const PartyError ResultCode = Party::PartyManager::SerializeNetworkDescriptor(NetworkDescriptor.Get(), &Buffer[0]);
229 Если (PARTY_FAILED(ResultCode))
231   Вызывает UE_LOGF(LogPlayFabParty, Warning, "FPlayFabPartyInternetAddr::ToString failed to serialize PlayFab network descriptor: %ls", *GetPlayFabPartyErrorMessage(ResultCode))
232   Возвращает Result
237 Цикл — for (int32 Index = 0; Index < sizeof(Buffer); ++Index)
239   Объявляет — ANSICHAR& Char = Buffer[Index];
240   Если (Char == '\0')
242     Выходит из ближайшего цикла или switch — break;
245   Если (Char == '+')
247     Записывает в Char значение '-'
249   Иначе
249     Если (Char == '/')
251       Записывает в Char значение '_'
255 Объявляет — const bool bShouldAppendPort = (bAppendPort && Port.IsSet());
256 Объявляет — const int32 MaxNetworkLength = Party::c_maxSerializedNetworkDescriptorStringLength;
257 Объявляет — const int32 SizeOfSeperator = 1;
258 Объявляет — const int32 MaxCharsForUint16 = 5;
260 Объявляет — const int32 StringSize = MaxNetworkLength + (bShouldAppendPort ? (SizeOfSeperator + MaxCharsForUint16) : 0);
262 Вызывает Result.Reserve(StringSize)
263 Вызывает Result.Append(&Buffer[0])
265 Если (bShouldAppendPort)
267   Вызывает Result.AppendChar(UE_PLAYFABPARTY_ENDPOINTID_SPLIT_CHAR)
268   Вызывает Result.AppendInt(Port.GetValue())
271 Возвращает Result
```

<a id="sym-541293"></a>

## FPlayFabPartyInternetAddr::GetTypeHash

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 274 · function

```
uint32 FPlayFabPartyInternetAddr::GetTypeHash() const
```

AST · строки 274–285

```
276 Объявляет — Party::PartyNetworkDescriptor EmptyDescriptor = {};
277 Объявляет — const Party::PartyNetworkDescriptor* HashObject = NetworkDescriptor.IsValid() ? NetworkDescriptor.Get() : &EmptyDescriptor;
279 Объявляет — const uint32 NetworkIdHash = CityHash32(static_cast<const char*>(&HashObject->networkIdentifier[0]), sizeof(HashObject->networkIdentifier));
280 Объявляет — const uint32 RegionNameHash = CityHash32(static_cast<const char*>(&HashObject->regionName[0]), sizeof(HashObject->regionName));
281 Объявляет — const uint32 ConnectionInfoHash = CityHash32(reinterpret_cast<const char*>(&HashObject->opaqueConnectionInformation[0]), sizeof(HashObject->opaqueConnectionInformation));
282 Объявляет — const uint32 PortHash = Port.IsSet() ? Port.GetValue() : TNumericLimits<uint32>::Max();
284 Возвращает HashCombine(HashCombine(HashCombine(NetworkIdHash, RegionNameHash), ConnectionInfoHash), PortHash)
```

<a id="sym-541294"></a>

## FPlayFabPartyInternetAddr::IsValid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 287 · function

```
bool FPlayFabPartyInternetAddr::IsValid() const
```

Возвращает результат NetworkDescriptor.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает NetworkDescriptor.IsValid()
```

<a id="sym-541295"></a>

## FPlayFabPartyInternetAddr::Clone

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 292 · function

```
TSharedRef<FInternetAddr> FPlayFabPartyInternetAddr::Clone() const
```

AST · строки 292–295

```
294 Возвращает MakeShared<FPlayFabPartyInternetAddr>(*this)
```

<a id="sym-541296"></a>

## FPlayFabPartyInternetAddr::GetProtocolType

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 297 · function

```
FName FPlayFabPartyInternetAddr::GetProtocolType() const
```

Возвращает результат FName с аргументами PLAYFABPARTY_SOCKETSUBSYSTEM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает FName(PLAYFABPARTY_SOCKETSUBSYSTEM)
```

<a id="sym-541297"></a>

## FPlayFabPartyInternetAddr::GetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 302 · function

```
const Party::PartyNetworkDescriptor * FPlayFabPartyInternetAddr::GetNetworkDescriptor() const
```

Возвращает результат NetworkDescriptor.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает NetworkDescriptor.Get()
```

<a id="sym-541298"></a>

## FPlayFabPartyInternetAddr::SetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 307 · function

```
void FPlayFabPartyInternetAddr::SetNetworkDescriptor(const Party::PartyNetworkDescriptor & NewNetworkDescriptor)
```

AST · строки 307–310

```
309 Записывает в NetworkDescriptor значение MakeUnique<Party::PartyNetworkDescriptor>(NewNetworkDescriptor)
```

<a id="sym-541299"></a>

## FPlayFabPartyInternetAddr::SetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 312 · function

```
void FPlayFabPartyInternetAddr::SetNetworkDescriptor(TUniquePtr<Party::PartyNetworkDescriptor> && NewNetworkDescriptor)
```

AST · строки 312–315

```
314 Записывает в NetworkDescriptor значение MoveTemp(NewNetworkDescriptor)
```

<a id="sym-541300"></a>

## FPlayFabPartyInternetAddr::Clear

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.cpp, строка 317 · function

```
void FPlayFabPartyInternetAddr::Clear()
```

AST · строки 317–321

```
319 Вызывает NetworkDescriptor.Reset()
320 Вызывает Port.Reset()
```

<a id="sym-541301"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 20 · prototype

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr()
```

[Разбор связанной реализации](symbols-0542.md#sym-541277)

<a id="sym-541302"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 21 · prototype

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const FString & SerializedNetworkDescriptor)
```

[Разбор связанной реализации](symbols-0542.md#sym-541278)

<a id="sym-541303"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 22 · prototype

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const Party::PartyEndpoint & PlayFabEndpoint)
```

[Разбор связанной реализации](symbols-0542.md#sym-541279)

<a id="sym-541304"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 24 · prototype

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(const FPlayFabPartyInternetAddr & Other)
```

[Разбор связанной реализации](symbols-0542.md#sym-541280)

<a id="sym-541305"></a>

## FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 25 · prototype

```
FPlayFabPartyInternetAddr::FPlayFabPartyInternetAddr(FPlayFabPartyInternetAddr && Other)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541306"></a>

## FPlayFabPartyInternetAddr::operator =

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 26 · prototype

```
FPlayFabPartyInternetAddr & FPlayFabPartyInternetAddr::operator =(const FPlayFabPartyInternetAddr & Other)
```

[Разбор связанной реализации](symbols-0542.md#sym-541281)

<a id="sym-541307"></a>

## FPlayFabPartyInternetAddr::operator =

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 27 · prototype

```
FPlayFabPartyInternetAddr & FPlayFabPartyInternetAddr::operator =(FPlayFabPartyInternetAddr && Other)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-541308"></a>

## FPlayFabPartyInternetAddr::~FPlayFabPartyInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 28 · prototype

```
FPlayFabPartyInternetAddr::~FPlayFabPartyInternetAddr()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-541309"></a>

## FPlayFabPartyInternetAddr::SetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 31 · prototype

```
void FPlayFabPartyInternetAddr::SetIp(uint32 InAddr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541282)

Комментарий исходника

```
~ Begin FInternetAddr Interface
```

<a id="sym-541310"></a>

## FPlayFabPartyInternetAddr::SetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 32 · prototype

```
void FPlayFabPartyInternetAddr::SetIp(const TCHAR * InAddr,bool & bIsValid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541283)

<a id="sym-541311"></a>

## FPlayFabPartyInternetAddr::GetIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 33 · prototype

```
void FPlayFabPartyInternetAddr::GetIp(uint32 & OutAddr) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541284)

<a id="sym-541312"></a>

## FPlayFabPartyInternetAddr::SetPort

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 34 · prototype

```
void FPlayFabPartyInternetAddr::SetPort(int32 InPort)
```

[Разбор связанной реализации](symbols-0542.md#sym-541285)

<a id="sym-541313"></a>

## FPlayFabPartyInternetAddr::GetPort

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 35 · prototype

```
int32 FPlayFabPartyInternetAddr::GetPort() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541286)

<a id="sym-541314"></a>

## FPlayFabPartyInternetAddr::SetRawIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 36 · prototype

```
void FPlayFabPartyInternetAddr::SetRawIp(const TArray<uint8> & RawAddr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541287)

<a id="sym-541315"></a>

## FPlayFabPartyInternetAddr::GetRawIp

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 37 · prototype

```
TArray<uint8> FPlayFabPartyInternetAddr::GetRawIp() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541288)

<a id="sym-541316"></a>

## FPlayFabPartyInternetAddr::SetAnyAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 38 · prototype

```
void FPlayFabPartyInternetAddr::SetAnyAddress()
```

[Разбор связанной реализации](symbols-0542.md#sym-541289)

<a id="sym-541317"></a>

## FPlayFabPartyInternetAddr::SetBroadcastAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 39 · prototype

```
void FPlayFabPartyInternetAddr::SetBroadcastAddress()
```

[Разбор связанной реализации](symbols-0542.md#sym-541290)

<a id="sym-541318"></a>

## FPlayFabPartyInternetAddr::SetLoopbackAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 40 · prototype

```
void FPlayFabPartyInternetAddr::SetLoopbackAddress()
```

[Разбор связанной реализации](symbols-0542.md#sym-541291)

<a id="sym-541319"></a>

## FPlayFabPartyInternetAddr::ToString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 41 · prototype

```
FString FPlayFabPartyInternetAddr::ToString(bool bAppendPort) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541292)

<a id="sym-541320"></a>

## FPlayFabPartyInternetAddr::GetTypeHash

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 42 · prototype

```
uint32 FPlayFabPartyInternetAddr::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541293)

<a id="sym-541321"></a>

## FPlayFabPartyInternetAddr::IsValid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 43 · prototype

```
bool FPlayFabPartyInternetAddr::IsValid() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541294)

<a id="sym-541322"></a>

## FPlayFabPartyInternetAddr::Clone

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 44 · prototype

```
TSharedRef<FInternetAddr> FPlayFabPartyInternetAddr::Clone() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541295)

<a id="sym-541323"></a>

## FPlayFabPartyInternetAddr::GetProtocolType

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 45 · prototype

```
FName FPlayFabPartyInternetAddr::GetProtocolType() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541296)

<a id="sym-541324"></a>

## FPlayFabPartyInternetAddr::GetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 49 · prototype

```
const Party::PartyNetworkDescriptor * FPlayFabPartyInternetAddr::GetNetworkDescriptor() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541297)

Комментарий исходника

```
Get the Network Descriptor for this internet address
```

<a id="sym-541325"></a>

## FPlayFabPartyInternetAddr::SetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 51 · prototype

```
void FPlayFabPartyInternetAddr::SetNetworkDescriptor(const Party::PartyNetworkDescriptor & NewNetworkDescriptor)
```

[Разбор связанной реализации](symbols-0542.md#sym-541298)

Комментарий исходника

```
Set the Network Descriptor to a new value
```

<a id="sym-541326"></a>

## FPlayFabPartyInternetAddr::SetNetworkDescriptor

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 53 · prototype

```
void FPlayFabPartyInternetAddr::SetNetworkDescriptor(TUniquePtr<Party::PartyNetworkDescriptor> && NewNetworkDescriptor)
```

[Разбор связанной реализации](symbols-0542.md#sym-541299)

Комментарий исходника

```
Set the Network Descriptor to a new value
```

<a id="sym-541327"></a>

## FPlayFabPartyInternetAddr::Clear

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyInternetAddr.h, строка 55 · prototype

```
void FPlayFabPartyInternetAddr::Clear()
```

[Разбор связанной реализации](symbols-0542.md#sym-541300)

Комментарий исходника

```
Clears all set state of this object
```

<a id="sym-541328"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogPlayFabParty)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-541329"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPlayFabParty,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-541330"></a>

## __anond39d1c320111::IsPlayFabPartyAppIdValid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 38 · function

```
bool __anond39d1c320111::IsPlayFabPartyAppIdValid(const FStringView AppId)
```

AST · строки 38–56

```
40 Объявляет — const FStringView TrimmedAppId = AppId.TrimStartAndEnd();
41 Если (TrimmedAppId.IsEmpty())
43   Возвращает false
46 Цикл — for (int32 Index = 0; Index < TrimmedAppId.Len(); ++Index)
48   Объявляет — const TCHAR Char = TrimmedAppId[Index];
49   Если (!FChar::IsHexDigit(Char))
51     Возвращает false
55 Возвращает true
```

<a id="sym-541331"></a>

## FPlayFabPartyManager::~FPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 59 · function

```
FPlayFabPartyManager::~FPlayFabPartyManager()
```

AST с фрагментами · строки 59–71

```
61 Вызывает UnbindSystemDelegates()
63 Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
64   Если (bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit || bIsPlayFabCoreInit)
66     Если (bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit)
66       Операция — 
69 Вызывает ShutdownPlayFabParty(true)
```

<a id="sym-541332"></a>

## FPlayFabPartyEntityId::FPlayFabPartyEntityId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 73 · function

```
FPlayFabPartyEntityId::FPlayFabPartyEntityId(PartyString EntityId)
```

AST · строки 73–79

```
75 Объявляет — const int32 StringLength = FCStringAnsi::Strlen(EntityId);
78 Вызывает Data.Append(EntityId, StringLength + 1)
```

<a id="sym-541333"></a>

## FPlayFabPartyEntityId::GetEntityId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 81 · function

```
PartyString FPlayFabPartyEntityId::GetEntityId() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Data.GetData()
```

<a id="sym-541334"></a>

## FPlayFabPartyEntityToken::FPlayFabPartyEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 86 · function

```
FPlayFabPartyEntityToken::FPlayFabPartyEntityToken(PartyString EntityToken)
```

AST · строки 86–92

```
88 Объявляет — const int32 StringLength = FCStringAnsi::Strlen(EntityToken);
91 Вызывает Data.Append(EntityToken, StringLength + 1)
```

<a id="sym-541335"></a>

## FPlayFabPartyEntityToken::GetEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 94 · function

```
PartyString FPlayFabPartyEntityToken::GetEntityToken() const
```

Возвращает результат Data.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает Data.GetData()
```

<a id="sym-541336"></a>

## FPlayFabPartyManager::CreateManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 100 · function

```
TSharedPtr<FPlayFabPartyManager,ESPMode::ThreadSafe> FPlayFabPartyManager::CreateManager(FPlayFabPartySocketSubsystem & OwningSocketSubsystem,const FString & AppId,FString & OutError)
```

AST · строки 100–121

```
102 Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> Manager;
104 Если (IsPlayFabPartyAppIdValid(AppId))
106   Записывает в Manager значение MakeShareable(new FPlayFabPartyManager(OwningSocketSubsystem, AppId))
107   Если (!Manager->BindSystemDelegates())
109     Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to initialize required system bindings")
110     Вызывает Manager.Reset()
112     Записывает в OutError значение TEXT("Failed to bind to system delegates")
115 Иначе
117   Записывает в OutError значение TEXT("PlayFab Party AppId was invalid")
120 Возвращает Manager
```

<a id="sym-541337"></a>

## FPlayFabPartyManager::GetAppId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 124 · function

```
TOptional<FString> FPlayFabPartyManager::GetAppId()
```

AST · строки 124–138

```
126 Объявляет — TOptional<FString> Result;
128 Объявляет — FString TempPlayFabPartyAppId;
129 Если (GConfig->GetString(TEXT("PlayFab"), TEXT("AppId"), TempPlayFabPartyAppId, GEngineIni))
131   Если (IsPlayFabPartyAppIdValid(TempPlayFabPartyAppId))
133     Вызывает Result.Emplace(MoveTemp(TempPlayFabPartyAppId))
137 Возвращает Result
```

<a id="sym-541338"></a>

## FPlayFabPartyManager::IsInitialized

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 140 · function

```
bool FPlayFabPartyManager::IsInitialized() const
```

AST · строки 140–147

```
142 Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
143   Возвращает bIsPlayFabCoreInit && bIsPlayFabPartyInit && bIsPlayFabPartyXboxInit
144   Ветка препроцессора — #else
145     Возвращает bIsPlayFabPartyInit && bIsPlayFabPartyXboxInit
```

<a id="sym-541339"></a>

## FPlayFabPartyManager::IsReady

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 149 · function

```
bool FPlayFabPartyManager::IsReady() const
```

AST · строки 149–152

```
151 Возвращает IsInitialized() && LocalUserLoginState == EPlayFabPartyLoginState::LoggedIn
```

<a id="sym-541340"></a>

## FPlayFabPartyManager::BindSystemDelegates

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 154 · function

```
bool FPlayFabPartyManager::BindSystemDelegates()
```

AST · строки 154–182

```
156 Записывает в bIsNetworkReady значение IGDKRuntimeModule::Get().IsNetworkInitialized()
159 Записывает в AppSuspendingHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FPlayFabPartyManager::HandleAppSuspended)
160 Записывает в AppResumingHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FPlayFabPartyManager::HandleAppResume)
161 Записывает в NetworkInitializationChangedHandle значение FCoreDelegates::ApplicationNetworkInitializationChanged.AddRaw(this, &FPlayFabPartyManager::HandleNetworkInitializationChanged)
164 Объявляет — IOnlineSubsystem* OnlineSubsystemGDK = IOnlineSubsystem::Get(GDK_SUBSYSTEM);
165 Если (!OnlineSubsystemGDK)
167   Вызывает UnbindSystemDelegates()
168   Возвращает false
171 Объявляет — IOnlineSessionPtr OnlineSessionInterface = OnlineSubsystemGDK->GetSessionInterface();
172 Если (!OnlineSessionInterface.IsValid())
174   Вызывает UnbindSystemDelegates()
175   Возвращает false
178 Записывает в QOSDataRequestedHandle значение OnlineSessionInterface->AddOnQosDataRequestedDelegate_Handle(FOnQosDataRequestedDelegate::CreateThreadSafeSP(this, &FPlayFabPartyManager::HandleQOSDataRequested))
180 Вызывает UpdatePlayFabPartyStatus()
181 Возвращает true
```

<a id="sym-541341"></a>

## FPlayFabPartyManager::UnbindSystemDelegates

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 184 · function

```
void FPlayFabPartyManager::UnbindSystemDelegates()
```

AST · строки 184–218

```
186 Если (IOnlineSubsystem::IsLoaded(GDK_SUBSYSTEM))
188   Если (IOnlineSubsystem* OnlineSubsystemGDK = IOnlineSubsystem::Get(GDK_SUBSYSTEM))
190     Если (IOnlineSessionPtr OnlineSessionInterface = OnlineSubsystemGDK->GetSessionInterface())
192       Если (QOSDataRequestedHandle.IsValid())
194         Вызывает OnlineSessionInterface->ClearOnQosDataRequestedDelegate_Handle(QOSDataRequestedHandle)
195         Вызывает QOSDataRequestedHandle.Reset()
201 Если (NetworkInitializationChangedHandle.IsValid())
203   Вызывает FCoreDelegates::ApplicationNetworkInitializationChanged.Remove(NetworkInitializationChangedHandle)
204   Вызывает NetworkInitializationChangedHandle.Reset()
207 Если (AppResumingHandle.IsValid())
209   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(AppResumingHandle)
210   Вызывает AppResumingHandle.Reset()
213 Если (AppSuspendingHandle.IsValid())
215   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(AppSuspendingHandle)
216   Вызывает AppSuspendingHandle.Reset()
```

<a id="sym-541342"></a>

## FPlayFabPartyManager::GetPartyLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 220 · function

```
Party::PartyLocalUser * FPlayFabPartyManager::GetPartyLocalUser()
```

AST · строки 220–223

```
222 Возвращает PartyLocalUser
```

<a id="sym-541343"></a>

## FPlayFabPartyManager::GetPartyLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 225 · function

```
const Party::PartyLocalUser * FPlayFabPartyManager::GetPartyLocalUser() const
```

AST · строки 225–228

```
227 Возвращает PartyLocalUser
```

<a id="sym-541344"></a>

## FPlayFabPartyManager::GetPartyXboxLocalChatUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 230 · function

```
Party::PartyXblLocalChatUser * FPlayFabPartyManager::GetPartyXboxLocalChatUser()
```

AST · строки 230–233

```
232 Возвращает PartyXboxLocalChatUser
```

<a id="sym-541345"></a>

## FPlayFabPartyManager::GetPartyXboxLocalChatUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 235 · function

```
const Party::PartyXblLocalChatUser * FPlayFabPartyManager::GetPartyXboxLocalChatUser() const
```

AST · строки 235–238

```
237 Возвращает PartyXboxLocalChatUser
```

<a id="sym-541346"></a>

## FPlayFabPartyManager::GetQOSString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 240 · function

```
const TOptional<FString> & FPlayFabPartyManager::GetQOSString() const
```

Границы Ctags · строки 240–243

```
242 Возвращает QOSData
```

<a id="sym-541347"></a>

## FPlayFabPartyManager::CreateNetwork

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 245 · function

```
TUniquePtr<Party::PartyNetworkDescriptor> FPlayFabPartyManager::CreateNetwork(const FString & InitialInvitationString,const uint32 MaxPlayers,void * CallbackContext) const
```

AST · строки 245–291

```
248 Если (!IsReady())
250   Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabParty networks cannot be created until we are successfully logged into PlayFabParty.")
251   Возвращает nullptr
255 Если (MaxPlayers > Party::c_maxNetworkConfigurationMaxDeviceCount)
257   Возвращает nullptr
260 Объявляет — TUniquePtr<Party::PartyNetworkDescriptor> Result = MakeUnique<Party::PartyNetworkDescriptor>();
263 Объявляет — Party::PartyNetworkConfiguration NetworkConfig = {0};
264 Записывает в NetworkConfig.maxUserCount значение MaxPlayers
265 Записывает в NetworkConfig.maxDeviceCount значение MaxPlayers
266 Записывает в NetworkConfig.maxUsersPerDeviceCount значение Party::c_maxLocalUsersPerDeviceCount
267 Записывает в NetworkConfig.maxDevicesPerUserCount значение 1
268 Записывает в NetworkConfig.maxEndpointsPerDeviceCount значение 1
270 Объявляет — const uint32 RegionCount = 0;
271 Объявляет — const Party::PartyRegion* RegionList = nullptr;
273 Объявляет — Party::PartyInvitationConfiguration InitialInvitationConfig = {0};
274 Объявляет — const auto ConvertedInitialInvitationString = StringCast<ANSICHAR>(*InitialInvitationString);
275 Записывает в InitialInvitationConfig.identifier значение ConvertedInitialInvitationString.Get()
276 Записывает в InitialInvitationConfig.revocability значение Party::PartyInvitationRevocability::Anyone
277 Записывает в InitialInvitationConfig.entityIdCount значение 0
278 Записывает в InitialInvitationConfig.entityIds значение nullptr
280 Объявляет — void* AsyncIdentifer = CallbackContext;
281 Объявляет — char* InitialInviteBuffer = nullptr;
283 Объявляет — PartyError CreateNetworkError = Party::PartyManager::GetSingleton().CreateNewNetwork(PartyLocalUser, &NetworkConfig, RegionCount, RegionList, &InitialInvitationConfig, AsyncIdentifer, Result.Get(), InitialInviteBuffer);
284 Если (PARTY_FAILED(CreateNetworkError))
286   Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to create PlayFabParty due to error. ErrorCode=[%u] Error=[%ls]", CreateNetworkError, *GetPlayFabPartyErrorMessage(CreateNetworkError))
287   Возвращает nullptr
290 Возвращает Result
```

<a id="sym-541348"></a>

## FPlayFabPartyManager::HaveEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 293 · function

```
bool FPlayFabPartyManager::HaveEntityIdForXuid(const uint64 Xuid)
```

AST · строки 293–296

```
295 Возвращает XboxUserIdToPlayFabEntityIdMap.Find(Xuid) != nullptr
```

<a id="sym-541349"></a>

## FPlayFabPartyManager::GetEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 298 · function

```
PartyString FPlayFabPartyManager::GetEntityIdForXuid(const uint64 Xuid)
```

AST · строки 298–301

```
300 Возвращает XboxUserIdToPlayFabEntityIdMap.FindChecked(Xuid).Get().GetEntityId()
```

<a id="sym-541350"></a>

## FPlayFabPartyManager::GetEntityTokenForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 303 · function

```
PartyString FPlayFabPartyManager::GetEntityTokenForXuid(const uint64 Xuid)
```

AST · строки 303–310

```
305 Если (auto Token = XboxUserIdToPlayFabEntityTokenMap.Find(Xuid))
307   Возвращает Token->Get().GetEntityToken()
309 Возвращает nullptr
```

<a id="sym-541351"></a>

## FPlayFabPartyManager::GetEntityHandleForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 313 · function

```
PFEntityHandle FPlayFabPartyManager::GetEntityHandleForXuid(const uint64 Xuid)
```

AST · строки 313–321

```
315 Если (PFEntityHandle* EntityHandle = XboxUserIdToPlayFabEntityHandleMap.Find(Xuid))
317   Возвращает *EntityHandle
320 Возвращает nullptr
```

<a id="sym-541352"></a>

## FPlayFabPartyManager::FPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 325 · function

```
FPlayFabPartyManager::FPlayFabPartyManager(FPlayFabPartySocketSubsystem & InSocketSubsystem,const FString & InAppId)
```

AST · строки 325–339

```
326 Инициализирует — : SocketSubsystem(InSocketSubsystem) , AppId(InAppId)
329 Вызывает GConfig->GetDouble(TEXT("PlayFab"), TEXT("LoginFailureDelaySeconds"), LoginFailureDelaySeconds, GEngineIni)
330 Если (!GConfig->GetString(TEXT("PlayFab"), TEXT("PlayFabURL"), PlayFabURL, GEngineIni))
332   Объявляет — auto ConvertedAppId = StringCast<ANSICHAR>(*AppId);
333   Записывает в PlayFabURL значение FString::Printf(TEXT("https://%hs.playfabapi.com"), ConvertedAppId.Get())
336 Ветка препроцессора — #if _GRDK_EDITION < 251000 || WITH_LEGACY_GDK_FOLDER_STRUCTURE // Token refresh is handled automatically after 251000
337   Вызывает GConfig->GetDouble(TEXT("PlayFab"), TEXT("LoginRefreshDelaySeconds"), LoginRefreshDelaySeconds, GEngineIni)
```

<a id="sym-541353"></a>

## FPlayFabPartyManager::UpdatePlayFabPartyStatus

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 341 · function

```
void FPlayFabPartyManager::UpdatePlayFabPartyStatus()
```

AST · строки 341–359

```
343 Вызывает check(IsInGameThread())
345 Если (bIsPlayFabPartyInit)
347   Если (!bIsNetworkReady || bIsAppSuspending)
349     Вызывает ShutdownPlayFabParty()
352 Иначе
354   Если (bIsNetworkReady && !bIsAppSuspending)
356     Вызывает InitPlayFabParty()
```

<a id="sym-541354"></a>

## FPlayFabPartyManager::InitPlayFabParty

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 361 · function

```
void FPlayFabPartyManager::InitPlayFabParty()
```

AST с фрагментами · строки 361–505

```
363 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
364 Вызывает UE_LOGF(LogPlayFabParty, Log, "Initializing PlayFabParty")
366 Вызывает check(!bIsPlayFabPartyInit)
367 Вызывает check(!bIsPlayFabPartyXboxInit)
370 Объявляет — TWeakPtr<FPlayFabPartyManager>* WeakThisPtr = new TWeakPtr<FPlayFabPartyManager>();
371 Записывает в *WeakThisPtr значение this->AsWeak()
373 Объявляет — HRESULT InitPFPartySubmitTaskResult = XTaskQueueSubmitCallback( FGDKAsyncTaskQueue::GetGenericSerialQueue(), XTaskQueuePort::Work, WeakThisPtr, [](void* context, bool cancel) { TWeakPtr<FPlayFabPartyManager>* WeakPFPartyManagerPtr = static_cast<TWeakPtr<FPlayFabPartyManager>*>(context); TSharedPtr<FPlayFabPartyManager> SharedPFPartyManagerPtr = WeakPFPartyManagerPtr->Pin(); if (!SharedPFPartyManagerPtr.IsValid()) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Error, "[InitPlayFabParty PFInitialize] PlayFabManager was destroyed before the async block was executed"); return; } if (SharedPFPartyManagerPtr->IsInitialized()) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Log, "[InitPlayFabParty PFInitialize] PlayFabManager was already initialized"); return; } auto ConvertedAppId = StringCast<ANSICHAR>(*SharedPFPartyManagerPtr->AppId); #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE HRESULT PFCoreInitResult = PFInitialize(nullptr); if (FAILED(PFCoreInitResult)) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Error, "Failed to initialize PlayFabCore. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreInitResult, *GetPlayFabPartyErrorMessage(PFCoreInitResult)); return; } PFServiceConfigHandle LocalServiceConfigHandle = { nullptr }; HRESULT PFCoreConfigHandleResult = PFServiceConfigCreateHandle(TCHAR_TO_ANSI(*SharedPFPartyManagerPtr->PlayFabURL), ConvertedAppId.Get(), &LocalServiceConfigHandle); if (FAILED(PFCoreConfigHandleResult)) { UE_LOGF(LogPlayFabParty, Error, "Failed to initialize PlayFabCore config handle. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreConfigHandleResult, *GetPlayFabPartyErrorMessage(PFCoreConfigHandleResult)); SharedPFPartyManagerPtr->bIsPlayFabCoreInit = false; } else { SharedPFPartyManagerPtr->PFCoreServiceHandle.store(LocalServiceConfigHandle); SharedPFPartyManagerPtr->bIsPlayFabCoreInit = true; } const Party::PartyInitializationConfiguration PartyInitConfig = { .titleId = ConvertedAppId.Get(), }; const PartyError InitializePlayFabErrorCode = Party::PartyManager::GetSingleton().Initialize(&PartyInitConfig); #else const PartyError InitializePlayFabErrorCode = Party::PartyManager::GetSingleton().Initialize(ConvertedAppId.Get()); #endif if (PARTY_FAILED(InitializePlayFabErrorCode)) { UE_LOGF(LogPlayFabParty, Warning, "Failed to initialize PlayFabParty. ErrorCode=[%u] Error=[%ls]", InitializePlayFabErrorCode, *GetPlayFabPartyErrorMessage(InitializePlayFabErrorCode)); // We don't try to try again because config is probably invalid if this fails
				SharedPFPartyManagerPtr->bIsPlayFabPartyInit = false;
			}
			else
			{
				SharedPFPartyManagerPtr->bIsPlayFabPartyInit = true;
			}

			const PartyError InitializePlayFabXboxErrorCode = Party::PartyXblManager::GetSingleton().Initialize(ConvertedAppId.Get());
			if (PARTY_FAILED(InitializePlayFabXboxErrorCode))
			{
				UE_LOGF(LogPlayFabParty, Warning, "Failed to initialize PlayFabParty Xbox. ErrorCode=[%u] Error=[%ls]", InitializePlayFabXboxErrorCode, *GetPlayFabPartyErrorMessage(InitializePlayFabXboxErrorCode));
				// We don't try to try again because config is probably invalid if this fails SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit = false; } else { SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit = true; } HRESULT InitPFPartySubmitTaskResult = XTaskQueueSubmitCallback( FGDKAsyncTaskQueue::GetGenericSerialQueue(), XTaskQueuePort::Completion, WeakPFPartyManagerPtr, [](void* context, bool cancel) { TWeakPtr<FPlayFabPartyManager>* WeakPFPartyManagerPtr = static_cast<TWeakPtr<FPlayFabPartyManager>*>(context); TSharedPtr<FPlayFabPartyManager> SharedPFPartyManagerPtr = WeakPFPartyManagerPtr->Pin(); if (!SharedPFPartyManagerPtr.IsValid()) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Error, "[InitPlayFabParty PFInitialize 2] PlayFabManager was destroyed before the async block was executed"); return; } #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE if (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit || !SharedPFPartyManagerPtr->bIsPlayFabCoreInit) #else if (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit) #endif { delete WeakPFPartyManagerPtr; SharedPFPartyManagerPtr->ShutdownPlayFabParty(); return; } SharedPFPartyManagerPtr->TickHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(SharedPFPartyManagerPtr.Get(), &FPlayFabPartyManager::Tick), 0.0f); delete WeakPFPartyManagerPtr; }); if (!SUCCEEDED(InitPFPartySubmitTaskResult)) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Error, "PlayFabParty failed to upload Init task to process queue 2. ErrorCode=[%0.8x] ErrorMessage=[%ls]", InitPFPartySubmitTaskResult, *GetPlayFabPartyErrorMessage(InitPFPartySubmitTaskResult)); } });
499 Если (!SUCCEEDED(InitPFPartySubmitTaskResult))
501   Операция — delete WeakThisPtr
502   Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabParty failed to upload Init task to process queue. ErrorCode=[%0.8x] ErrorMessage=[%ls]", InitPFPartySubmitTaskResult, *GetPlayFabPartyErrorMessage(InitPFPartySubmitTaskResult))
```

<a id="sym-541355"></a>

## FPlayFabPartyManager::InitPlayFabParty::__anond39d1c320202

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 378 · function

```
FPlayFabPartyManager::InitPlayFabParty::__anond39d1c320202(void* context, bool cancel)
```

Лямбда AST с фрагментами · строки 378–497

```
377 Захват лямбды — []
380 Объявляет — TWeakPtr<FPlayFabPartyManager>* WeakPFPartyManagerPtr = static_cast<TWeakPtr<FPlayFabPartyManager>*>(context);
381 Объявляет — TSharedPtr<FPlayFabPartyManager> SharedPFPartyManagerPtr = WeakPFPartyManagerPtr->Pin();
382 Если (!SharedPFPartyManagerPtr.IsValid())
384   Операция — delete WeakPFPartyManagerPtr
385   Вызывает UE_LOGF(LogPlayFabParty, Error, "[InitPlayFabParty PFInitialize] PlayFabManager was destroyed before the async block was executed")
386   Завершает вызов без значения
389 Если (SharedPFPartyManagerPtr->IsInitialized())
391   Операция — delete WeakPFPartyManagerPtr
392   Вызывает UE_LOGF(LogPlayFabParty, Log, "[InitPlayFabParty PFInitialize] PlayFabManager was already initialized")
393   Завершает вызов без значения
396 Объявляет — auto ConvertedAppId = StringCast<ANSICHAR>(*SharedPFPartyManagerPtr->AppId);
398 Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
400   Объявляет — HRESULT PFCoreInitResult = PFInitialize(nullptr);
401   Если (FAILED(PFCoreInitResult))
403     Операция — delete WeakPFPartyManagerPtr
404     Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to initialize PlayFabCore. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreInitResult, *GetPlayFabPartyErrorMessage(PFCoreInitResult))
405     Завершает вызов без значения
408   Объявляет — PFServiceConfigHandle LocalServiceConfigHandle = { nullptr };
409   Объявляет — HRESULT PFCoreConfigHandleResult = PFServiceConfigCreateHandle(TCHAR_TO_ANSI(*SharedPFPartyManagerPtr->PlayFabURL), ConvertedAppId.Get(), &LocalServiceConfigHandle);
410   Если (FAILED(PFCoreConfigHandleResult))
412     Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to initialize PlayFabCore config handle. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreConfigHandleResult, *GetPlayFabPartyErrorMessage(PFCoreConfigHandleResult))
414     Записывает в SharedPFPartyManagerPtr->bIsPlayFabCoreInit значение false
416   Иначе
418     Вызывает SharedPFPartyManagerPtr->PFCoreServiceHandle.store(LocalServiceConfigHandle)
419     Записывает в SharedPFPartyManagerPtr->bIsPlayFabCoreInit значение true
422   Объявляет — const Party::PartyInitializationConfiguration PartyInitConfig = { .titleId = ConvertedAppId.Get(), };
427   Объявляет — const PartyError InitializePlayFabErrorCode = Party::PartyManager::GetSingleton().Initialize(&PartyInitConfig);
428   Ветка препроцессора — #else
430     Объявляет — const PartyError InitializePlayFabErrorCode = Party::PartyManager::GetSingleton().Initialize(ConvertedAppId.Get());
434 Если (PARTY_FAILED(InitializePlayFabErrorCode))
436   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to initialize PlayFabParty. ErrorCode=[%u] Error=[%ls]", InitializePlayFabErrorCode, *GetPlayFabPartyErrorMessage(InitializePlayFabErrorCode))
438   Записывает в SharedPFPartyManagerPtr->bIsPlayFabPartyInit значение false
440 Иначе
442   Записывает в SharedPFPartyManagerPtr->bIsPlayFabPartyInit значение true
445 Объявляет — const PartyError InitializePlayFabXboxErrorCode = Party::PartyXblManager::GetSingleton().Initialize(ConvertedAppId.Get());
446 Если (PARTY_FAILED(InitializePlayFabXboxErrorCode))
448   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to initialize PlayFabParty Xbox. ErrorCode=[%u] Error=[%ls]", InitializePlayFabXboxErrorCode, *GetPlayFabPartyErrorMessage(InitializePlayFabXboxErrorCode))
450   Записывает в SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit значение false
452 Иначе
454   Записывает в SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit значение true
457 Объявляет — HRESULT InitPFPartySubmitTaskResult = XTaskQueueSubmitCallback( FGDKAsyncTaskQueue::GetGenericSerialQueue(), XTaskQueuePort::Completion, WeakPFPartyManagerPtr, [](void* context, bool cancel) { TWeakPtr<FPlayFabPartyManager>* WeakPFPartyManagerPtr = static_cast<TWeakPtr<FPlayFabPartyManager>*>(context); TSharedPtr<FPlayFabPartyManager> SharedPFPartyManagerPtr = WeakPFPartyManagerPtr->Pin(); if (!SharedPFPartyManagerPtr.IsValid()) { delete WeakPFPartyManagerPtr; UE_LOGF(LogPlayFabParty, Error, "[InitPlayFabParty PFInitialize 2] PlayFabManager was destroyed before the async block was executed"); return; } #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE if (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit || !SharedPFPartyManagerPtr->bIsPlayFabCoreInit) #else if (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit) #endif { delete WeakPFPartyManagerPtr; SharedPFPartyManagerPtr->ShutdownPlayFabParty(); return; } SharedPFPartyManagerPtr->TickHandle = FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(SharedPFPartyManagerPtr.Get(), &FPlayFabPartyManager::Tick), 0.0f); delete WeakPFPartyManagerPtr; });
492 Если (!SUCCEEDED(InitPFPartySubmitTaskResult))
494   Операция — delete WeakPFPartyManagerPtr
495   Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabParty failed to upload Init task to process queue 2. ErrorCode=[%0.8x] ErrorMessage=[%ls]", InitPFPartySubmitTaskResult, *GetPlayFabPartyErrorMessage(InitPFPartySubmitTaskResult))
```

<a id="sym-541356"></a>

## FPlayFabPartyManager::InitPlayFabParty::__anond39d1c320202::__anond39d1c320302

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 462 · function

```
FPlayFabPartyManager::InitPlayFabParty::__anond39d1c320202::__anond39d1c320302(void* context, bool cancel)
```

Лямбда AST с фрагментами · строки 462–490

```
461 Захват лямбды — []
464 Объявляет — TWeakPtr<FPlayFabPartyManager>* WeakPFPartyManagerPtr = static_cast<TWeakPtr<FPlayFabPartyManager>*>(context);
465 Объявляет — TSharedPtr<FPlayFabPartyManager> SharedPFPartyManagerPtr = WeakPFPartyManagerPtr->Pin();
466 Если (!SharedPFPartyManagerPtr.IsValid())
468   Операция — delete WeakPFPartyManagerPtr
469   Вызывает UE_LOGF(LogPlayFabParty, Error, "[InitPlayFabParty PFInitialize 2] PlayFabManager was destroyed before the async block was executed")
470   Завершает вызов без значения
473 Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
474   Если (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit || !SharedPFPartyManagerPtr->bIsPlayFabCoreInit)
478     Если (!SharedPFPartyManagerPtr->bIsPlayFabPartyInit || !SharedPFPartyManagerPtr->bIsPlayFabPartyXboxInit)
479       Операция — 
483 Операция — delete WeakPFPartyManagerPtr
484 Вызывает SharedPFPartyManagerPtr->ShutdownPlayFabParty()
485 Завершает вызов без значения
488 Записывает в SharedPFPartyManagerPtr->TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(SharedPFPartyManagerPtr.Get(), &FPlayFabPartyManager::Tick), 0.0f)
489 Операция — delete WeakPFPartyManagerPtr
```

<a id="sym-541357"></a>

## FPlayFabPartyManager::ShutdownPlayFabCore

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 508 · function

```
void FPlayFabPartyManager::ShutdownPlayFabCore(bool bForceRunSync)
```

AST · строки 508–603

```
510 Если (!ensureMsgf(bIsPlayFabCoreInit, TEXT("PlayFabCore wasn't initialized")) )
512   Завершает вызов без значения
515 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
516 Перебор — for (TTuple<uint64, PFEntityHandle>& IdToHandle : XboxUserIdToPlayFabEntityHandleMap)
518   Если (IdToHandle.Value)
520     Вызывает PFEntityCloseHandle(IdToHandle.Value)
521     Записывает в IdToHandle.Value значение nullptr
523   Иначе
525     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to cleanup PlayFabCore EntityHandle, invalid handle")
528 Вызывает XboxUserIdToPlayFabEntityHandleMap.Empty()
530 Вызывает UE_LOGF(LogPlayFabParty, Log, "Shutting down PlayFabCore")
531 Если (PFCoreServiceHandle)
533   Вызывает PFServiceConfigCloseHandle(PFCoreServiceHandle)
534   Записывает в PFCoreServiceHandle значение nullptr
535   Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabCore service config handle cleaned")
537 Иначе
539   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to cleanup PlayFabCore service config, handle was null")
544 Если (bForceRunSync)
546   Объявляет — XAsyncBlock PFCoreShutdownAsyncBlock{};
548   Объявляет — HRESULT PFCoreShutdownResult = PFUninitializeAsync(&PFCoreShutdownAsyncBlock);
549   Если (!SUCCEEDED(PFCoreShutdownResult))
551     Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabCore uninitialization sync call failed. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreShutdownResult, *GetPlayFabPartyErrorMessage(PFCoreShutdownResult))
552     Завершает вызов без значения
555   Записывает в PFCoreShutdownResult значение XAsyncGetStatus(&PFCoreShutdownAsyncBlock, true)
556   Если (SUCCEEDED(PFCoreShutdownResult))
558     Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabCore uninitialized successfully")
560   Иначе
562     Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabCore uninitialization failed. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreShutdownResult, *GetPlayFabPartyErrorMessage(PFCoreShutdownResult))
565   Завершает вызов без значения
568 Объявляет — HRESULT PFCoreShutdownResult = AsyncGDKTask( [weakThis = this->AsWeak()](XAsyncBlock* PFCoreShutdownAsyncBlock) -> HRESULT { if (TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin()) { HRESULT PFCoreShutdownResult = PFUninitializeAsync(PFCoreShutdownAsyncBlock); if (!SUCCEEDED(PFCoreShutdownResult)) { UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore StartGDKTask] PlayFabCore uninitialization async call failed. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreShutdownResult, *GetPlayFabPartyErrorMessage(PFCoreShutdownResult)); } return PFCoreShutdownResult; } UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore StartGDKTask] PlayFabManager was destroyed before the async block was executed"); return E_ABORT; }, [weakThis = this->AsWeak()](XAsyncBlock* PFCoreLoginAsyncBlock) { TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin(); if (!PFPartyManagerPtr) { UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore GDKTaskCallback] PlayFabManager was destroyed before the async block was executed"); return; } UE_LOGF(LogPlayFabParty, Log, "PlayFabCore uninitialized successfully"); } , FGDKAsyncTaskQueue::GetGenericSerialQueue());
598 Если (!SUCCEEDED(PFCoreShutdownResult))
600   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore uninitialization async call failed. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreShutdownResult, *GetPlayFabPartyErrorMessage(PFCoreShutdownResult))
```

<a id="sym-541358"></a>

## FPlayFabPartyManager::ShutdownPlayFabCore::__anond39d1c320402

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 570 · function

```
HRESULT FPlayFabPartyManager::ShutdownPlayFabCore::__anond39d1c320402(XAsyncBlock* PFCoreShutdownAsyncBlock)
```

Лямбда AST · строки 570–584

```
569 Захват лямбды — [weakThis = this->AsWeak()]
571 Если (TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin())
573   Объявляет — HRESULT PFCoreShutdownResult = PFUninitializeAsync(PFCoreShutdownAsyncBlock);
574   Если (!SUCCEEDED(PFCoreShutdownResult))
576     Вызывает UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore StartGDKTask] PlayFabCore uninitialization async call failed. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreShutdownResult, *GetPlayFabPartyErrorMessage(PFCoreShutdownResult))
579   Возвращает PFCoreShutdownResult
582 Вызывает UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore StartGDKTask] PlayFabManager was destroyed before the async block was executed")
583 Возвращает E_ABORT
```

<a id="sym-541359"></a>

## FPlayFabPartyManager::ShutdownPlayFabCore::__anond39d1c320502

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 586 · function

```
FPlayFabPartyManager::ShutdownPlayFabCore::__anond39d1c320502(XAsyncBlock* PFCoreLoginAsyncBlock)
```

Лямбда AST · строки 586–595

```
585 Захват лямбды — [weakThis = this->AsWeak()]
587 Объявляет — TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin();
588 Если (!PFPartyManagerPtr)
590   Вызывает UE_LOGF(LogPlayFabParty, Warning, "[ShutdownPlayFabCore GDKTaskCallback] PlayFabManager was destroyed before the async block was executed")
591   Завершает вызов без значения
594 Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabCore uninitialized successfully")
```

<a id="sym-541360"></a>

## FPlayFabPartyManager::CleanupPlayFabPartySingleton

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 606 · function

```
void FPlayFabPartyManager::CleanupPlayFabPartySingleton()
```

AST · строки 606–619

```
608 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
611 Объявляет — PartyError CleanupErrorCode = Party::PartyManager::GetSingleton().Cleanup();
612 Если (PARTY_FAILED(CleanupErrorCode))
614   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to cleanup PlayFabParty. ErrorCode=[%u] Error=[%ls]", CleanupErrorCode, *GetPlayFabPartyErrorMessage(CleanupErrorCode))
618 Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabParty successfully cleanup.")
```

<a id="sym-541361"></a>

## FPlayFabPartyManager::CleanupPlayFabPartyXboxSingleton

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 621 · function

```
void FPlayFabPartyManager::CleanupPlayFabPartyXboxSingleton()
```

AST · строки 621–634

```
623 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
626 Объявляет — const PartyError CleanupXboxErrorCode = Party::PartyXblManager::GetSingleton().Cleanup();
627 Если (PARTY_FAILED(CleanupXboxErrorCode))
629   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to cleanup PlayFabParty Xbox. ErrorCode=[%u] Error=[%ls]", CleanupXboxErrorCode, *GetPlayFabPartyErrorMessage(CleanupXboxErrorCode))
633 Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabParty Xbox successfully cleanup.")
```

<a id="sym-541362"></a>

## FPlayFabPartyManager::ShutdownPlayFabParty

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 636 · function

```
void FPlayFabPartyManager::ShutdownPlayFabParty(bool bForceRunSync)
```

AST · строки 636–726

```
638 Вызывает UE_LOGF(LogPlayFabParty, Log, "Shutting down PlayFabParty")
640 Если (bForceRunSync)
642   Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
643     Вызывает check(bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit || bIsPlayFabCoreInit)
644     Вызывает ShutdownPlayFabCore(bForceRunSync)
645     Записывает в bIsPlayFabCoreInit значение false
646     Ветка препроцессора — #else
647       Вызывает check(bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit)
650   Вызывает Logout()
652   Если (bIsPlayFabPartyInit)
654     Вызывает CleanupPlayFabPartySingleton()
655     Записывает в bIsPlayFabPartyInit значение false
658   Если (bIsPlayFabPartyXboxInit)
660     Вызывает CleanupPlayFabPartyXboxSingleton()
661     Записывает в bIsPlayFabPartyXboxInit значение false
664 Иначе
667   Ветка препроцессора — #if _GRDK_EDITION >= 251000 && !WITH_LEGACY_GDK_FOLDER_STRUCTURE
668     Вызывает check(bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit || bIsPlayFabCoreInit)
669     Вызывает ShutdownPlayFabCore(bForceRunSync)
670     Записывает в bIsPlayFabCoreInit значение false
671     Ветка препроцессора — #else
672       Вызывает check(bIsPlayFabPartyInit || bIsPlayFabPartyXboxInit)
675   Вызывает Logout()
677   Если (bIsPlayFabPartyInit)
679     Объявляет — HRESULT ShutdownPFPartySubmitTaskResult = XTaskQueueSubmitCallback( FGDKAsyncTaskQueue::GetGenericSerialQueue(), XTaskQueuePort::Work, nullptr, [](void* context, bool cancel) { CleanupPlayFabPartySingleton(); });
688     Записывает в bIsPlayFabPartyInit значение false
690     Если (!SUCCEEDED(ShutdownPFPartySubmitTaskResult))
692       Вызывает UE_LOGF(LogPlayFabParty, Error, "PlayFabParty failed to upload Shutdown task to process queue. ErrorCode=[%0.8x] ErrorMessage=[%ls]", ShutdownPFPartySubmitTaskResult, *GetPlayFabPartyErrorMessage(ShutdownPFPartySubmitTaskResult))
696   Если (bIsPlayFabPartyXboxInit)
699     Объявляет — HRESULT ShutdownPFPartyXboxSubmitTaskResult = XTaskQueueSubmitCallback( FGDKAsyncTaskQueue::GetGenericSerialQueue(), XTaskQueuePort::Work, nullptr, [](void* context, bool cancel) { CleanupPlayFabPartyXboxSingleton(); });
708     Записывает в bIsPlayFabPartyXboxInit значение false
710     Если (!SUCCEEDED(ShutdownPFPartyXboxSubmitTaskResult))
712       Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabPartyXbox failed to upload Shutdown task to process queue. ErrorCode=[%0.8x] ErrorMessage=[%ls]", ShutdownPFPartyXboxSubmitTaskResult, *GetPlayFabPartyErrorMessage(ShutdownPFPartyXboxSubmitTaskResult))
717 Если (TickHandle.IsValid())
720   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickHandle)
721   Вызывает TickHandle.Reset()
724 Вызывает QOSData.Reset()
```

<a id="sym-541363"></a>

## FPlayFabPartyManager::ShutdownPlayFabParty::__anond39d1c320602

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 684 · function

```
FPlayFabPartyManager::ShutdownPlayFabParty::__anond39d1c320602(void* context, bool cancel)
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — []
685 Вызывает CleanupPlayFabPartySingleton()
```

<a id="sym-541364"></a>

## FPlayFabPartyManager::ShutdownPlayFabParty::__anond39d1c320702

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 704 · function

```
FPlayFabPartyManager::ShutdownPlayFabParty::__anond39d1c320702(void* context, bool cancel)
```

Лямбда AST · строки 704–706

```
703 Захват лямбды — []
705 Вызывает CleanupPlayFabPartyXboxSingleton()
```

<a id="sym-541365"></a>

## FPlayFabPartyManager::CheckLoginStatus

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 728 · function

```
void FPlayFabPartyManager::CheckLoginStatus()
```

AST · строки 728–777

```
730 Если (LocalUserLoginState == EPlayFabPartyLoginState::InProgress)
733   Завершает вызов без значения
736 Объявляет — const double CurrentTimeSeconds = FPlatformTime::Seconds();
738 Если (LocalUserLoginState == EPlayFabPartyLoginState::LoggedIn)
742   Ветка препроцессора — #if _GRDK_EDITION < 251000 || WITH_LEGACY_GDK_FOLDER_STRUCTURE
744     Если (CurrentTimeSeconds < NextLoginRefreshTimeSeconds)
747       Завершает вызов без значения
751     Записывает в NextLoginRefreshTimeSeconds значение FPlatformTime::Seconds() + LoginRefreshDelaySeconds
754     Вызывает RefreshLogin()
757 Иначе
760   Если (CurrentTimeSeconds < NextLoginTimeSeconds)
763     Завершает вызов без значения
767   Объявляет — FPlatformUserId FirstUser = FPlatformMisc::GetPlatformUserForUserIndex(0);
768   Объявляет — TOptional<uint64> LocalXboxUserId = IGDKRuntimeModule::Get().GetXUserIdByPlatformId(FirstUser);
769   Если (!LocalXboxUserId.IsSet())
772     Завершает вызов без значения
775   Вызывает Login(LocalXboxUserId.GetValue())
```

<a id="sym-541366"></a>

## FPlayFabPartyManager::Login

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 779 · function

```
void FPlayFabPartyManager::Login(const uint64 XboxUserId)
```

AST с фрагментами · строки 779–796

```
781 Вызывает check(LocalUserLoginState == EPlayFabPartyLoginState::NeedLogin)
783 Вызывает UE_LOG(LogPlayFabParty, Log, TEXT("Logging into PlayFabParty for user %" UINT64_FMT), XboxUserId)
785 Объявляет — const PartyError CreateXboxLocalChatUserError = Party::PartyXblManager::GetSingleton().CreateLocalChatUser(XboxUserId, nullptr, &PartyXboxLocalChatUser);
786 Если (PARTY_FAILED(CreateXboxLocalChatUserError))
788   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to create Xbox local chat user for PlayFabParty. ErrorCode=[%u] Error=[%ls]", CreateXboxLocalChatUserError, *GetPlayFabPartyErrorMessage(CreateXboxLocalChatUserError))
790   Вызывает Logout()
791   Завершает вызов без значения
794 Записывает в LocalUserXuid значение XboxUserId
795 Записывает в LocalUserLoginState значение EPlayFabPartyLoginState::InProgress
```

<a id="sym-541367"></a>

## FPlayFabPartyManager::RefreshLogin

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 798 · function

```
void FPlayFabPartyManager::RefreshLogin()
```

AST · строки 798–812

```
800 Вызывает check(LocalUserLoginState == EPlayFabPartyLoginState::LoggedIn)
801 Вызывает check(LocalUserXuid > 0)
802 Вызывает check(PartyXboxLocalChatUser)
804 Объявляет — const PartyError LoginToPlayFabError = Party::PartyXblManager::GetSingleton().LoginToPlayFab(PartyXboxLocalChatUser, nullptr);
805 Если (PARTY_FAILED(LoginToPlayFabError))
807   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to login to PlayFabParty. ErrorCode=[%u] Error=[%ls]", LoginToPlayFabError, *GetPlayFabPartyErrorMessage(LoginToPlayFabError))
809   Вызывает Logout()
810   Завершает вызов без значения
```

<a id="sym-541368"></a>

## FPlayFabPartyManager::Logout

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 814 · function

```
void FPlayFabPartyManager::Logout()
```

AST · строки 814–850

```
816 Если (!bIsPlayFabPartyInit)
818   Вызывает check(!PartyLocalUser)
819   Вызывает check(!PartyXboxLocalChatUser)
820   Вызывает check(LocalUserXuid == 0)
821   Вызывает check(LocalUserLoginState == EPlayFabPartyLoginState::NeedLogin)
822   Завершает вызов без значения
825 Если (PartyLocalUser)
827   Объявляет — const PartyError DestroyLocalUserError = Party::PartyManager::GetSingleton().DestroyLocalUser(PartyLocalUser, nullptr);
828   Если (PARTY_FAILED(DestroyLocalUserError))
830     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to destroy PlayFabParty local user. ErrorCode=[%u] Error=[%ls]", DestroyLocalUserError, *GetPlayFabPartyErrorMessage(DestroyLocalUserError))
832   Записывает в PartyLocalUser значение nullptr
835 Если (PartyXboxLocalChatUser)
837   Объявляет — const PartyError DestroyXboxLocalChatUserError = Party::PartyXblManager::GetSingleton().DestroyChatUser(PartyXboxLocalChatUser);
838   Если (PARTY_FAILED(DestroyXboxLocalChatUserError))
840     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to destroy PlayFabParty Xbox local chat user. ErrorCode=[%u] Error=[%ls]", DestroyXboxLocalChatUserError, *GetPlayFabPartyErrorMessage(DestroyXboxLocalChatUserError))
842   Записывает в PartyXboxLocalChatUser значение nullptr
845 Записывает в LocalUserXuid значение 0
846 Записывает в LocalUserLoginState значение EPlayFabPartyLoginState::NeedLogin
847 Ветка препроцессора — #if _GRDK_EDITION < 251000 || WITH_LEGACY_GDK_FOLDER_STRUCTURE // Token refresh is handled automatically after 251000
848   Записывает в NextLoginRefreshTimeSeconds значение 0.0
```

<a id="sym-541369"></a>

## FPlayFabPartyManager::HandleAppSuspended

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 852 · function

```
void FPlayFabPartyManager::HandleAppSuspended()
```

AST · строки 852–861

```
855 Записывает в bIsAppSuspending значение true
857 Вызывает Logout()
860 Вызывает UpdatePlayFabPartyStatus()
```

<a id="sym-541370"></a>

## FPlayFabPartyManager::HandleAppResume

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 863 · function

```
void FPlayFabPartyManager::HandleAppResume()
```

AST · строки 863–870

```
866 Записывает в bIsAppSuspending значение false
869 Вызывает UpdatePlayFabPartyStatus()
```

<a id="sym-541371"></a>

## FPlayFabPartyManager::HandleNetworkInitializationChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 872 · function

```
void FPlayFabPartyManager::HandleNetworkInitializationChanged(bool bNetworkInitializationStatus)
```

AST · строки 872–879

```
875 Записывает в bIsNetworkReady значение bNetworkInitializationStatus
878 Вызывает UpdatePlayFabPartyStatus()
```

<a id="sym-541372"></a>

## FPlayFabPartyManager::HandleQOSDataRequested

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 881 · function

```
void FPlayFabPartyManager::HandleQOSDataRequested(FName SessionName)
```

AST · строки 881–915

```
883 Объявляет — IOnlineSubsystem* OnlineSubsystemGDK = IOnlineSubsystem::Get(GDK_SUBSYSTEM);
884 Если (!OnlineSubsystemGDK)
886   Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to write QOS data due to null OSS. SessionName=[%ls]", *SessionName.ToString())
887   Завершает вызов без значения
890 Объявляет — IOnlineSessionPtr OnlineSessionInterface = OnlineSubsystemGDK->GetSessionInterface();
891 Если (!OnlineSessionInterface.IsValid())
893   Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to write QOS data due to null OSS session interface. SessionName=[%ls]", *SessionName.ToString())
894   Завершает вызов без значения
897 Объявляет — FNamedOnlineSession* Session = OnlineSessionInterface->GetNamedSession(SessionName);
898 Если (!Session)
900   Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to write QOS data due to missing named session. SessionName=[%ls]", *SessionName.ToString())
901   Завершает вызов без значения
905 Вызывает Session->SessionSettings.Set(SETTING_QOS, QOSData.Get(FString()), EOnlineDataAdvertisementType::DontAdvertise)
907 Если (QOSData.IsSet())
909   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Wrote QOS data to session settings successfully. SessionName=[%ls]", *SessionName.ToString())
911 Иначе
913   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Wrote Empty QOS data to session settings due to empty cached value. SessionName=[%ls]", *SessionName.ToString())
```

<a id="sym-541373"></a>

## FPlayFabPartyManager::Tick

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 917 · function

```
bool FPlayFabPartyManager::Tick(float DeltaSeconds)
```

AST · строки 917–928

```
919 Если (bIsPlayFabPartyInit && bIsPlayFabPartyXboxInit)
921   Вызывает ProcessPlayFabPartyEvents()
922   Вызывает ProcessPlayFabPartyXboxEvents()
924   Вызывает CheckLoginStatus()
927 Возвращает true
```

<a id="sym-541374"></a>

## FPlayFabPartyManager::ProcessPlayFabPartyEvents

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 930 · function

```
void FPlayFabPartyManager::ProcessPlayFabPartyEvents()
```

AST · строки 930–1050

```
932 Объявляет — uint32 StateChangeCount = 0u;
933 Объявляет — Party::PartyStateChangeArray StateChangesArray = nullptr;
935 Объявляет — Party::PartyManager& PlayFabPartyManager = Party::PartyManager::GetSingleton();
937 Объявляет — const PartyError StartProcessingStateChangesResult = PlayFabPartyManager.StartProcessingStateChanges(&StateChangeCount, &StateChangesArray);
938 Если (PARTY_FAILED(StartProcessingStateChangesResult))
940   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start processing PlayFabParty state changes. ErrorCode=[%u] Error=[%ls]", StartProcessingStateChangesResult, *GetPlayFabPartyErrorMessage(StartProcessingStateChangesResult))
941   Завершает вызов без значения
944 Цикл — for (uint32 StateIndex = 0; StateIndex < StateChangeCount; ++StateIndex)
946   Объявляет — const Party::PartyStateChange* StateChange = StateChangesArray[StateIndex];
947   Если (!ensure(StateChange))
949     Переходит к следующей итерации — continue;
952   Выбор ветви — switch (StateChange->stateChangeType)
954     Ветка Party::PartyStateChangeType::RegionsChanged
956       Вызывает HandleRegionsChanged(static_cast<const Party::PartyRegionsChangedStateChange*>(StateChange))
957       Выходит из ближайшего цикла или switch — break;
958     Ветка Party::PartyStateChangeType::ConnectToNetworkCompleted
960       Вызывает HandleConnectToNetworkCompleted(static_cast<const Party::PartyConnectToNetworkCompletedStateChange*>(StateChange))
961       Выходит из ближайшего цикла или switch — break;
962     Ветка Party::PartyStateChangeType::AuthenticateLocalUserCompleted
964       Вызывает HandleAuthenticateLocalUserCompleted(static_cast<const Party::PartyAuthenticateLocalUserCompletedStateChange*>(StateChange))
965       Выходит из ближайшего цикла или switch — break;
966     Ветка Party::PartyStateChangeType::CreateEndpointCompleted
968       Вызывает HandleCreateEndpointCompleted(static_cast<const Party::PartyCreateEndpointCompletedStateChange*>(StateChange))
969       Выходит из ближайшего цикла или switch — break;
970     Ветка Party::PartyStateChangeType::EndpointDestroyed
972       Вызывает HandleEndpointDestroyed(static_cast<const Party::PartyEndpointDestroyedStateChange*>(StateChange))
973       Выходит из ближайшего цикла или switch — break;
974     Ветка Party::PartyStateChangeType::NetworkDestroyed
976       Вызывает HandleNetworkDestroyed(static_cast<const Party::PartyNetworkDestroyedStateChange*>(StateChange))
977       Выходит из ближайшего цикла или switch — break;
978     Ветка Party::PartyStateChangeType::EndpointMessageReceived
980       Вызывает HandleEndpointMessageReceived(static_cast<const Party::PartyEndpointMessageReceivedStateChange*>(StateChange))
981       Выходит из ближайшего цикла или switch — break;
982     Ветка Party::PartyStateChangeType::CreateInvitationCompleted
984       Вызывает HandleCreateInvitationCompleted(static_cast<const Party::PartyCreateInvitationCompletedStateChange*>(StateChange))
985       Выходит из ближайшего цикла или switch — break;
986     Ветка Party::PartyStateChangeType::LeaveNetworkCompleted
988       Вызывает HandleLeaveNetworkCompleted(static_cast<const Party::PartyLeaveNetworkCompletedStateChange*>(StateChange))
989       Выходит из ближайшего цикла или switch — break;
992     Ветка Party::PartyStateChangeType::DestroyLocalUserCompleted
993     Ветка Party::PartyStateChangeType::CreateNewNetworkCompleted
994     Ветка Party::PartyStateChangeType::NetworkConfigurationMadeAvailable
995     Ветка Party::PartyStateChangeType::NetworkDescriptorChanged
996     Ветка Party::PartyStateChangeType::LocalUserRemoved
997     Ветка Party::PartyStateChangeType::RemoveLocalUserCompleted
998     Ветка Party::PartyStateChangeType::LocalUserKicked
999     Ветка Party::PartyStateChangeType::DestroyEndpointCompleted
1000     Ветка Party::PartyStateChangeType::EndpointCreated
1001     Ветка Party::PartyStateChangeType::RemoteDeviceCreated
1002     Ветка Party::PartyStateChangeType::RemoteDeviceDestroyed
1003     Ветка Party::PartyStateChangeType::RemoteDeviceJoinedNetwork
1004     Ветка Party::PartyStateChangeType::RemoteDeviceLeftNetwork
1005     Ветка Party::PartyStateChangeType::DevicePropertiesChanged
1006     Ветка Party::PartyStateChangeType::DataBuffersReturned
1007     Ветка Party::PartyStateChangeType::EndpointPropertiesChanged
1008     Ветка Party::PartyStateChangeType::SynchronizeMessagesBetweenEndpointsCompleted
1009     Ветка Party::PartyStateChangeType::RevokeInvitationCompleted
1010     Ветка Party::PartyStateChangeType::InvitationCreated
1011     Ветка Party::PartyStateChangeType::InvitationDestroyed
1012     Ветка Party::PartyStateChangeType::NetworkPropertiesChanged
1013     Ветка Party::PartyStateChangeType::KickDeviceCompleted
1014     Ветка Party::PartyStateChangeType::KickUserCompleted
1015     Ветка Party::PartyStateChangeType::CreateChatControlCompleted
1016     Ветка Party::PartyStateChangeType::DestroyChatControlCompleted
1017     Ветка Party::PartyStateChangeType::ChatControlCreated
1018     Ветка Party::PartyStateChangeType::ChatControlDestroyed
1019     Ветка Party::PartyStateChangeType::SetChatAudioEncoderBitrateCompleted
1020     Ветка Party::PartyStateChangeType::ChatTextReceived
1021     Ветка Party::PartyStateChangeType::VoiceChatTranscriptionReceived
1022     Ветка Party::PartyStateChangeType::SetChatAudioInputCompleted
1023     Ветка Party::PartyStateChangeType::SetChatAudioOutputCompleted
1024     Ветка Party::PartyStateChangeType::LocalChatAudioInputChanged
1025     Ветка Party::PartyStateChangeType::LocalChatAudioOutputChanged
1026     Ветка Party::PartyStateChangeType::SetTextToSpeechProfileCompleted
1027     Ветка Party::PartyStateChangeType::SynthesizeTextToSpeechCompleted
1028     Ветка Party::PartyStateChangeType::SetLanguageCompleted
1029     Ветка Party::PartyStateChangeType::SetTranscriptionOptionsCompleted
1030     Ветка Party::PartyStateChangeType::SetTextChatOptionsCompleted
1031     Ветка Party::PartyStateChangeType::ChatControlPropertiesChanged
1032     Ветка Party::PartyStateChangeType::ChatControlJoinedNetwork
1033     Ветка Party::PartyStateChangeType::ChatControlLeftNetwork
1034     Ветка Party::PartyStateChangeType::ConnectChatControlCompleted
1035     Ветка Party::PartyStateChangeType::DisconnectChatControlCompleted
1036     Ветка Party::PartyStateChangeType::PopulateAvailableTextToSpeechProfilesCompleted
1037     Ветка Party::PartyStateChangeType::ConfigureAudioManipulationVoiceStreamCompleted
1038     Ветка Party::PartyStateChangeType::ConfigureAudioManipulationCaptureStreamCompleted
1039     Ветка Party::PartyStateChangeType::ConfigureAudioManipulationRenderStreamCompleted
1040       Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab Unhandled(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1041       Выходит из ближайшего цикла или switch — break;
1045 Объявляет — const PartyError StopProcessingStateChangesResult = PlayFabPartyManager.FinishProcessingStateChanges(StateChangeCount, StateChangesArray);
1046 Если (PARTY_FAILED(StopProcessingStateChangesResult))
1048   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to finish processing PlayFabParty state changes. ErrorCode=[%u] Error=[%ls]", StopProcessingStateChangesResult, *GetPlayFabPartyErrorMessage(StopProcessingStateChangesResult))
```

<a id="sym-541375"></a>

## FPlayFabPartyManager::HandleRegionsChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1052 · function

```
void FPlayFabPartyManager::HandleRegionsChanged(const Party::PartyRegionsChangedStateChange * const StateChange)
```

AST · строки 1052–1090

```
1054 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab RegionsChanged(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1056 Если (StateChange->result != Party::PartyStateChangeResult::Succeeded)
1058   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to query region information from Azure. ErrorCode=[%u] Error=[%ls]", StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1059   Завершает вызов без значения
1062 Объявляет — uint32 RegionCount = 0;
1063 Объявляет — const Party::PartyRegion* RegionList = nullptr;
1064 Объявляет — const PartyError GetRegionsError = Party::PartyManager::GetSingleton().GetRegions(&RegionCount, &RegionList);
1065 Если (PARTY_FAILED(GetRegionsError))
1067   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to get region information from PlayFab. ErrorCode=[%u] Error=[%ls]", GetRegionsError, *GetPlayFabPartyErrorMessage(GetRegionsError))
1068   Завершает вызов без значения
1072 Объявляет — FString QOSString;
1073 Объявляет — FJsonWriter JsonWriter = FJsonWriterFactory::Create(&QOSString, 0);
1074 Вызывает JsonWriter->WriteObjectStart()
1075 Цикл — for (uint32 Index = 0; Index < RegionCount; ++Index)
1077   Объявляет — const Party::PartyRegion* Region = &RegionList[Index];
1079   Вызывает JsonWriter->WriteObjectStart(FString(ANSI_TO_TCHAR(Region->regionName)))
1081   Вызывает JsonWriter->WriteValue(TEXT("latency"), static_cast<int64>(Region->roundTripLatencyInMilliseconds))
1083   Вызывает JsonWriter->WriteObjectEnd()
1085 Вызывает JsonWriter->WriteObjectEnd()
1086 Вызывает JsonWriter->Close()
1089 Вызывает QOSData.Emplace(MoveTemp(QOSString))
```

<a id="sym-541376"></a>

## FPlayFabPartyManager::HandleConnectToNetworkCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1092 · function

```
void FPlayFabPartyManager::HandleConnectToNetworkCompleted(const Party::PartyConnectToNetworkCompletedStateChange * const StateChange)
```

AST · строки 1092–1126

```
1094 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab ConnectToNetworkCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1096 Если (!StateChange->asyncIdentifier)
1098   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received network connected event with invalid socket context")
1099   Завершает вызов без значения
1102 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(reinterpret_cast<uint64>(StateChange->asyncIdentifier));
1103 Если (!Socket)
1105   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received network connected event after socket went away")
1106   Завершает вызов без значения
1109 Если (!Socket->IsServer())
1111   Записывает в bIsNetworkConnected значение true
1114 Если (StateChange->result != Party::PartyStateChangeResult::Succeeded)
1116   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to connect to PlayFabParty network. Result=[%u] ErrorCode=[%u] Error=[%ls]", static_cast<uint32>(StateChange->result), StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1117   Вызывает Socket->Close()
1118   Завершает вызов без значения
1122 Вызывает PartyToSocketContextMap.Add(StateChange->network, Socket->GetContext())
1125 Вызывает Socket->HandleConnectToNetworkComplete()
```

<a id="sym-541377"></a>

## FPlayFabPartyManager::HandleAuthenticateLocalUserCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1128 · function

```
void FPlayFabPartyManager::HandleAuthenticateLocalUserCompleted(const Party::PartyAuthenticateLocalUserCompletedStateChange * const StateChange)
```

AST · строки 1128–1157

```
1130 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab AuthenticateLocalUserCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1132 Если (!StateChange->asyncIdentifier)
1134   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received local user auth event with invalid socket context")
1135   Завершает вызов без значения
1138 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(reinterpret_cast<uint64>(StateChange->asyncIdentifier));
1139 Если (!Socket)
1141   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received local user auth event after socket went away")
1142   Завершает вызов без значения
1145 Если (StateChange->result != Party::PartyStateChangeResult::Succeeded)
1147   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to authenticate with PlayFabParty network. Result=[%u] ErrorCode=[%u] Error=[%ls]", static_cast<uint32>(StateChange->result), StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1148   Если (StateChange->result == Party::PartyStateChangeResult::UserNotAuthorized)
1150     Вызывает Socket->HandleAuthorizationFailure()
1151     Завершает вызов без значения
1153   Вызывает Socket->Close()
1154   Завершает вызов без значения
1156 Вызывает Socket->HandleLocalUserAuthenticationComplete()
```

<a id="sym-541378"></a>

## FPlayFabPartyManager::HandleCreateEndpointCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1159 · function

```
void FPlayFabPartyManager::HandleCreateEndpointCompleted(const Party::PartyCreateEndpointCompletedStateChange * const StateChange)
```

AST · строки 1159–1184

```
1161 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab CreateEndpointCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1163 Если (!StateChange->asyncIdentifier)
1165   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received create endpoint completed event with invalid socket context")
1166   Завершает вызов без значения
1169 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(reinterpret_cast<uint64>(StateChange->asyncIdentifier));
1170 Если (!Socket)
1172   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received create endpoint completed event after socket went away")
1173   Завершает вызов без значения
1176 Если (StateChange->result != Party::PartyStateChangeResult::Succeeded)
1178   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to create local endpoint with PlayFabParty network. Result=[%u] ErrorCode=[%u] Error=[%ls]", static_cast<uint32>(StateChange->result), StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1179   Вызывает Socket->Close()
1180   Завершает вызов без значения
1183 Вызывает Socket->HandleCreateLocalEndpointComplete()
```

<a id="sym-541379"></a>

## FPlayFabPartyManager::HandleEndpointDestroyed

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1186 · function

```
void FPlayFabPartyManager::HandleEndpointDestroyed(const Party::PartyEndpointDestroyedStateChange * const StateChange)
```

AST · строки 1186–1216

```
1188 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab EndpointDestroyed(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1190 Объявляет — uint64* SocketContextPtr = PartyToSocketContextMap.Find(StateChange->network);
1191 Если (!SocketContextPtr)
1194   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received endpoint destroyed from unknown network. Address=[%ls]", *FPlayFabPartyInternetAddr(*StateChange->endpoint).ToString(true))
1195   Завершает вызов без значения
1198 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(*SocketContextPtr);
1199 Если (!Socket)
1201   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received endpoint destroyed event after socket went away")
1202   Завершает вызов без значения
1206 Объявляет — FPlayFabPartyInternetAddr SocketAddress;
1207 Вызывает Socket->GetAddress(SocketAddress)
1209 Объявляет — const FPlayFabPartyInternetAddr DestroyedAddress(*StateChange->endpoint);
1211 Если (SocketAddress == DestroyedAddress)
1214   Вызывает Socket->Close()
```

<a id="sym-541380"></a>

## FPlayFabPartyManager::HandleNetworkDestroyed

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1218 · function

```
void FPlayFabPartyManager::HandleNetworkDestroyed(const Party::PartyNetworkDestroyedStateChange * const StateChange)
```

AST · строки 1218–1239

```
1220 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab NetworkDestroyed(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1222 Объявляет — uint64 SocketContext = 0;
1223 Если (!PartyToSocketContextMap.RemoveAndCopyValue(StateChange->network, SocketContext))
1226   Завершает вызов без значения
1229 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(SocketContext);
1230 Если (!Socket)
1232   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received network destroyed event after socket went away")
1233   Завершает вызов без значения
1238 Вызывает Socket->Close()
```

<a id="sym-541381"></a>

## FPlayFabPartyManager::HandleEndpointMessageReceived

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1241 · function

```
void FPlayFabPartyManager::HandleEndpointMessageReceived(const Party::PartyEndpointMessageReceivedStateChange * const StateChange)
```

AST · строки 1241–1268

```
1243 Объявляет — uint64* SocketContextPtr = PartyToSocketContextMap.Find(StateChange->network);
1244 Если (!SocketContextPtr)
1246   Вызывает check(StateChange->senderEndpoint != nullptr)
1249   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received packet from unknown network endpoint. Address=[%ls]", *FPlayFabPartyInternetAddr(*StateChange->senderEndpoint).ToString(true))
1250   Завершает вызов без значения
1253 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(*SocketContextPtr);
1254 Если (!Socket)
1256   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received endpoint message event after socket went away")
1257   Завершает вызов без значения
1260 Объявляет — FPlayFabPartyPendingPacket Packet;
1261 Вызывает Packet.Data.Append(static_cast<const uint8*>(StateChange->messageBuffer), StateChange->messageSize)
1262 Если (ensure(StateChange->senderEndpoint))
1264   Записывает в Packet.Sender значение FPlayFabPartyInternetAddr(*StateChange->senderEndpoint)
1267 Вызывает Socket->HandleEndpointMessageReceived(MoveTemp(Packet))
```

<a id="sym-541382"></a>

## FPlayFabPartyManager::HandleCreateInvitationCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1270 · function

```
void FPlayFabPartyManager::HandleCreateInvitationCompleted(const Party::PartyCreateInvitationCompletedStateChange * const StateChange)
```

AST · строки 1270–1282

```
1272 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab CreateInvitationCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1274 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(reinterpret_cast<uint64>(StateChange->asyncIdentifier));
1275 Если (!Socket)
1277   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received CreateInvitationCompleted event after socket went away")
1278   Завершает вызов без значения
1281 Вызывает Socket->HandleCreateInvitationCompleted(StateChange->invitation, StateChange->result == Party::PartyStateChangeResult::Succeeded)
```

<a id="sym-541383"></a>

## FPlayFabPartyManager::HandleLeaveNetworkCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1284 · function

```
void FPlayFabPartyManager::HandleLeaveNetworkCompleted(const Party::PartyLeaveNetworkCompletedStateChange * StateChange)
```

AST · строки 1284–1289

```
1286 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFab PartyLeaveNetworkCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1288 Записывает в bIsNetworkConnected значение false
```

<a id="sym-541384"></a>

## FPlayFabPartyManager::ProcessPlayFabPartyXboxEvents

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1291 · function

```
void FPlayFabPartyManager::ProcessPlayFabPartyXboxEvents()
```

AST · строки 1291–1347

```
1293 Вызывает GDK_SCOPE_NOT_TIME_SENSITIVE()
1295 Объявляет — uint32 StateChangeCount = 0u;
1296 Объявляет — Party::PartyXblStateChangeArray StateChangesArray = nullptr;
1298 Объявляет — Party::PartyXblManager& PlayFabPartyXblManager = Party::PartyXblManager::GetSingleton();
1301 Объявляет — const PartyError StartProcessingStateChangesResult = PlayFabPartyXblManager.StartProcessingStateChanges(&StateChangeCount, &StateChangesArray);
1302 Если (PARTY_FAILED(StartProcessingStateChangesResult))
1304   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start processing PlayFabParty Xbox state changes. ErrorCode=[%u] Error=[%ls]", StartProcessingStateChangesResult, *GetPlayFabPartyErrorMessage(StartProcessingStateChangesResult))
1305   Завершает вызов без значения
1309 Цикл — for (uint32 StateIndex = 0; StateIndex < StateChangeCount; ++StateIndex)
1311   Объявляет — const Party::PartyXblStateChange* StateChange = StateChangesArray[StateIndex];
1312   Если (!ensure(StateChange))
1314     Переходит к следующей итерации — continue;
1317   Выбор ветви — switch (StateChange->stateChangeType)
1319     Ветка Party::PartyXblStateChangeType::CreateLocalChatUserCompleted
1321       Вызывает HandleXboxCreateLocalChatUserCompleted(static_cast<const Party::PartyXblCreateLocalChatUserCompletedStateChange*>(StateChange))
1322       Выходит из ближайшего цикла или switch — break;
1323     Ветка Party::PartyXblStateChangeType::LoginToPlayFabCompleted
1325       Вызывает HandleLoginToPlayFabCompleted(static_cast<const Party::PartyXblLoginToPlayFabCompletedStateChange*>(StateChange))
1326       Выходит из ближайшего цикла или switch — break;
1327     Ветка Party::PartyXblStateChangeType::GetEntityIdsFromXboxLiveUserIdsCompleted
1329       Вызывает HandleGetEntityIdsFromXboxLiveUserIdsCompleted(static_cast<const Party::PartyXblGetEntityIdsFromXboxLiveUserIdsCompletedStateChange*>(StateChange))
1330       Выходит из ближайшего цикла или switch — break;
1333     Ветка Party::PartyXblStateChangeType::LocalChatUserDestroyed
1334     Ветка Party::PartyXblStateChangeType::RequiredChatPermissionInfoChanged
1335     Ветка Party::PartyXblStateChangeType::TokenAndSignatureRequested
1336       Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFabParty Xbox Unhandled(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1337       Выходит из ближайшего цикла или switch — break;
1342 Объявляет — const PartyError StopProcessingStateChangesResult = PlayFabPartyXblManager.FinishProcessingStateChanges(StateChangeCount, StateChangesArray);
1343 Если (PARTY_FAILED(StopProcessingStateChangesResult))
1345   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to finish processing PlayFabParty Xbox state changes. ErrorCode=[%u] Error=[%ls]", StopProcessingStateChangesResult, *GetPlayFabPartyErrorMessage(StopProcessingStateChangesResult))
```

<a id="sym-541385"></a>

## FPlayFabPartyManager::HandleXboxCreateLocalChatUserCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1349 · function

```
void FPlayFabPartyManager::HandleXboxCreateLocalChatUserCompleted(const Party::PartyXblCreateLocalChatUserCompletedStateChange * const StateChange)
```

AST · строки 1349–1371

```
1351 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFabParty Xbox XboxCreateLocalChatUserCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1353 Если (StateChange->result != Party::PartyXblStateChangeResult::Succeeded)
1355   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabParty create local chat user failed. Result=[%u] ErrorCode=[%u] Error=[%ls]", EnumToUnderlyingType(StateChange->result), StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1357   Вызывает Logout()
1358   Завершает вызов без значения
1361 Вызывает UE_LOGF(LogPlayFabParty, Log, "Successfully created PlayFabXbox Local Chat User")
1363 Объявляет — const PartyError LoginToPlayFabError = Party::PartyXblManager::GetSingleton().LoginToPlayFab(PartyXboxLocalChatUser, nullptr);
1364 Если (PARTY_FAILED(LoginToPlayFabError))
1366   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to login to PlayFabParty. ErrorCode=[%u] Error=[%ls]", LoginToPlayFabError, *GetPlayFabPartyErrorMessage(LoginToPlayFabError))
1368   Вызывает Logout()
1369   Завершает вызов без значения
```

<a id="sym-541386"></a>

## FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1374 · function

```
void FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityToken(const Party::PartyXblLoginToPlayFabCompletedStateChange * const StateChange)
```

AST с фрагментами · строки 1374–1407

```
1376 Если (LocalUserLoginState == EPlayFabPartyLoginState::LoggedIn && PartyLocalUser)
1379   Объявляет — const PartyError UpdateTokenError = PartyLocalUser->UpdateEntityToken(StateChange->titlePlayerEntityToken);
1380   Если (PARTY_FAILED(UpdateTokenError))
1382     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to update our PlayFabParty local user token. ErrorCode=[%u] Error=[%ls]", UpdateTokenError, *GetPlayFabPartyErrorMessage(UpdateTokenError))
1384   Иначе
1386     Вызывает UE_LOG(LogPlayFabParty, Log, TEXT("Successfully refreshed login token for %") UINT64_FMT, LocalUserXuid)
1389 Иначе
1389   Если (LocalUserLoginState == EPlayFabPartyLoginState::InProgress)
1392     Вызывает UE_LOG(LogPlayFabParty, Log, TEXT("Successfully logged into PlayFabParty for %") UINT64_FMT, LocalUserXuid)
1394     Объявляет — const PartyError CreateLocalUserError = Party::PartyManager::GetSingleton().CreateLocalUser(StateChange->entityId, StateChange->titlePlayerEntityToken, &PartyLocalUser);
1395     Если (PARTY_FAILED(CreateLocalUserError))
1397       Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to create our PlayFabParty local user. ErrorCode=[%u] Error=[%ls]", CreateLocalUserError, *GetPlayFabPartyErrorMessage(CreateLocalUserError))
1399       Записывает в NextLoginTimeSeconds значение FPlatformTime::Seconds() + LoginFailureDelaySeconds
1400       Вызывает Logout()
1401       Завершает вызов без значения
1404     Записывает в NextLoginRefreshTimeSeconds значение FPlatformTime::Seconds() + LoginRefreshDelaySeconds
1405     Записывает в LocalUserLoginState значение EPlayFabPartyLoginState::LoggedIn
```

<a id="sym-541387"></a>

## FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1411 · function

```
void FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle()
```

AST с фрагментами · строки 1411–1496

```
1413 Если (LocalUserLoginState == EPlayFabPartyLoginState::InProgress)
1416   Вызывает UE_LOG(LogPlayFabParty, Log, TEXT("Successfully logged into PlayFabParty for %") UINT64_FMT, LocalUserXuid)
1418   Объявляет — HRESULT CreateLocalUserResult = AsyncGDKTask( [weakThis = this->AsWeak()](XAsyncBlock* PFCoreLoginAsyncBlock) -> HRESULT { if (TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin()) { FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(PFPartyManagerPtr->LocalUserXuid); PFAuthenticationLoginWithXUserRequest LoginRequest{}; LoginRequest.createAccount = true; LoginRequest.user = UserHandle; HRESULT Result = PFAuthenticationLoginWithXUserAsync(PFPartyManagerPtr->PFCoreServiceHandle, &LoginRequest, PFCoreLoginAsyncBlock); return Result; } UE_LOGF(LogPlayFabParty, Warning, "[PlayFabCoreCreateLocalUser StartGDKTask] PlayFabManager was destroyed before the async block was executed"); return E_ABORT; }, [weakThis = this->AsWeak()](XAsyncBlock* PFCoreLoginAsyncBlock) { TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin(); if (!PFPartyManagerPtr) { UE_LOGF(LogPlayFabParty, Warning, "[PlayFabCoreCreateLocalUser GDKTaskCallback] PlayFabManager was destroyed before the async block was executed"); return; } if (PFPartyManagerPtr->LocalUserLoginState != EPlayFabPartyLoginState::InProgress) { UE_LOGF(LogPlayFabParty, Log, "[PlayFabCoreCreateLocalUser GDKTaskCallback] Current user was logged out before login operation completed"); return; } std::vector<char> LoginResultBuffer; PFAuthenticationLoginResult const* LoginResult; size_t BufferSize; HRESULT PFCoreLoginResult = PFAuthenticationLoginWithXUserGetResultSize(PFCoreLoginAsyncBlock, &BufferSize); if (FAILED(PFCoreLoginResult)) { UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to get login result size. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreLoginResult, *GetPlayFabPartyErrorMessage(PFCoreLoginResult)); PFPartyManagerPtr->NextLoginTimeSeconds = FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds; PFPartyManagerPtr->Logout(); return; } LoginResultBuffer.resize(BufferSize); PFEntityHandle EntityHandle{ nullptr }; PFCoreLoginResult = PFAuthenticationLoginWithXUserGetResult(PFCoreLoginAsyncBlock, &EntityHandle, LoginResultBuffer.size(), LoginResultBuffer.data(), &LoginResult, nullptr); if (FAILED(PFCoreLoginResult)) { UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to get login result data. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreLoginResult, *GetPlayFabPartyErrorMessage(PFCoreLoginResult)); PFPartyManagerPtr->NextLoginTimeSeconds = FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds; PFPartyManagerPtr->Logout(); return; } const PartyError CreateLocalUserError = Party::PartyManager::GetSingleton().CreateLocalUser(EntityHandle, &PFPartyManagerPtr->PartyLocalUser); if (PARTY_FAILED(CreateLocalUserError)) { UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to create local user. ErrorCode=[%0.8x] ErrorMessage=[%ls]", CreateLocalUserError, *GetPlayFabPartyErrorMessage(CreateLocalUserError)); PFPartyManagerPtr->NextLoginTimeSeconds = FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds; PFPartyManagerPtr->Logout(); return; } UE_LOGF(LogPlayFabParty, Log, "PlayFabCore login operation SUCCEEDED for XBOX user. PlayerID -> %ls", *FString(LoginResult->playFabId)); PFPartyManagerPtr->XboxUserIdToPlayFabEntityHandleMap.Add(PFPartyManagerPtr->LocalUserXuid, EntityHandle); PFPartyManagerPtr->LocalUserLoginState = EPlayFabPartyLoginState::LoggedIn; } , FGDKAsyncTaskQueue::GetGenericSerialQueue());
1489   Если (FAILED(CreateLocalUserResult))
1491     Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to start login process for user. ErrorCode=[%0.8x] ErrorMessage=[%ls]", CreateLocalUserResult, *GetPlayFabPartyErrorMessage(CreateLocalUserResult))
1492     Записывает в NextLoginTimeSeconds значение FPlatformTime::Seconds() + LoginFailureDelaySeconds
1493     Вызывает Logout()
```

<a id="sym-541388"></a>

## FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle::__anond39d1c320802

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1420 · function

```
HRESULT FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle::__anond39d1c320802(XAsyncBlock* PFCoreLoginAsyncBlock)
```

Лямбда AST · строки 1420–1434

```
1419 Захват лямбды — [weakThis = this->AsWeak()]
1421 Если (TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin())
1423   Объявляет — FGDKUserHandle UserHandle = IGDKRuntimeModule::Get().GetUserHandleByXUserId(PFPartyManagerPtr->LocalUserXuid);
1424   Объявляет — PFAuthenticationLoginWithXUserRequest LoginRequest{};
1425   Записывает в LoginRequest.createAccount значение true
1426   Записывает в LoginRequest.user значение UserHandle
1427   Объявляет — HRESULT Result = PFAuthenticationLoginWithXUserAsync(PFPartyManagerPtr->PFCoreServiceHandle, &LoginRequest, PFCoreLoginAsyncBlock);
1429   Возвращает Result
1432 Вызывает UE_LOGF(LogPlayFabParty, Warning, "[PlayFabCoreCreateLocalUser StartGDKTask] PlayFabManager was destroyed before the async block was executed")
1433 Возвращает E_ABORT
```

<a id="sym-541389"></a>

## FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle::__anond39d1c320902

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1436 · function

```
FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityHandle::__anond39d1c320902(XAsyncBlock* PFCoreLoginAsyncBlock)
```

Лямбда AST · строки 1436–1486

```
1435 Захват лямбды — [weakThis = this->AsWeak()]
1437 Объявляет — TSharedPtr<FPlayFabPartyManager> PFPartyManagerPtr = weakThis.Pin();
1438 Если (!PFPartyManagerPtr)
1440   Вызывает UE_LOGF(LogPlayFabParty, Warning, "[PlayFabCoreCreateLocalUser GDKTaskCallback] PlayFabManager was destroyed before the async block was executed")
1441   Завершает вызов без значения
1444 Если (PFPartyManagerPtr->LocalUserLoginState != EPlayFabPartyLoginState::InProgress)
1446   Вызывает UE_LOGF(LogPlayFabParty, Log, "[PlayFabCoreCreateLocalUser GDKTaskCallback] Current user was logged out before login operation completed")
1447   Завершает вызов без значения
1450 Объявляет — std::vector<char> LoginResultBuffer;
1451 Объявляет — PFAuthenticationLoginResult const* LoginResult;
1452 Объявляет — size_t BufferSize;
1453 Объявляет — HRESULT PFCoreLoginResult = PFAuthenticationLoginWithXUserGetResultSize(PFCoreLoginAsyncBlock, &BufferSize);
1454 Если (FAILED(PFCoreLoginResult))
1456   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to get login result size. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreLoginResult, *GetPlayFabPartyErrorMessage(PFCoreLoginResult))
1457   Записывает в PFPartyManagerPtr->NextLoginTimeSeconds значение FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds
1458   Вызывает PFPartyManagerPtr->Logout()
1459   Завершает вызов без значения
1462 Вызывает LoginResultBuffer.resize(BufferSize)
1463 Объявляет — PFEntityHandle EntityHandle{ nullptr };
1464 Записывает в PFCoreLoginResult значение PFAuthenticationLoginWithXUserGetResult(PFCoreLoginAsyncBlock, &EntityHandle, LoginResultBuffer.size(), LoginResultBuffer.data(), &LoginResult, nullptr)
1465 Если (FAILED(PFCoreLoginResult))
1467   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to get login result data. ErrorCode=[%0.8x] ErrorMessage=[%ls]", PFCoreLoginResult, *GetPlayFabPartyErrorMessage(PFCoreLoginResult))
1468   Записывает в PFPartyManagerPtr->NextLoginTimeSeconds значение FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds
1469   Вызывает PFPartyManagerPtr->Logout()
1470   Завершает вызов без значения
1473 Объявляет — const PartyError CreateLocalUserError = Party::PartyManager::GetSingleton().CreateLocalUser(EntityHandle, &PFPartyManagerPtr->PartyLocalUser);
1474 Если (PARTY_FAILED(CreateLocalUserError))
1476   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabCore failed to create local user. ErrorCode=[%0.8x] ErrorMessage=[%ls]", CreateLocalUserError, *GetPlayFabPartyErrorMessage(CreateLocalUserError))
1477   Записывает в PFPartyManagerPtr->NextLoginTimeSeconds значение FPlatformTime::Seconds() + PFPartyManagerPtr->LoginFailureDelaySeconds
1478   Вызывает PFPartyManagerPtr->Logout()
1479   Завершает вызов без значения
1482 Вызывает UE_LOGF(LogPlayFabParty, Log, "PlayFabCore login operation SUCCEEDED for XBOX user. PlayerID -> %ls", *FString(LoginResult->playFabId))
1484 Вызывает PFPartyManagerPtr->XboxUserIdToPlayFabEntityHandleMap.Add(PFPartyManagerPtr->LocalUserXuid, EntityHandle)
1485 Записывает в PFPartyManagerPtr->LocalUserLoginState значение EPlayFabPartyLoginState::LoggedIn
```

<a id="sym-541390"></a>

## FPlayFabPartyManager::HandleLoginToPlayFabCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1499 · function

```
void FPlayFabPartyManager::HandleLoginToPlayFabCompleted(const Party::PartyXblLoginToPlayFabCompletedStateChange * const StateChange)
```

AST · строки 1499–1526

```
1501 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFabParty Xbox LoginToPlayFabCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1503 Если (StateChange->result != Party::PartyXblStateChangeResult::Succeeded)
1505   Вызывает UE_LOGF(LogPlayFabParty, Warning, "PlayFabParty login failed. Result=[%u] ErrorCode=[%u] Error=[%ls]", EnumToUnderlyingType(StateChange->result), StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1507   Записывает в NextLoginTimeSeconds значение FPlatformTime::Seconds() + LoginFailureDelaySeconds
1508   Вызывает Logout()
1509   Завершает вызов без значения
1513 Если (LocalUserXuid > 0 && XboxUserIdToPlayFabEntityIdMap.Find(LocalUserXuid) == nullptr)
1515   Вызывает XboxUserIdToPlayFabEntityIdMap.Emplace(LocalUserXuid, StateChange->entityId)
1519 Вызывает XboxUserIdToPlayFabEntityTokenMap.Emplace(LocalUserXuid, StateChange->titlePlayerEntityToken)
1521 Ветка препроцессора — #if _GRDK_EDITION < 251000 || WITH_LEGACY_GDK_FOLDER_STRUCTURE
1522   Вызывает HandleLocalPlayerCreationWithEntityToken(StateChange)
1523   Ветка препроцессора — #else
1524     Вызывает HandleLocalPlayerCreationWithEntityHandle()
```

<a id="sym-541391"></a>

## FPlayFabPartyManager::HandleGetEntityIdsFromXboxLiveUserIdsCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.cpp, строка 1528 · function

```
void FPlayFabPartyManager::HandleGetEntityIdsFromXboxLiveUserIdsCompleted(const Party::PartyXblGetEntityIdsFromXboxLiveUserIdsCompletedStateChange * const StateChange)
```

AST · строки 1528–1559

```
1530 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received PlayFabParty Xbox GetEntityIdsFromXboxLiveUserIdsCompleted(%u) event", EnumToUnderlyingType(StateChange->stateChangeType))
1532 Объявляет — const bool bWasSuccessful = StateChange->result == Party::PartyXblStateChangeResult::Succeeded;
1535 Если (bWasSuccessful)
1537   Цикл — for (uint32 Index = 0; Index < StateChange->entityIdMappingCount; ++Index)
1539     Объявляет — const Party::PartyXblXboxUserIdToPlayFabEntityIdMapping& Mapping = StateChange->entityIdMappings[Index];
1540     Если (!XboxUserIdToPlayFabEntityIdMap.Find(Mapping.xboxLiveUserId))
1542       Вызывает XboxUserIdToPlayFabEntityIdMap.Emplace(Mapping.xboxLiveUserId, Mapping.playfabEntityId)
1546 Иначе
1548   Вызывает UE_LOGF(LogPlayFabParty, Warning, "GetEntityIdsFromXboxLiveUserIds query failed. ErrorCode=[%u] Error=[%ls]", StateChange->errorDetail, *GetPlayFabPartyErrorMessage(StateChange->errorDetail))
1551 Объявляет — FPlayFabPartySocket* Socket = SocketSubsystem.GetSocketFromContext(reinterpret_cast<uint64>(StateChange->asyncIdentifier));
1552 Если (!Socket)
1554   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received GetEntityIdsFromXboxLiveUserIdsCompleted event after socket went away")
1555   Завершает вызов без значения
1558 Вызывает Socket->HandleGetEntityIdsFromXboxLiveUserIdsCompleted(bWasSuccessful)
```

<a id="sym-541392"></a>

## FPlayFabPartyEntityId::FPlayFabPartyEntityId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 64 · prototype

```
FPlayFabPartyEntityId::FPlayFabPartyEntityId(PartyString EntityId)
```

[Разбор связанной реализации](symbols-0542.md#sym-541332)

<a id="sym-541393"></a>

## FPlayFabPartyEntityId::GetEntityId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 66 · prototype

```
PartyString FPlayFabPartyEntityId::GetEntityId() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541333)

<a id="sym-541394"></a>

## FPlayFabPartyEntityToken::FPlayFabPartyEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 76 · prototype

```
FPlayFabPartyEntityToken::FPlayFabPartyEntityToken(PartyString EntityToken)
```

[Разбор связанной реализации](symbols-0542.md#sym-541334)

<a id="sym-541395"></a>

## FPlayFabPartyEntityToken::GetEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 78 · prototype

```
PartyString FPlayFabPartyEntityToken::GetEntityToken() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541335)

<a id="sym-541396"></a>

## FPlayFabPartyManager::~FPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 91 · prototype

```
FPlayFabPartyManager::~FPlayFabPartyManager()
```

[Разбор связанной реализации](symbols-0542.md#sym-541331)

<a id="sym-541397"></a>

## FPlayFabPartyManager::CreateManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 94 · prototype

```
TSharedPtr<FPlayFabPartyManager,ESPMode::ThreadSafe> FPlayFabPartyManager::CreateManager(FPlayFabPartySocketSubsystem & OwningSocketSubsystem,const FString & AppId,FString & OutError)
```

[Разбор связанной реализации](symbols-0542.md#sym-541336)

Комментарий исходника

```
Create an instance of our PlayFabParty manager
```

<a id="sym-541398"></a>

## FPlayFabPartyManager::GetAppId

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 96 · prototype

```
TOptional<FString> FPlayFabPartyManager::GetAppId()
```

[Разбор связанной реализации](symbols-0542.md#sym-541337)

Комментарий исходника

```
Get the PlayFabParty AppId specified in the configuration files
```

<a id="sym-541399"></a>

## FPlayFabPartyManager::BindSystemDelegates

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 99 · prototype

```
bool FPlayFabPartyManager::BindSystemDelegates()
```

[Разбор связанной реализации](symbols-0542.md#sym-541340)

Комментарий исходника

```
Bind our system delegates
```

<a id="sym-541400"></a>

## FPlayFabPartyManager::UnbindSystemDelegates

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 101 · prototype

```
void FPlayFabPartyManager::UnbindSystemDelegates()
```

[Разбор связанной реализации](symbols-0542.md#sym-541341)

Комментарий исходника

```
Unbind our system delegates
```

<a id="sym-541401"></a>

## FPlayFabPartyManager::IsInitialized

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 104 · prototype

```
bool FPlayFabPartyManager::IsInitialized() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541338)

Комментарий исходника

```
Check if PlayFabParty is Initialized
```

<a id="sym-541402"></a>

## FPlayFabPartyManager::IsReady

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 106 · prototype

```
bool FPlayFabPartyManager::IsReady() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541339)

Комментарий исходника

```
We are ready if PlayFabParty is Initialized and we have a logged in user
```

<a id="sym-541403"></a>

## FPlayFabPartyManager::GetPartyLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 109 · prototype

```
Party::PartyLocalUser * FPlayFabPartyManager::GetPartyLocalUser()
```

[Разбор связанной реализации](symbols-0542.md#sym-541342)

Комментарий исходника

```
Get our Party Local User instance
```

<a id="sym-541404"></a>

## FPlayFabPartyManager::GetPartyLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 111 · prototype

```
const Party::PartyLocalUser * FPlayFabPartyManager::GetPartyLocalUser() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541343)

Комментарий исходника

```
Get our Party Local User instance
```

<a id="sym-541405"></a>

## FPlayFabPartyManager::GetPartyXboxLocalChatUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 114 · prototype

```
Party::PartyXblLocalChatUser * FPlayFabPartyManager::GetPartyXboxLocalChatUser()
```

[Разбор связанной реализации](symbols-0542.md#sym-541344)

Комментарий исходника

```
Get our Party Xbox Local Chat User instance
```

<a id="sym-541406"></a>

## FPlayFabPartyManager::GetPartyXboxLocalChatUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 116 · prototype

```
const Party::PartyXblLocalChatUser * FPlayFabPartyManager::GetPartyXboxLocalChatUser() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541345)

Комментарий исходника

```
Get our Party Xbox Local Chat User instance
```

<a id="sym-541407"></a>

## FPlayFabPartyManager::GetQOSString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 119 · prototype

```
const TOptional<FString> & FPlayFabPartyManager::GetQOSString() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541346)

Комментарий исходника

```
Get our QOS json string to be sent to Xbox Live
```

<a id="sym-541408"></a>

## FPlayFabPartyManager::CreateNetwork

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 122 · prototype

```
TUniquePtr<Party::PartyNetworkDescriptor> FPlayFabPartyManager::CreateNetwork(const FString & InitialInvitationString,const uint32 MaxPlayers,void * CallbackContext) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541347)

Комментарий исходника

```
Create a new network descriptor with the provided configuration
```

<a id="sym-541409"></a>

## FPlayFabPartyManager::HaveEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 125 · prototype

```
bool FPlayFabPartyManager::HaveEntityIdForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541348)

Комментарий исходника

```
Do we have a cached Entity ID for the provided Xuid?
```

<a id="sym-541410"></a>

## FPlayFabPartyManager::GetEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 127 · prototype

```
PartyString FPlayFabPartyManager::GetEntityIdForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541349)

Комментарий исходника

```
Get the cached Entity ID for the provided Xuid. Asserts if we do not have a value cached!
```

<a id="sym-541411"></a>

## FPlayFabPartyManager::GetEntityTokenForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 130 · prototype

```
PartyString FPlayFabPartyManager::GetEntityTokenForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541350)

Комментарий исходника

```
Get the cached Entity ID for the provided Xuid if any!
```

<a id="sym-541412"></a>

## FPlayFabPartyManager::GetEntityHandleForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 134 · prototype

```
PFEntityHandle FPlayFabPartyManager::GetEntityHandleForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541351)

Комментарий исходника

```
Get the cached Entity Handle for the provided Xuid if any!
```

<a id="sym-541413"></a>

## FPlayFabPartyManager::GetPlayFabSocketListenServer

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 138 · function

```
TSharedPtr<FSocket> FPlayFabPartyManager::GetPlayFabSocketListenServer() const
```

AST · строки 138–138

```
138 Возвращает PlayFabSocketListenServer
```

<a id="sym-541414"></a>

## FPlayFabPartyManager::SetPlayFabSocketListenServer

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 140 · function

```
void FPlayFabPartyManager::SetPlayFabSocketListenServer(const TSharedPtr<FSocket> & Socket)
```

Выполняет присваивание PlayFabSocketListenServer из Socket. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в PlayFabSocketListenServer значение Socket
```

<a id="sym-541415"></a>

## FPlayFabPartyManager::IsNetworkConnected

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 143 · function

```
bool FPlayFabPartyManager::IsNetworkConnected() const
```

AST · строки 143–143

```
143 Возвращает bIsNetworkConnected
```

<a id="sym-541416"></a>

## FPlayFabPartyManager::FPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 146 · prototype

```
FPlayFabPartyManager::FPlayFabPartyManager(FPlayFabPartySocketSubsystem & SocketSubsystem,const FString & AppId)
```

[Разбор связанной реализации](symbols-0542.md#sym-541352)

<a id="sym-541417"></a>

## FPlayFabPartyManager::UpdatePlayFabPartyStatus

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 149 · prototype

```
void FPlayFabPartyManager::UpdatePlayFabPartyStatus()
```

[Разбор связанной реализации](symbols-0542.md#sym-541353)

Комментарий исходника

```
Reprocess our PlayFabParty state after a state change happens and either init, shutdown, or do nothing
```

<a id="sym-541418"></a>

## FPlayFabPartyManager::InitPlayFabParty

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 152 · prototype

```
void FPlayFabPartyManager::InitPlayFabParty()
```

[Разбор связанной реализации](symbols-0542.md#sym-541354)

Комментарий исходника

```
Attempt to initialize PlayFabParty
```

<a id="sym-541419"></a>

## FPlayFabPartyManager::ShutdownPlayFabCore

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 156 · prototype

```
void FPlayFabPartyManager::ShutdownPlayFabCore(bool bForceRunSync=false)
```

[Разбор связанной реализации](symbols-0542.md#sym-541357)

Комментарий исходника

```
Shutdown PlayFabCore
```

<a id="sym-541420"></a>

## FPlayFabPartyManager::CleanupPlayFabPartySingleton

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 159 · prototype

```
void FPlayFabPartyManager::CleanupPlayFabPartySingleton()
```

[Разбор связанной реализации](symbols-0542.md#sym-541360)

Комментарий исходника

```
Shutdown PlayFabParty manager singleton
```

<a id="sym-541421"></a>

## FPlayFabPartyManager::CleanupPlayFabPartyXboxSingleton

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 161 · prototype

```
void FPlayFabPartyManager::CleanupPlayFabPartyXboxSingleton()
```

[Разбор связанной реализации](symbols-0542.md#sym-541361)

Комментарий исходника

```
Shutdown PlayFabParty Xbox manager singleton
```

<a id="sym-541422"></a>

## FPlayFabPartyManager::ShutdownPlayFabParty

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 163 · prototype

```
void FPlayFabPartyManager::ShutdownPlayFabParty(bool bForceRunSync=false)
```

[Разбор связанной реализации](symbols-0542.md#sym-541362)

Комментарий исходника

```
Shutdown PlayFabParty
```

<a id="sym-541423"></a>

## FPlayFabPartyManager::CheckLoginStatus

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 166 · prototype

```
void FPlayFabPartyManager::CheckLoginStatus()
```

[Разбор связанной реализации](symbols-0542.md#sym-541365)

Комментарий исходника

```
Check if we should login or refresh our auth right now
```

<a id="sym-541424"></a>

## FPlayFabPartyManager::Login

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 169 · prototype

```
void FPlayFabPartyManager::Login(const uint64 XboxUserId)
```

[Разбор связанной реализации](symbols-0542.md#sym-541366)

Комментарий исходника

```
Login to PlayFabParty as the specified XUID
```

<a id="sym-541425"></a>

## FPlayFabPartyManager::RefreshLogin

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 171 · prototype

```
void FPlayFabPartyManager::RefreshLogin()
```

[Разбор связанной реализации](symbols-0542.md#sym-541367)

Комментарий исходника

```
Refresh our current login session with new credentials
```

<a id="sym-541426"></a>

## FPlayFabPartyManager::Logout

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 173 · prototype

```
void FPlayFabPartyManager::Logout()
```

[Разбор связанной реализации](symbols-0542.md#sym-541368)

Комментарий исходника

```
Logout of our current PlayFabParty session
```

<a id="sym-541427"></a>

## FPlayFabPartyManager::HandleAppSuspended

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 176 · prototype

```
void FPlayFabPartyManager::HandleAppSuspended()
```

[Разбор связанной реализации](symbols-0542.md#sym-541369)

Комментарий исходника

```
Handle the title preparing to suspend
```

<a id="sym-541428"></a>

## FPlayFabPartyManager::HandleAppResume

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 178 · prototype

```
void FPlayFabPartyManager::HandleAppResume()
```

[Разбор связанной реализации](symbols-0542.md#sym-541370)

Комментарий исходника

```
Handle the title preparing to resume from suspension
```

<a id="sym-541429"></a>

## FPlayFabPartyManager::HandleNetworkInitializationChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 180 · prototype

```
void FPlayFabPartyManager::HandleNetworkInitializationChanged(bool bNetworkInitializationStatus)
```

[Разбор связанной реализации](symbols-0542.md#sym-541371)

Комментарий исходника

```
Handle the title's network initialization changing
```

<a id="sym-541430"></a>

## FPlayFabPartyManager::HandleQOSDataRequested

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 183 · prototype

```
void FPlayFabPartyManager::HandleQOSDataRequested(FName SessionName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541372)

Комментарий исходника

```
Handle QOS data being requested from the OSS
```

<a id="sym-541431"></a>

## FPlayFabPartyManager::Tick

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 186 · prototype

```
bool FPlayFabPartyManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0542.md#sym-541373)

Комментарий исходника

```
Handle ticking PlayFabParty
```

<a id="sym-541432"></a>

## FPlayFabPartyManager::ProcessPlayFabPartyEvents

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 189 · prototype

```
void FPlayFabPartyManager::ProcessPlayFabPartyEvents()
```

[Разбор связанной реализации](symbols-0542.md#sym-541374)

Комментарий исходника

```
Process the PlayFabParty event loop
```

<a id="sym-541433"></a>

## FPlayFabPartyManager::HandleRegionsChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 190 · prototype

```
void FPlayFabPartyManager::HandleRegionsChanged(const Party::PartyRegionsChangedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541375)

<a id="sym-541434"></a>

## FPlayFabPartyManager::HandleConnectToNetworkCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 191 · prototype

```
void FPlayFabPartyManager::HandleConnectToNetworkCompleted(const Party::PartyConnectToNetworkCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541376)

<a id="sym-541435"></a>

## FPlayFabPartyManager::HandleAuthenticateLocalUserCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 192 · prototype

```
void FPlayFabPartyManager::HandleAuthenticateLocalUserCompleted(const Party::PartyAuthenticateLocalUserCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541377)

<a id="sym-541436"></a>

## FPlayFabPartyManager::HandleCreateEndpointCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 193 · prototype

```
void FPlayFabPartyManager::HandleCreateEndpointCompleted(const Party::PartyCreateEndpointCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541378)

<a id="sym-541437"></a>

## FPlayFabPartyManager::HandleEndpointDestroyed

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 194 · prototype

```
void FPlayFabPartyManager::HandleEndpointDestroyed(const Party::PartyEndpointDestroyedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541379)

<a id="sym-541438"></a>

## FPlayFabPartyManager::HandleNetworkDestroyed

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 195 · prototype

```
void FPlayFabPartyManager::HandleNetworkDestroyed(const Party::PartyNetworkDestroyedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541380)

<a id="sym-541439"></a>

## FPlayFabPartyManager::HandleEndpointMessageReceived

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 196 · prototype

```
void FPlayFabPartyManager::HandleEndpointMessageReceived(const Party::PartyEndpointMessageReceivedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541381)

<a id="sym-541440"></a>

## FPlayFabPartyManager::HandleCreateInvitationCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 197 · prototype

```
void FPlayFabPartyManager::HandleCreateInvitationCompleted(const Party::PartyCreateInvitationCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541382)

<a id="sym-541441"></a>

## FPlayFabPartyManager::HandleLeaveNetworkCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 198 · prototype

```
void FPlayFabPartyManager::HandleLeaveNetworkCompleted(const Party::PartyLeaveNetworkCompletedStateChange * StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541383)

<a id="sym-541442"></a>

## FPlayFabPartyManager::ProcessPlayFabPartyXboxEvents

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 201 · prototype

```
void FPlayFabPartyManager::ProcessPlayFabPartyXboxEvents()
```

[Разбор связанной реализации](symbols-0542.md#sym-541384)

Комментарий исходника

```
Process the PlayFabParty Xbox event loop
```

<a id="sym-541443"></a>

## FPlayFabPartyManager::HandleXboxCreateLocalChatUserCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 202 · prototype

```
void FPlayFabPartyManager::HandleXboxCreateLocalChatUserCompleted(const Party::PartyXblCreateLocalChatUserCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541385)

<a id="sym-541444"></a>

## FPlayFabPartyManager::HandleLoginToPlayFabCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 203 · prototype

```
void FPlayFabPartyManager::HandleLoginToPlayFabCompleted(const Party::PartyXblLoginToPlayFabCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541390)

<a id="sym-541445"></a>

## FPlayFabPartyManager::HandleGetEntityIdsFromXboxLiveUserIdsCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 204 · prototype

```
void FPlayFabPartyManager::HandleGetEntityIdsFromXboxLiveUserIdsCompleted(const Party::PartyXblGetEntityIdsFromXboxLiveUserIdsCompletedStateChange * const StateChange)
```

[Разбор связанной реализации](symbols-0542.md#sym-541391)

<a id="sym-541446"></a>

## FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityToken

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyManager.h, строка 208 · prototype

```
void FPlayFabPartyManager::HandleLocalPlayerCreationWithEntityToken(const Party::PartyXblLoginToPlayFabCompletedStateChange * const)
```

[Разбор связанной реализации](symbols-0542.md#sym-541386)

<a id="sym-541447"></a>

## __anon31f5ac5d0111::UE_PlayFabPartyAllocate

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 20 · function

```
void * PARTY_CALLBACK __anon31f5ac5d0111::UE_PlayFabPartyAllocate(size_t Size,uint32_t MemoryTypeId)
```

Возвращает результат FMemory::Malloc с аргументами Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FMemory::Malloc(Size)
```

<a id="sym-541448"></a>

## __anon31f5ac5d0111::UE_PlayFabPartyFree

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 25 · function

```
void PARTY_CALLBACK __anon31f5ac5d0111::UE_PlayFabPartyFree(void * Pointer,uint32_t MemoryTypeId)
```

Передаёт управление FMemory::Free с аргументами Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает FMemory::Free(Pointer)
```

<a id="sym-541449"></a>

## FPlayFabPartyModule::StartupModule

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 33 · function

```
void FPlayFabPartyModule::StartupModule()
```

AST · строки 33–62

```
35 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
36   Вызывает UE_LOGF(LogPlayFabParty, Log, "FPlayFabPartyModule::StartupModule()")
39   Объявляет — static const bool bSetCallbacks = []() -> bool { Party::PartyManager::GetSingleton().SetMemoryCallbacks(UE_PlayFabPartyAllocate, UE_PlayFabPartyFree); Party::PartyXblManager::GetSingleton().SetMemoryCallbacks(UE_PlayFabPartyAllocate, UE_PlayFabPartyFree); return true; }();
46   Вызывает FModuleManager::LoadModuleChecked<FOnlineSubsystemModule>("OnlineSubsystem")
47   Объявляет — FSocketSubsystemModule& SocketSubsystem = FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets");
49   Вызывает check(!PlayFabPartySocketSubsystem.IsValid())
50   Записывает в PlayFabPartySocketSubsystem значение MakeUnique<FPlayFabPartySocketSubsystem>()
52   Объявляет — FString ErrorMessage;
53   Если (!PlayFabPartySocketSubsystem->Init(ErrorMessage))
55     Вызывает UE_CLOGF(!IsRunningCommandlet(), LogPlayFabParty, Warning, "Failed to initialize: ErrorMessage=[%ls]", *ErrorMessage)
56     Вызывает PlayFabPartySocketSubsystem.Reset()
57     Завершает вызов без значения
60   Вызывает SocketSubsystem.RegisterSocketSubsystem(PLAYFABPARTY_SOCKETSUBSYSTEM, PlayFabPartySocketSubsystem.Get(), false)
```

<a id="sym-541450"></a>

## FPlayFabPartyModule::StartupModule::__anon31f5ac5d0202

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 40 · function

```
bool FPlayFabPartyModule::StartupModule::__anon31f5ac5d0202()
```

Лямбда AST · строки 40–44

```
39 Захват лямбды — []
41 Вызывает Party::PartyManager::GetSingleton().SetMemoryCallbacks(UE_PlayFabPartyAllocate, UE_PlayFabPartyFree)
42 Вызывает Party::PartyXblManager::GetSingleton().SetMemoryCallbacks(UE_PlayFabPartyAllocate, UE_PlayFabPartyFree)
43 Возвращает true
```

<a id="sym-541451"></a>

## FPlayFabPartyModule::ShutdownModule

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 64 · function

```
void FPlayFabPartyModule::ShutdownModule()
```

AST · строки 64–77

```
66 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
67   Вызывает UE_LOGF(LogPlayFabParty, Log, "FPlayFabPartyModule::ShutdownModule()")
69   Если (PlayFabPartySocketSubsystem.IsValid())
71     Объявляет — FSocketSubsystemModule& SocketSubsystem = FModuleManager::LoadModuleChecked<FSocketSubsystemModule>("Sockets");
72     Вызывает SocketSubsystem.UnregisterSocketSubsystem(PLAYFABPARTY_SOCKETSUBSYSTEM)
74     Вызывает PlayFabPartySocketSubsystem.Reset()
```

<a id="sym-541452"></a>

## FPlayFabPartyModule::SupportsDynamicReloading

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 79 · function

```
bool FPlayFabPartyModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-541453"></a>

## FPlayFabPartyModule::SupportsAutomaticShutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 84 · function

```
bool FPlayFabPartyModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–88

```
87 Возвращает false
```

<a id="sym-541454"></a>

## IMPLEMENT_MODULE

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.cpp, строка 90 · prototype

```
IMPLEMENT_MODULE(FPlayFabPartyModule,PlayFabParty)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-541455"></a>

## FPlayFabPartyModule::StartupModule

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.h, строка 19 · prototype

```
void FPlayFabPartyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0542.md#sym-541449)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-541456"></a>

## FPlayFabPartyModule::ShutdownModule

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.h, строка 20 · prototype

```
void FPlayFabPartyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0542.md#sym-541451)

<a id="sym-541457"></a>

## FPlayFabPartyModule::SupportsDynamicReloading

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.h, строка 21 · prototype

```
bool FPlayFabPartyModule::SupportsDynamicReloading()
```

[Разбор связанной реализации](symbols-0542.md#sym-541452)

<a id="sym-541458"></a>

## FPlayFabPartyModule::SupportsAutomaticShutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.h, строка 22 · prototype

```
bool FPlayFabPartyModule::SupportsAutomaticShutdown()
```

[Разбор связанной реализации](symbols-0542.md#sym-541453)

<a id="sym-541459"></a>

## FPlayFabPartyModule::Get

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyModule.h, строка 29 · function

```
FPlayFabPartyModule & FPlayFabPartyModule::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked<FPlayFabPartyModule>("PlayFabParty")
```

<a id="sym-541460"></a>

## UPlayFabPartyNetConnection::UPlayFabPartyNetConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.cpp, строка 10 · function

```
UPlayFabPartyNetConnection::UPlayFabPartyNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-541461"></a>

## UPlayFabPartyNetConnection::InitLocalConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.cpp, строка 15 · function

```
void UPlayFabPartyNetConnection::InitLocalConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 15–20

```
17 Вызывает DisableAddressResolution()
19 Вызывает Super::InitLocalConnection(InDriver, InSocket, InURL, InState, InMaxPacket, InPacketOverhead)
```

<a id="sym-541462"></a>

## UPlayFabPartyNetConnection::InitRemoteConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.cpp, строка 22 · function

```
void UPlayFabPartyNetConnection::InitRemoteConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,const FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 22–27

```
24 Вызывает DisableAddressResolution()
26 Вызывает Super::InitRemoteConnection(InDriver, InSocket, InURL, InRemoteAddr, InState, InMaxPacket, InPacketOverhead)
```

<a id="sym-541463"></a>

## UPlayFabPartyNetConnection::UPlayFabPartyNetConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.h, строка 18 · prototype

```
UPlayFabPartyNetConnection::UPlayFabPartyNetConnection(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0542.md#sym-541460)

<a id="sym-541464"></a>

## UPlayFabPartyNetConnection::InitLocalConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.h, строка 21 · prototype

```
void UPlayFabPartyNetConnection::InitLocalConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0542.md#sym-541461)

Комментарий исходника

```
~ Begin NetConnection Interface
```

<a id="sym-541465"></a>

## UPlayFabPartyNetConnection::InitRemoteConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetConnection.h, строка 22 · prototype

```
void UPlayFabPartyNetConnection::InitRemoteConnection(UNetDriver * InDriver,FSocket * InSocket,const FURL & InURL,const FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0542.md#sym-541462)

<a id="sym-541466"></a>

## UPlayFabPartyNetDriver::IsAvailable

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 17 · function

```
bool UPlayFabPartyNetDriver::IsAvailable() const
```

AST · строки 17–35

```
19 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
20   Если (!Online::GetSubsystem(FindWorld(), GDK_SUBSYSTEM))
22     Возвращает false
25   Объявляет — const FPlayFabPartySocketSubsystem* PlayFabPartySocketSubsystem = GetPlayFabSocketSubsystem();
26   Если (!PlayFabPartySocketSubsystem)
28     Возвращает false
31   Возвращает PlayFabPartySocketSubsystem->IsPlayFabPartyInitialized()
32   Ветка препроцессора — #else
33     Возвращает false
```

<a id="sym-541467"></a>

## UPlayFabPartyNetDriver::InitSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 37 · function

```
bool UPlayFabPartyNetDriver::InitSocket(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,bool bReuseSocket,FString & Error)
```

AST · строки 37–74

```
39 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
40   Если (!IsAvailable())
42     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failing request as network is currently unavailable.")
43     Возвращает false
46   Если (!UNetDriver::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
48     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to init driver base")
49     Возвращает false
53   Объявляет — FName SessionName = NAME_GameSession;
54   Если (const TCHAR* SessionNameString = URL.GetOption(TEXT("SessionName"), nullptr))
56     Записывает в SessionName значение FName(SessionNameString)
59   Объявляет — FPlayFabPartySocketSubsystem* const SocketSubsystem = GetPlayFabSocketSubsystem();
60   Вызывает check(SocketSubsystem)
63   Вызывает SetSocketAndLocalAddress(SocketSubsystem->CreatePlayFabSocket(*Online::GetSubsystem(FindWorld(), GDK_SUBSYSTEM), SessionName, bReuseSocket))
64   Если (GetSocket() == nullptr)
66     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to create socket")
67     Возвращает false
70   Возвращает true
71   Ветка препроцессора — #else
72     Возвращает false
```

<a id="sym-541468"></a>

## UPlayFabPartyNetDriver::InitConnect

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 76 · function

```
bool UPlayFabPartyNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 76–125

```
78 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
79   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Connecting using PlayFabPartyNetDriver. ConnectUrl=[%ls]", *ConnectURL.ToString())
81   Объявляет — bool bReuseSocket = false;
82   Если (!InitSocket(true, InNotify, ConnectURL, false, bReuseSocket, Error))
84     Возвращает false
88   Объявляет — bool bIsValid = false;
89   Объявляет — TSharedRef<FPlayFabPartyInternetAddr> PlayFabNetwork = MakeShared<FPlayFabPartyInternetAddr>();
90   Вызывает PlayFabNetwork->SetIp(*ConnectURL.Host, bIsValid)
91   Если (!bIsValid)
93     Записывает в Error значение TEXT("Invalid PlayFabParty Network Descriptor")
94     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Invalid PlayFabParty Network Descriptor")
95     Возвращает false
99   Если (ConnectURL.Port < 0)
101     Записывает в Error значение TEXT("Invalid Network Port")
102     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Invalid Network Port")
103     Возвращает false
105   Вызывает PlayFabNetwork->SetPort(ConnectURL.Port)
108   Объявляет — FPlayFabPartySocket* PlayFabSocket = GetPlayFabSocket();
109   Вызывает check(PlayFabSocket)
112   Объявляет — UPlayFabPartyNetConnection* Connection = NewObject<UPlayFabPartyNetConnection>(NetConnectionClass);
113   Вызывает check(Connection)
116   Записывает в ServerConnection значение Connection
117   Вызывает Connection->InitLocalConnection(this, PlayFabSocket, ConnectURL, EConnectionState::USOCK_Pending)
119   Вызывает CreateInitialClientChannels()
121   Возвращает PlayFabSocket->Connect(PlayFabNetwork.Get())
122   Ветка препроцессора — #else
123     Возвращает false
```

<a id="sym-541469"></a>

## UPlayFabPartyNetDriver::InitListen

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 127 · function

```
bool UPlayFabPartyNetDriver::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 127–213

```
129 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
130   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Using PlayFabPartyNetDriver listen server. LocalURL=[%ls]", *LocalURL.ToString())
132   Объявляет — bool bReuseSocket = true;
133   Если (!InitSocket(false, InNotify, LocalURL, bReuseAddressAndPort, bReuseSocket, Error))
135     Возвращает false
138   Объявляет — FPlayFabPartySocketSubsystem* PlayFabSocketSubsystem = GetPlayFabSocketSubsystem();
139   Вызывает check(PlayFabSocketSubsystem)
141   Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> PlayFabManager = PlayFabSocketSubsystem->GetPlayFabPartyManager();
142   Вызывает check(PlayFabManager.IsValid())
144   Объявляет — FPlayFabPartySocket* PlayFabSocket = GetPlayFabSocket();
145   Вызывает check(PlayFabSocket)
147   Объявляет — const FString InitialInvitationString = FGuid::NewGuid().ToString();
149   Объявляет — int32 NumPlayers = Party::c_maxNetworkConfigurationMaxDeviceCount;
150   Если (const TCHAR* NumPlayersString = LocalURL.GetOption(TEXT("NumPlayers"), nullptr))
152     Записывает в NumPlayers значение FCString::Atoi(NumPlayersString)
153     Если (NumPlayers <= 0)
155       Вызывает UE_LOGF(LogPlayFabParty, Error, "Attempted to create a match with no players. NumPlayers=[%d]", NumPlayers)
157       Записывает в Error значение FString::Printf(TEXT("Invalid NumPlayers, was %d but must be between 1 and %u"), NumPlayers, Party::c_maxNetworkConfigurationMaxDeviceCount)
158       Возвращает false
160     Иначе
160       Если (static_cast<uint32>(NumPlayers) > Party::c_maxNetworkConfigurationMaxDeviceCount)
162         Вызывает UE_LOGF(LogPlayFabParty, Error, "Attempted to create a match with more than the maximum supported players. NumPlayers=[%d] MaxNumPlayers=[%u]", NumPlayers, Party::c_maxNetworkConfigurationMaxDeviceCount)
164         Записывает в Error значение FString::Printf(TEXT("Invalid NumPlayers, was %d but must be between 1 and %u"), NumPlayers, Party::c_maxNetworkConfigurationMaxDeviceCount)
165         Возвращает false
169   Объявляет — void* SocketContext = reinterpret_cast<void*>(PlayFabSocket->GetContext());
171   Объявляет — TUniquePtr<Party::PartyNetworkDescriptor> PartyNetwork = PlayFabManager->CreateNetwork(InitialInvitationString, NumPlayers, SocketContext);
172   Если (!PartyNetwork.IsValid())
174     Записывает в Error значение TEXT("Failed to create PlayFabParty network")
175     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to create PlayFabParty network")
176     Возвращает false
179   Вызывает StaticCastSharedPtr<FPlayFabPartyInternetAddr>(LocalAddr)->SetNetworkDescriptor(MoveTemp(PartyNetwork))
180   Если (!LocalAddr->IsValid())
182     Записывает в Error значение TEXT("Failed to create network")
183     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Created PlayFabParty LocalAddress was invalid")
184     Возвращает false
188   Если (!PlayFabSocket->Bind(*LocalAddr))
190     Записывает в Error значение TEXT("Could not bind local port")
191     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not bind local port")
192     Возвращает false
195   Если (!PlayFabSocket->Listen(0))
197     Записывает в Error значение TEXT("Could not listen")
198     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not listen on socket")
199     Возвращает false
203   Вызывает PlayFabSocket->AuthenticateWithNetwork(InitialInvitationString)
205   Вызывает InitConnectionlessHandler()
207   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Initialized as a PlayFabParty listen server")
208   Возвращает true
209   Ветка препроцессора — #else
210     Вызывает UE_LOGF(LogPlayFabParty, Verbose, "GRDK is not available")
211     Возвращает false
```

<a id="sym-541470"></a>

## UPlayFabPartyNetDriver::GetSocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 215 · function

```
ISocketSubsystem * UPlayFabPartyNetDriver::GetSocketSubsystem()
```

AST · строки 215–222

```
217 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
218   Возвращает ISocketSubsystem::Get(PLAYFABPARTY_SOCKETSUBSYSTEM)
219   Ветка препроцессора — #else
220     Возвращает nullptr
```

<a id="sym-541471"></a>

## UPlayFabPartyNetDriver::IsNetResourceValid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 224 · function

```
bool UPlayFabPartyNetDriver::IsNetResourceValid()
```

AST · строки 224–237

```
226 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
227   Объявляет — FPlayFabPartySocket* PlayFabSocket = GetPlayFabSocket();
228   Если (!PlayFabSocket)
230     Возвращает false
233   Возвращает PlayFabSocket->GetConnectionState() == ESocketConnectionState::SCS_Connected
234   Ветка препроцессора — #else
235     Возвращает false
```

<a id="sym-541472"></a>

## UPlayFabPartyNetDriver::TickDispatch

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 239 · function

```
void UPlayFabPartyNetDriver::TickDispatch(float DeltaTime)
```

AST · строки 239–256

```
241 Вызывает Super::TickDispatch(DeltaTime)
243 Ветка препроцессора — #if WITH_PLAYFAB_PARTY
244   Объявляет — FPlayFabPartySocket* PlayFabSocket = GetPlayFabSocket();
245   Если (PlayFabSocket)
247     Вызывает PlayFabSocket->TickDispatch(DeltaTime)
250     Если (PlayFabSocket->GetConnectionState() == SCS_ConnectionError && ServerConnection->GetConnectionState() != USOCK_Closed)
252       Вызывает ServerConnection->SetConnectionState(USOCK_Closed)
```

<a id="sym-541473"></a>

## UPlayFabPartyNetDriver::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 258 · function

```
void UPlayFabPartyNetDriver::Shutdown()
```

AST · строки 258–263

```
260 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Shutting down PlayFabParty NetDriver")
262 Вызывает Super::Shutdown()
```

<a id="sym-541474"></a>

## UPlayFabPartyNetDriver::GetPlayFabSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 266 · function

```
FPlayFabPartySocket * UPlayFabPartyNetDriver::GetPlayFabSocket()
```

AST · строки 266–269

```
268 Возвращает static_cast<FPlayFabPartySocket*>(GetSocket())
```

<a id="sym-541475"></a>

## UPlayFabPartyNetDriver::GetPlayFabSocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 271 · function

```
FPlayFabPartySocketSubsystem * UPlayFabPartyNetDriver::GetPlayFabSocketSubsystem() const
```

AST · строки 271–274

```
273 Возвращает static_cast<FPlayFabPartySocketSubsystem*>(ISocketSubsystem::Get(PLAYFABPARTY_SOCKETSUBSYSTEM))
```

<a id="sym-541476"></a>

## UPlayFabPartyNetDriver::FindWorld

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.cpp, строка 277 · function

```
UWorld * UPlayFabPartyNetDriver::FindWorld() const
```

AST · строки 277–291

```
279 Объявляет — UWorld* MyWorld = GetWorld();
282 Если (!MyWorld && GEngine)
284   Если (FWorldContext* WorldContext = GEngine->GetWorldContextFromPendingNetGameNetDriver(this))
286     Записывает в MyWorld значение WorldContext->World()
290 Возвращает MyWorld
```

<a id="sym-541477"></a>

## UPlayFabPartyNetDriver::IsAvailable

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 21 · prototype

```
bool UPlayFabPartyNetDriver::IsAvailable() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541466)

Комментарий исходника

```
~ Begin UNetDriver Interface
```

<a id="sym-541478"></a>

## UPlayFabPartyNetDriver::InitConnect

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 22 · prototype

```
bool UPlayFabPartyNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-0542.md#sym-541468)

<a id="sym-541479"></a>

## UPlayFabPartyNetDriver::InitListen

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 23 · prototype

```
bool UPlayFabPartyNetDriver::InitListen(FNetworkNotify * InNotify,FURL & LocalURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0542.md#sym-541469)

<a id="sym-541480"></a>

## UPlayFabPartyNetDriver::GetSocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 24 · prototype

```
ISocketSubsystem * UPlayFabPartyNetDriver::GetSocketSubsystem()
```

[Разбор связанной реализации](symbols-0542.md#sym-541470)

<a id="sym-541481"></a>

## UPlayFabPartyNetDriver::IsNetResourceValid

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 25 · prototype

```
bool UPlayFabPartyNetDriver::IsNetResourceValid()
```

[Разбор связанной реализации](symbols-0542.md#sym-541471)

<a id="sym-541482"></a>

## UPlayFabPartyNetDriver::TickDispatch

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 26 · prototype

```
void UPlayFabPartyNetDriver::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541472)

<a id="sym-541483"></a>

## UPlayFabPartyNetDriver::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 27 · prototype

```
void UPlayFabPartyNetDriver::Shutdown()
```

[Разбор связанной реализации](symbols-0542.md#sym-541473)

<a id="sym-541484"></a>

## UPlayFabPartyNetDriver::InitSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 30 · prototype

```
bool UPlayFabPartyNetDriver::InitSocket(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,bool bReuseSocket,FString & Error)
```

[Разбор связанной реализации](symbols-0542.md#sym-541467)

<a id="sym-541485"></a>

## UPlayFabPartyNetDriver::GetPlayFabSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 35 · prototype

```
FPlayFabPartySocket * UPlayFabPartyNetDriver::GetPlayFabSocket()
```

[Разбор связанной реализации](symbols-0542.md#sym-541474)

Комментарий исходника

```
Helper to auto-cast and return our socket as a PlayFabParty socket
```

<a id="sym-541486"></a>

## UPlayFabPartyNetDriver::GetPlayFabSocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 38 · prototype

```
FPlayFabPartySocketSubsystem * UPlayFabPartyNetDriver::GetPlayFabSocketSubsystem() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541475)

Комментарий исходника

```
Helper to auto-cast and return our socketsubsystem as a PlayFabParty socketsubsystem
```

<a id="sym-541487"></a>

## UPlayFabPartyNetDriver::FindWorld

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartyNetDriver.h, строка 43 · prototype

```
UWorld * UPlayFabPartyNetDriver::FindWorld() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541476)

Комментарий исходника

```
Get the world this NetDriver belongs to
```

<a id="sym-541488"></a>

## FPlayFabPartySocket::FPlayFabPartySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 26 · function

```
FPlayFabPartySocket::FPlayFabPartySocket(FPlayFabPartySocketSubsystem & InSocketSubsystem,IOnlineSubsystem & InOnlineSubsystem,const FName InSessionName)
```

AST · строки 26–42

```
27 Инициализирует — : FSocket(SOCKTYPE_Streaming, FString(PLAYFABPARTY_SOCKETSUBSYSTEM), PLAYFABPARTY_SOCKETSUBSYSTEM) , SocketSubsystem(InSocketSubsystem) , WeakSessionInterface(InOnlineSubsystem.GetSessionInterface()) , BoundSessionName(InSessionName) , SocketContext(SocketSubsystem.GenerateSocketContext(this)) , TimeToWaitForLeaveNetworkComplete(CVarPlayFabTimeToWaitForEvent.GetValueOnGameThread()) , TimeToWaitForNewInvitationData(CVarPlayFabTimeToWaitForEvent.GetValueOnGameThread())
35 Если (IOnlineSessionPtr SessionPtr = WeakSessionInterface.Pin())
37   Записывает в CreateSessionCompleteHandle значение SessionPtr->AddOnCreateSessionCompleteDelegate_Handle(FOnCreateSessionCompleteDelegate::CreateRaw(this, &FPlayFabPartySocket::HandleCreateSessionComplete))
38   Записывает в SessionCustomDataChangedHandle значение SessionPtr->AddOnSessionSettingsUpdatedDelegate_Handle(FOnSessionSettingsUpdatedDelegate::CreateRaw(this, &FPlayFabPartySocket::HandleSessionCustomDataChanged))
39   Записывает в SessionParticipantJoinedHandle значение SessionPtr->AddOnSessionParticipantJoinedDelegate_Handle(FOnSessionParticipantJoinedDelegate::CreateRaw(this, &FPlayFabPartySocket::HandleSessionParticipantJoined))
40   Записывает в SessionParticipantLeftHandle значение SessionPtr->AddOnSessionParticipantLeftDelegate_Handle(FOnSessionParticipantLeftDelegate::CreateRaw(this, &FPlayFabPartySocket::HandleSessionParticipantLeft))
```

<a id="sym-541489"></a>

## FPlayFabPartySocket::~FPlayFabPartySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 44 · function

```
FPlayFabPartySocket::~FPlayFabPartySocket()
```

AST · строки 44–76

```
46 Вызывает CloseImpl()
48 Вызывает SocketSubsystem.ReleaseSocketContext(SocketContext)
50 Если (IOnlineSessionPtr SessionPtr = WeakSessionInterface.Pin())
52   Если (SessionParticipantJoinedHandle.IsValid())
54     Вызывает SessionPtr->ClearOnSessionParticipantJoinedDelegate_Handle(SessionParticipantJoinedHandle)
55     Вызывает SessionParticipantJoinedHandle.Reset()
58   Если (SessionParticipantLeftHandle.IsValid())
60     Вызывает SessionPtr->ClearOnSessionParticipantLeftDelegate_Handle(SessionParticipantLeftHandle)
61     Вызывает SessionParticipantLeftHandle.Reset()
64   Если (SessionCustomDataChangedHandle.IsValid())
66     Вызывает SessionPtr->ClearOnSessionSettingsUpdatedDelegate_Handle(SessionCustomDataChangedHandle)
67     Вызывает SessionCustomDataChangedHandle.Reset()
70   Если (CreateSessionCompleteHandle.IsValid())
72     Вызывает SessionPtr->ClearOnCreateSessionCompleteDelegate_Handle(CreateSessionCompleteHandle)
73     Вызывает CreateSessionCompleteHandle.Reset()
```

<a id="sym-541490"></a>

## FPlayFabPartySocket::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 78 · function

```
bool FPlayFabPartySocket::Shutdown(ESocketShutdownMode Mode)
```

AST · строки 78–83

```
81 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
82 Возвращает false
```

<a id="sym-541491"></a>

## FPlayFabPartySocket::Close

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 85 · function

```
bool FPlayFabPartySocket::Close()
```

AST · строки 85–94

```
87 Если (bIsServer)
90   Возвращает true
93 Возвращает CloseImpl()
```

<a id="sym-541492"></a>

## FPlayFabPartySocket::CloseImpl

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 96 · function

```
bool FPlayFabPartySocket::CloseImpl()
```

AST · строки 96–123

```
98 Если (!PartyNetwork)
100   Вызывает check(PartyLocalEndpoint == nullptr)
102   Возвращает true
105 Если (PartyLocalEndpoint)
107   Вызывает PartyNetwork->DestroyEndpoint(PartyLocalEndpoint, nullptr)
108   Записывает в PartyLocalEndpoint значение nullptr
110   Записывает в bIsEndpointConnected значение false
113 Записывает в bIsLocalUserAuthenticated значение false
114 Записывает в bExpectingLeaveNetworkComplete значение false
115 Записывает в bExpectingNewInvitationData значение false
117 Вызывает UE_LOGF(LogPlayFabParty, Log, "Leaving PlayFabParty Network")
118 Вызывает PartyNetwork->LeaveNetwork(nullptr)
119 Записывает в PartyNetwork значение nullptr
120 Записывает в bIsNetworkConnected значение false
122 Возвращает true
```

<a id="sym-541493"></a>

## FPlayFabPartySocket::Bind

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 125 · function

```
bool FPlayFabPartySocket::Bind(const FInternetAddr & Addr)
```

AST · строки 125–143

```
127 Если (NetworkAddress.IsValid())
129   Если (bIsServer && NetworkAddress->CompareEndpoints(Addr))
132     Возвращает true
134   Иначе
136     Вызывает UE_LOGF(LogPlayFabParty, Error, "Attempted to bind to already bound socket, ignoring. SessionName=[%ls] CurrentAddress=[%ls] NewAddress=[%ls]", *BoundSessionName.ToString(), *NetworkAddress->ToString(false), *Addr.ToString(false))
137     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
138     Возвращает false
142 Возвращает SetNetworkAddress(Addr)
```

<a id="sym-541494"></a>

## FPlayFabPartySocket::Connect

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 145 · function

```
bool FPlayFabPartySocket::Connect(const FInternetAddr & Addr)
```

AST · строки 145–175

```
147 Записывает в bIsServer значение false
149 Если (!Addr.IsValid())
151   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Cannot connect to network, network address is invalid. SessionName=[%ls] Address=[%ls]", *BoundSessionName.ToString(), *Addr.ToString(true))
152   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EFAULT)
153   Возвращает false
156 Если (!SetNetworkAddress(Addr))
158   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Cannot connect to network, failed to apply network address. SessionName=[%ls] Address=[%ls]", *BoundSessionName.ToString(), *Addr.ToString(true))
159   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EFAULT)
160   Возвращает false
163 Вызывает UE_LOGF(LogPlayFabParty, Log, "Starting connection to PlayFabParty Network as a client. SessionName=[%ls] Address=[%ls]", *BoundSessionName.ToString(), *Addr.ToString(true))
165 Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> PartyManager = SocketSubsystem.GetPlayFabPartyManager();
166 Если (PartyManager.IsValid() && PartyManager->IsNetworkConnected())
169   Записывает в bExpectingLeaveNetworkComplete значение true
170   Записывает в TimeToWaitForLeaveNetworkComplete значение CVarPlayFabTimeToWaitForEvent.GetValueOnGameThread()
171   Возвращает true
174 Возвращает Connect_Internal()
```

<a id="sym-541495"></a>

## FPlayFabPartySocket::Listen

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 177 · function

```
bool FPlayFabPartySocket::Listen(int32 MaxBacklog)
```

AST · строки 177–204

```
179 Записывает в bIsServer значение true
181 Если (!NetworkAddress.IsValid())
183   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Cannot start listen server, network address has not been set. SessionName=[%ls]", *BoundSessionName.ToString())
184   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EFAULT)
185   Возвращает false
188 Если (!NetworkAddress->IsValid())
190   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Cannot start listen server, network descriptor is invalid. SessionName=[%ls] Address=[%ls]", *BoundSessionName.ToString(), *NetworkAddress->ToString(true))
191   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EFAULT)
192   Возвращает false
195 Вызывает UE_LOGF(LogPlayFabParty, Log, "Starting connection to PlayFabParty Network as a listen server. SessionName=[%ls] Address=[%ls]", *BoundSessionName.ToString(), *NetworkAddress->ToString(true))
197 Если (PartyNetwork)
200   Возвращает true
203 Возвращает Connect_Internal()
```

<a id="sym-541496"></a>

## FPlayFabPartySocket::WaitForPendingConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 206 · function

```
bool FPlayFabPartySocket::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

AST · строки 206–211

```
209 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
210 Возвращает false
```

<a id="sym-541497"></a>

## FPlayFabPartySocket::HasPendingData

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 213 · function

```
bool FPlayFabPartySocket::HasPendingData(uint32 & PendingDataSize)
```

AST · строки 213–230

```
215 Объявляет — const TUniquePtr<FPlayFabPartyPendingPacket>* PendingPacket = PacketQueue.Peek();
216 Если (!PendingPacket)
218   Записывает в PendingDataSize значение 0
219   Возвращает false
222 Если (!PendingPacket->IsValid())
224   Записывает в PendingDataSize значение 0
225   Возвращает false
228 Записывает в PendingDataSize значение (*PendingPacket)->Data.Num()
229 Возвращает true
```

<a id="sym-541498"></a>

## FPlayFabPartySocket::Accept

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 232 · function

```
FSocket * FPlayFabPartySocket::Accept(const FString & InSocketDescription)
```

AST · строки 232–237

```
235 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
236 Возвращает nullptr
```

<a id="sym-541499"></a>

## FPlayFabPartySocket::Accept

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 239 · function

```
FSocket * FPlayFabPartySocket::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

AST · строки 239–244

```
242 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
243 Возвращает nullptr
```

<a id="sym-541500"></a>

## FPlayFabPartySocket::SendTo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 246 · function

```
bool FPlayFabPartySocket::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

AST · строки 246–305

```
248 Записывает в BytesSent значение 0
250 Объявляет — const uint16 UniqueId = Destination.GetPort();
251 Если (UniqueId == 0)
253   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Attempted to send packet to unknown endpoint")
255   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
256   Возвращает false
259 Если (GetConnectionState() != ESocketConnectionState::SCS_Connected)
261   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Attempted to send packet before connection completed")
263   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_ENOTCONN)
264   Возвращает false
267 Объявляет — Party::PartyEndpoint* PartyEndpoint = nullptr;
269 Объявляет — const PartyError FindEndpointError = PartyNetwork->FindEndpointByUniqueIdentifier(UniqueId, &PartyEndpoint);
270 Если (PARTY_FAILED(FindEndpointError))
272   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Unable to find endpoint for unique id. UniqueId=[%u]", static_cast<uint32>(UniqueId))
274   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EHOSTUNREACH)
275   Возвращает false
278 Объявляет — const uint32_t TargetEndpointCount = 1;
279 Объявляет — Party::PartyEndpoint* const TargetEndpoints[] = { PartyEndpoint };
280 Объявляет — const Party::PartySendMessageOptions Options = Party::PartySendMessageOptions::BestEffortDelivery | Party::PartySendMessageOptions::NonsequentialDelivery | Party::PartySendMessageOptions::CopyDataBuffers | Party::PartySendMessageOptions::CoalesceOpportunistically;
281 Объявляет — const Party::PartySendMessageQueuingConfiguration* MessageConfiguration = nullptr;
282 Объявляет — const uint32_t DataBufferCount = 1;
283 Объявляет — const Party::PartyDataBuffer DataBuffer[] = { {Data, Count} };
284 Объявляет — void* AsyncMessageContext = nullptr;
286 Объявляет — const PartyError SendMessageError = PartyLocalEndpoint->SendMessage( TargetEndpointCount, &TargetEndpoints[0], Options, MessageConfiguration, DataBufferCount, DataBuffer, AsyncMessageContext );
295 Если (PARTY_FAILED(SendMessageError))
297   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to send data to network. ErrorCode=[%u] Error=[%ls]", SendMessageError, *GetPlayFabPartyErrorMessage(SendMessageError))
299   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EINVAL)
300   Возвращает false
303 Записывает в BytesSent значение Count
304 Возвращает true
```

<a id="sym-541501"></a>

## FPlayFabPartySocket::Send

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 307 · function

```
bool FPlayFabPartySocket::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 307–314

```
309 Записывает в BytesSent значение 0
312 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
313 Возвращает false
```

<a id="sym-541502"></a>

## FPlayFabPartySocket::RecvFrom

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 316 · function

```
bool FPlayFabPartySocket::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags)
```

AST · строки 316–359

```
318 Вызывает checkSlow(Data)
319 Вызывает checkSlow(BufferSize >= 0)
321 Записывает в BytesRead значение 0
323 Объявляет — TUniquePtr<FPlayFabPartyPendingPacket> PacketStorage;
324 Объявляет — const TUniquePtr<FPlayFabPartyPendingPacket>* PacketToRead = &PacketStorage;
326 Если (Flags == ESocketReceiveFlags::Peek)
328   Записывает в PacketToRead значение PacketQueue.Peek()
330 Иначе
330   Если (Flags == ESocketReceiveFlags::None)
332     Вызывает PacketQueue.Dequeue(PacketStorage)
334   Иначе
337     Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
338     Возвращает false
341 Если (!PacketToRead || !PacketToRead->IsValid())
344   Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EWOULDBLOCK)
345   Возвращает false
348 Объявляет — const int32 BytesAvailable = (*PacketToRead)->Data.Num();
349 Объявляет — const int32 BytesToWrite = FMath::Min(BytesAvailable, BufferSize);
352 Вызывает FMemory::Memcpy(Data, (*PacketToRead)->Data.GetData(), BytesToWrite)
353 Записывает в BytesRead значение BytesToWrite
356 Записывает в static_cast<FPlayFabPartyInternetAddr&>(Source) значение (*PacketToRead)->Sender
358 Возвращает true
```

<a id="sym-541503"></a>

## FPlayFabPartySocket::Recv

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 361 · function

```
bool FPlayFabPartySocket::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags)
```

AST · строки 361–368

```
363 Записывает в BytesRead значение 0
366 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
367 Возвращает false
```

<a id="sym-541504"></a>

## FPlayFabPartySocket::Wait

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 370 · function

```
bool FPlayFabPartySocket::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 370–373

```
372 Возвращает false
```

<a id="sym-541505"></a>

## FPlayFabPartySocket::GetConnectionState

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 375 · function

```
ESocketConnectionState FPlayFabPartySocket::GetConnectionState()
```

AST · строки 375–403

```
377 Если (SocketConnectError.IsSet())
379   Возвращает ESocketConnectionState::SCS_ConnectionError
382 Если (!NetworkAddress.IsValid())
384   Возвращает ESocketConnectionState::SCS_NotConnected
387 Если (!bIsNetworkConnected || !PartyNetwork)
389   Возвращает ESocketConnectionState::SCS_NotConnected
392 Если (!bIsLocalUserAuthenticated)
394   Возвращает ESocketConnectionState::SCS_NotConnected
397 Если (!bIsEndpointConnected || !PartyLocalEndpoint)
399   Возвращает ESocketConnectionState::SCS_NotConnected
402 Возвращает ESocketConnectionState::SCS_Connected
```

<a id="sym-541506"></a>

## FPlayFabPartySocket::GetAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 405 · function

```
void FPlayFabPartySocket::GetAddress(FInternetAddr & OutAddr)
```

AST · строки 405–414

```
407 Если (!NetworkAddress.IsValid())
409   Записывает в static_cast<FPlayFabPartyInternetAddr&>(OutAddr) значение FPlayFabPartyInternetAddr()
410   Завершает вызов без значения
413 Записывает в static_cast<FPlayFabPartyInternetAddr&>(OutAddr) значение *NetworkAddress.Get()
```

<a id="sym-541507"></a>

## FPlayFabPartySocket::GetPeerAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 416 · function

```
bool FPlayFabPartySocket::GetPeerAddress(FInternetAddr & OutAddr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 416–419

```
418 Возвращает false
```

<a id="sym-541508"></a>

## FPlayFabPartySocket::SetNonBlocking

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 421 · function

```
bool FPlayFabPartySocket::SetNonBlocking(bool bIsNonBlocking)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 421–425

```
424 Возвращает true
```

<a id="sym-541509"></a>

## FPlayFabPartySocket::SetBroadcast

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 427 · function

```
bool FPlayFabPartySocket::SetBroadcast(bool bAllowBroadcast)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 427–431

```
430 Возвращает true
```

<a id="sym-541510"></a>

## FPlayFabPartySocket::SetNoDelay

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 433 · function

```
bool FPlayFabPartySocket::SetNoDelay(bool bIsNoDelay)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 433–437

```
436 Возвращает true
```

<a id="sym-541511"></a>

## FPlayFabPartySocket::JoinMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 439 · function

```
bool FPlayFabPartySocket::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 439–444

```
442 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
443 Возвращает false
```

<a id="sym-541512"></a>

## FPlayFabPartySocket::JoinMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 446 · function

```
bool FPlayFabPartySocket::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 446–451

```
449 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
450 Возвращает false
```

<a id="sym-541513"></a>

## FPlayFabPartySocket::LeaveMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 453 · function

```
bool FPlayFabPartySocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

AST · строки 453–458

```
456 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
457 Возвращает false
```

<a id="sym-541514"></a>

## FPlayFabPartySocket::LeaveMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 460 · function

```
bool FPlayFabPartySocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

AST · строки 460–465

```
463 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
464 Возвращает false
```

<a id="sym-541515"></a>

## FPlayFabPartySocket::SetMulticastLoopback

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 467 · function

```
bool FPlayFabPartySocket::SetMulticastLoopback(bool bLoopback)
```

AST · строки 467–472

```
470 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
471 Возвращает false
```

<a id="sym-541516"></a>

## FPlayFabPartySocket::SetMulticastTtl

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 474 · function

```
bool FPlayFabPartySocket::SetMulticastTtl(uint8 TimeToLive)
```

AST · строки 474–479

```
477 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
478 Возвращает false
```

<a id="sym-541517"></a>

## FPlayFabPartySocket::SetMulticastInterface

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 481 · function

```
bool FPlayFabPartySocket::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

AST · строки 481–486

```
484 Вызывает SocketSubsystem.SetLastSocketError(ESocketErrors::SE_EOPNOTSUPP)
485 Возвращает false
```

<a id="sym-541518"></a>

## FPlayFabPartySocket::SetReuseAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 488 · function

```
bool FPlayFabPartySocket::SetReuseAddr(bool bAllowReuse)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 488–492

```
491 Возвращает true
```

<a id="sym-541519"></a>

## FPlayFabPartySocket::SetLinger

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 494 · function

```
bool FPlayFabPartySocket::SetLinger(bool bShouldLinger,int32 Timeout)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 494–498

```
497 Возвращает true
```

<a id="sym-541520"></a>

## FPlayFabPartySocket::SetRecvErr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 500 · function

```
bool FPlayFabPartySocket::SetRecvErr(bool bUseErrorQueue)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 500–504

```
503 Возвращает true
```

<a id="sym-541521"></a>

## FPlayFabPartySocket::SetSendBufferSize

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 506 · function

```
bool FPlayFabPartySocket::SetSendBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 506–510

```
509 Возвращает true
```

<a id="sym-541522"></a>

## FPlayFabPartySocket::SetReceiveBufferSize

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 512 · function

```
bool FPlayFabPartySocket::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 512–516

```
515 Возвращает true
```

<a id="sym-541523"></a>

## FPlayFabPartySocket::GetPortNo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 518 · function

```
int32 FPlayFabPartySocket::GetPortNo()
```

AST · строки 518–526

```
520 Если (!NetworkAddress.IsValid())
522   Возвращает -1
525 Возвращает NetworkAddress->GetPort()
```

<a id="sym-541524"></a>

## FPlayFabPartySocket::TickDispatch

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 528 · function

```
void FPlayFabPartySocket::TickDispatch(float DeltaTime)
```

AST · строки 528–574

```
530 Если (bIsServer)
532   Завершает вызов без значения
535 Если (bExpectingLeaveNetworkComplete)
537   Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> PartyManager = SocketSubsystem.GetPlayFabPartyManager();
538   Если (PartyManager.IsValid() && !PartyManager->IsNetworkConnected())
540     Записывает в bExpectingLeaveNetworkComplete значение false
542     Если (!Connect_Internal())
544       Записывает в SocketConnectError значение ESocketErrors::SE_EFAULT
547     Завершает вызов без значения
550   Обновляет TimeToWaitForLeaveNetworkComplete операцией -= с DeltaTime
551   Если (TimeToWaitForLeaveNetworkComplete < 0.0f)
553     Записывает в bExpectingLeaveNetworkComplete значение false
555     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Time out to waiting for leave network complete event.")
556     Записывает в SocketConnectError значение ESocketErrors::SE_ETIMEDOUT
558     Завершает вызов без значения
562 Если (bExpectingNewInvitationData)
564   Обновляет TimeToWaitForNewInvitationData операцией -= с DeltaTime
565   Если (TimeToWaitForNewInvitationData <= 0.0f)
567     Вызывает UE_LOGF(LogPlayFabParty, Warning, "No new invitation data received after waiting, closing socket.")
568     Записывает в SocketConnectError значение ESocketErrors::SE_ETIMEDOUT
570     Записывает в bExpectingNewInvitationData значение false
571     Вызывает Close()
```

<a id="sym-541525"></a>

## FPlayFabPartySocket::GetContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 576 · function

```
uint64 FPlayFabPartySocket::GetContext() const
```

AST · строки 576–579

```
578 Возвращает SocketContext
```

<a id="sym-541526"></a>

## FPlayFabPartySocket::IsServer

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 581 · function

```
bool FPlayFabPartySocket::IsServer() const
```

AST · строки 581–584

```
583 Возвращает bIsServer
```

<a id="sym-541527"></a>

## FPlayFabPartySocket::IsNetworkConnected

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 586 · function

```
bool FPlayFabPartySocket::IsNetworkConnected() const
```

AST · строки 586–589

```
588 Возвращает PartyNetwork && bIsNetworkConnected
```

<a id="sym-541528"></a>

## FPlayFabPartySocket::HasAuthenticated

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 591 · function

```
bool FPlayFabPartySocket::HasAuthenticated() const
```

AST · строки 591–594

```
593 Возвращает bIsLocalUserAuthenticated
```

<a id="sym-541529"></a>

## FPlayFabPartySocket::IsEndpointConnected

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 596 · function

```
bool FPlayFabPartySocket::IsEndpointConnected() const
```

AST · строки 596–599

```
598 Возвращает PartyLocalEndpoint && bIsEndpointConnected
```

<a id="sym-541530"></a>

## FPlayFabPartySocket::AuthenticateWithNetwork

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 601 · function

```
bool FPlayFabPartySocket::AuthenticateWithNetwork(const FString & NetworkInvitation)
```

AST · строки 601–631

```
603 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "AuthenticateWithNetwork ")
605 Записывает в PendingNetworkInvitation значение NetworkInvitation
608 Если (!IsNetworkConnected())
610   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Waiting to authenticate with the network until we are connected to it. SessionName=[%ls] NetworkInvitation=[%ls]", *BoundSessionName.ToString(), *NetworkInvitation)
611   Возвращает true
614 Объявляет — Party::PartyLocalUser* LocalUser = GetLocalUser();
615 Если (!LocalUser)
617   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start authenticating local user with network as the local user has gone away. SessionName=[%ls] NetworkInvitation=[%ls]", *BoundSessionName.ToString(), *NetworkInvitation)
618   Возвращает false
621 Объявляет — void* SocketContextPtr = reinterpret_cast<void*>(SocketContext);
622 Объявляет — const PartyError AuthenticateUserError = PartyNetwork->AuthenticateLocalUser(LocalUser, TCHAR_TO_ANSI(*NetworkInvitation), SocketContextPtr);
623 Если (PARTY_FAILED(AuthenticateUserError))
625   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start authenticating local user with PlayFabParty. ErrorCode=[%u] Error=[%ls] SessionName=[%ls] NetworkInvitation=[%ls]", AuthenticateUserError, *GetPlayFabPartyErrorMessage(AuthenticateUserError), *BoundSessionName.ToString(), *NetworkInvitation)
626   Возвращает false
629 Вызывает UE_LOGF(LogPlayFabParty, Log, "Attempting to authenticate with network. SessionName=[%ls] NetworkInvitation=[%ls]", *BoundSessionName.ToString(), *NetworkInvitation)
630 Возвращает true
```

<a id="sym-541531"></a>

## FPlayFabPartySocket::CreateLocalEndPoint

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 633 · function

```
bool FPlayFabPartySocket::CreateLocalEndPoint()
```

AST · строки 633–663

```
635 Если (!bIsNetworkConnected)
637   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating local endpoint as we are not connected to a network")
638   Возвращает false
640 Вызывает check(PartyNetwork)
642 Если (!bIsLocalUserAuthenticated)
644   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating local endpoint as we are not authenticated with the network")
645   Возвращает false
648 Объявляет — Party::PartyLocalUser* LocalUser = GetLocalUser();
649 Объявляет — uint32 PropertyCount = 0;
650 Объявляет — const PartyString* PropertyNameList = nullptr;
651 Объявляет — const Party::PartyDataBuffer* PropertyKeyList = nullptr;
652 Объявляет — void* SocketContextPtr = reinterpret_cast<void*>(SocketContext);
654 Объявляет — PartyError CreateEndpointError = PartyNetwork->CreateEndpoint(LocalUser, PropertyCount, PropertyNameList, PropertyKeyList, SocketContextPtr, &PartyLocalEndpoint);
655 Если (PARTY_FAILED(CreateEndpointError))
657   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating local endpoint. ErrorCode=[%u] Error=[%ls]", CreateEndpointError, *GetPlayFabPartyErrorMessage(CreateEndpointError))
658   Возвращает false
661 Вызывает UE_LOGF(LogPlayFabParty, Log, "Creating Local Endpoint. SessionName=[%ls]", *BoundSessionName.ToString())
662 Возвращает true
```

<a id="sym-541532"></a>

## FPlayFabPartySocket::CreateInvitation

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 665 · function

```
bool FPlayFabPartySocket::CreateInvitation()
```

AST · строки 665–759

```
667 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Creating party invitation")
668 Объявляет — Party::PartyLocalUser* LocalUser = GetLocalUser();
669 Если (!LocalUser)
671   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating party invitation, local user is invalid")
673   Возвращает false
676 Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> PartyManager = SocketSubsystem.GetPlayFabPartyManager();
677 Если (!PartyManager.IsValid())
679   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating party invitation, party manager is invalid")
681   Возвращает false
685 Объявляет — TArray<uint64> MissingMembers;
686 Перебор — for (const uint64 MemberXuid : SessionMembers)
688   Если (!PartyManager->HaveEntityIdForXuid(MemberXuid))
690     Вызывает MissingMembers.Add(MemberXuid)
695 Если (MissingMembers.Num() > 0)
697   Объявляет — const Party::PartyXblLocalChatUser* XboxChatUser = PartyManager->GetPartyXboxLocalChatUser();
698   Если (!XboxChatUser)
700     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating party invitation, local xbox chat user invalid")
702     Вызывает Close()
703     Возвращает false
706   Объявляет — const uint32 MembersNum = MissingMembers.Num();
707   Объявляет — const uint64* Members = MissingMembers.GetData();
708   Объявляет — void* SocketContextPtr = reinterpret_cast<void*>(SocketContext);
710   Объявляет — const PartyError GetEntityIdsError = Party::PartyXblManager::GetSingleton().GetEntityIdsFromXboxLiveUserIds(MembersNum, Members, XboxChatUser, SocketContextPtr);
711   Если (PARTY_FAILED(GetEntityIdsError))
713     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start querying EntityIds. ErrorCode=[%u] Error=[%ls]", GetEntityIdsError, *GetPlayFabPartyErrorMessage(GetEntityIdsError))
714     Возвращает false
717   Возвращает true
720 Если (PartyInvitation)
722   Вызывает PartyNetwork->RevokeInvitation(LocalUser, PartyInvitation, nullptr)
723   Записывает в PartyInvitation значение nullptr
727 Объявляет — const FString InvitationString(FGuid::NewGuid().ToString());
728 Объявляет — const auto ConvertedInitialInvitationString = StringCast<ANSICHAR>(*InvitationString);
731 Объявляет — TArray<PartyString> EntityIdList;
732 Вызывает EntityIdList.AddUninitialized(SessionMembers.Num())
733 Цикл — for (int32 Index = 0; Index < EntityIdList.Num(); ++Index)
735   Записывает в EntityIdList[Index] значение PartyManager->GetEntityIdForXuid(SessionMembers[Index])
738 Объявляет — Party::PartyInvitationConfiguration InvitationConfiguration = {};
739 Записывает в InvitationConfiguration.identifier значение ConvertedInitialInvitationString.Get()
740 Записывает в InvitationConfiguration.revocability значение Party::PartyInvitationRevocability::Creator
741 Записывает в InvitationConfiguration.entityIdCount значение EntityIdList.Num()
742 Записывает в InvitationConfiguration.entityIds значение EntityIdList.GetData()
744 Объявляет — void* SocketContextPtr = reinterpret_cast<void*>(SocketContext);
746 Объявляет — Party::PartyInvitation* NewInvite = nullptr;
748 Объявляет — const PartyError CreateInvitationError = PartyNetwork->CreateInvitation(LocalUser, &InvitationConfiguration, SocketContextPtr, &NewInvite);
749 Если (PARTY_FAILED(CreateInvitationError))
751   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to start creating party invitation. ErrorCode=[%u] Error=[%ls]", CreateInvitationError, *GetPlayFabPartyErrorMessage(CreateInvitationError))
752   Возвращает false
755 Записывает в PartyInvitation значение NewInvite
757 Вызывает UE_LOGF(LogPlayFabParty, Log, "Started creating new party invitation for session. SessionName=[%ls]", *BoundSessionName.ToString())
758 Возвращает true
```

<a id="sym-541533"></a>

## FPlayFabPartySocket::HandleConnectToNetworkComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 761 · function

```
void FPlayFabPartySocket::HandleConnectToNetworkComplete()
```

AST · строки 761–817

```
763 Вызывает UE_LOGF(LogPlayFabParty, Log, "Successfully connected to network")
765 Записывает в bIsNetworkConnected значение true
768 Если (PendingNetworkInvitation.IsSet())
770   Объявляет — const FString NetworkInvitation = MoveTemp(PendingNetworkInvitation.GetValue());
771   Вызывает PendingNetworkInvitation.Reset()
773   Вызывает AuthenticateWithNetwork(NetworkInvitation)
775 Иначе
775   Если (!bIsServer)
778     Объявляет — IOnlineSessionPtr SessionInterface = WeakSessionInterface.Pin();
779     Если (!SessionInterface.IsValid())
781       Вызывает UE_LOGF(LogPlayFabParty, Warning, "Session Interface went away! Session=[%ls]", *BoundSessionName.ToString())
782       Завершает вызов без значения
785     Объявляет — FOnlineSessionSettings* SessionSettings = SessionInterface->GetSessionSettings(BoundSessionName);
786     Если (!SessionSettings)
788       Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not retrieve session settings! Session=[%ls]", *BoundSessionName.ToString())
789       Завершает вызов без значения
793     Объявляет — FString InvitationKey;
794     Если (!SessionSettings->Get(SETTING_CUSTOM_JOIN_INFO, InvitationKey))
796       Вызывает UE_LOGF(LogPlayFabParty, Verbose, "No invitation set yet, waiting for a SessionCustomDataChanged event instead. Session=[%ls]", *BoundSessionName.ToString())
797       Завершает вызов без значения
799     Вызывает SessionSettings->Get(SETTING_CUSTOM_JOIN_INFO, InvitationKey)
800     Объявляет — const auto KeyStringConv = StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()));
801     Объявляет — const char* const KeyPtr = reinterpret_cast<const char*>(KeyStringConv.Get());
802     Объявляет — int32 Pos = InvitationKey.Find(KeyPtr);
803     Если (Pos > 0)
805       Записывает в InvitationKey значение InvitationKey.Mid(Pos + KeyStringConv.Length())
809     Если (InvitationKey.IsEmpty())
811       Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Empty invitation string set, waiting for a SessionCustomDataChanged event instead. Session=[%ls]", *BoundSessionName.ToString())
812       Завершает вызов без значения
815     Вызывает AuthenticateWithNetwork(InvitationKey)
```

<a id="sym-541534"></a>

## FPlayFabPartySocket::HandleLocalUserAuthenticationComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 819 · function

```
void FPlayFabPartySocket::HandleLocalUserAuthenticationComplete()
```

AST · строки 819–826

```
821 Вызывает UE_LOGF(LogPlayFabParty, Log, "Successfully authenticated with network")
823 Записывает в bIsLocalUserAuthenticated значение true
825 Вызывает CreateLocalEndPoint()
```

<a id="sym-541535"></a>

## FPlayFabPartySocket::HandleCreateLocalEndpointComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 828 · function

```
void FPlayFabPartySocket::HandleCreateLocalEndpointComplete()
```

AST · строки 828–869

```
830 Вызывает UE_LOGF(LogPlayFabParty, Log, "Successfully created local endpoint")
832 Записывает в bIsEndpointConnected значение true
834 Если (!PartyLocalEndpoint)
836   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Ignoring new local endpoint as we have closed our socket since we started creating it. SessionName=[%ls]", *BoundSessionName.ToString())
838   Вызывает Close()
839   Завершает вызов без значения
842 Объявляет — uint16 LocalUniqueId = 0u;
843 Объявляет — const PartyError GetUniqueIdError = PartyLocalEndpoint->GetUniqueIdentifier(&LocalUniqueId);
844 Если (PARTY_FAILED(GetUniqueIdError))
846   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to get local network endpoint unique id. ErrorCode=[%u] Error=[%ls]", GetUniqueIdError, *GetPlayFabPartyErrorMessage(GetUniqueIdError))
848   Вызывает Close()
849   Завершает вызов без значения
852 Вызывает UE_LOGF(LogPlayFabParty, Log, "Local endpoint unique id is %u", static_cast<uint32>(LocalUniqueId))
854 Если (bIsServer)
857   Объявляет — IOnlineSessionPtr SessionInterface = WeakSessionInterface.Pin();
858   Если (!SessionInterface.IsValid())
860     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not update session with network information, our session interface went away! Session=[%ls]", *BoundSessionName.ToString())
861     Завершает вызов без значения
864   Если (SessionInterface->GetNamedSession(BoundSessionName))
866     Вызывает HandleCreateSessionComplete(BoundSessionName, true)
```

<a id="sym-541536"></a>

## FPlayFabPartySocket::HandleEndpointMessageReceived

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 871 · function

```
void FPlayFabPartySocket::HandleEndpointMessageReceived(FPlayFabPartyPendingPacket && Message)
```

AST · строки 871–874

```
873 Вызывает PacketQueue.Enqueue(MakeUnique<FPlayFabPartyPendingPacket>(MoveTemp(Message)))
```

<a id="sym-541537"></a>

## FPlayFabPartySocket::HandleCreateInvitationCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 876 · function

```
void FPlayFabPartySocket::HandleCreateInvitationCompleted(Party::PartyInvitation * Invitation,const bool bWasSuccessful)
```

AST · строки 876–931

```
879 Если (Invitation != PartyInvitation)
881   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Non-latest party invitation finished creating, ignoring")
882   Завершает вызов без значения
885 Если (!bWasSuccessful)
887   Вызывает UE_LOGF(LogPlayFabParty, Error, "Failed to create PlayFabParty invitation")
889   Записывает в PartyInvitation значение nullptr
890   Завершает вызов без значения
893 Объявляет — const Party::PartyInvitationConfiguration* PartyInvitationConfig = nullptr;
895 Объявляет — const PartyError GetInvitationConfigError = Invitation->GetInvitationConfiguration(&PartyInvitationConfig);
896 Если (PARTY_FAILED(GetInvitationConfigError))
898   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to get newly created party invitation's config. ErrorCode=[%u] Error=[%ls]", GetInvitationConfigError, *GetPlayFabPartyErrorMessage(GetInvitationConfigError))
899   Завершает вызов без значения
901 Вызывает check(PartyInvitationConfig)
903 Объявляет — IOnlineSessionPtr SessionInterface = WeakSessionInterface.Pin();
904 Если (!SessionInterface.IsValid())
906   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not update session with network invitation, our session interface went away! Session=[%ls]", *BoundSessionName.ToString())
908   Вызывает Close()
909   Завершает вызов без значения
912 Объявляет — FOnlineSessionSettings* SessionSettings = SessionInterface->GetSessionSettings(BoundSessionName);
913 Если (!SessionSettings)
915   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not retrieve session settings, abandoning session! Session=[%ls]", *BoundSessionName.ToString())
917   Вызывает Close()
918   Завершает вызов без значения
921 Объявляет — FString InviteValue(ANSI_TO_TCHAR(PartyInvitationConfig->identifier));
923 Вызывает SessionSettings->Set(SETTING_PLAYFABPARTY_INVITATION, MoveTemp(InviteValue), EOnlineDataAdvertisementType::ViaOnlineService)
924 Вызывает UE_LOGF(LogPlayFabParty, Verbose, "updating session with new PlayFabParty invitation string")
926 Если (!SessionInterface->UpdateSession(BoundSessionName, *SessionSettings, true))
928   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to update session with new PlayFabParty invitation string")
929   Завершает вызов без значения
```

<a id="sym-541538"></a>

## FPlayFabPartySocket::HandleGetEntityIdsFromXboxLiveUserIdsCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 933 · function

```
void FPlayFabPartySocket::HandleGetEntityIdsFromXboxLiveUserIdsCompleted(const bool bWasSuccessful)
```

AST · строки 933–938

```
935 Вызывает UE_LOGF(LogPlayFabParty, Log, "Finished querying EntityIDs for session members. bWasSuccessful=[%d]", bWasSuccessful)
937 Вызывает CreateInvitation()
```

<a id="sym-541539"></a>

## FPlayFabPartySocket::GetLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 940 · function

```
Party::PartyLocalUser * FPlayFabPartySocket::GetLocalUser()
```

AST · строки 940–951

```
942 Объявляет — TSharedPtr<FPlayFabPartyManager, ESPMode::ThreadSafe> PlayFabManager = SocketSubsystem.GetPlayFabPartyManager();
943 Если (!ensure(PlayFabManager.IsValid()))
946   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to get local user as our manager has shutdown")
947   Возвращает nullptr
950 Возвращает PlayFabManager->GetPartyLocalUser()
```

<a id="sym-541540"></a>

## FPlayFabPartySocket::SetNetworkAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 953 · function

```
bool FPlayFabPartySocket::SetNetworkAddress(const FInternetAddr & Addr)
```

AST · строки 953–968

```
955 Если (!Addr.IsValid())
957   Возвращает false
960 Если (NetworkAddress.IsValid())
962   Вызывает Close()
963   Вызывает NetworkAddress.Reset()
966 Записывает в NetworkAddress значение StaticCastSharedRef<FPlayFabPartyInternetAddr>(Addr.Clone())
967 Возвращает true
```

<a id="sym-541541"></a>

## FPlayFabPartySocket::Connect_Internal

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 970 · function

```
bool FPlayFabPartySocket::Connect_Internal()
```

AST · строки 970–985

```
972 Объявляет — Party::PartyManager& PlayFabParty = Party::PartyManager::GetSingleton();
974 Объявляет — void* SocketContextPtr = reinterpret_cast<void*>(SocketContext);
976 Объявляет — const PartyError ConnectError = PlayFabParty.ConnectToNetwork(NetworkAddress->GetNetworkDescriptor(), SocketContextPtr, &PartyNetwork);
977 Если (PARTY_FAILED(ConnectError))
979   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to connect to network due to error. ErrorCode=[%u] Error=[%ls]", ConnectError, *GetPlayFabPartyErrorMessage(ConnectError))
981   Возвращает false
984 Возвращает PartyNetwork != nullptr
```

<a id="sym-541542"></a>

## FPlayFabPartySocket::HandleCreateSessionComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 987 · function

```
void FPlayFabPartySocket::HandleCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 987–1053

```
989 Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Received CreateSessionComplete event. NewSession=[%ls] bWasSuccessful=[%d]", *SessionName.ToString(), bWasSuccessful)
992 Если (!bIsServer)
994   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Session create completed, but ignoring this event as we are a client. Session=[%ls]", *BoundSessionName.ToString())
995   Завершает вызов без значения
999 Если (BoundSessionName != SessionName)
1001   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring Session create for different session. BoundSession=[%ls] CreatedSession=[%ls]", *BoundSessionName.ToString(), *SessionName.ToString())
1002   Завершает вызов без значения
1006 Если (!bWasSuccessful)
1008   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Create Session event completed, but failed. Waiting on success before we may advertise session. Session=[%ls]", *BoundSessionName.ToString())
1009   Завершает вызов без значения
1013 Если (!bIsEndpointConnected || !PartyLocalEndpoint)
1015   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Session create completed, but our endpoint isn't ready yet. Waiting for local endpoint before we may advertise session. Session=[%ls]", *BoundSessionName.ToString())
1016   Завершает вызов без значения
1019 Объявляет — IOnlineSessionPtr SessionInterface = WeakSessionInterface.Pin();
1020 Если (!SessionInterface.IsValid())
1022   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not update session with network invitation, our session interface went away! Session=[%ls]", *BoundSessionName.ToString())
1024   Вызывает Close()
1025   Завершает вызов без значения
1028 Объявляет — FOnlineSessionSettings* SessionSettings = SessionInterface->GetSessionSettings(BoundSessionName);
1029 Если (!SessionSettings)
1031   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Could not retrieve session settings, abandoning session! Session=[%ls]", *BoundSessionName.ToString())
1033   Вызывает Close()
1034   Завершает вызов без значения
1037 Если (!SessionSettings->Settings.Find(SETTING_CUSTOM_JOIN_INFO))
1039   Объявляет — FString SessionKey(FString::Printf(TEXT("unreal://%s"), *FPlayFabPartyInternetAddr(*PartyLocalEndpoint).ToString(true)));
1041   Обновляет SessionKey операцией += с StringCast<UTF8CHAR>(*(SETTING_CUSTOM_JOIN_INFO.ToString()))
1042   Обновляет SessionKey операцией += с MoveTemp(PendingNetworkInvitation.GetValue())
1043   Вызывает SessionSettings->Set(SETTING_CUSTOM_JOIN_INFO, MoveTemp(SessionKey), EOnlineDataAdvertisementType::ViaOnlineService)
1045   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "update session with playfab session key string")
1046   Если (!SessionInterface->UpdateSession(BoundSessionName, *SessionSettings, true))
1048     Вызывает UE_LOGF(LogPlayFabParty, Warning, "Failed to update session with playfab session key string")
1050     Вызывает Close()
```

<a id="sym-541543"></a>

## FPlayFabPartySocket::HandleSessionCustomDataChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 1055 · function

```
void FPlayFabPartySocket::HandleSessionCustomDataChanged(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

AST · строки 1055–1103

```
1057 Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Received SessionCustomDataChanged event. ChangedSession=[%ls]", *SessionName.ToString())
1060 Если (bIsServer)
1062   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionCustomDataChanged event as we are the server. ChangedSession=[%ls]", *SessionName.ToString())
1063   Завершает вызов без значения
1067 Если (BoundSessionName != SessionName)
1069   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionCustomDataChanged event for wrong session. BoundSessionName=[%ls] ChangedSession=[%ls]", *BoundSessionName.ToString(), *SessionName.ToString())
1070   Завершает вызов без значения
1074 Если (bIsLocalUserAuthenticated)
1076   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionCustomDataChanged event as we are already authenticated. BoundSessionName=[%ls] ChangedSession=[%ls]", *BoundSessionName.ToString(), *SessionName.ToString())
1077   Завершает вызов без значения
1081 Объявляет — FString InvitationKey;
1082 Если (!SessionSettings.Get(SETTING_PLAYFABPARTY_INVITATION, InvitationKey))
1084   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received SessionCustomDataChanged event, but could not find a set invitation. ChangedSession=[%ls]", *SessionName.ToString())
1085   Завершает вызов без значения
1089 Если (InvitationKey.IsEmpty())
1091   Вызывает UE_LOGF(LogPlayFabParty, Verbose, "Received SessionCustomDataChanged event, but the invitation was empty. ChangedSession=[%ls]", *SessionName.ToString())
1092   Завершает вызов без значения
1096 Если (!PendingNetworkInvitation.IsSet() || PendingNetworkInvitation.GetValue() != InvitationKey)
1098   Вызывает UE_LOGF(LogPlayFabParty, Log, "Received SessionCustomDataChanged event with new network invitation, attempting to authenticate with the network. ChangedSession=[%ls] Invitation=[%ls]", *SessionName.ToString(), *InvitationKey)
1100   Записывает в bExpectingNewInvitationData значение false
1101   Вызывает AuthenticateWithNetwork(InvitationKey)
```

<a id="sym-541544"></a>

## FPlayFabPartySocket::HandleSessionParticipantJoined

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 1105 · function

```
void FPlayFabPartySocket::HandleSessionParticipantJoined(FName SessionName,const FUniqueNetId & UniqueId)
```

AST · строки 1105–1142

```
1107 Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Received SessionParticipantJoined event. ChangedSession=[%ls] UniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
1110 Если (BoundSessionName != SessionName)
1112   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionParticipantJoined event for wrong session. BoundSessionName=[%ls] ChangedSession=[%ls]", *BoundSessionName.ToString(), *SessionName.ToString())
1113   Завершает вызов без значения
1117 Если (!bIsServer)
1119   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionParticipantJoined event because we are a client. SessionName=[%ls]", *SessionName.ToString())
1120   Завершает вызов без значения
1123 Объявляет — const uint64 Xuid = FCString::Strtoui64(*UniqueId.ToString(), nullptr, 10);
1124 Если (Xuid == 0)
1126   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received SessionParticipantJoined event for invalid participant. SessionName=[%ls] UniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
1127   Завершает вызов без значения
1130 Если (!SessionMembers.Contains(Xuid))
1132   Вызывает SessionMembers.Add(Xuid)
1134   Вызывает UE_LOGF(LogPlayFabParty, Log, "Creating new session invitation as a new player has joined. SessionName=[%ls] NewUniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
1136   Вызывает CreateInvitation()
1138 Иначе
1140   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received SessionParticipantJoined event for participant who is already registered in session. SessionName=[%ls] UniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
```

<a id="sym-541545"></a>

## FPlayFabPartySocket::HandleSessionParticipantLeft

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 1144 · function

```
void FPlayFabPartySocket::HandleSessionParticipantLeft(FName SessionName,const FUniqueNetId & UniqueId,EOnSessionParticipantLeftReason LeaveReason)
```

AST · строки 1144–1179

```
1146 Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Received SessionParticipantLeft event. ChangedSession=[%ls] UniqueId=[%ls] Motive=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString(), ToLogString(LeaveReason))
1149 Если (BoundSessionName != SessionName)
1151   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionParticipantLeft event for wrong session. BoundSessionName=[%ls] ChangedSession=[%ls]", *BoundSessionName.ToString(), *SessionName.ToString())
1152   Завершает вызов без значения
1156 Если (!bIsServer)
1158   Вызывает UE_LOGF(LogPlayFabParty, VeryVerbose, "Ignoring SessionParticipantLeft event because we are a client. SessionName=[%ls]", *SessionName.ToString())
1159   Завершает вызов без значения
1162 Объявляет — const uint64 Xuid = FCString::Strtoui64(*UniqueId.ToString(), nullptr, 10);
1163 Если (Xuid == 0)
1165   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received SessionParticipantLeft event for invalid participant. SessionName=[%ls] UniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
1166   Завершает вызов без значения
1169 Если (SessionMembers.Remove(Xuid) > 0)
1171   Вызывает UE_LOGF(LogPlayFabParty, Log, "Creating new session invitation as an existing player has left. SessionName=[%ls] NewUniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
1173   Вызывает CreateInvitation()
1175 Иначе
1177   Вызывает UE_LOGF(LogPlayFabParty, Warning, "Received SessionParticipantLeft event for participant who was not registered in session. SessionName=[%ls] UniqueId=[%ls]", *SessionName.ToString(), *UniqueId.ToDebugString())
```

<a id="sym-541546"></a>

## FPlayFabPartySocket::HandleAuthorizationFailure

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.cpp, строка 1181 · function

```
void FPlayFabPartySocket::HandleAuthorizationFailure()
```

AST · строки 1181–1186

```
1183 Вызывает UE_LOGF(LogPlayFabParty, Warning, "Attempt to authorization failed, it could be old invite. Will try to wait for new invitation data then retry.")
1184 Записывает в bExpectingNewInvitationData значение true
1185 Записывает в TimeToWaitForNewInvitationData значение CVarPlayFabTimeToWaitForEvent.GetValueOnGameThread()
```

<a id="sym-541547"></a>

## FPlayFabPartySocket::FPlayFabPartySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 38 · prototype

```
FPlayFabPartySocket::FPlayFabPartySocket(FPlayFabPartySocketSubsystem & SocketSubsystem,IOnlineSubsystem & OnlineSubsystem,const FName SessionName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541488)

<a id="sym-541548"></a>

## FPlayFabPartySocket::~FPlayFabPartySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 39 · prototype

```
FPlayFabPartySocket::~FPlayFabPartySocket()
```

[Разбор связанной реализации](symbols-0542.md#sym-541489)

<a id="sym-541549"></a>

## FPlayFabPartySocket::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 42 · prototype

```
bool FPlayFabPartySocket::Shutdown(ESocketShutdownMode Mode)
```

[Разбор связанной реализации](symbols-0542.md#sym-541490)

Комментарий исходника

```
~ Begin FSocket Interface
```

<a id="sym-541550"></a>

## FPlayFabPartySocket::Close

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 43 · prototype

```
bool FPlayFabPartySocket::Close()
```

[Разбор связанной реализации](symbols-0542.md#sym-541491)

<a id="sym-541551"></a>

## FPlayFabPartySocket::Bind

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 44 · prototype

```
bool FPlayFabPartySocket::Bind(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541493)

<a id="sym-541552"></a>

## FPlayFabPartySocket::Connect

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 45 · prototype

```
bool FPlayFabPartySocket::Connect(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541494)

<a id="sym-541553"></a>

## FPlayFabPartySocket::Listen

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 46 · prototype

```
bool FPlayFabPartySocket::Listen(int32 MaxBacklog)
```

[Разбор связанной реализации](symbols-0542.md#sym-541495)

<a id="sym-541554"></a>

## FPlayFabPartySocket::WaitForPendingConnection

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 47 · prototype

```
bool FPlayFabPartySocket::WaitForPendingConnection(bool & bHasPendingConnection,const FTimespan & WaitTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541496)

<a id="sym-541555"></a>

## FPlayFabPartySocket::HasPendingData

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 48 · prototype

```
bool FPlayFabPartySocket::HasPendingData(uint32 & PendingDataSize)
```

[Разбор связанной реализации](symbols-0542.md#sym-541497)

<a id="sym-541556"></a>

## FPlayFabPartySocket::Accept

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 49 · prototype

```
FSocket * FPlayFabPartySocket::Accept(const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0542.md#sym-541498)

<a id="sym-541557"></a>

## FPlayFabPartySocket::Accept

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 50 · prototype

```
FSocket * FPlayFabPartySocket::Accept(FInternetAddr & OutAddr,const FString & InSocketDescription)
```

[Разбор связанной реализации](symbols-0542.md#sym-541499)

<a id="sym-541558"></a>

## FPlayFabPartySocket::SendTo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 51 · prototype

```
bool FPlayFabPartySocket::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-0542.md#sym-541500)

<a id="sym-541559"></a>

## FPlayFabPartySocket::Send

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 52 · prototype

```
bool FPlayFabPartySocket::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-0542.md#sym-541501)

<a id="sym-541560"></a>

## FPlayFabPartySocket::RecvFrom

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 53 · prototype

```
bool FPlayFabPartySocket::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0542.md#sym-541502)

<a id="sym-541561"></a>

## FPlayFabPartySocket::Recv

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 54 · prototype

```
bool FPlayFabPartySocket::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0542.md#sym-541503)

<a id="sym-541562"></a>

## FPlayFabPartySocket::Wait

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 55 · prototype

```
bool FPlayFabPartySocket::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541504)

<a id="sym-541563"></a>

## FPlayFabPartySocket::GetConnectionState

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 56 · prototype

```
ESocketConnectionState FPlayFabPartySocket::GetConnectionState()
```

[Разбор связанной реализации](symbols-0542.md#sym-541505)

<a id="sym-541564"></a>

## FPlayFabPartySocket::GetAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 57 · prototype

```
void FPlayFabPartySocket::GetAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541506)

<a id="sym-541565"></a>

## FPlayFabPartySocket::GetPeerAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 58 · prototype

```
bool FPlayFabPartySocket::GetPeerAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541507)

<a id="sym-541566"></a>

## FPlayFabPartySocket::SetNonBlocking

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 59 · prototype

```
bool FPlayFabPartySocket::SetNonBlocking(bool bIsNonBlocking=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541508)

<a id="sym-541567"></a>

## FPlayFabPartySocket::SetBroadcast

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 60 · prototype

```
bool FPlayFabPartySocket::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541509)

<a id="sym-541568"></a>

## FPlayFabPartySocket::SetNoDelay

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 61 · prototype

```
bool FPlayFabPartySocket::SetNoDelay(bool bIsNoDelay=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541510)

<a id="sym-541569"></a>

## FPlayFabPartySocket::JoinMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 62 · prototype

```
bool FPlayFabPartySocket::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541511)

<a id="sym-541570"></a>

## FPlayFabPartySocket::JoinMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 63 · prototype

```
bool FPlayFabPartySocket::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541512)

<a id="sym-541571"></a>

## FPlayFabPartySocket::LeaveMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 64 · prototype

```
bool FPlayFabPartySocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541513)

<a id="sym-541572"></a>

## FPlayFabPartySocket::LeaveMulticastGroup

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 65 · prototype

```
bool FPlayFabPartySocket::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541514)

<a id="sym-541573"></a>

## FPlayFabPartySocket::SetMulticastLoopback

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 66 · prototype

```
bool FPlayFabPartySocket::SetMulticastLoopback(bool bLoopback)
```

[Разбор связанной реализации](symbols-0542.md#sym-541515)

<a id="sym-541574"></a>

## FPlayFabPartySocket::SetMulticastTtl

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 67 · prototype

```
bool FPlayFabPartySocket::SetMulticastTtl(uint8 TimeToLive)
```

[Разбор связанной реализации](symbols-0542.md#sym-541516)

<a id="sym-541575"></a>

## FPlayFabPartySocket::SetMulticastInterface

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 68 · prototype

```
bool FPlayFabPartySocket::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541517)

<a id="sym-541576"></a>

## FPlayFabPartySocket::SetReuseAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 69 · prototype

```
bool FPlayFabPartySocket::SetReuseAddr(bool bAllowReuse=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541518)

<a id="sym-541577"></a>

## FPlayFabPartySocket::SetLinger

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 70 · prototype

```
bool FPlayFabPartySocket::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

[Разбор связанной реализации](symbols-0542.md#sym-541519)

<a id="sym-541578"></a>

## FPlayFabPartySocket::SetRecvErr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 71 · prototype

```
bool FPlayFabPartySocket::SetRecvErr(bool bUseErrorQueue=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541520)

<a id="sym-541579"></a>

## FPlayFabPartySocket::SetSendBufferSize

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 72 · prototype

```
bool FPlayFabPartySocket::SetSendBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0542.md#sym-541521)

<a id="sym-541580"></a>

## FPlayFabPartySocket::SetReceiveBufferSize

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 73 · prototype

```
bool FPlayFabPartySocket::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0542.md#sym-541522)

<a id="sym-541581"></a>

## FPlayFabPartySocket::GetPortNo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 74 · prototype

```
int32 FPlayFabPartySocket::GetPortNo()
```

[Разбор связанной реализации](symbols-0542.md#sym-541523)

<a id="sym-541582"></a>

## FPlayFabPartySocket::TickDispatch

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 77 · prototype

```
void FPlayFabPartySocket::TickDispatch(float DeltaTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541524)

<a id="sym-541583"></a>

## FPlayFabPartySocket::GetContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 80 · prototype

```
uint64 FPlayFabPartySocket::GetContext() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541525)

Комментарий исходника

```
Get the socket context used for mapping PlayFab async events to this socket
```

<a id="sym-541584"></a>

## FPlayFabPartySocket::IsServer

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 83 · prototype

```
bool FPlayFabPartySocket::IsServer() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541526)

Комментарий исходника

```
True if we were started in listen mode, or false if we a client
```

<a id="sym-541585"></a>

## FPlayFabPartySocket::IsNetworkConnected

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 86 · prototype

```
bool FPlayFabPartySocket::IsNetworkConnected() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541527)

Комментарий исходника

```
True if we are currently fully connected to a network, false otherwise
```

<a id="sym-541586"></a>

## FPlayFabPartySocket::HasAuthenticated

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 88 · prototype

```
bool FPlayFabPartySocket::HasAuthenticated() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541528)

Комментарий исходника

```
True if we have authenticated with the network, false otherwise
```

<a id="sym-541587"></a>

## FPlayFabPartySocket::IsEndpointConnected

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 90 · prototype

```
bool FPlayFabPartySocket::IsEndpointConnected() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541529)

Комментарий исходника

```
True if we have successfully created our endpoint, false otherwise
```

<a id="sym-541588"></a>

## FPlayFabPartySocket::AuthenticateWithNetwork

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 93 · prototype

```
bool FPlayFabPartySocket::AuthenticateWithNetwork(const FString & NetworkInvitation)
```

[Разбор связанной реализации](symbols-0542.md#sym-541530)

Комментарий исходника

```
Authenticate our local user with the network with the provided invitation id
```

<a id="sym-541589"></a>

## FPlayFabPartySocket::CreateLocalEndPoint

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 95 · prototype

```
bool FPlayFabPartySocket::CreateLocalEndPoint()
```

[Разбор связанной реализации](symbols-0542.md#sym-541531)

Комментарий исходника

```
Create our local endpoint so we can send and receive messages
```

<a id="sym-541590"></a>

## FPlayFabPartySocket::CreateInvitation

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 97 · prototype

```
bool FPlayFabPartySocket::CreateInvitation()
```

[Разбор связанной реализации](symbols-0542.md#sym-541532)

Комментарий исходника

```
Attempt to create a new invitation for all members of our session
```

<a id="sym-541591"></a>

## FPlayFabPartySocket::HandleConnectToNetworkComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 100 · prototype

```
void FPlayFabPartySocket::HandleConnectToNetworkComplete()
```

[Разбор связанной реализации](symbols-0542.md#sym-541533)

Комментарий исходника

```
Handle updating state now that we've connected to the network
```

<a id="sym-541592"></a>

## FPlayFabPartySocket::HandleLocalUserAuthenticationComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 102 · prototype

```
void FPlayFabPartySocket::HandleLocalUserAuthenticationComplete()
```

[Разбор связанной реализации](symbols-0542.md#sym-541534)

Комментарий исходника

```
Handle updating state now that we've connected to the network
```

<a id="sym-541593"></a>

## FPlayFabPartySocket::HandleCreateLocalEndpointComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 104 · prototype

```
void FPlayFabPartySocket::HandleCreateLocalEndpointComplete()
```

[Разбор связанной реализации](symbols-0542.md#sym-541535)

Комментарий исходника

```
Handle updating state now that we've created our local endpoint
```

<a id="sym-541594"></a>

## FPlayFabPartySocket::HandleEndpointMessageReceived

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 106 · prototype

```
void FPlayFabPartySocket::HandleEndpointMessageReceived(FPlayFabPartyPendingPacket && Message)
```

[Разбор связанной реализации](symbols-0542.md#sym-541536)

Комментарий исходника

```
Handle queuing a packet to be read
```

<a id="sym-541595"></a>

## FPlayFabPartySocket::HandleCreateInvitationCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 108 · prototype

```
void FPlayFabPartySocket::HandleCreateInvitationCompleted(Party::PartyInvitation * Invitation,const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0542.md#sym-541537)

Комментарий исходника

```
Handle writing our new invitation to the session
```

<a id="sym-541596"></a>

## FPlayFabPartySocket::HandleGetEntityIdsFromXboxLiveUserIdsCompleted

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 110 · prototype

```
void FPlayFabPartySocket::HandleGetEntityIdsFromXboxLiveUserIdsCompleted(const bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0542.md#sym-541538)

Комментарий исходника

```
Handle checking if we have entity ids for all of our players and creating our invitation if so
```

<a id="sym-541597"></a>

## FPlayFabPartySocket::HandleAuthorizationFailure

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 113 · prototype

```
void FPlayFabPartySocket::HandleAuthorizationFailure()
```

[Разбор связанной реализации](symbols-0542.md#sym-541546)

Комментарий исходника

```
handle auth failure. If we have already retried once, close the socket.
```

<a id="sym-541598"></a>

## FPlayFabPartySocket::GetLocalUser

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 116 · prototype

```
Party::PartyLocalUser * FPlayFabPartySocket::GetLocalUser()
```

[Разбор связанной реализации](symbols-0542.md#sym-541539)

<a id="sym-541599"></a>

## FPlayFabPartySocket::SetNetworkAddress

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 118 · prototype

```
bool FPlayFabPartySocket::SetNetworkAddress(const FInternetAddr & Addr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541540)

<a id="sym-541600"></a>

## FPlayFabPartySocket::Connect_Internal

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 120 · prototype

```
bool FPlayFabPartySocket::Connect_Internal()
```

[Разбор связанной реализации](symbols-0542.md#sym-541541)

<a id="sym-541601"></a>

## FPlayFabPartySocket::HandleCreateSessionComplete

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 122 · prototype

```
void FPlayFabPartySocket::HandleCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0542.md#sym-541542)

<a id="sym-541602"></a>

## FPlayFabPartySocket::HandleSessionCustomDataChanged

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 123 · prototype

```
void FPlayFabPartySocket::HandleSessionCustomDataChanged(FName SessionName,const FOnlineSessionSettings & SessionSettings)
```

[Разбор связанной реализации](symbols-0542.md#sym-541543)

<a id="sym-541603"></a>

## FPlayFabPartySocket::HandleSessionParticipantJoined

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 124 · prototype

```
void FPlayFabPartySocket::HandleSessionParticipantJoined(FName SessionName,const FUniqueNetId & UniqueId)
```

[Разбор связанной реализации](symbols-0542.md#sym-541544)

<a id="sym-541604"></a>

## FPlayFabPartySocket::HandleSessionParticipantLeft

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 125 · prototype

```
void FPlayFabPartySocket::HandleSessionParticipantLeft(FName SessionName,const FUniqueNetId & UniqueId,EOnSessionParticipantLeftReason LeaveReason)
```

[Разбор связанной реализации](symbols-0542.md#sym-541545)

<a id="sym-541605"></a>

## FPlayFabPartySocket::CloseImpl

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocket.h, строка 127 · prototype

```
bool FPlayFabPartySocket::CloseImpl()
```

[Разбор связанной реализации](symbols-0542.md#sym-541492)

<a id="sym-541606"></a>

## FPlayFabPartySocketSubsystem::FPlayFabPartySocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 10 · function

```
FPlayFabPartySocketSubsystem::FPlayFabPartySocketSubsystem()
```

AST · строки 10–13

```
11 Инициализирует — : SocketContextGenerator(0)
12 Пустое тело функции.
```

<a id="sym-541607"></a>

## FPlayFabPartySocketSubsystem::~FPlayFabPartySocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 15 · function

```
FPlayFabPartySocketSubsystem::~FPlayFabPartySocketSubsystem()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-541608"></a>

## FPlayFabPartySocketSubsystem::Init

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 19 · function

```
bool FPlayFabPartySocketSubsystem::Init(FString & Error)
```

AST · строки 19–47

```
21 Если (PlayFabPartyManager.IsValid())
23   Возвращает true
26 Объявляет — TOptional<FString> AppId = FPlayFabPartyManager::GetAppId();
27 Если (!AppId.IsSet())
29   Записывает в Error значение TEXT("PlayFab AppId either unset or invalid, cannot initialize PlayFabParty SocketSubsystem")
30   Возвращает false
33 Записывает в PlayFabPartyManager значение FPlayFabPartyManager::CreateManager(*this, AppId.GetValue(), Error)
34 Если (!PlayFabPartyManager.IsValid())
37   Возвращает false
41 Вызывает FCoreDelegates::OnPreExit.AddLambda( [this]() { PlayFabPartyManager.Reset(); })
46 Возвращает true
```

<a id="sym-541609"></a>

## FPlayFabPartySocketSubsystem::Init::__anon9104fe0f0102

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 42 · function

```
FPlayFabPartySocketSubsystem::Init::__anon9104fe0f0102()
```

Лямбда AST · строки 42–44

```
41 Захват лямбды — [this]
43 Вызывает PlayFabPartyManager.Reset()
```

<a id="sym-541610"></a>

## FPlayFabPartySocketSubsystem::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 49 · function

```
void FPlayFabPartySocketSubsystem::Shutdown()
```

Передаёт управление PlayFabPartyManager.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает PlayFabPartyManager.Reset()
```

<a id="sym-541611"></a>

## FPlayFabPartySocketSubsystem::CreateSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 54 · function

```
FSocket * FPlayFabPartySocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 54–57

```
56 Возвращает nullptr
```

<a id="sym-541612"></a>

## FPlayFabPartySocketSubsystem::DestroySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 59 · function

```
void FPlayFabPartySocketSubsystem::DestroySocket(FSocket * Socket)
```

AST · строки 59–62

```
61 Операция — delete Socket
```

<a id="sym-541613"></a>

## FPlayFabPartySocketSubsystem::GetAddressInfo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 64 · function

```
FAddressInfoResult FPlayFabPartySocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName,EAddressInfoFlags QueryFlags,const FName ProtocolTypeName,ESocketType SocketType)
```

Возвращает результат FAddressInfoResult с аргументами nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FAddressInfoResult(nullptr, nullptr)
```

<a id="sym-541614"></a>

## FPlayFabPartySocketSubsystem::GetAddressFromString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 69 · function

```
TSharedPtr<FInternetAddr> FPlayFabPartySocketSubsystem::GetAddressFromString(const FString & InAddress)
```

AST · строки 69–78

```
71 Объявляет — TSharedPtr<FPlayFabPartyInternetAddr> InternetAddr = MakeShared<FPlayFabPartyInternetAddr>(InAddress);
72 Если (!InternetAddr->IsValid())
74   Возвращает nullptr
77 Возвращает InternetAddr
```

<a id="sym-541615"></a>

## FPlayFabPartySocketSubsystem::RequiresChatDataBeSeparate

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 80 · function

```
bool FPlayFabPartySocketSubsystem::RequiresChatDataBeSeparate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-541616"></a>

## FPlayFabPartySocketSubsystem::RequiresEncryptedPackets

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 85 · function

```
bool FPlayFabPartySocketSubsystem::RequiresEncryptedPackets()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-541617"></a>

## FPlayFabPartySocketSubsystem::GetHostName

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 90 · function

```
bool FPlayFabPartySocketSubsystem::GetHostName(FString & HostName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-541618"></a>

## FPlayFabPartySocketSubsystem::CreateInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 95 · function

```
TSharedRef<FInternetAddr> FPlayFabPartySocketSubsystem::CreateInternetAddr()
```

AST · строки 95–98

```
97 Возвращает MakeShared<FPlayFabPartyInternetAddr>()
```

<a id="sym-541619"></a>

## FPlayFabPartySocketSubsystem::HasNetworkDevice

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 100 · function

```
bool FPlayFabPartySocketSubsystem::HasNetworkDevice()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-541620"></a>

## FPlayFabPartySocketSubsystem::GetSocketAPIName

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 105 · function

```
const TCHAR * FPlayFabPartySocketSubsystem::GetSocketAPIName() const
```

AST · строки 105–108

```
107 Возвращает PLAYFABPARTY_SOCKETSUBSYSTEM
```

<a id="sym-541621"></a>

## FPlayFabPartySocketSubsystem::GetLastErrorCode

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 110 · function

```
ESocketErrors FPlayFabPartySocketSubsystem::GetLastErrorCode()
```

AST · строки 110–113

```
112 Возвращает LastSocketError
```

<a id="sym-541622"></a>

## FPlayFabPartySocketSubsystem::TranslateErrorCode

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 115 · function

```
ESocketErrors FPlayFabPartySocketSubsystem::TranslateErrorCode(int32 Code)
```

AST · строки 115–118

```
117 Возвращает static_cast<ESocketErrors>(Code)
```

<a id="sym-541623"></a>

## FPlayFabPartySocketSubsystem::IsSocketWaitSupported

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 120 · function

```
bool FPlayFabPartySocketSubsystem::IsSocketWaitSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–123

```
122 Возвращает false
```

<a id="sym-541624"></a>

## FPlayFabPartySocketSubsystem::IsPlayFabPartyInitialized

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 125 · function

```
bool FPlayFabPartySocketSubsystem::IsPlayFabPartyInitialized() const
```

AST · строки 125–128

```
127 Возвращает PlayFabPartyManager.IsValid() && PlayFabPartyManager->IsInitialized()
```

<a id="sym-541625"></a>

## FPlayFabPartySocketSubsystem::IsPlayFabPartyReady

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 130 · function

```
bool FPlayFabPartySocketSubsystem::IsPlayFabPartyReady() const
```

AST · строки 130–133

```
132 Возвращает IsPlayFabPartyInitialized() && PlayFabPartyManager->IsReady()
```

<a id="sym-541626"></a>

## FPlayFabPartySocketSubsystem::CreatePlayFabSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 135 · function

```
TSharedPtr<FSocket> FPlayFabPartySocketSubsystem::CreatePlayFabSocket(IOnlineSubsystem & OnlineSubsystem,const FName SessionName,bool bReuseSocket)
```

AST · строки 135–150

```
137 Если ( bReuseSocket )
139   Если (PlayFabPartyManager->GetPlayFabSocketListenServer())
141     Возвращает PlayFabPartyManager->GetPlayFabSocketListenServer()
144   Объявляет — TSharedPtr<FSocket> Socket(new FPlayFabPartySocket(*this, OnlineSubsystem, SessionName));
145   Вызывает PlayFabPartyManager->SetPlayFabSocketListenServer(Socket)
146   Возвращает Socket
149 Возвращает TSharedPtr<FSocket>(new FPlayFabPartySocket(*this, OnlineSubsystem, SessionName))
```

<a id="sym-541627"></a>

## FPlayFabPartySocketSubsystem::GenerateSocketContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 152 · function

```
uint64 FPlayFabPartySocketSubsystem::GenerateSocketContext(FPlayFabPartySocket * Socket)
```

AST · строки 152–157

```
154 Объявляет — uint64 Context = ++SocketContextGenerator;
155 Вызывает ContextToSocketMap.Add(Context, Socket)
156 Возвращает Context
```

<a id="sym-541628"></a>

## FPlayFabPartySocketSubsystem::GetSocketFromContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 159 · function

```
FPlayFabPartySocket * FPlayFabPartySocketSubsystem::GetSocketFromContext(const uint64 Context)
```

AST · строки 159–167

```
161 Если (FPlayFabPartySocket** SocketPtr = ContextToSocketMap.Find(Context))
163   Возвращает *SocketPtr
166 Возвращает nullptr
```

<a id="sym-541629"></a>

## FPlayFabPartySocketSubsystem::ReleaseSocketContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 169 · function

```
void FPlayFabPartySocketSubsystem::ReleaseSocketContext(const uint64 Context)
```

Передаёт управление ContextToSocketMap.Remove с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает ContextToSocketMap.Remove(Context)
```

<a id="sym-541630"></a>

## FPlayFabPartySocketSubsystem::GetPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 174 · function

```
TSharedPtr<FPlayFabPartyManager,ESPMode::ThreadSafe> FPlayFabPartySocketSubsystem::GetPlayFabPartyManager() const
```

AST · строки 174–182

```
176 Если (!IsPlayFabPartyReady())
178   Возвращает nullptr
181 Возвращает PlayFabPartyManager
```

<a id="sym-541631"></a>

## FPlayFabPartySocketSubsystem::SetLastSocketError

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.cpp, строка 184 · function

```
void FPlayFabPartySocketSubsystem::SetLastSocketError(const ESocketErrors NewSocketError)
```

Выполняет присваивание LastSocketError из NewSocketError. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–187

```
186 Записывает в LastSocketError значение NewSocketError
```

<a id="sym-541632"></a>

## FPlayFabPartySocketSubsystem::FPlayFabPartySocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 20 · prototype

```
FPlayFabPartySocketSubsystem::FPlayFabPartySocketSubsystem()
```

[Разбор связанной реализации](symbols-0542.md#sym-541606)

<a id="sym-541633"></a>

## FPlayFabPartySocketSubsystem::~FPlayFabPartySocketSubsystem

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 21 · prototype

```
FPlayFabPartySocketSubsystem::~FPlayFabPartySocketSubsystem()
```

[Разбор связанной реализации](symbols-0542.md#sym-541607)

<a id="sym-541634"></a>

## FPlayFabPartySocketSubsystem::Init

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 24 · prototype

```
bool FPlayFabPartySocketSubsystem::Init(FString & Error)
```

[Разбор связанной реализации](symbols-0542.md#sym-541608)

Комментарий исходника

```
~ Begin ISocketSubsystem Interface
```

<a id="sym-541635"></a>

## FPlayFabPartySocketSubsystem::Shutdown

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 25 · prototype

```
void FPlayFabPartySocketSubsystem::Shutdown()
```

[Разбор связанной реализации](symbols-0542.md#sym-541610)

<a id="sym-541636"></a>

## FPlayFabPartySocketSubsystem::CreateSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 26 · prototype

```
FSocket * FPlayFabPartySocketSubsystem::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541611)

<a id="sym-541637"></a>

## FPlayFabPartySocketSubsystem::DestroySocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 27 · prototype

```
void FPlayFabPartySocketSubsystem::DestroySocket(FSocket * Socket)
```

[Разбор связанной реализации](symbols-0542.md#sym-541612)

<a id="sym-541638"></a>

## FPlayFabPartySocketSubsystem::GetAddressInfo

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 28 · prototype

```
FAddressInfoResult FPlayFabPartySocketSubsystem::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-0542.md#sym-541613)

<a id="sym-541639"></a>

## FPlayFabPartySocketSubsystem::GetAddressFromString

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 29 · prototype

```
TSharedPtr<FInternetAddr> FPlayFabPartySocketSubsystem::GetAddressFromString(const FString & InAddress)
```

[Разбор связанной реализации](symbols-0542.md#sym-541614)

<a id="sym-541640"></a>

## FPlayFabPartySocketSubsystem::RequiresChatDataBeSeparate

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 30 · prototype

```
bool FPlayFabPartySocketSubsystem::RequiresChatDataBeSeparate()
```

[Разбор связанной реализации](symbols-0542.md#sym-541615)

<a id="sym-541641"></a>

## FPlayFabPartySocketSubsystem::RequiresEncryptedPackets

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 31 · prototype

```
bool FPlayFabPartySocketSubsystem::RequiresEncryptedPackets()
```

[Разбор связанной реализации](symbols-0542.md#sym-541616)

<a id="sym-541642"></a>

## FPlayFabPartySocketSubsystem::GetHostName

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 32 · prototype

```
bool FPlayFabPartySocketSubsystem::GetHostName(FString & HostName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541617)

<a id="sym-541643"></a>

## FPlayFabPartySocketSubsystem::CreateInternetAddr

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 33 · prototype

```
TSharedRef<FInternetAddr> FPlayFabPartySocketSubsystem::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-0542.md#sym-541618)

<a id="sym-541644"></a>

## FPlayFabPartySocketSubsystem::HasNetworkDevice

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 34 · prototype

```
bool FPlayFabPartySocketSubsystem::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-0542.md#sym-541619)

<a id="sym-541645"></a>

## FPlayFabPartySocketSubsystem::GetSocketAPIName

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 35 · prototype

```
const TCHAR * FPlayFabPartySocketSubsystem::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541620)

<a id="sym-541646"></a>

## FPlayFabPartySocketSubsystem::GetLastErrorCode

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 36 · prototype

```
ESocketErrors FPlayFabPartySocketSubsystem::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-0542.md#sym-541621)

<a id="sym-541647"></a>

## FPlayFabPartySocketSubsystem::TranslateErrorCode

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 37 · prototype

```
ESocketErrors FPlayFabPartySocketSubsystem::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-0542.md#sym-541622)

<a id="sym-541648"></a>

## FPlayFabPartySocketSubsystem::IsSocketWaitSupported

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 38 · prototype

```
bool FPlayFabPartySocketSubsystem::IsSocketWaitSupported() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541623)

<a id="sym-541649"></a>

## FPlayFabPartySocketSubsystem::IsPlayFabPartyInitialized

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 42 · prototype

```
bool FPlayFabPartySocketSubsystem::IsPlayFabPartyInitialized() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541624)

Комментарий исходника

```
Is the PlayFabParty initialized
```

<a id="sym-541650"></a>

## FPlayFabPartySocketSubsystem::IsPlayFabPartyReady

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 44 · prototype

```
bool FPlayFabPartySocketSubsystem::IsPlayFabPartyReady() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541625)

Комментарий исходника

```
Is the PlayFabParty ready for use
```

<a id="sym-541651"></a>

## FPlayFabPartySocketSubsystem::CreatePlayFabSocket

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 47 · prototype

```
TSharedPtr<FSocket> FPlayFabPartySocketSubsystem::CreatePlayFabSocket(IOnlineSubsystem & OnlineSubsystem,const FName SessionName,bool bReuseSocket)
```

[Разбор связанной реализации](symbols-0542.md#sym-541626)

Комментарий исходника

```
Create a PlayFabParty socket
```

<a id="sym-541652"></a>

## FPlayFabPartySocketSubsystem::GenerateSocketContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 50 · prototype

```
uint64 FPlayFabPartySocketSubsystem::GenerateSocketContext(FPlayFabPartySocket * Socket)
```

[Разбор связанной реализации](symbols-0542.md#sym-541627)

Комментарий исходника

```
Generate a new socket context and map it to the provided socket
```

<a id="sym-541653"></a>

## FPlayFabPartySocketSubsystem::GetSocketFromContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 52 · prototype

```
FPlayFabPartySocket * FPlayFabPartySocketSubsystem::GetSocketFromContext(const uint64 Context)
```

[Разбор связанной реализации](symbols-0542.md#sym-541628)

Комментарий исходника

```
Get the socket that maps to a provided context
```

<a id="sym-541654"></a>

## FPlayFabPartySocketSubsystem::ReleaseSocketContext

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 54 · prototype

```
void FPlayFabPartySocketSubsystem::ReleaseSocketContext(const uint64 Context)
```

[Разбор связанной реализации](symbols-0542.md#sym-541629)

Комментарий исходника

```
Release the mapping of the provided context to the socket it was mapped to
```

<a id="sym-541655"></a>

## FPlayFabPartySocketSubsystem::GetPlayFabPartyManager

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 58 · prototype

```
TSharedPtr<FPlayFabPartyManager,ESPMode::ThreadSafe> FPlayFabPartySocketSubsystem::GetPlayFabPartyManager() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541630)

Комментарий исходника

```
Get the PlayFabParty manager (only available if it is ready)
```

<a id="sym-541656"></a>

## FPlayFabPartySocketSubsystem::SetLastSocketError

Plugins/Online/Microsoft/PlayFabParty/Source/Private/PlayFabPartySocketSubsystem.h, строка 63 · prototype

```
void FPlayFabPartySocketSubsystem::SetLastSocketError(const ESocketErrors NewSocketError)
```

[Разбор связанной реализации](symbols-0542.md#sym-541631)

Комментарий исходника

```
Set the last socket error that occurred
```

<a id="sym-541657"></a>

## HaveEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Public/PlayFabInterface.h, строка 8 · prototype

```
bool HaveEntityIdForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541272)

Комментарий исходника

```
Do we have a cached Entity ID for the provided Xuid?
```

<a id="sym-541658"></a>

## GetEntityIdForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Public/PlayFabInterface.h, строка 10 · prototype

```
const char * GetEntityIdForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541273)

Комментарий исходника

```
Get the cached Entity ID for the provided Xuid. Asserts if we do not have a value cached!
```

<a id="sym-541659"></a>

## GetEntityTokenForXuid

Plugins/Online/Microsoft/PlayFabParty/Source/Public/PlayFabInterface.h, строка 12 · prototype

```
const char * GetEntityTokenForXuid(const uint64 Xuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541274)

Комментарий исходника

```
Get the cached Entity Token for the provided Xuid if any.
```

<a id="sym-541660"></a>

## FLanBeacon::FLanBeacon

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 11 · function

```
FLanBeacon::FLanBeacon(void)
```

AST · строки 11–15

```
12 Инициализирует — : ListenSocket(NULL), SockAddr(ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->CreateInternetAddr())
14 Пустое тело функции.
```

<a id="sym-541661"></a>

## FLanBeacon::~FLanBeacon

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 18 · function

```
FLanBeacon::~FLanBeacon(void)
```

AST · строки 18–22

```
20 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
21 Вызывает SocketSubsystem->DestroySocket(ListenSocket)
```

<a id="sym-541662"></a>

## FLanBeacon::IsListenSocketValid

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 25 · function

```
bool FLanBeacon::IsListenSocketValid() const
```

AST · строки 25–28

```
27 Возвращает (ListenSocket ? true : false)
```

<a id="sym-541663"></a>

## FLanBeacon::Init

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 37 · function

```
bool FLanBeacon::Init(int32 Port)
```

AST · строки 37–77

```
39 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
40 Объявляет — bool bSuccess = false;
42 Записывает в ListenAddr значение SocketSubsystem->GetLocalBindAddr(*GWarn)
43 Вызывает ListenAddr->SetPort(Port)
45 Записывает в BroadcastAddr значение SocketSubsystem->CreateInternetAddr(ListenAddr->GetProtocolType())
46 Вызывает BroadcastAddr->SetBroadcastAddress()
47 Вызывает BroadcastAddr->SetPort(Port)
49 Записывает в SockAddr значение SocketSubsystem->CreateInternetAddr()
52 Записывает в ListenSocket значение SocketSubsystem->CreateSocket(NAME_DGram, TEXT("LAN beacon"), ListenAddr->GetProtocolType())
53 Если (ListenSocket != NULL)
55   Вызывает ListenSocket->SetReuseAddr()
56   Вызывает ListenSocket->SetNonBlocking()
57   Вызывает ListenSocket->SetRecvErr()
59   Если (ListenSocket->Bind(*ListenAddr))
64     Записывает в bSuccess значение ListenSocket->SetBroadcast()
66   Иначе
68     Вызывает UE_LOGF(LogTemp, Error, "Failed to bind listen socket to addr (%ls) for LAN beacon", *ListenAddr->ToString(true))
72 Иначе
74   Вызывает UE_LOGF(LogTemp, Error, "Failed to create listen socket for LAN beacon")
76 Возвращает bSuccess && ListenSocket
```

<a id="sym-541664"></a>

## FLanBeacon::ReceivePacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 88 · function

```
int32 FLanBeacon::ReceivePacket(uint8 * PacketData,int32 BufferSize)
```

AST · строки 88–104

```
90 Вызывает check(PacketData && BufferSize)
92 Объявляет — int32 BytesRead = 0;
93 Если (ListenSocket != NULL)
96   Вызывает ListenSocket->RecvFrom(PacketData, BufferSize, BytesRead, *SockAddr)
97   Если (BytesRead > 0)
99     Вызывает UE_LOGF(LogTemp, Verbose, "Received %d bytes from %ls", BytesRead, *SockAddr->ToString(true))
103 Возвращает BytesRead
```

<a id="sym-541665"></a>

## FLanBeacon::BroadcastPacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 112 · function

```
bool FLanBeacon::BroadcastPacket(uint8 * Packet,int32 Length)
```

AST · строки 112–117

```
114 Объявляет — int32 BytesSent = 0;
115 Вызывает UE_LOGF(LogTemp, Verbose, "Sending %d bytes to %ls", Length, *BroadcastAddr->ToString(true))
116 Возвращает ListenSocket->SendTo(Packet, Length, BytesSent, *BroadcastAddr) && (BytesSent == Length)
```

<a id="sym-541666"></a>

## FLANSession::Host

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 122 · function

```
bool FLANSession::Host(FOnValidQueryPacketDelegate & QueryDelegate)
```

AST · строки 122–148

```
124 Объявляет — bool bSuccess = false;
125 Если (LanBeacon != NULL)
127   Вызывает StopLANSession()
130 Записывает в LanBeaconGuid значение FGuid::NewGuid()
133 Записывает в LanBeacon значение new FLanBeacon()
134 Если (LanBeacon->Init(LanAnnouncePort))
136   Вызывает OnValidQueryPacketDelegates.Add(QueryDelegate)
138   Записывает в LanBeaconState значение ELanBeaconState::Hosting
139   Записывает в bSuccess значение true
140   Вызывает UE_LOGF(LogTemp, Verbose, "Listening for LAN beacon requests on %d", LanAnnouncePort)
142 Иначе
144   Вызывает UE_LOGF(LogTemp, Warning, "Failed to init to LAN beacon %ls", ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError())
147 Возвращает bSuccess
```

<a id="sym-541667"></a>

## FLANSession::Search

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 156 · function

```
bool FLANSession::Search(FNboSerializeToBuffer & Packet,FOnValidResponsePacketDelegate & ResponseDelegate,FOnSearchingTimeoutDelegate & TimeoutDelegate)
```

AST · строки 156–202

```
158 Объявляет — bool bSuccess = true;
159 Если (LanBeacon != NULL)
161   Вызывает StopLANSession()
164 Записывает в LanBeaconGuid значение FGuid::NewGuid()
167 Записывает в LanBeacon значение new FLanBeacon()
168 Если (LanBeacon->Init(LanAnnouncePort) == false)
170   Вызывает UE_LOGF(LogTemp, Warning, "Failed to create socket for lan announce port %ls", ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError())
171   Записывает в bSuccess значение false
175 Если (LanBeacon && bSuccess)
178   Если (LanBeacon->BroadcastPacket(Packet, Packet.GetByteCount()))
180     Вызывает UE_LOGF(LogTemp, Verbose, "Sent query packet...")
182     Записывает в LanBeaconState значение ELanBeaconState::Searching
184     Записывает в LanQueryTimeLeft значение LanQueryTimeout
186     Вызывает RetryData.Reset()
187     Вызывает RetryData.Append(Packet.GetBuffer().GetData(), Packet.GetByteCount())
189     Записывает в LanQueryRetryTimeLeft значение LanQueryRetryTime
191     Вызывает OnValidResponsePacketDelegates.Add(ResponseDelegate)
192     Вызывает OnSearchTimeoutDelegates.Add(TimeoutDelegate)
194   Иначе
196     Вызывает UE_LOGF(LogTemp, Warning, "Failed to send discovery broadcast %ls", ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError())
197     Записывает в bSuccess значение false
201 Возвращает bSuccess
```

<a id="sym-541668"></a>

## FLANSession::StopLANSession

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 205 · function

```
void FLANSession::StopLANSession()
```

AST · строки 205–223

```
208 Записывает в LanBeaconState значение ELanBeaconState::NotUsingLanBeacon
211 Если (LanBeacon)
213   Операция — delete LanBeacon
214   Записывает в LanBeacon значение NULL
218 Вызывает OnValidQueryPacketDelegates.Clear()
219 Вызывает OnValidResponsePacketDelegates.Clear()
220 Вызывает OnSearchTimeoutDelegates.Clear()
222 Вызывает RetryData.Empty()
```

<a id="sym-541669"></a>

## FLANSession::Tick

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 225 · function

```
void FLANSession::Tick(float DeltaTime)
```

AST · строки 225–294

```
227 Если (LanBeaconState == ELanBeaconState::NotUsingLanBeacon)
229   Завершает вызов без значения
232 Объявляет — uint8 PacketData[LAN_BEACON_MAX_PACKET_SIZE];
233 Объявляет — bool bShouldRead = true;
235 Цикл с условием — while (bShouldRead)
237   Объявляет — int32 NumRead = LanBeacon->ReceivePacket(PacketData, LAN_BEACON_MAX_PACKET_SIZE);
238   Если (NumRead > 0)
241     Если (LanBeaconState == ELanBeaconState::Hosting)
243       Объявляет — uint64 ClientNonce;
245       Если (IsValidLanQueryPacket(PacketData, NumRead, ClientNonce))
248         Вызывает OnValidQueryPacketDelegates.Broadcast(&PacketData[LAN_BEACON_PACKET_HEADER_SIZE], NumRead - LAN_BEACON_PACKET_HEADER_SIZE, ClientNonce)
251     Иначе
251       Если (LanBeaconState == ELanBeaconState::Searching)
253         Объявляет — FGuid ResponseGuid;
256         Если (IsValidLanResponsePacket(PacketData, NumRead, ResponseGuid))
259           Вызывает OnValidResponsePacketDelegates.Broadcast(&PacketData[LAN_BEACON_PACKET_HEADER_SIZE], NumRead - LAN_BEACON_PACKET_HEADER_SIZE)
263   Иначе
265     Если (LanBeaconState == ELanBeaconState::Searching)
267       Обновляет LanQueryRetryTimeLeft операцией -= с DeltaTime
269       Если (LanBeacon && (LanQueryRetryTimeLeft <= 0.f) && (LanQueryTimeLeft > LanQueryRetryTime))
271         Если (LanBeacon->BroadcastPacket(RetryData.GetData(), RetryData.Num()))
273           Вызывает UE_LOGF(LogTemp, Verbose, "Sent retry query packet...")
275         Иначе
277           Вызывает UE_LOGF(LogTemp, Warning, "Failed to send retry discovery broadcast %ls", ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetSocketError())
280         Записывает в LanQueryRetryTimeLeft значение LanQueryRetryTime
284       Обновляет LanQueryTimeLeft операцией -= с DeltaTime
286       Если (LanQueryTimeLeft <= 0.f)
288         Вызывает OnSearchTimeoutDelegates.Broadcast()
291     Записывает в bShouldRead значение false
```

<a id="sym-541670"></a>

## FLANSession::CreateHostResponsePacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 296 · function

```
void FLANSession::CreateHostResponsePacket(FNboSerializeToBuffer & Packet,uint64 ClientNonce)
```

AST · строки 296–310

```
299 Операция — Packet << LAN_BEACON_PACKET_VERSION // Platform information << (uint8)FPlatformProperties::IsLittleEndian() // Game id to prevent cross game lan packets << LanGameUniqueId // Add the packet type << LAN_SERVER_RESPONSE1 << LAN_SERVER_RESPONSE2 // Append the client nonce as a uint64 << ClientNonce // Append the beacon guid << LanBeaconGuid
```

<a id="sym-541671"></a>

## FLANSession::CreateClientQueryPacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 312 · function

```
void FLANSession::CreateClientQueryPacket(FNboSerializeToBuffer & Packet,uint64 ClientNonce)
```

AST · строки 312–326

```
315 Операция — Packet << LAN_BEACON_PACKET_VERSION // Platform information << (uint8)FPlatformProperties::IsLittleEndian() // Game id to prevent cross game lan packets << LanGameUniqueId // Identify the packet type << LAN_SERVER_QUERY1 << LAN_SERVER_QUERY2 // Append the nonce as a uint64 << ClientNonce // Append the beacon guid << LanBeaconGuid
```

<a id="sym-541672"></a>

## FLANSession::BroadcastPacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 334 · function

```
bool FLANSession::BroadcastPacket(uint8 * Packet,int32 Length)
```

AST · строки 334–347

```
336 Объявляет — bool bSuccess = false;
337 Если (LanBeacon)
339   Записывает в bSuccess значение LanBeacon->BroadcastPacket(Packet, Length)
340   Если (!bSuccess)
342     Вызывает UE_LOGF(LogTemp, Warning, "Failed to send broadcast packet %d", (int32)ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLastErrorCode())
346 Возвращает bSuccess
```

<a id="sym-541673"></a>

## FLANSession::IsValidLanQueryPacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 358 · function

```
bool FLANSession::IsValidLanQueryPacket(const uint8 * Packet,uint32 Length,uint64 & ClientNonce)
```

AST · строки 358–398

```
360 Записывает в ClientNonce значение 0
361 Объявляет — bool bIsValid = false;
363 Если (Length == LAN_BEACON_PACKET_HEADER_SIZE)
365   Объявляет — FNboSerializeFromBuffer PacketReader(Packet,Length);
366   Объявляет — uint8 Version = 0;
367   Операция — PacketReader >> Version
369   Если (Version == LAN_BEACON_PACKET_VERSION)
371     Объявляет — uint8 Platform = 255;
372     Операция — PacketReader >> Platform
374     Если (Platform & LanPacketPlatformMask)
376       Объявляет — int32 GameId = -1;
377       Операция — PacketReader >> GameId
379       Если (GameId == LanGameUniqueId)
381         Объявляет — uint8 SQ1 = 0;
382         Операция — PacketReader >> SQ1
383         Объявляет — uint8 SQ2 = 0;
384         Операция — PacketReader >> SQ2
386         Записывает в bIsValid значение (SQ1 == LAN_SERVER_QUERY1 && SQ2 == LAN_SERVER_QUERY2)
388         Операция — PacketReader >> ClientNonce
391         Объявляет — FGuid BeaconGuid;
392         Операция — PacketReader >> BeaconGuid
397 Возвращает bIsValid
```

<a id="sym-541674"></a>

## FLANSession::IsValidLanResponsePacket

Plugins/Online/OnlineBase/Source/Private/Online/LANBeacon.cpp, строка 409 · function

```
bool FLANSession::IsValidLanResponsePacket(const uint8 * Packet,uint32 Length,FGuid & ResponseGuid)
```

AST · строки 409–459

```
411 Объявляет — bool bIsValid = false;
413 Если (Length > LAN_BEACON_PACKET_HEADER_SIZE)
415   Объявляет — FNboSerializeFromBuffer PacketReader(Packet,Length);
416   Объявляет — uint8 Version = 0;
417   Операция — PacketReader >> Version
419   Если (Version == LAN_BEACON_PACKET_VERSION)
421     Объявляет — uint8 Platform = 255;
422     Операция — PacketReader >> Platform
424     Если (Platform & LanPacketPlatformMask)
426       Объявляет — int32 GameId = -1;
427       Операция — PacketReader >> GameId
429       Если (GameId == LanGameUniqueId)
431         Объявляет — uint8 SQ1 = 0;
432         Операция — PacketReader >> SQ1
433         Объявляет — uint8 SQ2 = 0;
434         Операция — PacketReader >> SQ2
436         Если (SQ1 == LAN_SERVER_RESPONSE1 && SQ2 == LAN_SERVER_RESPONSE2)
438           Объявляет — uint64 Nonce = 0;
439           Операция — PacketReader >> Nonce
441           Если (Nonce == LanNonce)
443             Объявляет — FGuid BeaconGuid;
444             Операция — PacketReader >> BeaconGuid
446             Записывает в bIsValid значение !PacketReader.HasOverflow()
448             Если (bIsValid)
450               Записывает в ResponseGuid значение BeaconGuid
458 Возвращает bIsValid
```

<a id="sym-541675"></a>

## FOnlineBaseModule::SupportsDynamicReloading

Plugins/Online/OnlineBase/Source/Private/Online/OnlineBaseModule.cpp, строка 12 · function

```
bool FOnlineBaseModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-541676"></a>

## FOnlineBaseModule::SupportsAutomaticShutdown

Plugins/Online/OnlineBase/Source/Private/Online/OnlineBaseModule.cpp, строка 17 · function

```
bool FOnlineBaseModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-541677"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineBase/Source/Private/Online/OnlineBaseModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FOnlineBaseModule,OnlineBase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-541678"></a>

## GenerateNonce

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 16 · function

```
void GenerateNonce(uint8 * Nonce,uint32 Length)
```

AST · строки 16–24

```
20 Цикл — for (uint32 NonceIndex = 0; NonceIndex < Length; NonceIndex++)
22   Записывает в Nonce[NonceIndex] значение (uint8)(FMath::Rand() & 255)
```

<a id="sym-541679"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 69 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnValidQueryPacket,uint8 *,int32,uint64)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValidQueryPacket,uint8 *,int32,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-541680"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 72 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnValidResponsePacket,uint8 *,int32)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnValidResponsePacket,uint8 *,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541681"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 75 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnSearchingTimeout)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSearchingTimeout). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-541682"></a>

## ELanBeaconState::ToString

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 92 · function

```
const TCHAR * ELanBeaconState::ToString(ELanBeaconState::Type EnumVal)
```

AST · строки 92–111

```
94 Выбор ветви — switch (EnumVal)
97   Ветка NotUsingLanBeacon
99     Возвращает TEXT("NotUsingLanBeacon")
101   Ветка Hosting
103     Возвращает TEXT("Hosting")
105   Ветка Searching
107     Возвращает TEXT("Searching")
110 Возвращает TEXT("")
```

<a id="sym-541683"></a>

## FLanBeacon::FLanBeacon

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 131 · prototype

```
UE_API FLanBeacon::FLanBeacon()
```

Комментарий исходника

```
Sets the broadcast address for this object
```

<a id="sym-541684"></a>

## FLanBeacon::~FLanBeacon

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 134 · prototype

```
UE_API FLanBeacon::~FLanBeacon()
```

Комментарий исходника

```
Frees the broadcast socket
```

<a id="sym-541685"></a>

## FLanBeacon::IsListenSocketValid

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 137 · prototype

```
UE_API bool FLanBeacon::IsListenSocketValid() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541662)

Комментарий исходника

```
Return true if there is a valid ListenSocket
```

<a id="sym-541686"></a>

## FLanBeacon::Init

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 146 · prototype

```
UE_API bool FLanBeacon::Init(int32 Port)
```

[Разбор связанной реализации](symbols-0542.md#sym-541663)

Комментарий исходника

```
Initializes the socket

@param Port the port to listen on

@return true if both socket was created successfully, false otherwise
```

<a id="sym-541687"></a>

## FLanBeacon::ReceivePacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 157 · prototype

```
UE_API int32 FLanBeacon::ReceivePacket(uint8 * PacketData,int32 BufferSize)
```

[Разбор связанной реализации](symbols-0542.md#sym-541664)

Комментарий исходника

```
Called to poll the socket for pending data. Any data received is placed
in the specified packet buffer

@param PacketData the buffer to get the socket's packet data
@param BufferSize the size of the packet buffer

@return the number of bytes read (0 if none or an error)
```

<a id="sym-541688"></a>

## FLanBeacon::BroadcastPacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 165 · prototype

```
UE_API bool FLanBeacon::BroadcastPacket(uint8 * Packet,int32 Length)
```

[Разбор связанной реализации](symbols-0542.md#sym-541665)

Комментарий исходника

```
Uses the cached broadcast address to send packet to a subnet

@param Packet the packet to send
@param Length the size of the packet to send
```

<a id="sym-541689"></a>

## FLANSession::IsValidLanQueryPacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 188 · prototype

```
UE_API bool FLANSession::IsValidLanQueryPacket(const uint8 * Packet,uint32 Length,uint64 & ClientNonce)
```

[Разбор связанной реализации](symbols-0542.md#sym-541673)

Комментарий исходника

```
Determines if the packet header is valid or not

@param Packet the packet data to check
@param Length the size of the packet buffer

@return true if the header is valid, false otherwise
```

<a id="sym-541690"></a>

## FLANSession::IsValidLanResponsePacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 199 · prototype

```
UE_API bool FLANSession::IsValidLanResponsePacket(const uint8 * Packet,uint32 Length,FGuid & ResponseGuid)
```

[Разбор связанной реализации](symbols-0542.md#sym-541674)

Комментарий исходника

```
Determines if the packet header is valid or not

@param Packet the packet data to check
@param Length the size of the packet buffer
@param ResponseGuid the beacon guid from the response packet

@return true if the header is valid, false otherwise
```

<a id="sym-541691"></a>

## FLANSession::FLANSession

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 239 · function

```
FLANSession::FLANSession()
```

AST · строки 239–259

```
239 Инициализирует — : LanAnnouncePort(LAN_ANNOUNCE_PORT), LanGameUniqueId(LAN_UNIQUE_ID), LanPacketPlatformMask(LAN_PLATFORMMASK), LanQueryTimeout(LAN_QUERY_TIMEOUT), LanQueryRetryTime(LAN_QUERY_RETRY_TIME), LanBeacon(nullptr), LanBeaconState(ELanBeaconState::NotUsingLanBeacon), LanNonce(0), LanQueryTimeLeft(0.0f), LanQueryRetryTimeLeft(0.0f)
251 Если (!GConfig->GetInt(TEXT("LANSession"), TEXT("LanAnnouncePort"), LanAnnouncePort, GEngineIni))
253   Записывает в LanAnnouncePort значение LAN_ANNOUNCE_PORT
255 Если (!GConfig->GetInt(TEXT("LANSession"), TEXT("LanGameUniqueId"), LanGameUniqueId, GEngineIni))
257   Записывает в LanGameUniqueId значение LAN_UNIQUE_ID
```

<a id="sym-541692"></a>

## FLANSession::~FLANSession

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 261 · function

```
FLANSession::~FLANSession()
```

Передаёт управление StopLANSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 261–264

```
263 Вызывает StopLANSession()
```

<a id="sym-541693"></a>

## FLANSession::Host

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 271 · prototype

```
UE_API bool FLANSession::Host(FOnValidQueryPacketDelegate & QueryDelegate)
```

[Разбор связанной реализации](symbols-0542.md#sym-541666)

Комментарий исходника

```
Creates the LAN beacon for queries/advertising servers

@param QueryDelegate delegate to fire when a client query is received
```

<a id="sym-541694"></a>

## FLANSession::Search

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 282 · prototype

```
UE_API bool FLANSession::Search(class FNboSerializeToBuffer & Packet,FOnValidResponsePacketDelegate & ResponseDelegate,FOnSearchingTimeoutDelegate & TimeoutDelegate)
```

[Разбор связанной реализации](symbols-0542.md#sym-541667)

Комментарий исходника

```
Creates the LAN beacon for queries/advertising servers

@param Packet packet to be search when broadcasting the search
@param ResponseDelegate delegate to fire when a server response is received
@param TimeoutDelegate delegate to fire if we exceed maximum search time

@return true if search was started successfully, false otherwise
```

<a id="sym-541695"></a>

## FLANSession::StopLANSession

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 287 · prototype

```
UE_API void FLANSession::StopLANSession()
```

[Разбор связанной реализации](symbols-0542.md#sym-541668)

Комментарий исходника

```
Stops the LAN beacon from accepting broadcasts
```

<a id="sym-541696"></a>

## FLANSession::Tick

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 289 · prototype

```
UE_API void FLANSession::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541669)

<a id="sym-541697"></a>

## FLANSession::CreateHostResponsePacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 292 · prototype

```
UE_API void FLANSession::CreateHostResponsePacket(FNboSerializeToBuffer & Packet,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0542.md#sym-541670)

Комментарий исходника

```
create packet of MAX size
```

<a id="sym-541698"></a>

## FLANSession::CreateClientQueryPacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 293 · prototype

```
UE_API void FLANSession::CreateClientQueryPacket(FNboSerializeToBuffer & Packet,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0542.md#sym-541671)

<a id="sym-541699"></a>

## FLANSession::BroadcastPacket

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 301 · prototype

```
UE_API bool FLANSession::BroadcastPacket(uint8 * Packet,int32 Length)
```

[Разбор связанной реализации](symbols-0542.md#sym-541672)

Комментарий исходника

```
Uses the cached broadcast address to send packet to a subnet

@param Packet the packet to send
@param Length the size of the packet to send
```

<a id="sym-541700"></a>

## FLANSession::GetBeaconState

Plugins/Online/OnlineBase/Source/Public/Online/LANBeacon.h, строка 303 · function

```
ELanBeaconState::Type FLANSession::GetBeaconState() const
```

AST · строки 303–306

```
305 Возвращает LanBeaconState
```

<a id="sym-541701"></a>

## FNboSerializeToBuffer::FNboSerializeToBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 22 · prototype

```
UE_API FNboSerializeToBuffer::FNboSerializeToBuffer(void)
```

Комментарий исходника

```
Hidden on purpose
```

<a id="sym-541702"></a>

## FNboSerializeToBuffer::FNboSerializeToBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 41 · function

```
FNboSerializeToBuffer::FNboSerializeToBuffer(uint32 Size)
```

AST · строки 41–47

```
41 Инициализирует — : NumBytes(0), bHasOverflowed(false)
45 Вызывает Data.Empty(Size)
46 Вызывает Data.AddZeroed(Size)
```

<a id="sym-541703"></a>

## FNboSerializeToBuffer::operator uint8*

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 52 · function

```
FNboSerializeToBuffer::operator uint8*(void) const
```

Границы Ctags · строки 52–55

```
54 Возвращает (uint8*)Data.GetData()
```

<a id="sym-541704"></a>

## FNboSerializeToBuffer::GetBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 60 · function

```
const TArray<uint8> & FNboSerializeToBuffer::GetBuffer(void) const
```

Границы Ctags · строки 60–63

```
62 Возвращает Data
```

<a id="sym-541705"></a>

## FNboSerializeToBuffer::GetByteCount

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 68 · function

```
uint32 FNboSerializeToBuffer::GetByteCount(void) const
```

AST · строки 68–71

```
70 Возвращает NumBytes
```

<a id="sym-541706"></a>

## FNboSerializeToBuffer::GetBufferSize

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 76 · function

```
uint32 FNboSerializeToBuffer::GetBufferSize(void) const
```

AST · строки 76–79

```
78 Возвращает (uint32)Data.Num()
```

<a id="sym-541707"></a>

## FNboSerializeToBuffer::TrimBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 84 · function

```
void FNboSerializeToBuffer::TrimBuffer()
```

AST · строки 84–90

```
86 Если (GetBufferSize() > GetByteCount())
88   Вызывает Data.RemoveAt(GetByteCount(), GetBufferSize()-GetByteCount())
```

<a id="sym-541708"></a>

## FNboSerializeToBuffer::Reset

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 95 · function

```
void FNboSerializeToBuffer::Reset()
```

AST · строки 95–99

```
97 Записывает в NumBytes значение 0
98 Записывает в bHasOverflowed значение false
```

<a id="sym-541709"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 104 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const bool B)
```

Границы Ctags · строки 104–109

```
106 Операция — Ar << (uint8)B
108 Возвращает Ar
```

<a id="sym-541710"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 114 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const char Ch)
```

Границы Ctags · строки 114–126

```
116 Если (!Ar.HasOverflow() && Ar.NumBytes + 1 <= Ar.GetBufferSize())
118   Записывает в Ar.Data[Ar.NumBytes++] значение Ch
120 Иначе
122   Записывает в Ar.bHasOverflowed значение true
125 Возвращает Ar
```

<a id="sym-541711"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 131 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint8 & B)
```

Границы Ctags · строки 131–143

```
133 Если (!Ar.HasOverflow() && Ar.NumBytes + 1 <= Ar.GetBufferSize())
135   Записывает в Ar.Data[Ar.NumBytes++] значение B
137 Иначе
139   Записывает в Ar.bHasOverflowed значение true
142 Возвращает Ar
```

<a id="sym-541712"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 149 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const TEnumAsByte<TEnum> & B)
```

Границы Ctags · строки 149–152

```
151 Возвращает Ar << *(uint8*)&B
```

<a id="sym-541713"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 157 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const int32 & I)
```

Границы Ctags · строки 157–160

```
159 Возвращает Ar << *(uint32*)&I
```

<a id="sym-541714"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 165 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint32 & D)
```

Границы Ctags · строки 165–181

```
167 Если (!Ar.HasOverflow() && Ar.NumBytes + 4 <= Ar.GetBufferSize())
169   Записывает в Ar.Data[Ar.NumBytes + 0] значение (D >> 24) & 0xFF
170   Записывает в Ar.Data[Ar.NumBytes + 1] значение (D >> 16) & 0xFF
171   Записывает в Ar.Data[Ar.NumBytes + 2] значение (D >> 8) & 0xFF
172   Записывает в Ar.Data[Ar.NumBytes + 3] значение D & 0xFF
173   Обновляет Ar.NumBytes операцией += с 4
175 Иначе
177   Записывает в Ar.bHasOverflowed значение true
180 Возвращает Ar
```

<a id="sym-541715"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 186 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const uint64 & Q)
```

Границы Ctags · строки 186–206

```
188 Если (!Ar.HasOverflow() && Ar.NumBytes + 8 <= Ar.GetBufferSize())
190   Записывает в Ar.Data[Ar.NumBytes + 0] значение (Q >> 56) & 0xFF
191   Записывает в Ar.Data[Ar.NumBytes + 1] значение (Q >> 48) & 0xFF
192   Записывает в Ar.Data[Ar.NumBytes + 2] значение (Q >> 40) & 0xFF
193   Записывает в Ar.Data[Ar.NumBytes + 3] значение (Q >> 32) & 0xFF
194   Записывает в Ar.Data[Ar.NumBytes + 4] значение (Q >> 24) & 0xFF
195   Записывает в Ar.Data[Ar.NumBytes + 5] значение (Q >> 16) & 0xFF
196   Записывает в Ar.Data[Ar.NumBytes + 6] значение (Q >> 8) & 0xFF
197   Записывает в Ar.Data[Ar.NumBytes + 7] значение Q & 0xFF
198   Обновляет Ar.NumBytes операцией += с 8
200 Иначе
202   Записывает в Ar.bHasOverflowed значение true
205 Возвращает Ar
```

<a id="sym-541716"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 211 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const float & F)
```

Границы Ctags · строки 211–215

```
213 Объявляет — uint32 Value = *(uint32*)&F;
214 Возвращает Ar << Value
```

<a id="sym-541717"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 220 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const double & Dbl)
```

Границы Ctags · строки 220–224

```
222 Объявляет — uint64 Value = *(uint64*)&Dbl;
223 Возвращает Ar << Value
```

<a id="sym-541718"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 229 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FString & String)
```

Границы Ctags · строки 229–255

```
232 Объявляет — FTCHARToUTF8 Converted(*String);
233 Объявляет — int32 Len = Converted.Length();
235 Операция — Ar << Len
237 Если (!Ar.HasOverflow() && Ar.NumBytes + Len <= Ar.GetBufferSize())
240   Если (Len > 0)
242     Объявляет — ANSICHAR* Ptr = (ANSICHAR*)Converted.Get();
245     Вызывает FMemory::Memcpy(&Ar.Data[Ar.NumBytes], Ptr,Len)
246     Обновляет Ar.NumBytes операцией += с Len
249 Иначе
251   Записывает в Ar.bHasOverflowed значение true
254 Возвращает Ar
```

<a id="sym-541719"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 260 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const TCHAR * String)
```

Границы Ctags · строки 260–286

```
263 Объявляет — FTCHARToUTF8 Converted(String);
264 Объявляет — int32 Len = Converted.Length();
266 Операция — Ar << Len
268 Если (!Ar.HasOverflow() && Ar.NumBytes + Len <= Ar.GetBufferSize())
271   Если (Len > 0)
273     Объявляет — ANSICHAR* Ptr = (ANSICHAR*)Converted.Get();
276     Вызывает FMemory::Memcpy(&Ar.Data[Ar.NumBytes], Ptr, Len)
277     Обновляет Ar.NumBytes операцией += с Len
280 Иначе
282   Записывает в Ar.bHasOverflowed значение true
285 Возвращает Ar
```

<a id="sym-541720"></a>

## FNboSerializeToBuffer::AddString

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 291 · function

```
FNboSerializeToBuffer & FNboSerializeToBuffer::AddString(const ANSICHAR * String,const int32 Length)
```

Границы Ctags · строки 291–313

```
294 Объявляет — int32 Len = Length;
295 Операция — (*this) << Len
297 Если (!HasOverflow() && NumBytes + Len <= GetBufferSize())
300   Если (String)
303     Вызывает FMemory::Memcpy(&Data[NumBytes],String,Len)
304     Обновляет NumBytes операцией += с Len
307 Иначе
309   Записывает в bHasOverflowed значение true
312 Возвращает *this
```

<a id="sym-541721"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 318 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FName & Name)
```

Границы Ctags · строки 318–323

```
320 Объявляет — const FString NameString = Name.ToString();
321 Операция — Ar << NameString
322 Возвращает Ar
```

<a id="sym-541722"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 328 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FInternetAddr & Addr)
```

Границы Ctags · строки 328–335

```
330 Объявляет — TArray<uint8> RawAddressBytes = Addr.GetRawIp();
331 Операция — Ar << RawAddressBytes.Num()
332 Вызывает Ar.WriteBinary(RawAddressBytes.GetData(), RawAddressBytes.Num())
333 Операция — Ar << Addr.GetPort()
334 Возвращает Ar
```

<a id="sym-541723"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 340 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const FGuid & Guid)
```

Границы Ctags · строки 340–347

```
342 Операция — Ar << Guid.A
343 Операция — Ar << Guid.B
344 Операция — Ar << Guid.C
345 Операция — Ar << Guid.D
346 Возвращает Ar
```

<a id="sym-541724"></a>

## operator <<

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 351 · function

```
FNboSerializeToBuffer & operator <<(FNboSerializeToBuffer & Ar,const T & Value)
```

Границы Ctags · строки 351–356

```
353 Операция — static_assert(NboSerializer::UnexpectedType<T>, "Unsupported type in FNboSerializeToBuffer::operator<<");
355 Возвращает Ar
```

<a id="sym-541725"></a>

## FNboSerializeToBuffer::WriteBinary

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 364 · function

```
void FNboSerializeToBuffer::WriteBinary(const uint8 * Buffer,uint32 NumToWrite)
```

AST · строки 364–375

```
366 Если (!HasOverflow() && NumBytes + NumToWrite <= GetBufferSize())
368   Вызывает FMemory::Memcpy(&Data[NumBytes],Buffer,NumToWrite)
369   Обновляет NumBytes операцией += с NumToWrite
371 Иначе
373   Записывает в bHasOverflowed значение true
```

<a id="sym-541726"></a>

## FNboSerializeToBuffer::GetRawBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 380 · function

```
uint8 * FNboSerializeToBuffer::GetRawBuffer(uint32 Offset)
```

AST · строки 380–383

```
382 Возвращает &Data[Offset]
```

<a id="sym-541727"></a>

## FNboSerializeToBuffer::SkipAheadBy

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 390 · function

```
void FNboSerializeToBuffer::SkipAheadBy(uint32 Amount)
```

AST · строки 390–400

```
392 Если (!HasOverflow() && NumBytes + Amount <= GetBufferSize())
394   Обновляет NumBytes операцией += с Amount
396 Иначе
398   Записывает в bHasOverflowed значение true
```

<a id="sym-541728"></a>

## FNboSerializeToBuffer::HasOverflow

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 403 · function

```
bool FNboSerializeToBuffer::HasOverflow(void) const
```

AST · строки 403–406

```
405 Возвращает bHasOverflowed
```

<a id="sym-541729"></a>

## FNboSerializeFromBuffer::FNboSerializeFromBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 429 · prototype

```
UE_API FNboSerializeFromBuffer::FNboSerializeFromBuffer(void)
```

Комментарий исходника

```
Hidden on purpose
```

<a id="sym-541730"></a>

## FNboSerializeFromBuffer::FNboSerializeFromBuffer

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 438 · function

```
FNboSerializeFromBuffer::FNboSerializeFromBuffer(const uint8 * InData,int32 Length)
```

AST · строки 438–444

```
438 Инициализирует — : Data(InData), NumBytes(Length), CurrentOffset(0), bHasOverflowed(false)
443 Пустое тело функции.
```

<a id="sym-541731"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 449 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,bool & B)
```

Границы Ctags · строки 449–456

```
451 Объявляет — uint8 Read = 0;
452 Операция — Ar >> Read
453 Записывает в B значение !!Read
455 Возвращает Ar
```

<a id="sym-541732"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 461 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,char & Ch)
```

Границы Ctags · строки 461–472

```
463 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 1 <= Ar.NumBytes)
465   Записывает в Ch значение Ar.Data[Ar.CurrentOffset++]
467 Иначе
469   Записывает в Ar.bHasOverflowed значение true
471 Возвращает Ar
```

<a id="sym-541733"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 477 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint8 & B)
```

Границы Ctags · строки 477–488

```
479 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 1 <= Ar.NumBytes)
481   Записывает в B значение Ar.Data[Ar.CurrentOffset++]
483 Иначе
485   Записывает в Ar.bHasOverflowed значение true
487 Возвращает Ar
```

<a id="sym-541734"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 493 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,TEnumAsByte<TEnum> & B)
```

Границы Ctags · строки 493–496

```
495 Возвращает Ar >> *(uint8*)&B
```

<a id="sym-541735"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 501 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,int32 & I)
```

Границы Ctags · строки 501–504

```
503 Возвращает Ar >> *(uint32*)&I
```

<a id="sym-541736"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 509 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint32 & D)
```

Границы Ctags · строки 509–525

```
511 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 4 <= Ar.NumBytes)
513   Объявляет — uint32 D1 = Ar.Data[Ar.CurrentOffset + 0];
514   Объявляет — uint32 D2 = Ar.Data[Ar.CurrentOffset + 1];
515   Объявляет — uint32 D3 = Ar.Data[Ar.CurrentOffset + 2];
516   Объявляет — uint32 D4 = Ar.Data[Ar.CurrentOffset + 3];
517   Записывает в D значение D1 << 24 | D2 << 16 | D3 << 8 | D4
518   Обновляет Ar.CurrentOffset операцией += с 4
520 Иначе
522   Записывает в Ar.bHasOverflowed значение true
524 Возвращает Ar
```

<a id="sym-541737"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 530 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,uint64 & Q)
```

Границы Ctags · строки 530–549

```
532 Если (!Ar.HasOverflow() && Ar.CurrentOffset + 8 <= Ar.NumBytes)
534   Записывает в Q значение ((uint64)Ar.Data[Ar.CurrentOffset + 0] << 56) | ((uint64)Ar.Data[Ar.CurrentOffset + 1] << 48) | ((uint64)Ar.Data[Ar.CurrentOffset + 2] << 40) | ((uint64)Ar.Data[Ar.CurrentOffset + 3] << 32) | ((uint64)Ar.Data[Ar.CurrentOffset + 4] << 24) | ((uint64)Ar.Data[Ar.CurrentOffset + 5] << 16) | ((uint64)Ar.Data[Ar.CurrentOffset + 6] << 8) | (uint64)Ar.Data[Ar.CurrentOffset + 7]
542   Обновляет Ar.CurrentOffset операцией += с 8
544 Иначе
546   Записывает в Ar.bHasOverflowed значение true
548 Возвращает Ar
```

<a id="sym-541738"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 554 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,float & F)
```

Границы Ctags · строки 554–557

```
556 Возвращает Ar >> *(uint32*)&F
```

<a id="sym-541739"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 562 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,double & Dbl)
```

Границы Ctags · строки 562–565

```
564 Возвращает Ar >> *(uint64*)&Dbl
```

<a id="sym-541740"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 570 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FString & String)
```

Границы Ctags · строки 570–604

```
573 Объявляет — int32 Len = 0;
574 Операция — Ar >> Len
577 Объявляет — const bool bSizeOk = (Len >= 0) && (Len <= (Ar.NumBytes - Ar.CurrentOffset));
578 Если (!Ar.HasOverflow() && bSizeOk)
581   Если (Len > 0)
583     Объявляет — char* Temp = (char*)FMemory_Alloca(Len + 1);
585     Вызывает FMemory::Memcpy(Temp, &Ar.Data[Ar.CurrentOffset], Len)
586     Записывает в Temp[Len] значение '\0'
588     Объявляет — FUTF8ToTCHAR Converted(Temp);
589     Объявляет — TCHAR* Ptr = (TCHAR*)Converted.Get();
590     Записывает в String значение Ptr
591     Обновляет Ar.CurrentOffset операцией += с Len
593   Иначе
595     Вызывает String.Empty()
598 Иначе
600   Записывает в Ar.bHasOverflowed значение true
603 Возвращает Ar
```

<a id="sym-541741"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 609 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FName & Name)
```

Границы Ctags · строки 609–615

```
611 Объявляет — FString NameString;
612 Операция — Ar >> NameString
613 Записывает в Name значение FName(*NameString)
614 Возвращает Ar
```

<a id="sym-541742"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 620 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FInternetAddr & Addr)
```

Границы Ctags · строки 620–631

```
622 Объявляет — TArray<uint8> RawAddressBytes;
623 Объявляет — uint32 AddressSize = 0;
624 Операция — Ar >> AddressSize
625 Вызывает Ar.ReadBinaryArray(RawAddressBytes, AddressSize)
626 Вызывает Addr.SetRawIp(RawAddressBytes)
627 Объявляет — int32 InPort = 0;
628 Операция — Ar >> InPort
629 Вызывает Addr.SetPort(InPort)
630 Возвращает Ar
```

<a id="sym-541743"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 636 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,FGuid & Guid)
```

Границы Ctags · строки 636–643

```
638 Операция — Ar >> Guid.A
639 Операция — Ar >> Guid.B
640 Операция — Ar >> Guid.C
641 Операция — Ar >> Guid.D
642 Возвращает Ar
```

<a id="sym-541744"></a>

## operator >>

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 647 · function

```
FNboSerializeFromBuffer & operator >>(FNboSerializeFromBuffer & Ar,T & Value)
```

Границы Ctags · строки 647–652

```
649 Операция — static_assert(NboSerializer::UnexpectedType<T>, "Unsupported type in FNboSerializeFromBuffer::operator>>");
651 Возвращает Ar
```

<a id="sym-541745"></a>

## FNboSerializeFromBuffer::ReadBinaryArray

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 661 · function

```
void FNboSerializeFromBuffer::ReadBinaryArray(TArray<uint8> & OutArray,uint32 NumToRead)
```

AST · строки 661–676

```
663 Вызывает OutArray.Reserve(NumToRead)
664 Если (!HasOverflow() && CurrentOffset + (int32)NumToRead <= NumBytes)
666   Цикл — for (uint32 i = 0; i < NumToRead; ++i)
668     Вызывает OutArray.Add(Data[CurrentOffset + i])
670   Обновляет CurrentOffset операцией += с NumToRead
672 Иначе
674   Записывает в bHasOverflowed значение true
```

<a id="sym-541746"></a>

## FNboSerializeFromBuffer::ReadBinary

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 684 · function

```
void FNboSerializeFromBuffer::ReadBinary(uint8 * OutBuffer,uint32 NumToRead)
```

AST · строки 684–695

```
686 Если (!HasOverflow() && CurrentOffset + (int32)NumToRead <= NumBytes)
688   Вызывает FMemory::Memcpy(OutBuffer,&Data[CurrentOffset],NumToRead)
689   Обновляет CurrentOffset операцией += с NumToRead
691 Иначе
693   Записывает в bHasOverflowed значение true
```

<a id="sym-541747"></a>

## FNboSerializeFromBuffer::Seek

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 702 · function

```
void FNboSerializeFromBuffer::Seek(int32 Pos)
```

AST · строки 702–714

```
704 Вызывает checkSlow(Pos >= 0)
706 Если (!HasOverflow() && Pos < NumBytes)
708   Записывает в CurrentOffset значение Pos
710 Иначе
712   Записывает в bHasOverflowed значение true
```

<a id="sym-541748"></a>

## FNboSerializeFromBuffer::Tell

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 717 · function

```
int32 FNboSerializeFromBuffer::Tell(void) const
```

AST · строки 717–720

```
719 Возвращает CurrentOffset
```

<a id="sym-541749"></a>

## FNboSerializeFromBuffer::HasOverflow

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 723 · function

```
bool FNboSerializeFromBuffer::HasOverflow(void) const
```

AST · строки 723–726

```
725 Возвращает bHasOverflowed
```

<a id="sym-541750"></a>

## FNboSerializeFromBuffer::AvailableToRead

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 729 · function

```
int32 FNboSerializeFromBuffer::AvailableToRead(void) const
```

AST · строки 729–732

```
731 Возвращает FMath::Max<int32>(0,NumBytes - CurrentOffset)
```

<a id="sym-541751"></a>

## FNboSerializeFromBuffer::GetBufferSize

Plugins/Online/OnlineBase/Source/Public/Online/NboSerializer.h, строка 737 · function

```
int32 FNboSerializeFromBuffer::GetBufferSize(void) const
```

AST · строки 737–740

```
739 Возвращает NumBytes
```

<a id="sym-541752"></a>

## GetBuildIdOverrideCVar

Plugins/Online/OnlineBase/Source/Public/Online/OnlineBase.cpp, строка 10 · function

```
TAutoConsoleVariable<int32> & GetBuildIdOverrideCVar()
```

Границы Ctags · строки 10–13

```
12 Возвращает CVarBuildIdOverride
```

<a id="sym-541753"></a>

## GetBuildIdOverrideCVar

Plugins/Online/OnlineBase/Source/Public/Online/OnlineBase.h, строка 20 · prototype

```
TAutoConsoleVariable<int32> & GetBuildIdOverrideCVar()
```

[Разбор связанной реализации](symbols-0542.md#sym-541752)

<a id="sym-541754"></a>

## FAssetHotfixRegistry::Reset

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 12 · function

```
void FAssetHotfixRegistry::Reset()
```

Передаёт управление PendingAssetHotfixes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает PendingAssetHotfixes.Empty()
```

<a id="sym-541755"></a>

## FAssetHotfixRegistry::ParseAndStoreHotfixEntries

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 17 · function

```
TArray<FName> FAssetHotfixRegistry::ParseAndStoreHotfixEntries(FName SourceTag,const FConfigSectionMap & AssetHotfixSection)
```

AST · строки 17–116

```
22 Объявляет — TArray<FName> AffectedPaths;
23 Объявляет — int32 TotalPatchableAssets = 0;
24 Объявляет — const UEnum* EnumPtr = StaticEnum<EHotfixOperation>();
25 Цикл — for (FConfigSectionMap::TConstIterator It(AssetHotfixSection); It; ++It)
27   Операция — ++TotalPatchableAssets
28   Объявляет — FString DataLine(*It.Value().GetValue());
29   Если (!DataLine.IsEmpty())
31     Объявляет — TArray<FString> Tokens;
32     Вызывает DataLine.ParseIntoArray(Tokens, TEXT(";"))
33     Если (Tokens.Num() == 3 || Tokens.Num() == 5)
35       Объявляет — const int64 HotfixTypeInt = EnumPtr->GetValueByNameString(Tokens[1]);
36       Если (HotfixTypeInt != INDEX_NONE)
39         Объявляет — const FName AssetPath = FName(Tokens[0]);
40         Объявляет — FPendingAssetHotfix PendingHotfix;
41         Записывает в PendingHotfix.SourceTag значение SourceTag
42         Записывает в PendingHotfix.AssetClassName значение It.Key()
43         Записывает в PendingHotfix.Operation значение (EHotfixOperation)HotfixTypeInt
44         Если (PendingHotfix.Operation == EHotfixOperation::RowUpdate)
46           Если (Tokens.Num() == 5)
52             Записывает в PendingHotfix.RowName значение FName(Tokens[2])
53             Записывает в PendingHotfix.ColumnOrData значение MoveTemp(Tokens[3])
54             Записывает в PendingHotfix.Value значение MoveTemp(Tokens[4])
55             Вызывает PendingAssetHotfixes.FindOrAdd(AssetPath).Entries.Emplace(MoveTemp(PendingHotfix))
56             Вызывает AffectedPaths.AddUnique(AssetPath)
58           Иначе
60             Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Expected a hotfix type RowUpdate with 5 tokens but got %d", TotalPatchableAssets, Tokens.Num())
63         Иначе
63           Если (PendingHotfix.Operation == EHotfixOperation::AddRow || PendingHotfix.Operation == EHotfixOperation::TableUpdate || PendingHotfix.Operation == EHotfixOperation::CurveUpdate)
67             Если (Tokens.Num() == 3)
76               Записывает в PendingHotfix.ColumnOrData значение MoveTemp(Tokens[2])
77               Вызывает PendingAssetHotfixes.FindOrAdd(AssetPath).Entries.Emplace(MoveTemp(PendingHotfix))
78               Вызывает AffectedPaths.AddUnique(AssetPath)
80             Иначе
82               Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Expected a hotfix type %ls with 3 tokens but got %d", TotalPatchableAssets, *Tokens[1], Tokens.Num())
85           Иначе
87             Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Unhandled hotfix operation type %ls", TotalPatchableAssets, *Tokens[1])
90       Иначе
92         Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Unknown hotfix type %ls", TotalPatchableAssets, *Tokens[1])
95     Иначе
97       Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Wasn't able to parse the data with semicolon separated values. Expecting 3 or 5 arguments but parsed %d.", TotalPatchableAssets, Tokens.Num())
100   Иначе
102     Вызывает UE_LOGF(LogHotfixManager, Warning, "[Item: %d] Empty value given for '%ls' entry!", TotalPatchableAssets, *It.Key().ToString())
106 Если (TotalPatchableAssets == 0)
108   Вызывает UE_LOGF(LogHotfixManager, Display, "No assets were found in the 'AssetHotfix' section in the Game .ini file. No patching needed.")
110 Иначе
112   Вызывает UE_LOGF(LogHotfixManager, Display, "Parsed %i entries from 'AssetHotfix' section in the Game .ini file.", TotalPatchableAssets)
115 Возвращает AffectedPaths
```

<a id="sym-541756"></a>

## FAssetHotfixRegistry::ParseAndStoreFromRawIniData

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 118 · function

```
TArray<FName> FAssetHotfixRegistry::ParseAndStoreFromRawIniData(FName SourceTag,const FString & IniData)
```

AST · строки 118–129

```
120 Объявляет — FConfigFile TempConfig;
121 Вызывает TempConfig.ProcessInputFileContents(IniData, TEXT("Unknown, see FAssetHotfixRegistry::ParseAndStoreFromRawIniData"))
123 Если (const FConfigSection* Section = TempConfig.FindSection(TEXT("AssetHotfix")))
125   Возвращает ParseAndStoreHotfixEntries(SourceTag, *Section)
128 Возвращает TArray<FName>()
```

<a id="sym-541757"></a>

## FAssetHotfixRegistry::StoreHotfixEntry

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 131 · function

```
void FAssetHotfixRegistry::StoreHotfixEntry(FName AssetPath,FPendingAssetHotfix Hotfix)
```

AST · строки 131–145

```
133 Объявляет — TArray<FPendingAssetHotfix>& Entries = PendingAssetHotfixes.FindOrAdd(AssetPath).Entries;
135 Если (FPendingAssetHotfix* Existing = Entries.FindByKey(Hotfix))
137   Вызывает UE_LOGF(LogHotfixManager, Warning, "Duplicate hotfix entry for asset '%ls', updating value (Source='%ls', Op=%d, Row='%ls')", *AssetPath.ToString(), *Hotfix.SourceTag.ToString(), (int32)Hotfix.Operation, *Hotfix.RowName.ToString())
139   Записывает в Existing->Value значение MoveTemp(Hotfix.Value)
141 Иначе
143   Вызывает Entries.Emplace(MoveTemp(Hotfix))
```

<a id="sym-541758"></a>

## FAssetHotfixRegistry::FindHotfixesForAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 147 · function

```
const FPendingAssetHotfixEntries * FAssetHotfixRegistry::FindHotfixesForAsset(FName AssetPath) const
```

Возвращает результат PendingAssetHotfixes.Find с аргументами AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает PendingAssetHotfixes.Find(AssetPath)
```

<a id="sym-541759"></a>

## FAssetHotfixRegistry::RemoveEntriesFromSource

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 152 · function

```
bool FAssetHotfixRegistry::RemoveEntriesFromSource(FName SourceTag)
```

AST · строки 152–170

```
154 Объявляет — bool bRemovedAny = false;
155 Цикл — for (auto It = PendingAssetHotfixes.CreateIterator(); It; ++It)
157   Объявляет — FPendingAssetHotfixEntries& HotfixEntries = It->Value;
159   Объявляет — const uint32 NumRemoved = HotfixEntries.Entries.RemoveAll([SourceTag](const FPendingAssetHotfix& Entry){ return Entry.SourceTag == SourceTag; });
160   Если (NumRemoved > 0)
162     Записывает в bRemovedAny значение true
163     Если (HotfixEntries.Entries.IsEmpty())
165       Вызывает It.RemoveCurrent()
169 Возвращает bRemovedAny
```

<a id="sym-541760"></a>

## FAssetHotfixRegistry::RemoveEntriesFromSource::__anoncc1b00f30102

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 159 · function

```
FAssetHotfixRegistry::RemoveEntriesFromSource::__anoncc1b00f30102(const FPendingAssetHotfix& Entry)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [SourceTag]
159 Возвращает Entry.SourceTag == SourceTag
```

<a id="sym-541761"></a>

## FAssetHotfixRegistry::GetAllPendingPaths

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 172 · function

```
TArray<FName> FAssetHotfixRegistry::GetAllPendingPaths() const
```

AST · строки 172–177

```
174 Объявляет — TArray<FName> PendingPaths;
175 Вызывает PendingAssetHotfixes.GenerateKeyArray(PendingPaths)
176 Возвращает PendingPaths
```

<a id="sym-541762"></a>

## FAssetHotfixRegistry::TryApplyHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Private/AssetHotfixRegistry.cpp, строка 179 · function

```
bool FAssetHotfixRegistry::TryApplyHotfixes(UObject * Asset,UOnlineHotfixManager * HotfixManager,bool & bOutEncounteredErrors,TSet<class UDataTable * > * ChangedDataTables,TSet<class UCurveTable * > * ChangedCurveTables) const
```

AST · строки 179–250

```
186 Объявляет — const FName AssetPathName = Asset->GetOutermost()->GetFName();
187 Объявляет — const FPendingAssetHotfixEntries* PendingHotfixesEntries = FindHotfixesForAsset(AssetPathName);
188 Если (PendingHotfixesEntries == nullptr)
190   Возвращает false
193 Объявляет — const FString AssetPath = AssetPathName.ToString();
194 Если (!HotfixManager->ShouldHotfixAsset(AssetPath))
196   Возвращает false
199 Объявляет — TArray<FString> ProblemStrings;
200 Объявляет — bool bAnyModified = false;
201 Перебор — for (const FPendingAssetHotfix& Hotfix : PendingHotfixesEntries->Entries)
203   Объявляет — const int32 ProblemsBefore = ProblemStrings.Num();
204   Выбор ветви — switch (Hotfix.Operation)
206     Ветка EHotfixOperation::RowUpdate
207       Вызывает HotfixManager->HotfixRowUpdate(Asset, AssetPath, Hotfix.RowName.ToString(), Hotfix.ColumnOrData, Hotfix.Value, ProblemStrings, ChangedDataTables, ChangedCurveTables, Hotfix.SourceTag)
208       Выходит из ближайшего цикла или switch — break;
209     Ветка EHotfixOperation::AddRow
210     Ветка EHotfixOperation::TableUpdate
211     Ветка EHotfixOperation::CurveUpdate
213       Объявляет — FString JsonData;
214       Объявляет — int32 ReadLen = 0;
215       Объявляет — int32 InputLen = Hotfix.ColumnOrData.Len();
216       Если (FParse::QuotedString(*Hotfix.ColumnOrData, JsonData, &ReadLen) && ReadLen == InputLen)
218         Если (Hotfix.Operation == EHotfixOperation::AddRow)
220           Вызывает HotfixManager->HotfixAddRow(Asset, AssetPath, JsonData, ProblemStrings, ChangedDataTables)
222         Иначе
224           Вызывает HotfixManager->HotfixTableUpdate(Asset, AssetPath, JsonData, ProblemStrings)
227       Иначе
229         Вызывает ProblemStrings.Add(TEXT("Json data wasn't able to be parsed as a quoted string. Check that we have opening and closing quotes around the json data."))
232       Выходит из ближайшего цикла или switch — break;
233     Ветка default
234       Вызывает UE_LOGF(LogHotfixManager, Error, "%ls: Unhandled hotfix operation", *AssetPath)
235       Выходит из ближайшего цикла или switch — break;
238   Объявляет — const bool bHadErrors = (ProblemStrings.Num() != ProblemsBefore);
239   Обновляет bAnyModified операцией |= с !bHadErrors
242 Перебор — for (const FString& ProblemString : ProblemStrings)
244   Вызывает UE_LOGF(LogHotfixManager, Error, "%ls: %ls", *GetPathNameSafe(Asset), *ProblemString)
247 Записывает в bOutEncounteredErrors значение !ProblemStrings.IsEmpty()
249 Возвращает bAnyModified
```

<a id="sym-541763"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/Hotfix/Private/HotfixModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FHotfixModule,Hotfix)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-541764"></a>

## FHotfixModule::StartupModule

Plugins/Online/OnlineFramework/Source/Hotfix/Private/HotfixModule.cpp, строка 8 · function

```
void FHotfixModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-541765"></a>

## FHotfixModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Hotfix/Private/HotfixModule.cpp, строка 12 · function

```
void FHotfixModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-541766"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 39 · prototype

```
DEFINE_LOG_CATEGORY(LogHotfixManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-541767"></a>

## FPakFileVisitor::Visit

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 79 · function

```
bool FPakFileVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 79–86

```
81 Если (!bIsDirectory)
83   Вызывает Files.Add(FilenameOrDirectory)
85 Возвращает true
```

<a id="sym-541768"></a>

## __anon95220f5a0111::GetNetworkVersion

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 125 · function

```
FString __anon95220f5a0111::GetNetworkVersion()
```

AST · строки 125–134

```
127 Объявляет — static FString NetVerStr;
128 Если (NetVerStr.IsEmpty())
130   Объявляет — uint32 NetVer = FNetworkVersion::GetNetworkCompatibleChangelist();
131   Записывает в NetVerStr значение FString::Printf(TEXT("%s%d"), HOTFIX_VERSION_TAG, NetVer)
133 Возвращает NetVerStr
```

<a id="sym-541769"></a>

## __anon95220f5a0111::GetBranchVersion

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 137 · function

```
FString __anon95220f5a0111::GetBranchVersion()
```

AST · строки 137–145

```
139 Объявляет — static FString BranchVersion;
140 Если (BranchVersion.IsEmpty())
142   Записывает в BranchVersion значение HOTFIX_BRANCH_VERSION_TAG + FPaths::GetCleanFilename(FEngineVersion::Current().GetBranch())
144 Возвращает BranchVersion
```

<a id="sym-541770"></a>

## __anon95220f5a0111::GetFilenameAndVersion

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 155 · function

```
void __anon95220f5a0111::GetFilenameAndVersion(const FString & InFilename,FString & OutFilename,FString & OutNetVersion,FString & OutBranchVersion)
```

AST · строки 155–181

```
157 Объявляет — TArray<FString> FileParts;
158 Объявляет — int32 NumTokens = InFilename.ParseIntoArray(FileParts, HOTFIX_SEPARATOR);
159 Если (NumTokens > 0)
161   Цикл — for (int i = 0; i < FileParts.Num(); i++)
163     Если (FileParts[i].StartsWith(HOTFIX_VERSION_TAG))
165       Записывает в OutNetVersion значение FileParts[i]
167     Иначе
167       Если (FileParts[i].StartsWith(HOTFIX_BRANCH_VERSION_TAG))
169         Записывает в OutBranchVersion значение FileParts[i]
171       Иначе
173         Обновляет OutFilename операцией += с FileParts[i]
174         Если (i < FileParts.Num() - 1)
176           Обновляет OutFilename операцией += с HOTFIX_SEPARATOR
```

<a id="sym-541771"></a>

## UOnlineHotfixManager::BroadcastTableChanges

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 185 · function

```
void UOnlineHotfixManager::BroadcastTableChanges(const TSet<UDataTable * > & ChangedDataTables,const TSet<UCurveTable * > & ChangedCurveTables)
```

AST · строки 185–201

```
187 Перебор — for (UDataTable* DataTable : ChangedDataTables)
189   Если (DataTable != nullptr)
191     Вызывает DataTable->HandleDataTableChanged()
194 Перебор — for (UCurveTable* CurveTable : ChangedCurveTables)
196   Если (CurveTable != nullptr)
198     Вызывает CurveTable->OnCurveTableChanged().Broadcast()
```

<a id="sym-541772"></a>

## UOnlineHotfixManager::IsCompatibleHotfixFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 203 · function

```
bool UOnlineHotfixManager::IsCompatibleHotfixFile(const FString & InFilename,FString & OutFilename)
```

AST · строки 203–234

```
205 Объявляет — bool bHasNetVersion = false;
206 Объявляет — bool bCompatibleNetHotfix = false;
207 Объявляет — bool bHasBranchVersion = false;
208 Объявляет — bool bCompatibleBranchHotfix = false;
209 Объявляет — FString OutNetVersion;
210 Объявляет — FString OutBranchVersion;
211 Вызывает GetFilenameAndVersion(InFilename, OutFilename, OutNetVersion, OutBranchVersion)
213 Если (!OutNetVersion.IsEmpty())
215   Записывает в bHasNetVersion значение true
216   Объявляет — const FString NetworkVersion = GetNetworkVersion();
217   Если (OutNetVersion == NetworkVersion)
219     Записывает в bCompatibleNetHotfix значение true
223 Если (!OutBranchVersion.IsEmpty())
225   Записывает в bHasBranchVersion значение true
226   Объявляет — const FString BranchVersion = GetBranchVersion();
227   Если (OutBranchVersion == BranchVersion)
229     Записывает в bCompatibleBranchHotfix значение true
233 Возвращает (bCompatibleNetHotfix || !bHasNetVersion) && (bCompatibleBranchHotfix || !bHasBranchVersion)
```

<a id="sym-541773"></a>

## UOnlineHotfixManager::UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 236 · function

```
UOnlineHotfixManager::UOnlineHotfixManager()
```

AST · строки 236–264

```
236 Инициализирует — : Super(), TotalFiles(0), NumDownloaded(0), TotalBytes(0), NumBytes(0), bHotfixingInProgress(false), bHotfixNeedsMapReload(false), ChangedOrRemovedPakCount(0)
246 Записывает в OnEnumerateFilesCompleteDelegate значение FOnEnumerateFilesCompleteDelegate::CreateUObject(this, &UOnlineHotfixManager::OnEnumerateFilesComplete)
247 Записывает в OnReadFileProgressDelegate значение FOnReadFileProgressDelegate::CreateUObject(this, &UOnlineHotfixManager::OnReadFileProgress)
248 Записывает в OnReadFileCompleteDelegate значение FOnReadFileCompleteDelegate::CreateUObject(this, &UOnlineHotfixManager::OnReadFileComplete)
249 Ветка препроцессора — #if !UE_BUILD_SHIPPING
250   Записывает в bLogMountedPakContents значение FParse::Param(FCommandLine::Get(), TEXT("LogHotfixPakContents"))
252 Записывает в GameContentPath значение FString() / FApp::GetProjectName() / TEXT("Content")
254 Если (this != GetClass()->GetDefaultObject())
256   Если (!UObject::IsGarbageEliminationEnabled())
258     Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets)
261   Вызывает UE::DynamicConfig::HotfixPluginForBranch.AddUObject(this, &UOnlineHotfixManager::HotfixDynamicBranch)
262   Вызывает UE::DynamicConfig::RemovePluginHotfixesFromDynamicBranch.AddUObject(this, &UOnlineHotfixManager::RemoveHotfixesFromDynamicBranch)
```

<a id="sym-541774"></a>

## UOnlineHotfixManager::UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 266 · function

```
UOnlineHotfixManager::UOnlineHotfixManager(FVTableHelper & Helper)
```

AST · строки 266–269

```
267 Инициализирует — : Super(Helper)
268 Пустое тело функции.
```

<a id="sym-541775"></a>

## UOnlineHotfixManager::~UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 271 · function

```
UOnlineHotfixManager::~UOnlineHotfixManager()
```

AST · строки 271–277

```
273 Если (!UObject::IsGarbageEliminationEnabled())
275   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().RemoveAll(this)
```

<a id="sym-541776"></a>

## UOnlineHotfixManager::GetConfiguredHotfixManagerClass

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 279 · function

```
UClass * UOnlineHotfixManager::GetConfiguredHotfixManagerClass()
```

AST с фрагментами · строки 279–305

```
281 Объявляет — UOnlineHotfixManager* DefaultObject = UOnlineHotfixManager::StaticClass()->GetDefaultObject<UOnlineHotfixManager>();
282 Объявляет — FString HotfixManagerClassName = DefaultObject->HotfixManagerClassName;
283 Объявляет — UClass* HotfixManagerClass = LoadClass<UOnlineHotfixManager>(nullptr, *HotfixManagerClassName, nullptr, LOAD_None, nullptr);
284 Если (HotfixManagerClass == nullptr)
288   Объявляет — FString FallbackClassName;
289   Вызывает GConfig->FindBranch(TEXT("Engine"), TEXT("DefaultEngine"))->CombinedStaticLayers.GetString(TEXT("/Script/Hotfix.OnlineHotfixManager"), TEXT("HotfixManagerClassName"), FallbackClassName)
290   Если (FallbackClassName.Len())
292     Вызывает UE_LOGF(LogHotfixManager, Display, "Unable to locate hotfix manager class '%ls'. Trying '%ls' instead.", *HotfixManagerClassName, *FallbackClassName)
293     Записывает в HotfixManagerClassName значение FallbackClassName
294     Записывает в HotfixManagerClass значение LoadClass<UOnlineHotfixManager>(nullptr, *HotfixManagerClassName, nullptr, LOAD_None, nullptr)
296   Если (HotfixManagerClass == nullptr)
298     Вызывает UE_LOGF(LogHotfixManager, Warning, "Failed to find requested hotfix manager class '%ls'. Falling back to default.", *HotfixManagerClassName)
300     Записывает в HotfixManagerClass значение UOnlineHotfixManager::StaticClass()
304 Возвращает HotfixManagerClass
```

<a id="sym-541777"></a>

## UOnlineHotfixManager::Get

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 307 · function

```
UOnlineHotfixManager * UOnlineHotfixManager::Get(UWorld * World)
```

AST · строки 307–329

```
309 Объявляет — UOnlineHotfixManager* DefaultObject = UOnlineHotfixManager::StaticClass()->GetDefaultObject<UOnlineHotfixManager>();
310 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(World, DefaultObject->OSSName.Len() > 0 ? FName(*DefaultObject->OSSName) : NAME_None);
311 Если (OnlineSub != nullptr)
313   Объявляет — UOnlineHotfixManager* HotfixManager = Cast<UOnlineHotfixManager>(OnlineSub->GetNamedInterface(NAME_HotfixManager));
314   Если (HotfixManager == nullptr)
316     Объявляет — UClass* HotfixManagerClass = GetConfiguredHotfixManagerClass();
318     Записывает в HotfixManager значение NewObject<UOnlineHotfixManager>(GetTransientPackage(), HotfixManagerClass)
319     Вызывает OnlineSub->SetNamedInterface(NAME_HotfixManager, HotfixManager)
322   Если (World)
324     Записывает в HotfixManager->OwnerWorld значение World
326   Возвращает HotfixManager
328 Возвращает nullptr
```

<a id="sym-541778"></a>

## UOnlineHotfixManager::PostInitProperties

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 331 · function

```
void UOnlineHotfixManager::PostInitProperties()
```

AST · строки 331–377

```
333 Ветка препроцессора — #if !UE_BUILD_SHIPPING
334   Вызывает FParse::Value(FCommandLine::Get(), TEXT("HOTFIXPREFIX="), DebugPrefix)
335   Если (!DebugPrefix.IsEmpty() && !DebugPrefix.EndsWith(HOTFIX_SEPARATOR))
337     Обновляет DebugPrefix операцией += с HOTFIX_SEPARATOR
341 Записывает в PlatformPrefix значение DebugPrefix + ANSI_TO_TCHAR(FPlatformProperties::PlatformName())
342 Обновляет PlatformPrefix операцией += с HOTFIX_SEPARATOR
344 Записывает в ServerPrefix значение DebugPrefix + GetDedicatedServerPrefix()
346 Записывает в CustomConfigPrefix значение FConfigCacheIni::GetCustomConfigString().IsEmpty() ? HOTFIX_NO_CUSTOM_CONFIG : (DebugPrefix + FConfigCacheIni::GetCustomConfigString())
347 Обновляет CustomConfigPrefix операцией += с HOTFIX_SEPARATOR
350 Записывает в DefaultPrefix значение DebugPrefix + TEXT("Default")
352 Ветка препроцессора — #if UE_TITLE_FILE_DEV_LOCAL_FILES_ENABLED
354   Объявляет — FString TitleFileLocalPath, HotfixLocalPath;
355   Если (FParse::Value(FCommandLine::Get(), TEXT("TitleFileLocalPath="), TitleFileLocalPath) || FParse::Value(FCommandLine::Get(), TEXT("HotfixLocalPath="), HotfixLocalPath))
359     Если (!HotfixLocalPath.IsEmpty())
361       Если (TitleFileLocalPath.IsEmpty())
363         Объявляет — FString LocalCommandLine = FString::Printf(TEXT(" TitleFileLocalPath=\"%s\""), *HotfixLocalPath);
364         Вызывает FCommandLine::Append(*LocalCommandLine)
366       Иначе
368         Вызывает ensure(HotfixLocalPath == TitleFileLocalPath)
372     Записывает в OSSName значение "Null"
376 Вызывает Super::PostInitProperties()
```

<a id="sym-541779"></a>

## UOnlineHotfixManager::BeginDestroy

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 379 · function

```
void UOnlineHotfixManager::BeginDestroy()
```

AST · строки 379–383

```
381 Вызывает TeardownHotfixOnLoad()
382 Вызывает Super::BeginDestroy()
```

<a id="sym-541780"></a>

## UOnlineHotfixManager::ConfigureHotfixOnLoad

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 385 · function

```
void UOnlineHotfixManager::ConfigureHotfixOnLoad()
```

AST · строки 385–415

```
390 Если (bConfiguredHotfixOnLoad)
392   Завершает вызов без значения
394 Записывает в bConfiguredHotfixOnLoad значение true
396 Если (!OnlineHotfixManagerCVars::bUseHotfixOnLoad)
398   Завершает вызов без значения
401 Перебор — for (const FSoftClassPath& HotfixableClass : HotfixableAssetClasses)
403   Если (UClass* ResolvedClass = HotfixableClass.TryLoadClass<UObject>())
405     Вызывает ResolvedHotfixableAssetClasses.Add(ResolvedClass)
406     Вызывает FCoreUObjectDelegates::RegisterHotfixableAssetClass(ResolvedClass)
408   Иначе
410     Вызывает UE_LOGF(LogHotfixManager, Warning, "Unable to locate hotfixable asset class '%ls'", *HotfixableClass.ToString())
413 Записывает в OnHotfixableAssetLoadedHandle значение FCoreUObjectDelegates::OnHotfixableAssetLoaded.AddUObject(this, &UOnlineHotfixManager::OnHotfixableAssetLoaded)
414 Записывает в bHotfixOnLoadEnabled значение true
```

<a id="sym-541781"></a>

## UOnlineHotfixManager::OnHotfixProcessSkipped

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 417 · function

```
void UOnlineHotfixManager::OnHotfixProcessSkipped()
```

Передаёт управление ConfigureHotfixOnLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает ConfigureHotfixOnLoad()
```

<a id="sym-541782"></a>

## UOnlineHotfixManager::TeardownHotfixOnLoad

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 422 · function

```
void UOnlineHotfixManager::TeardownHotfixOnLoad()
```

AST · строки 422–436

```
424 Если (!bHotfixOnLoadEnabled)
426   Завершает вызов без значения
429 Вызывает FCoreUObjectDelegates::OnHotfixableAssetLoaded.Remove(OnHotfixableAssetLoadedHandle)
430 Перебор — for (UClass* ResolvedClass : ResolvedHotfixableAssetClasses)
432   Вызывает FCoreUObjectDelegates::UnregisterHotfixableAssetClass(ResolvedClass)
434 Вызывает ResolvedHotfixableAssetClasses.Empty()
435 Записывает в bHotfixOnLoadEnabled значение false
```

<a id="sym-541783"></a>

## UOnlineHotfixManager::Init

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 438 · function

```
void UOnlineHotfixManager::Init()
```

AST · строки 438–454

```
440 Записывает в bHotfixingInProgress значение true
441 Записывает в bHotfixNeedsMapReload значение false
442 Записывает в TotalFiles значение 0
443 Записывает в NumDownloaded значение 0
444 Записывает в TotalBytes значение 0
445 Записывает в NumBytes значение 0
446 Записывает в ChangedOrRemovedPakCount значение 0
447 Записывает в OnlineTitleFile значение Online::GetTitleFileInterface(OSSName.Len() ? FName(*OSSName, FNAME_Find) : NAME_None)
448 Если (OnlineTitleFile.IsValid())
450   Записывает в OnEnumerateFilesCompleteDelegateHandle значение OnlineTitleFile->AddOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegate)
451   Записывает в OnReadFileProgressDelegateHandle значение OnlineTitleFile->AddOnReadFileProgressDelegate_Handle(OnReadFileProgressDelegate)
452   Записывает в OnReadFileCompleteDelegateHandle значение OnlineTitleFile->AddOnReadFileCompleteDelegate_Handle(OnReadFileCompleteDelegate)
```

<a id="sym-541784"></a>

## UOnlineHotfixManager::Cleanup

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 456 · function

```
void UOnlineHotfixManager::Cleanup()
```

AST · строки 456–470

```
458 Вызывает PendingHotfixFiles.Empty()
459 Если (OnlineTitleFile.IsValid())
462   Вызывает OnlineTitleFile->ClearFiles()
463   Вызывает OnlineTitleFile->ClearOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesCompleteDelegateHandle)
464   Вызывает OnlineTitleFile->ClearOnReadFileProgressDelegate_Handle(OnReadFileProgressDelegateHandle)
465   Вызывает OnlineTitleFile->ClearOnReadFileCompleteDelegate_Handle(OnReadFileCompleteDelegateHandle)
467 Записывает в OnlineTitleFile значение nullptr
468 Записывает в bHotfixingInProgress значение false
469 Записывает в AsyncFlushContext значение nullptr
```

<a id="sym-541785"></a>

## UOnlineHotfixManager::OnHotfixableAssetLoaded

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 472 · function

```
void UOnlineHotfixManager::OnHotfixableAssetLoaded(UObject * Asset)
```

AST · строки 472–494

```
474 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UOnlineHotfixManager_OnHotfixableAssetLoaded)
476 Вызывает ensure(IsInGameThread())
479 Если (!AssetHotfixRegistry.HasPendingHotfixes())
481   Завершает вызов без значения
484 Объявляет — TSet<UDataTable*> ChangedDataTables;
485 Объявляет — TSet<UCurveTable*> ChangedCurveTables;
488 Объявляет — bool bEncounteredErrors = false;
489 Если (AssetHotfixRegistry.TryApplyHotfixes(Asset, this, bEncounteredErrors, &ChangedDataTables, &ChangedCurveTables))
491   Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfixed '%ls'", *Asset->GetFullName())
492   Вызывает BroadcastTableChanges(ChangedDataTables, ChangedCurveTables)
```

<a id="sym-541786"></a>

## UOnlineHotfixManager::StartHotfixProcess

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 496 · function

```
void UOnlineHotfixManager::StartHotfixProcess()
```

AST · строки 496–526

```
498 Вызывает UE_LOGF(LogHotfixManager, Log, "Starting Hotfix Process")
501 Объявляет — const bool bShouldHotfix = ShouldPerformHotfix();
502 Если (!bShouldHotfix)
504   Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfixing skipped when not running game/server")
505   Вызывает FinalizeHotfixProcess(EHotfixResult::SuccessNoChange)
506   Завершает вызов без значения
509 Если (bHotfixingInProgress)
511   Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfixing already in progress")
512   Завершает вызов без значения
515 Вызывает Init()
517 Если (OnlineTitleFile.IsValid())
519   Вызывает OnlineTitleFile->EnumerateFiles()
521 Иначе
523   Вызывает UE_LOGF(LogHotfixManager, Error, "Failed to start the hotfixing process due to no OnlineTitleInterface present for OSS(%ls)", *OSSName)
524   Вызывает FinalizeHotfixProcess(EHotfixResult::Failed)
```

<a id="sym-541787"></a>

## FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::FHotfixFileNameSortPredicate

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 537 · function

```
FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::FHotfixFileNameSortPredicate(const FString & InPlatformPrefix,const FString & InServerPrefix,const FString & InDefaultPrefix,const FString & InCustomConfigPrefix)
```

AST · строки 537–543

```
537 Инициализирует — : PlatformPrefix(InPlatformPrefix), ServerPrefix(InServerPrefix), DefaultPrefix(InDefaultPrefix), CustomConfigPrefix(InCustomConfigPrefix)
542 Пустое тело функции.
```

<a id="sym-541788"></a>

## FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::GetPriorityForCompare

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 545 · function

```
int32 FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::GetPriorityForCompare(const FString & InHotfixName) const
```

AST · строки 545–595

```
548 Объявляет — int32 Priority = 50;
550 Если (InHotfixName.EndsWith(TEXT("INI")))
552   Объявляет — FString HotfixName, NetworkVersion, BranchVersion;
553   Вызывает GetFilenameAndVersion(InHotfixName, HotfixName, NetworkVersion, BranchVersion)
556   Если (HotfixName.StartsWith(DefaultPrefix))
558     Записывает в Priority значение 10
561   Иначе
561     Если (HotfixName.StartsWith(ServerPrefix))
563       Записывает в Priority значение 20
566     Иначе
566       Если (HotfixName.StartsWith(PlatformPrefix))
568         Записывает в Priority значение 30
571       Иначе
571         Если (HotfixName.StartsWith(CustomConfigPrefix))
573           Записывает в Priority значение 40
576         Иначе
578           Записывает в Priority значение 50
581   Если (!BranchVersion.IsEmpty())
584     Обновляет Priority операцией += с 3
587   Если (!NetworkVersion.IsEmpty())
590     Обновляет Priority операцией += с 5
594 Возвращает Priority
```

<a id="sym-541789"></a>

## FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::Compare

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 597 · function

```
bool FHotfixFileSortPredicate::FHotfixFileNameSortPredicate::Compare(const FString & A,const FString & B) const
```

AST · строки 597–610

```
599 Объявляет — int32 APriority = GetPriorityForCompare(A);
600 Объявляет — int32 BPriority = GetPriorityForCompare(B);
601 Если (APriority != BPriority)
603   Возвращает APriority < BPriority
605 Иначе
608   Возвращает A < B
```

<a id="sym-541790"></a>

## FHotfixFileSortPredicate::FHotfixFileSortPredicate

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 614 · function

```
FHotfixFileSortPredicate::FHotfixFileSortPredicate(const FString & InPlatformPrefix,const FString & InServerPrefix,const FString & InDefaultPrefix,const FString & InCustomConfigPrefix)
```

AST · строки 614–617

```
614 Инициализирует — : FileNameSorter(InPlatformPrefix, InServerPrefix, InDefaultPrefix, InCustomConfigPrefix)
616 Пустое тело функции.
```

<a id="sym-541791"></a>

## FHotfixFileSortPredicate::operator ()

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 619 · function

```
bool FHotfixFileSortPredicate::operator ()(const FCloudFileHeader & A,const FCloudFileHeader & B) const
```

Возвращает результат FileNameSorter.Compare с аргументами A.FileName, B.FileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает FileNameSorter.Compare(A.FileName, B.FileName)
```

<a id="sym-541792"></a>

## FHotfixFileSortPredicate::operator ()

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 624 · function

```
bool FHotfixFileSortPredicate::operator ()(const FString & A,const FString & B) const
```

AST · строки 624–627

```
626 Возвращает FileNameSorter.Compare(FPaths::GetCleanFilename(A), FPaths::GetCleanFilename(B))
```

<a id="sym-541793"></a>

## UOnlineHotfixManager::OnEnumerateFilesComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 630 · function

```
void UOnlineHotfixManager::OnEnumerateFilesComplete(bool bWasSuccessful,const FString & ErrorStr)
```

AST · строки 630–697

```
632 Вызывает UE_LOGF(LogHotfixManager, Log, "EnumerateFiles Http Request Complete")
634 Если (bWasSuccessful)
636   Вызывает check(OnlineTitleFile.IsValid())
638   Записывает в LastHotfixFileList значение HotfixFileList
639   Вызывает HotfixFileList.Empty()
641   Вызывает OnlineTitleFile->GetFileList(HotfixFileList)
642   Вызывает FilterHotfixFiles()
644   Вызывает BuildHotfixFileListDeltas()
646   Вызывает ChangedHotfixFileList.Sort<FHotfixFileSortPredicate>(FHotfixFileSortPredicate(PlatformPrefix, ServerPrefix, DefaultPrefix, CustomConfigPrefix))
648   Если (ChangedHotfixFileList.Num() > 0)
651     Записывает в TotalFiles значение ChangedHotfixFileList.Num()
652     Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
654       Обновляет TotalBytes операцией += с FileHeader.FileSize
656     Вызывает ReadHotfixFiles()
658   Иначе
660     Если (RemovedHotfixFileList.Num() > 0)
662       Вызывает UE_LOGF(LogHotfixManager, Display, "Files have been removed since last check. Reverting.")
665       Вызывает check(!AsyncFlushContext)
666       Записывает в AsyncFlushContext значение MakeUnique<FAsyncLoadingFlushContext>(TEXT("RevertHotfix"))
667       Вызывает AsyncFlushContext->Flush( FOnAsyncLoadingFlushComplete::CreateWeakLambda( this, [this]() { // No changes, just reverts // Perform any undo operations needed RestoreBackupIniFiles(); UnmountHotfixFiles(); for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList) { TriggerOnHotfixRemovedFileDelegates(FileHeader.FileName); } FinalizeHotfixProcess(EHotfixResult::SuccessNoChange); }))
685     Иначе
687       Вызывает UE_LOGF(LogHotfixManager, Display, "Returned hotfix data is the same as last application, skipping the apply phase")
688       Вызывает FinalizeHotfixProcess(EHotfixResult::SuccessNoChange)
692 Иначе
694   Вызывает UE_LOGF(LogHotfixManager, Warning, "Enumeration of hotfix files failed")
695   Вызывает FinalizeHotfixProcess(EHotfixResult::Failed)
```

<a id="sym-541794"></a>

## UOnlineHotfixManager::OnEnumerateFilesComplete::__anon95220f5a0202

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 671 · function

```
UOnlineHotfixManager::OnEnumerateFilesComplete::__anon95220f5a0202()
```

Лямбда AST · строки 671–683

```
670 Захват лямбды — [this]
674 Вызывает RestoreBackupIniFiles()
675 Вызывает UnmountHotfixFiles()
677 Перебор — for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList)
679   Вызывает TriggerOnHotfixRemovedFileDelegates(FileHeader.FileName)
682 Вызывает FinalizeHotfixProcess(EHotfixResult::SuccessNoChange)
```

<a id="sym-541795"></a>

## UOnlineHotfixManager::CheckAvailability

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 699 · function

```
void UOnlineHotfixManager::CheckAvailability(FOnHotfixAvailableComplete & InCompletionDelegate)
```

AST · строки 699–739

```
702 Объявляет — const bool bShouldHotfix = ShouldPerformHotfix();
703 Если (!bShouldHotfix)
705   Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfixing availability skipped when not running game/server")
706   Вызывает InCompletionDelegate.ExecuteIfBound(EHotfixResult::SuccessNoChange)
707   Завершает вызов без значения
710 Если (bHotfixingInProgress)
712   Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfixing availability skipped because hotfix in progress")
713   Вызывает InCompletionDelegate.ExecuteIfBound(EHotfixResult::Failed)
714   Завершает вызов без значения
717 Записывает в OnlineTitleFile значение Online::GetTitleFileInterface(OSSName.Len() ? FName(*OSSName, FNAME_Find) : NAME_None)
719 Записывает в bHotfixingInProgress значение true
722 Если (OnlineTitleFile.IsValid())
724   Объявляет — FOnEnumerateFilesCompleteDelegate OnEnumerateFilesForAvailabilityCompleteDelegate;
725   Вызывает OnEnumerateFilesForAvailabilityCompleteDelegate.BindUObject(this, &UOnlineHotfixManager::OnEnumerateFilesForAvailabilityComplete, InCompletionDelegate)
726   Записывает в OnEnumerateFilesForAvailabilityCompleteDelegateHandle значение OnlineTitleFile->AddOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesForAvailabilityCompleteDelegate)
729   Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
732   Операция — ;
734 Иначе
736   Вызывает UE_LOGF(LogHotfixManager, Error, "Failed to start the hotfix check process due to no OnlineTitleInterface present for OSS(%ls)", *OSSName)
737   Вызывает FinalizeHotfixProcess(EHotfixResult::Failed)
```

<a id="sym-541796"></a>

## UOnlineHotfixManager::OnHotfixAvailablityCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 741 · function

```
void UOnlineHotfixManager::OnHotfixAvailablityCheck(const TArray<FCloudFileHeader> & PendingChangedFiles,const TArray<FCloudFileHeader> & PendingRemoveFiles)
```

AST · строки 741–744

```
742 Пустое тело функции.
```

<a id="sym-541797"></a>

## UOnlineHotfixManager::OnEnumerateFilesForAvailabilityComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 746 · function

```
void UOnlineHotfixManager::OnEnumerateFilesForAvailabilityComplete(bool bWasSuccessful,const FString & ErrorStr,FOnHotfixAvailableComplete InCompletionDelegate)
```

AST · строки 746–799

```
748 Если (OnlineTitleFile.IsValid())
750   Вызывает OnlineTitleFile->ClearOnEnumerateFilesCompleteDelegate_Handle(OnEnumerateFilesForAvailabilityCompleteDelegateHandle)
753 Объявляет — EHotfixResult Result = EHotfixResult::Failed;
754 Если (bWasSuccessful)
756   Объявляет — TArray<FCloudFileHeader> TmpHotfixFileList;
757   Объявляет — TArray<FCloudFileHeader> TmpLastHotfixFileList;
759   Записывает в TmpHotfixFileList значение HotfixFileList
760   Записывает в TmpLastHotfixFileList значение LastHotfixFileList
763   Записывает в LastHotfixFileList значение HotfixFileList
764   Вызывает HotfixFileList.Empty()
766   Вызывает OnlineTitleFile->GetFileList(HotfixFileList)
767   Вызывает FilterHotfixFiles()
769   Вызывает BuildHotfixFileListDeltas()
772   Если (ChangedHotfixFileList.Num() > 0 || RemovedHotfixFileList.Num() > 0)
774     Вызывает UE_LOGF(LogHotfixManager, Display, "Hotfix files available")
775     Записывает в Result значение EHotfixResult::Success
777   Иначе
779     Вызывает UE_LOGF(LogHotfixManager, Display, "Returned hotfix data is the same as last application, returning nothing to do")
780     Записывает в Result значение EHotfixResult::SuccessNoChange
783   Вызывает OnHotfixAvailablityCheck(ChangedHotfixFileList, RemovedHotfixFileList)
786   Вызывает RemovedHotfixFileList.Empty()
787   Вызывает ChangedHotfixFileList.Empty()
788   Записывает в HotfixFileList значение TmpHotfixFileList
789   Записывает в LastHotfixFileList значение TmpLastHotfixFileList
791 Иначе
793   Вызывает UE_LOGF(LogHotfixManager, Warning, "Enumeration of hotfix files failed")
796 Записывает в OnlineTitleFile значение nullptr
797 Записывает в bHotfixingInProgress значение false
798 Вызывает InCompletionDelegate.ExecuteIfBound(Result)
```

<a id="sym-541798"></a>

## UOnlineHotfixManager::BuildHotfixFileListDeltas

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 801 · function

```
void UOnlineHotfixManager::BuildHotfixFileListDeltas()
```

AST · строки 801–867

```
803 Вызывает RemovedHotfixFileList.Empty()
804 Вызывает ChangedHotfixFileList.Empty()
806 Объявляет — TSet<FString> DirtyIniCategories;
807 Перебор — for (const FCloudFileHeader& CurrentHeader : HotfixFileList)
809   Объявляет — bool bFoundMatch = LastHotfixFileList.Contains(CurrentHeader);
810   Если (!bFoundMatch || bAlwaysReapplyHotfixes)
813     Вызывает ChangedHotfixFileList.Add(CurrentHeader)
815     Если (CurrentHeader.FileName.EndsWith(TEXT(".INI"), ESearchCase::IgnoreCase))
818       Вызывает DirtyIniCategories.Add(GetStrippedConfigFileName(CurrentHeader.FileName))
823 Перебор — for (const FCloudFileHeader& LastHeader : LastHotfixFileList)
825   Объявляет — bool bFoundMatch = HotfixFileList.ContainsByPredicate( [&LastHeader](const FCloudFileHeader& CurrentHeader) { return LastHeader.FileName == CurrentHeader.FileName; });
830   Если (!bFoundMatch)
833     Вызывает RemovedHotfixFileList.Add(LastHeader)
835     Если (LastHeader.FileName.EndsWith(TEXT(".INI"), ESearchCase::IgnoreCase))
838       Вызывает DirtyIniCategories.Add(GetStrippedConfigFileName(LastHeader.FileName))
846 Если (DirtyIniCategories.Num() > 0)
848   Перебор — for (const FCloudFileHeader& CurrentHeader : HotfixFileList)
850     Если (CurrentHeader.FileName.EndsWith(TEXT(".INI"), ESearchCase::IgnoreCase))
852       Перебор — for (const FString& StrippedIniName : DirtyIniCategories)
854         Если (CurrentHeader.FileName.EndsWith(StrippedIniName, ESearchCase::IgnoreCase))
857           Вызывает ChangedHotfixFileList.AddUnique(CurrentHeader)
864 Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix deltas: updated:[%ls], removed:[%ls]", *FString::JoinBy(ChangedHotfixFileList, TEXT(", "), &FCloudFileHeader::FileName), *FString::JoinBy(RemovedHotfixFileList, TEXT(", "), &FCloudFileHeader::FileName))
```

<a id="sym-541799"></a>

## UOnlineHotfixManager::BuildHotfixFileListDeltas::__anon95220f5a0302

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 827 · function

```
UOnlineHotfixManager::BuildHotfixFileListDeltas::__anon95220f5a0302(const FCloudFileHeader& CurrentHeader)
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — [&LastHeader]
828 Возвращает LastHeader.FileName == CurrentHeader.FileName
```

<a id="sym-541800"></a>

## UOnlineHotfixManager::FilterHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 869 · function

```
void UOnlineHotfixManager::FilterHotfixFiles()
```

AST · строки 869–879

```
871 Цикл — for (int32 Idx = 0; Idx < HotfixFileList.Num(); Idx++)
873   Если (!WantsHotfixProcessing(HotfixFileList[Idx]))
875     Вызывает HotfixFileList.RemoveAt(Idx, EAllowShrinking::No)
876     Операция — Idx--
```

<a id="sym-541801"></a>

## UOnlineHotfixManager::ReadHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 881 · function

```
void UOnlineHotfixManager::ReadHotfixFiles()
```

AST · строки 881–903

```
883 Если (ChangedHotfixFileList.Num())
885   Вызывает check(OnlineTitleFile.IsValid())
888   Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
890     Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "HF: %ls %ls %d ", *FileHeader.DLName, *FileHeader.FileName, FileHeader.FileSize)
891     Вызывает PendingHotfixFiles.Add(FileHeader.DLName, FPendingFileDLProgress())
893   Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
895     Вызывает OnlineTitleFile->ReadFile(FileHeader.DLName)
898 Иначе
900   Вызывает UE_LOGF(LogHotfixManager, Display, "No hotfix files need to be downloaded")
901   Вызывает FinalizeHotfixProcess(EHotfixResult::Success)
```

<a id="sym-541802"></a>

## UOnlineHotfixManager::OnReadFileComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 905 · function

```
void UOnlineHotfixManager::OnReadFileComplete(bool bWasSuccessful,const FString & FileName)
```

AST · строки 905–938

```
907 Если (PendingHotfixFiles.Contains(FileName))
909   Если (bWasSuccessful)
911     Объявляет — FCloudFileHeader* Header = GetFileHeaderFromDLName(FileName);
912     Вызывает check(Header != nullptr)
913     Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix file (%ls) downloaded. Size was (%d)", *GetFriendlyNameFromDLName(FileName), Header->FileSize)
915     Вызывает UpdateProgress(1, 0)
916     Вызывает PendingHotfixFiles.Remove(FileName)
917     Если (PendingHotfixFiles.Num() == 0)
920       Вызывает check(!AsyncFlushContext)
921       Записывает в AsyncFlushContext значение MakeUnique<FAsyncLoadingFlushContext>(TEXT("ApplyHotfix"))
922       Вызывает AsyncFlushContext->Flush( FOnAsyncLoadingFlushComplete::CreateWeakLambda( this, [this]() { const EHotfixResult Result = ApplyHotfix(); FinalizeHotfixProcess(Result); }))
932   Иначе
934     Вызывает UE_LOGF(LogHotfixManager, Error, "Hotfix file (%ls) failed to download", *GetFriendlyNameFromDLName(FileName))
935     Вызывает FinalizeHotfixProcess(EHotfixResult::Failed)
```

<a id="sym-541803"></a>

## UOnlineHotfixManager::OnReadFileComplete::__anon95220f5a0402

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 926 · function

```
UOnlineHotfixManager::OnReadFileComplete::__anon95220f5a0402()
```

Лямбда AST · строки 926–929

```
925 Захват лямбды — [this]
927 Объявляет — const EHotfixResult Result = ApplyHotfix();
928 Вызывает FinalizeHotfixProcess(Result)
```

<a id="sym-541804"></a>

## UOnlineHotfixManager::UpdateProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 940 · function

```
void UOnlineHotfixManager::UpdateProgress(uint32 FileCount,uint64 UpdateSize)
```

AST · строки 940–946

```
942 Обновляет NumDownloaded операцией += с FileCount
943 Обновляет NumBytes операцией += с UpdateSize
945 Вызывает TriggerOnHotfixProgressDelegates(NumDownloaded, TotalFiles, NumBytes, TotalBytes)
```

<a id="sym-541805"></a>

## UOnlineHotfixManager::ApplyHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 948 · function

```
EHotfixResult UOnlineHotfixManager::ApplyHotfix()
```

AST · строки 948–1000

```
951 Объявляет — const bool bEmptyDynamicHotfixContentsOnNewHotfix = CVarEmptyDynamicHotfixContentsOnNewHotfix->GetBool();
952 Если (bEmptyDynamicHotfixContentsOnNewHotfix)
954   Вызывает UE_LOGF(LogHotfixManager, Log, "[DynamicHotfixContents] Removing ini data for all pending hotfixes")
955   Вызывает DynamicHotfixContents.Empty()
960 Вызывает RestoreBackupIniFiles()
961 Вызывает UnmountHotfixFiles()
963 Перебор — for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList)
965   Вызывает TriggerOnHotfixRemovedFileDelegates(FileHeader.FileName)
967   Если (!bEmptyDynamicHotfixContentsOnNewHotfix)
969     Объявляет — const FString HotfixTag = GetStrippedConfigFileName(FileHeader.FileName).Replace(TEXT(".ini"), TEXT(""));
970     Вызывает UE_LOGF(LogHotfixManager, Log, "[DynamicHotfixContents] Removing ini data for pending hotfix %ls (%ls)", *FileHeader.FileName, *HotfixTag)
971     Вызывает DynamicHotfixContents.Remove(FName(HotfixTag))
975 Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
977   Если (!ApplyHotfixProcessing(FileHeader))
979     Вызывает UE_LOGF(LogHotfixManager, Error, "Couldn't apply hotfix file (%ls)", *FileHeader.FileName)
980     Возвращает EHotfixResult::Failed
983   Вызывает TriggerOnHotfixProcessedFileDelegates(FileHeader.FileName, GetCachedDirectory() / FileHeader.DLName)
986 Вызывает UE_LOGF(LogHotfixManager, Display, "Hotfix data has been successfully applied")
987 Объявляет — EHotfixResult Result = EHotfixResult::Success;
988 Если (ChangedOrRemovedPakCount > 0)
990   Вызывает UE_LOGF(LogHotfixManager, Display, "Hotfix has changed or removed PAK files so a relaunch of the app is needed")
991   Записывает в Result значение EHotfixResult::SuccessNeedsRelaunch
993 Иначе
993   Если (bHotfixNeedsMapReload)
995     Вызывает UE_LOGF(LogHotfixManager, Display, "Hotfix has detected PAK files containing currently loaded maps, so a level load is needed")
996     Записывает в Result значение EHotfixResult::SuccessNeedsReload
999 Возвращает Result
```

<a id="sym-541806"></a>

## UOnlineHotfixManager::ApplyLocalTestHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1003 · function

```
void UOnlineHotfixManager::ApplyLocalTestHotfix(FString Filename)
```

AST · строки 1003–1022

```
1005 Объявляет — const FString CleanName = FPaths::GetCleanFilename(Filename);
1006 Объявляет — FString IniData;
1007 Если (FFileHelper::LoadFileToString(IniData, *Filename))
1009   Если (HotfixIniFile(CleanName, IniData))
1011     Вызывает UE_LOGF(LogHotfixManager, Display, "Successfully applied test hotfix file %ls", *Filename)
1013   Иначе
1015     Вызывает UE_LOGF(LogHotfixManager, Display, "Failed to apply test hotfix file %ls", *Filename)
1018 Иначе
1020   Вызывает UE_LOGF(LogHotfixManager, Warning, "Unable to read test hotfix file '%ls'", *Filename)
```

<a id="sym-541807"></a>

## UOnlineHotfixManager::FinalizeHotfixProcess

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1025 · function

```
void UOnlineHotfixManager::FinalizeHotfixProcess(EHotfixResult HotfixResult)
```

AST · строки 1025–1073

```
1027 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1029   Объявляет — FString IniFilename;
1030   Если (FParse::Value(FCommandLine::Get(), TEXT("-TestHotfixIniFile="), IniFilename))
1032     Вызывает ApplyLocalTestHotfix(IniFilename)
1036 Вызывает ConfigureHotfixOnLoad()
1038 Если (HotfixResult != EHotfixResult::Failed)
1040   Если (IsHotfixOnLoadEnabled())
1044     Вызывает ParseAssetHotfixes()
1045     Ветка препроцессора — #if !UE_BUILD_SHIPPING
1046       Вызывает ValidateHotfixableAssetClasses(AssetHotfixRegistry.GetAllPendingPaths())
1050     Если (OnlineHotfixManagerCVars::bHotfixOnLoadUnconditionallyApplyChanges || !bHasAppliedHotfixesToLoadedAssets || HotfixResult != EHotfixResult::SuccessNoChange)
1052       Вызывает ApplyHotfixesToLoadedAssets()
1053       Записывает в bHasAppliedHotfixesToLoadedAssets значение true
1056   Иначе
1056     Если (HotfixResult != EHotfixResult::SuccessNoChange)
1058       Вызывает PatchAssetsFromIniFiles()
1062 Вызывает FThreadHeartBeat::Get().InitSettings()
1063 Вызывает FGameThreadHitchHeartBeat::Get().InitSettings()
1064 Вызывает FGenericPlatformMisc::TickHotfixables()
1066 Вызывает TriggerOnHotfixCompleteDelegates(HotfixResult)
1067 Если (HotfixResult == EHotfixResult::Failed)
1069   Вызывает HotfixFileList.Empty()
1070   Вызывает UnmountHotfixFiles()
1072 Вызывает Cleanup()
```

<a id="sym-541808"></a>

## UOnlineHotfixManager::WantsHotfixProcessing

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1075 · function

```
bool UOnlineHotfixManager::WantsHotfixProcessing(const FCloudFileHeader & FileHeader)
```

AST · строки 1075–1119

```
1077 Объявляет — const FString Extension = FPaths::GetExtension(FileHeader.FileName);
1078 Если (Extension == TEXT("INI"))
1080   Объявляет — FString CloudFilename;
1081   Если (IsCompatibleHotfixFile(FileHeader.FileName, CloudFilename))
1083     Объявляет — bool bIsServerHotfix = CloudFilename.StartsWith(ServerPrefix);
1084     Объявляет — bool bWantsServerHotfix = IsRunningDedicatedServer() && bIsServerHotfix;
1085     Объявляет — bool bWantsDefaultHotfix = CloudFilename.StartsWith(DefaultPrefix);
1086     Объявляет — bool bWantsPlatformHotfix = CloudFilename.StartsWith(PlatformPrefix);
1087     Объявляет — bool bWantsCustomConfigPrefix = CloudFilename.StartsWith(CustomConfigPrefix);
1089     Если (bWantsPlatformHotfix)
1091       Вызывает UE_LOGF(LogHotfixManager, Log, "Using platform hotfix %ls", *FileHeader.FileName)
1093     Иначе
1093       Если (bWantsServerHotfix)
1095         Вызывает UE_LOGF(LogHotfixManager, Log, "Using server hotfix %ls", *FileHeader.FileName)
1097       Иначе
1097         Если (bWantsDefaultHotfix)
1099           Вызывает UE_LOGF(LogHotfixManager, Log, "Using default hotfix %ls", *FileHeader.FileName)
1101         Иначе
1101           Если (bWantsCustomConfigPrefix)
1103             Вызывает UE_LOGF(LogHotfixManager, Log, "Using customconfig hotfix %ls", *FileHeader.FileName)
1106     Возвращает bWantsPlatformHotfix || bWantsServerHotfix || bWantsDefaultHotfix || bWantsCustomConfigPrefix
1108   Иначе
1110     Вызывает UE_LOGF(LogHotfixManager, Verbose, "File not compatible %ls, skipping.", *FileHeader.FileName)
1111     Возвращает false
1114 Иначе
1114   Если (Extension == TEXT("PAK"))
1116     Возвращает FileHeader.FileName.Find(PlatformPrefix) != -1
1118 Возвращает false
```

<a id="sym-541809"></a>

## UOnlineHotfixManager::ApplyHotfixProcessing

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1121 · function

```
bool UOnlineHotfixManager::ApplyHotfixProcessing(const FCloudFileHeader & FileHeader)
```

AST · строки 1121–1163

```
1123 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UOnlineHotfixManager_ApplyHotfixProcessing)
1125 Объявляет — bool bSuccess = false;
1126 Объявляет — const FString Extension = FPaths::GetExtension(FileHeader.FileName);
1127 Если (Extension == TEXT("PAK"))
1129   Записывает в bSuccess значение HotfixPakFile(FileHeader)
1131 Иначе
1133   Объявляет — TArray<uint8> FileData;
1134   Если (OnlineTitleFile->GetFileContents(FileHeader.DLName, FileData))
1136     Если (PreProcessDownloadedFileData(FileHeader, FileData))
1138       Вызывает TriggerOnHotfixUpdatedFileDelegates(FileHeader.FileName, FileData)
1140       Если (Extension == TEXT("INI"))
1142         Вызывает UE_LOGF(LogHotfixManager, Log, "Applying hotfix %ls", *FileHeader.FileName)
1145         Вызывает FileData.Add(0)
1146         Объявляет — FString HotfixStr;
1147         Вызывает FFileHelper::BufferToString(HotfixStr, FileData.GetData(), FileData.Num())
1148         Записывает в bSuccess значение HotfixIniFile(FileHeader.FileName, HotfixStr)
1151     Иначе
1153       Вызывает UE_LOGF(LogHotfixManager, Warning, "Failed to process contents of %ls", *FileHeader.FileName)
1156   Иначе
1158     Вызывает UE_LOGF(LogHotfixManager, Warning, "Failed to get contents of %ls", *FileHeader.FileName)
1161 Вызывает OnlineTitleFile->ClearFile(FileHeader.FileName)
1162 Возвращает bSuccess
```

<a id="sym-541810"></a>

## UOnlineHotfixManager::GetStrippedConfigFileName

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1165 · function

```
FString UOnlineHotfixManager::GetStrippedConfigFileName(const FString & IniName)
```

AST · строки 1165–1193

```
1167 Объявляет — FString StrippedIniName;
1168 Объявляет — FString NetworkVersion;
1169 Объявляет — FString BranchVersion;
1170 Вызывает GetFilenameAndVersion(IniName, StrippedIniName, NetworkVersion, BranchVersion)
1172 Если (StrippedIniName.StartsWith(PlatformPrefix))
1174   Записывает в StrippedIniName значение IniName.Right(StrippedIniName.Len() - PlatformPrefix.Len())
1176 Иначе
1176   Если (StrippedIniName.StartsWith(ServerPrefix))
1178     Записывает в StrippedIniName значение IniName.Right(StrippedIniName.Len() - ServerPrefix.Len())
1180   Иначе
1180     Если (StrippedIniName.StartsWith(DefaultPrefix))
1182       Записывает в StrippedIniName значение IniName.Right(StrippedIniName.Len() - DefaultPrefix.Len())
1184     Иначе
1184       Если (StrippedIniName.StartsWith(CustomConfigPrefix))
1186         Записывает в StrippedIniName значение IniName.Right(StrippedIniName.Len() - CustomConfigPrefix.Len())
1188       Иначе
1188         Если (StrippedIniName.StartsWith(DebugPrefix))
1190           Записывает в StrippedIniName значение IniName.Right(StrippedIniName.Len() - DebugPrefix.Len())
1192 Возвращает StrippedIniName
```

<a id="sym-541811"></a>

## UOnlineHotfixManager::BuildConfigCacheKey

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1195 · function

```
FString UOnlineHotfixManager::BuildConfigCacheKey(const FString & IniName)
```

AST · строки 1195–1200

```
1197 Объявляет — const FString IniNameNoExtension = FPaths::GetBaseFilename(IniName);
1199 Возвращает GConfig->GetConfigFilename(*IniNameNoExtension)
```

<a id="sym-541812"></a>

## UOnlineHotfixManager::GetBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1202 · function

```
FConfigBranch * UOnlineHotfixManager::GetBranch(const FString & IniName)
```

AST · строки 1202–1228

```
1204 Объявляет — const FString StrippedIniName(GetStrippedConfigFileName(IniName));
1205 Объявляет — const FString StrippedIniNameNoExtension = FPaths::GetBaseFilename(StrippedIniName);
1208 Объявляет — FConfigBranch* Branch = GConfig->FindBranch(*StrippedIniNameNoExtension, StrippedIniNameNoExtension);
1211 Если (!Branch)
1213   Объявляет — const auto FindActivePluginBranch = [&StrippedIniNameNoExtension, &Branch](const FString& BranchName) { if (!Branch && StrippedIniNameNoExtension.EndsWith(BranchName)) { const FString ActivePluginName = StrippedIniNameNoExtension.LeftChop(BranchName.Len()); \ Branch = GConfig->FindBranchWithDynamicLayerTag(FName(*BranchName), FName(*ActivePluginName)); } };
1222   Операция — #define FIND_BRANCH(BranchName) FindActivePluginBranch(#BranchName);
1223   Вызывает ENUMERATE_KNOWN_INI_FILES(FIND_BRANCH)
1224   Операция — #undef FIND_BRANCH
1227 Возвращает Branch
```

<a id="sym-541813"></a>

## UOnlineHotfixManager::GetBranch::__anon95220f5a0502

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1214 · function

```
UOnlineHotfixManager::GetBranch::__anon95220f5a0502(const FString& BranchName)
```

Лямбда AST · строки 1214–1220

```
1213 Захват лямбды — [&StrippedIniNameNoExtension, &Branch]
1215 Если (!Branch && StrippedIniNameNoExtension.EndsWith(BranchName))
1217   Объявляет — const FString ActivePluginName = StrippedIniNameNoExtension.LeftChop(BranchName.Len());
1218   Записывает в Branch значение GConfig->FindBranchWithDynamicLayerTag(FName(*BranchName), FName(*ActivePluginName))
```

<a id="sym-541814"></a>

## UOnlineHotfixManager::GetConfigFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1230 · function

```
FConfigFile * UOnlineHotfixManager::GetConfigFile(const FString & IniName)
```

AST · строки 1230–1269

```
1232 Объявляет — const FString StrippedIniName(GetStrippedConfigFileName(IniName));
1233 Объявляет — const FString StrippedIniNameNoExtension = FPaths::GetBaseFilename(StrippedIniName);
1235 Объявляет — FConfigFile* ConfigFile = nullptr;
1238 Если (GConfig->IsKnownConfigName(FName(*StrippedIniNameNoExtension, FNAME_Find)))
1240   Записывает в ConfigFile значение GConfig->FindConfigFile(StrippedIniNameNoExtension)
1244 Если (ConfigFile == nullptr)
1247   Перебор — for (const FString& IniFilename : GConfig->GetFilenames())
1249     Если (IniFilename.EndsWith(StrippedIniName) || IniFilename == StrippedIniNameNoExtension)
1251       Записывает в ConfigFile значение GConfig->FindConfigFile(IniFilename)
1252       Выходит из ближайшего цикла или switch — break;
1258 Если (ConfigFile == nullptr)
1260   Объявляет — const FString ProcessedName(BuildConfigCacheKey(StrippedIniName));
1261   Объявляет — FConfigFile Empty;
1262   Вызывает GConfig->SetFile(ProcessedName, &Empty)
1263   Записывает в ConfigFile значение GConfig->Find(ProcessedName)
1265 Вызывает check(ConfigFile)
1267 Записывает в ConfigFile->NoSave значение true
1268 Возвращает ConfigFile
```

<a id="sym-541815"></a>

## UOnlineHotfixManager::HotfixIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1271 · function

```
bool UOnlineHotfixManager::HotfixIniFile(const FString & FileName,const FString & IniData)
```

AST · строки 1271–1315

```
1274 Вызывает FlushAsyncLoading()
1276 Объявляет — static bool bUseNewDynamicLayers = CVarUseNewDynamicLayersForHotfix->GetInt() != 0;
1277 Если (bUseNewDynamicLayers)
1279   Объявляет — FName Tag = *BuildConfigCacheKey(FileName);
1280   Вызывает UE::DynamicConfig::PerformDynamicConfig(Tag, [this, Tag, FileName, IniData](FConfigModificationTracker* ChangeTracker) { // If this file is a known type of ini type, such as DefaultEngine.ini, then we'll find a branch here such as Engine.
			// This will also work for an active GFP that has applied its config.
			FConfigBranch* Branch = GetBranch(FileName);
			if (Branch)
			{
				ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority = (int)ECVF_SetByHotfix;
				Branch->AddDynamicLayerStringToHierarchy(FileName, IniData, Tag, DynamicLayerPriority::Hotfix, ChangeTracker);
			}

			// If not, then it's probably a GFP hotfix that will be applied whenever the plugin activates. else { const FString HotfixTag = GetStrippedConfigFileName(FileName).Replace(TEXT(".ini"), TEXT("")); UE_LOGF(LogHotfixManager, Log, "[DynamicHotfixContents] Storing ini data for pending hotfix %ls (%ls)", *FileName, *HotfixTag); TArray<TPair<FString, FString>>& HotfixesForTag = DynamicHotfixContents.FindOrAdd(*HotfixTag); HotfixesForTag.Add(TPair<FString, FString>(FileName, IniData)); } })
1303   Возвращает true
1306 Объявляет — FConfigFile* ConfigFile = GetConfigFile(FileName);
1308 Объявляет — FConfigFileBackup& BackupFile = BackupIniFile(FileName, ConfigFile);
1310 Вызывает ConfigFile->CombineFromBuffer(IniData, FileName)
1312 Вызывает ReloadObjectsAffectedByConfigFile(FileName, IniData, ConfigFile->Name.ToString(), BackupFile.ClassesReloaded, false)
1314 Возвращает true
```

<a id="sym-541816"></a>

## UOnlineHotfixManager::HotfixIniFile::__anon95220f5a0602

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1281 · function

```
UOnlineHotfixManager::HotfixIniFile::__anon95220f5a0602(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 1281–1301

```
1280 Захват лямбды — [this, Tag, FileName, IniData]
1284 Объявляет — FConfigBranch* Branch = GetBranch(FileName);
1285 Если (Branch)
1287   Записывает в ChangeTracker->CVars.Add(TEXT("ConsoleVariables")).CVarPriority значение (int)ECVF_SetByHotfix
1288   Вызывает Branch->AddDynamicLayerStringToHierarchy(FileName, IniData, Tag, DynamicLayerPriority::Hotfix, ChangeTracker)
1292 Иначе
1294   Объявляет — const FString HotfixTag = GetStrippedConfigFileName(FileName).Replace(TEXT(".ini"), TEXT(""));
1296   Вызывает UE_LOGF(LogHotfixManager, Log, "[DynamicHotfixContents] Storing ini data for pending hotfix %ls (%ls)", *FileName, *HotfixTag)
1298   Объявляет — TArray<TPair<FString, FString>>& HotfixesForTag = DynamicHotfixContents.FindOrAdd(*HotfixTag);
1299   Вызывает HotfixesForTag.Add(TPair<FString, FString>(FileName, IniData))
```

<a id="sym-541817"></a>

## UOnlineHotfixManager::HotfixPakFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1317 · function

```
bool UOnlineHotfixManager::HotfixPakFile(const FCloudFileHeader & FileHeader)
```

AST · строки 1317–1381

```
1319 Если (!FCoreDelegates::MountPak.IsBound())
1321   Вызывает UE_LOGF(LogHotfixManager, Error, "PAK file (%ls) could not be mounted because MountPak is not bound", *FileHeader.FileName)
1322   Возвращает false
1324 Объявляет — FString PakLocation = FString::Printf(TEXT("%s/%s"), *GetCachedDirectory(), *FileHeader.DLName);
1325 Если (IPakFile* PakFile = FCoreDelegates::MountPak.Execute(PakLocation, 0))
1327   Вызывает MountedPakFiles.Add(FileHeader.DLName)
1328   Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix mounted PAK file (%ls)", *FileHeader.FileName)
1329   Объявляет — int32 NumInisReloaded = 0;
1330   Объявляет — const double StartTime = FPlatformTime::Seconds();
1333   Объявляет — TArray<FString> IniList;
1334   Объявляет — FPakFileVisitor Visitor;
1335   Вызывает PakFile->PakVisitPrunedFilenames(Visitor)
1336   Перебор — for (const FString& InternalPakFileName : Visitor.Files)
1338     Если (InternalPakFileName.EndsWith(TEXT(".ini")))
1340       Вызывает IniList.Add(InternalPakFileName)
1345   Цикл — for (TObjectIterator<UPackage> it; !bHotfixNeedsMapReload && it; ++it)
1347     Объявляет — UPackage* Package = *it;
1348     Если (Package && Package->ContainsMap())
1350       Объявляет — const FString FileName = FPackageName::LongPackageNameToFilename(Package->GetLoadedPath().GetPackageName(), FPackageName::GetMapPackageExtension());
1351       Если (PakFile->PakContains(FileName))
1353         Записывает в bHotfixNeedsMapReload значение true
1359   Вызывает IniList.Sort<FHotfixFileSortPredicate>(FHotfixFileSortPredicate(PlatformPrefix, ServerPrefix, DefaultPrefix, CustomConfigPrefix))
1361   Перебор — for (const FString& IniName : IniList)
1363     Вызывает HotfixPakIniFile(IniName)
1364     Операция — NumInisReloaded++
1366   Вызывает UE_LOGF(LogHotfixManager, Log, "Processing pak file (%ls) took %f seconds and resulted in (%d) INIs being reloaded", *FileHeader.FileName, FPlatformTime::Seconds() - StartTime, NumInisReloaded)
1368   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1369     Если (bLogMountedPakContents)
1371       Вызывает UE_LOGF(LogHotfixManager, Log, "Files in pak file (%ls):", *FileHeader.FileName)
1372       Перебор — for (const FString& FileName : Visitor.Files)
1374         Вызывает UE_LOGF(LogHotfixManager, Log, "\t\t%ls", *FileName)
1378   Возвращает true
1380 Возвращает false
```

<a id="sym-541818"></a>

## UOnlineHotfixManager::IsMapLoaded

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1383 · function

```
bool UOnlineHotfixManager::IsMapLoaded(const FString & MapName)
```

AST · строки 1383–1390

```
1385 Объявляет — FString MapPackageName(MapName.Left(MapName.Len() - 5));
1386 Записывает в MapPackageName значение MapPackageName.Replace(*GameContentPath, TEXT("/Game"))
1388 Объявляет — UPackage* MapPackage = FindObject<UPackage>(nullptr, *MapPackageName, EFindObjectFlags::ExactClass);
1389 Возвращает MapPackage != nullptr
```

<a id="sym-541819"></a>

## UOnlineHotfixManager::HotfixPakIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1392 · function

```
bool UOnlineHotfixManager::HotfixPakIniFile(const FString & FileName)
```

AST · строки 1392–1438

```
1395 Вызывает FlushAsyncLoading()
1397 Объявляет — FString StrippedName;
1398 Объявляет — const double StartTime = FPlatformTime::Seconds();
1400 Вызывает FileName.Split(TEXT("/"), nullptr, &StrippedName, ESearchCase::IgnoreCase, ESearchDir::FromEnd)
1401 Объявляет — FConfigFile* ConfigFile = GetConfigFile(StrippedName);
1402 Если (!ConfigFile->Combine(FString(TEXT("../../../")) + FileName.Replace(*GameContentPath, TEXT("/Game"))))
1404   Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix failed to merge INI (%ls) found in a PAK file", *FileName)
1405   Возвращает false
1407 Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix merged INI (%ls) found in a PAK file", *FileName)
1408 Объявляет — int32 NumObjectsReloaded = 0;
1411 Объявляет — TArray<UObject*> Classes;
1412 Вызывает GetObjectsOfClass(UClass::StaticClass(), Classes, true, RF_NoFlags)
1413 Объявляет — TArray<UClass*> ClassesToReload;
1414 Перебор — for (UObject* ClassObject : Classes)
1416   Если (UClass* const Class = Cast<UClass>(ClassObject))
1418     Если (Class->HasAnyClassFlags(CLASS_Config) && Class->ClassConfigName == ConfigFile->Name)
1421       Объявляет — TArray<UObject*> Objects;
1422       Вызывает GetObjectsOfClass(Class, Objects, true, RF_NoFlags)
1423       Перебор — for (UObject* Object : Objects)
1425         Если (IsValid(Object))
1428           Вызывает Object->ReloadConfig()
1429           Операция — NumObjectsReloaded++
1435 Вызывает UE_LOGF(LogHotfixManager, Log, "Updating config from %ls took %f seconds reloading %d objects", *FileName, FPlatformTime::Seconds() - StartTime, NumObjectsReloaded)
1437 Возвращает true
```

<a id="sym-541820"></a>

## UOnlineHotfixManager::GetFriendlyNameFromDLName

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1440 · function

```
const FString UOnlineHotfixManager::GetFriendlyNameFromDLName(const FString & DLName) const
```

AST · строки 1440–1450

```
1442 Перебор — for (const FCloudFileHeader& Header : HotfixFileList)
1444   Если (Header.DLName == DLName)
1446     Возвращает Header.FileName
1449 Возвращает FString()
```

<a id="sym-541821"></a>

## UOnlineHotfixManager::UnmountHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1452 · function

```
void UOnlineHotfixManager::UnmountHotfixFiles()
```

AST · строки 1452–1488

```
1454 Если (MountedPakFiles.Num() == 0)
1456   Завершает вызов без значения
1459 Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
1461   Цикл — for (int32 Index = 0; Index < MountedPakFiles.Num(); Index++)
1463     Если (MountedPakFiles[Index] == FileHeader.DLName)
1465       Вызывает FCoreDelegates::OnUnmountPak.Execute(MountedPakFiles[Index])
1466       Вызывает MountedPakFiles.RemoveAt(Index)
1467       Операция — ChangedOrRemovedPakCount++
1468       Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix unmounted PAK file (%ls) so it can be redownloaded", *FileHeader.FileName)
1469       Выходит из ближайшего цикла или switch — break;
1474 Перебор — for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList)
1476   Цикл — for (int32 Index = 0; Index < MountedPakFiles.Num(); Index++)
1478     Если (MountedPakFiles[Index] == FileHeader.DLName)
1480       Вызывает FCoreDelegates::OnUnmountPak.Execute(MountedPakFiles[Index])
1481       Вызывает MountedPakFiles.RemoveAt(Index)
1482       Операция — ChangedOrRemovedPakCount++
1483       Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfix unmounted PAK file (%ls) since it was removed from the hotfix set", *FileHeader.FileName)
1484       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-541822"></a>

## UOnlineHotfixManager::GetFileHeaderFromDLName

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1490 · function

```
FCloudFileHeader * UOnlineHotfixManager::GetFileHeaderFromDLName(const FString & FileName)
```

AST · строки 1490–1500

```
1492 Цикл — for (int32 Index = 0; Index < HotfixFileList.Num(); Index++)
1494   Если (HotfixFileList[Index].DLName == FileName)
1496     Возвращает &HotfixFileList[Index]
1499 Возвращает nullptr
```

<a id="sym-541823"></a>

## UOnlineHotfixManager::OnReadFileProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1502 · function

```
void UOnlineHotfixManager::OnReadFileProgress(const FString & FileName,uint64 BytesRead)
```

AST · строки 1502–1512

```
1504 Если (PendingHotfixFiles.Contains(FileName))
1507   Объявляет — uint64 Delta = BytesRead - PendingHotfixFiles[FileName].Progress;
1508   Записывает в PendingHotfixFiles[FileName].Progress значение BytesRead
1510   Вызывает UpdateProgress(0, Delta)
```

<a id="sym-541824"></a>

## UOnlineHotfixManager::BackupIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1514 · function

```
UOnlineHotfixManager::FConfigFileBackup & UOnlineHotfixManager::BackupIniFile(const FString & IniName,const FConfigFile * ConfigFile)
```

Границы Ctags · строки 1514–1528

```
1516 Объявляет — FString BackupIniName = BuildConfigCacheKey(GetStrippedConfigFileName(IniName));
1517 Если (FConfigFileBackup* Backup = IniBackups.FindByPredicate([&BackupIniName](const FConfigFileBackup& Entry) { return Entry.IniName == BackupIniName; }))
1520   Возвращает *Backup
1523 Объявляет — int32 AddAt = IniBackups.AddDefaulted();
1524 Объявляет — FConfigFileBackup& NewBackup = IniBackups[AddAt];
1525 Записывает в NewBackup.IniName значение BackupIniName
1526 Записывает в NewBackup.ConfigData значение *ConfigFile
1527 Возвращает NewBackup
```

<a id="sym-541825"></a>

## UOnlineHotfixManager::BackupIniFile::__anon95220f5a0702

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1517 · function

```
UOnlineHotfixManager::BackupIniFile::__anon95220f5a0702(const FConfigFileBackup& Entry)
```

Лямбда AST · строки 1517–1517

```
1517 Захват лямбды — [&BackupIniName]
1517 Возвращает Entry.IniName == BackupIniName
```

<a id="sym-541826"></a>

## UOnlineHotfixManager::RestoreBackupIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1530 · function

```
void UOnlineHotfixManager::RestoreBackupIniFiles()
```

AST · строки 1530–1651

```
1532 Объявляет — static bool bUseNewDynamicLayers = CVarUseNewDynamicLayersForHotfix->GetInt() != 0;
1533 Если (bUseNewDynamicLayers)
1537   Вызывает FlushAsyncLoading()
1540   Вызывает UE::DynamicConfig::PerformDynamicConfig(NAME_None, [this](FConfigModificationTracker* ChangeTracker) { for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList) { if (FileHeader.FileName.EndsWith(TEXT(".INI"))) { FName Tag = *BuildConfigCacheKey(FileHeader.FileName); FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker); } } for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList) { if (FileHeader.FileName.EndsWith(TEXT(".INI"))) { FName Tag = *BuildConfigCacheKey(FileHeader.FileName); FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker); } } })
1560   Завершает вызов без значения
1563 Если (IniBackups.Num() == 0)
1565   Завершает вызов без значения
1569 Вызывает FlushAsyncLoading()
1571 Объявляет — const double StartTime = FPlatformTime::Seconds();
1572 Объявляет — TArray<FString> ClassesToRestore;
1575 Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
1577   Если (FileHeader.FileName.EndsWith(TEXT(".INI")))
1579     Объявляет — const FString ProcessedName = BuildConfigCacheKey(GetStrippedConfigFileName(FileHeader.FileName));
1580     Цикл — for (int32 Index = 0; Index < IniBackups.Num(); Index++)
1582       Объявляет — const FConfigFileBackup& BackupFile = IniBackups[Index];
1583       Если (IniBackups[Index].IniName == ProcessedName)
1585         Вызывает ClassesToRestore.Append(BackupFile.ClassesReloaded)
1587         Вызывает GConfig->SetFile(BackupFile.IniName, &BackupFile.ConfigData)
1588         Вызывает IniBackups.RemoveAt(Index)
1589         Выходит из ближайшего цикла или switch — break;
1596 Перебор — for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList)
1598   Если (FileHeader.FileName.EndsWith(TEXT(".INI")))
1600     Объявляет — const FString ProcessedName = BuildConfigCacheKey(GetStrippedConfigFileName(FileHeader.FileName));
1601     Цикл — for (int32 Index = 0; Index < IniBackups.Num(); Index++)
1603       Объявляет — const FConfigFileBackup& BackupFile = IniBackups[Index];
1604       Если (BackupFile.IniName == ProcessedName)
1606         Вызывает ClassesToRestore.Append(BackupFile.ClassesReloaded)
1608         Вызывает GConfig->SetFile(BackupFile.IniName, &BackupFile.ConfigData)
1609         Вызывает IniBackups.RemoveAt(Index)
1610         Выходит из ближайшего цикла или switch — break;
1616 Объявляет — uint32 NumObjectsReloaded = 0;
1617 Если (ClassesToRestore.Num() > 0)
1619   Объявляет — TArray<UClass*> RestoredClasses;
1620   Вызывает RestoredClasses.Reserve(ClassesToRestore.Num())
1621   Цикл — for (int32 Index = 0; Index < ClassesToRestore.Num(); Index++)
1623     Объявляет — UClass* Class = FindObject<UClass>(nullptr, *ClassesToRestore[Index], EFindObjectFlags::ExactClass);
1624     Если (Class != nullptr)
1627       Вызывает RestoredClasses.Add(Class)
1631   Перебор — for (UClass* Class : RestoredClasses)
1633     Если (Class->HasAnyClassFlags(CLASS_Config))
1635       Объявляет — TArray<UObject*> Objects;
1636       Вызывает GetObjectsOfClass(Class, Objects, true, RF_NoFlags)
1637       Перебор — for (UObject* Object : Objects)
1639         Если (IsValid(Object))
1641           Вызывает UE_LOGF(LogHotfixManager, Verbose, "Restoring %ls", *Object->GetPathName())
1642           Вызывает Object->ReloadConfig()
1643           Операция — NumObjectsReloaded++
1649 Вызывает UE_LOGF(LogHotfixManager, Log, "Restoring config for %d changed classes took %f seconds reloading %d objects", ClassesToRestore.Num(), FPlatformTime::Seconds() - StartTime, NumObjectsReloaded)
```

<a id="sym-541827"></a>

## UOnlineHotfixManager::RestoreBackupIniFiles::__anon95220f5a0802

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1541 · function

```
UOnlineHotfixManager::RestoreBackupIniFiles::__anon95220f5a0802(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 1541–1558

```
1540 Захват лямбды — [this]
1542 Перебор — for (const FCloudFileHeader& FileHeader : ChangedHotfixFileList)
1544   Если (FileHeader.FileName.EndsWith(TEXT(".INI")))
1546     Объявляет — FName Tag = *BuildConfigCacheKey(FileHeader.FileName);
1547     Вызывает FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker)
1550 Перебор — for (const FCloudFileHeader& FileHeader : RemovedHotfixFileList)
1552   Если (FileHeader.FileName.EndsWith(TEXT(".INI")))
1554     Объявляет — FName Tag = *BuildConfigCacheKey(FileHeader.FileName);
1555     Вызывает FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker)
```

<a id="sym-541828"></a>

## UOnlineHotfixManager::PatchAssetsFromIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1653 · function

```
void UOnlineHotfixManager::PatchAssetsFromIniFiles()
```

AST · строки 1653–1871

```
1655 Вызывает UE_LOGF(LogHotfixManager, Display, "Checking for assets to be patched using data from 'AssetHotfix' section in the Game .ini file")
1657 Объявляет — int32 TotalPatchableAssets = 0;
1658 Вызывает AssetsHotfixedFromIniFiles.Reset()
1661 Объявляет — const FConfigSection* AssetHotfixConfigSection = GConfig->GetSection(TEXT("AssetHotfix"), false, GGameIni);
1662 Если (AssetHotfixConfigSection != nullptr)
1665   Объявляет — UClass* const PatchableAssetClasses[] = { UCurveTable::StaticClass(), UDataTable::StaticClass(), UCurveFloat::StaticClass(), UCurveVector::StaticClass(), UCurveLinearColor::StaticClass(), };
1674   Объявляет — TSet<UDataTable*> ChangedDataTables;
1675   Объявляет — TSet<UCurveTable*> ChangedCurveTables;
1676   Объявляет — TSet<UCurveTable*>* ChangedCurveTablesPointer = OnlineHotfixManagerCVars::bDeferBroadcastCurveTableModified ? &ChangedCurveTables : nullptr;
1678   Цикл — for (FConfigSection::TConstIterator It(*AssetHotfixConfigSection); It; ++It)
1680     Вызывает FMoviePlayerProxy::BlockingTick()
1681     Операция — ++TotalPatchableAssets
1684     Объявляет — UClass* AssetClass = nullptr;
1685     Объявляет — FString PatchableAssetClassesStr;
1686     Перебор — for (UClass* PatchableAssetClass : PatchableAssetClasses)
1688       Если (PatchableAssetClass)
1690         Обновляет PatchableAssetClassesStr операцией += с PatchableAssetClass->GetFName().ToString() + TEXT(" ")
1692         Если (PatchableAssetClass->GetFName().IsEqual(It.Key()))
1694           Записывает в AssetClass значение PatchableAssetClass
1699     Если (AssetClass != nullptr)
1701       Объявляет — TArray<FString> ProblemStrings;
1703       Объявляет — FString DataLine(*It.Value().GetValue());
1705       Если (!DataLine.IsEmpty())
1707         Объявляет — TArray<FString> Tokens;
1708         Вызывает DataLine.ParseIntoArray(Tokens, TEXT(";"))
1709         Если (Tokens.Num() == 3 || Tokens.Num() == 5)
1711           Объявляет — const FString& AssetPath(Tokens[0]);
1712           Объявляет — const FString& HotfixType(Tokens[1]);
1714           Если (!ShouldHotfixAsset(AssetPath))
1717             Операция — --TotalPatchableAssets
1718             Переходит к следующей итерации — continue;
1721           Объявляет — bool bAddAssetToHotfixedList = false;
1724           Объявляет — UObject* Asset = FPackageName::IsValidLongPackageName(AssetPath, true) ? StaticLoadObject(AssetClass, nullptr, *AssetPath) : nullptr;
1725           Если (Asset != nullptr)
1727             Объявляет — const FString RowUpdate(TEXT("RowUpdate"));
1728             Объявляет — const FString AddRow(TEXT("AddRow"));
1729             Объявляет — const FString TableUpdate(TEXT("TableUpdate"));
1730             Объявляет — const FString CurveUpdate(TEXT("CurveUpdate"));
1732             Если (HotfixType == RowUpdate)
1734               Если (Tokens.Num() == 5)
1740                 Вызывает HotfixRowUpdate(Asset, AssetPath, Tokens[2], Tokens[3], Tokens[4], ProblemStrings, &ChangedDataTables, ChangedCurveTablesPointer)
1741                 Записывает в bAddAssetToHotfixedList значение ProblemStrings.Num() == 0
1743               Иначе
1745                 Вызывает ProblemStrings.Add(FString::Printf(TEXT("Expected a hotfix type RowUpdate with 5 tokens but got %d"), Tokens.Num()))
1748             Иначе
1748               Если (HotfixType == AddRow)
1750                 Если (Tokens.Num() == 3)
1756                   Объявляет — FString JsonData;
1759                   Объявляет — int32 ReadLen = 0;
1760                   Объявляет — int32 InputLen = Tokens[2].Len();
1761                   Если (FParse::QuotedString(*Tokens[2], JsonData, &ReadLen) && ReadLen == InputLen)
1763                     Вызывает HotfixAddRow(Asset, AssetPath, JsonData, ProblemStrings)
1764                     Записывает в bAddAssetToHotfixedList значение ProblemStrings.Num() == 0
1766                   Иначе
1768                     Вызывает ProblemStrings.Add(TEXT("Json data wasn't able to be parsed as a quoted string. Check that we have opening and closing quotes around the json data."))
1771                 Иначе
1773                   Вызывает ProblemStrings.Add(FString::Printf(TEXT("Expected a hotfix type AddRow with 3 tokens but got %d"), Tokens.Num()))
1776               Иначе
1776                 Если (HotfixType == TableUpdate || HotfixType == CurveUpdate)
1778                   Если (Tokens.Num() == 3)
1788                     Объявляет — FString JsonData;
1791                     Объявляет — int32 ReadLen = 0;
1792                     Объявляет — int32 InputLen = Tokens[2].Len();
1793                     Если (FParse::QuotedString(*Tokens[2], JsonData, &ReadLen) && ReadLen == InputLen)
1795                       Вызывает HotfixTableUpdate(Asset, AssetPath, JsonData, ProblemStrings)
1796                       Записывает в bAddAssetToHotfixedList значение ProblemStrings.Num() == 0
1798                     Иначе
1800                       Вызывает ProblemStrings.Add(TEXT("Json data wasn't able to be parsed as a quoted string. Check that we have opening and closing quotes around the json data."))
1803                   Иначе
1805                     Вызывает ProblemStrings.Add(FString::Printf(TEXT("Expected a hotfix type %s with 3 tokens but got %d"), *HotfixType, Tokens.Num()))
1808                 Иначе
1810                   Вызывает ProblemStrings.Add(FString::Printf(TEXT("Unknown hotfix type %s"), *HotfixType))
1813           Иначе
1815             Если (ShouldWarnAboutMissingWhenPatchingFromIni(AssetPath))
1817               Объявляет — const FString Problem(FString::Printf(TEXT("Couldn't find or load asset '%s' (class '%s').  This asset will not be patched.  Double check that your asset type and path string is correct."), *AssetPath, *AssetClass->GetPathName()));
1818               Вызывает ProblemStrings.Add(Problem)
1822           Если (!bAddAssetToHotfixedList)
1824             Перебор — for (const FString& ProblemString : ProblemStrings)
1826               Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] %ls: %ls", TotalPatchableAssets, *GetPathNameSafe(Asset), *ProblemString)
1829           Иначе
1834             Вызывает AssetsHotfixedFromIniFiles.Add(Asset)
1837         Иначе
1839           Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Wasn't able to parse the data with semicolon separated values. Expecting 3 or 5 arguments but parsed %d.", TotalPatchableAssets, Tokens.Num())
1842       Иначе
1844         Вызывает UE_LOGF(LogHotfixManager, Warning, "[Item: %d] Empty value given for '%ls' entry!", TotalPatchableAssets, *It.Key().ToString())
1847     Иначе
1849       Вызывает UE_LOGF(LogHotfixManager, Error, "[Item: %d] Invalid patchable asset type '%ls' - supported types: %ls", TotalPatchableAssets, *It.Key().ToString(), *PatchableAssetClassesStr)
1853   Вызывает BroadcastTableChanges(ChangedDataTables, ChangedCurveTables)
1856 Если (TotalPatchableAssets == 0)
1858   Вызывает UE_LOGF(LogHotfixManager, Display, "No assets were found in the 'AssetHotfix' section in the Game .ini file. No patching needed.")
1860 Иначе
1860   Если (TotalPatchableAssets == AssetsHotfixedFromIniFiles.Num())
1862     Вызывает UE_LOGF(LogHotfixManager, Display, "Successfully patched all %i assets from the 'AssetHotfix' section in the Game .ini file. These assets will be forced to remain loaded.", AssetsHotfixedFromIniFiles.Num())
1864   Иначе
1869     Вызывает UE_LOGF(LogHotfixManager, Warning, "Only %i of %i assets were successfully patched from 'AssetHotfix' section in the Game .ini file. The patched assets will be forced to remain loaded. Any assets that failed to patch may be left in an invalid state! Failure may occur due to the plugin not being installed and mounted.", AssetsHotfixedFromIniFiles.Num(), TotalPatchableAssets)
```

<a id="sym-541829"></a>

## UOnlineHotfixManager::RegisterAssetHotfixEntry

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1873 · function

```
void UOnlineHotfixManager::RegisterAssetHotfixEntry(FName AssetPath,FPendingAssetHotfix Hotfix)
```

AST · строки 1873–1876

```
1875 Вызывает AssetHotfixRegistry.StoreHotfixEntry(AssetPath, MoveTemp(Hotfix))
```

<a id="sym-541830"></a>

## UOnlineHotfixManager::ApplyRegisteredHotfixesForAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1878 · function

```
void UOnlineHotfixManager::ApplyRegisteredHotfixesForAsset(UObject * Asset)
```

AST · строки 1878–1887

```
1880 Объявляет — TSet<UDataTable*> ChangedDataTables;
1881 Объявляет — TSet<UCurveTable*> ChangedCurveTables;
1882 Объявляет — bool bEncounteredErrors = false;
1883 Если (AssetHotfixRegistry.TryApplyHotfixes(Asset, this, bEncounteredErrors, &ChangedDataTables, &ChangedCurveTables))
1885   Вызывает BroadcastTableChanges(ChangedDataTables, ChangedCurveTables)
```

<a id="sym-541831"></a>

## UOnlineHotfixManager::ParseAssetHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1889 · function

```
void UOnlineHotfixManager::ParseAssetHotfixes()
```

AST · строки 1889–1902

```
1894 Вызывает AssetHotfixRegistry.RemoveEntriesFromSource(NAME_None)
1897 Объявляет — const FConfigSection* AssetHotfixConfigSection = GConfig->GetSection(TEXT("AssetHotfix"), false, GGameIni);
1898 Если (AssetHotfixConfigSection != nullptr)
1900   Вызывает AssetHotfixRegistry.ParseAndStoreHotfixEntries(NAME_None, *AssetHotfixConfigSection)
```

<a id="sym-541832"></a>

## UOnlineHotfixManager::ApplyHotfixesToLoadedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1904 · function

```
void UOnlineHotfixManager::ApplyHotfixesToLoadedAssets()
```

AST · строки 1904–1909

```
1906 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UOnlineHotfixManager_ApplyHotfixesToLoadedAssets)
1907 Объявляет — TArray<FName> AllPaths = AssetHotfixRegistry.GetAllPendingPaths();
1908 Вызывает ApplyHotfixesToLoadedAssets(AllPaths)
```

<a id="sym-541833"></a>

## UOnlineHotfixManager::ApplyHotfixesToLoadedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1911 · function

```
void UOnlineHotfixManager::ApplyHotfixesToLoadedAssets(TConstArrayView<FName> AssetPaths)
```

AST · строки 1911–1969

```
1913 Объявляет — TSet<UDataTable*> ChangedDataTables;
1914 Объявляет — TSet<UCurveTable*> ChangedCurveTables;
1916 Объявляет — FString PathString;
1917 Объявляет — int32 NumHotfixesApplied = 0;
1918 Объявляет — int32 NumEncounteredError = 0;
1919 Перебор — for (FName Path : AssetPaths)
1921   Вызывает Path.ToString(PathString)
1922   Объявляет — UObject* AssetInMemory = FindObject<UObject>(nullptr, PathString);
1926   Если (AssetInMemory && AssetInMemory->IsA<UPackage>())
1928     Объявляет — FString AssetName = FPackageName::GetShortName(PathString);
1929     Записывает в AssetInMemory значение FindObject<UObject>(AssetInMemory, *AssetName)
1932   Если (AssetInMemory)
1934     Объявляет — bool bEncounteredErrors = false;
1935     Если (AssetHotfixRegistry.TryApplyHotfixes(AssetInMemory, this, bEncounteredErrors, &ChangedDataTables, &ChangedCurveTables))
1937       Операция — NumHotfixesApplied++
1938       Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfixed '%ls'", *AssetInMemory->GetFullName())
1941     Если (bEncounteredErrors)
1943       Операция — NumEncounteredError++
1948 Если (AssetPaths.IsEmpty())
1950   Вызывает UE_LOGF(LogHotfixManager, Display, "No assets were found in the 'AssetHotfix' section in the Game .ini file. No patching needed.")
1952 Иначе
1952   Если (NumHotfixesApplied == AssetPaths.Num())
1954     Если (NumEncounteredError > 0)
1956       Вызывает UE_LOGF(LogHotfixManager, Warning, "Patched all %i of %i assets from 'AssetHotfix' section in the Game .ini file but encountered %i partial errors applying patches to asset. Possible culprits include bad syntax in plugin Game .ini files. Inspect log for patch errors for more details.", NumHotfixesApplied, AssetPaths.Num(), NumEncounteredError)
1958     Иначе
1960       Вызывает UE_LOGF(LogHotfixManager, Display, "Successfully patched all %i assets from the 'AssetHotfix' section in the Game .ini file.", AssetPaths.Num())
1963   Иначе
1965     Вызывает UE_LOGF(LogHotfixManager, Warning, "Only %i of %i assets were successfully patched from 'AssetHotfix' section in the Game .ini file. Inspect log for patch errors for more details.", NumHotfixesApplied, AssetPaths.Num())
1968 Вызывает BroadcastTableChanges(ChangedDataTables, ChangedCurveTables)
```

<a id="sym-541834"></a>

## UOnlineHotfixManager::ValidateHotfixableAssetClasses

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 1972 · function

```
void UOnlineHotfixManager::ValidateHotfixableAssetClasses(TConstArrayView<FName> AssetPaths)
```

AST · строки 1972–1997

```
1974 Объявляет — TMap<FName, FAssetData> PackageToAsset;
1975 Вызывает UE::AssetRegistry::GetAssetForPackages(AssetPaths, PackageToAsset)
1977 Перебор — for (FName AssetPath : AssetPaths)
1979   Объявляет — const FAssetData* AssetData = PackageToAsset.Find(AssetPath);
1980   Если (!AssetData)
1982     Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfix entry targets asset '%ls' which was not found in the asset registry.", *AssetPath.ToString())
1985     Переходит к следующей итерации — continue;
1988   Объявляет — UClass* AssetClass = AssetData->GetClass();
1989   Если (AssetClass && !FCoreUObjectDelegates::IsHotfixableAssetClass(AssetClass))
1991     Вызывает UE_LOGF(LogHotfixManager, Warning, "Hotfix entry targets '%ls' (class '%ls') which is not registered as hotfixable. " "Add it to HotfixableAssetClasses in [/Script/Hotfix.OnlineHotfixManager].", *AssetPath.ToString(), *AssetClass->GetName())
```

<a id="sym-541835"></a>

## UOnlineHotfixManager::ReloadConfigsFromIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2000 · function

```
void UOnlineHotfixManager::ReloadConfigsFromIniFiles()
```

AST · строки 2000–2067

```
2002 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UOnlineHotfixManager_ReloadConfigsFromIniFiles)
2004 Если (HotfixFileList.IsEmpty())
2006   Завершает вызов без значения
2009 Объявляет — TArray<FString> ClassesToReload;
2011 Перебор — for (const FCloudFileHeader& FileHeader : HotfixFileList)
2013   Если (FileHeader.FileName.EndsWith(TEXT(".INI")))
2015     Объявляет — const FString ProcessedName = BuildConfigCacheKey(GetStrippedConfigFileName(FileHeader.FileName));
2016     Цикл — for (int32 Index = 0; Index < IniBackups.Num(); Index++)
2018       Объявляет — const FConfigFileBackup& BackupFile = IniBackups[Index];
2019       Если (IniBackups[Index].IniName == ProcessedName)
2021         Вызывает ClassesToReload.Append(BackupFile.ClassesReloaded)
2027 Объявляет — int32 NumObjectsReloaded = 0;
2028 Объявляет — const double StartTime = FPlatformTime::Seconds();
2030 Если (ClassesToReload.Num() > 0)
2032   Вызывает FlushAsyncLoading()
2034   Объявляет — TArray<UClass*> RestoredClasses;
2035   Вызывает RestoredClasses.Reserve(ClassesToReload.Num())
2036   Цикл — for (int32 Index = 0; Index < ClassesToReload.Num(); Index++)
2038     Объявляет — UClass* Class = FindObject<UClass>(nullptr, *ClassesToReload[Index], EFindObjectFlags::ExactClass);
2039     Если (Class != nullptr)
2042       Вызывает RestoredClasses.Add(Class)
2046   Перебор — for (UClass* Class : RestoredClasses)
2048     Если (Class->HasAnyClassFlags(CLASS_Config))
2050       Объявляет — TArray<UObject*> Objects;
2051       Вызывает GetObjectsOfClass(Class, Objects, true, RF_NoFlags)
2052       Перебор — for (UObject* Object : Objects)
2054         Если (IsValid(Object))
2056           Вызывает UE_LOGF(LogHotfixManager, Verbose, "Reloading %ls", *Object->GetPathName())
2057           Вызывает Object->ReloadConfig()
2058           Операция — NumObjectsReloaded++
2065 Вызывает UE_LOGF(LogHotfixManager, Log, "Reloading config for %d changed classes took %f seconds reloading %d objects", ClassesToReload.Num(), FPlatformTime::Seconds() - StartTime, NumObjectsReloaded)
```

<a id="sym-541836"></a>

## UOnlineHotfixManager::HotfixRowUpdate

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2069 · function

```
void UOnlineHotfixManager::HotfixRowUpdate(UObject * Asset,const FString & AssetPath,const FString & RowName,const FString & ColumnName,const FString & NewValue,TArray<FString> & ProblemStrings,TSet<UDataTable * > * ChangedDataTables,TSet<UCurveTable * > * ChangedCurveTables,FName SourceTag)
```

AST с фрагментами · строки 2069–2354

```
2080 Если (AssetPath.IsEmpty())
2082   Вызывает ProblemStrings.Add(TEXT("The table's path is empty. We cannot continue the hotfix."))
2083   Завершает вызов без значения
2085 Если (RowName.IsEmpty())
2087   Вызывает ProblemStrings.Add(TEXT("The row name is empty. We cannot continue the hotfix."))
2088   Завершает вызов без значения
2090 Если (ColumnName.IsEmpty())
2092   Вызывает ProblemStrings.Add(TEXT("The column name is empty. We cannot continue the hotfix."))
2093   Завершает вызов без значения
2095 Если (NewValue.IsEmpty())
2097   Вызывает ProblemStrings.Add(TEXT("The new value is empty. We cannot continue the hotfix."))
2098   Завершает вызов без значения
2101 Объявляет — UDataTable* DataTable = Cast<UDataTable>(Asset);
2102 Объявляет — UCurveTable* CurveTable = Cast<UCurveTable>(Asset);
2103 Объявляет — UCurveFloat* CurveFloat = Cast<UCurveFloat>(Asset);
2104 Если (DataTable != nullptr)
2107   Объявляет — bool bWasDataTableChanged = false;
2109   Объявляет — FProperty* DataTableRowProperty = PropertyAccessUtil::FindPropertyByName(FName(*ColumnName), DataTable->GetRowStruct());
2110   Если (DataTableRowProperty)
2113     Объявляет — FNumericProperty* NumProp = CastField<FNumericProperty>(DataTableRowProperty);
2114     Объявляет — FStrProperty* StrProp = CastField<FStrProperty>(DataTableRowProperty);
2115     Объявляет — FNameProperty* NameProp = CastField<FNameProperty>(DataTableRowProperty);
2116     Объявляет — FSoftObjectProperty* SoftObjProp = CastField<FSoftObjectProperty>(DataTableRowProperty);
2119     Объявляет — static const FString Context = FString(TEXT("UOnlineHotfixManager::PatchAssetsFromIniFiles"));
2120     Объявляет — uint8* DataTableRow = DataTable->FindRowUnchecked(FName(*RowName));
2121     Если (DataTableRow)
2123       Объявляет — uint8* RowData = DataTableRowProperty->ContainerPtrToValuePtr<uint8>(DataTableRow, 0);
2124       Если (RowData)
2127         Если (NumProp)
2129           Если (NewValue.IsNumeric())
2132             Если (NumProp->IsInteger())
2134               Объявляет — const int64 OldPropertyValue = NumProp->GetSignedIntPropertyValue(RowData);
2135               Объявляет — const int64 NewPropertyValue = FCString::Atoi(*NewValue);
2136               Вызывает NumProp->SetIntPropertyValue(RowData, NewPropertyValue)
2137               Вызывает OnHotfixTableValueInt64WithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2138               Записывает в bWasDataTableChanged значение true
2139               Вызывает UE_LOG(LogHotfixManager, VeryVerbose, TEXT("Data table %s row %s updated column %s from %" INT64_FMT " to %" INT64_FMT "."), *AssetPath, *RowName, *ColumnName, OldPropertyValue, NewPropertyValue)
2142             Иначе
2144               Объявляет — const double OldPropertyValue = NumProp->GetFloatingPointPropertyValue(RowData);
2145               Объявляет — const double NewPropertyValue = FCString::Atod(*NewValue);
2146               Вызывает NumProp->SetFloatingPointPropertyValue(RowData, NewPropertyValue)
2147               Вызывает OnHotfixTableValueDoubleWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2148               Записывает в bWasDataTableChanged значение true
2149               Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Data table %ls row %ls updated column %ls from %.2f to %.2f.", *AssetPath, *RowName, *ColumnName, OldPropertyValue, NewPropertyValue)
2153           Иначе
2155             Объявляет — const FString Problem(FString::Printf(TEXT("The new value %s is not a number when it should be."), *NewValue));
2156             Вызывает ProblemStrings.Add(Problem)
2160         Иначе
2160           Если (StrProp)
2162             Объявляет — const FString OldPropertyValue = StrProp->GetPropertyValue(RowData);
2163             Объявляет — const FString NewPropertyValue = NewValue;
2164             Вызывает StrProp->SetPropertyValue(RowData, NewPropertyValue)
2165             Вызывает OnHotfixTableValueStringWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2166             Записывает в bWasDataTableChanged значение true
2167             Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Data table %ls row %ls updated column %ls from %ls to %ls.", *AssetPath, *RowName, *ColumnName, *OldPropertyValue, *NewPropertyValue)
2170           Иначе
2170             Если (NameProp)
2172               Объявляет — const FName OldPropertyValue = NameProp->GetPropertyValue(RowData);
2173               Объявляет — const FName NewPropertyValue = FName(*NewValue);
2174               Вызывает NameProp->SetPropertyValue(RowData, NewPropertyValue)
2175               Вызывает OnHotfixTableValueNameWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2176               Записывает в bWasDataTableChanged значение true
2177               Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Data table %ls row %ls updated column %ls from %ls to %ls.", *AssetPath, *RowName, *ColumnName, *OldPropertyValue.ToString(), *NewPropertyValue.ToString())
2180             Иначе
2180               Если (SoftObjProp)
2182                 Объявляет — FSoftObjectPtr OldPropertyValue = SoftObjProp->GetPropertyValue(RowData);
2183                 Объявляет — FSoftObjectPtr NewPropertyValue(NewValue);
2184                 Вызывает SoftObjProp->SetPropertyValue(RowData, NewPropertyValue)
2185                 Вызывает OnHotfixTableValueSoftObjectWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2186                 Записывает в bWasDataTableChanged значение true
2187                 Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Data table %ls row %ls updated column %ls from %ls to %ls.", *AssetPath, *RowName, *ColumnName, *OldPropertyValue.ToString(), *NewPropertyValue.ToString())
2189               Иначе
2192                 Объявляет — const FString OldPropertyValue = DataTableUtils::GetPropertyValueAsString(DataTableRowProperty, (uint8*)DataTableRow, EDataTableExportFlags::UseSimpleText);
2193                 Объявляет — FString Error = DataTableUtils::AssignStringToProperty(NewValue, DataTableRowProperty, (uint8*)DataTableRow);
2195                 Если (Error.IsEmpty())
2197                   Записывает в bWasDataTableChanged значение true
2198                   Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Data table %ls row %ls updated column %ls from %ls to %ls.", *AssetPath, *RowName, *ColumnName, *OldPropertyValue, *NewValue)
2200                 Иначе
2202                   Объявляет — FString Problem(FString::Printf(TEXT("Failed to update data table %s row %s column %s from %s to %s."), *AssetPath, *RowName, *ColumnName, *OldPropertyValue, *NewValue));
2203                   Вызывает ProblemStrings.Add(MoveTemp(Problem))
2204                   Вызывает ProblemStrings.Add(MoveTemp(Error))
2209       Иначе
2211         Объявляет — const FString Problem(FString::Printf(TEXT("The data table row data for row %s was not found."), *RowName));
2212         Вызывает ProblemStrings.Add(Problem)
2216     Иначе
2218       Объявляет — const FString Problem(FString::Printf(TEXT("The data table row %s was not found."), *RowName));
2219       Вызывает ProblemStrings.Add(Problem)
2223   Иначе
2225     Объявляет — const FString Problem(FString::Printf(TEXT("Couldn't find the data table property named %s. Check the spelling."), *ColumnName));
2226     Вызывает ProblemStrings.Add(Problem)
2229   Если (bWasDataTableChanged)
2231     Если (ChangedDataTables == nullptr)
2233       Вызывает DataTable->HandleDataTableChanged()
2235     Иначе
2237       Вызывает ChangedDataTables->Add(DataTable)
2241 Иначе
2241   Если (CurveTable)
2243     Объявляет — bool bWasCurveTableChanged = false;
2245     Если (ColumnName.IsNumeric())
2248       Объявляет — static const FString Context = FString(TEXT("UOnlineHotfixManager::PatchAssetsFromIniFiles"));
2249       Объявляет — FRealCurve* CurveTableRow = CurveTable->FindCurve(FName(*RowName), Context);
2251       Если (CurveTableRow)
2254         Объявляет — const float KeyTime = FCString::Atof(*ColumnName);
2255         Объявляет — FKeyHandle Key = CurveTableRow->FindKey(KeyTime);
2257         Объявляет — bool bWasExistingKey = CurveTableRow->IsKeyHandleValid(Key);
2259         Если (NewValue.IsNumeric())
2261           Объявляет — const float OldPropertyValue = CurveTableRow->GetKeyValue(Key);
2262           Объявляет — const float NewPropertyValue = FCString::Atof(*NewValue);
2263           Записывает в Key значение CurveTableRow->UpdateOrAddKey(KeyTime, NewPropertyValue)
2264           Если (CurveTableRow->IsKeyHandleValid(Key))
2266             Вызывает OnHotfixTableValueFloatWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2267             Записывает в bWasCurveTableChanged значение true
2269             Если (bWasExistingKey)
2271               Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Curve table %ls row %ls updated column %ls from %.2f to %.2f.", *AssetPath, *RowName, *ColumnName, OldPropertyValue, NewPropertyValue)
2273             Иначе
2275               Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Curve table %ls row %ls added column %ls with value %.2f.", *AssetPath, *RowName, *ColumnName, NewPropertyValue)
2278           Иначе
2280             Объявляет — const FString Problem(FString::Printf(TEXT("Unable to update Curve table %s row %s column %s with value %.2f."), *AssetPath, *RowName, *ColumnName, NewPropertyValue));
2281             Вызывает ProblemStrings.Add(Problem)
2284         Иначе
2286           Объявляет — const FString Problem(FString::Printf(TEXT("The new value %s at key %f is not a number when it should be."), *NewValue, KeyTime));
2287           Вызывает ProblemStrings.Add(Problem)
2290       Иначе
2292         Объявляет — const FString Problem(FString::Printf(TEXT("The curve table row for row name %s was not found."), *RowName));
2293         Вызывает ProblemStrings.Add(Problem)
2296     Иначе
2298       Объявляет — const FString Problem(FString::Printf(TEXT("The column name %s is not a number when it should be."), *ColumnName));
2299       Вызывает ProblemStrings.Add(Problem)
2302     Если (bWasCurveTableChanged)
2304       Если (ChangedCurveTables == nullptr)
2306         Вызывает CurveTable->OnCurveTableChanged().Broadcast()
2308       Иначе
2310         Вызывает ChangedCurveTables->Add(CurveTable)
2314   Иначе
2314     Если (CurveFloat)
2316       Если (ColumnName.IsNumeric())
2319         Объявляет — const float KeyTime = FCString::Atof(*ColumnName);
2320         Объявляет — FKeyHandle Key = CurveFloat->FloatCurve.FindKey(KeyTime);
2321         Если (CurveFloat->FloatCurve.IsKeyHandleValid(Key))
2323           Если (NewValue.IsNumeric())
2325             Объявляет — const float OldPropertyValue = CurveFloat->FloatCurve.GetKeyValue(Key);
2326             Объявляет — const float NewPropertyValue = FCString::Atof(*NewValue);
2327             Вызывает CurveFloat->FloatCurve.SetKeyValue(Key, NewPropertyValue)
2328             Вызывает OnHotfixTableValueFloatWithSource(*Asset, RowName, ColumnName, OldPropertyValue, NewPropertyValue, SourceTag)
2330             Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "Curve float %ls updated column %ls from %.2f to %.2f.", *AssetPath, *ColumnName, OldPropertyValue, NewPropertyValue)
2332           Иначе
2334             Объявляет — const FString Problem(FString::Printf(TEXT("The new value %s is not a number when it should be."), *NewValue));
2335             Вызывает ProblemStrings.Add(Problem)
2338         Иначе
2340           Объявляет — const FString Problem(FString::Printf(TEXT("The column name %s isn't a valid key into the curve float."), *ColumnName));
2341           Вызывает ProblemStrings.Add(Problem)
2344       Иначе
2346         Объявляет — const FString Problem(FString::Printf(TEXT("The column name %s is not a number when it should be."), *ColumnName));
2347         Вызывает ProblemStrings.Add(Problem)
2350     Иначе
2352       Вызывает ProblemStrings.Add(TEXT("The Asset isn't a Data Table, Curve Table, or Curve Float."))
```

<a id="sym-541837"></a>

## UOnlineHotfixManager::HotfixAddRow

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2356 · function

```
void UOnlineHotfixManager::HotfixAddRow(UObject * Asset,const FString & AssetPath,const FString & JsonData,TArray<FString> & ProblemStrings,TSet<UDataTable * > * ChangedDataTables)
```

AST · строки 2356–2395

```
2363 Если (AssetPath.IsEmpty())
2365   Вызывает ProblemStrings.Add(TEXT("The table's path is empty. We cannot continue the hotfix."))
2366   Завершает вызов без значения
2368 Если (JsonData.IsEmpty())
2370   Вызывает ProblemStrings.Add(TEXT("The JSON data is empty. We cannot continue the hotfix."))
2371   Завершает вызов без значения
2374 Если (UDataTable* DataTable = Cast<UDataTable>(Asset))
2376   Объявляет — FName RowName = NAME_None;
2378   Объявляет — const bool bRemoveDuplicate = true;
2379   Если (!DataTableUtils::AddRowJSON(*DataTable, JsonData, ProblemStrings, bRemoveDuplicate, &RowName))
2381     Завершает вызов без значения
2384   Вызывает OnHotfixTableAddRow(*DataTable, RowName)
2386   Если (ChangedDataTables == nullptr)
2388     Вызывает DataTable->HandleDataTableChanged()
2390   Иначе
2392     Вызывает ChangedDataTables->Add(DataTable)
```

<a id="sym-541838"></a>

## UOnlineHotfixManager::HotfixTableUpdate

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2397 · function

```
void UOnlineHotfixManager::HotfixTableUpdate(UObject * Asset,const FString & AssetPath,const FString & JsonData,TArray<FString> & ProblemStrings)
```

AST · строки 2397–2445

```
2399 Если (AssetPath.IsEmpty())
2401   Вызывает ProblemStrings.Add(TEXT("The table's path is empty. We cannot continue the hotfix."))
2402   Завершает вызов без значения
2404 Если (JsonData.IsEmpty())
2406   Вызывает ProblemStrings.Add(TEXT("The JSON data is empty. We cannot continue the hotfix."))
2407   Завершает вызов без значения
2411 Объявляет — UCurveTable* CurveTable = Cast<UCurveTable>(Asset);
2412 Объявляет — UDataTable* DataTable = Cast<UDataTable>(Asset);
2413 Объявляет — UCurveFloat* CurveFloat = Cast<UCurveFloat>(Asset);
2414 Объявляет — UCurveVector* CurveVector = Cast<UCurveVector>(Asset);
2415 Объявляет — UCurveLinearColor* CurveLinearColor = Cast<UCurveLinearColor>(Asset);
2416 Если (CurveTable != nullptr)
2418   Вызывает ProblemStrings.Append(CurveTable->CreateTableFromJSONString(JsonData))
2419   Вызывает UE_LOGF(LogHotfixManager, Log, "Curve table %ls updated.", *AssetPath)
2421 Иначе
2421   Если (DataTable != nullptr)
2423     Вызывает ProblemStrings.Append(DataTable->CreateTableFromJSONString(JsonData))
2424     Вызывает UE_LOGF(LogHotfixManager, Log, "Data table %ls updated.", *AssetPath)
2426   Иначе
2426     Если (CurveFloat != nullptr)
2428       Вызывает CurveFloat->ImportFromJSONString(JsonData, ProblemStrings)
2429       Вызывает UE_LOGF(LogHotfixManager, Log, "Curve float %ls updated.", *AssetPath)
2431     Иначе
2431       Если (CurveVector != nullptr)
2433         Вызывает CurveVector->ImportFromJSONString(JsonData, ProblemStrings)
2434         Вызывает UE_LOGF(LogHotfixManager, Log, "Curve vector %ls updated.", *AssetPath)
2436       Иначе
2436         Если (CurveLinearColor != nullptr)
2438           Вызывает CurveLinearColor->ImportFromJSONString(JsonData, ProblemStrings)
2439           Вызывает UE_LOGF(LogHotfixManager, Log, "Curve linear color %ls updated.", *AssetPath)
2441         Иначе
2443           Вызывает ProblemStrings.Add(TEXT("Unable to hotfix this asset type. Only DataTables, CurveTables and Curve data types are supported."))
```

<a id="sym-541839"></a>

## UOnlineHotfixManager::ShouldPerformHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2447 · function

```
bool UOnlineHotfixManager::ShouldPerformHotfix()
```

AST · строки 2447–2450

```
2449 Возвращает IsRunningGame() || IsRunningDedicatedServer() || IsRunningClientOnly()
```

<a id="sym-541840"></a>

## UOnlineHotfixManager::GetDedicatedServerPrefix

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2452 · function

```
FString UOnlineHotfixManager::GetDedicatedServerPrefix() const
```

Возвращает результат TEXT с аргументами "DedicatedServer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2452–2455

```
2454 Возвращает TEXT("DedicatedServer")
```

<a id="sym-541841"></a>

## UOnlineHotfixManager::ShouldHotfixAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2457 · function

```
bool UOnlineHotfixManager::ShouldHotfixAsset(const FString & AssetPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2457–2460

```
2459 Возвращает true
```

<a id="sym-541842"></a>

## UOnlineHotfixManager::GetWorld

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2462 · function

```
UWorld * UOnlineHotfixManager::GetWorld() const
```

AST · строки 2462–2474

```
2465 Если (OwnerWorld.IsValid())
2467   Возвращает OwnerWorld.Get()
2471 Объявляет — UGameViewportClient* ActiveViewport = GEngine ? GEngine->GameViewport.Get() : nullptr;
2472 Объявляет — UGameInstance* GameInstance = ActiveViewport ? ActiveViewport->GetGameInstance() : nullptr;
2473 Возвращает GameInstance ? GameInstance->GetWorld() : nullptr
```

<a id="sym-541843"></a>

## UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2476 · function

```
void UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets()
```

AST · строки 2476–2479

```
2478 Вызывает AssetsHotfixedFromIniFiles.RemoveAllSwap([](const UObject* Obj) { return !IsValid(Obj); })
```

<a id="sym-541844"></a>

## UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets::__anon95220f5a0902

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2478 · function

```
UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets::__anon95220f5a0902(const UObject* Obj)
```

Лямбда AST · строки 2478–2478

```
2478 Захват лямбды — []
2478 Возвращает !IsValid(Obj)
```

<a id="sym-541845"></a>

## UOnlineHotfixManager::HotfixDynamicBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2481 · function

```
void UOnlineHotfixManager::HotfixDynamicBranch(const FName & Tag,const FName & Branch,class FConfigModificationTracker * ModificationTracker)
```

AST · строки 2481–2545

```
2483 Объявляет — const FString HotfixBaseName = Tag.ToString() + Branch.ToString();
2484 Объявляет — const TArray<TPair<FString, FString>>* HotfixesForTag = DynamicHotfixContents.Find(*HotfixBaseName);
2486 Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "[DynamicHotfixContents] HotfixDynamicBranch: Searching for hotfix for base name: %ls. Result: %ls", *HotfixBaseName, HotfixesForTag ? TEXT("found") : TEXT("not found"))
2488 Объявляет — TArray<FName> AffectedPaths;
2489 Объявляет — const bool bCheckForNewHotfixes = IsHotfixOnLoadEnabled() && Branch == NAME_Game;
2491 Если (OnlineHotfixManagerCVars::bHotfixOnLoadIncludesOnDiskPluginInis && bCheckForNewHotfixes)
2495   Если (FConfigBranch* BranchToHotfix = GConfig->FindBranch(Branch, FString()))
2497     Перебор — for (const FConfigCommandStream* Layer : BranchToHotfix->DynamicLayers)
2499       Если (Layer && Layer->Tag == Tag && !Layer->IsEmpty())
2501         Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "HotfixDynamicBranch: searching for [AssetHotfix] entries in local config for plugin %ls", *Tag.ToString())
2503         Объявляет — const static FString AssetHotfixString = FString(TEXT("AssetHotfix"));
2504         Если (const FConfigCommandStreamSection* Section = Layer->Find(AssetHotfixString))
2506           Объявляет — TArray<FName> LocalPaths = AssetHotfixRegistry.ParseAndStoreHotfixEntries(Tag, *Section);
2507           Если (LocalPaths.Num() > 0)
2509             Вызывает UE_LOGF(LogHotfixManager, Log, "HotfixDynamicBranch: parsed %d [AssetHotfix] entries from local config for plugin %ls", LocalPaths.Num(), *Tag.ToString())
2510             Вызывает AffectedPaths.Append(MoveTemp(LocalPaths))
2518 Если (HotfixesForTag)
2520   Объявляет — FConfigBranch* BranchToHotfix = GConfig->FindBranch(Branch, FString());
2521   Перебор — for (const TPair<FString, FString>& HotfixFilenameAndContents : *HotfixesForTag)
2523     Вызывает UE_LOGF(LogHotfixManager, Log, "[DynamicHotfixContents] HotfixDynamicBranch: applying hotfix %ls for tag %ls on branch %ls", *HotfixFilenameAndContents.Key, *Tag.ToString(), *Branch.ToString())
2525     Если (BranchToHotfix && !BranchToHotfix->AddDynamicLayerStringToHierarchy(HotfixFilenameAndContents.Key, HotfixFilenameAndContents.Value, Tag, DynamicLayerPriority::Hotfix, ModificationTracker))
2527       Вызывает UE_LOGF(LogHotfixManager, Warning, "[DynamicHotfixContents] HotfixDynamicBranch: failed to apply hotfix")
2531     Если (bCheckForNewHotfixes)
2533       Вызывает AffectedPaths.Append(AssetHotfixRegistry.ParseAndStoreFromRawIniData(Tag, HotfixFilenameAndContents.Value))
2538 Если (AffectedPaths.Num() > 0)
2540   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2541     Вызывает ValidateHotfixableAssetClasses(AffectedPaths)
2543   Вызывает ApplyHotfixesToLoadedAssets(AffectedPaths)
```

<a id="sym-541846"></a>

## UOnlineHotfixManager::RemoveHotfixesFromDynamicBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2547 · function

```
void UOnlineHotfixManager::RemoveHotfixesFromDynamicBranch(const FName & Tag)
```

AST · строки 2547–2551

```
2549 Вызывает AssetHotfixRegistry.RemoveEntriesFromSource(Tag)
2550 Вызывает OnDynamicHotfixesRemoved(Tag)
```

<a id="sym-541847"></a>

## UOnlineHotfixManager::ReloadObjectsAffectedByConfigFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2553 · function

```
void UOnlineHotfixManager::ReloadObjectsAffectedByConfigFile(const FString & IniDataFileName,const FString & IniData,const FString & ConfigFilename,TArray<FString> & ReloadedClassesPathNames,bool bUseLoadConfig)
```

AST · строки 2553–2711

```
2555 Объявляет — TArray<UClass*> Classes;
2556 Объявляет — TArray<UObject*> PerObjectConfigObjects;
2557 Объявляет — int32 StartIndex = 0;
2558 Объявляет — int32 EndIndex = 0;
2559 Объявляет — TSet<FString> UpdatedSectionNames;
2561 Цикл с условием — while (StartIndex >= 0 && StartIndex < IniData.Len() && EndIndex >= StartIndex)
2564   Записывает в StartIndex значение IniData.Find(TEXT("["), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex)
2565   Если (StartIndex > -1)
2568     Записывает в EndIndex значение IniData.Find(TEXT("]"), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex)
2569     Если (EndIndex > StartIndex)
2574       Объявляет — const bool bStartsWithNewLine = (StartIndex == 0) || (IniData[StartIndex - 1] == TEXT('\n'));
2575       Если (!bStartsWithNewLine)
2577         Объявляет — bool bStartsInsideString = false;
2578         Цикл — for (int32 CharIdx = StartIndex - 1; CharIdx >= 0; CharIdx--)
2580           Объявляет — const bool bHasStringMarker = (IniData[CharIdx] == TEXT('"'));
2581           Если (bHasStringMarker)
2583             Записывает в bStartsInsideString значение true
2584             Выходит из ближайшего цикла или switch — break;
2587           Объявляет — const bool bHasNewLineMarker = (IniData[CharIdx] == TEXT('\n'));
2588           Если (bHasNewLineMarker)
2590             Выходит из ближайшего цикла или switch — break;
2594         Если (bStartsInsideString)
2596           Записывает в StartIndex значение EndIndex
2597           Переходит к следующей итерации — continue;
2601       Вызывает UpdatedSectionNames.Emplace(IniData.Mid(StartIndex + 1, EndIndex - StartIndex - 1))
2603       Объявляет — int32 PerObjectNameIndex = IniData.Find(TEXT(" "), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex);
2605       Объявляет — const TCHAR* AssetHotfixIniHACK = TEXT("[AssetHotfix]");
2606       Если (FCString::Strnicmp(*IniData + StartIndex, AssetHotfixIniHACK, FCString::Strlen(AssetHotfixIniHACK)) == 0)
2609         Выходит из ближайшего цикла или switch — break;
2613       Если (PerObjectNameIndex == -1 || PerObjectNameIndex > EndIndex)
2615         Объявляет — const TCHAR* ScriptHeader = TEXT("[/Script/");
2616         Объявляет — const TCHAR* GameHeader = TEXT("[/Game/");
2617         Если (FCString::Strnicmp(*IniData + StartIndex, ScriptHeader, FCString::Strlen(ScriptHeader)) == 0)
2619           Объявляет — const int32 ScriptSectionTag = 9;
2621           Объявляет — const FString PackageClassName = IniData.Mid(StartIndex + ScriptSectionTag, EndIndex - StartIndex - ScriptSectionTag);
2623           Объявляет — UClass* Class = FindObject<UClass>(nullptr, *PackageClassName, EFindObjectFlags::ExactClass);
2624           Если (Class)
2627             Вызывает Classes.Add(Class)
2628             Вызывает ReloadedClassesPathNames.AddUnique(Class->GetPathName())
2631         Иначе
2631           Если (FCString::Strnicmp(*IniData + StartIndex, GameHeader, FCString::Strlen(GameHeader)) == 0)
2633             Объявляет — const int32 GameSectionTag = 1;
2635             Объявляет — const FString PackageClassName = IniData.Mid(StartIndex + GameSectionTag, EndIndex - StartIndex - GameSectionTag);
2636             Объявляет — UBlueprintGeneratedClass* BPGeneratedClass = LoadObject<UBlueprintGeneratedClass>(nullptr, *PackageClassName);
2637             Если (BPGeneratedClass)
2640               Вызывает Classes.Add(BPGeneratedClass)
2641               Вызывает ReloadedClassesPathNames.AddUnique(BPGeneratedClass->GetPathName())
2646       Иначе
2648         Объявляет — const int32 ClassNameStart = PerObjectNameIndex + 1;
2649         Объявляет — const FString ClassName = IniData.Mid(ClassNameStart, EndIndex - ClassNameStart);
2652         Объявляет — UClass* ObjectClass = UClass::TryFindTypeSlow<UClass>(ClassName);
2654         Если (ObjectClass)
2656           Объявляет — const int32 Count = PerObjectNameIndex - StartIndex - 1;
2657           Объявляет — const FString PerObjectName = IniData.Mid(StartIndex + 1, Count);
2660           Объявляет — UObject* PerObject = StaticFindFirstObject(ObjectClass, *PerObjectName, EFindFirstObjectOptions::NativeFirst);
2661           Если (PerObject != nullptr)
2663             Вызывает PerObjectConfigObjects.Add(PerObject)
2664             Вызывает ReloadedClassesPathNames.AddUnique(ObjectClass->GetPathName())
2667         Иначе
2669           Вызывает UE_LOGF(LogHotfixManager, Warning, "Specified per-object class %ls was not found", *ClassName)
2672       Записывает в StartIndex значение EndIndex
2677 Объявляет — int32 NumObjectsReloaded = 0;
2678 Объявляет — const double StartTime = FPlatformTime::Seconds();
2680 Перебор — for (UClass* Class : Classes)
2682   Если (Class->HasAnyClassFlags(CLASS_Config))
2684     Объявляет — TArray<UObject*> Objects;
2685     Вызывает GetObjectsOfClass(Class, Objects, true, RF_NoFlags)
2686     Перебор — for (UObject* Object : Objects)
2688       Если (IsValid(Object))
2691         Вызывает UE_LOGF(LogHotfixManager, Verbose, "Reloading %ls", *Object->GetPathName())
2692         Операция — bUseLoadConfig ? Object->LoadConfig() : Object->ReloadConfig()
2693         Операция — NumObjectsReloaded++
2700 Перебор — for (UObject* ReloadObject : PerObjectConfigObjects)
2702   Вызывает UE_LOGF(LogHotfixManager, Verbose, "Reloading %ls", *ReloadObject->GetPathName())
2703   Операция — bUseLoadConfig ? ReloadObject->LoadConfig() : ReloadObject->ReloadConfig()
2704   Операция — NumObjectsReloaded++
2707 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().Broadcast(ConfigFilename, UpdatedSectionNames)
2709 Вызывает UE_LOGF(LogHotfixManager, Log, "Updating config from %ls took %f seconds and reloaded %d objects", *IniDataFileName, FPlatformTime::Seconds() - StartTime, NumObjectsReloaded)
```

<a id="sym-541848"></a>

## FHotfixManagerExec::Exec_Runtime

Plugins/Online/OnlineFramework/Source/Hotfix/Private/OnlineHotfixManager.cpp, строка 2718 · function

```
bool FHotfixManagerExec::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 2718–2804

```
2720 Если (FParse::Command(&Cmd, TEXT("HOTFIX")))
2722   Объявляет — UOnlineHotfixManager* HotfixManager = UOnlineHotfixManager::Get(InWorld);
2723   Если (HotfixManager != nullptr)
2725     Вызывает HotfixManager->StartHotfixProcess()
2727   Возвращает true
2729 Иначе
2729   Если (FParse::Command(&Cmd, TEXT("TESTHOTFIXSORT")))
2731     Объявляет — TArray<FCloudFileHeader> TestList;
2732     Объявляет — FCloudFileHeader Header;
2733     Записывает в Header.FileName значение TEXT("SomeRandom.ini")
2734     Вызывает TestList.Add(Header)
2735     Записывает в Header.FileName значение TEXT("DedicatedServerGame.ini")
2736     Вызывает TestList.Add(Header)
2737     Записывает в Header.FileName значение TEXT("pakchunk1-PS4_P.pak")
2738     Вызывает TestList.Add(Header)
2739     Записывает в Header.FileName значение TEXT("EN_Game.locres")
2740     Вызывает TestList.Add(Header)
2741     Записывает в Header.FileName значение TEXT("DefaultGame.ini")
2742     Вызывает TestList.Add(Header)
2743     Записывает в Header.FileName значение TEXT("Ver-1234_DefaultEngine.ini")
2744     Вызывает TestList.Add(Header)
2745     Записывает в Header.FileName значение TEXT("PS4_DefaultEngine.ini")
2746     Вызывает TestList.Add(Header)
2747     Записывает в Header.FileName значение TEXT("DefaultEngine.ini")
2748     Вызывает TestList.Add(Header)
2749     Записывает в Header.FileName значение TEXT("pakchunk0-PS4_P.pak")
2750     Вызывает TestList.Add(Header)
2751     Записывает в Header.FileName значение TEXT("PS4_DefaultGame.ini")
2752     Вызывает TestList.Add(Header)
2753     Записывает в Header.FileName значение TEXT("Ver-1234_PS4_DefaultGame.ini")
2754     Вызывает TestList.Add(Header)
2755     Записывает в Header.FileName значение TEXT("PS4_Ver-1234_DefaultGame.ini")
2756     Вызывает TestList.Add(Header)
2757     Записывает в Header.FileName значение TEXT("AnotherRandom.ini")
2758     Вызывает TestList.Add(Header)
2759     Записывает в Header.FileName значение TEXT("DedicatedServerEngine.ini")
2760     Вызывает TestList.Add(Header)
2761     Вызывает TestList.Sort<FHotfixFileSortPredicate>(FHotfixFileSortPredicate(TEXT("PS4_"), TEXT("DedicatedServer"), TEXT("Default"), HOTFIX_NO_CUSTOM_CONFIG))
2763     Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfixing sort is:")
2764     Перебор — for (const FCloudFileHeader& FileHeader : TestList)
2766       Вызывает UE_LOGF(LogHotfixManager, Log, "\t%ls", *FileHeader.FileName)
2769     Объявляет — TArray<FString> TestList2;
2770     Вызывает TestList2.Add(TEXT("SomeRandom.ini"))
2771     Вызывает TestList2.Add(TEXT("DefaultGame.ini"))
2772     Вызывает TestList2.Add(TEXT("PS4_DefaultEngine.ini"))
2773     Вызывает TestList2.Add(TEXT("DedicatedServerEngine.ini"))
2774     Вызывает TestList2.Add(TEXT("DedicatedServerGame.ini"))
2775     Вызывает TestList2.Add(TEXT("DefaultEngine.ini"))
2776     Вызывает TestList2.Add(TEXT("PS4_DefaultGame.ini"))
2777     Вызывает TestList2.Add(TEXT("AnotherRandom.ini"))
2778     Вызывает TestList2.Sort<FHotfixFileSortPredicate>(FHotfixFileSortPredicate(TEXT("PS4_"), TEXT("DedicatedServer"), TEXT("Default"), HOTFIX_NO_CUSTOM_CONFIG))
2780     Вызывает UE_LOGF(LogHotfixManager, Log, "Hotfixing PAK INI file sort is:")
2781     Перебор — for (const FString& IniName : TestList2)
2783       Вызывает UE_LOGF(LogHotfixManager, Log, "\t%ls", *IniName)
2785     Возвращает true
2787   Иначе
2787     Если (FParse::Command(&Cmd, TEXT("LOGHOTFIXASSETLIST")))
2789       Если (UOnlineHotfixManager* HotfixManager = UOnlineHotfixManager::Get(InWorld))
2791         Объявляет — int32 CurrentAsset = 0;
2792         Объявляет — const int32 AssetCount = HotfixManager->AssetsHotfixedFromIniFiles.Num();
2793         Вызывает UE_LOGF(LogHotfixManager, Log, "Logging contetents of AssetsHotfixedFromIniFiles. Asset count: %d", AssetCount)
2794         Перебор — for (const TObjectPtr<UObject>& ObjPtr : HotfixManager->AssetsHotfixedFromIniFiles)
2796           Операция — ++CurrentAsset
2797           Вызывает UE_LOGF(LogHotfixManager, Log, "\t[%d/%d]: %ls", CurrentAsset, AssetCount, *GetPathNameSafe(ObjPtr.Get()))
2799         Вызывает UE_LOGF(LogHotfixManager, Log, "Logging complete.")
2801       Возвращает true
2803 Возвращает false
```

<a id="sym-541849"></a>

## FLoadingScreenConfig::CheckForHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 36 · function

```
bool FLoadingScreenConfig::CheckForHotfixes()
```

AST · строки 36–44

```
38 Ветка препроцессора — #if UE_BUILD_SHIPPING
39   Возвращает true
40   Ветка препроцессора — #else
41     Объявляет — static bool bCheckHotfixes = !FParse::Param(FCommandLine::Get(), TEXT("SkipHotfixCheck"));
42     Возвращает bCheckHotfixes
```

<a id="sym-541850"></a>

## FLoadingScreenConfig::ShouldBlockOnInitialLoad

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 47 · function

```
bool FLoadingScreenConfig::ShouldBlockOnInitialLoad()
```

AST · строки 47–47

```
47 Возвращает (FPlatformProperties::IsServerOnly() || true)
```

<a id="sym-541851"></a>

## FLoadingScreenConfig::CanPreloadMapAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 50 · function

```
bool FLoadingScreenConfig::CanPreloadMapAssets()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-541852"></a>

## FLoadingScreenConfig::FLoadingScreenConfig

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 53 · function

```
FLoadingScreenConfig::FLoadingScreenConfig()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-541853"></a>

## UUpdateManager::UUpdateManager

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 56 · function

```
UUpdateManager::UUpdateManager()
```

AST · строки 56–83

```
57 Инициализирует — : UpdateCheckStartDelay(0.2f) , UpdateCheckCachedResponseDelay(0.1f) , HotfixCheckCompleteDelay(0.1f) , UpdateCheckCompleteDelay(0.5f) , HotfixAvailabilityCheckCompleteDelay(0.1f) , UpdateCheckAvailabilityCompleteDelay(0.1f) , AppSuspendedUpdateCheckTimeSeconds(600) , bInitialUpdateFinished(false) , bCheckHotfixAvailabilityOnly(false) , CurrentUpdateState(EUpdateState::UpdateIdle) , WorstNumFilesPendingLoadViewed(0) , LastPatchCheckResult(EInstallBundleManagerPatchCheckResult::PatchCheckFailure) , LastHotfixResult(EHotfixResult::Failed) , LoadStartTime(0.0) , UpdateStateEnum(nullptr) , UpdateCompletionEnum(nullptr)
74 Записывает в LastUpdateCheck[0] значение LastUpdateCheck[1] = FDateTime(0)
75 Записывает в LastCompletionResult[0] значение LastCompletionResult[1] = EUpdateCompletionStatus::UpdateUnknown
76 Если (!HasAnyFlags(RF_ClassDefaultObject))
78   Записывает в UpdateStateEnum значение StaticEnum<EUpdateState>()
79   Записывает в UpdateCompletionEnum значение StaticEnum<EUpdateCompletionStatus>()
81   Вызывает RegisterDelegates()
```

<a id="sym-541854"></a>

## UUpdateManager::~UUpdateManager

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 85 · function

```
UUpdateManager::~UUpdateManager()
```

Передаёт управление UnregisterDelegates без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает UnregisterDelegates()
```

<a id="sym-541855"></a>

## UUpdateManager::SetPending

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 90 · function

```
void UUpdateManager::SetPending()
```

AST · строки 90–96

```
92 Если (ChecksEnabled())
94   Записывает в CurrentUpdateState значение EUpdateState::UpdatePending
```

<a id="sym-541856"></a>

## UUpdateManager::RegisterStatsCollector

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 98 · function

```
void UUpdateManager::RegisterStatsCollector(const TSharedPtr<IUpdateManagerStatsCollector> & InStatsCollector)
```

Выполняет присваивание StatsCollector из InStatsCollector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 98–101

```
100 Записывает в StatsCollector значение InStatsCollector
```

<a id="sym-541857"></a>

## UUpdateManager::Reset

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 103 · function

```
void UUpdateManager::Reset()
```

AST · строки 103–107

```
105 Записывает в LastUpdateCheck[0] значение LastUpdateCheck[1] = FDateTime(0)
106 Вызывает SetUpdateState(EUpdateState::UpdatePending)
```

<a id="sym-541858"></a>

## UUpdateManager::StartCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 109 · function

```
void UUpdateManager::StartCheck(bool bInCheckHotfixOnly)
```

Передаёт управление StartCheckInternal с аргументами bInCheckHotfixOnly. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает StartCheckInternal(bInCheckHotfixOnly)
```

<a id="sym-541859"></a>

## UUpdateManager::StartUpdateCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 114 · function

```
void UUpdateManager::StartUpdateCheck(const FString & ContextName)
```

AST · строки 114–117

```
116 Вызывает StartUpdateCheckInternal(GetContextDefinition(ContextName))
```

<a id="sym-541860"></a>

## UUpdateManager::StartCheckInternal

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 119 · function

```
UUpdateManager::EUpdateStartResult UUpdateManager::StartCheckInternal(bool bInCheckHotfixOnly)
```

AST · строки 119–125

```
121 Объявляет — FUpdateContextDefinition AdhocDefinition;
122 Записывает в AdhocDefinition.Name значение TEXT("Adhoc")
123 Записывает в AdhocDefinition.bCheckAvailabilityOnly значение bInCheckHotfixOnly
124 Возвращает StartUpdateCheckInternal(AdhocDefinition)
```

<a id="sym-541861"></a>

## UUpdateManager::StartUpdateCheckInternal

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 127 · function

```
UUpdateManager::EUpdateStartResult UUpdateManager::StartUpdateCheckInternal(const FUpdateContextDefinition & ContextDefinition)
```

AST · строки 127–226

```
129 Объявляет — EUpdateStartResult Result = EUpdateStartResult::None;
131 Вызывает UE_LOGF(LogHotfixManager, Log, "Starting update check using context \"%ls\"", *ContextDefinition.Name)
133 Если (!ChecksEnabled() || !ContextDefinition.bEnabled)
135   Вызывает UE_LOGF(LogHotfixManager, Display, "Update checks disabled!")
136   Записывает в bInitialUpdateFinished значение true
138   Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
140     Вызывает StrongStatsCollector->OnCheckStarted({ .ContextName = ContextDefinition.Name, .bEnabled = false })
146   Вызывает SetUpdateState(EUpdateState::UpdatePending)
148   Объявляет — auto StartDelegate = [this]() { CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NoChange); };
153   Вызывает DelayResponse(StartDelegate, 0.1f)
154   Возвращает Result
157 Если (!StartCheckInternalTimerHandle.IsValid() && (CurrentUpdateState == EUpdateState::UpdateIdle || CurrentUpdateState == EUpdateState::UpdatePending || CurrentUpdateState == EUpdateState::UpdateComplete))
162   Записывает в bCheckHotfixAvailabilityOnly значение ContextDefinition.bCheckAvailabilityOnly
163   Записывает в bCurrentUpdatePatchCheckEnabled значение ContextDefinition.bPatchCheckEnabled
166   Вызывает SetUpdateState(EUpdateState::UpdatePending)
168   Объявляет — const EUpdateCompletionStatus LastResult = LastCompletionResult[bCheckHotfixAvailabilityOnly];
169   Объявляет — const FTimespan DeltaTime = FDateTime::UtcNow() - LastUpdateCheck[bCheckHotfixAvailabilityOnly];
171   Объявляет — const bool bForceCheck = LastResult == EUpdateCompletionStatus::UpdateUnknown || LastResult == EUpdateCompletionStatus::UpdateFailure_PatchCheck || LastResult == EUpdateCompletionStatus::UpdateFailure_HotfixCheck || LastResult == EUpdateCompletionStatus::UpdateFailure_NotLoggedIn;
176   Объявляет — const double CacheTimer = CVarUpdateManagerCacheTimeoutSeconds.GetValueOnGameThread();
177   Объявляет — const double TimeSinceCheck = DeltaTime.GetTotalSeconds();
178   Если (bForceCheck || TimeSinceCheck >= CacheTimer || UOnlineHotfixManager::bAlwaysReapplyHotfixes)
180     Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
182       Вызывает StrongStatsCollector->OnCheckStarted({ .ContextName = ContextDefinition.Name, .bCheckAvailabilityOnly = ContextDefinition.bCheckAvailabilityOnly })
187     Объявляет — auto StartDelegate = [this]() { // Check for a patch first, then hotfix application StartPatchCheck(); StartCheckInternalTimerHandle.Reset(); };
195     Записывает в StartCheckInternalTimerHandle значение DelayResponse(StartDelegate, UpdateCheckStartDelay)
196     Записывает в Result значение EUpdateStartResult::UpdateStarted
198   Иначе
200     Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
202       Вызывает StrongStatsCollector->OnCheckStarted({ .ContextName = ContextDefinition.Name, .bCheckAvailabilityOnly = ContextDefinition.bCheckAvailabilityOnly, .bCachedResponse = true, .CacheExpiration = CacheTimer - TimeSinceCheck })
209     Вызывает UE_LOGF(LogHotfixManager, Display, "Returning cached update result %d. Cache timeout in %.2f/%.2f seconds.", (int32)LastResult, CacheTimer - TimeSinceCheck, CacheTimer)
210     Объявляет — auto StartDelegate = [this, LastResult]() { CheckComplete(LastResult, false); StartCheckInternalTimerHandle.Reset(); };
216     Записывает в StartCheckInternalTimerHandle значение DelayResponse(StartDelegate, UpdateCheckCachedResponseDelay)
217     Записывает в Result значение EUpdateStartResult::UpdateCached
220 Иначе
222   Вызывает UE_LOGF(LogHotfixManager, Display, "Update already in progress")
225 Возвращает Result
```

<a id="sym-541862"></a>

## UUpdateManager::StartUpdateCheckInternal::__anon35172e460102

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 149 · function

```
UUpdateManager::StartUpdateCheckInternal::__anon35172e460102()
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NoChange)
```

<a id="sym-541863"></a>

## UUpdateManager::StartUpdateCheckInternal::__anon35172e460202

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 188 · function

```
UUpdateManager::StartUpdateCheckInternal::__anon35172e460202()
```

Лямбда AST · строки 188–192

```
187 Захват лямбды — [this]
190 Вызывает StartPatchCheck()
191 Вызывает StartCheckInternalTimerHandle.Reset()
```

<a id="sym-541864"></a>

## UUpdateManager::StartUpdateCheckInternal::__anon35172e460302

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 211 · function

```
UUpdateManager::StartUpdateCheckInternal::__anon35172e460302()
```

Лямбда AST · строки 211–214

```
210 Захват лямбды — [this, LastResult]
212 Вызывает CheckComplete(LastResult, false)
213 Вызывает StartCheckInternalTimerHandle.Reset()
```

<a id="sym-541865"></a>

## UUpdateManager::CheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 228 · function

```
void UUpdateManager::CheckComplete(EUpdateCompletionStatus Result,bool bUpdateTimestamp)
```

AST · строки 228–291

```
230 Вызывает UE_LOGF(LogHotfixManager, Display, "CheckComplete %ls", UpdateCompletionEnum ? *UpdateCompletionEnum->GetNameStringByValue((int64)Result) : TEXT("Invalid"))
232 Объявляет — UGameInstance* GameInstance = GetGameInstance();
233 Объявляет — bool bIsServer = GameInstance ? GameInstance->IsDedicatedServerInstance() : false;
235 Ветка препроцессора — #if !UE_BUILD_SHIPPING
236   Объявляет — int32 DbgVal = CVarDebugUpdateManager.GetValueOnGameThread();
237   Если (DbgVal >= 0 && DbgVal <= (int32)EUpdateCompletionStatus::UpdateFailure_NotLoggedIn)
239     Записывает в Result значение (EUpdateCompletionStatus)DbgVal
240     Вызывает UE_LOGF(LogHotfixManager, Display, "CheckComplete OVERRIDE! %ls", UpdateCompletionEnum ? *UpdateCompletionEnum->GetNameStringByValue((int64)Result) : TEXT("Invalid"))
244 Записывает в LastCompletionResult[bCheckHotfixAvailabilityOnly] значение Result
246 Объявляет — const bool bSuccessResult = (Result == EUpdateCompletionStatus::UpdateSuccess || Result == EUpdateCompletionStatus::UpdateSuccess_NoChange || Result == EUpdateCompletionStatus::UpdateSuccess_NeedsReload || Result == EUpdateCompletionStatus::UpdateSuccess_NeedsRelaunch);
251 Если (bUpdateTimestamp && bSuccessResult)
253   Записывает в LastUpdateCheck[bCheckHotfixAvailabilityOnly] значение FDateTime::UtcNow()
256 Объявляет — auto CompletionDelegate = [this, Result, bUpdateTimestamp]() { UE_LOGF(LogHotfixManager, Display, "External CheckComplete %ls", UpdateCompletionEnum ? *UpdateCompletionEnum->GetNameStringByValue((int64)Result) : TEXT("Invalid")); if (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin()) { StrongStatsCollector->OnCheckComplete(Result); } if (!bInitialUpdateFinished) { // Prime the state so that the first "after login" check will occur bInitialUpdateFinished = true; SetUpdateState(EUpdateState::UpdatePending); } else { SetUpdateState(EUpdateState::UpdateComplete); } EUpdateCompletionStatus FinalResult = Result; if (Result == EUpdateCompletionStatus::UpdateSuccess && !bCheckHotfixAvailabilityOnly && !bUpdateTimestamp) { // if this is a cached value, and we are not checking availability only, we should return NoChange, // As we have already applied this hotfix. FinalResult = EUpdateCompletionStatus::UpdateSuccess_NoChange; } bCheckHotfixAvailabilityOnly = false; bCurrentUpdatePatchCheckEnabled = true; OnUpdateCheckComplete().Broadcast(FinalResult); };
290 Вызывает DelayResponse(CompletionDelegate, bCheckHotfixAvailabilityOnly ? UpdateCheckAvailabilityCompleteDelay : UpdateCheckCompleteDelay)
```

<a id="sym-541866"></a>

## UUpdateManager::CheckComplete::__anon35172e460402

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 257 · function

```
UUpdateManager::CheckComplete::__anon35172e460402()
```

Лямбда AST · строки 257–287

```
256 Захват лямбды — [this, Result, bUpdateTimestamp]
258 Вызывает UE_LOGF(LogHotfixManager, Display, "External CheckComplete %ls", UpdateCompletionEnum ? *UpdateCompletionEnum->GetNameStringByValue((int64)Result) : TEXT("Invalid"))
259 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
261   Вызывает StrongStatsCollector->OnCheckComplete(Result)
264 Если (!bInitialUpdateFinished)
267   Записывает в bInitialUpdateFinished значение true
268   Вызывает SetUpdateState(EUpdateState::UpdatePending)
270 Иначе
272   Вызывает SetUpdateState(EUpdateState::UpdateComplete)
275 Объявляет — EUpdateCompletionStatus FinalResult = Result;
276 Если (Result == EUpdateCompletionStatus::UpdateSuccess && !bCheckHotfixAvailabilityOnly && !bUpdateTimestamp)
280   Записывает в FinalResult значение EUpdateCompletionStatus::UpdateSuccess_NoChange
283 Записывает в bCheckHotfixAvailabilityOnly значение false
284 Записывает в bCurrentUpdatePatchCheckEnabled значение true
286 Вызывает OnUpdateCheckComplete().Broadcast(FinalResult)
```

<a id="sym-541867"></a>

## GetUniqueTag

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 293 · function

```
FName GetUniqueTag(UUpdateManager * UpdateManager)
```

AST · строки 293–296

```
295 Возвращает FName(*FString::Printf(TEXT("Tag_%u_%s"), UpdateManager->GetUniqueID(), *UpdateManager->GetName()))
```

<a id="sym-541868"></a>

## UUpdateManager::StartPatchCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 298 · function

```
void UUpdateManager::StartPatchCheck()
```

AST · строки 298–331

```
300 Вызывает ensure(ChecksEnabled())
301 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
303   Вызывает StrongStatsCollector->OnCheckStep_PatchCheckStarted()
306 Вызывает SetUpdateState(EUpdateState::CheckingForPatch)
307 Объявляет — UGameInstance* GameInstance = GetGameInstance();
308 Если ((GameInstance && GameInstance->IsDedicatedServerInstance()) || !bCurrentUpdatePatchCheckEnabled)
310   Вызывает PatchCheckComplete(EPatchCheckResult::NoPatchRequired)
311   Завершает вызов без значения
314 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleMan = IInstallBundleManager::GetPlatformInstallBundleManager();
315 Если (InstallBundleMan && !InstallBundleMan->IsNullInterface())
317   Вызывает InstallBundleMan->PatchCheckCompleteDelegate.AddUObject(this, &UUpdateManager::InstallBundlePatchCheckComplete)
318   Вызывает InstallBundleMan->AddEnvironmentWantsPatchCheckBackCompatDelegate( GetUniqueTag(this), FEnvironmentWantsPatchCheck::CreateUObject(this, &UUpdateManager::EnvironmentWantsPatchCheck))
321   Вызывает InstallBundleMan->StartPatchCheck()
323 Иначе
325   Вызывает FPatchCheck::Get().GetOnComplete().AddUObject(this, &UUpdateManager::PatchCheckComplete)
326   Вызывает FPatchCheck::Get().AddEnvironmentWantsPatchCheckBackCompatDelegate( GetUniqueTag(this), FEnvironmentWantsPatchCheck::CreateUObject(this, &UUpdateManager::EnvironmentWantsPatchCheck))
329   Вызывает FPatchCheck::Get().StartPatchCheck()
```

<a id="sym-541869"></a>

## UUpdateManager::ChecksEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 333 · function

```
bool UUpdateManager::ChecksEnabled() const
```

Возвращает результат применения оператора ! к GIsEditor.

AST · строки 333–336

```
335 Возвращает !GIsEditor
```

<a id="sym-541870"></a>

## UUpdateManager::EnvironmentWantsPatchCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 338 · function

```
bool UUpdateManager::EnvironmentWantsPatchCheck() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 338–341

```
340 Возвращает false
```

<a id="sym-541871"></a>

## ToInstallBundleManagerPatchCheckResult

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 343 · function

```
EInstallBundleManagerPatchCheckResult ToInstallBundleManagerPatchCheckResult(EPatchCheckResult InResult)
```

AST · строки 343–372

```
347 Объявляет — EInstallBundleManagerPatchCheckResult OutResult = EInstallBundleManagerPatchCheckResult::PatchCheckFailure;
348 Выбор ветви — switch (InResult)
350   Ветка EPatchCheckResult::NoPatchRequired
351     Записывает в OutResult значение EInstallBundleManagerPatchCheckResult::NoPatchRequired
352     Выходит из ближайшего цикла или switch — break;
353   Ветка EPatchCheckResult::PatchRequired
354     Записывает в OutResult значение EInstallBundleManagerPatchCheckResult::ClientPatchRequired
355     Выходит из ближайшего цикла или switch — break;
356   Ветка EPatchCheckResult::NoLoggedInUser
357     Записывает в OutResult значение EInstallBundleManagerPatchCheckResult::NoLoggedInUser
358     Выходит из ближайшего цикла или switch — break;
359   Ветка EPatchCheckResult::PatchCheckFailure
360     Записывает в OutResult значение EInstallBundleManagerPatchCheckResult::PatchCheckFailure
361     Выходит из ближайшего цикла или switch — break;
362   Ветка default
363     Вызывает ensureAlwaysMsgf(false, TEXT("Unknown EPatchCheckResult"))
364     Записывает в OutResult значение EInstallBundleManagerPatchCheckResult::PatchCheckFailure
365     Выходит из ближайшего цикла или switch — break;
369 Операция — static_assert(InstallBundleUtil::CastToUnderlying(EPatchCheckResult::Count) == 4, "");
371 Возвращает OutResult
```

<a id="sym-541872"></a>

## UUpdateManager::PatchCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 374 · function

```
void UUpdateManager::PatchCheckComplete(EPatchCheckResult PatchResult)
```

AST · строки 374–380

```
376 Вызывает FPatchCheck::Get().GetOnComplete().RemoveAll(this)
377 Вызывает FPatchCheck::Get().RemoveEnvironmentWantsPatchCheckBackCompatDelegate(GetUniqueTag(this))
379 Вызывает InstallBundlePatchCheckComplete(ToInstallBundleManagerPatchCheckResult(PatchResult))
```

<a id="sym-541873"></a>

## UUpdateManager::InstallBundlePatchCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 382 · function

```
void UUpdateManager::InstallBundlePatchCheckComplete(EInstallBundleManagerPatchCheckResult PatchResult)
```

AST · строки 382–415

```
384 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
386   Вызывает StrongStatsCollector->OnCheckStep_PatchCheckComplete(PatchResult)
389 Объявляет — TSharedPtr<IInstallBundleManager> InstallBundleMan = IInstallBundleManager::GetPlatformInstallBundleManager();
390 Если (InstallBundleMan && !InstallBundleMan->IsNullInterface())
392   Вызывает InstallBundleMan->RemoveEnvironmentWantsPatchCheckBackCompatDelegate(GetUniqueTag(this))
394 Вызывает IInstallBundleManager::PatchCheckCompleteDelegate.RemoveAll(this)
396 Записывает в LastPatchCheckResult значение PatchResult
398 Если (PatchResult == EInstallBundleManagerPatchCheckResult::NoPatchRequired)
400   Вызывает StartHotfixCheck()
402 Иначе
402   Если (PatchResult == EInstallBundleManagerPatchCheckResult::NoLoggedInUser)
404     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateFailure_NotLoggedIn)
406   Иначе
408     Вызывает ensure(PatchResult == EInstallBundleManagerPatchCheckResult::PatchCheckFailure || PatchResult == EInstallBundleManagerPatchCheckResult::ClientPatchRequired || PatchResult == EInstallBundleManagerPatchCheckResult::ContentPatchRequired)
413     Вызывает StartInitialPreload()
```

<a id="sym-541874"></a>

## UUpdateManager::StartHotfixCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 417 · function

```
void UUpdateManager::StartHotfixCheck()
```

AST · строки 417–453

```
419 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
421   Вызывает StrongStatsCollector->OnCheckStep_HotfixCheckStarted()
424 Если (bCheckHotfixAvailabilityOnly)
427   Вызывает StartHotfixAvailabilityCheck()
429 Иначе
431   Вызывает SetUpdateState(EUpdateState::CheckingForHotfix)
433   Объявляет — UOnlineHotfixManager* HotfixManager = GetHotfixManager<UOnlineHotfixManager>();
435   Если (FLoadingScreenConfig::CheckForHotfixes())
437     Записывает в HotfixProgressDelegateHandle значение HotfixManager->AddOnHotfixProgressDelegate_Handle(FOnHotfixProgressDelegate::CreateUObject(this, &ThisClass::OnHotfixProgress))
438     Записывает в HotfixProcessedFileDelegateHandle значение HotfixManager->AddOnHotfixProcessedFileDelegate_Handle(FOnHotfixProcessedFileDelegate::CreateUObject(this, &ThisClass::OnHotfixProcessedFile))
439     Записывает в HotfixCompleteDelegateHandle значение HotfixManager->AddOnHotfixCompleteDelegate_Handle(FOnHotfixCompleteDelegate::CreateUObject(this, &ThisClass::OnHotfixCheckComplete))
441     Вызывает HotfixManager->StartHotfixProcess()
443   Иначе
445     Если (HotfixManager)
447       Вызывает HotfixManager->OnHotfixProcessSkipped()
450     Вызывает OnHotfixCheckComplete(EHotfixResult::SuccessNoChange)
```

<a id="sym-541875"></a>

## UUpdateManager::OnHotfixProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 455 · function

```
void UUpdateManager::OnHotfixProgress(uint32 NumDownloaded,uint32 TotalFiles,uint64 NumBytes,uint64 TotalBytes)
```

AST с фрагментами · строки 455–459

```
457 Вызывает UE_LOG(LogHotfixManager, VeryVerbose, TEXT("OnHotfixProgress %d/%d [%" UINT64_FMT "/%" UINT64_FMT "]"), NumDownloaded, TotalFiles, NumBytes, TotalBytes)
458 Вызывает OnUpdateHotfixProgress().Broadcast(NumDownloaded, TotalFiles, NumBytes, TotalBytes)
```

<a id="sym-541876"></a>

## UUpdateManager::OnHotfixProcessedFile

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 461 · function

```
void UUpdateManager::OnHotfixProcessedFile(const FString & FriendlyName,const FString & CachedName)
```

AST · строки 461–465

```
463 Вызывает UE_LOGF(LogHotfixManager, VeryVerbose, "OnHotfixProcessedFile %ls", *FriendlyName)
464 Вызывает OnUpdateHotfixProcessedFile().Broadcast(FriendlyName, CachedName)
```

<a id="sym-541877"></a>

## UUpdateManager::OnHotfixCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 467 · function

```
void UUpdateManager::OnHotfixCheckComplete(EHotfixResult Result)
```

AST · строки 467–493

```
469 Вызывает UE_LOGF(LogHotfixManager, Display, "OnHotfixCheckComplete %d", (int32)Result)
471 Если (auto HotfixManager = GetHotfixManager<UOnlineHotfixManager>())
473   Вызывает HotfixManager->ClearOnHotfixProgressDelegate_Handle(HotfixProgressDelegateHandle)
474   Вызывает HotfixManager->ClearOnHotfixProcessedFileDelegate_Handle(HotfixProcessedFileDelegateHandle)
475   Вызывает HotfixManager->ClearOnHotfixCompleteDelegate_Handle(HotfixCompleteDelegateHandle)
478 Записывает в LastHotfixResult значение Result
480 Объявляет — auto CompletionDelegate = [this, Result]() { if (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin()) { StrongStatsCollector->OnCheckStep_HotfixCheckComplete(Result); } // Always preload data StartInitialPreload(); };
492 Вызывает DelayResponse(CompletionDelegate, HotfixCheckCompleteDelay)
```

<a id="sym-541878"></a>

## UUpdateManager::OnHotfixCheckComplete::__anon35172e460502

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 481 · function

```
UUpdateManager::OnHotfixCheckComplete::__anon35172e460502()
```

Лямбда AST · строки 481–489

```
480 Захват лямбды — [this, Result]
482 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
484   Вызывает StrongStatsCollector->OnCheckStep_HotfixCheckComplete(Result)
488 Вызывает StartInitialPreload()
```

<a id="sym-541879"></a>

## UUpdateManager::StartHotfixAvailabilityCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 495 · function

```
void UUpdateManager::StartHotfixAvailabilityCheck()
```

AST · строки 495–511

```
497 Вызывает SetUpdateState(EUpdateState::CheckingForHotfix)
499 Если (FLoadingScreenConfig::CheckForHotfixes())
501   Объявляет — UOnlineHotfixManager* HotfixManager = GetHotfixManager<UOnlineHotfixManager>();
503   Объявляет — FOnHotfixAvailableComplete CompletionDelegate;
504   Вызывает CompletionDelegate.BindUObject(this, &ThisClass::HotfixAvailabilityCheckComplete)
505   Вызывает HotfixManager->CheckAvailability(CompletionDelegate)
507 Иначе
509   Вызывает OnHotfixCheckComplete(EHotfixResult::SuccessNoChange)
```

<a id="sym-541880"></a>

## UUpdateManager::HotfixAvailabilityCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 513 · function

```
void UUpdateManager::HotfixAvailabilityCheckComplete(EHotfixResult Result)
```

AST · строки 513–545

```
515 Вызывает UE_LOGF(LogHotfixManager, Display, "HotfixAvailabilityCheckComplete %d", (int32)Result)
517 Объявляет — auto CompletionDelegate = [this, Result]() { UE_LOGF(LogHotfixManager, Display, "External HotfixAvailabilityCheckComplete %d", (int32)Result); if (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin()) { StrongStatsCollector->OnCheckStep_HotfixCheckComplete(Result); } switch (Result) { case EHotfixResult::Success: CheckComplete(EUpdateCompletionStatus::UpdateSuccess); break; case EHotfixResult::SuccessNoChange: CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NoChange); break; case EHotfixResult::Failed: CheckComplete(EUpdateCompletionStatus::UpdateFailure_HotfixCheck); break; default: ensure(0 && "No other result codes should reach here!"); CheckComplete(EUpdateCompletionStatus::UpdateFailure_HotfixCheck); break; } };
544 Вызывает DelayResponse(CompletionDelegate, HotfixAvailabilityCheckCompleteDelay)
```

<a id="sym-541881"></a>

## UUpdateManager::HotfixAvailabilityCheckComplete::__anon35172e460602

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 518 · function

```
UUpdateManager::HotfixAvailabilityCheckComplete::__anon35172e460602()
```

Лямбда AST · строки 518–541

```
517 Захват лямбды — [this, Result]
519 Вызывает UE_LOGF(LogHotfixManager, Display, "External HotfixAvailabilityCheckComplete %d", (int32)Result)
520 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
522   Вызывает StrongStatsCollector->OnCheckStep_HotfixCheckComplete(Result)
525 Выбор ветви — switch (Result)
527   Ветка EHotfixResult::Success
528     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess)
529     Выходит из ближайшего цикла или switch — break;
530   Ветка EHotfixResult::SuccessNoChange
531     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NoChange)
532     Выходит из ближайшего цикла или switch — break;
533   Ветка EHotfixResult::Failed
534     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateFailure_HotfixCheck)
535     Выходит из ближайшего цикла или switch — break;
536   Ветка default
537     Вызывает ensure(0 && "No other result codes should reach here!")
538     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateFailure_HotfixCheck)
539     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-541882"></a>

## UUpdateManager::StartInitialPreload

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 547 · function

```
void UUpdateManager::StartInitialPreload()
```

AST · строки 547–564

```
549 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
551   Вызывает StrongStatsCollector->OnCheckStep_InitialPreloadStarted()
554 Вызывает SetUpdateState(EUpdateState::WaitingOnInitialLoad)
557 Объявляет — FTSTicker& Ticker = FTSTicker::GetCoreTicker();
558 Объявляет — FTickerDelegate TickDelegate = FTickerDelegate::CreateUObject(this, &ThisClass::Tick);
559 Вызывает ensure(!TickerHandle.IsValid())
560 Записывает в TickerHandle значение Ticker.AddTicker(TickDelegate, 0.0f)
562 Записывает в LoadStartTime значение FPlatformTime::Seconds()
563 Записывает в WorstNumFilesPendingLoadViewed значение GetNumAsyncPackages()
```

<a id="sym-541883"></a>

## UUpdateManager::InitialPreloadComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 566 · function

```
void UUpdateManager::InitialPreloadComplete()
```

AST · строки 566–610

```
568 Если (TSharedPtr<IUpdateManagerStatsCollector> StrongStatsCollector = StatsCollector.Pin())
570   Вызывает StrongStatsCollector->OnCheckStep_InitialPreloadComplete()
573 Вызывает SetUpdateState(EUpdateState::InitialLoadComplete)
575 Если (LastPatchCheckResult == EInstallBundleManagerPatchCheckResult::PatchCheckFailure)
577   Вызывает CheckComplete(EUpdateCompletionStatus::UpdateFailure_PatchCheck)
579 Иначе
579   Если (LastPatchCheckResult == EInstallBundleManagerPatchCheckResult::ClientPatchRequired)
581     Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NeedsPatch)
583   Иначе
583     Если (LastPatchCheckResult == EInstallBundleManagerPatchCheckResult::ContentPatchRequired)
585       Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NeedsRelaunch)
587     Иначе
589       Вызывает ensure(LastPatchCheckResult == EInstallBundleManagerPatchCheckResult::NoPatchRequired)
591       Выбор ветви — switch (LastHotfixResult)
593         Ветка EHotfixResult::Success
594           Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess)
595           Выходит из ближайшего цикла или switch — break;
596         Ветка EHotfixResult::SuccessNoChange
597           Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NoChange)
598           Выходит из ближайшего цикла или switch — break;
599         Ветка EHotfixResult::Failed
600           Вызывает CheckComplete(EUpdateCompletionStatus::UpdateFailure_HotfixCheck)
601           Выходит из ближайшего цикла или switch — break;
602         Ветка EHotfixResult::SuccessNeedsRelaunch
603           Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NeedsRelaunch)
604           Выходит из ближайшего цикла или switch — break;
605         Ветка EHotfixResult::SuccessNeedsReload
606           Вызывает CheckComplete(EUpdateCompletionStatus::UpdateSuccess_NeedsReload)
607           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-541884"></a>

## UUpdateManager::SetUpdateState

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 612 · function

```
void UUpdateManager::SetUpdateState(EUpdateState NewState)
```

AST с фрагментами · строки 612–635

```
614 Если (CurrentUpdateState != NewState)
616   Объявляет — FString OldStateStr = UpdateStateEnum ? *UpdateStateEnum->GetNameStringByValue((int64)CurrentUpdateState) : TEXT("Invalid");
617   Объявляет — FString NewStateStr = UpdateStateEnum ? *UpdateStateEnum->GetNameStringByValue((int64)NewState) : TEXT("Invalid");
619   Ветка препроцессора — #if CSV_PROFILER_STATS || MISCTRACE_ENABLED
621     Если (CurrentUpdateState != EUpdateState::UpdateIdle)
623       Вызывает CSV_TRACE_REGION_END(*OldStateStr, TEXT("Hotfix"))
625     Если (NewState != EUpdateState::UpdateIdle && NewState != EUpdateState::UpdateComplete)
627       Вызывает CSV_TRACE_REGION_BEGIN(*NewStateStr, TEXT("Hotfix"))
631   Вызывает UE_LOGF(LogHotfixManager, Display, "Update State %ls -> %ls", *OldStateStr, *NewStateStr)
632   Записывает в CurrentUpdateState значение NewState
633   Вызывает OnUpdateStatusChanged().Broadcast(NewState)
```

<a id="sym-541885"></a>

## UUpdateManager::Tick

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 637 · function

```
bool UUpdateManager::Tick(float InDeltaTime)
```

AST · строки 637–659

```
639 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UUpdateManager_Tick)
640 Если (CurrentUpdateState == EUpdateState::WaitingOnInitialLoad)
642   Записывает в WorstNumFilesPendingLoadViewed значение FMath::Max(GetNumAsyncPackages(), WorstNumFilesPendingLoadViewed)
645   Если (!IsAsyncLoading())
647     Объявляет — const double LoadTime = FPlatformTime::Seconds() - LoadStartTime;
648     Вызывает UE_LOGF(LogHotfixManager, Log, "Finished initial load/hotfix phase in %fs", LoadTime)
649     Вызывает ACCUM_LOADTIME(TEXT("FinishedInitialLoadHotfix"), LoadTime)
651     Вызывает InitialPreloadComplete()
653     Вызывает TickerHandle.Reset()
654     Возвращает false
658 Возвращает true
```

<a id="sym-541886"></a>

## UUpdateManager::PostInitProperties

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 661 · function

```
void UUpdateManager::PostInitProperties()
```

AST · строки 661–669

```
663 Вызывает Super::PostInitProperties()
665 Если (!HasAnyFlags(RF_ClassDefaultObject))
667   Вызывает PopulateContextDefinitions()
```

<a id="sym-541887"></a>

## UUpdateManager::PostReloadConfig

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 671 · function

```
void UUpdateManager::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

AST · строки 671–679

```
673 Вызывает Super::PostReloadConfig(PropertyThatWasLoaded)
675 Если (!HasAnyFlags(RF_ClassDefaultObject))
677   Вызывает PopulateContextDefinitions()
```

<a id="sym-541888"></a>

## UUpdateManager::GetLoadProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 681 · function

```
float UUpdateManager::GetLoadProgress() const
```

AST · строки 681–685

```
683 Объявляет — const int32 CurrentNumFiles = GetNumAsyncPackages();
684 Возвращает (WorstNumFilesPendingLoadViewed > 0) ? FMath::Clamp((WorstNumFilesPendingLoadViewed - CurrentNumFiles) / (float)WorstNumFilesPendingLoadViewed, 0.0f, 1.0f) : 0.0f
```

<a id="sym-541889"></a>

## UUpdateManager::IsHotfixingEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 687 · function

```
bool UUpdateManager::IsHotfixingEnabled() const
```

AST · строки 687–695

```
689 Если (GIsEditor)
691   Возвращает false
694 Возвращает FLoadingScreenConfig::CheckForHotfixes()
```

<a id="sym-541890"></a>

## UUpdateManager::IsBlockingForInitialLoadEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 697 · function

```
bool UUpdateManager::IsBlockingForInitialLoadEnabled() const
```

Возвращает результат FLoadingScreenConfig::ShouldBlockOnInitialLoad без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 697–700

```
699 Возвращает FLoadingScreenConfig::ShouldBlockOnInitialLoad()
```

<a id="sym-541891"></a>

## UUpdateManager::RegisterDelegates

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 702 · function

```
void UUpdateManager::RegisterDelegates()
```

AST · строки 702–706

```
704 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddUObject(this, &ThisClass::OnApplicationWillDeactivate)
705 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddUObject(this, &ThisClass::OnApplicationHasReactivated)
```

<a id="sym-541892"></a>

## UUpdateManager::UnregisterDelegates

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 708 · function

```
void UUpdateManager::UnregisterDelegates()
```

AST · строки 708–712

```
710 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
711 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
```

<a id="sym-541893"></a>

## UUpdateManager::OnApplicationWillDeactivate

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 714 · function

```
void UUpdateManager::OnApplicationWillDeactivate()
```

AST · строки 714–717

```
716 Записывает в DeactivatedTime значение FDateTime::UtcNow()
```

<a id="sym-541894"></a>

## UUpdateManager::OnApplicationHasReactivated

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 719 · function

```
void UUpdateManager::OnApplicationHasReactivated()
```

AST · строки 719–727

```
721 Объявляет — FDateTime Now = FDateTime::UtcNow();
723 Если ((Now - DeactivatedTime).GetTotalSeconds() > AppSuspendedUpdateCheckTimeSeconds)
725   Вызывает StartUpdateCheck(TEXT("ApplicationReactivated"))
```

<a id="sym-541895"></a>

## UUpdateManager::DelayResponse

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 729 · function

```
FTSTicker::FDelegateHandle UUpdateManager::DelayResponse(DelayCb && Delegate,float Delay)
```

AST · строки 729–736

```
731 Возвращает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this, Delegate](float dts) { Delegate(); return false; }), Delay)
```

<a id="sym-541896"></a>

## UUpdateManager::DelayResponse::__anon35172e460702

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 732 · function

```
UUpdateManager::DelayResponse::__anon35172e460702(float dts)
```

Лямбда AST · строки 732–735

```
731 Захват лямбды — [this, Delegate]
733 Вызывает Delegate()
734 Возвращает false
```

<a id="sym-541897"></a>

## UUpdateManager::PopulateContextDefinitions

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 738 · function

```
void UUpdateManager::PopulateContextDefinitions()
```

AST · строки 738–749

```
740 Вызывает ProcessedUpdateContextDefinitions.Empty()
741 Вызывает ProcessedUpdateContextDefinitions.Reserve(UpdateContextDefinitions.Num())
744 Вызывает Algo::Transform(UpdateContextDefinitions, ProcessedUpdateContextDefinitions, [](const FUpdateContextDefinition& Definition) { return TTuple<FString, FUpdateContextDefinition>(Definition.Name, Definition); })
```

<a id="sym-541898"></a>

## UUpdateManager::PopulateContextDefinitions::__anon35172e460802

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 746 · function

```
UUpdateManager::PopulateContextDefinitions::__anon35172e460802(const FUpdateContextDefinition& Definition)
```

Лямбда AST · строки 746–748

```
745 Захват лямбды — []
747 Возвращает TTuple<FString, FUpdateContextDefinition>(Definition.Name, Definition)
```

<a id="sym-541899"></a>

## UUpdateManager::GetContextDefinition

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 751 · function

```
const FUpdateContextDefinition & UUpdateManager::GetContextDefinition(const FString & ContextName) const
```

Границы Ctags · строки 751–760

```
753 Если (const FUpdateContextDefinition* Definiton = ProcessedUpdateContextDefinitions.Find(ContextName))
755   Возвращает *Definiton
758 Вызывает UE_LOGF(LogHotfixManager, Warning, "Failed to find update context \"%ls\". Using \"Unknown\" definition.", *ContextName)
759 Возвращает UpdateContextDefinitionUnknown
```

<a id="sym-541900"></a>

## UUpdateManager::GetWorld

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 762 · function

```
UWorld * UUpdateManager::GetWorld() const
```

AST · строки 762–766

```
764 Объявляет — UGameInstance* GameInstance = GetTypedOuter<UGameInstance>();
765 Возвращает GameInstance->GetWorld()
```

<a id="sym-541901"></a>

## UUpdateManager::GetGameInstance

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 768 · function

```
UGameInstance * UUpdateManager::GetGameInstance() const
```

AST · строки 768–771

```
770 Возвращает GetTypedOuter<UGameInstance>()
```

<a id="sym-541902"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Hotfix/Private/UpdateManager.cpp, строка 773 · function

```
FString LexToString(EUpdateCompletionStatus Status)
```

AST · строки 773–797

```
775 Выбор ветви — switch (Status)
777   Ветка EUpdateCompletionStatus::UpdateSuccess
778     Возвращает TEXT("UpdateSuccess")
779   Ветка EUpdateCompletionStatus::UpdateSuccess_NoChange
780     Возвращает TEXT("UpdateSuccess_NoChange")
781   Ветка EUpdateCompletionStatus::UpdateSuccess_NeedsReload
782     Возвращает TEXT("UpdateSuccess_NeedsReload")
783   Ветка EUpdateCompletionStatus::UpdateSuccess_NeedsRelaunch
784     Возвращает TEXT("UpdateSuccess_NeedsRelaunch")
785   Ветка EUpdateCompletionStatus::UpdateSuccess_NeedsPatch
786     Возвращает TEXT("UpdateSuccess_NeedsPatch")
787   Ветка EUpdateCompletionStatus::UpdateFailure_PatchCheck
788     Возвращает TEXT("UpdateFailure_PatchCheck")
789   Ветка EUpdateCompletionStatus::UpdateFailure_HotfixCheck
790     Возвращает TEXT("UpdateFailure_HotfixCheck")
791   Ветка EUpdateCompletionStatus::UpdateFailure_NotLoggedIn
792     Возвращает TEXT("UpdateFailure_NotLoggedIn")
793   Ветка EUpdateCompletionStatus::UpdateUnknown
794   Ветка default
795     Возвращает TEXT("UpdateUnknown")
```

<a id="sym-541903"></a>

## FPendingAssetHotfix::operator ==

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 40 · function

```
bool FPendingAssetHotfix::operator ==(const FPendingAssetHotfix & Other) const
```

AST · строки 40–47

```
42 Возвращает SourceTag == Other.SourceTag && Operation == Other.Operation && AssetClassName == Other.AssetClassName && RowName == Other.RowName && ColumnOrData == Other.ColumnOrData
```

<a id="sym-541904"></a>

## FAssetHotfixRegistry::Reset

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 57 · prototype

```
UE_API void FAssetHotfixRegistry::Reset()
```

[Разбор связанной реализации](symbols-0542.md#sym-541754)

<a id="sym-541905"></a>

## FAssetHotfixRegistry::ParseAndStoreHotfixEntries

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 58 · prototype

```
UE_API TArray<FName> FAssetHotfixRegistry::ParseAndStoreHotfixEntries(FName SourceTag,const FConfigSectionMap & AssetHotfixSection)
```

[Разбор связанной реализации](symbols-0542.md#sym-541755)

<a id="sym-541906"></a>

## FAssetHotfixRegistry::ParseAndStoreFromRawIniData

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 59 · prototype

```
UE_API TArray<FName> FAssetHotfixRegistry::ParseAndStoreFromRawIniData(FName SourceTag,const FString & IniData)
```

[Разбор связанной реализации](symbols-0542.md#sym-541756)

<a id="sym-541907"></a>

## FAssetHotfixRegistry::FindHotfixesForAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 60 · prototype

```
UE_API const FPendingAssetHotfixEntries * FAssetHotfixRegistry::FindHotfixesForAsset(FName AssetPath) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541758)

<a id="sym-541908"></a>

## FAssetHotfixRegistry::StoreHotfixEntry

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 61 · prototype

```
UE_API void FAssetHotfixRegistry::StoreHotfixEntry(FName AssetPath,FPendingAssetHotfix Hotfix)
```

[Разбор связанной реализации](symbols-0542.md#sym-541757)

<a id="sym-541909"></a>

## FAssetHotfixRegistry::RemoveEntriesFromSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 62 · prototype

```
UE_API bool FAssetHotfixRegistry::RemoveEntriesFromSource(FName SourceTag)
```

[Разбор связанной реализации](symbols-0542.md#sym-541759)

<a id="sym-541910"></a>

## FAssetHotfixRegistry::GetAllPendingPaths

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 64 · prototype

```
UE_API TArray<FName> FAssetHotfixRegistry::GetAllPendingPaths() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541761)

<a id="sym-541911"></a>

## FAssetHotfixRegistry::TryApplyHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 66 · prototype

```
UE_API bool FAssetHotfixRegistry::TryApplyHotfixes(UObject * Asset,UOnlineHotfixManager * HotfixManager,bool & bOutEncounteredErrors,TSet<class UDataTable * > * ChangedDataTables=nullptr,TSet<class UCurveTable * > * ChangedCurveTables=nullptr) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541762)

<a id="sym-541912"></a>

## FAssetHotfixRegistry::HasPendingHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Public/AssetHotfixRegistry.h, строка 73 · function

```
bool FAssetHotfixRegistry::HasPendingHotfixes() const
```

AST · строки 73–73

```
73 Возвращает PendingAssetHotfixes.Num() > 0
```

<a id="sym-541913"></a>

## FHotfixModule::StartupModule

Plugins/Online/OnlineFramework/Source/Hotfix/Public/HotfixModule.h, строка 15 · prototype

```
void FHotfixModule::StartupModule()
```

[Разбор связанной реализации](symbols-0542.md#sym-541764)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-541914"></a>

## FHotfixModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Hotfix/Public/HotfixModule.h, строка 16 · prototype

```
void FHotfixModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0542.md#sym-541765)

<a id="sym-541915"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHotfixManager,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-541916"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 39 · prototype

```
DECLARE_DELEGATE_OneParam(FOnHotfixAvailableComplete,EHotfixResult)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnHotfixAvailableComplete,EHotfixResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-541917"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 46 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnHotfixComplete,EHotfixResult)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixComplete,EHotfixResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-541918"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 57 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnHotfixProgress,uint32,uint32,uint64,uint64)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixProgress,uint32,uint32,uint64,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-541919"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 66 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnHotfixProcessedFile,const FString &,const FString &)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixProcessedFile,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541920"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnHotfixRemovedFile,const FString &)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixRemovedFile,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-541921"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 83 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnHotfixUpdatedFile,const FString &,const TArray<uint8> &)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnHotfixUpdatedFile,const FString &,const TArray<uint8> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-541922"></a>

## UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 127 · prototype

```
UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnHotfixComplete,EHotfixResult)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired when the hotfix process has completed

@param status of the hotfix process
```

<a id="sym-541923"></a>

## UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_FOUR_PARAM

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 132 · prototype

```
UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_FOUR_PARAM(OnHotfixProgress,uint32,uint32,uint64,uint64)
```

[Одноимённые определения макроса](macros.md#macro-434)

Комментарий исходника

```
Delegate fired as the hotfix files are read
```

<a id="sym-541924"></a>

## UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 137 · prototype

```
UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnHotfixProcessedFile,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired for each new/updated file after it is applied
```

<a id="sym-541925"></a>

## UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_ONE_PARAM

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 142 · prototype

```
UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_ONE_PARAM(OnHotfixRemovedFile,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-435)

Комментарий исходника

```
Delegate fired for each removed file
```

<a id="sym-541926"></a>

## UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_TWO_PARAM

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 147 · prototype

```
UOnlineHotfixManager::DEFINE_ONLINE_DELEGATE_TWO_PARAM(OnHotfixUpdatedFile,const FString &,const TArray<uint8> &)
```

[Одноимённые определения макроса](macros.md#macro-437)

Комментарий исходника

```
Delegate fired for each added/updated file
```

<a id="sym-541927"></a>

## UOnlineHotfixManager::FPendingFileDLProgress::FPendingFileDLProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 153 · function

```
UOnlineHotfixManager::FPendingFileDLProgress::FPendingFileDLProgress()
```

Выполняет присваивание Progress из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в Progress значение 0
```

<a id="sym-541928"></a>

## UOnlineHotfixManager::Init

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 220 · prototype

```
UE_API void UOnlineHotfixManager::Init()
```

[Разбор связанной реализации](symbols-0542.md#sym-541783)

<a id="sym-541929"></a>

## UOnlineHotfixManager::Cleanup

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 221 · prototype

```
UE_API void UOnlineHotfixManager::Cleanup()
```

[Разбор связанной реализации](symbols-0542.md#sym-541784)

<a id="sym-541930"></a>

## UOnlineHotfixManager::ApplyHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 223 · prototype

```
UE_API EHotfixResult UOnlineHotfixManager::ApplyHotfix()
```

[Разбор связанной реализации](symbols-0542.md#sym-541805)

Комментарий исходника

```
Looks at each file returned via the hotfix and processes them
```

<a id="sym-541931"></a>

## UOnlineHotfixManager::TriggerHotfixComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 226 · function

```
void UOnlineHotfixManager::TriggerHotfixComplete(EHotfixResult HotfixResult)
```

Передаёт управление FinalizeHotfixProcess с аргументами HotfixResult. Сам вызов записан как отдельная инструкция.

AST · строки 226–226

```
226 Вызывает FinalizeHotfixProcess(HotfixResult)
```

<a id="sym-541932"></a>

## UOnlineHotfixManager::FinalizeHotfixProcess

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 228 · prototype

```
UE_API void UOnlineHotfixManager::FinalizeHotfixProcess(EHotfixResult HotfixResult)
```

[Разбор связанной реализации](symbols-0542.md#sym-541807)

Комментарий исходника

```
Finalizes the hotfix process. Handles asset hotfixing and fires delegates when complete.
```

<a id="sym-541933"></a>

## UOnlineHotfixManager::FilterHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 230 · prototype

```
UE_API void UOnlineHotfixManager::FilterHotfixFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541800)

Комментарий исходника

```
Checks each file listed to see if it is a hotfix file to process
```

<a id="sym-541934"></a>

## UOnlineHotfixManager::ReadHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 232 · prototype

```
UE_API void UOnlineHotfixManager::ReadHotfixFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541801)

Комментарий исходника

```
Starts the async reading process for the hotfix files
```

<a id="sym-541935"></a>

## UOnlineHotfixManager::UnmountHotfixFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 234 · prototype

```
UE_API void UOnlineHotfixManager::UnmountHotfixFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541821)

Комментарий исходника

```
Unmounts any changed PAK files so they can be re-mounted after downloading
```

<a id="sym-541936"></a>

## UOnlineHotfixManager::BackupIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 236 · prototype

```
UE_API FConfigFileBackup & UOnlineHotfixManager::BackupIniFile(const FString & IniName,const FConfigFile * ConfigFile)
```

[Разбор связанной реализации](symbols-0542.md#sym-541824)

Комментарий исходника

```
Stores off the INI file for restoration later
```

<a id="sym-541937"></a>

## UOnlineHotfixManager::RestoreBackupIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 238 · prototype

```
UE_API void UOnlineHotfixManager::RestoreBackupIniFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541826)

Комментарий исходника

```
Restores any changed INI files to their default loaded state
```

<a id="sym-541938"></a>

## UOnlineHotfixManager::BuildHotfixFileListDeltas

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 240 · prototype

```
UE_API void UOnlineHotfixManager::BuildHotfixFileListDeltas()
```

[Разбор связанной реализации](symbols-0542.md#sym-541798)

Комментарий исходника

```
Builds the list of files that are different between two runs of the hotfix process
```

<a id="sym-541939"></a>

## UOnlineHotfixManager::OnEnumerateFilesComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 243 · prototype

```
UE_API void UOnlineHotfixManager::OnEnumerateFilesComplete(bool bWasSuccessful,const FString & ErrorStr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541793)

Комментарий исходника

```
Called once the list of hotfix files has been retrieved
```

<a id="sym-541940"></a>

## UOnlineHotfixManager::OnEnumerateFilesForAvailabilityComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 245 · prototype

```
UE_API void UOnlineHotfixManager::OnEnumerateFilesForAvailabilityComplete(bool bWasSuccessful,const FString & ErrorStr,FOnHotfixAvailableComplete InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0542.md#sym-541797)

Комментарий исходника

```
Called once the list of hotfix files has been retrieved and we only want to see if a hotfix is necessary
```

<a id="sym-541941"></a>

## UOnlineHotfixManager::OnReadFileComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 247 · prototype

```
UE_API void UOnlineHotfixManager::OnReadFileComplete(bool bWasSuccessful,const FString & FileName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541802)

Комментарий исходника

```
Called as files are downloaded to determine when to apply the hotfix data
```

<a id="sym-541942"></a>

## UOnlineHotfixManager::OnReadFileProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 249 · prototype

```
UE_API void UOnlineHotfixManager::OnReadFileProgress(const FString & FileName,uint64 BytesRead)
```

[Разбор связанной реализации](symbols-0542.md#sym-541823)

Комментарий исходника

```
Called as files are downloaded to provide progress notifications
```

<a id="sym-541943"></a>

## UOnlineHotfixManager::GetConfigFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 252 · prototype

```
UE_API FConfigFile * UOnlineHotfixManager::GetConfigFile(const FString & IniName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541814)

Комментарий исходника

```
@return the config file entry for the ini file name in question
```

<a id="sym-541944"></a>

## UOnlineHotfixManager::GetBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 253 · prototype

```
UE_API FConfigBranch * UOnlineHotfixManager::GetBranch(const FString & IniName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541812)

<a id="sym-541945"></a>

## UOnlineHotfixManager::BuildConfigCacheKey

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 256 · prototype

```
UE_API FString UOnlineHotfixManager::BuildConfigCacheKey(const FString & IniName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541811)

Комментарий исходника

```
@return the config cache key used to associate ini file entries within the config cache
```

<a id="sym-541946"></a>

## UOnlineHotfixManager::GetStrippedConfigFileName

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 258 · prototype

```
UE_API FString UOnlineHotfixManager::GetStrippedConfigFileName(const FString & IniName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541810)

Комментарий исходника

```
@return the config file name after stripping any extra info (platform, debug prefix, etc.)
```

<a id="sym-541947"></a>

## UOnlineHotfixManager::GetFriendlyNameFromDLName

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 261 · prototype

```
UE_API const FString UOnlineHotfixManager::GetFriendlyNameFromDLName(const FString & DLName) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541820)

Комментарий исходника

```
@return the human readable name of the file
```

<a id="sym-541948"></a>

## UOnlineHotfixManager::PostInitProperties

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 263 · prototype

```
UE_API void UOnlineHotfixManager::PostInitProperties()
```

[Разбор связанной реализации](symbols-0542.md#sym-541778)

<a id="sym-541949"></a>

## UOnlineHotfixManager::BeginDestroy

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 264 · prototype

```
UE_API void UOnlineHotfixManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0542.md#sym-541779)

<a id="sym-541950"></a>

## UOnlineHotfixManager::IsMapLoaded

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 266 · prototype

```
UE_API bool UOnlineHotfixManager::IsMapLoaded(const FString & MapName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541818)

<a id="sym-541951"></a>

## UOnlineHotfixManager::GetWorld

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 269 · prototype

```
UE_API UWorld * UOnlineHotfixManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541842)

Комментарий исходника

```
@return our current world
```

<a id="sym-541952"></a>

## UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 272 · prototype

```
UE_API void UOnlineHotfixManager::StopTrackingInvalidHotfixedAssets()
```

[Разбор связанной реализации](symbols-0542.md#sym-541843)

Комментарий исходника

```
Stop tracking hotfixed assets marked as garbage
```

<a id="sym-541953"></a>

## UOnlineHotfixManager::HotfixDynamicBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 275 · prototype

```
UE_API void UOnlineHotfixManager::HotfixDynamicBranch(const FName & Tag,const FName & Branch,class FConfigModificationTracker * ModificationTracker)
```

[Разбор связанной реализации](symbols-0542.md#sym-541845)

Комментарий исходника

```
Hotfix a dynamic config branch that was just loaded
```

<a id="sym-541954"></a>

## UOnlineHotfixManager::RemoveHotfixesFromDynamicBranch

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 278 · prototype

```
UE_API void UOnlineHotfixManager::RemoveHotfixesFromDynamicBranch(const FName & Tag)
```

[Разбор связанной реализации](symbols-0542.md#sym-541846)

Комментарий исходника

```
Remove asset hotfix entries for a plugin whose dynamic config branch is being removed
```

<a id="sym-541955"></a>

## UOnlineHotfixManager::OnDynamicHotfixesRemoved

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 283 · function

```
void UOnlineHotfixManager::OnDynamicHotfixesRemoved(FName SourceTag)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-541956"></a>

## UOnlineHotfixManager::RegisterAssetHotfixEntry

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 286 · prototype

```
UE_API void UOnlineHotfixManager::RegisterAssetHotfixEntry(FName AssetPath,FPendingAssetHotfix Hotfix)
```

[Разбор связанной реализации](symbols-0542.md#sym-541829)

Комментарий исходника

```
Store a single hotfix entry in the registry. Used by subclasses that build entries outside the INI parse path.
```

<a id="sym-541957"></a>

## UOnlineHotfixManager::ApplyRegisteredHotfixesForAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 289 · prototype

```
UE_API void UOnlineHotfixManager::ApplyRegisteredHotfixesForAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-0542.md#sym-541830)

Комментарий исходника

```
Apply all registered hotfixes for an already-loaded asset, firing table change notifications.
```

<a id="sym-541958"></a>

## UOnlineHotfixManager::BroadcastTableChanges

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 292 · prototype

```
UE_API void UOnlineHotfixManager::BroadcastTableChanges(const TSet<class UDataTable * > & ChangedDataTables,const TSet<class UCurveTable * > & ChangedCurveTables)
```

[Разбор связанной реализации](symbols-0542.md#sym-541771)

Комментарий исходника

```
Fires HandleDataTableChanged / OnCurveTableChanged for all modified tables.
```

<a id="sym-541959"></a>

## UOnlineHotfixManager::IsCompatibleHotfixFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 304 · prototype

```
UE_API bool UOnlineHotfixManager::IsCompatibleHotfixFile(const FString & InFilename,FString & OutFilename)
```

[Разбор связанной реализации](symbols-0542.md#sym-541772)

Комментарий исходника

```
Is this hotfix file compatible with the current build
If the file has version information it is compared with compatibility
If the file has NO version information it is assumed compatible

@param InFilename name of the file to check
@param OutFilename name of file with version information stripped

@return true if file is compatible, false otherwise
```

<a id="sym-541960"></a>

## UOnlineHotfixManager::ApplyHotfixProcessing

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 313 · prototype

```
UE_API bool UOnlineHotfixManager::ApplyHotfixProcessing(const FCloudFileHeader & FileHeader)
```

[Разбор связанной реализации](symbols-0542.md#sym-541809)

Комментарий исходника

```
Called when a file needs custom processing (see above). Override this to provide your own processing methods

@param FileHeader - the header information for the file in question

@return whether the file was successfully processed
```

<a id="sym-541961"></a>

## UOnlineHotfixManager::PreProcessDownloadedFileData

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 322 · function

```
bool UOnlineHotfixManager::PreProcessDownloadedFileData(const FCloudFileHeader & FileHeader,TArray<uint8> & FileData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 322–322

```
322 Возвращает true
```

<a id="sym-541962"></a>

## UOnlineHotfixManager::HotfixIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 331 · prototype

```
UE_API bool UOnlineHotfixManager::HotfixIniFile(const FString & FileName,const FString & IniData)
```

[Разбор связанной реализации](symbols-0542.md#sym-541815)

Комментарий исходника

```
Override this to change the default INI file handling (merge delta INI changes into the config cache)

@param FileName - the name of the INI being merged into the config cache
@param IniData - the contents of the INI file (expected to be delta contents not a whole file)

@return whether the merging was successful or not
```

<a id="sym-541963"></a>

## UOnlineHotfixManager::HotfixPakFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 341 · prototype

```
UE_API bool UOnlineHotfixManager::HotfixPakFile(const FCloudFileHeader & FileHeader)
```

[Разбор связанной реализации](symbols-0542.md#sym-541817)

Комментарий исходника

```
Override this to change the default PAK file handling:
	- mount PAK file immediately
	- Scan for any INI files contained within the PAK file and merge those in

@param FileName - the name of the PAK file being mounted

@return whether the mounting of the PAK file was successful or not
```

<a id="sym-541964"></a>

## UOnlineHotfixManager::HotfixPakIniFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 349 · prototype

```
UE_API bool UOnlineHotfixManager::HotfixPakIniFile(const FString & FileName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541819)

Комментарий исходника

```
Override this to change the default INI file handling (merge whole INI files into the config cache)

@param FileName - the name of the INI being merged into the config cache

@return whether the merging was successful or not
```

<a id="sym-541965"></a>

## UOnlineHotfixManager::GetCachedDirectory

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 356 · function

```
FString UOnlineHotfixManager::GetCachedDirectory()
```

Возвращает результат FPaths::ProjectPersistentDownloadDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает FPaths::ProjectPersistentDownloadDir()
```

<a id="sym-541966"></a>

## UOnlineHotfixManager::OnHotfixableAssetLoaded

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 362 · prototype

```
UE_API void UOnlineHotfixManager::OnHotfixableAssetLoaded(UObject * Asset)
```

[Разбор связанной реализации](symbols-0542.md#sym-541785)

Комментарий исходника

```
Fired by FCoreUObjectDelegates when a hotfixable asset is loaded
```

<a id="sym-541967"></a>

## UOnlineHotfixManager::OnHotfixAvailablityCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 365 · prototype

```
UE_API void UOnlineHotfixManager::OnHotfixAvailablityCheck(const TArray<FCloudFileHeader> & PendingChangedFiles,const TArray<FCloudFileHeader> & PendingRemoveFiles)
```

[Разбор связанной реализации](symbols-0542.md#sym-541796)

Комментарий исходника

```
Notify used by CheckAvailability()
```

<a id="sym-541968"></a>

## UOnlineHotfixManager::GetFileHeaderFromDLName

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 368 · prototype

```
UE_API FCloudFileHeader * UOnlineHotfixManager::GetFileHeaderFromDLName(const FString & FileName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541822)

Комментарий исходника

```
Finds the header associated with the file name
```

<a id="sym-541969"></a>

## UOnlineHotfixManager::UpdateProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 371 · prototype

```
UE_API void UOnlineHotfixManager::UpdateProgress(uint32 FileCount,uint64 UpdateSize)
```

[Разбор связанной реализации](symbols-0542.md#sym-541804)

Комментарий исходника

```
Fires the progress delegate with our updated progress
```

<a id="sym-541970"></a>

## UOnlineHotfixManager::ShouldWarnAboutMissingWhenPatchingFromIni

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 373 · function

```
bool UOnlineHotfixManager::ShouldWarnAboutMissingWhenPatchingFromIni(const FString & AssetPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 373–373

```
373 Возвращает true
```

<a id="sym-541971"></a>

## UOnlineHotfixManager::PatchAssetsFromIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 376 · prototype

```
UE_API void UOnlineHotfixManager::PatchAssetsFromIniFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541828)

Комментарий исходника

```
Called after any hotfixes are applied to apply last-second changes to certain asset types from .ini file data
```

<a id="sym-541972"></a>

## UOnlineHotfixManager::ParseAssetHotfixes

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 379 · prototype

```
UE_API void UOnlineHotfixManager::ParseAssetHotfixes()
```

[Разбор связанной реализации](symbols-0542.md#sym-541831)

Комментарий исходника

```
Called instead of PatchAssetsFromIniFiles when hotfix-on-load is enabled
```

<a id="sym-541973"></a>

## UOnlineHotfixManager::ApplyHotfixesToLoadedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 382 · prototype

```
UE_API void UOnlineHotfixManager::ApplyHotfixesToLoadedAssets()
```

[Разбор связанной реализации](symbols-0542.md#sym-541832)

Комментарий исходника

```
Called immediately after ParseAssetHotfixes to patch assets already in memory
```

<a id="sym-541974"></a>

## UOnlineHotfixManager::ApplyHotfixesToLoadedAssets

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 385 · prototype

```
UE_API void UOnlineHotfixManager::ApplyHotfixesToLoadedAssets(TConstArrayView<FName> AssetPaths)
```

[Разбор связанной реализации](symbols-0542.md#sym-541833)

Комментарий исходника

```
Apply registered hotfixes only to the given asset paths.
```

<a id="sym-541975"></a>

## UOnlineHotfixManager::ReloadConfigsFromIniFiles

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 388 · prototype

```
UE_API void UOnlineHotfixManager::ReloadConfigsFromIniFiles()
```

[Разбор связанной реализации](symbols-0542.md#sym-541835)

Комментарий исходника

```
Called after any hotfixes are applied to apply last-second changes to Config properties from .ini file data
```

<a id="sym-541976"></a>

## UOnlineHotfixManager::HotfixRowUpdate

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 393 · prototype

```
UE_API void UOnlineHotfixManager::HotfixRowUpdate(UObject * Asset,const FString & AssetPath,const FString & RowName,const FString & ColumnName,const FString & NewValue,TArray<FString> & ProblemStrings,TSet<class UDataTable * > * ChangedDataTables=nullptr,TSet<class UCurveTable * > * ChangedCurveTables=nullptr,FName SourceTag=NAME_None)
```

[Разбор связанной реализации](symbols-0542.md#sym-541836)

Комментарий исходника

```
Used in PatchAssetsFromIniFiles to hotfix only a row in a table.
 If ChangedTables is not null then HandleDataTableChanged will not be called and the caller should call it on the data tables in ChangedTables when they're ready to
```

<a id="sym-541977"></a>

## UOnlineHotfixManager::HotfixAddRow

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 407 · prototype

```
UE_API void UOnlineHotfixManager::HotfixAddRow(UObject * Asset,const FString & AssetPath,const FString & JsonData,TArray<FString> & ProblemStrings,TSet<class UDataTable * > * ChangedDataTables=nullptr)
```

[Разбор связанной реализации](symbols-0542.md#sym-541837)

Комментарий исходника

```
Used in PatchAssetsFromIniFiles to hotfix a new row in a table.
 If ChangedTables is not null then HandleDataTableChanged will not be called and the caller should call it on the data tables in ChangedTables when they're ready to
```

<a id="sym-541978"></a>

## UOnlineHotfixManager::OnHotfixTableAddRow

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 415 · function

```
void UOnlineHotfixManager::OnHotfixTableAddRow(UObject & Asset,const FName RowName)
```

AST · строки 415–415

```
415 Пустое тело функции.
```

<a id="sym-541979"></a>

## UOnlineHotfixManager::HotfixTableUpdate

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 418 · prototype

```
UE_API void UOnlineHotfixManager::HotfixTableUpdate(UObject * Asset,const FString & AssetPath,const FString & JsonData,TArray<FString> & ProblemStrings)
```

[Разбор связанной реализации](symbols-0542.md#sym-541838)

Комментарий исходника

```
Used in PatchAssetsFromIniFiles to hotfix an entire table.
```

<a id="sym-541980"></a>

## UOnlineHotfixManager::OnHotfixTableValueInt64

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 425 · function

```
void UOnlineHotfixManager::OnHotfixTableValueInt64(UObject & Asset,const FString & RowName,const FString & ColumnName,const int64 & OldValue,const int64 & NewValue)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-541981"></a>

## UOnlineHotfixManager::OnHotfixTableValueDouble

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 427 · function

```
void UOnlineHotfixManager::OnHotfixTableValueDouble(UObject & Asset,const FString & RowName,const FString & ColumnName,const double & OldValue,const double & NewValue)
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-541982"></a>

## UOnlineHotfixManager::OnHotfixTableValueFloat

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 429 · function

```
void UOnlineHotfixManager::OnHotfixTableValueFloat(UObject & Asset,const FString & RowName,const FString & ColumnName,const float & OldValue,const float & NewValue)
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-541983"></a>

## UOnlineHotfixManager::OnHotfixTableValueString

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 431 · function

```
void UOnlineHotfixManager::OnHotfixTableValueString(UObject & Asset,const FString & RowName,const FString & ColumnName,const FString & OldValue,const FString & NewValue)
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-541984"></a>

## UOnlineHotfixManager::OnHotfixTableValueName

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 433 · function

```
void UOnlineHotfixManager::OnHotfixTableValueName(UObject & Asset,const FString & RowName,const FString & ColumnName,const FName & OldValue,const FName & NewValue)
```

AST · строки 433–433

```
433 Пустое тело функции.
```

<a id="sym-541985"></a>

## UOnlineHotfixManager::OnHotfixTableValueObject

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 435 · function

```
void UOnlineHotfixManager::OnHotfixTableValueObject(UObject & Asset,const FString & RowName,const FString & ColumnName,const UObject * OldValue,const UObject * NewValue)
```

AST · строки 435–435

```
435 Пустое тело функции.
```

<a id="sym-541986"></a>

## UOnlineHotfixManager::OnHotfixTableValueSoftObject

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 437 · function

```
void UOnlineHotfixManager::OnHotfixTableValueSoftObject(UObject & Asset,const FString & RowName,const FString & ColumnName,const FSoftObjectPtr & OldValue,const FSoftObjectPtr & NewValue)
```

AST · строки 437–437

```
437 Пустое тело функции.
```

<a id="sym-541987"></a>

## UOnlineHotfixManager::OnHotfixTableValueInt64WithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 441 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UOnlineHotfixManager::OnHotfixTableValueInt64WithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const int64 & OldValue,const int64 & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueInt64 с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 441–441

```
441 Вызывает OnHotfixTableValueInt64(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541988"></a>

## UOnlineHotfixManager::OnHotfixTableValueDoubleWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 442 · function

```
void UOnlineHotfixManager::OnHotfixTableValueDoubleWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const double & OldValue,const double & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueDouble с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 442–442

```
442 Вызывает OnHotfixTableValueDouble(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541989"></a>

## UOnlineHotfixManager::OnHotfixTableValueFloatWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 443 · function

```
void UOnlineHotfixManager::OnHotfixTableValueFloatWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const float & OldValue,const float & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueFloat с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 443–443

```
443 Вызывает OnHotfixTableValueFloat(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541990"></a>

## UOnlineHotfixManager::OnHotfixTableValueStringWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 444 · function

```
void UOnlineHotfixManager::OnHotfixTableValueStringWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const FString & OldValue,const FString & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueString с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 444–444

```
444 Вызывает OnHotfixTableValueString(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541991"></a>

## UOnlineHotfixManager::OnHotfixTableValueNameWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 445 · function

```
void UOnlineHotfixManager::OnHotfixTableValueNameWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const FName & OldValue,const FName & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueName с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 445–445

```
445 Вызывает OnHotfixTableValueName(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541992"></a>

## UOnlineHotfixManager::OnHotfixTableValueObjectWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 446 · function

```
void UOnlineHotfixManager::OnHotfixTableValueObjectWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const UObject * OldValue,const UObject * NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueObject с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 446–446

```
446 Вызывает OnHotfixTableValueObject(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541993"></a>

## UOnlineHotfixManager::OnHotfixTableValueSoftObjectWithSource

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 447 · function

```
void UOnlineHotfixManager::OnHotfixTableValueSoftObjectWithSource(UObject & Asset,const FString & RowName,const FString & ColumnName,const FSoftObjectPtr & OldValue,const FSoftObjectPtr & NewValue,FName SourceTag)
```

Передаёт управление OnHotfixTableValueSoftObject с аргументами Asset, RowName, ColumnName, OldValue, NewValue. Сам вызов записан как отдельная инструкция.

AST · строки 447–447

```
447 Вызывает OnHotfixTableValueSoftObject(Asset, RowName, ColumnName, OldValue, NewValue)
```

<a id="sym-541994"></a>

## UOnlineHotfixManager::ShouldPerformHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 450 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API bool UOnlineHotfixManager::ShouldPerformHotfix()
```

[Разбор связанной реализации](symbols-0542.md#sym-541839)

<a id="sym-541995"></a>

## UOnlineHotfixManager::GetDedicatedServerPrefix

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 453 · prototype

```
UE_API FString UOnlineHotfixManager::GetDedicatedServerPrefix() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541840)

Комментарий исходника

```
Allow the application to override the dedicated server filename prefix.
```

<a id="sym-541996"></a>

## UOnlineHotfixManager::ShouldHotfixAsset

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 456 · prototype

```
UE_API bool UOnlineHotfixManager::ShouldHotfixAsset(const FString & AssetPath) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541841)

Комментарий исходника

```
Allow child classes to determine if specific assets should be hotfixed or not
```

<a id="sym-541997"></a>

## UOnlineHotfixManager::ApplyLocalTestHotfix

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 460 · prototype

```
UE_API void UOnlineHotfixManager::ApplyLocalTestHotfix(FString Filename)
```

[Разбор связанной реализации](symbols-0542.md#sym-541806)

Комментарий исходника

```
Test function that applies a local file as if it were a hotfix.
```

<a id="sym-541998"></a>

## UOnlineHotfixManager::UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 464 · prototype

```
UE_API UOnlineHotfixManager::UOnlineHotfixManager()
```

[Разбор связанной реализации](symbols-0542.md#sym-541773)

<a id="sym-541999"></a>

## UOnlineHotfixManager::UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 465 · prototype

```
UE_API UOnlineHotfixManager::UOnlineHotfixManager(FVTableHelper & Helper)
```

[Разбор связанной реализации](symbols-0542.md#sym-541774)

<a id="sym-542000"></a>

## UOnlineHotfixManager::~UOnlineHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 466 · prototype

```
UE_API UOnlineHotfixManager::~UOnlineHotfixManager()
```

[Разбор связанной реализации](symbols-0542.md#sym-541775)

