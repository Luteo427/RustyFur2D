# Записи 1506001–1507000

[По модулям](README.md) · [Предыдущий том](symbols-1506.md) · [Следующий том](symbols-1508.md)

<a id="sym-1506001"></a>

## FStropheStanza::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 37 · prototype

```
FStropheStanza & FStropheStanza::operator =(const FStropheStanza & Other)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505962)

<a id="sym-1506002"></a>

## FStropheStanza::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 38 · prototype

```
FStropheStanza & FStropheStanza::operator =(FStropheStanza && Other)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505963)

<a id="sym-1506003"></a>

## FStropheStanza::Clone

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 40 · prototype

```
FStropheStanza FStropheStanza::Clone()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505964)

<a id="sym-1506004"></a>

## FStropheStanza::AddChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 42 · prototype

```
void FStropheStanza::AddChild(const FStropheStanza & Child)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505965)

<a id="sym-1506005"></a>

## FStropheStanza::GetChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 43 · prototype

```
TUniquePtr<IXmppStanza> FStropheStanza::GetChild(const FString & ChildName) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505967)

<a id="sym-1506006"></a>

## FStropheStanza::GetChildStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 44 · prototype

```
TOptional<FStropheStanza> FStropheStanza::GetChildStropheStanza(const FString & ChildName)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505966)

<a id="sym-1506007"></a>

## FStropheStanza::GetChildStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 45 · prototype

```
TOptional<const FStropheStanza> FStropheStanza::GetChildStropheStanza(const FString & ChildName) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505968)

<a id="sym-1506008"></a>

## FStropheStanza::GetChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 46 · prototype

```
TOptional<FStropheStanza> FStropheStanza::GetChildByNameAndNamespace(const FString & ChildName,const FString & Namespace)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505970)

<a id="sym-1506009"></a>

## FStropheStanza::GetChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 47 · prototype

```
TOptional<const FStropheStanza> FStropheStanza::GetChildByNameAndNamespace(const FString & ChildName,const FString & Namespace) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505971)

<a id="sym-1506010"></a>

## FStropheStanza::HasChild

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 48 · prototype

```
bool FStropheStanza::HasChild(const FString & ChildName) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505972)

<a id="sym-1506011"></a>

## FStropheStanza::HasChildByNameAndNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 49 · prototype

```
bool FStropheStanza::HasChildByNameAndNamespace(const FString & ChildName,const FString & Namespace) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505973)

<a id="sym-1506012"></a>

## FStropheStanza::GetChildren

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 51 · prototype

```
TArray<FStropheStanza> FStropheStanza::GetChildren()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505974)

<a id="sym-1506013"></a>

## FStropheStanza::GetChildren

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 52 · prototype

```
const TArray<FStropheStanza> FStropheStanza::GetChildren() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505975)

<a id="sym-1506014"></a>

## FStropheStanza::SetNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 54 · prototype

```
void FStropheStanza::SetNamespace(const FString & Namespace)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505976)

<a id="sym-1506015"></a>

## FStropheStanza::GetNamespace

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 55 · prototype

```
FString FStropheStanza::GetNamespace() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505977)

<a id="sym-1506016"></a>

## FStropheStanza::SetAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 57 · prototype

```
void FStropheStanza::SetAttribute(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505978)

<a id="sym-1506017"></a>

## FStropheStanza::GetAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 58 · prototype

```
FString FStropheStanza::GetAttribute(const FString & Key) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505979)

<a id="sym-1506018"></a>

## FStropheStanza::HasAttribute

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 59 · prototype

```
bool FStropheStanza::HasAttribute(const FString & Key) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505980)

<a id="sym-1506019"></a>

## FStropheStanza::SetName

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 61 · prototype

```
void FStropheStanza::SetName(const FString & Name)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505981)

<a id="sym-1506020"></a>

## FStropheStanza::GetName

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 62 · prototype

```
FString FStropheStanza::GetName() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505982)

<a id="sym-1506021"></a>

## FStropheStanza::SetText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 64 · prototype

```
void FStropheStanza::SetText(const FString & Text)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505983)

<a id="sym-1506022"></a>

## FStropheStanza::GetText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 65 · prototype

```
FString FStropheStanza::GetText() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505984)

<a id="sym-1506023"></a>

## FStropheStanza::SetType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 67 · prototype

```
void FStropheStanza::SetType(const FString & Type)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505985)

<a id="sym-1506024"></a>

## FStropheStanza::GetType

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 68 · prototype

```
FString FStropheStanza::GetType() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505986)

<a id="sym-1506025"></a>

## FStropheStanza::SetId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 70 · prototype

```
void FStropheStanza::SetId(const FString & Id)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505987)

<a id="sym-1506026"></a>

## FStropheStanza::GetId

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 71 · prototype

```
FString FStropheStanza::GetId() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505988)

<a id="sym-1506027"></a>

## FStropheStanza::SetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 73 · prototype

```
void FStropheStanza::SetTo(const FXmppUserJid & To)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505989)

<a id="sym-1506028"></a>

## FStropheStanza::SetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 74 · prototype

```
void FStropheStanza::SetTo(const FString & To)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505990)

<a id="sym-1506029"></a>

## FStropheStanza::GetTo

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 75 · prototype

```
FXmppUserJid FStropheStanza::GetTo() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505991)

<a id="sym-1506030"></a>

## FStropheStanza::SetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 77 · prototype

```
void FStropheStanza::SetFrom(const FXmppUserJid & From)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505992)

<a id="sym-1506031"></a>

## FStropheStanza::SetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 78 · prototype

```
void FStropheStanza::SetFrom(const FString & From)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505993)

<a id="sym-1506032"></a>

## FStropheStanza::GetFrom

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 79 · prototype

```
FXmppUserJid FStropheStanza::GetFrom() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505994)

<a id="sym-1506033"></a>

## FStropheStanza::AddBodyWithText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 84 · prototype

```
bool FStropheStanza::AddBodyWithText(const FString & Text)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505995)

Комментарий исходника

```
Add a child stanza of name Body with the requested text.  Fails if we already have a body stanza, or if we are a text stanza.
```

<a id="sym-1506034"></a>

## FStropheStanza::GetBodyText

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 86 · prototype

```
TOptional<FString> FStropheStanza::GetBodyText() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505996)

Комментарий исходника

```
Get the text from a child Body stanza, if one exists
```

<a id="sym-1506035"></a>

## FStropheStanza::GetStanzaPtr

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 90 · function

```
xmpp_stanza_t * FStropheStanza::GetStanzaPtr() const
```

AST · строки 90–90

```
90 Возвращает XmppStanzaPtr
```

<a id="sym-1506036"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 93 · prototype

```
FStropheStanza::FStropheStanza(xmpp_stanza_t * const OtherStanzaPtr)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505959)

Комментарий исходника

```
Passed in stanzas will be cloned instead of copied here
```

<a id="sym-1506037"></a>

## FStropheStanza::FStropheStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheStanza.h, строка 96 · prototype

```
FStropheStanza::FStropheStanza(xmpp_ctx_t * const StropheContextPtr)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505960)

Комментарий исходника

```
Create a new stanza directly from a context
```

<a id="sym-1506038"></a>

## StropheWebsocketStanzaEventHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 21 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END int StropheWebsocketStanzaEventHandler(xmpp_conn_t * const UnusedPtr,xmpp_stanza_t * const EventStanza,void * const VoidConnectionPtr)
```

AST · строки 21–36

```
23 Вызывает check(VoidConnectionPtr != nullptr)
25 Объявляет — const FStropheStanza IncomingStanza(EventStanza);
28 Если (!IncomingStanza.GetId().Equals(TEXT("_xmpp_session1"), ESearchCase::CaseSensitive))
31   Объявляет — FXmppConnectionStrophe* const ConnectionPtr = static_cast<FXmppConnectionStrophe* const>(VoidConnectionPtr);
32   Вызывает ConnectionPtr->ReceiveStanza(IncomingStanza)
35 Возвращает 1
```

<a id="sym-1506039"></a>

## StropheWebsocketConnectionEventHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 38 · function

```
void StropheWebsocketConnectionEventHandler(xmpp_conn_t * const UnusedPtr,const xmpp_conn_event_t ConnectionEvent,const int ErrorNo,xmpp_stream_error_t * const StreamError,void * const VoidConnectionPtr)
```

AST · строки 38–71

```
44 Вызывает check(VoidConnectionPtr != nullptr)
45 Объявляет — FXmppConnectionStrophe* const ConnectionPtr = static_cast<FXmppConnectionStrophe* const>(VoidConnectionPtr);
47 Объявляет — EStropheConnectionEvent Event = EStropheConnectionEvent::Fail;
48 Выбор ветви — switch (ConnectionEvent)
50   Ветка XMPP_CONN_CONNECT
51     Записывает в Event значение EStropheConnectionEvent::Connect
52     Выходит из ближайшего цикла или switch — break;
53   Ветка XMPP_CONN_RAW_CONNECT
54     Записывает в Event значение EStropheConnectionEvent::RawConnect
55     Выходит из ближайшего цикла или switch — break;
56   Ветка XMPP_CONN_DISCONNECT
57     Записывает в Event значение EStropheConnectionEvent::Disconnect
58     Выходит из ближайшего цикла или switch — break;
59   Ветка XMPP_CONN_FAIL
60     Записывает в Event значение EStropheConnectionEvent::Fail
61     Выходит из ближайшего цикла или switch — break;
64 Вызывает ConnectionPtr->ReceiveConnectionStateChange(Event)
66 Если (StreamError != nullptr)
68   Объявляет — const FStropheError Error(*StreamError, ErrorNo);
69   Вызывает ConnectionPtr->ReceiveConnectionError(Error, Event)
```

<a id="sym-1506040"></a>

## FStropheWebsocketConnection::FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 73 · function

```
FStropheWebsocketConnection::FStropheWebsocketConnection(FStropheContext & InContext,const FString & Url)
```

AST · строки 73–98

```
74 Инициализирует — : Context(InContext)
76 Объявляет — TArray<FString> Protocols;
77 Вызывает Protocols.Add(TEXT("xmpp"))
78 Записывает в Websocket значение FWebSocketsModule::Get().CreateWebSocket(Url, Protocols)
80 Вызывает Websocket->OnConnected().AddRaw(this, &FStropheWebsocketConnection::OnWebsocketConnected)
81 Вызывает Websocket->OnConnectionError().AddRaw(this, &FStropheWebsocketConnection::OnWebsocketConnectionError)
82 Вызывает Websocket->OnClosed().AddRaw(this, &FStropheWebsocketConnection::OnWebsocketClosed)
83 Вызывает Websocket->OnRawMessage().AddRaw(this, &FStropheWebsocketConnection::OnRawMessage)
85 Вызывает checkf(Context.GetContextPtr() != nullptr, TEXT("xmpp_ctx_t is null"))
86 Записывает в XmppConnectionPtr значение xmpp_conn_new(Context.GetContextPtr())
87 Объявляет — const int32 IsWebsocket = 1;
88 Объявляет — xmpp_conn_extsock_t ExternalSocket = { &FStropheWebsocketConnection::WebsocketConnectHandler, &FStropheWebsocketConnection::WebsocketCloseHandler, &FStropheWebsocketConnection::WebsocketSendHandler, IsWebsocket, this };
97 Вызывает xmpp_conn_set_extsock_handlers(XmppConnectionPtr, &ExternalSocket)
```

<a id="sym-1506041"></a>

## FStropheWebsocketConnection::~FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 100 · function

```
FStropheWebsocketConnection::~FStropheWebsocketConnection()
```

AST · строки 100–108

```
102 Вызывает Websocket->OnConnected().RemoveAll(this)
103 Вызывает Websocket->OnConnectionError().RemoveAll(this)
104 Вызывает Websocket->OnClosed().RemoveAll(this)
105 Вызывает Websocket->OnRawMessage().RemoveAll(this)
107 Вызывает xmpp_conn_release(XmppConnectionPtr)
```

<a id="sym-1506042"></a>

## FStropheWebsocketConnection::Connect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 110 · function

```
bool FStropheWebsocketConnection::Connect(const FXmppUserJid & UserJid,const FString & Password,FXmppConnectionStrophe & ConnectionManager)
```

AST · строки 110–132

```
112 Объявляет — bool bSuccess = true;
114 Вызывает ConnectionManager.ProcessLoginStatusChange(EXmppLoginStatus::ProcessingLogin)
116 Объявляет — const FString UserJidFullPath = UserJid.GetFullPath();
117 Вызывает xmpp_conn_set_jid(XmppConnectionPtr, TCHAR_TO_UTF8(*UserJidFullPath))
118 Вызывает xmpp_conn_set_pass(XmppConnectionPtr, TCHAR_TO_UTF8(*Password))
120 Объявляет — const int Result = xmpp_extsock_connect_client(XmppConnectionPtr, StropheWebsocketConnectionEventHandler, &ConnectionManager);
121 Если (Result != XMPP_EOK)
123   Вызывает UE_LOGF(LogXmpp, Error, "Websocket failed to connect. Error %i", Result)
124   Записывает в bSuccess значение false
126   Вызывает ConnectionManager.ProcessLoginStatusChange(EXmppLoginStatus::LoggedOut)
129 Вызывает xmpp_handler_add(XmppConnectionPtr, StropheWebsocketStanzaEventHandler, nullptr, nullptr, nullptr, &ConnectionManager)
131 Возвращает bSuccess
```

<a id="sym-1506043"></a>

## FStropheWebsocketConnection::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 134 · function

```
bool FStropheWebsocketConnection::SendStanza(FStropheStanza && Stanza)
```

AST · строки 134–143

```
136 Если (!Websocket->IsConnected())
138   Возвращает false
141 Вызывает xmpp_send(XmppConnectionPtr, Stanza.GetStanzaPtr())
142 Возвращает true
```

<a id="sym-1506044"></a>

## FStropheWebsocketConnection::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 145 · function

```
void FStropheWebsocketConnection::Tick()
```

AST · строки 145–152

```
148 Если (ensureMsgf(Context.GetContextPtr() != nullptr, TEXT("xmpp_ctx_t is null")))
150   Вызывает xmpp_run_once(Context.GetContextPtr(), 0)
```

<a id="sym-1506045"></a>

## FStropheWebsocketConnection::Disconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 154 · function

```
void FStropheWebsocketConnection::Disconnect()
```

AST · строки 154–159

```
156 Вызывает xmpp_disconnect(XmppConnectionPtr)
158 Вызывает xmpp_handler_delete(XmppConnectionPtr, StropheWebsocketStanzaEventHandler)
```

<a id="sym-1506046"></a>

## FStropheWebsocketConnection::WebsocketConnectHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 161 · function

```
void FStropheWebsocketConnection::WebsocketConnectHandler(void * const Userdata)
```

AST · строки 161–165

```
163 Объявляет — FStropheWebsocketConnection* const Websocket = static_cast<FStropheWebsocketConnection* const>(Userdata);
164 Вызывает Websocket->WebsocketConnect()
```

<a id="sym-1506047"></a>

## FStropheWebsocketConnection::WebsocketCloseHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 167 · function

```
void FStropheWebsocketConnection::WebsocketCloseHandler(void * const Userdata)
```

AST · строки 167–171

```
169 Объявляет — FStropheWebsocketConnection* const Websocket = static_cast<FStropheWebsocketConnection* const>(Userdata);
170 Вызывает Websocket->WebsocketClose()
```

<a id="sym-1506048"></a>

## FStropheWebsocketConnection::WebsocketSendHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 173 · function

```
void FStropheWebsocketConnection::WebsocketSendHandler(const char * const Data,const size_t Length,void * const Userdata)
```

AST · строки 173–178

```
175 Объявляет — FStropheWebsocketConnection* const Websocket = static_cast<FStropheWebsocketConnection* const>(Userdata);
176 Вызывает Websocket->WebsocketSend(Data, Length)
```

<a id="sym-1506049"></a>

## FStropheWebsocketConnection::WebsocketConnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 180 · function

```
void FStropheWebsocketConnection::WebsocketConnect()
```

Передаёт управление Websocket->Connect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Websocket->Connect()
```

<a id="sym-1506050"></a>

## FStropheWebsocketConnection::WebsocketClose

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 185 · function

```
void FStropheWebsocketConnection::WebsocketClose()
```

Передаёт управление Websocket->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает Websocket->Close()
```

<a id="sym-1506051"></a>

## FStropheWebsocketConnection::WebsocketSend

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 190 · function

```
void FStropheWebsocketConnection::WebsocketSend(const char * const Data,const size_t Length)
```

Передаёт управление Websocket->Send с аргументами Data, Length. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает Websocket->Send(Data, Length)
```

<a id="sym-1506052"></a>

## FStropheWebsocketConnection::OnWebsocketConnected

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 195 · function

```
void FStropheWebsocketConnection::OnWebsocketConnected()
```

Передаёт управление xmpp_extsock_connected с аргументами XmppConnectionPtr. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает xmpp_extsock_connected(XmppConnectionPtr)
```

<a id="sym-1506053"></a>

## FStropheWebsocketConnection::OnWebsocketConnectionError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 200 · function

```
void FStropheWebsocketConnection::OnWebsocketConnectionError(const FString & Error)
```

AST · строки 200–203

```
202 Вызывает xmpp_extsock_connection_error(XmppConnectionPtr, TCHAR_TO_UTF8(*Error))
```

<a id="sym-1506054"></a>

## FStropheWebsocketConnection::OnWebsocketClosed

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 205 · function

```
void FStropheWebsocketConnection::OnWebsocketClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

Передаёт управление Disconnect без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Disconnect()
```

<a id="sym-1506055"></a>

## FStropheWebsocketConnection::OnRawMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.cpp, строка 210 · function

```
void FStropheWebsocketConnection::OnRawMessage(const void * Data,SIZE_T Size,SIZE_T BytesRemaining)
```

AST · строки 210–219

```
212 Вызывает xmpp_extsock_receive(XmppConnectionPtr, static_cast<const char*>(Data), Size)
213 Если (BytesRemaining == 0)
217   Вызывает xmpp_extsock_parser_reset(XmppConnectionPtr)
```

<a id="sym-1506056"></a>

## FStropheWebsocketConnection::FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 20 · prototype

```
FStropheWebsocketConnection::FStropheWebsocketConnection(FStropheContext & InContext,const FString & Url)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506040)

<a id="sym-1506057"></a>

## FStropheWebsocketConnection::~FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 21 · prototype

```
FStropheWebsocketConnection::~FStropheWebsocketConnection()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506041)

<a id="sym-1506058"></a>

## FStropheWebsocketConnection::FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 24 · prototype

```
FStropheWebsocketConnection::FStropheWebsocketConnection(const FStropheWebsocketConnection & Other)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1506059"></a>

## FStropheWebsocketConnection::FStropheWebsocketConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 25 · prototype

```
FStropheWebsocketConnection::FStropheWebsocketConnection(FStropheWebsocketConnection && Other)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1506060"></a>

## FStropheWebsocketConnection::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 26 · prototype

```
FStropheWebsocketConnection & FStropheWebsocketConnection::operator =(const FStropheWebsocketConnection & Other)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1506061"></a>

## FStropheWebsocketConnection::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 27 · prototype

```
FStropheWebsocketConnection & FStropheWebsocketConnection::operator =(FStropheWebsocketConnection && Other)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1506062"></a>

## FStropheWebsocketConnection::Connect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 36 · prototype

```
bool FStropheWebsocketConnection::Connect(const FXmppUserJid & UserJid,const FString & Password,FXmppConnectionStrophe & ConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506042)

Комментарий исходника

```
Connect to previously set url
@param UserJid username
@param Password password
@param ConnectionManager connection object that will receive the stanzas/errors

@return true if no errors were detected
```

<a id="sym-1506063"></a>

## FStropheWebsocketConnection::Disconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 38 · prototype

```
void FStropheWebsocketConnection::Disconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506045)

Комментарий исходника

```
Disconnect from the server
```

<a id="sym-1506064"></a>

## FStropheWebsocketConnection::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 41 · prototype

```
bool FStropheWebsocketConnection::SendStanza(FStropheStanza && Stanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506043)

Комментарий исходника

```
Send a stanza
```

<a id="sym-1506065"></a>

## FStropheWebsocketConnection::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 44 · prototype

```
void FStropheWebsocketConnection::Tick()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506044)

Комментарий исходника

```
Tick to process events
```

<a id="sym-1506066"></a>

## FStropheWebsocketConnection::WebsocketConnectHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 54 · prototype

```
void FStropheWebsocketConnection::WebsocketConnectHandler(void * const Userdata)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506046)

Комментарий исходника

```
Handlers for strophe external socket events
```

<a id="sym-1506067"></a>

## FStropheWebsocketConnection::WebsocketCloseHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 55 · prototype

```
void FStropheWebsocketConnection::WebsocketCloseHandler(void * const Userdata)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506047)

<a id="sym-1506068"></a>

## FStropheWebsocketConnection::WebsocketSendHandler

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 56 · prototype

```
void FStropheWebsocketConnection::WebsocketSendHandler(const char * const Data,const size_t Length,void * const Userdata)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506048)

<a id="sym-1506069"></a>

## FStropheWebsocketConnection::WebsocketConnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 58 · prototype

```
void FStropheWebsocketConnection::WebsocketConnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506049)

<a id="sym-1506070"></a>

## FStropheWebsocketConnection::WebsocketClose

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 59 · prototype

```
void FStropheWebsocketConnection::WebsocketClose()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506050)

<a id="sym-1506071"></a>

## FStropheWebsocketConnection::WebsocketSend

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 60 · prototype

```
void FStropheWebsocketConnection::WebsocketSend(const char * const Data,const size_t Length)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506051)

<a id="sym-1506072"></a>

## FStropheWebsocketConnection::OnWebsocketConnected

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 63 · prototype

```
void FStropheWebsocketConnection::OnWebsocketConnected()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506052)

Комментарий исходника

```
Handlers for websocket events
```

<a id="sym-1506073"></a>

## FStropheWebsocketConnection::OnWebsocketConnectionError

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 64 · prototype

```
void FStropheWebsocketConnection::OnWebsocketConnectionError(const FString & Error)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506053)

<a id="sym-1506074"></a>

## FStropheWebsocketConnection::OnWebsocketClosed

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 65 · prototype

```
void FStropheWebsocketConnection::OnWebsocketClosed(int32 StatusCode,const FString & Reason,bool bWasClean)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506054)

<a id="sym-1506075"></a>

## FStropheWebsocketConnection::OnRawMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/StropheWebsocketConnection.h, строка 66 · prototype

```
void FStropheWebsocketConnection::OnRawMessage(const void * Data,SIZE_T Size,SIZE_T BytesRemaining)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506055)

<a id="sym-1506076"></a>

## FXmppConnectionStrophe::FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 21 · function

```
FXmppConnectionStrophe::FXmppConnectionStrophe()
```

AST · строки 21–31

```
22 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , LoginStatus(EXmppLoginStatus::NotStarted)
25 Записывает в MessagesStrophe значение MakeShared<FXmppMessagesStrophe, ESPMode::ThreadSafe>(*this)
26 Записывает в MultiUserChatStrophe значение MakeShared<FXmppMultiUserChatStrophe, ESPMode::ThreadSafe>(*this)
27 Записывает в PingStrophe значение MakeShared<FXmppPingStrophe, ESPMode::ThreadSafe>(*this)
28 Записывает в PresenceStrophe значение MakeShared<FXmppPresenceStrophe, ESPMode::ThreadSafe>(*this)
29 Записывает в PrivateChatStrophe значение MakeShared<FXmppPrivateChatStrophe, ESPMode::ThreadSafe>(*this)
30 Записывает в PubSubStrophe значение MakeShared<FXmppPubSubStrophe, ESPMode::ThreadSafe>(*this)
```

<a id="sym-1506077"></a>

## FXmppConnectionStrophe::~FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 33 · function

```
FXmppConnectionStrophe::~FXmppConnectionStrophe()
```

AST · строки 33–45

```
36 Если (StropheThread.IsValid())
38   Вызывает StopXmppThread()
41 Если (WebsocketConnection.IsValid())
43   Вызывает WebsocketConnection.Reset()
```

<a id="sym-1506078"></a>

## FXmppConnectionStrophe::SetServer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 47 · function

```
void FXmppConnectionStrophe::SetServer(const FXmppServer & NewServerConfiguration)
```

AST · строки 47–51

```
49 Записывает в ServerConfiguration значение NewServerConfiguration
50 Записывает в ServerConfiguration.ClientResource значение FXmppUserJid::CreateResource(ServerConfiguration.AppId, ServerConfiguration.Platform, ServerConfiguration.PlatformUserId)
```

<a id="sym-1506079"></a>

## FXmppConnectionStrophe::GetServer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 53 · function

```
const FXmppServer & FXmppConnectionStrophe::GetServer() const
```

Границы Ctags · строки 53–56

```
55 Возвращает ServerConfiguration
```

<a id="sym-1506080"></a>

## FXmppConnectionStrophe::Login

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 58 · function

```
void FXmppConnectionStrophe::Login(const FString & UserId,const FString & Auth)
```

AST · строки 58–118

```
60 Объявляет — FString ErrorStr;
62 Объявляет — FXmppUserJid NewJid(UserId, ServerConfiguration.Domain, ServerConfiguration.ClientResource);
63 Если (!NewJid.IsValid())
65   Записывает в ErrorStr значение FString::Printf(TEXT("Invalid Jid %s"), *UserJid.GetFullPath())
67 Иначе
69   Вызывает UE_LOGF(LogXmpp, Log, "Starting Login on connection")
70   Вызывает UE_LOGF(LogXmpp, Log, "  Server = %ls:%d", *ServerConfiguration.ServerAddr, ServerConfiguration.ServerPort)
71   Вызывает UE_LOGF(LogXmpp, Log, "  User = %ls", *NewJid.ToDebugString())
73   Если (LoginStatus == EXmppLoginStatus::ProcessingLogin)
75     Записывает в ErrorStr значение TEXT("Still processing last login")
77   Иначе
77     Если (LoginStatus == EXmppLoginStatus::ProcessingLogout)
79       Записывает в ErrorStr значение TEXT("Still processing last logout")
81     Иначе
81       Если (LoginStatus == EXmppLoginStatus::LoggedIn)
83         Вызывает UE_LOGF(LogXmpp, Log, "Reusing existing connection for Jid=%ls", *GetUserJid().ToDebugString())
85         Вызывает OnLoginComplete().Broadcast(GetUserJid(), true, FString())
86         Вызывает OnLoginChanged().Broadcast(GetUserJid(), EXmppLoginStatus::LoggedIn)
87         Вызывает ReconnectLogin()
88         Завершает вызов без значения
90       Иначе
93         Если (StropheThread.IsValid() || WebsocketConnection.IsValid())
95           Вызывает Logout()
98         Записывает в UserJid значение MoveTemp(NewJid)
99         Записывает в MucDomain значение FString::Printf(TEXT("muc.%s"), *ServerConfiguration.Domain)
101         Если (ServerConfiguration.ServerAddr.StartsWith(TEXT("wss://")) || ServerConfiguration.ServerAddr.StartsWith(TEXT("ws://")))
103           Записывает в WebsocketConnection значение MakeUnique<FStropheWebsocketConnection>(StropheContext, FString::Printf(TEXT("%s:%i"), *ServerConfiguration.ServerAddr, ServerConfiguration.ServerPort))
104           Вызывает WebsocketConnection->Connect(UserJid, Auth, *this)
106         Иначе
108           Вызывает StartXmppThread(UserJid, Auth)
113 Если (!ErrorStr.IsEmpty())
115   Вызывает UE_LOGF(LogXmpp, Warning, "Login failed. %ls", *ErrorStr)
116   Вызывает OnLoginComplete().Broadcast(GetUserJid(), false, ErrorStr)
```

<a id="sym-1506081"></a>

## FXmppConnectionStrophe::ReconnectLogin

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 120 · function

```
void FXmppConnectionStrophe::ReconnectLogin()
```

AST · строки 120–128

```
122 Вызывает MessagesStrophe->OnReconnect()
123 Вызывает MultiUserChatStrophe->OnReconnect()
124 Вызывает PingStrophe->OnReconnect()
125 Вызывает PresenceStrophe->OnReconnect()
126 Вызывает PrivateChatStrophe->OnReconnect()
127 Вызывает PubSubStrophe->OnReconnect()
```

<a id="sym-1506082"></a>

## FXmppConnectionStrophe::Logout

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 130 · function

```
void FXmppConnectionStrophe::Logout()
```

AST · строки 130–148

```
132 Если (StropheThread.IsValid())
134   Вызывает StopXmppThread()
137 Если (WebsocketConnection.IsValid())
139   Вызывает WebsocketConnection.Reset()
142 Вызывает MessagesStrophe->OnDisconnect()
143 Вызывает MultiUserChatStrophe->OnDisconnect()
144 Вызывает PingStrophe->OnDisconnect()
145 Вызывает PresenceStrophe->OnDisconnect()
146 Вызывает PrivateChatStrophe->OnDisconnect()
147 Вызывает PubSubStrophe->OnDisconnect()
```

<a id="sym-1506083"></a>

## FXmppConnectionStrophe::GetLoginStatus

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 150 · function

```
EXmppLoginStatus::Type FXmppConnectionStrophe::GetLoginStatus() const
```

AST · строки 150–161

```
152 Объявляет — EXmppLoginStatus::Type CurrentLoginStatus = LoginStatus;
153 Если (CurrentLoginStatus == EXmppLoginStatus::LoggedIn || CurrentLoginStatus == EXmppLoginStatus::ProcessingLogin)
155   Возвращает CurrentLoginStatus
157 Иначе
159   Возвращает EXmppLoginStatus::LoggedOut
```

<a id="sym-1506084"></a>

## FXmppConnectionStrophe::GetUserJid

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 163 · function

```
const FXmppUserJid & FXmppConnectionStrophe::GetUserJid() const
```

Границы Ctags · строки 163–166

```
165 Возвращает UserJid
```

<a id="sym-1506085"></a>

## FXmppConnectionStrophe::Messages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 168 · function

```
IXmppMessagesPtr FXmppConnectionStrophe::Messages()
```

AST · строки 168–171

```
170 Возвращает MessagesStrophe
```

<a id="sym-1506086"></a>

## FXmppConnectionStrophe::MultiUserChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 173 · function

```
IXmppMultiUserChatPtr FXmppConnectionStrophe::MultiUserChat()
```

AST · строки 173–176

```
175 Возвращает MultiUserChatStrophe
```

<a id="sym-1506087"></a>

## FXmppConnectionStrophe::Presence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 178 · function

```
IXmppPresencePtr FXmppConnectionStrophe::Presence()
```

AST · строки 178–181

```
180 Возвращает PresenceStrophe
```

<a id="sym-1506088"></a>

## FXmppConnectionStrophe::PrivateChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 183 · function

```
IXmppChatPtr FXmppConnectionStrophe::PrivateChat()
```

AST · строки 183–186

```
185 Возвращает PrivateChatStrophe
```

<a id="sym-1506089"></a>

## FXmppConnectionStrophe::PubSub

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 188 · function

```
IXmppPubSubPtr FXmppConnectionStrophe::PubSub()
```

AST · строки 188–191

```
190 Возвращает PubSubStrophe
```

<a id="sym-1506090"></a>

## FXmppConnectionStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 193 · function

```
bool FXmppConnectionStrophe::Tick(float DeltaTime)
```

AST · строки 193–219

```
195 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppConnectionStrophe_Tick)
198 Если (RequestLogout)
200   Записывает в RequestLogout значение false
201   Вызывает Logout()
204 Цикл с условием — while (!IncomingLoginStatusChanges.IsEmpty())
206   Объявляет — EXmppLoginStatus::Type NewLoginStatus;
207   Если (IncomingLoginStatusChanges.Dequeue(NewLoginStatus))
209     Вызывает ProcessLoginStatusChange(NewLoginStatus)
213 Если (WebsocketConnection.IsValid())
215   Вызывает WebsocketConnection->Tick()
218 Возвращает true
```

<a id="sym-1506091"></a>

## FXmppConnectionStrophe::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 221 · function

```
bool FXmppConnectionStrophe::SendStanza(FStropheStanza && Stanza)
```

AST · строки 221–253

```
223 Если (LoginStatus != EXmppLoginStatus::LoggedIn)
225   Возвращает false
228 Вызывает OnStanzaSent().Broadcast(Stanza)
229 Объявляет — bool bQueuedStanzaToBeSent = true;
230 Если (StropheThread.IsValid())
232   Записывает в bQueuedStanzaToBeSent значение StropheThread->SendStanza(MoveTemp(Stanza))
234 Иначе
234   Если (WebsocketConnection.IsValid())
236     Записывает в bQueuedStanzaToBeSent значение WebsocketConnection->SendStanza(MoveTemp(Stanza))
238   Иначе
240     Возвращает false
243 Если (bQueuedStanzaToBeSent)
246   Если (PingStrophe.IsValid())
248     Вызывает PingStrophe->ResetPingTimer()
252 Возвращает bQueuedStanzaToBeSent
```

<a id="sym-1506092"></a>

## FXmppConnectionStrophe::StartXmppThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 255 · function

```
void FXmppConnectionStrophe::StartXmppThread(const FXmppUserJid & ConnectionUser,const FString & ConnectionAuth)
```

AST · строки 255–260

```
257 Вызывает UE_LOGF(LogXmpp, Log, "Starting Strophe XMPP thread")
259 Записывает в StropheThread значение MakeUnique<FXmppStropheThread>(*this, ConnectionUser, ConnectionAuth, ServerConfiguration)
```

<a id="sym-1506093"></a>

## FXmppConnectionStrophe::StopXmppThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 262 · function

```
void FXmppConnectionStrophe::StopXmppThread()
```

AST · строки 262–267

```
264 Вызывает UE_LOGF(LogXmpp, Log, "Stopping Strophe XMPP thread")
266 Вызывает StropheThread.Reset()
```

<a id="sym-1506094"></a>

## FXmppConnectionStrophe::ReceiveConnectionStateChange

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 269 · function

```
void FXmppConnectionStrophe::ReceiveConnectionStateChange(EStropheConnectionEvent StateChange,bool bQueue)
```

AST · строки 269–295

```
271 Объявляет — EXmppLoginStatus::Type NewLoginStatus = EXmppLoginStatus::LoggedOut;
272 Выбор ветви — switch (StateChange)
274   Ветка EStropheConnectionEvent::Connect
275   Ветка EStropheConnectionEvent::RawConnect
276     Записывает в NewLoginStatus значение EXmppLoginStatus::LoggedIn
277     Выходит из ближайшего цикла или switch — break;
278   Ветка EStropheConnectionEvent::Disconnect
279   Ветка EStropheConnectionEvent::Fail
280     Записывает в NewLoginStatus значение EXmppLoginStatus::LoggedOut
281     Записывает в RequestLogout значение true
282     Выходит из ближайшего цикла или switch — break;
285 Если (bQueue)
287   Вызывает UE_LOGF(LogXmpp, Log, "Strophe XMPP thread received state change Was: %ls Now: %ls", EXmppLoginStatus::ToString(LoginStatus), EXmppLoginStatus::ToString(NewLoginStatus))
289   Вызывает QueueNewLoginStatus(NewLoginStatus)
291 Иначе
293   Вызывает ProcessLoginStatusChange(NewLoginStatus)
```

<a id="sym-1506095"></a>

## FXmppConnectionStrophe::ReceiveConnectionError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 297 · function

```
void FXmppConnectionStrophe::ReceiveConnectionError(const FStropheError & Error,EStropheConnectionEvent Event)
```

AST · строки 297–300

```
299 Вызывает UE_LOGF(LogXmpp, Error, "Received Strophe XMPP Stanza %ls with error %ls", *Error.GetStanza().GetName(), *Error.GetErrorString())
```

<a id="sym-1506096"></a>

## FXmppConnectionStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 302 · function

```
void FXmppConnectionStrophe::ReceiveStanza(const FStropheStanza & Stanza)
```

AST · строки 302–363

```
304 Вызывает UE_LOGF(LogXmpp, Verbose, "Received Strophe XMPP Stanza %ls", *Stanza.GetName())
305 Вызывает OnStanzaReceived().Broadcast(Stanza)
307 Если (PingStrophe.IsValid() && ServerConfiguration.bResetPingTimeoutOnReceiveStanza)
309   Вызывает PingStrophe->ResetPingTimer()
313 Если (MessagesStrophe.IsValid())
315   Если (MessagesStrophe->ReceiveStanza(Stanza))
317     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by Messages", *Stanza.GetName())
318     Завершает вызов без значения
321 Если (MultiUserChatStrophe.IsValid())
323   Если (MultiUserChatStrophe->ReceiveStanza(Stanza))
325     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by MultiUserChat", *Stanza.GetName())
326     Завершает вызов без значения
329 Если (PingStrophe.IsValid())
331   Если (PingStrophe->ReceiveStanza(Stanza))
333     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by Ping", *Stanza.GetName())
334     Завершает вызов без значения
337 Если (PresenceStrophe.IsValid())
339   Если (PresenceStrophe->ReceiveStanza(Stanza))
341     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by Presence", *Stanza.GetName())
342     Завершает вызов без значения
345 Если (PrivateChatStrophe.IsValid())
347   Если (PrivateChatStrophe->ReceiveStanza(Stanza))
349     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by PrivateChat", *Stanza.GetName())
350     Завершает вызов без значения
353 Если (PubSubStrophe.IsValid())
355   Если (PubSubStrophe->ReceiveStanza(Stanza))
357     Вызывает UE_LOGF(LogXmpp, VeryVerbose, "%ls Stanza handled by PubSub", *Stanza.GetName())
358     Завершает вызов без значения
362 Вызывает UE_LOGF(LogXmpp, Warning, "%ls Stanza left unhandled", *Stanza.GetName())
```

<a id="sym-1506097"></a>

## FXmppConnectionStrophe::QueueNewLoginStatus

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 365 · function

```
void FXmppConnectionStrophe::QueueNewLoginStatus(EXmppLoginStatus::Type NewStatus)
```

Передаёт управление IncomingLoginStatusChanges.Enqueue с аргументами NewStatus. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает IncomingLoginStatusChanges.Enqueue(NewStatus)
```

<a id="sym-1506098"></a>

## FXmppConnectionStrophe::ProcessLoginStatusChange

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 370 · function

```
void FXmppConnectionStrophe::ProcessLoginStatusChange(EXmppLoginStatus::Type NewLoginStatus)
```

AST · строки 370–407

```
372 Объявляет — EXmppLoginStatus::Type OldLoginStatus = LoginStatus;
373 Если (OldLoginStatus != NewLoginStatus)
375   Вызывает UE_LOGF(LogXmpp, Log, "Strophe processing LoginStatus change Was: %ls Now: %ls", EXmppLoginStatus::ToString(OldLoginStatus), EXmppLoginStatus::ToString(NewLoginStatus))
378   Записывает в LoginStatus значение NewLoginStatus
380   Если (NewLoginStatus == EXmppLoginStatus::LoggedIn)
382     Вызывает UE_LOGF(LogXmpp, Log, "Logged IN JID=%ls", *GetUserJid().ToDebugString())
383     Если (OldLoginStatus == EXmppLoginStatus::ProcessingLogin)
385       Вызывает OnLoginComplete().Broadcast(GetUserJid(), true, FString())
387     Вызывает OnLoginChanged().Broadcast(GetUserJid(), EXmppLoginStatus::LoggedIn)
389   Иначе
389     Если (NewLoginStatus == EXmppLoginStatus::LoggedOut)
391       Вызывает UE_LOGF(LogXmpp, Log, "Logged OUT JID=%ls", *GetUserJid().ToDebugString())
392       Если (OldLoginStatus == EXmppLoginStatus::ProcessingLogin)
394         Вызывает OnLoginComplete().Broadcast(GetUserJid(), false, FString())
396       Иначе
396         Если (OldLoginStatus == EXmppLoginStatus::ProcessingLogout)
398           Вызывает OnLogoutComplete().Broadcast(GetUserJid(), true, FString())
400       Если (OldLoginStatus == EXmppLoginStatus::LoggedIn || OldLoginStatus == EXmppLoginStatus::ProcessingLogout)
403         Вызывает OnLoginChanged().Broadcast(GetUserJid(), EXmppLoginStatus::LoggedOut)
```

<a id="sym-1506099"></a>

## FXmppConnectionStrophe::DumpState

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.cpp, строка 409 · function

```
void FXmppConnectionStrophe::DumpState() const
```

AST · строки 409–412

```
411 Вызывает UE_LOGF(LogXmpp, Warning, "JID=%ls Status=%ls", *GetUserJid().ToDebugString(), EXmppLoginStatus::ToString(GetLoginStatus()))
```

<a id="sym-1506100"></a>

## FXmppConnectionStrophe::FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 33 · prototype

```
FXmppConnectionStrophe::FXmppConnectionStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506076)

Комментарий исходника

```
FXmppConnectionStrophe
```

<a id="sym-1506101"></a>

## FXmppConnectionStrophe::~FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 34 · prototype

```
FXmppConnectionStrophe::~FXmppConnectionStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506077)

<a id="sym-1506102"></a>

## FXmppConnectionStrophe::FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 35 · prototype

```
FXmppConnectionStrophe::FXmppConnectionStrophe(const FXmppConnectionStrophe & Other)
```

Явное объявление · строки 35–35

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1506103"></a>

## FXmppConnectionStrophe::FXmppConnectionStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 36 · prototype

```
FXmppConnectionStrophe::FXmppConnectionStrophe(FXmppConnectionStrophe && Other)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1506104"></a>

## FXmppConnectionStrophe::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 37 · prototype

```
FXmppConnectionStrophe & FXmppConnectionStrophe::operator =(const FXmppConnectionStrophe & Other)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1506105"></a>

## FXmppConnectionStrophe::operator =

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 38 · prototype

```
FXmppConnectionStrophe & FXmppConnectionStrophe::operator =(FXmppConnectionStrophe && Other)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1506106"></a>

## FXmppConnectionStrophe::SetServer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 43 · prototype

```
void FXmppConnectionStrophe::SetServer(const FXmppServer & NewServerConfiguration)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506078)

Комментарий исходника

```
IXmppConnection
```

<a id="sym-1506107"></a>

## FXmppConnectionStrophe::GetServer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 44 · prototype

```
const FXmppServer & FXmppConnectionStrophe::GetServer() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506079)

<a id="sym-1506108"></a>

## FXmppConnectionStrophe::Login

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 46 · prototype

```
void FXmppConnectionStrophe::Login(const FString & UserId,const FString & Auth)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506080)

<a id="sym-1506109"></a>

## FXmppConnectionStrophe::Logout

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 47 · prototype

```
void FXmppConnectionStrophe::Logout()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506082)

<a id="sym-1506110"></a>

## FXmppConnectionStrophe::GetLoginStatus

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 49 · prototype

```
EXmppLoginStatus::Type FXmppConnectionStrophe::GetLoginStatus() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506083)

<a id="sym-1506111"></a>

## FXmppConnectionStrophe::GetUserJid

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 51 · prototype

```
const FXmppUserJid & FXmppConnectionStrophe::GetUserJid() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506084)

<a id="sym-1506112"></a>

## FXmppConnectionStrophe::OnLoginComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 53 · function

```
FOnXmppLoginComplete & FXmppConnectionStrophe::OnLoginComplete()
```

Границы Ctags · строки 53–53

```
53 Возвращает OnXmppLoginCompleteDelegate
```

<a id="sym-1506113"></a>

## FXmppConnectionStrophe::OnLoginChanged

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 54 · function

```
FOnXmppLoginChanged & FXmppConnectionStrophe::OnLoginChanged()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnXmppLoginChangedDelegate
```

<a id="sym-1506114"></a>

## FXmppConnectionStrophe::OnLogoutComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 55 · function

```
FOnXmppLogoutComplete & FXmppConnectionStrophe::OnLogoutComplete()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnXmppLogoutCompleteDelegate
```

<a id="sym-1506115"></a>

## FXmppConnectionStrophe::OnStanzaSent

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 56 · function

```
FOnXmppStanzaSent & FXmppConnectionStrophe::OnStanzaSent()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnXmppStanzaSentDelegate
```

<a id="sym-1506116"></a>

## FXmppConnectionStrophe::OnStanzaReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 57 · function

```
FOnXmppStanzaReceived & FXmppConnectionStrophe::OnStanzaReceived()
```

Границы Ctags · строки 57–57

```
57 Возвращает OnXmppStanzaReceivedDelegate
```

<a id="sym-1506117"></a>

## FXmppConnectionStrophe::Messages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 59 · prototype

```
IXmppMessagesPtr FXmppConnectionStrophe::Messages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506085)

<a id="sym-1506118"></a>

## FXmppConnectionStrophe::MultiUserChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 60 · prototype

```
IXmppMultiUserChatPtr FXmppConnectionStrophe::MultiUserChat()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506086)

<a id="sym-1506119"></a>

## FXmppConnectionStrophe::Presence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 61 · prototype

```
IXmppPresencePtr FXmppConnectionStrophe::Presence()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506087)

<a id="sym-1506120"></a>

## FXmppConnectionStrophe::PrivateChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 62 · prototype

```
IXmppChatPtr FXmppConnectionStrophe::PrivateChat()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506088)

<a id="sym-1506121"></a>

## FXmppConnectionStrophe::PubSub

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 63 · prototype

```
IXmppPubSubPtr FXmppConnectionStrophe::PubSub()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506089)

<a id="sym-1506122"></a>

## FXmppConnectionStrophe::DumpState

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 65 · prototype

```
void FXmppConnectionStrophe::DumpState() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506099)

<a id="sym-1506123"></a>

## FXmppConnectionStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 68 · prototype

```
bool FXmppConnectionStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506090)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506124"></a>

## FXmppConnectionStrophe::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 70 · prototype

```
bool FXmppConnectionStrophe::SendStanza(FStropheStanza && Stanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506091)

<a id="sym-1506125"></a>

## FXmppConnectionStrophe::StartXmppThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 72 · prototype

```
void FXmppConnectionStrophe::StartXmppThread(const FXmppUserJid & ConnectionUser,const FString & ConnectionAuth)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506092)

<a id="sym-1506126"></a>

## FXmppConnectionStrophe::StopXmppThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 73 · prototype

```
void FXmppConnectionStrophe::StopXmppThread()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506093)

<a id="sym-1506127"></a>

## FXmppConnectionStrophe::ReceiveConnectionStateChange

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 77 · prototype

```
void FXmppConnectionStrophe::ReceiveConnectionStateChange(EStropheConnectionEvent Event,bool bQueue=true)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506094)

<a id="sym-1506128"></a>

## FXmppConnectionStrophe::ReceiveConnectionError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 78 · prototype

```
void FXmppConnectionStrophe::ReceiveConnectionError(const FStropheError & Error,EStropheConnectionEvent Event)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506095)

<a id="sym-1506129"></a>

## FXmppConnectionStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 79 · prototype

```
void FXmppConnectionStrophe::ReceiveStanza(const FStropheStanza & Stanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506096)

<a id="sym-1506130"></a>

## FXmppConnectionStrophe::QueueNewLoginStatus

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 80 · prototype

```
void FXmppConnectionStrophe::QueueNewLoginStatus(EXmppLoginStatus::Type NewStatus)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506097)

<a id="sym-1506131"></a>

## FXmppConnectionStrophe::ProcessLoginStatusChange

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 81 · prototype

```
void FXmppConnectionStrophe::ProcessLoginStatusChange(EXmppLoginStatus::Type NewLoginStatus)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506098)

<a id="sym-1506132"></a>

## FXmppConnectionStrophe::GetContext

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 84 · function

```
const FStropheContext & FXmppConnectionStrophe::GetContext() const
```

Границы Ctags · строки 84–84

```
84 Возвращает StropheContext
```

<a id="sym-1506133"></a>

## FXmppConnectionStrophe::GetMucDomain

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 87 · function

```
const FString & FXmppConnectionStrophe::GetMucDomain() const
```

Границы Ctags · строки 87–87

```
87 Возвращает MucDomain
```

<a id="sym-1506134"></a>

## FXmppConnectionStrophe::ReconnectLogin

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppConnectionStrophe.h, строка 91 · prototype

```
void FXmppConnectionStrophe::ReconnectLogin()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506081)

Комментарий исходника

```
Notify that Login was triggered again while already connected
```

<a id="sym-1506135"></a>

## FXmppMessagesStrophe::FXmppMessagesStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 25 · function

```
FXmppMessagesStrophe::FXmppMessagesStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 25–29

```
26 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager)
28 Пустое тело функции.
```

<a id="sym-1506136"></a>

## FXmppMessagesStrophe::~FXmppMessagesStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 31 · function

```
FXmppMessagesStrophe::~FXmppMessagesStrophe()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает CleanupMessages()
```

<a id="sym-1506137"></a>

## FXmppMessagesStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 36 · function

```
void FXmppMessagesStrophe::OnDisconnect()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает CleanupMessages()
```

<a id="sym-1506138"></a>

## FXmppMessagesStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 41 · function

```
void FXmppMessagesStrophe::OnReconnect()
```

AST · строки 41–44

```
42 Пустое тело функции.
```

<a id="sym-1506139"></a>

## FXmppMessagesStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 46 · function

```
bool FXmppMessagesStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 46–62

```
48 Если (IncomingStanza.GetName() != Strophe::SN_MESSAGE || // Must be a message IncomingStanza.GetType() == Strophe::ST_CHAT || // Filter Chat messages IncomingStanza.GetType() == Strophe::ST_GROUPCHAT)
52   Возвращает false
55 Объявляет — const TOptional<const FStropheStanza> ErrorStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_ERROR);
56 Если (ErrorStanza.IsSet())
58   Возвращает HandleMessageErrorStanza(ErrorStanza.GetValue())
61 Возвращает HandleMessageStanza(IncomingStanza)
```

<a id="sym-1506140"></a>

## FXmppMessagesStrophe::HandleMessageStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 64 · function

```
bool FXmppMessagesStrophe::HandleMessageStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 64–114

```
66 Объявляет — FXmppMessage Message;
67 Записывает в Message.FromJid значение IncomingStanza.GetFrom()
68 Записывает в Message.ToJid значение IncomingStanza.GetTo()
70 Объявляет — TOptional<FString> BodyText = IncomingStanza.GetBodyText();
71 Если (!BodyText.IsSet())
73   Возвращает true
76 Объявляет — auto JsonReader = TJsonReaderFactory<>::Create(MoveTemp(BodyText.GetValue()));
77 Объявляет — TSharedPtr<FJsonObject> JsonBody;
78 Если (FJsonSerializer::Deserialize(JsonReader, JsonBody) && JsonBody.IsValid())
81   Вызывает JsonBody->TryGetStringField(TEXT("type"), Message.Type)
82   Объявляет — const TSharedPtr<FJsonObject>* JsonPayload = NULL;
83   Если (JsonBody->TryGetObjectField(TEXT("payload"), JsonPayload) && JsonPayload != NULL && (*JsonPayload).IsValid())
87     Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&Message.Payload);
88     Вызывает FJsonSerializer::Serialize((*JsonPayload).ToSharedRef(), JsonWriter)
89     Вызывает JsonWriter->Close()
91   Иначе
91     Если (JsonBody->TryGetStringField(TEXT("payload"), Message.Payload))
95     Иначе
98       Записывает в Message.Payload значение IncomingStanza.GetBodyText().GetValue()
100   Объявляет — FString TimestampStr;
101   Если (JsonBody->TryGetStringField(TEXT("timestamp"), TimestampStr))
103     Вызывает FDateTime::ParseIso8601(*TimestampStr, Message.Timestamp)
106 Иначе
108   Вызывает UE_LOGF(LogXmpp, Warning, "Message: Failed to Deserialize JsonBody %ls", *IncomingStanza.GetBodyText().GetValue())
111 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
112 Вызывает IncomingMessages.Enqueue(MakeUnique<FXmppMessage>(MoveTemp(Message)))
113 Возвращает true
```

<a id="sym-1506141"></a>

## FXmppMessagesStrophe::HandleMessageErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 116 · function

```
bool FXmppMessagesStrophe::HandleMessageErrorStanza(const FStropheStanza & ErrorStanza)
```

AST · строки 116–144

```
118 Объявляет — TArray<FStropheStanza> ErrorList = ErrorStanza.GetChildren();
119 Если (ErrorList.Num() > 0)
121   Перебор — for (const FStropheStanza& ErrorItem : ErrorList)
123     Объявляет — const FString ErrorName = ErrorItem.GetName();
124     Объявляет — FString OutError;
126     Если (ErrorName == Strophe::SN_RECIPIENT_UNAVAILABLE)
128       Записывает в OutError значение TEXT("The recipient is no longer available.")
130     Иначе
132       Объявляет — const FString ErrorStanzaText = ErrorItem.GetText();
133       Записывает в OutError значение FString::Printf(TEXT("Unknown Error %s: %s"), *ErrorName, *ErrorStanzaText)
136     Вызывает UE_LOGF(LogXmpp, Error, "Message: Received error %ls", *OutError)
139 Иначе
141   Вызывает UE_LOGF(LogXmpp, Warning, "Received unknown message stanza error")
143 Возвращает true
```

<a id="sym-1506142"></a>

## FXmppMessagesStrophe::SendMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 146 · function

```
bool FXmppMessagesStrophe::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const FString & Payload,bool bPayloadIsSerializedJson)
```

AST · строки 146–185

```
148 Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
150   Возвращает false
153 Если (!RecipientId.IsValid())
155   Вызывает UE_LOGF(LogXmpp, Warning, "Unable to send message. Invalid jid: %ls", *RecipientId.ToDebugString())
156   Возвращает false
159 Объявляет — FStropheStanza MessageStanza(ConnectionManager, Strophe::SN_MESSAGE);
161 Вызывает MessageStanza.SetId(FGuid::NewGuid().ToString())
162 Вызывает MessageStanza.SetTo(RecipientId)
164 Объявляет — FString StanzaText;
165 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR> >::Create(&StanzaText);
166 Вызывает JsonWriter->WriteObjectStart()
167 Вызывает JsonWriter->WriteValue(TEXT("type"), Type)
168 Если (bPayloadIsSerializedJson)
170   Вызывает JsonWriter->WriteIdentifierPrefix(TEXT("payload"))
171   Вызывает JsonWriter->WriteRawJSONValue(Payload)
173 Иначе
175   Вызывает JsonWriter->WriteValue(TEXT("payload"), Payload)
177 Вызывает JsonWriter->WriteValue(TEXT("timestamp"), FDateTime::UtcNow().ToIso8601())
178 Вызывает JsonWriter->WriteObjectEnd()
179 Вызывает JsonWriter->Close()
181 Вызывает MessageStanza.AddBodyWithText(StanzaText)
184 Возвращает ConnectionManager.SendStanza(MoveTemp(MessageStanza))
```

<a id="sym-1506143"></a>

## FXmppMessagesStrophe::SendMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 187 · function

```
bool FXmppMessagesStrophe::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const TSharedRef<FJsonObject> & Payload)
```

AST · строки 187–194

```
189 Объявляет — FString SerializedPayload;
190 Объявляет — auto JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&SerializedPayload);
191 Вызывает verify(FJsonSerializer::Serialize(Payload, JsonWriter))
193 Возвращает SendMessage(RecipientId, Type, SerializedPayload, true)
```

<a id="sym-1506144"></a>

## FXmppMessagesStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 196 · function

```
bool FXmppMessagesStrophe::Tick(float DeltaTime)
```

AST · строки 196–211

```
198 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppMessagesStrophe_Tick)
200 Цикл с условием — while (!IncomingMessages.IsEmpty())
202   Объявляет — TUniquePtr<FXmppMessage> Message;
203   Если (IncomingMessages.Dequeue(Message))
205     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
206     Вызывает OnMessageReceived(MoveTemp(Message))
210 Возвращает true
```

<a id="sym-1506145"></a>

## FXmppMessagesStrophe::OnMessageReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 213 · function

```
void FXmppMessagesStrophe::OnMessageReceived(TUniquePtr<FXmppMessage> && Message)
```

AST · строки 213–217

```
215 Объявляет — const TSharedRef<FXmppMessage> MessageRef = MakeShareable(Message.Release());
216 Вызывает OnMessageReceivedDelegate.Broadcast(ConnectionManager.AsShared(), MessageRef->FromJid, MessageRef)
```

<a id="sym-1506146"></a>

## FXmppMessagesStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.cpp, строка 219 · function

```
void FXmppMessagesStrophe::CleanupMessages()
```

AST · строки 219–227

```
221 Цикл с условием — while (!IncomingMessages.IsEmpty())
223   Объявляет — TUniquePtr<FXmppMessage> Message;
224   Вызывает IncomingMessages.Dequeue(Message)
225   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
```

<a id="sym-1506147"></a>

## FXmppMessagesStrophe::FXmppMessagesStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 22 · prototype

```
FXmppMessagesStrophe::FXmppMessagesStrophe(FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506135)

Комментарий исходника

```
FXmppMessagesStrophe
```

<a id="sym-1506148"></a>

## FXmppMessagesStrophe::~FXmppMessagesStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 23 · prototype

```
FXmppMessagesStrophe::~FXmppMessagesStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506136)

<a id="sym-1506149"></a>

## FXmppMessagesStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 26 · prototype

```
bool FXmppMessagesStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506139)

Комментарий исходника

```
XMPP Thread
```

<a id="sym-1506150"></a>

## FXmppMessagesStrophe::HandleMessageStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 27 · prototype

```
bool FXmppMessagesStrophe::HandleMessageStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506140)

<a id="sym-1506151"></a>

## FXmppMessagesStrophe::HandleMessageErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 28 · prototype

```
bool FXmppMessagesStrophe::HandleMessageErrorStanza(const FStropheStanza & ErrorStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506141)

<a id="sym-1506152"></a>

## FXmppMessagesStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 31 · prototype

```
void FXmppMessagesStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506137)

Комментарий исходника

```
Game Thread
```

<a id="sym-1506153"></a>

## FXmppMessagesStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 32 · prototype

```
void FXmppMessagesStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506138)

<a id="sym-1506154"></a>

## FXmppMessagesStrophe::SendMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 35 · prototype

```
bool FXmppMessagesStrophe::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const FString & Payload,bool bPayloadIsSerializedJson=false)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506142)

Комментарий исходника

```
IXmppMessages
```

<a id="sym-1506155"></a>

## FXmppMessagesStrophe::SendMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 36 · prototype

```
bool FXmppMessagesStrophe::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const TSharedRef<class FJsonObject> & Payload)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506143)

<a id="sym-1506156"></a>

## FXmppMessagesStrophe::OnReceiveMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 37 · function

```
FOnXmppMessageReceived & FXmppMessagesStrophe::OnReceiveMessage()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnMessageReceivedDelegate
```

<a id="sym-1506157"></a>

## FXmppMessagesStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 40 · prototype

```
bool FXmppMessagesStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506144)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506158"></a>

## FXmppMessagesStrophe::OnMessageReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 43 · prototype

```
void FXmppMessagesStrophe::OnMessageReceived(TUniquePtr<FXmppMessage> && Message)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506145)

<a id="sym-1506159"></a>

## FXmppMessagesStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMessagesStrophe.h, строка 46 · prototype

```
void FXmppMessagesStrophe::CleanupMessages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506146)

Комментарий исходника

```
Remove pending messages and engine KeepAwake calls
```

<a id="sym-1506160"></a>

## FXmppMultiUserChatStrophe::FXmppMultiUserChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 20 · function

```
FXmppMultiUserChatStrophe::FXmppMultiUserChatStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 20–25

```
21 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager)
23 Пустое тело функции.
```

<a id="sym-1506161"></a>

## FXmppMultiUserChatStrophe::~FXmppMultiUserChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 27 · function

```
FXmppMultiUserChatStrophe::~FXmppMultiUserChatStrophe()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает CleanupMessages()
```

<a id="sym-1506162"></a>

## FXmppMultiUserChatStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 32 · function

```
void FXmppMultiUserChatStrophe::OnDisconnect()
```

AST · строки 32–38

```
34 Вызывает CleanupMessages()
36 Вызывает Chatrooms.Empty()
37 Вызывает PendingRoomCreateConfigs.Empty()
```

<a id="sym-1506163"></a>

## FXmppMultiUserChatStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 40 · function

```
void FXmppMultiUserChatStrophe::OnReconnect()
```

AST · строки 40–43

```
41 Пустое тело функции.
```

<a id="sym-1506164"></a>

## FXmppMultiUserChatStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 45 · function

```
bool FXmppMultiUserChatStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 45–112

```
48 Объявляет — const FString StanzaName = IncomingStanza.GetName();
49 Если (StanzaName == Strophe::SN_PRESENCE && IncomingStanza.GetFrom().Domain.Equals(ConnectionManager.GetMucDomain(), ESearchCase::CaseSensitive))
52   Если (IncomingStanza.GetType() != Strophe::ST_ERROR)
54     Возвращает HandlePresenceStanza(IncomingStanza)
56   Иначе
58     Возвращает HandlePresenceErrorStanza(IncomingStanza)
61 Иначе
61   Если (StanzaName == Strophe::SN_MESSAGE)
63     Объявляет — const FString StanzaType = IncomingStanza.GetType();
64     Если (StanzaType == Strophe::ST_GROUPCHAT)
66       Возвращает HandleGroupChatStanza(IncomingStanza)
68     Иначе
68       Если (StanzaType == Strophe::ST_ERROR)
70         Возвращает HandleGroupChatErrorStanza(IncomingStanza)
73   Иначе
73     Если (StanzaName == Strophe::SN_IQ)
76       Если (IncomingStanza.HasChildByNameAndNamespace(Strophe::SN_PING, Strophe::SNS_PING))
78         Возвращает false
82       Объявляет — TOptional<const FStropheStanza> QueryStanza = IncomingStanza.GetChildByNameAndNamespace(Strophe::SN_QUERY, Strophe::SNS_MUC_OWNER);
83       Если (!QueryStanza.IsSet())
85         Объявляет — const FString StanzaType = IncomingStanza.GetType();
86         Если (StanzaType == Strophe::ST_RESULT)
91           Объявляет — const FXmppUserJid FromUser(IncomingStanza.GetFrom());
92           Объявляет — const bool bMessageFromOnlyDomain = FromUser.Id.IsEmpty() && !FromUser.Domain.IsEmpty() && FromUser.Resource.IsEmpty();
93           Если (bMessageFromOnlyDomain)
96             Возвращает false
100         Если (StanzaType != Strophe::ST_ERROR)
102           Возвращает HandleRoomConfigStanza(IncomingStanza)
104         Иначе
106           Возвращает HandleRoomConfigErrorStanza(IncomingStanza)
111 Возвращает false
```

<a id="sym-1506165"></a>

## FXmppMultiUserChatStrophe::HandlePresenceStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 114 · function

```
bool FXmppMultiUserChatStrophe::HandlePresenceStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 114–136

```
116 Объявляет — FXmppMucPresence Presence;
118 Записывает в Presence.bIsAvailable значение IncomingStanza.GetType() != Strophe::ST_UNAVAILABLE
119 Записывает в Presence.UserJid значение IncomingStanza.GetFrom()
121 Объявляет — TOptional<const FStropheStanza> UserStanza = IncomingStanza.GetChildByNameAndNamespace(Strophe::SN_X, Strophe::SNS_MUC_USER);
122 Если (UserStanza.IsSet())
124   Объявляет — TOptional<const FStropheStanza> UserItemStanza = UserStanza->GetChildStropheStanza(Strophe::SN_ITEM);
125   Если (UserItemStanza.IsSet())
127     Записывает в Presence.MemberJid значение FXmppStrophe::JidFromString(UserItemStanza->GetAttribute(Strophe::SA_JID))
128     Записывает в Presence.Role значение UserItemStanza->GetAttribute(Strophe::SA_ROLE)
129     Записывает в Presence.Affiliation значение UserItemStanza->GetAttribute(Strophe::SA_AFFILIATION)
133 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
134 Вызывает IncomingMucPresenceUpdates.Enqueue(MakeUnique<FXmppMucPresence>(MoveTemp(Presence)))
135 Возвращает true
```

<a id="sym-1506166"></a>

## FXmppMultiUserChatStrophe::HandlePresenceErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 138 · function

```
bool FXmppMultiUserChatStrophe::HandlePresenceErrorStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 138–205

```
140 Объявляет — FXmppStropheErrorPair OutError;
141 Записывает в OutError.RoomId значение IncomingStanza.GetFrom().Id
143 Объявляет — TOptional<const FStropheStanza> Error = IncomingStanza.GetChildStropheStanza(Strophe::SN_ERROR);
144 Если (Error.IsSet())
146   Объявляет — const TArray<FStropheStanza> ErrorList = Error->GetChildren();
147   Перебор — for (const FStropheStanza& ErrorItem : ErrorList)
149     Объявляет — const FString ErrorName = ErrorItem.GetName();
151     Если (ErrorName == Strophe::SN_NOT_AUTHORIZED)
153       Обновляет OutError.ErrorMessage операцией += с TEXT("A password is required to join this room")
155     Иначе
155       Если (ErrorName == Strophe::SN_FORBIDDEN)
157         Обновляет OutError.ErrorMessage операцией += с TEXT("You are not allowed to join this room")
159       Иначе
159         Если (ErrorName == Strophe::SN_ITEM_NOT_FOUND)
161           Обновляет OutError.ErrorMessage операцией += с TEXT("That room does not exist")
163         Иначе
163           Если (ErrorName == Strophe::SN_NOT_ALLOWED)
165             Обновляет OutError.ErrorMessage операцией += с TEXT("You are unable to create rooms")
167           Иначе
167             Если (ErrorName == Strophe::SN_NOT_ACCEPTABLE)
169               Обновляет OutError.ErrorMessage операцией += с TEXT("You may not change your nickname")
171             Иначе
171               Если (ErrorName == Strophe::SN_REGISTRATION_REQUIRED)
173                 Обновляет OutError.ErrorMessage операцией += с TEXT("You are not a member of this room")
175               Иначе
175                 Если (ErrorName == Strophe::SN_CONFLICT)
177                   Обновляет OutError.ErrorMessage операцией += с TEXT("Your nickname is already in use in this room")
179                 Иначе
179                   Если (ErrorName == Strophe::SN_SERVICE_UNAVAILABLE)
181                     Обновляет OutError.ErrorMessage операцией += с TEXT("The requested room is full")
183                   Иначе
185                     Обновляет OutError.ErrorMessage операцией += с FString::Printf(TEXT("Unknown Error %s. "), *ErrorName)
191 Если (OutError.ErrorMessage.IsEmpty())
193   Записывает в OutError.ErrorMessage значение TEXT("Unknown error")
196 Вызывает UE_LOGF(LogXmpp, Warning, "MUC: Received error %ls", *OutError.ErrorMessage)
198 Если (!OutError.ErrorMessage.IsEmpty())
200   Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
201   Вызывает IncomingMucPresenceErrors.Enqueue(MoveTemp(OutError))
204 Возвращает true
```

<a id="sym-1506167"></a>

## FXmppMultiUserChatStrophe::HandleGroupChatStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 207 · function

```
bool FXmppMultiUserChatStrophe::HandleGroupChatStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 207–275

```
209 Объявляет — TOptional<const FStropheStanza> SubjectStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_SUBJECT);
210 Если (SubjectStanza.IsSet())
212   Объявляет — FXmppStropheSubjectUpdate SubjectUpdate;
213   Записывает в SubjectUpdate.NewSubject значение SubjectStanza->GetText()
214   Записывает в SubjectUpdate.RoomId значение IncomingStanza.GetFrom().Id
216   Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
217   Вызывает IncomingRoomSubjects.Enqueue(MoveTemp(SubjectUpdate))
218   Возвращает true
222 Объявляет — TOptional<const FStropheStanza> XStanza = IncomingStanza.GetChildByNameAndNamespace(Strophe::SN_X, Strophe::SNS_MUC_USER);
223 Если (XStanza.IsSet())
226   Объявляет — const TArray<FStropheStanza> XChildren = XStanza->GetChildren();
227   Если (XChildren.Num() == 1)
229     Объявляет — const FStropheStanza& XChild = XChildren[0];
230     Если (XChild.GetName() == Strophe::SN_STATUS)
232       Объявляет — FString Code = XChild.GetAttribute(Strophe::SA_CODE);
233       Если (Code == Strophe::SC_104)
235         Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
236         Вызывает IncomingRoomInfoUpdates.Enqueue(FXmppRoomId(IncomingStanza.GetFrom().Id))
241   Возвращает true
244 Объявляет — TOptional<FString> BodyText = IncomingStanza.GetBodyText();
245 Если (!BodyText.IsSet())
248   Возвращает true
251 Объявляет — FXmppChatMessage ChatMessage;
252 Записывает в ChatMessage.ToJid значение IncomingStanza.GetTo()
253 Записывает в ChatMessage.FromJid значение IncomingStanza.GetFrom()
254 Записывает в ChatMessage.Body значение MoveTemp(BodyText.GetValue())
257 Объявляет — TOptional<const FStropheStanza> StanzaDelay = IncomingStanza.GetChildStropheStanza(Strophe::SN_DELAY);
258 Если (StanzaDelay.IsSet())
260   Если (StanzaDelay->HasAttribute(Strophe::SA_STAMP))
262     Объявляет — FString Timestamp = StanzaDelay->GetAttribute(Strophe::SA_STAMP);
263     Вызывает FDateTime::ParseIso8601(*Timestamp, ChatMessage.Timestamp)
267 Если (ChatMessage.Timestamp == 0)
269   Записывает в ChatMessage.Timestamp значение FDateTime::UtcNow()
272 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
273 Вызывает IncomingGroupChatMessages.Enqueue(MakeUnique<FXmppChatMessage>(MoveTemp(ChatMessage)))
274 Возвращает true
```

<a id="sym-1506168"></a>

## FXmppMultiUserChatStrophe::HandleGroupChatErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 277 · function

```
bool FXmppMultiUserChatStrophe::HandleGroupChatErrorStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 277–317

```
279 Объявляет — FString ErrorMessage;
281 Объявляет — TOptional<const FStropheStanza> Error = IncomingStanza.GetChildStropheStanza(Strophe::SN_ERROR);
282 Если (Error.IsSet())
284   Объявляет — const TArray<FStropheStanza> ErrorList = Error->GetChildren();
285   Перебор — for (const FStropheStanza& ErrorItem : ErrorList)
287     Объявляет — const FString ErrorName = ErrorItem.GetName();
289     Если (ErrorName == Strophe::SN_FORBIDDEN)
291       Обновляет ErrorMessage операцией += с TEXT("Unable to send message to room. ")
293     Иначе
293       Если (ErrorName == Strophe::SN_BAD_REQUEST)
295         Обновляет ErrorMessage операцией += с TEXT("Unable to send groupchat message to an individual. ")
297       Иначе
297         Если (ErrorName == Strophe::SN_NOT_ACCEPTABLE)
299           Обновляет ErrorMessage операцией += с TEXT("You may not send messages to rooms you have not joined. ")
301         Иначе
303           Обновляет ErrorMessage операцией += с FString::Printf(TEXT("%s. "), *ErrorName)
309 Если (ErrorMessage.IsEmpty())
311   Записывает в ErrorMessage значение TEXT("Unknown error")
314 Вызывает UE_LOGF(LogXmpp, Warning, "MUC: Received GroupChat error %ls", *ErrorMessage)
316 Возвращает true
```

<a id="sym-1506169"></a>

## FXmppMultiUserChatStrophe::HandleRoomConfigStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 319 · function

```
bool FXmppMultiUserChatStrophe::HandleRoomConfigStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 319–345

```
332 Объявляет — TOptional<const FStropheStanza> QueryStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_QUERY);
333 Если (!QueryStanza.IsSet())
335   Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
336   Вызывает IncomingRoomConfigWriteSuccesses.Enqueue(IncomingStanza.GetFrom().Id)
337   Возвращает true
344 Возвращает true
```

<a id="sym-1506170"></a>

## FXmppMultiUserChatStrophe::HandleRoomConfigErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 347 · function

```
bool FXmppMultiUserChatStrophe::HandleRoomConfigErrorStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 347–371

```
349 Объявляет — FXmppStropheErrorPair OutError;
350 Записывает в OutError.RoomId значение IncomingStanza.GetFrom().Id
352 Объявляет — TOptional<const FStropheStanza> ErrorStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_ERROR);
353 Если (ErrorStanza.IsSet())
355   Объявляет — const FString ErrorType = ErrorStanza->GetType();
356   Если (ErrorType == Strophe::ST_AUTH && ErrorStanza->HasChild(Strophe::SN_FORBIDDEN))
358     Записывает в OutError.ErrorMessage значение TEXT("Only the room owner may modify the room configuration")
364 Если (!OutError.ErrorMessage.IsEmpty())
366   Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
367   Вызывает IncomingRoomConfigErrors.Enqueue(MoveTemp(OutError))
370 Возвращает true
```

<a id="sym-1506171"></a>

## FXmppMultiUserChatStrophe::CreateRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 373 · function

```
bool FXmppMultiUserChatStrophe::CreateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FXmppRoomConfig & RoomConfig)
```

AST · строки 373–428

```
375 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: CreateRoom=%ls Nickname=%ls", *RoomId, *Nickname)
377 Объявляет — bool bSuccess = false;
378 Объявляет — FString ErrorStr;
380 Если (RoomId.IsEmpty())
382   Записывает в ErrorStr значение TEXT("Room ID Invalid")
384 Иначе
384   Если (Nickname.IsEmpty())
386     Записывает в ErrorStr значение TEXT("Nickname is Invalid")
388   Иначе
388     Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
390       Записывает в ErrorStr значение TEXT("Not currently connected")
392     Иначе
394       Объявляет — FXmppRoomStrophe& Room = Chatrooms.FindOrAdd(RoomId);
396       Если (Room.Info.Id.IsEmpty() || !Room.RoomJid.IsValid())
398         Записывает в Room.RoomJid значение FXmppUserJid(RoomId, ConnectionManager.GetMucDomain(), Nickname)
399         Записывает в Room.Info.Id значение Room.RoomJid.Id
402       Если (Room.Status == ERoomStatusStrophe::Joined)
404         Записывает в ErrorStr значение FString::Printf(TEXT("Already in room %s"), *RoomId)
406       Иначе
406         Если (Room.Status != ERoomStatusStrophe::NotJoined)
408           Записывает в ErrorStr значение FString::Printf(TEXT("Another operation already pending for room %s"), *RoomId)
410         Иначе
412           Записывает в Room.Status значение ERoomStatusStrophe::CreatePending
415           Вызывает PendingRoomCreateConfigs.Emplace(RoomId, RoomConfig)
417           Записывает в bSuccess значение SendJoinRoomStanza(Room)
421 Если (!bSuccess)
423   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: CreateRoom failed. %ls", *ErrorStr)
424   Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), bSuccess, RoomId, ErrorStr)
427 Возвращает bSuccess
```

<a id="sym-1506172"></a>

## FXmppMultiUserChatStrophe::ConfigureRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 430 · function

```
bool FXmppMultiUserChatStrophe::ConfigureRoom(const FXmppRoomId & RoomId,const FXmppRoomConfig & RoomConfig)
```

AST · строки 430–474

```
432 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: ConfigureRoom RoomId=%ls", *RoomId)
434 Объявляет — bool bSuccess = false;
435 Объявляет — FString ErrorStr;
437 Если (RoomId.IsEmpty())
439   Записывает в ErrorStr значение TEXT("Room ID Invalid")
441 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
442 Если (RoomPtr == nullptr)
444   Записывает в ErrorStr значение FString::Printf(TEXT("Could not find room %s"), *RoomId)
446 Иначе
446   Если (RoomPtr->Status != ERoomStatusStrophe::Joined)
448     Записывает в ErrorStr значение FString::Printf(TEXT("You must be in room %s to configure it."), *RoomId)
450   Иначе
450     Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
452       Записывает в ErrorStr значение TEXT("You are not currently connected to the server")
454     Иначе
454       Если (RoomPtr->Info.OwnerId != RoomPtr->GetNickname())
456         Записывает в ErrorStr значение FString::Printf(TEXT("You must be the owner of room %s to configure it. The current owner is %s"), *RoomId, *RoomPtr->Info.OwnerId)
458       Иначе
460         Записывает в bSuccess значение InternalConfigureRoom(*RoomPtr, RoomConfig, EConfigureRoomTypeStrophe::UseConfigCallback)
461         Если (!bSuccess)
463           Записывает в ErrorStr значение TEXT("Failed to configure room")
467 Если (!bSuccess)
469   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: Failed to configure Room=%ls Error=%ls", *RoomId, *ErrorStr)
470   Вызывает OnXmppRoomConfiguredDelegate.Broadcast(ConnectionManager.AsShared(), bSuccess, RoomId, ErrorStr)
473 Возвращает bSuccess
```

<a id="sym-1506173"></a>

## FXmppMultiUserChatStrophe::RefreshRoomInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 476 · function

```
bool FXmppMultiUserChatStrophe::RefreshRoomInfo(const FXmppRoomId & RoomId)
```

AST · строки 476–493

```
478 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: RefreshRoomInfo RoomId=%ls", *RoomId)
483 Если (Chatrooms.Find(RoomId) != nullptr)
485   Вызывает OnXmppRoomInfoRefreshedDelegate.Broadcast(ConnectionManager.AsShared(), true, RoomId, FString())
486   Возвращает true
488 Иначе
490   Вызывает OnXmppRoomInfoRefreshedDelegate.Broadcast(ConnectionManager.AsShared(), false, RoomId, TEXT("Room does not exist"))
491   Возвращает false
```

<a id="sym-1506174"></a>

## FXmppMultiUserChatStrophe::JoinPublicRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 495 · function

```
bool FXmppMultiUserChatStrophe::JoinPublicRoom(const FXmppRoomId & RoomId,const FString & Nickname)
```

AST · строки 495–547

```
497 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: JoinPublicRoom RoomId=%ls Nickname=%ls", *RoomId, *Nickname)
499 Объявляет — bool bSuccess = false;
500 Объявляет — FString ErrorStr;
502 Если (RoomId.IsEmpty())
504   Записывает в ErrorStr значение TEXT("Room ID Invalid")
506 Иначе
506   Если (Nickname.IsEmpty())
508     Записывает в ErrorStr значение TEXT("Nickname is Invalid")
510   Иначе
510     Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
512       Записывает в ErrorStr значение TEXT("Not currently connected")
514     Иначе
516       Объявляет — FXmppRoomStrophe& Room = Chatrooms.FindOrAdd(RoomId);
518       Если (Room.Info.Id.IsEmpty() || !Room.RoomJid.IsValid())
520         Записывает в Room.RoomJid значение FXmppUserJid(RoomId, ConnectionManager.GetMucDomain(), Nickname)
521         Записывает в Room.Info.Id значение Room.RoomJid.Id
524       Если (Room.Status == ERoomStatusStrophe::Joined)
526         Записывает в ErrorStr значение FString::Printf(TEXT("Already in room %s"), *RoomId)
528       Иначе
528         Если (Room.Status != ERoomStatusStrophe::NotJoined)
530           Записывает в ErrorStr значение FString::Printf(TEXT("Another operation already pending for room %s"), *RoomId)
532         Иначе
534           Записывает в Room.Status значение ERoomStatusStrophe::JoinPublicPending
536           Записывает в bSuccess значение SendJoinRoomStanza(Room)
540 Если (!bSuccess)
542   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: JoinPublicRoom failed. %ls", *ErrorStr)
543   Вызывает OnXmppRoomJoinPublicCompleteDelegate.Broadcast(ConnectionManager.AsShared(), bSuccess, RoomId, ErrorStr)
546 Возвращает bSuccess
```

<a id="sym-1506175"></a>

## FXmppMultiUserChatStrophe::JoinPrivateRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 549 · function

```
bool FXmppMultiUserChatStrophe::JoinPrivateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FString & Password)
```

AST · строки 549–602

```
551 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: JoinPrivateRoom RoomId=%ls Nickname=%ls", *RoomId, *Nickname)
553 Объявляет — bool bSuccess = false;
554 Объявляет — FString ErrorStr;
556 Если (RoomId.IsEmpty())
558   Записывает в ErrorStr значение TEXT("Room ID Invalid")
560 Иначе
560   Если (Nickname.IsEmpty())
562     Записывает в ErrorStr значение TEXT("Nickname is Invalid")
564   Иначе
564     Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
566       Записывает в ErrorStr значение TEXT("Not currently connected")
568     Иначе
570       Объявляет — FXmppRoomStrophe& Room = Chatrooms.FindOrAdd(RoomId);
572       Если (Room.Info.Id.IsEmpty() || !Room.RoomJid.IsValid())
574         Записывает в Room.RoomJid значение FXmppUserJid(RoomId, ConnectionManager.GetMucDomain(), Nickname)
575         Записывает в Room.Info.Id значение Room.RoomJid.Id
578       Если (Room.Status == ERoomStatusStrophe::Joined)
580         Записывает в ErrorStr значение FString::Printf(TEXT("Already in room %s"), *RoomId)
582       Иначе
582         Если (Room.Status != ERoomStatusStrophe::NotJoined)
584           Записывает в ErrorStr значение FString::Printf(TEXT("Another operation already pending for room %s"), *RoomId)
586         Иначе
588           Записывает в Room.Status значение ERoomStatusStrophe::JoinPrivatePending
590           Записывает в bSuccess значение SendJoinRoomStanza(Room, Password)
594 Если (!bSuccess)
596   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: JoinPrivateRoom failed. %ls", *ErrorStr)
598   Вызывает OnXmppRoomJoinPrivateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), bSuccess, RoomId, ErrorStr)
601 Возвращает bSuccess
```

<a id="sym-1506176"></a>

## FXmppMultiUserChatStrophe::RegisterMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 604 · function

```
bool FXmppMultiUserChatStrophe::RegisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

AST · строки 604–609

```
606 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: RegisterMember RoomId=%ls Nickname=%ls", *RoomId, *Nickname)
608 Возвращает false
```

<a id="sym-1506177"></a>

## FXmppMultiUserChatStrophe::UnregisterMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 611 · function

```
bool FXmppMultiUserChatStrophe::UnregisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

AST · строки 611–616

```
613 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: UnregisterMember RoomId=%ls Nickname=%ls", *RoomId, *Nickname)
615 Возвращает false
```

<a id="sym-1506178"></a>

## FXmppMultiUserChatStrophe::ExitRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 618 · function

```
bool FXmppMultiUserChatStrophe::ExitRoom(const FXmppRoomId & RoomId)
```

AST · строки 618–683

```
620 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: ExitRoom RoomId=%ls", *RoomId)
622 Объявляет — bool bSuccess = false;
623 Объявляет — FString ErrorStr;
624 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
626 Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
629   Записывает в ErrorStr значение TEXT("User not logged in")
630   Записывает в bSuccess значение false
632 Иначе
632   Если (RoomPtr == nullptr)
634     Записывает в ErrorStr значение TEXT("Room was never created.")
635     Записывает в bSuccess значение true
637   Иначе
639     Выбор ветви — switch (RoomPtr->Status)
641       Ветка ERoomStatusStrophe::ExitPending
644         Записывает в bSuccess значение true
646         Выходит из ближайшего цикла или switch — break;
647       Ветка ERoomStatusStrophe::Joined
649         Объявляет — ERoomStatusStrophe OldStatus = RoomPtr->Status;
652         Записывает в RoomPtr->Status значение ERoomStatusStrophe::ExitPending
653         Записывает в bSuccess значение SendExitRoomStanza(*RoomPtr)
655         Если (!bSuccess)
657           Записывает в ErrorStr значение TEXT("Could not send ExitRoom stanza")
658           Записывает в RoomPtr->Status значение OldStatus
661         Выходит из ближайшего цикла или switch — break;
662       Ветка ERoomStatusStrophe::NotJoined
663       Ветка ERoomStatusStrophe::CreatePending
664       Ветка ERoomStatusStrophe::JoinPublicPending
665       Ветка ERoomStatusStrophe::JoinPrivatePending
666       Ветка default
669         Записывает в ErrorStr значение FString::Printf(TEXT("User not in room: status is %s"), LexToString(RoomPtr->Status))
670         Записывает в bSuccess значение false
672         Выходит из ближайшего цикла или switch — break;
676 Если (!bSuccess || RoomPtr == nullptr)
678   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: Cannot leave room %ls: %ls", *RoomId, *ErrorStr)
679   Вызывает OnXmppRoomExitCompleteDelegate.Broadcast(ConnectionManager.AsShared(), bSuccess, RoomId, ErrorStr)
682 Возвращает bSuccess
```

<a id="sym-1506179"></a>

## FXmppMultiUserChatStrophe::SendChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 685 · function

```
bool FXmppMultiUserChatStrophe::SendChat(const FXmppRoomId & RoomId,const FString & MsgBody,const FString & ChatInfo)
```

AST · строки 685–709

```
687 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: SendChat RoomId=%ls", *RoomId)
689 Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
691   Возвращает false
694 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
695 Если (RoomPtr == nullptr)
697   Возвращает false
700 Объявляет — FStropheStanza MessageStanza(ConnectionManager, Strophe::SN_MESSAGE);
702 Вызывает MessageStanza.SetId(FGuid::NewGuid().ToString())
703 Вызывает MessageStanza.SetType(Strophe::ST_GROUPCHAT)
704 Вызывает MessageStanza.SetTo(RoomPtr->GetRoomJid().GetBareId())
705 Вызывает MessageStanza.AddBodyWithText(MsgBody)
708 Возвращает ConnectionManager.SendStanza(MoveTemp(MessageStanza))
```

<a id="sym-1506180"></a>

## FXmppMultiUserChatStrophe::GetJoinedRooms

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 711 · function

```
void FXmppMultiUserChatStrophe::GetJoinedRooms(TArray<FXmppRoomId> & OutRooms)
```

AST · строки 711–718

```
713 Вызывает OutRooms.Empty(Chatrooms.Num())
714 Перебор — for (const TMap<FXmppRoomId, FXmppRoomStrophe>::ElementType& Pair : Chatrooms)
716   Вызывает OutRooms.Emplace(Pair.Key)
```

<a id="sym-1506181"></a>

## FXmppMultiUserChatStrophe::GetRoomInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 720 · function

```
bool FXmppMultiUserChatStrophe::GetRoomInfo(const FXmppRoomId & RoomId,FXmppRoomInfo & OutRoomInfo)
```

AST · строки 720–730

```
722 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
723 Если (RoomPtr != nullptr)
725   Записывает в OutRoomInfo значение RoomPtr->Info
726   Возвращает true
729 Возвращает false
```

<a id="sym-1506182"></a>

## FXmppMultiUserChatStrophe::GetMembers

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 732 · function

```
bool FXmppMultiUserChatStrophe::GetMembers(const FXmppRoomId & RoomId,TArray<FXmppChatMemberRef> & OutMembers)
```

AST · строки 732–741

```
734 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
735 Если (RoomPtr != nullptr)
737   Записывает в OutMembers значение RoomPtr->Members
738   Возвращает true
740 Возвращает false
```

<a id="sym-1506183"></a>

## FXmppMultiUserChatStrophe::GetMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 743 · function

```
FXmppChatMemberPtr FXmppMultiUserChatStrophe::GetMember(const FXmppRoomId & RoomId,const FXmppUserJid & MemberJid)
```

AST · строки 743–753

```
745 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
746 Если (RoomPtr != nullptr)
748   Объявляет — FXmppChatMemberPtr FoundMember = RoomPtr->GetMember(MemberJid);
749   Возвращает FoundMember
752 Возвращает nullptr
```

<a id="sym-1506184"></a>

## FXmppMultiUserChatStrophe::GetLastMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 755 · function

```
bool FXmppMultiUserChatStrophe::GetLastMessages(const FXmppRoomId & RoomId,int32 NumMessages,TArray<TSharedRef<FXmppChatMessage>> & OutMessages)
```

AST · строки 755–774

```
757 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
758 Если (RoomPtr != nullptr)
760   Объявляет — const int32 MessagesToFetch = FMath::Max(FMath::Min(NumMessages, RoomPtr->LastMessages.Num()), 0);
761   Вызывает OutMessages.Empty(MessagesToFetch)
763   Цикл — for (int32 Index = 0; Index < MessagesToFetch; ++Index)
765     Вызывает check(RoomPtr->LastMessages.IsValidIndex(Index))
766     Вызывает OutMessages.Emplace(RoomPtr->LastMessages[Index])
769   Возвращает true
772 Вызывает OutMessages.Empty()
773 Возвращает false
```

<a id="sym-1506185"></a>

## FXmppMultiUserChatStrophe::HandleMucPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 776 · function

```
void FXmppMultiUserChatStrophe::HandleMucPresence(const FXmppMucPresence & MemberPresence)
```

AST · строки 776–779

```
777 Пустое тело функции.
```

<a id="sym-1506186"></a>

## FXmppMultiUserChatStrophe::DumpMultiUserChatState

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 781 · function

```
void FXmppMultiUserChatStrophe::DumpMultiUserChatState() const
```

AST · строки 781–799

```
783 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogXmpp, ELogVerbosity::Display)
784 Перебор — for (const TMap<FXmppRoomId, FXmppRoomStrophe>::ElementType& Room : Chatrooms)
786   Объявляет — const FXmppRoomId& RoomId = Room.Key;
787   Объявляет — const FXmppRoomStrophe& XmppRoom = Room.Value;
789   Вызывает UE_LOGF(LogXmpp, Display, "RoomId: %ls", *RoomId)
790   Вызывает UE_LOGF(LogXmpp, Display, " Owner: %ls Subj: %ls Priv: %d", *XmppRoom.Info.OwnerId, *XmppRoom.Info.Subject, XmppRoom.Info.bIsPrivate)
791   Вызывает UE_LOGF(LogXmpp, Display, " Status: %d", (int32)XmppRoom.Status)
793   Вызывает UE_LOGF(LogXmpp, Display, " Members: %d", XmppRoom.Members.Num())
794   Перебор — for (const FXmppChatMemberRef& Member : XmppRoom.Members)
796     Вызывает UE_LOGF(LogXmpp, Display, "  %ls", *Member->ToDebugString())
```

<a id="sym-1506187"></a>

## FXmppMultiUserChatStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 801 · function

```
bool FXmppMultiUserChatStrophe::Tick(float DeltaTime)
```

AST · строки 801–871

```
803 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppMultiUserChatStrophe_Tick)
805 Цикл с условием — while (!IncomingMucPresenceUpdates.IsEmpty())
807   Объявляет — TUniquePtr<FXmppMucPresence> MucPresence;
808   Если (IncomingMucPresenceUpdates.Dequeue(MucPresence))
810     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
811     Вызывает check(MucPresence.IsValid())
812     Вызывает OnReceiveMucPresence(MoveTemp(*MucPresence))
815 Цикл с условием — while (!IncomingMucPresenceErrors.IsEmpty())
817   Объявляет — FXmppStropheErrorPair ErrorInfo;
818   Если (IncomingMucPresenceErrors.Dequeue(ErrorInfo))
820     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
821     Вызывает OnReceiveMucPresenceError(MoveTemp(ErrorInfo))
824 Цикл с условием — while (!IncomingGroupChatMessages.IsEmpty())
826   Объявляет — TUniquePtr<FXmppChatMessage> GroupChatMessage;
827   Если (IncomingGroupChatMessages.Dequeue(GroupChatMessage))
829     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
830     Вызывает OnReceiveGroupChatMessage(MoveTemp(GroupChatMessage))
833 Цикл с условием — while (!IncomingRoomSubjects.IsEmpty())
835   Объявляет — FXmppStropheSubjectUpdate NewSubject;
836   Если (IncomingRoomSubjects.Dequeue(NewSubject))
838     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
839     Вызывает OnReceiveGroupChatSubject(MoveTemp(NewSubject))
842 Цикл с условием — while (!IncomingRoomConfigErrors.IsEmpty())
844   Объявляет — FXmppStropheErrorPair RoomConfigError;
845   Если (IncomingRoomConfigErrors.Dequeue(RoomConfigError))
847     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
848     Вызывает OnReceiveRoomConfigError(MoveTemp(RoomConfigError))
851 Цикл с условием — while (!IncomingRoomConfigWriteSuccesses.IsEmpty())
853   Объявляет — FXmppRoomId RoomId;
854   Если (IncomingRoomConfigWriteSuccesses.Dequeue(RoomId))
856     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
857     Вызывает OnReceiveRoomConfigSuccess(MoveTemp(RoomId))
860 Цикл с условием — while (!IncomingRoomInfoUpdates.IsEmpty())
862   Объявляет — FXmppRoomId RoomId;
863   Если (IncomingRoomInfoUpdates.Dequeue(RoomId))
865     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
866     Вызывает OnReceieveRoomInfoUpdate(MoveTemp(RoomId))
870 Возвращает true
```

<a id="sym-1506188"></a>

## FXmppMultiUserChatStrophe::OnReceiveMucPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 873 · function

```
void FXmppMultiUserChatStrophe::OnReceiveMucPresence(FXmppMucPresence && MemberPresence)
```

AST · строки 873–933

```
875 Вызывает UE_LOGF(LogXmpp, VeryVerbose, "MUC: OnReceiveMucPresence: jid=%ls nick=%ls roomid=%ls role=%ls affiliation=%ls", *MemberPresence.UserJid.ToDebugString(), *MemberPresence.GetNickName(), *MemberPresence.GetRoomId(), *MemberPresence.Role, *MemberPresence.Affiliation)
877 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(MemberPresence.GetRoomId());
878 Если (RoomPtr != nullptr)
880   Объявляет — const bool bUpdateIsUs = MemberPresence.GetNickName().Contains(ConnectionManager.GetUserJid().Id, ESearchCase::CaseSensitive);
881   Объявляет — const bool bLeftRoom = !MemberPresence.bIsAvailable;
882   Объявляет — const bool bCreateRoom = bUpdateIsUs && !bLeftRoom && RoomPtr->Status == ERoomStatusStrophe::CreatePending;
883   Объявляет — const bool bJoinPublicRoom = bUpdateIsUs && !bLeftRoom && RoomPtr->Status == ERoomStatusStrophe::JoinPublicPending;
884   Объявляет — const bool bJoinPrivateRoom = bUpdateIsUs && !bLeftRoom && RoomPtr->Status == ERoomStatusStrophe::JoinPrivatePending;
885   Объявляет — const bool bAlreadyInRoom = RoomPtr->HasMember(MemberPresence.UserJid);
887   Если (bUpdateIsUs)
890     Если (bLeftRoom)
892       Вызывает HandleExitRoomComplete(*RoomPtr, MoveTemp(MemberPresence))
894     Иначе
894       Если (bCreateRoom)
896         Вызывает HandleCreateRoomComplete(*RoomPtr, MoveTemp(MemberPresence))
898       Иначе
898         Если (bJoinPrivateRoom)
900           Вызывает HandleJoinPrivateRoomComplete(*RoomPtr, MoveTemp(MemberPresence))
902         Иначе
902           Если (bJoinPublicRoom)
904             Вызывает HandleJoinPublicRoomComplete(*RoomPtr, MoveTemp(MemberPresence))
906           Иначе
908             Вызывает ensureMsgf(false, TEXT("Unknown libstrope Presence Self-State update"))
912   Иначе
914     Если (!bAlreadyInRoom && !bLeftRoom)
917       Вызывает HandleRoomMemberJoined(*RoomPtr, MoveTemp(MemberPresence))
919     Иначе
919       Если (bLeftRoom)
921         Вызывает HandleRoomMemberLeft(*RoomPtr, MoveTemp(MemberPresence))
923       Иначе
925         Вызывает HandleRoomMemberChanged(*RoomPtr, MoveTemp(MemberPresence))
929 Иначе
931   Вызывает UE_LOGF(LogXmpp, VeryVerbose, "MUC: OnReceiveMucPresence Ignored presence from room we haven't joined: Room=%ls Connjid=%ls", *MemberPresence.GetRoomId(), *ConnectionManager.GetUserJid().Id)
```

<a id="sym-1506189"></a>

## FXmppMultiUserChatStrophe::OnReceiveMucPresenceError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 935 · function

```
void FXmppMultiUserChatStrophe::OnReceiveMucPresenceError(FXmppStropheErrorPair && PresenceError)
```

AST · строки 935–965

```
937 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(PresenceError.RoomId);
938 Если (RoomPtr != nullptr)
940   Выбор ветви — switch (RoomPtr->Status)
942     Ветка ERoomStatusStrophe::CreatePending
943       Вызывает Chatrooms.Remove(PresenceError.RoomId)
944       Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), false, PresenceError.RoomId, PresenceError.ErrorMessage)
945       Выходит из ближайшего цикла или switch — break;
946     Ветка ERoomStatusStrophe::JoinPrivatePending
947       Вызывает Chatrooms.Remove(PresenceError.RoomId)
948       Вызывает OnXmppRoomJoinPrivateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), false, PresenceError.RoomId, PresenceError.ErrorMessage)
949       Выходит из ближайшего цикла или switch — break;
950     Ветка ERoomStatusStrophe::JoinPublicPending
951       Вызывает Chatrooms.Remove(PresenceError.RoomId)
952       Вызывает OnXmppRoomJoinPublicCompleteDelegate.Broadcast(ConnectionManager.AsShared(), false, PresenceError.RoomId, PresenceError.ErrorMessage)
953       Выходит из ближайшего цикла или switch — break;
954     Ветка ERoomStatusStrophe::ExitPending
955     Ветка ERoomStatusStrophe::NotJoined
956     Ветка ERoomStatusStrophe::Joined
958       Выходит из ближайшего цикла или switch — break;
961 Иначе
963   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceiveMucPresenceError Received Error from room we haven't joined: Room=%ls Connjid=%ls Error=%ls", *PresenceError.RoomId, *ConnectionManager.GetUserJid().Id, *PresenceError.ErrorMessage)
```

<a id="sym-1506190"></a>

## FXmppMultiUserChatStrophe::OnReceiveGroupChatMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 967 · function

```
void FXmppMultiUserChatStrophe::OnReceiveGroupChatMessage(TUniquePtr<FXmppChatMessage> && GroupChatMessage)
```

AST · строки 967–982

```
969 Вызывает check(GroupChatMessage.IsValid())
971 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(GroupChatMessage->FromJid.Id);
972 Если (RoomPtr != nullptr)
974   Объявляет — TSharedRef<FXmppChatMessage> SharedChatMessageRef = MakeShareable(GroupChatMessage.Release());
975   Вызывает RoomPtr->AddNewMessage(SharedChatMessageRef)
976   Вызывает OnXmppRoomChatReceivedDelegate.Broadcast(ConnectionManager.AsShared(), SharedChatMessageRef->FromJid.Id, SharedChatMessageRef->FromJid, SharedChatMessageRef)
978 Иначе
980   Вызывает UE_LOGF(LogXmpp, Log, "MUC: OnReceiveGroupChatMessage Ignored GroupChat from room we haven't joined: Room=%ls Connjid=%ls", *GroupChatMessage->FromJid.Id, *ConnectionManager.GetUserJid().Id)
```

<a id="sym-1506191"></a>

## FXmppMultiUserChatStrophe::OnReceiveGroupChatSubject

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 984 · function

```
void FXmppMultiUserChatStrophe::OnReceiveGroupChatSubject(FXmppStropheSubjectUpdate && SubjectUpdate)
```

AST · строки 984–995

```
986 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(SubjectUpdate.RoomId);
987 Если (RoomPtr != nullptr)
989   Записывает в RoomPtr->Info.Subject значение MoveTemp(SubjectUpdate.NewSubject)
990   Вызывает OnXmppRoomInfoRefreshedDelegate.Broadcast(ConnectionManager.AsShared(), true, SubjectUpdate.RoomId, FString())
992 Иначе
994   Вызывает UE_LOGF(LogXmpp, Log, "MUC: OnReceiveGroupChatMessage Ignored Updated Room Subject from room we haven't joined: Room=%ls Connjid=%ls NewSubject=%ls", *SubjectUpdate.RoomId, *ConnectionManager.GetUserJid().Id, *SubjectUpdate.NewSubject)
```

<a id="sym-1506192"></a>

## FXmppMultiUserChatStrophe::OnReceiveRoomConfigError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 997 · function

```
void FXmppMultiUserChatStrophe::OnReceiveRoomConfigError(FXmppStropheErrorPair && RoomConfigError)
```

AST · строки 997–1029

```
999 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomConfigError.RoomId);
1000 Если (RoomPtr != nullptr)
1002   Объявляет — EConfigureRoomTypeStrophe* CallbackTypePtr = PendingRoomConfigCallbacks.Find(RoomPtr->GetRoomId());
1003   Если (ensure(CallbackTypePtr != nullptr))
1005     Выбор ветви — switch (*CallbackTypePtr)
1007       Ветка EConfigureRoomTypeStrophe::NoCallback
1009         Завершает вызов без значения
1010       Ветка EConfigureRoomTypeStrophe::UseConfigCallback
1011         Вызывает OnXmppRoomConfiguredDelegate.Broadcast(ConnectionManager.AsShared(), false, RoomPtr->GetRoomId(), RoomConfigError.ErrorMessage)
1012         Выходит из ближайшего цикла или switch — break;
1013       Ветка EConfigureRoomTypeStrophe::UseCreateCallback
1014         Вызывает SendExitRoomStanza(*RoomPtr)
1015         Выходит из ближайшего цикла или switch — break;
1018     Вызывает UE_LOGF(LogXmpp, Warning, "MUC: Failed to Configure Room Room=%ls Error=%ls", *RoomConfigError.RoomId, *RoomConfigError.ErrorMessage)
1020   Иначе
1022     Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceiveRoomConfigError Received Error from room we have no callback for: Room=%ls Connjid=%ls Error=%ls", *RoomConfigError.RoomId, *ConnectionManager.GetUserJid().Id, *RoomConfigError.ErrorMessage)
1025 Иначе
1027   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceiveRoomConfigError Received Error from room we haven't joined: Room=%ls Connjid=%ls Error=%ls", *RoomConfigError.RoomId, *ConnectionManager.GetUserJid().Id, *RoomConfigError.ErrorMessage)
```

<a id="sym-1506193"></a>

## FXmppMultiUserChatStrophe::OnReceiveRoomConfigSuccess

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1031 · function

```
void FXmppMultiUserChatStrophe::OnReceiveRoomConfigSuccess(FXmppRoomId && RoomId)
```

AST · строки 1031–1071

```
1033 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
1034 Если (RoomPtr != nullptr)
1036   Объявляет — EConfigureRoomTypeStrophe* CallbackTypePtr = PendingRoomConfigCallbacks.Find(RoomPtr->GetRoomId());
1037   Если (ensure(CallbackTypePtr != nullptr))
1039     Выбор ветви — switch (*CallbackTypePtr)
1041       Ветка EConfigureRoomTypeStrophe::NoCallback
1043         Выходит из ближайшего цикла или switch — break;
1044       Ветка EConfigureRoomTypeStrophe::UseConfigCallback
1045         Вызывает OnXmppRoomConfiguredDelegate.Broadcast(ConnectionManager.AsShared(), true, RoomPtr->GetRoomId(), FString())
1046         Выходит из ближайшего цикла или switch — break;
1047       Ветка EConfigureRoomTypeStrophe::UseCreateCallback
1048         Если (ensure(RoomPtr->Status == ERoomStatusStrophe::CreatePending))
1050           Записывает в RoomPtr->Status значение ERoomStatusStrophe::Joined
1052         Иначе
1054           Вызывает UE_LOGF(LogXmpp, Warning, "OnReceiveRoomConfigSuccess: Room %ls is not in the CreatePending state (%ls)", *RoomPtr->GetRoomId(), LexToString(RoomPtr->Status))
1056         Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), true, RoomPtr->GetRoomId(), FString())
1057         Выходит из ближайшего цикла или switch — break;
1060     Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: OnReceiveRoomConfigSuccess Received success for room %ls", *RoomId)
1062   Иначе
1064     Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceiveRoomConfigSuccess Received success from room with no callback Room=%ls", *RoomId)
1067 Иначе
1069   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceiveRoomConfigSuccess Received RoomConfig from room we haven't joined: Room=%ls Connjid=%ls", *RoomId, *ConnectionManager.GetUserJid().Id)
```

<a id="sym-1506194"></a>

## FXmppMultiUserChatStrophe::OnReceieveRoomInfoUpdate

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1073 · function

```
void FXmppMultiUserChatStrophe::OnReceieveRoomInfoUpdate(FXmppRoomId && RoomId)
```

AST · строки 1073–1084

```
1075 Объявляет — FXmppRoomStrophe* RoomPtr = Chatrooms.Find(RoomId);
1076 Если (RoomPtr != nullptr)
1078   Вызывает SendRequestRoomInfoConfigStanza(*RoomPtr)
1080 Иначе
1082   Вызывает UE_LOGF(LogXmpp, Warning, "MUC: OnReceieveRoomInfoUpdate Received RoomInfoUpdate for room we haven't joined: Room=%ls Connjid=%ls", *RoomId, *ConnectionManager.GetUserJid().Id)
```

<a id="sym-1506195"></a>

## FXmppMultiUserChatStrophe::SendJoinRoomStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1086 · function

```
bool FXmppMultiUserChatStrophe::SendJoinRoomStanza(const FXmppRoomStrophe & Room,const FString & Password)
```

AST · строки 1086–1111

```
1089 Объявляет — FStropheStanza JoinRoomStanza(ConnectionManager, Strophe::SN_PRESENCE);
1090 Вызывает JoinRoomStanza.SetTo(Room.GetRoomJid())
1092 Объявляет — FStropheStanza XStanza(ConnectionManager, Strophe::SN_X);
1093 Вызывает XStanza.SetNamespace(Strophe::SNS_MUC)
1094 Если (!Password.IsEmpty())
1096   Объявляет — FStropheStanza PasswordStanza(ConnectionManager, Strophe::SN_PASSWORD);
1097   Вызывает PasswordStanza.SetText(Password)
1098   Вызывает XStanza.AddChild(PasswordStanza)
1102 Объявляет — FStropheStanza HistoryStanza(ConnectionManager, Strophe::SN_HISTORY);
1103 Вызывает HistoryStanza.SetAttribute(Strophe::SA_MAXSTANZAS, FString::FromInt(MAX_MESSAGE_HISTORY))
1104 Вызывает XStanza.AddChild(HistoryStanza)
1107 Вызывает JoinRoomStanza.AddChild(XStanza)
1110 Возвращает ConnectionManager.SendStanza(MoveTemp(JoinRoomStanza))
```

<a id="sym-1506196"></a>

## FXmppMultiUserChatStrophe::SendExitRoomStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1113 · function

```
bool FXmppMultiUserChatStrophe::SendExitRoomStanza(const FXmppRoomStrophe & Room)
```

AST · строки 1113–1122

```
1115 Объявляет — FStropheStanza ExitPresence(ConnectionManager, Strophe::SN_PRESENCE);
1117 Вызывает ExitPresence.SetTo(Room.GetRoomJid())
1118 Вызывает ExitPresence.SetType(Strophe::ST_UNAVAILABLE)
1121 Возвращает ConnectionManager.SendStanza(MoveTemp(ExitPresence))
```

<a id="sym-1506197"></a>

## FXmppMultiUserChatStrophe::SendRequestRoomInfoConfigStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1124 · function

```
bool FXmppMultiUserChatStrophe::SendRequestRoomInfoConfigStanza(const FXmppRoomStrophe & Room)
```

AST · строки 1124–1141

```
1126 Объявляет — FStropheStanza IQStanza(ConnectionManager, Strophe::SN_IQ);
1128 Вызывает IQStanza.SetId(FGuid::NewGuid().ToString())
1129 Вызывает IQStanza.SetTo(Room.GetRoomJid().GetBareId())
1130 Вызывает IQStanza.SetFrom(ConnectionManager.GetUserJid())
1131 Вызывает IQStanza.SetType(Strophe::ST_GET)
1134 Объявляет — FStropheStanza QueryStanza(ConnectionManager, Strophe::SN_QUERY);
1135 Вызывает QueryStanza.SetNamespace(Strophe::SNS_DISCO_INFO)
1136 Вызывает IQStanza.AddChild(QueryStanza)
1140 Возвращает ConnectionManager.SendStanza(MoveTemp(IQStanza))
```

<a id="sym-1506198"></a>

## FXmppMultiUserChatStrophe::InternalConfigureRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1143 · function

```
bool FXmppMultiUserChatStrophe::InternalConfigureRoom(const FXmppRoomStrophe & Room,const FXmppRoomConfig & RoomConfig,EConfigureRoomTypeStrophe CallbackType)
```

AST · строки 1143–1197

```
1145 Объявляет — const auto SetStanzaConfig = [this](FStropheStanza& ParentStanza, const FString& Key, const FString& Value) { FStropheStanza FieldStanza(ConnectionManager, Strophe::SN_FIELD); FieldStanza.SetAttribute(Strophe::SA_VAR, Key); { FStropheStanza ValueStanza(ConnectionManager, Strophe::SN_VALUE); ValueStanza.SetText(Value); FieldStanza.AddChild(ValueStanza); } ParentStanza.AddChild(FieldStanza); };
1157 Объявляет — FStropheStanza IQStanza(ConnectionManager, Strophe::SN_IQ);
1159 Вызывает IQStanza.SetId(FGuid::NewGuid().ToString())
1160 Вызывает IQStanza.SetTo(Room.GetRoomJid().GetBareId())
1161 Вызывает IQStanza.SetFrom(ConnectionManager.GetUserJid())
1162 Вызывает IQStanza.SetType(Strophe::ST_SET)
1164 Объявляет — FStropheStanza QueryStanza(ConnectionManager, Strophe::SN_QUERY);
1166 Вызывает QueryStanza.SetNamespace(Strophe::SNS_MUC_OWNER)
1168 Объявляет — FStropheStanza XStanza(ConnectionManager, Strophe::SN_X);
1170 Вызывает XStanza.SetNamespace(Strophe::SNS_X_DATA)
1171 Вызывает XStanza.SetType(Strophe::ST_SUBMIT)
1172 Вызывает SetStanzaConfig(XStanza, TEXT("FORM_TYPE"), TEXT("http://jabber.org/protocol/muc#roomconfig"))
1173 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_roomname"), RoomConfig.RoomName)
1174 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_roomdesc"), RoomConfig.RoomDesc)
1175 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_persistentroom"), RoomConfig.bIsPersistent ? TEXT("1") : TEXT("0"))
1176 Вызывает SetStanzaConfig(XStanza, TEXT("muc#maxhistoryfetch"), FString::FromInt(RoomConfig.MaxMsgHistory))
1177 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_changesubject"), RoomConfig.bAllowChangeSubject ? TEXT("1") : TEXT("0"))
1178 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_anonymity"), FXmppRoomConfig::ConvertRoomAnonymityToString(RoomConfig.RoomAnonymity))
1179 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_membersonly"), RoomConfig.bIsMembersOnly ? TEXT("1") : TEXT("0"))
1180 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_moderatedroom"), RoomConfig.bIsModerated ? TEXT("1") : TEXT("0"))
1181 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_publicroom"), RoomConfig.bAllowPublicSearch ? TEXT("1") : TEXT("0"))
1182 Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_passwordprotectedroom"), RoomConfig.bIsPrivate ? TEXT("1") : TEXT("0"))
1183 Если (RoomConfig.bIsPrivate)
1185   Вызывает SetStanzaConfig(XStanza, TEXT("muc#roomconfig_roomsecret"), RoomConfig.Password)
1188 Вызывает QueryStanza.AddChild(XStanza)
1191 Вызывает IQStanza.AddChild(QueryStanza)
1194 Вызывает PendingRoomConfigCallbacks.Emplace(Room.GetRoomId(), CallbackType)
1196 Возвращает ConnectionManager.SendStanza(MoveTemp(IQStanza))
```

<a id="sym-1506199"></a>

## FXmppMultiUserChatStrophe::InternalConfigureRoom::__anon2ad4fc480102

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1146 · function

```
FXmppMultiUserChatStrophe::InternalConfigureRoom::__anon2ad4fc480102(FStropheStanza& ParentStanza, const FString& Key, const FString& Value)
```

Лямбда AST · строки 1146–1155

```
1145 Захват лямбды — [this]
1147 Объявляет — FStropheStanza FieldStanza(ConnectionManager, Strophe::SN_FIELD);
1148 Вызывает FieldStanza.SetAttribute(Strophe::SA_VAR, Key)
1150 Объявляет — FStropheStanza ValueStanza(ConnectionManager, Strophe::SN_VALUE);
1151 Вызывает ValueStanza.SetText(Value)
1152 Вызывает FieldStanza.AddChild(ValueStanza)
1154 Вызывает ParentStanza.AddChild(FieldStanza)
```

<a id="sym-1506200"></a>

## FXmppMultiUserChatStrophe::HandleCreateRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1199 · function

```
void FXmppMultiUserChatStrophe::HandleCreateRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1199–1234

```
1201 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleCreateRoomComplete: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1203 Объявляет — FXmppChatMemberRef ChatMember = MakeShareable(new FXmppChatMember(MemberPresence));
1205 Вызывает Room.Members.Emplace(ChatMember)
1207 Объявляет — FXmppRoomConfig* RoomConfigPtr = PendingRoomCreateConfigs.Find(Room.GetRoomId());
1208 Если (ensure(RoomConfigPtr != nullptr))
1210   Объявляет — const bool bIsOwner = ChatMember->Affiliation == EXmppChatMemberAffiliation::Owner;
1211   Если (bIsOwner)
1213     Объявляет — const bool bSuccess = InternalConfigureRoom(Room, *RoomConfigPtr, EConfigureRoomTypeStrophe::UseCreateCallback);
1214     Если (!bSuccess)
1216       Вызывает SendExitRoomStanza(Room)
1219   Иначе
1221     Записывает в Room.Status значение ERoomStatusStrophe::Joined
1223     Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), true, Room.GetRoomId(), FString())
1227   Вызывает PendingRoomCreateConfigs.Remove(Room.GetRoomId())
1229 Иначе
1231   Записывает в Room.Status значение ERoomStatusStrophe::Joined
1232   Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), false, Room.GetRoomId(), TEXT("Missing Room Configuration"))
```

<a id="sym-1506201"></a>

## FXmppMultiUserChatStrophe::HandleJoinPrivateRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1236 · function

```
void FXmppMultiUserChatStrophe::HandleJoinPrivateRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1236–1243

```
1238 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleJoinPrivateRoomComplete: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1240 Записывает в Room.Status значение ERoomStatusStrophe::Joined
1241 Вызывает Room.Members.Emplace(MakeShareable(new FXmppChatMember(MemberPresence)))
1242 Вызывает OnXmppRoomJoinPrivateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), true, Room.GetRoomId(), FString())
```

<a id="sym-1506202"></a>

## FXmppMultiUserChatStrophe::HandleJoinPublicRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1245 · function

```
void FXmppMultiUserChatStrophe::HandleJoinPublicRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1245–1252

```
1247 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleJoinPublicRoomComplete: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1249 Записывает в Room.Status значение ERoomStatusStrophe::Joined
1250 Вызывает Room.Members.Emplace(MakeShareable(new FXmppChatMember(MemberPresence)))
1251 Вызывает OnXmppRoomJoinPublicCompleteDelegate.Broadcast(ConnectionManager.AsShared(), true, Room.GetRoomId(), FString())
```

<a id="sym-1506203"></a>

## FXmppMultiUserChatStrophe::HandleExitRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1254 · function

```
void FXmppMultiUserChatStrophe::HandleExitRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1254–1273

```
1256 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleExitRoomComplete: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1258 Если (Room.Status == ERoomStatusStrophe::CreatePending)
1260   Вызывает OnXmppRoomCreateCompleteDelegate.Broadcast(ConnectionManager.AsShared(), false, Room.GetRoomId(), TEXT("Failed to configure room"))
1262 Иначе
1264   Если (Room.Status != ERoomStatusStrophe::ExitPending)
1266     Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: Server initiated room exit complete; in state %ls", LexToString(Room.Status))
1268   Вызывает OnXmppRoomExitCompleteDelegate.Broadcast(ConnectionManager.AsShared(), true, Room.GetRoomId(), FString())
1272 Вызывает Chatrooms.Remove(Room.GetRoomId())
```

<a id="sym-1506204"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberJoined

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1275 · function

```
void FXmppMultiUserChatStrophe::HandleRoomMemberJoined(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1275–1289

```
1277 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleRoomMemberJoined: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1279 Объявляет — FXmppChatMemberRef NewMember = MakeShareable(new FXmppChatMember(MemberPresence));
1281 Если (NewMember->Affiliation == EXmppChatMemberAffiliation::Owner)
1283   Записывает в Room.Info.OwnerId значение MemberPresence.UserJid.Resource
1286 Вызывает Room.Members.Emplace(NewMember)
1288 Вызывает OnXmppRoomMemberJoinDelegate.Broadcast(ConnectionManager.AsShared(), Room.GetRoomId(), MemberPresence.UserJid)
```

<a id="sym-1506205"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberChanged

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1291 · function

```
void FXmppMultiUserChatStrophe::HandleRoomMemberChanged(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1291–1308

```
1293 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleRoomMemberChanged: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1295 Перебор — for (FXmppChatMemberRef& Member : Room.Members)
1297   Если (Member->RoomMemberJid == MemberPresence.UserJid)
1300     Записывает в Member->UserPresence значение MemberPresence
1301     Записывает в Member->Affiliation значение EXmppChatMemberAffiliation::ToType(MemberPresence.Affiliation)
1302     Записывает в Member->Role значение EXmppChatMemberRole::ToType(MemberPresence.Role)
1303     Выходит из ближайшего цикла или switch — break;
1307 Вызывает OnXmppRoomMemberChangedDelegate.Broadcast(ConnectionManager.AsShared(), Room.GetRoomId(), MemberPresence.UserJid)
```

<a id="sym-1506206"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberLeft

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1310 · function

```
void FXmppMultiUserChatStrophe::HandleRoomMemberLeft(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

AST · строки 1310–1326

```
1312 Вызывает UE_LOGF(LogXmpp, Verbose, "MUC: HandleRoomMemberLeft: Room: %ls User: %ls", *Room.GetRoomId(), *MemberPresence.GetNickName())
1314 Объявляет — const int32 RoomMemberCount = Room.Members.Num();
1315 Цикл — for (int32 Index = 0; Index < RoomMemberCount; ++Index)
1317   Объявляет — const FXmppChatMemberRef& Member = Room.Members[Index];
1318   Если (Member->RoomMemberJid == MemberPresence.UserJid)
1320     Вызывает Room.Members.RemoveAt(Index)
1321     Выходит из ближайшего цикла или switch — break;
1325 Вызывает OnXmppRoomMemberExitDelegate.Broadcast(ConnectionManager.AsShared(), Room.GetRoomId(), MemberPresence.UserJid)
```

<a id="sym-1506207"></a>

## FXmppMultiUserChatStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.cpp, строка 1328 · function

```
void FXmppMultiUserChatStrophe::CleanupMessages()
```

AST · строки 1328–1378

```
1330 Цикл с условием — while (!IncomingMucPresenceUpdates.IsEmpty())
1332   Объявляет — TUniquePtr<FXmppMucPresence> MucPresence;
1333   Вызывает IncomingMucPresenceUpdates.Dequeue(MucPresence)
1334   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1337 Цикл с условием — while (!IncomingMucPresenceErrors.IsEmpty())
1339   Объявляет — FXmppStropheErrorPair ErrorInfo;
1340   Вызывает IncomingMucPresenceErrors.Dequeue(ErrorInfo)
1341   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1344 Цикл с условием — while (!IncomingGroupChatMessages.IsEmpty())
1346   Объявляет — TUniquePtr<FXmppChatMessage> GroupChatMessage;
1347   Вызывает IncomingGroupChatMessages.Dequeue(GroupChatMessage)
1348   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1351 Цикл с условием — while (!IncomingRoomSubjects.IsEmpty())
1353   Объявляет — FXmppStropheSubjectUpdate NewSubject;
1354   Вызывает IncomingRoomSubjects.Dequeue(NewSubject)
1355   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1358 Цикл с условием — while (!IncomingRoomConfigErrors.IsEmpty())
1360   Объявляет — FXmppStropheErrorPair RoomConfigError;
1361   Вызывает IncomingRoomConfigErrors.Dequeue(RoomConfigError)
1362   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1365 Цикл с условием — while (!IncomingRoomConfigWriteSuccesses.IsEmpty())
1367   Объявляет — FXmppRoomId RoomId;
1368   Вызывает IncomingRoomConfigWriteSuccesses.Dequeue(RoomId)
1369   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
1372 Цикл с условием — while (!IncomingRoomInfoUpdates.IsEmpty())
1374   Объявляет — FXmppRoomId RoomId;
1375   Вызывает IncomingRoomInfoUpdates.Dequeue(RoomId)
1376   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
```

<a id="sym-1506208"></a>

## LexToString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 28 · function

```
const TCHAR * LexToString(ERoomStatusStrophe Value)
```

AST · строки 28–48

```
30 Выбор ветви — switch (Value)
32   Ветка ERoomStatusStrophe::NotJoined
33     Возвращает TEXT("NotJoined")
34   Ветка ERoomStatusStrophe::Joined
35     Возвращает TEXT("Joined")
36   Ветка ERoomStatusStrophe::CreatePending
37     Возвращает TEXT("CreatePending")
38   Ветка ERoomStatusStrophe::JoinPrivatePending
39     Возвращает TEXT("JoinPrivatePending")
40   Ветка ERoomStatusStrophe::JoinPublicPending
41     Возвращает TEXT("JoinPublicPending")
42   Ветка ERoomStatusStrophe::ExitPending
43     Возвращает TEXT("ExitPending")
46 Вызывает checkf(false, TEXT("Unhandled ERoomStatusStrophe %d"), static_cast<int32>(Value))
47 Возвращает TEXT("Unknown")
```

<a id="sym-1506209"></a>

## FXmppRoomStrophe::FXmppRoomStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 57 · function

```
FXmppRoomStrophe::FXmppRoomStrophe()
```

AST · строки 57–60

```
58 Инициализирует — : Status(ERoomStatusStrophe::NotJoined)
59 Пустое тело функции.
```

<a id="sym-1506210"></a>

## FXmppRoomStrophe::AddNewMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 62 · function

```
void FXmppRoomStrophe::AddNewMessage(const TSharedRef<FXmppChatMessage> & ChatMessage)
```

AST · строки 62–69

```
64 Вызывает LastMessages.Add(ChatMessage)
65 Если (LastMessages.Num() > MAX_MESSAGE_HISTORY)
67   Вызывает LastMessages.RemoveAt(0)
```

<a id="sym-1506211"></a>

## FXmppRoomStrophe::HasMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 77 · function

```
bool FXmppRoomStrophe::HasMember(const FXmppUserJid & RoomMemberJid) const
```

AST · строки 77–81

```
79 Объявляет — FXmppChatMemberPtr FoundMember = GetMember(RoomMemberJid);
80 Возвращает FoundMember.IsValid()
```

<a id="sym-1506212"></a>

## FXmppRoomStrophe::GetMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 89 · function

```
FXmppChatMemberPtr FXmppRoomStrophe::GetMember(const FXmppUserJid & RoomMemberJid) const
```

AST · строки 89–100

```
91 Перебор — for (const FXmppChatMemberRef& Member : Members)
93   Если (Member->RoomMemberJid == RoomMemberJid)
95     Возвращает Member
99 Возвращает FXmppChatMemberPtr()
```

<a id="sym-1506213"></a>

## FXmppRoomStrophe::GetRoomId

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 102 · function

```
FXmppRoomId & FXmppRoomStrophe::GetRoomId()
```

Границы Ctags · строки 102–102

```
102 Возвращает Info.Id
```

<a id="sym-1506214"></a>

## FXmppRoomStrophe::GetRoomId

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 103 · function

```
const FXmppRoomId & FXmppRoomStrophe::GetRoomId() const
```

Границы Ctags · строки 103–103

```
103 Возвращает Info.Id
```

<a id="sym-1506215"></a>

## FXmppRoomStrophe::GetNickname

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 105 · function

```
FString & FXmppRoomStrophe::GetNickname()
```

Границы Ctags · строки 105–105

```
105 Возвращает RoomJid.Resource
```

<a id="sym-1506216"></a>

## FXmppRoomStrophe::GetNickname

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 106 · function

```
const FString & FXmppRoomStrophe::GetNickname() const
```

Границы Ctags · строки 106–106

```
106 Возвращает RoomJid.Resource
```

<a id="sym-1506217"></a>

## FXmppRoomStrophe::GetRoomJid

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 108 · function

```
FXmppUserJid & FXmppRoomStrophe::GetRoomJid()
```

Границы Ctags · строки 108–108

```
108 Возвращает RoomJid
```

<a id="sym-1506218"></a>

## FXmppRoomStrophe::GetRoomJid

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 109 · function

```
const FXmppUserJid & FXmppRoomStrophe::GetRoomJid() const
```

Границы Ctags · строки 109–109

```
109 Возвращает RoomJid
```

<a id="sym-1506219"></a>

## FXmppMultiUserChatStrophe::FXmppMultiUserChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 147 · prototype

```
FXmppMultiUserChatStrophe::FXmppMultiUserChatStrophe(class FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506160)

Комментарий исходника

```
FXmppMultiUserChatStrophe
```

<a id="sym-1506220"></a>

## FXmppMultiUserChatStrophe::~FXmppMultiUserChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 148 · prototype

```
FXmppMultiUserChatStrophe::~FXmppMultiUserChatStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506161)

<a id="sym-1506221"></a>

## FXmppMultiUserChatStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 151 · prototype

```
bool FXmppMultiUserChatStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506164)

Комментарий исходника

```
XMPP Thread
```

<a id="sym-1506222"></a>

## FXmppMultiUserChatStrophe::HandlePresenceStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 152 · prototype

```
bool FXmppMultiUserChatStrophe::HandlePresenceStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506165)

<a id="sym-1506223"></a>

## FXmppMultiUserChatStrophe::HandlePresenceErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 153 · prototype

```
bool FXmppMultiUserChatStrophe::HandlePresenceErrorStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506166)

<a id="sym-1506224"></a>

## FXmppMultiUserChatStrophe::HandleGroupChatStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 154 · prototype

```
bool FXmppMultiUserChatStrophe::HandleGroupChatStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506167)

<a id="sym-1506225"></a>

## FXmppMultiUserChatStrophe::HandleGroupChatErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 155 · prototype

```
bool FXmppMultiUserChatStrophe::HandleGroupChatErrorStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506168)

<a id="sym-1506226"></a>

## FXmppMultiUserChatStrophe::HandleRoomConfigStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 156 · prototype

```
bool FXmppMultiUserChatStrophe::HandleRoomConfigStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506169)

<a id="sym-1506227"></a>

## FXmppMultiUserChatStrophe::HandleRoomConfigErrorStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 157 · prototype

```
bool FXmppMultiUserChatStrophe::HandleRoomConfigErrorStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506170)

<a id="sym-1506228"></a>

## FXmppMultiUserChatStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 160 · prototype

```
void FXmppMultiUserChatStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506162)

Комментарий исходника

```
Game Thread
```

<a id="sym-1506229"></a>

## FXmppMultiUserChatStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 161 · prototype

```
void FXmppMultiUserChatStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506163)

<a id="sym-1506230"></a>

## FXmppMultiUserChatStrophe::CreateRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 164 · prototype

```
bool FXmppMultiUserChatStrophe::CreateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FXmppRoomConfig & RoomConfig)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506171)

Комментарий исходника

```
IXmppMultiUserChat
```

<a id="sym-1506231"></a>

## FXmppMultiUserChatStrophe::ConfigureRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 165 · prototype

```
bool FXmppMultiUserChatStrophe::ConfigureRoom(const FXmppRoomId & RoomId,const FXmppRoomConfig & RoomConfig)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506172)

<a id="sym-1506232"></a>

## FXmppMultiUserChatStrophe::RefreshRoomInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 166 · prototype

```
bool FXmppMultiUserChatStrophe::RefreshRoomInfo(const FXmppRoomId & RoomId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506173)

<a id="sym-1506233"></a>

## FXmppMultiUserChatStrophe::JoinPublicRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 167 · prototype

```
bool FXmppMultiUserChatStrophe::JoinPublicRoom(const FXmppRoomId & RoomId,const FString & Nickname)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506174)

<a id="sym-1506234"></a>

## FXmppMultiUserChatStrophe::JoinPrivateRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 168 · prototype

```
bool FXmppMultiUserChatStrophe::JoinPrivateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FString & Password)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506175)

<a id="sym-1506235"></a>

## FXmppMultiUserChatStrophe::RegisterMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 169 · prototype

```
bool FXmppMultiUserChatStrophe::RegisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506176)

<a id="sym-1506236"></a>

## FXmppMultiUserChatStrophe::UnregisterMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 170 · prototype

```
bool FXmppMultiUserChatStrophe::UnregisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506177)

<a id="sym-1506237"></a>

## FXmppMultiUserChatStrophe::ExitRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 171 · prototype

```
bool FXmppMultiUserChatStrophe::ExitRoom(const FXmppRoomId & RoomId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506178)

<a id="sym-1506238"></a>

## FXmppMultiUserChatStrophe::SendChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 172 · prototype

```
bool FXmppMultiUserChatStrophe::SendChat(const FXmppRoomId & RoomId,const class FString & MsgBody,const FString & ChatInfo)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506179)

<a id="sym-1506239"></a>

## FXmppMultiUserChatStrophe::GetJoinedRooms

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 173 · prototype

```
void FXmppMultiUserChatStrophe::GetJoinedRooms(TArray<FXmppRoomId> & OutRooms)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506180)

<a id="sym-1506240"></a>

## FXmppMultiUserChatStrophe::GetRoomInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 174 · prototype

```
bool FXmppMultiUserChatStrophe::GetRoomInfo(const FXmppRoomId & RoomId,FXmppRoomInfo & OutRoomInfo)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506181)

<a id="sym-1506241"></a>

## FXmppMultiUserChatStrophe::GetMembers

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 175 · prototype

```
bool FXmppMultiUserChatStrophe::GetMembers(const FXmppRoomId & RoomId,TArray<FXmppChatMemberRef> & OutMembers)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506182)

<a id="sym-1506242"></a>

## FXmppMultiUserChatStrophe::GetMember

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 176 · prototype

```
FXmppChatMemberPtr FXmppMultiUserChatStrophe::GetMember(const FXmppRoomId & RoomId,const FXmppUserJid & MemberJid)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506183)

<a id="sym-1506243"></a>

## FXmppMultiUserChatStrophe::GetLastMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 177 · prototype

```
bool FXmppMultiUserChatStrophe::GetLastMessages(const FXmppRoomId & RoomId,int32 NumMessages,TArray<TSharedRef<FXmppChatMessage>> & OutMessages)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506184)

<a id="sym-1506244"></a>

## FXmppMultiUserChatStrophe::HandleMucPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 178 · prototype

```
void FXmppMultiUserChatStrophe::HandleMucPresence(const FXmppMucPresence & MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506185)

<a id="sym-1506245"></a>

## FXmppMultiUserChatStrophe::DumpMultiUserChatState

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 179 · prototype

```
void FXmppMultiUserChatStrophe::DumpMultiUserChatState() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506186)

<a id="sym-1506246"></a>

## FXmppMultiUserChatStrophe::OnRoomCreated

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 180 · function

```
FOnXmppRoomCreateComplete & FXmppMultiUserChatStrophe::OnRoomCreated()
```

Границы Ctags · строки 180–180

```
180 Возвращает OnXmppRoomCreateCompleteDelegate
```

<a id="sym-1506247"></a>

## FXmppMultiUserChatStrophe::OnRoomConfigured

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 181 · function

```
FOnXmppRoomConfigureComplete & FXmppMultiUserChatStrophe::OnRoomConfigured()
```

Границы Ctags · строки 181–181

```
181 Возвращает OnXmppRoomConfiguredDelegate
```

<a id="sym-1506248"></a>

## FXmppMultiUserChatStrophe::OnRoomInfoRefreshed

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 182 · function

```
FOnXmppRoomInfoRefreshComplete & FXmppMultiUserChatStrophe::OnRoomInfoRefreshed()
```

Границы Ctags · строки 182–182

```
182 Возвращает OnXmppRoomInfoRefreshedDelegate
```

<a id="sym-1506249"></a>

## FXmppMultiUserChatStrophe::OnJoinPublicRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 183 · function

```
FOnXmppRoomJoinPublicComplete & FXmppMultiUserChatStrophe::OnJoinPublicRoom()
```

Границы Ctags · строки 183–183

```
183 Возвращает OnXmppRoomJoinPublicCompleteDelegate
```

<a id="sym-1506250"></a>

## FXmppMultiUserChatStrophe::OnJoinPrivateRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 184 · function

```
FOnXmppRoomJoinPrivateComplete & FXmppMultiUserChatStrophe::OnJoinPrivateRoom()
```

Границы Ctags · строки 184–184

```
184 Возвращает OnXmppRoomJoinPrivateCompleteDelegate
```

<a id="sym-1506251"></a>

## FXmppMultiUserChatStrophe::OnExitRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 185 · function

```
FOnXmppRoomExitComplete & FXmppMultiUserChatStrophe::OnExitRoom()
```

Границы Ctags · строки 185–185

```
185 Возвращает OnXmppRoomExitCompleteDelegate
```

<a id="sym-1506252"></a>

## FXmppMultiUserChatStrophe::OnRoomMemberJoin

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 186 · function

```
FOnXmppRoomMemberJoin & FXmppMultiUserChatStrophe::OnRoomMemberJoin()
```

Границы Ctags · строки 186–186

```
186 Возвращает OnXmppRoomMemberJoinDelegate
```

<a id="sym-1506253"></a>

## FXmppMultiUserChatStrophe::OnRoomMemberExit

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 187 · function

```
FOnXmppRoomMemberExit & FXmppMultiUserChatStrophe::OnRoomMemberExit()
```

Границы Ctags · строки 187–187

```
187 Возвращает OnXmppRoomMemberExitDelegate
```

<a id="sym-1506254"></a>

## FXmppMultiUserChatStrophe::OnRoomMemberChanged

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 188 · function

```
FOnXmppRoomMemberChanged & FXmppMultiUserChatStrophe::OnRoomMemberChanged()
```

Границы Ctags · строки 188–188

```
188 Возвращает OnXmppRoomMemberChangedDelegate
```

<a id="sym-1506255"></a>

## FXmppMultiUserChatStrophe::OnRoomChatReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 189 · function

```
FOnXmppRoomChatReceived & FXmppMultiUserChatStrophe::OnRoomChatReceived()
```

Границы Ctags · строки 189–189

```
189 Возвращает OnXmppRoomChatReceivedDelegate
```

<a id="sym-1506256"></a>

## FXmppMultiUserChatStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 192 · prototype

```
bool FXmppMultiUserChatStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506187)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506257"></a>

## FXmppMultiUserChatStrophe::OnReceiveMucPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 195 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveMucPresence(FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506188)

<a id="sym-1506258"></a>

## FXmppMultiUserChatStrophe::OnReceiveMucPresenceError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 196 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveMucPresenceError(FXmppStropheErrorPair && PresenceError)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506189)

<a id="sym-1506259"></a>

## FXmppMultiUserChatStrophe::OnReceiveGroupChatMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 197 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveGroupChatMessage(TUniquePtr<FXmppChatMessage> && GroupChatMessage)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506190)

<a id="sym-1506260"></a>

## FXmppMultiUserChatStrophe::OnReceiveGroupChatSubject

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 198 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveGroupChatSubject(FXmppStropheSubjectUpdate && GroupChatMessage)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506191)

<a id="sym-1506261"></a>

## FXmppMultiUserChatStrophe::OnReceiveRoomConfigError

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 199 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveRoomConfigError(FXmppStropheErrorPair && RoomConfigError)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506192)

<a id="sym-1506262"></a>

## FXmppMultiUserChatStrophe::OnReceiveRoomConfigSuccess

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 200 · prototype

```
void FXmppMultiUserChatStrophe::OnReceiveRoomConfigSuccess(FXmppRoomId && RoomId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506193)

<a id="sym-1506263"></a>

## FXmppMultiUserChatStrophe::OnReceieveRoomInfoUpdate

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 201 · prototype

```
void FXmppMultiUserChatStrophe::OnReceieveRoomInfoUpdate(FXmppRoomId && RoomId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506194)

<a id="sym-1506264"></a>

## FXmppMultiUserChatStrophe::SendJoinRoomStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 203 · prototype

```
bool FXmppMultiUserChatStrophe::SendJoinRoomStanza(const FXmppRoomStrophe & Room,const FString & Password=FString ())
```

[Разбор связанной реализации](symbols-1507.md#sym-1506195)

<a id="sym-1506265"></a>

## FXmppMultiUserChatStrophe::SendExitRoomStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 204 · prototype

```
bool FXmppMultiUserChatStrophe::SendExitRoomStanza(const FXmppRoomStrophe & Room)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506196)

<a id="sym-1506266"></a>

## FXmppMultiUserChatStrophe::SendRequestRoomInfoConfigStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 205 · prototype

```
bool FXmppMultiUserChatStrophe::SendRequestRoomInfoConfigStanza(const FXmppRoomStrophe & Room)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506197)

<a id="sym-1506267"></a>

## FXmppMultiUserChatStrophe::InternalConfigureRoom

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 207 · prototype

```
bool FXmppMultiUserChatStrophe::InternalConfigureRoom(const FXmppRoomStrophe & Room,const FXmppRoomConfig & RoomConfig,EConfigureRoomTypeStrophe CallbackType)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506198)

<a id="sym-1506268"></a>

## FXmppMultiUserChatStrophe::HandleCreateRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 210 · prototype

```
void FXmppMultiUserChatStrophe::HandleCreateRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506200)

Комментарий исходника

```
Events that happen to us
```

<a id="sym-1506269"></a>

## FXmppMultiUserChatStrophe::HandleJoinPrivateRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 211 · prototype

```
void FXmppMultiUserChatStrophe::HandleJoinPrivateRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506201)

<a id="sym-1506270"></a>

## FXmppMultiUserChatStrophe::HandleJoinPublicRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 212 · prototype

```
void FXmppMultiUserChatStrophe::HandleJoinPublicRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506202)

<a id="sym-1506271"></a>

## FXmppMultiUserChatStrophe::HandleExitRoomComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 213 · prototype

```
void FXmppMultiUserChatStrophe::HandleExitRoomComplete(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506203)

<a id="sym-1506272"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberJoined

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 216 · prototype

```
void FXmppMultiUserChatStrophe::HandleRoomMemberJoined(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506204)

Комментарий исходника

```
Events that happen to others in our rooms
```

<a id="sym-1506273"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberChanged

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 217 · prototype

```
void FXmppMultiUserChatStrophe::HandleRoomMemberChanged(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506205)

<a id="sym-1506274"></a>

## FXmppMultiUserChatStrophe::HandleRoomMemberLeft

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 218 · prototype

```
void FXmppMultiUserChatStrophe::HandleRoomMemberLeft(FXmppRoomStrophe & Room,FXmppMucPresence && MemberPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506206)

<a id="sym-1506275"></a>

## FXmppMultiUserChatStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppMultiUserChatStrophe.h, строка 221 · prototype

```
void FXmppMultiUserChatStrophe::CleanupMessages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506207)

Комментарий исходника

```
Remove pending messages and engine KeepAwake calls
```

<a id="sym-1506276"></a>

## FXmppPingStrophe::FXmppPingStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 17 · function

```
FXmppPingStrophe::FXmppPingStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 17–26

```
18 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager) , TimeSinceLastClientPing(0.0f) , bWaitingForPong(false) , SecondsSinceLastServerPong(0.0f) , bHasReceievedServerPong(false) , MissedPongs(0)
25 Пустое тело функции.
```

<a id="sym-1506277"></a>

## FXmppPingStrophe::~FXmppPingStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 28 · function

```
FXmppPingStrophe::~FXmppPingStrophe()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает CleanupMessages()
```

<a id="sym-1506278"></a>

## FXmppPingStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 33 · function

```
bool FXmppPingStrophe::Tick(float DeltaTime)
```

AST · строки 33–64

```
35 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppPingStrophe_Tick)
38 Цикл с условием — while (!IncomingPings.IsEmpty())
40   Объявляет — FXmppPingReceivedInfo ReceivedPing;
41   Если (IncomingPings.Dequeue(ReceivedPing))
43     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
44     Вызывает ReplyToPing(MoveTemp(ReceivedPing))
48 Если (ConnectionManager.GetLoginStatus() == EXmppLoginStatus::LoggedIn)
51   Обновляет TimeSinceLastClientPing операцией += с DeltaTime
52   Если (TimeSinceLastClientPing >= ConnectionManager.GetServer().PingInterval)
54     Вызывает SendClientPing()
56   Иначе
56     Если (bWaitingForPong)
58       Вызывает CheckXmppPongTimeout(DeltaTime)
63 Возвращает true
```

<a id="sym-1506279"></a>

## FXmppPingStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 66 · function

```
void FXmppPingStrophe::OnDisconnect()
```

AST · строки 66–75

```
68 Вызывает CleanupMessages()
71 Вызывает ResetPingTimer()
74 Вызывает ResetPongTimer()
```

<a id="sym-1506280"></a>

## FXmppPingStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 77 · function

```
void FXmppPingStrophe::OnReconnect()
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-1506281"></a>

## FXmppPingStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 82 · function

```
bool FXmppPingStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 82–123

```
85 Если (IncomingStanza.GetName() != Strophe::SN_IQ)
87   Возвращает false
91 Объявляет — const FString StanzaType = IncomingStanza.GetType();
93 Объявляет — const bool bIsErrorType = StanzaType == Strophe::ST_ERROR;
94 Объявляет — const bool bIsGetType = StanzaType == Strophe::ST_GET;
95 Объявляет — const bool bIsResultType = StanzaType == Strophe::ST_RESULT;
97 Если (!bIsGetType && !bIsResultType && !bIsErrorType )
99   Возвращает false
103 Если (bIsResultType)
106   Записывает в bHasReceievedServerPong значение true
107   Возвращает true
111 Если (!IncomingStanza.HasChildByNameAndNamespace(Strophe::SN_PING, Strophe::SNS_PING))
113   Возвращает false
117 Если (bIsErrorType)
119   Возвращает true
122 Возвращает HandlePingStanza(IncomingStanza)
```

<a id="sym-1506282"></a>

## FXmppPingStrophe::ResetPingTimer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 125 · function

```
void FXmppPingStrophe::ResetPingTimer()
```

AST · строки 125–129

```
127 Вызывает UE_LOGF(LogXmpp, VeryVerbose, "Resetting timer for Client-To-Server XMPP Ping")
128 Записывает в TimeSinceLastClientPing значение 0.0f
```

<a id="sym-1506283"></a>

## FXmppPingStrophe::ResetPongTimer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 131 · function

```
void FXmppPingStrophe::ResetPongTimer()
```

AST · строки 131–139

```
133 Вызывает UE_LOGF(LogXmpp, VeryVerbose, "Resetting timer for Client-To-Server XMPP Pong")
135 Записывает в bWaitingForPong значение false
136 Записывает в bHasReceievedServerPong значение false
137 Записывает в SecondsSinceLastServerPong значение 0.0f
138 Записывает в MissedPongs значение 0
```

<a id="sym-1506284"></a>

## FXmppPingStrophe::HandlePingStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 141 · function

```
bool FXmppPingStrophe::HandlePingStanza(const FStropheStanza & PingStanza)
```

AST · строки 141–146

```
143 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
144 Вызывает IncomingPings.Enqueue(FXmppPingReceivedInfo(PingStanza.GetFrom(), PingStanza.GetId()))
145 Возвращает true
```

<a id="sym-1506285"></a>

## FXmppPingStrophe::ReplyToPing

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 148 · function

```
void FXmppPingStrophe::ReplyToPing(FXmppPingReceivedInfo && ReceivedPing)
```

AST · строки 148–164

```
150 Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
152   Завершает вызов без значения
155 Объявляет — FStropheStanza PingReply(ConnectionManager, Strophe::SN_IQ);
157 Вызывает PingReply.SetFrom(ConnectionManager.GetUserJid())
158 Вызывает PingReply.SetTo(ReceivedPing.FromJid)
159 Вызывает PingReply.SetId(MoveTemp(ReceivedPing.PingId))
160 Вызывает PingReply.SetType(Strophe::ST_RESULT)
163 Вызывает ConnectionManager.SendStanza(MoveTemp(PingReply))
```

<a id="sym-1506286"></a>

## FXmppPingStrophe::SendClientPing

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 166 · function

```
void FXmppPingStrophe::SendClientPing()
```

AST · строки 166–189

```
168 Вызывает UE_LOGF(LogXmpp, Verbose, "Sending Client-To-Server XMPP Ping")
170 Объявляет — FStropheStanza ClientPing(ConnectionManager, Strophe::SN_IQ);
172 Вызывает ClientPing.SetFrom(ConnectionManager.GetUserJid())
173 Вызывает ClientPing.SetTo(ConnectionManager.GetServer().Domain)
174 Вызывает ClientPing.SetType(Strophe::ST_GET)
175 Вызывает ClientPing.SetId(FGuid::NewGuid().ToString())
177 Объявляет — FStropheStanza PingChild(ConnectionManager, Strophe::SN_PING);
179 Вызывает PingChild.SetNamespace(Strophe::SNS_PING)
181 Вызывает ClientPing.AddChild(PingChild)
184 Если (ConnectionManager.SendStanza(MoveTemp(ClientPing)))
186   Вызывает ResetPingTimer()
187   Записывает в bWaitingForPong значение true
```

<a id="sym-1506287"></a>

## FXmppPingStrophe::CheckXmppPongTimeout

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 191 · function

```
void FXmppPingStrophe::CheckXmppPongTimeout(float DeltaTime)
```

AST · строки 191–224

```
194 Если (bHasReceievedServerPong)
197   Вызывает ResetPongTimer()
199 Иначе
201   Объявляет — const FXmppServer& XmppServer = ConnectionManager.GetServer();
204   Обновляет SecondsSinceLastServerPong операцией += с DeltaTime
205   Если (SecondsSinceLastServerPong >= XmppServer.PingTimeout)
207     Операция — ++MissedPongs
208     Вызывает UE_LOGF(LogXmpp, Warning, "XMPP Ping Timeout of %0.2f seconds reached, of %d/%d allowed", XmppServer.PingTimeout, MissedPongs, XmppServer.MaxPingRetries)
209     Если (MissedPongs > XmppServer.MaxPingRetries)
212       Вызывает UE_LOGF(LogXmpp, Warning, "Max missed XMPP pings detected (%d/%d)", MissedPongs, XmppServer.MaxPingRetries)
213       Вызывает ResetPongTimer()
214       Вызывает ConnectionManager.Logout()
216     Иначе
219       Записывает в bWaitingForPong значение false
220       Записывает в SecondsSinceLastServerPong значение 0.0f
```

<a id="sym-1506288"></a>

## FXmppPingStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.cpp, строка 226 · function

```
void FXmppPingStrophe::CleanupMessages()
```

AST · строки 226–234

```
228 Цикл с условием — while (!IncomingPings.IsEmpty())
230   Объявляет — FXmppPingReceivedInfo ReceivedPing;
231   Вызывает IncomingPings.Dequeue(ReceivedPing)
232   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
```

<a id="sym-1506289"></a>

## FXmppPingReceivedInfo::FXmppPingReceivedInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 24 · function

```
FXmppPingReceivedInfo::FXmppPingReceivedInfo()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1506290"></a>

## FXmppPingReceivedInfo::FXmppPingReceivedInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 28 · function

```
FXmppPingReceivedInfo::FXmppPingReceivedInfo(FXmppUserJid && InFromJid,FString && InPingId)
```

AST · строки 28–32

```
29 Инициализирует — : FromJid(MoveTemp(InFromJid)) , PingId(MoveTemp(InPingId))
31 Пустое тело функции.
```

<a id="sym-1506291"></a>

## FXmppPingStrophe::FXmppPingStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 40 · prototype

```
FXmppPingStrophe::FXmppPingStrophe(FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506276)

Комментарий исходника

```
FXmppPingStrophe
```

<a id="sym-1506292"></a>

## FXmppPingStrophe::~FXmppPingStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 41 · prototype

```
FXmppPingStrophe::~FXmppPingStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506277)

<a id="sym-1506293"></a>

## FXmppPingStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 44 · prototype

```
bool FXmppPingStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506278)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506294"></a>

## FXmppPingStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 47 · prototype

```
void FXmppPingStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506279)

Комментарий исходника

```
Clear any caches on disconnect
```

<a id="sym-1506295"></a>

## FXmppPingStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 48 · prototype

```
void FXmppPingStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506280)

<a id="sym-1506296"></a>

## FXmppPingStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 51 · prototype

```
bool FXmppPingStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506281)

Комментарий исходника

```
Determine if an incoming stanza is a ping stanza
```

<a id="sym-1506297"></a>

## FXmppPingStrophe::ResetPingTimer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 54 · prototype

```
void FXmppPingStrophe::ResetPingTimer()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506282)

Комментарий исходника

```
Reset the ping timer (usually due to incoming/outgoing traffic)
```

<a id="sym-1506298"></a>

## FXmppPingStrophe::ResetPongTimer

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 57 · prototype

```
void FXmppPingStrophe::ResetPongTimer()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506283)

Комментарий исходника

```
Reset the pong timer (usually due to incoming traffic)
```

<a id="sym-1506299"></a>

## FXmppPingStrophe::HandlePingStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 61 · prototype

```
bool FXmppPingStrophe::HandlePingStanza(const FStropheStanza & PingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506284)

Комментарий исходника

```
Process parsing a ping we have received and queue it to be replied to
```

<a id="sym-1506300"></a>

## FXmppPingStrophe::ReplyToPing

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 64 · prototype

```
void FXmppPingStrophe::ReplyToPing(FXmppPingReceivedInfo && ReceivedPing)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506285)

Комментарий исходника

```
Queue a reply to a specific ping we received
```

<a id="sym-1506301"></a>

## FXmppPingStrophe::SendClientPing

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 67 · prototype

```
void FXmppPingStrophe::SendClientPing()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506286)

Комментарий исходника

```
Send a ping from the client to the server
```

<a id="sym-1506302"></a>

## FXmppPingStrophe::CheckXmppPongTimeout

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 70 · prototype

```
void FXmppPingStrophe::CheckXmppPongTimeout(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506287)

Комментарий исходника

```
Check the current status of our Xmpp ping responses; may lead to disconnection requests
```

<a id="sym-1506303"></a>

## FXmppPingStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPingStrophe.h, строка 73 · prototype

```
void FXmppPingStrophe::CleanupMessages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506288)

Комментарий исходника

```
Remove pending messages and engine KeepAwake calls
```

<a id="sym-1506304"></a>

## FXmppPresenceStrophe::FXmppPresenceStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 15 · function

```
FXmppPresenceStrophe::FXmppPresenceStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 15–20

```
16 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager)
18 Пустое тело функции.
```

<a id="sym-1506305"></a>

## FXmppPresenceStrophe::~FXmppPresenceStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 22 · function

```
FXmppPresenceStrophe::~FXmppPresenceStrophe()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает CleanupMessages()
```

<a id="sym-1506306"></a>

## FXmppPresenceStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 27 · function

```
void FXmppPresenceStrophe::OnDisconnect()
```

AST · строки 27–35

```
29 Если (RosterMembers.Num() > 0)
31   Вызывает RosterMembers.Empty()
34 Вызывает CleanupMessages()
```

<a id="sym-1506307"></a>

## FXmppPresenceStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 37 · function

```
void FXmppPresenceStrophe::OnReconnect()
```

AST · строки 37–46

```
41 Перебор — for (const auto& Pair : RosterMembers)
43   Объявляет — const TSharedRef<FXmppUserPresence>& Presence = Pair.Value;
44   Вызывает OnXmppPresenceReceivedDelegate.Broadcast(ConnectionManager.AsShared(), Presence->UserJid, Presence)
```

<a id="sym-1506308"></a>

## FXmppPresenceStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 48 · function

```
bool FXmppPresenceStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 48–126

```
50 Если (IncomingStanza.GetName() != Strophe::SN_PRESENCE)
52   Возвращает false
55 Объявляет — FXmppUserJid FromJid = IncomingStanza.GetFrom();
57 Объявляет — bool bIsMucPresence = FromJid.Domain.Equals(ConnectionManager.GetMucDomain(), ESearchCase::CaseSensitive);
58 Если (bIsMucPresence)
61   Возвращает false
63 Иначе
63   Если (FromJid.Resource.IsEmpty())
66     Возвращает true
70 Объявляет — FXmppMucPresence Presence;
72 Записывает в Presence.UserJid значение MoveTemp(FromJid)
74 Если (IncomingStanza.GetType() == Strophe::ST_UNAVAILABLE)
76   Записывает в Presence.bIsAvailable значение false
78 Иначе
80   Записывает в Presence.bIsAvailable значение true
82   Объявляет — TOptional<const FStropheStanza> StatusTextStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_STATUS);
83   Если (StatusTextStanza.IsSet())
85     Записывает в Presence.StatusStr значение StatusTextStanza->GetText()
88   Записывает в Presence.Status значение EXmppPresenceStatus::Online
90   Объявляет — TOptional<const FStropheStanza> StatusEnumStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_SHOW);
91   Если (StatusEnumStanza.IsSet())
93     Объявляет — FString StatusEnum(StatusEnumStanza->GetText());
94     Если (StatusEnum == TEXT("away"))
96       Записывает в Presence.Status значение EXmppPresenceStatus::Away
98     Иначе
98       Если (StatusEnum == TEXT("chat"))
100         Записывает в Presence.Status значение EXmppPresenceStatus::Chat
102       Иначе
102         Если (StatusEnum == TEXT("dnd"))
104           Записывает в Presence.Status значение EXmppPresenceStatus::DoNotDisturb
106         Иначе
106           Если (StatusEnum == TEXT("xa"))
108             Записывает в Presence.Status значение EXmppPresenceStatus::ExtendedAway
112   Объявляет — TOptional<const FStropheStanza> TimestampStanza = IncomingStanza.GetChildStropheStanza(Strophe::SN_DELAY);
113   Если (TimestampStanza.IsSet())
115     Вызывает FDateTime::ParseIso8601(*TimestampStanza->GetAttribute(Strophe::SA_STAMP), Presence.SentTime)
118   Записывает в Presence.ReceivedTime значение FDateTime::UtcNow()
120   Объявляет — FString UnusedPlatformUserId;
121   Вызывает Presence.UserJid.ParseResource(Presence.AppId, Presence.Platform, UnusedPlatformUserId)
124 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
125 Возвращает IncomingPresenceUpdates.Enqueue(MakeUnique<FXmppUserPresence>(MoveTemp(Presence)))
```

<a id="sym-1506309"></a>

## FXmppPresenceStrophe::UpdatePresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 128 · function

```
bool FXmppPresenceStrophe::UpdatePresence(const FXmppUserPresence & NewPresence)
```

AST · строки 128–186

```
130 Объявляет — FStropheStanza PresenceStanza(ConnectionManager, Strophe::SN_PRESENCE);
132 Если (NewPresence.bIsAvailable)
136   Объявляет — FStropheStanza AvailabilityStanza(ConnectionManager, Strophe::SN_SHOW);
137   Выбор ветви — switch (NewPresence.Status)
139     Ветка EXmppPresenceStatus::Away
140       Вызывает AvailabilityStanza.SetText(TEXT("away"))
141       Вызывает PresenceStanza.AddChild(AvailabilityStanza)
142       Выходит из ближайшего цикла или switch — break;
143     Ветка EXmppPresenceStatus::Chat
144       Вызывает AvailabilityStanza.SetText(TEXT("chat"))
145       Вызывает PresenceStanza.AddChild(AvailabilityStanza)
146       Выходит из ближайшего цикла или switch — break;
147     Ветка EXmppPresenceStatus::DoNotDisturb
148       Вызывает AvailabilityStanza.SetText(TEXT("dnd"))
149       Вызывает PresenceStanza.AddChild(AvailabilityStanza)
150       Выходит из ближайшего цикла или switch — break;
151     Ветка EXmppPresenceStatus::ExtendedAway
152       Вызывает AvailabilityStanza.SetText(TEXT("xa"))
153       Вызывает PresenceStanza.AddChild(AvailabilityStanza)
154       Выходит из ближайшего цикла или switch — break;
159   Если (!NewPresence.StatusStr.IsEmpty())
161     Объявляет — FStropheStanza StatusStanza(ConnectionManager, Strophe::SN_STATUS);
162     Вызывает StatusStanza.SetText(NewPresence.StatusStr)
163     Вызывает PresenceStanza.AddChild(StatusStanza)
168   Объявляет — FStropheStanza DelayStanza(ConnectionManager, Strophe::SN_DELAY);
169   Вызывает DelayStanza.SetNamespace(Strophe::SNS_DELAY)
170   Вызывает DelayStanza.SetAttribute(Strophe::SA_STAMP, FDateTime::UtcNow().ToIso8601())
171   Вызывает PresenceStanza.AddChild(DelayStanza)
174 Иначе
176   Вызывает PresenceStanza.SetType(Strophe::ST_UNAVAILABLE)
179 Объявляет — const bool bSuccess = ConnectionManager.SendStanza(MoveTemp(PresenceStanza));
180 Если (bSuccess)
182   Записывает в CachedPresence значение NewPresence
185 Возвращает bSuccess
```

<a id="sym-1506310"></a>

## FXmppPresenceStrophe::GetPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 188 · function

```
const FXmppUserPresence & FXmppPresenceStrophe::GetPresence() const
```

Границы Ctags · строки 188–191

```
190 Возвращает CachedPresence
```

<a id="sym-1506311"></a>

## FXmppPresenceStrophe::QueryPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 193 · function

```
bool FXmppPresenceStrophe::QueryPresence(const FString & UserId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–197

```
196 Возвращает false
```

<a id="sym-1506312"></a>

## FXmppPresenceStrophe::GetRosterPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 199 · function

```
TArray<TSharedPtr<FXmppUserPresence>> FXmppPresenceStrophe::GetRosterPresence(const FString & UserId)
```

AST · строки 199–211

```
201 Объявляет — TArray<TSharedPtr<FXmppUserPresence>> OutRoster;
202 Перебор — for (const TMap<FString, TSharedRef<FXmppUserPresence>>::ElementType& Pair : RosterMembers)
204   Если (Pair.Value->UserJid.Id == UserId)
206     Вызывает OutRoster.Emplace(Pair.Value)
210 Возвращает OutRoster
```

<a id="sym-1506313"></a>

## FXmppPresenceStrophe::GetRosterMembers

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 213 · function

```
void FXmppPresenceStrophe::GetRosterMembers(TArray<FXmppUserJid> & Members)
```

AST · строки 213–221

```
215 Вызывает check(IsInGameThread())
216 Вызывает Members.Empty(RosterMembers.Num())
217 Перебор — for (const TMap<FString, TSharedRef<FXmppUserPresence>>::ElementType& Pair : RosterMembers)
219   Вызывает Members.Emplace(Pair.Value->UserJid)
```

<a id="sym-1506314"></a>

## FXmppPresenceStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 223 · function

```
bool FXmppPresenceStrophe::Tick(float DeltaTime)
```

AST · строки 223–239

```
225 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppPresenceStrophe_Tick)
227 Цикл с условием — while (!IncomingPresenceUpdates.IsEmpty())
229   Объявляет — TUniquePtr<FXmppUserPresence> PresencePtr;
230   Если (IncomingPresenceUpdates.Dequeue(PresencePtr))
232     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
233     Вызывает check(PresencePtr.IsValid())
234     Вызывает OnPresenceUpdate(MoveTemp(PresencePtr))
238 Возвращает true
```

<a id="sym-1506315"></a>

## FXmppPresenceStrophe::OnPresenceUpdate

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 241 · function

```
void FXmppPresenceStrophe::OnPresenceUpdate(TUniquePtr<FXmppUserPresence> && NewPresencePtr)
```

AST · строки 241–247

```
243 Объявляет — TSharedRef<FXmppUserPresence> Presence = MakeShareable(NewPresencePtr.Release());
245 Вызывает RosterMembers.Emplace(Presence->UserJid.GetFullPath(), Presence)
246 Вызывает OnXmppPresenceReceivedDelegate.Broadcast(ConnectionManager.AsShared(), Presence->UserJid, Presence)
```

<a id="sym-1506316"></a>

## FXmppPresenceStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.cpp, строка 249 · function

```
void FXmppPresenceStrophe::CleanupMessages()
```

AST · строки 249–257

```
251 Цикл с условием — while (!IncomingPresenceUpdates.IsEmpty())
253   Объявляет — TUniquePtr<FXmppUserPresence> PresencePtr;
254   Вызывает IncomingPresenceUpdates.Dequeue(PresencePtr)
255   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
```

<a id="sym-1506317"></a>

## FXmppPresenceStrophe::FXmppPresenceStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 23 · prototype

```
FXmppPresenceStrophe::FXmppPresenceStrophe(FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506304)

Комментарий исходника

```
FXmppPresenceStrophe
```

<a id="sym-1506318"></a>

## FXmppPresenceStrophe::~FXmppPresenceStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 24 · prototype

```
FXmppPresenceStrophe::~FXmppPresenceStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506305)

<a id="sym-1506319"></a>

## FXmppPresenceStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 27 · prototype

```
bool FXmppPresenceStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506308)

Комментарий исходника

```
XMPP Thread
```

<a id="sym-1506320"></a>

## FXmppPresenceStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 30 · prototype

```
void FXmppPresenceStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506306)

Комментарий исходника

```
Game Thread
```

<a id="sym-1506321"></a>

## FXmppPresenceStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 31 · prototype

```
void FXmppPresenceStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506307)

<a id="sym-1506322"></a>

## FXmppPresenceStrophe::UpdatePresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 34 · prototype

```
bool FXmppPresenceStrophe::UpdatePresence(const FXmppUserPresence & NewPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506309)

Комментарий исходника

```
IXmppPresence
```

<a id="sym-1506323"></a>

## FXmppPresenceStrophe::GetPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 35 · prototype

```
const FXmppUserPresence & FXmppPresenceStrophe::GetPresence() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506310)

<a id="sym-1506324"></a>

## FXmppPresenceStrophe::QueryPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 36 · prototype

```
bool FXmppPresenceStrophe::QueryPresence(const FString & UserId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506311)

<a id="sym-1506325"></a>

## FXmppPresenceStrophe::GetRosterPresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 37 · prototype

```
TArray<TSharedPtr<FXmppUserPresence>> FXmppPresenceStrophe::GetRosterPresence(const FString & UserId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506312)

<a id="sym-1506326"></a>

## FXmppPresenceStrophe::GetRosterMembers

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 38 · prototype

```
void FXmppPresenceStrophe::GetRosterMembers(TArray<FXmppUserJid> & Members)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506313)

<a id="sym-1506327"></a>

## FXmppPresenceStrophe::OnReceivePresence

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 39 · function

```
FOnXmppPresenceReceived & FXmppPresenceStrophe::OnReceivePresence()
```

Границы Ctags · строки 39–39

```
39 Возвращает OnXmppPresenceReceivedDelegate
```

<a id="sym-1506328"></a>

## FXmppPresenceStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 42 · prototype

```
bool FXmppPresenceStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506314)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506329"></a>

## FXmppPresenceStrophe::OnPresenceUpdate

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 45 · prototype

```
void FXmppPresenceStrophe::OnPresenceUpdate(TUniquePtr<FXmppUserPresence> && UpdatedPresence)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506315)

<a id="sym-1506330"></a>

## FXmppPresenceStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPresenceStrophe.h, строка 48 · prototype

```
void FXmppPresenceStrophe::CleanupMessages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506316)

Комментарий исходника

```
Remove pending messages and engine KeepAwake calls
```

<a id="sym-1506331"></a>

## FXmppPrivateChatStrophe::FXmppPrivateChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 17 · function

```
FXmppPrivateChatStrophe::FXmppPrivateChatStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 17–21

```
18 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager)
20 Пустое тело функции.
```

<a id="sym-1506332"></a>

## FXmppPrivateChatStrophe::~FXmppPrivateChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 23 · function

```
FXmppPrivateChatStrophe::~FXmppPrivateChatStrophe()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает CleanupMessages()
```

<a id="sym-1506333"></a>

## FXmppPrivateChatStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 28 · function

```
void FXmppPrivateChatStrophe::OnDisconnect()
```

Передаёт управление CleanupMessages без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает CleanupMessages()
```

<a id="sym-1506334"></a>

## FXmppPrivateChatStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 33 · function

```
void FXmppPrivateChatStrophe::OnReconnect()
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-1506335"></a>

## FXmppPrivateChatStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 38 · function

```
bool FXmppPrivateChatStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

AST · строки 38–78

```
40 Если (IncomingStanza.GetName() != Strophe::SN_MESSAGE || // Must be a message IncomingStanza.GetType() != Strophe::ST_CHAT || // Filter Non-Chat messages IncomingStanza.GetFrom().Domain.StartsWith(TEXT("muc"), ESearchCase::CaseSensitive))
44   Возвращает false
47 Объявляет — TOptional<FString> BodyText = IncomingStanza.GetBodyText();
48 Если (!BodyText.IsSet())
51   Возвращает true
54 Объявляет — FXmppChatMessage ChatMessage;
55 Записывает в ChatMessage.ToJid значение IncomingStanza.GetTo()
56 Записывает в ChatMessage.FromJid значение IncomingStanza.GetFrom()
57 Записывает в ChatMessage.Body значение MoveTemp(BodyText.GetValue())
60 Объявляет — TOptional<const FStropheStanza> StanzaDelay = IncomingStanza.GetChildStropheStanza(Strophe::SN_DELAY);
61 Если (StanzaDelay.IsSet())
63   Если (StanzaDelay->HasAttribute(Strophe::SA_STAMP))
65     Объявляет — FString Timestamp = StanzaDelay->GetAttribute(Strophe::SA_STAMP);
66     Вызывает FDateTime::ParseIso8601(*Timestamp, ChatMessage.Timestamp)
70 Если (ChatMessage.Timestamp == 0)
72   Записывает в ChatMessage.Timestamp значение FDateTime::UtcNow()
75 Вызывает FEmbeddedCommunication::KeepAwake(TickRequesterId, false)
76 Вызывает IncomingChatMessages.Enqueue(MakeUnique<FXmppChatMessage>(MoveTemp(ChatMessage)))
77 Возвращает true
```

<a id="sym-1506336"></a>

## FXmppPrivateChatStrophe::SendChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 80 · function

```
bool FXmppPrivateChatStrophe::SendChat(const FXmppUserJid & RecipientId,const FString & Message)
```

AST · строки 80–101

```
82 Если (ConnectionManager.GetLoginStatus() != EXmppLoginStatus::LoggedIn)
84   Возвращает false
87 Если (!RecipientId.IsValid())
89   Вызывает UE_LOGF(LogXmpp, Warning, "Unable to send chat message. Invalid jid: %ls", *RecipientId.ToDebugString())
90   Возвращает false
93 Объявляет — FStropheStanza ChatStanza(ConnectionManager, Strophe::SN_MESSAGE);
95 Вызывает ChatStanza.SetType(Strophe::ST_CHAT)
96 Вызывает ChatStanza.SetTo(RecipientId)
97 Вызывает ChatStanza.AddBodyWithText(Message)
100 Возвращает ConnectionManager.SendStanza(MoveTemp(ChatStanza))
```

<a id="sym-1506337"></a>

## FXmppPrivateChatStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 103 · function

```
bool FXmppPrivateChatStrophe::Tick(float DeltaTime)
```

AST · строки 103–119

```
105 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppPrivateChatStrophe_Tick)
107 Цикл с условием — while (!IncomingChatMessages.IsEmpty())
109   Объявляет — TUniquePtr<FXmppChatMessage> ChatMessage;
110   Если (IncomingChatMessages.Dequeue(ChatMessage))
112     Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
113     Вызывает check(ChatMessage)
114     Вызывает OnChatReceived(MoveTemp(ChatMessage))
118 Возвращает true
```

<a id="sym-1506338"></a>

## FXmppPrivateChatStrophe::OnChatReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 121 · function

```
void FXmppPrivateChatStrophe::OnChatReceived(TUniquePtr<FXmppChatMessage> && Chat)
```

AST · строки 121–140

```
123 Объявляет — TSharedRef<FXmppChatMessage> ChatRef = MakeShareable(Chat.Release());
126 Если (ConnectionManager.GetServer().bPrivateChatFriendsOnly && ConnectionManager.Presence().IsValid())
128   Если (ChatRef->FromJid.Id != TEXT("xmpp-admin"))
130     Объявляет — TArray<FXmppUserJid> RosterMembers;
131     Вызывает ConnectionManager.Presence()->GetRosterMembers(RosterMembers)
132     Если (!RosterMembers.Contains(ChatRef->FromJid))
134       Завершает вызов без значения
139 Вызывает OnChatReceivedDelegate.Broadcast(ConnectionManager.AsShared(), ChatRef->FromJid, ChatRef)
```

<a id="sym-1506339"></a>

## FXmppPrivateChatStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.cpp, строка 142 · function

```
void FXmppPrivateChatStrophe::CleanupMessages()
```

AST · строки 142–150

```
144 Цикл с условием — while (!IncomingChatMessages.IsEmpty())
146   Объявляет — TUniquePtr<FXmppChatMessage> ChatMessage;
147   Вызывает IncomingChatMessages.Dequeue(ChatMessage)
148   Вызывает FEmbeddedCommunication::AllowSleep(TickRequesterId)
```

<a id="sym-1506340"></a>

## FXmppPrivateChatStrophe::FXmppPrivateChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 25 · prototype

```
FXmppPrivateChatStrophe::FXmppPrivateChatStrophe(FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506331)

Комментарий исходника

```
FXmppPrivateChatStrophe
```

<a id="sym-1506341"></a>

## FXmppPrivateChatStrophe::~FXmppPrivateChatStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 26 · prototype

```
FXmppPrivateChatStrophe::~FXmppPrivateChatStrophe()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506332)

<a id="sym-1506342"></a>

## FXmppPrivateChatStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 29 · prototype

```
bool FXmppPrivateChatStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506335)

Комментарий исходника

```
XMPP Thread
```

<a id="sym-1506343"></a>

## FXmppPrivateChatStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 32 · prototype

```
void FXmppPrivateChatStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506333)

Комментарий исходника

```
Game Thread
```

<a id="sym-1506344"></a>

## FXmppPrivateChatStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 33 · prototype

```
void FXmppPrivateChatStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506334)

<a id="sym-1506345"></a>

## FXmppPrivateChatStrophe::SendChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 36 · prototype

```
bool FXmppPrivateChatStrophe::SendChat(const FXmppUserJid & RecipientId,const FString & Message)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506336)

Комментарий исходника

```
IXmppChat
```

<a id="sym-1506346"></a>

## FXmppPrivateChatStrophe::OnReceiveChat

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 37 · function

```
FOnXmppChatReceived & FXmppPrivateChatStrophe::OnReceiveChat()
```

Границы Ctags · строки 37–37

```
37 Возвращает OnChatReceivedDelegate
```

<a id="sym-1506347"></a>

## FXmppPrivateChatStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 40 · prototype

```
bool FXmppPrivateChatStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506337)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506348"></a>

## FXmppPrivateChatStrophe::OnChatReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 43 · prototype

```
void FXmppPrivateChatStrophe::OnChatReceived(TUniquePtr<FXmppChatMessage> && Chat)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506338)

<a id="sym-1506349"></a>

## FXmppPrivateChatStrophe::CleanupMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPrivateChatStrophe.h, строка 46 · prototype

```
void FXmppPrivateChatStrophe::CleanupMessages()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506339)

Комментарий исходника

```
Remove pending messages and engine KeepAwake calls
```

<a id="sym-1506350"></a>

## FXmppPubSubStrophe::FXmppPubSubStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 10 · function

```
FXmppPubSubStrophe::FXmppPubSubStrophe(FXmppConnectionStrophe & InConnectionManager)
```

AST · строки 10–15

```
11 Инициализирует — : FTSTickerObjectBase(0.0f, FTSBackgroundableTicker::GetCoreTicker()) , ConnectionManager(InConnectionManager)
13 Пустое тело функции.
```

<a id="sym-1506351"></a>

## FXmppPubSubStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 17 · function

```
void FXmppPubSubStrophe::OnDisconnect()
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-1506352"></a>

## FXmppPubSubStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 22 · function

```
void FXmppPubSubStrophe::OnReconnect()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-1506353"></a>

## FXmppPubSubStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 27 · function

```
bool FXmppPubSubStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1506354"></a>

## FXmppPubSubStrophe::CreateNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 32 · function

```
bool FXmppPubSubStrophe::CreateNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1506355"></a>

## FXmppPubSubStrophe::ConfigureNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 37 · function

```
bool FXmppPubSubStrophe::ConfigureNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-1506356"></a>

## FXmppPubSubStrophe::DestroyNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 42 · function

```
bool FXmppPubSubStrophe::DestroyNode(const FXmppPubSubId & NodeId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1506357"></a>

## FXmppPubSubStrophe::QueryNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 47 · function

```
bool FXmppPubSubStrophe::QueryNode(const FXmppPubSubId & NodeId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1506358"></a>

## FXmppPubSubStrophe::QuerySubscriptions

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 52 · function

```
bool FXmppPubSubStrophe::QuerySubscriptions()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-1506359"></a>

## FXmppPubSubStrophe::Subscribe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 57 · function

```
bool FXmppPubSubStrophe::Subscribe(const FXmppPubSubId & NodeId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–60

```
59 Возвращает false
```

<a id="sym-1506360"></a>

## FXmppPubSubStrophe::Unsubscribe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 62 · function

```
bool FXmppPubSubStrophe::Unsubscribe(const FXmppPubSubId & NodeId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1506361"></a>

## FXmppPubSubStrophe::PublishMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 67 · function

```
bool FXmppPubSubStrophe::PublishMessage(const FXmppPubSubId & NodeId,const FXmppPubSubMessage & Message)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1506362"></a>

## FXmppPubSubStrophe::GetOwnedNodes

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 72 · function

```
TArray<FXmppPubSubId> FXmppPubSubStrophe::GetOwnedNodes() const
```

AST · строки 72–75

```
74 Возвращает TArray<FXmppPubSubId>()
```

<a id="sym-1506363"></a>

## FXmppPubSubStrophe::GetSubscribedNodes

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 77 · function

```
TArray<FXmppPubSubId> FXmppPubSubStrophe::GetSubscribedNodes() const
```

AST · строки 77–80

```
79 Возвращает TArray<FXmppPubSubId>()
```

<a id="sym-1506364"></a>

## FXmppPubSubStrophe::GetNodeInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 82 · function

```
TSharedPtr<FXmppPubSubNode> FXmppPubSubStrophe::GetNodeInfo(const FXmppPubSubId & NodeId) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 82–85

```
84 Возвращает nullptr
```

<a id="sym-1506365"></a>

## FXmppPubSubStrophe::GetLastMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 87 · function

```
bool FXmppPubSubStrophe::GetLastMessages(const FXmppPubSubId & NodeId,int32 NumMessages,TArray<TSharedRef<FXmppPubSubMessage>> & OutMessages) const
```

AST · строки 87–91

```
89 Вызывает OutMessages.Empty()
90 Возвращает false
```

<a id="sym-1506366"></a>

## FXmppPubSubStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.cpp, строка 93 · function

```
bool FXmppPubSubStrophe::Tick(float DeltaTime)
```

AST · строки 93–97

```
95 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FXmppPubSubStrophe_Tick)
96 Возвращает true
```

<a id="sym-1506367"></a>

## FXmppPubSubStrophe::FXmppPubSubStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 21 · prototype

```
FXmppPubSubStrophe::FXmppPubSubStrophe(class FXmppConnectionStrophe & InConnectionManager)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506350)

Комментарий исходника

```
FXmppPubSubStrophe
```

<a id="sym-1506368"></a>

## FXmppPubSubStrophe::~FXmppPubSubStrophe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 22 · prototype

```
FXmppPubSubStrophe::~FXmppPubSubStrophe()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506369"></a>

## FXmppPubSubStrophe::ReceiveStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 25 · prototype

```
bool FXmppPubSubStrophe::ReceiveStanza(const FStropheStanza & IncomingStanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506353)

Комментарий исходника

```
XMPP Thread
```

<a id="sym-1506370"></a>

## FXmppPubSubStrophe::OnDisconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 28 · prototype

```
void FXmppPubSubStrophe::OnDisconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506351)

Комментарий исходника

```
Game Thread
```

<a id="sym-1506371"></a>

## FXmppPubSubStrophe::OnReconnect

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 29 · prototype

```
void FXmppPubSubStrophe::OnReconnect()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506352)

<a id="sym-1506372"></a>

## FXmppPubSubStrophe::CreateNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 32 · prototype

```
bool FXmppPubSubStrophe::CreateNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506354)

Комментарий исходника

```
IXmppPubSub
```

<a id="sym-1506373"></a>

## FXmppPubSubStrophe::ConfigureNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 33 · prototype

```
bool FXmppPubSubStrophe::ConfigureNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506355)

<a id="sym-1506374"></a>

## FXmppPubSubStrophe::DestroyNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 34 · prototype

```
bool FXmppPubSubStrophe::DestroyNode(const FXmppPubSubId & NodeId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506356)

<a id="sym-1506375"></a>

## FXmppPubSubStrophe::QueryNode

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 35 · prototype

```
bool FXmppPubSubStrophe::QueryNode(const FXmppPubSubId & NodeId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506357)

<a id="sym-1506376"></a>

## FXmppPubSubStrophe::QuerySubscriptions

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 36 · prototype

```
bool FXmppPubSubStrophe::QuerySubscriptions()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506358)

<a id="sym-1506377"></a>

## FXmppPubSubStrophe::Subscribe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 37 · prototype

```
bool FXmppPubSubStrophe::Subscribe(const FXmppPubSubId & NodeId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506359)

<a id="sym-1506378"></a>

## FXmppPubSubStrophe::Unsubscribe

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 38 · prototype

```
bool FXmppPubSubStrophe::Unsubscribe(const FXmppPubSubId & NodeId)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506360)

<a id="sym-1506379"></a>

## FXmppPubSubStrophe::PublishMessage

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 39 · prototype

```
bool FXmppPubSubStrophe::PublishMessage(const FXmppPubSubId & NodeId,const FXmppPubSubMessage & Message)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506361)

<a id="sym-1506380"></a>

## FXmppPubSubStrophe::GetOwnedNodes

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 40 · prototype

```
TArray<FXmppPubSubId> FXmppPubSubStrophe::GetOwnedNodes() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506362)

<a id="sym-1506381"></a>

## FXmppPubSubStrophe::GetSubscribedNodes

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 41 · prototype

```
TArray<FXmppPubSubId> FXmppPubSubStrophe::GetSubscribedNodes() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506363)

<a id="sym-1506382"></a>

## FXmppPubSubStrophe::GetNodeInfo

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 42 · prototype

```
TSharedPtr<FXmppPubSubNode> FXmppPubSubStrophe::GetNodeInfo(const FXmppPubSubId & NodeId) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506364)

<a id="sym-1506383"></a>

## FXmppPubSubStrophe::GetLastMessages

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 43 · prototype

```
bool FXmppPubSubStrophe::GetLastMessages(const FXmppPubSubId & NodeId,int32 NumMessages,TArray<TSharedRef<FXmppPubSubMessage>> & OutMessages) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506365)

<a id="sym-1506384"></a>

## FXmppPubSubStrophe::OnCreateNodeComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 45 · function

```
FOnXmppPubSubCreateNodeComplete & FXmppPubSubStrophe::OnCreateNodeComplete()
```

Границы Ctags · строки 45–45

```
45 Возвращает OnXmppPubSubCreateNodeCompleteDelegate
```

<a id="sym-1506385"></a>

## FXmppPubSubStrophe::OnConfigureNodeComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 46 · function

```
FOnXmppPubSubConfigureNodeComplete & FXmppPubSubStrophe::OnConfigureNodeComplete()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnXmppPubSubConfigureNodeCompleteDelegate
```

<a id="sym-1506386"></a>

## FXmppPubSubStrophe::OnDestroyNodeComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 47 · function

```
FOnXmppPubSubDestroyNodeComplete & FXmppPubSubStrophe::OnDestroyNodeComplete()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnXmppPubSubDestroyNodeCompleteDelegate
```

<a id="sym-1506387"></a>

## FXmppPubSubStrophe::OnQueryNodeComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 48 · function

```
FOnXmppPubSubQueryNodeComplete & FXmppPubSubStrophe::OnQueryNodeComplete()
```

Границы Ctags · строки 48–48

```
48 Возвращает OnXmppPubSubQueryNodeCompleteDelegate
```

<a id="sym-1506388"></a>

## FXmppPubSubStrophe::OnQuerySubscriptionsComplete

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 49 · function

```
FOnXmppPubSubQuerySubscriptionsComplete & FXmppPubSubStrophe::OnQuerySubscriptionsComplete()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnXmppPubSubQuerySubscriptionsCompleteDelegate
```

<a id="sym-1506389"></a>

## FXmppPubSubStrophe::OnSubscribed

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 50 · function

```
FOnXmppPubSubSubscribed & FXmppPubSubStrophe::OnSubscribed()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnXmppPubSubSubscribedDelegate
```

<a id="sym-1506390"></a>

## FXmppPubSubStrophe::OnUnsubscribed

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 51 · function

```
FOnXmppPubSubUnsubscribed & FXmppPubSubStrophe::OnUnsubscribed()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnXmppPubSubUnsubscribedDelegate
```

<a id="sym-1506391"></a>

## FXmppPubSubStrophe::OnMessageReceived

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 52 · function

```
FOnXmppPubSubMessageReceived & FXmppPubSubStrophe::OnMessageReceived()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnXmppPubSubMessageReceivedDelegate
```

<a id="sym-1506392"></a>

## FXmppPubSubStrophe::Tick

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppPubSubStrophe.h, строка 55 · prototype

```
bool FXmppPubSubStrophe::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506366)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506393"></a>

## FXmppStrophe::Init

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 13 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END void FXmppStrophe::Init()
```

Передаёт управление xmpp_initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–17

```
16 Вызывает xmpp_initialize()
```

<a id="sym-1506394"></a>

## FXmppStrophe::Cleanup

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 19 · function

```
void FXmppStrophe::Cleanup()
```

Передаёт управление xmpp_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
22 Вызывает xmpp_shutdown()
```

<a id="sym-1506395"></a>

## FXmppStrophe::CreateConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 25 · function

```
TSharedRef<IXmppConnection> FXmppStrophe::CreateConnection()
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FXmppConnectionStrophe())
```

<a id="sym-1506396"></a>

## FXmppStrophe::JidToString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 30 · function

```
FString FXmppStrophe::JidToString(const FXmppUserJid & UserJid)
```

Возвращает результат UserJid.GetFullPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UserJid.GetFullPath()
```

<a id="sym-1506397"></a>

## FXmppStrophe::JidFromString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 35 · function

```
FXmppUserJid FXmppStrophe::JidFromString(const FString & JidString)
```

Возвращает результат FXmppUserJid::FromFullJid с аргументами JidString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FXmppUserJid::FromFullJid(JidString)
```

<a id="sym-1506398"></a>

## FXmppStrophe::JidFromStropheString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.cpp, строка 40 · function

```
FXmppUserJid FXmppStrophe::JidFromStropheString(const char * StropheJidString)
```

AST · строки 40–43

```
42 Возвращает JidFromString(FString(UTF8_TO_TCHAR(StropheJidString)))
```

<a id="sym-1506399"></a>

## FXmppStrophe::Init

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 19 · prototype

```
void FXmppStrophe::Init()
```

Комментарий исходника

```
FXmppStrophe
```

<a id="sym-1506400"></a>

## FXmppStrophe::Cleanup

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 20 · prototype

```
void FXmppStrophe::Cleanup()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506394)

<a id="sym-1506401"></a>

## FXmppStrophe::CreateConnection

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 21 · prototype

```
TSharedRef<IXmppConnection> FXmppStrophe::CreateConnection()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506395)

<a id="sym-1506402"></a>

## FXmppStrophe::JidToString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 23 · prototype

```
FString FXmppStrophe::JidToString(const FXmppUserJid & UserJid)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506396)

<a id="sym-1506403"></a>

## FXmppStrophe::JidFromString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 25 · prototype

```
FXmppUserJid FXmppStrophe::JidFromString(const FString & JidString)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506397)

<a id="sym-1506404"></a>

## FXmppStrophe::JidFromStropheString

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStrophe.h, строка 26 · prototype

```
FXmppUserJid FXmppStrophe::JidFromStropheString(const char * StropheJidPtr)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506398)

<a id="sym-1506405"></a>

## FXmppStropheThread::FXmppStropheThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 16 · function

```
FXmppStropheThread::FXmppStropheThread(FXmppConnectionStrophe & InConnectionManager,const FXmppUserJid & InUser,const FString & InAuth,const FXmppServer & InServerConfiguration)
```

AST · строки 16–32

```
17 Инициализирует — : ConnectionManager(InConnectionManager) , StropheConnection(ConnectionManager.StropheContext) , ServerConfiguration(InServerConfiguration)
22 Вызывает StropheConnection.SetUserId(InUser)
23 Вызывает StropheConnection.SetPassword(InAuth)
24 Вызывает StropheConnection.SetKeepAlive(ServerConfiguration.PingTimeout, ServerConfiguration.PingInterval)
26 Записывает в bConnectRequest значение true
28 Объявляет — static int32 ThreadInstanceIdx = 0;
29 Объявляет — int32 StackSize = 128 * 1024;
30 Вызывает GConfig->GetInt(TEXT("XMPP"), TEXT("ThreadStackSize"), StackSize, GEngineIni)
31 Вызывает ThreadPtr.Reset(FRunnableThread::Create(this, *FString::Printf(TEXT("XmppConnectionThread_%d"), ThreadInstanceIdx++), StackSize, TPri_Normal))
```

<a id="sym-1506406"></a>

## FXmppStropheThread::~FXmppStropheThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 34 · function

```
FXmppStropheThread::~FXmppStropheThread()
```

AST · строки 34–41

```
36 Если (ThreadPtr.IsValid())
39   Вызывает ThreadPtr->Kill(true)
```

<a id="sym-1506407"></a>

## FXmppStropheThread::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 43 · function

```
bool FXmppStropheThread::SendStanza(FStropheStanza && Stanza)
```

AST · строки 43–46

```
45 Возвращает StanzaSendQueue.Enqueue(MakeUnique<FStropheStanza>(MoveTemp(Stanza)))
```

<a id="sym-1506408"></a>

## FXmppStropheThread::Init

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 48 · function

```
bool FXmppStropheThread::Init()
```

AST · строки 48–52

```
50 Вызывает StropheConnection.RegisterStropheHandler(ConnectionManager)
51 Возвращает true
```

<a id="sym-1506409"></a>

## FXmppStropheThread::Run

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 54 · function

```
uint32 FXmppStropheThread::Run()
```

AST · строки 54–91

```
56 Цикл с условием — while (!bExitRequested)
58   Если (bConnectRequest)
60     Записывает в bConnectRequest значение false
62     Если (StropheConnection.GetConnectionState() == EStropheConnectionState::Disconnected)
64       Вызывает ConnectionManager.QueueNewLoginStatus(EXmppLoginStatus::ProcessingLogin)
65       Если (!StropheConnection.Connect(ServerConfiguration.ServerAddr, ServerConfiguration.ServerPort, ConnectionManager))
67         Вызывает ConnectionManager.QueueNewLoginStatus(EXmppLoginStatus::LoggedOut)
71   Иначе
71     Если (bDisconnectRequest)
73       Записывает в bDisconnectRequest значение false
75       Если (StropheConnection.GetConnectionState() != EStropheConnectionState::Disconnected)
77         Вызывает ConnectionManager.QueueNewLoginStatus(EXmppLoginStatus::ProcessingLogout)
78         Вызывает StropheConnection.Disconnect()
79         Вызывает ConnectionManager.QueueNewLoginStatus(EXmppLoginStatus::LoggedOut)
82       Записывает в bExitRequested значение true
85   Вызывает SendQueuedStanza()
87   Вызывает StropheConnection.XmppThreadTick()
90 Возвращает 0
```

<a id="sym-1506410"></a>

## FXmppStropheThread::Stop

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 93 · function

```
void FXmppStropheThread::Stop()
```

Выполняет присваивание bDisconnectRequest из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в bDisconnectRequest значение true
```

<a id="sym-1506411"></a>

## FXmppStropheThread::Exit

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 98 · function

```
void FXmppStropheThread::Exit()
```

AST · строки 98–105

```
100 Если (StropheConnection.GetConnectionState() == EStropheConnectionState::Connected)
102   Вызывает StropheConnection.Disconnect()
104 Вызывает StropheConnection.RemoveStropheHandler()
```

<a id="sym-1506412"></a>

## FXmppStropheThread::SendQueuedStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.cpp, строка 107 · function

```
void FXmppStropheThread::SendQueuedStanza()
```

AST · строки 107–128

```
110 Цикл с условием — while (!StanzaSendQueue.IsEmpty() && StropheConnection.GetConnectionState() == EStropheConnectionState::Connected)
112   Объявляет — TUniquePtr<FStropheStanza> StanzaPtr;
113   Если (StanzaSendQueue.Dequeue(StanzaPtr))
116     Объявляет — static const FString CorrelationId("corr-id");
117     Если (!StanzaPtr->HasAttribute(CorrelationId))
119       Вызывает StanzaPtr->SetAttribute(CorrelationId, FGuid::NewGuid().ToString())
122     Если (!StropheConnection.SendStanza(*StanzaPtr))
124       Вызывает UE_LOGF(LogXmpp, Warning, "Unable to send stanza %ls", *StanzaPtr->GetAttribute(CorrelationId))
```

<a id="sym-1506413"></a>

## FXmppStropheThread::FXmppStropheThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 24 · prototype

```
FXmppStropheThread::FXmppStropheThread(FXmppConnectionStrophe & InConnectionManager,const FXmppUserJid & InUser,const FString & InAuth,const FXmppServer & InServerConfiguration)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506405)

Комментарий исходника

```
FXmppStropheThread
```

<a id="sym-1506414"></a>

## FXmppStropheThread::~FXmppStropheThread

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 25 · prototype

```
FXmppStropheThread::~FXmppStropheThread()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506406)

<a id="sym-1506415"></a>

## FXmppStropheThread::SendStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 27 · prototype

```
bool FXmppStropheThread::SendStanza(FStropheStanza && Stanza)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506407)

<a id="sym-1506416"></a>

## FXmppStropheThread::Init

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 30 · prototype

```
bool FXmppStropheThread::Init()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506408)

Комментарий исходника

```
FRunnable
```

<a id="sym-1506417"></a>

## FXmppStropheThread::Run

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 31 · prototype

```
uint32 FXmppStropheThread::Run()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506409)

<a id="sym-1506418"></a>

## FXmppStropheThread::Stop

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 32 · prototype

```
void FXmppStropheThread::Stop()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506410)

<a id="sym-1506419"></a>

## FXmppStropheThread::Exit

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 33 · prototype

```
void FXmppStropheThread::Exit()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506411)

<a id="sym-1506420"></a>

## FXmppStropheThread::SendQueuedStanza

Source/Runtime/Online/XMPP/Private/XmppStrophe/XmppStropheThread.h, строка 36 · prototype

```
void FXmppStropheThread::SendQueuedStanza()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506412)

<a id="sym-1506421"></a>

## FXmppTest::FXmppTest

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 8 · function

```
FXmppTest::FXmppTest()
```

AST · строки 8–12

```
9 Инициализирует — : bRunBasicPresenceTest(true) , bRunPubSubTest(false) , bRunChatTest(false)
12 Пустое тело функции.
```

<a id="sym-1506422"></a>

## FXmppTest::Test

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 14 · function

```
void FXmppTest::Test(const FString & UserId,const FString & Password,const FXmppServer & XmppServer)
```

AST · строки 14–21

```
16 Записывает в XmppConnection значение FXmppModule::Get().CreateConnection(UserId)
17 Вызывает XmppConnection->SetServer(XmppServer)
19 Записывает в OnLoginCompleteHandle значение XmppConnection->OnLoginComplete().AddRaw(this, &FXmppTest::OnLoginComplete)
20 Вызывает XmppConnection->Login(UserId, Password)
```

<a id="sym-1506423"></a>

## FXmppTest::StartNextTest

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 23 · function

```
void FXmppTest::StartNextTest()
```

AST · строки 23–51

```
25 Если (bRunBasicPresenceTest)
27   Объявляет — FXmppUserPresence Presence;
28   Записывает в Presence.bIsAvailable значение true
29   Записывает в Presence.Status значение EXmppPresenceStatus::DoNotDisturb
30   Записывает в Presence.StatusStr значение (TEXT("Test rich presence status"))
32   Вызывает XmppConnection->Presence()->UpdatePresence(Presence)
34   Записывает в bRunBasicPresenceTest значение false
35   Вызывает StartNextTest()
37 Иначе
37   Если (bRunPubSubTest)
40     Записывает в bRunPubSubTest значение false
42   Иначе
42     Если (bRunChatTest)
45       Записывает в bRunChatTest значение false
47     Иначе
49       Вызывает FinishTest()
```

<a id="sym-1506424"></a>

## FXmppTest::FinishTest

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 53 · function

```
void FXmppTest::FinishTest()
```

AST · строки 53–75

```
55 Объявляет — bool bDone = false;
56 Если (XmppConnection.IsValid())
58   Если (XmppConnection->GetLoginStatus() == EXmppLoginStatus::LoggedIn)
60     Записывает в OnLogoutCompleteHandle значение XmppConnection->OnLogoutComplete().AddRaw(this, &FXmppTest::OnLogoutComplete)
61     Вызывает XmppConnection->Logout()
63   Иначе
65     Вызывает XmppConnection->OnLoginComplete ().Remove(OnLoginCompleteHandle)
66     Вызывает XmppConnection->OnLogoutComplete().Remove(OnLogoutCompleteHandle)
67     Вызывает FXmppModule::Get().RemoveConnection(XmppConnection.ToSharedRef())
68     Записывает в bDone значение true
71 Если (bDone)
73   Операция — delete this
```

<a id="sym-1506425"></a>

## FXmppTest::OnLoginComplete

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 77 · function

```
void FXmppTest::OnLoginComplete(const FXmppUserJid & UserJid,bool bWasSuccess,const FString & Error)
```

AST · строки 77–90

```
79 Вызывает UE_LOGF(LogXmpp, Log, "FXmppTest::OnLoginComplete UserJid=%ls Success=%ls Error=%ls", *UserJid.GetFullPath(), bWasSuccess ? TEXT("true") : TEXT("false"), *Error)
82 Если (bWasSuccess)
84   Вызывает StartNextTest()
86 Иначе
88   Вызывает FinishTest()
```

<a id="sym-1506426"></a>

## FXmppTest::OnLogoutComplete

Source/Runtime/Online/XMPP/Private/XmppTests.cpp, строка 92 · function

```
void FXmppTest::OnLogoutComplete(const FXmppUserJid & UserJid,bool bWasSuccess,const FString & Error)
```

AST · строки 92–98

```
94 Вызывает UE_LOGF(LogXmpp, Log, "FXmppTest::OnLogoutComplete UserJid=%ls Success=%ls Error=%ls", *UserJid.GetFullPath(), bWasSuccess ? TEXT("true") : TEXT("false"), *Error)
97 Вызывает FinishTest()
```

<a id="sym-1506427"></a>

## FXmppTest::FXmppTest

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 23 · prototype

```
FXmppTest::FXmppTest()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506421)

Комментарий исходника

```
Constructor
```

<a id="sym-1506428"></a>

## FXmppTest::~FXmppTest

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 28 · prototype

```
FXmppTest::~FXmppTest()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506429"></a>

## FXmppTest::Test

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 33 · prototype

```
void FXmppTest::Test(const FString & UserId,const FString & Password,const FXmppServer & XmppServer)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506422)

Комментарий исходника

```
Kicks off all of the testing process
```

<a id="sym-1506430"></a>

## FXmppTest::StartNextTest

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 40 · prototype

```
void FXmppTest::StartNextTest()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506423)

Комментарий исходника

```
Step through the various tests that should be run and initiate the next one
```

<a id="sym-1506431"></a>

## FXmppTest::FinishTest

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 45 · prototype

```
void FXmppTest::FinishTest()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506424)

Комментарий исходника

```
Finish/cleanup the tests
```

<a id="sym-1506432"></a>

## FXmppTest::OnLoginComplete

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 55 · prototype

```
void FXmppTest::OnLoginComplete(const FXmppUserJid & UserJid,bool bWasSuccess,const FString & Error)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506425)

Комментарий исходника

```
completion delegates
```

<a id="sym-1506433"></a>

## FXmppTest::OnLogoutComplete

Source/Runtime/Online/XMPP/Private/XmppTests.h, строка 56 · prototype

```
void FXmppTest::OnLogoutComplete(const FXmppUserJid & UserJid,bool bWasSuccess,const FString & Error)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506426)

<a id="sym-1506434"></a>

## FXmppChatMessage::FXmppChatMessage

Source/Runtime/Online/XMPP/Public/XmppChat.h, строка 15 · function

```
FXmppChatMessage::FXmppChatMessage()
```

AST · строки 15–17

```
16 Инициализирует — : Timestamp(0)
17 Пустое тело функции.
```

<a id="sym-1506435"></a>

## IXmppChat::~IXmppChat

Source/Runtime/Online/XMPP/Public/XmppChat.h, строка 37 · prototype

```
IXmppChat::~IXmppChat()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506436"></a>

## IXmppChat::SendChat

Source/Runtime/Online/XMPP/Public/XmppChat.h, строка 47 · prototype

```
bool IXmppChat::SendChat(const FXmppUserJid & RecipientId,const FString & Message)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506437"></a>

## IXmppChat::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppChat.h, строка 56 · prototype

```
IXmppChat::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppChatReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppChatMessage> &)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppChatReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppChatMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506438"></a>

## IXmppChat::OnReceiveChat

Source/Runtime/Online/XMPP/Public/XmppChat.h, строка 58 · prototype

```
FOnXmppChatReceived & IXmppChat::OnReceiveChat()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506439"></a>

## EXmppLoginStatus::ToString

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 29 · function

```
const TCHAR * EXmppLoginStatus::ToString(EXmppLoginStatus::Type EnumVal)
```

AST · строки 29–45

```
31 Выбор ветви — switch (EnumVal)
33   Ветка NotStarted
34     Возвращает TEXT("NotStarted")
35   Ветка ProcessingLogin
36     Возвращает TEXT("ProcessingLogin")
37   Ветка ProcessingLogout
38     Возвращает TEXT("ProcessingLogout")
39   Ветка LoggedIn
40     Возвращает TEXT("LoggedIn")
41   Ветка LoggedOut
42     Возвращает TEXT("LoggedOut")
43 Операция — ;
44 Возвращает TEXT("Unknown")
```

<a id="sym-1506440"></a>

## FXmppServer::FXmppServer

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 54 · function

```
FXmppServer::FXmppServer()
```

AST · строки 54–63

```
55 Инициализирует — : ServerPort(5222) , bUseSSL(true) , bUsePlainTextAuth(false) , PingInterval(60.0f) , PingTimeout(30.0f) , MaxPingRetries(1) , bPrivateChatFriendsOnly(false) , bResetPingTimeoutOnReceiveStanza(true)
63 Пустое тело функции.
```

<a id="sym-1506441"></a>

## FXmppUserJid::FXmppUserJid

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 102 · function

```
FXmppUserJid::FXmppUserJid(FString InId=FString (),FString InDomain=FString (),FString InResource=FString ())
```

AST · строки 102–111

```
107 Инициализирует — : Id(MoveTemp(InId)) , Domain(MoveTemp(InDomain)) , Resource(MoveTemp(InResource))
110 Пустое тело функции.
```

<a id="sym-1506442"></a>

## FXmppUserJid::FromFullJid

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 120 · prototype

```
FXmppUserJid FXmppUserJid::FromFullJid(const FString & JidString)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505845)

Комментарий исходника

```
Create an FXmppUserJid from a formatted JID
e.g., user@domain/resource

@param JidString the formatted JID
@return FXmppUserJid populated from the formatted JID
```

<a id="sym-1506443"></a>

## FXmppUserJid::ParseResource

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 139 · prototype

```
bool FXmppUserJid::ParseResource(const FString & InResource,FString & OutAppId,FString & OutPlatform,FString & OutPlatformUserId)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505846)

Комментарий исходника

```
Get the components that comprise the resource

@param InResource The resource to parse
@param OutAppId The app id the user is using
@param OutPlatform The platform the user is using
@param OutPlatformUserId The platform user id (optional)

@return Whether the Resource was successfully parsed or not
```

<a id="sym-1506444"></a>

## FXmppUserJid::CreateResource

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 141 · prototype

```
FString FXmppUserJid::CreateResource(const FString & AppId,const FString & Platform,const FString & PlatformUserId)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505847)

<a id="sym-1506445"></a>

## FXmppUserJid::ParseResource

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 152 · function

```
bool FXmppUserJid::ParseResource(FString & OutAppId,FString & OutPlatform,FString & OutPlatformUserId) const
```

Возвращает результат ParseResource с аргументами Resource, OutAppId, OutPlatform, OutPlatformUserId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает ParseResource(Resource, OutAppId, OutPlatform, OutPlatformUserId)
```

<a id="sym-1506446"></a>

## FXmppUserJid::ParseMucUserResource

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 161 · prototype

```
FString FXmppUserJid::ParseMucUserResource(const FString & InResource)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505848)

Комментарий исходника

```
Separate the MUC half of the resource (nickname:userid) from the UserJid resource portion (Vx:AppId:Platform:etc)
This is highly dependent on FChatRoomMemberMcp::BuildMemberJidResourceString
```

<a id="sym-1506447"></a>

## FXmppUserJid::operator ==

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 163 · function

```
bool FXmppUserJid::operator ==(const FXmppUserJid & Other) const
```

AST · строки 163–169

```
165 Возвращает Other.Id == Id && Other.Domain == Domain && Other.Resource == Resource
```

<a id="sym-1506448"></a>

## FXmppUserJid::operator !=

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 171 · function

```
bool FXmppUserJid::operator !=(const FXmppUserJid & Other) const
```

AST · строки 171–174

```
173 Возвращает !operator==(Other)
```

<a id="sym-1506449"></a>

## FXmppUserJid::GetFullPath

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 177 · function

```
FString FXmppUserJid::GetFullPath() const
```

AST · строки 177–191

```
179 Объявляет — FString Result(Id);
180 Если (!Domain.IsEmpty())
182   Обновляет Result операцией += с TEXT("@") + Domain
184   Если (!Resource.IsEmpty())
186     Обновляет Result операцией += с TEXT("/") + Resource
190 Возвращает Result
```

<a id="sym-1506450"></a>

## FXmppUserJid::GetBareId

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 194 · function

```
FString FXmppUserJid::GetBareId() const
```

AST · строки 194–197

```
196 Возвращает FString::Printf(TEXT("%s@%s"), *Id, *Domain)
```

<a id="sym-1506451"></a>

## FXmppUserJid::IsValid

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 200 · function

```
bool FXmppUserJid::IsValid() const
```

AST · строки 200–203

```
202 Возвращает !Id.IsEmpty() && !Domain.IsEmpty()
```

<a id="sym-1506452"></a>

## FXmppUserJid::ToDebugString

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 205 · prototype

```
FString FXmppUserJid::ToDebugString() const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505849)

<a id="sym-1506453"></a>

## IXmppConnection::~IXmppConnection

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 223 · prototype

```
IXmppConnection::~IXmppConnection()
```

Явное объявление · строки 223–223

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506454"></a>

## IXmppConnection::SetServer

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 230 · prototype

```
void IXmppConnection::SetServer(const FXmppServer & Server)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506455"></a>

## IXmppConnection::GetServer

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 237 · prototype

```
const FXmppServer & IXmppConnection::GetServer() const
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506456"></a>

## IXmppConnection::Login

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 246 · prototype

```
void IXmppConnection::Login(const FString & UserId,const FString & Auth)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506457"></a>

## IXmppConnection::Logout

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 253 · prototype

```
void IXmppConnection::Logout()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506458"></a>

## IXmppConnection::GetLoginStatus

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 260 · prototype

```
EXmppLoginStatus::Type IXmppConnection::GetLoginStatus() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506459"></a>

## IXmppConnection::GetUserJid

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 268 · prototype

```
const FXmppUserJid & IXmppConnection::GetUserJid() const
```

Явное объявление · строки 268–268

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506460"></a>

## IXmppConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 277 · prototype

```
IXmppConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppLoginComplete,const FXmppUserJid &,bool,const FString &)
```

Явное объявление · строки 277–277

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppLoginComplete,const FXmppUserJid &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506461"></a>

## IXmppConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 286 · prototype

```
IXmppConnection::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppLogoutComplete,const FXmppUserJid &,bool,const FString &)
```

Явное объявление · строки 286–286

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppLogoutComplete,const FXmppUserJid &,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506462"></a>

## IXmppConnection::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 294 · prototype

```
IXmppConnection::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnXmppLoginChanged,const FXmppUserJid &,EXmppLoginStatus::Type)
```

Явное объявление · строки 294–294

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppLoginChanged,const FXmppUserJid &,EXmppLoginStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1506463"></a>

## IXmppConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 303 · prototype

```
IXmppConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnXmppStanzaReceived,const IXmppStanza &)
```

Явное объявление · строки 303–303

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppStanzaReceived,const IXmppStanza &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1506464"></a>

## IXmppConnection::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 310 · prototype

```
IXmppConnection::DECLARE_MULTICAST_DELEGATE_OneParam(FOnXmppStanzaSent,const IXmppStanza &)
```

Явное объявление · строки 310–310

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppStanzaSent,const IXmppStanza &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1506465"></a>

## IXmppConnection::OnLoginComplete

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 313 · prototype

```
FOnXmppLoginComplete & IXmppConnection::OnLoginComplete()
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506466"></a>

## IXmppConnection::OnLoginChanged

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 315 · prototype

```
FOnXmppLoginChanged & IXmppConnection::OnLoginChanged()
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506467"></a>

## IXmppConnection::OnLogoutComplete

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 317 · prototype

```
FOnXmppLogoutComplete & IXmppConnection::OnLogoutComplete()
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506468"></a>

## IXmppConnection::OnStanzaSent

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 319 · prototype

```
FOnXmppStanzaSent & IXmppConnection::OnStanzaSent()
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506469"></a>

## IXmppConnection::OnStanzaReceived

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 321 · prototype

```
FOnXmppStanzaReceived & IXmppConnection::OnStanzaReceived()
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506470"></a>

## IXmppConnection::Presence

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 324 · prototype

```
IXmppPresencePtr IXmppConnection::Presence()
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506471"></a>

## IXmppConnection::PubSub

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 326 · prototype

```
IXmppPubSubPtr IXmppConnection::PubSub()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506472"></a>

## IXmppConnection::Messages

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 328 · prototype

```
IXmppMessagesPtr IXmppConnection::Messages()
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506473"></a>

## IXmppConnection::MultiUserChat

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 330 · prototype

```
IXmppMultiUserChatPtr IXmppConnection::MultiUserChat()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506474"></a>

## IXmppConnection::PrivateChat

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 332 · prototype

```
IXmppChatPtr IXmppConnection::PrivateChat()
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506475"></a>

## IXmppConnection::DumpState

Source/Runtime/Online/XMPP/Public/XmppConnection.h, строка 335 · prototype

```
void IXmppConnection::DumpState() const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506476"></a>

## FXmppMessage::FXmppMessage

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 15 · function

```
FXmppMessage::FXmppMessage()
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-1506477"></a>

## IXmppMessages::~IXmppMessages

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 38 · prototype

```
IXmppMessages::~IXmppMessages()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506478"></a>

## IXmppMessages::SendMessage

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 49 · prototype

```
bool IXmppMessages::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const FString & Payload,bool bPayloadIsSerializedJson=false)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506479"></a>

## IXmppMessages::SendMessage

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 50 · prototype

```
bool IXmppMessages::SendMessage(const FXmppUserJid & RecipientId,const FString & Type,const TSharedRef<class FJsonObject> & Payload)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506480"></a>

## IXmppMessages::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 59 · prototype

```
IXmppMessages::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppMessageReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppMessage> &)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppMessageReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506481"></a>

## IXmppMessages::OnReceiveMessage

Source/Runtime/Online/XMPP/Public/XmppMessages.h, строка 61 · prototype

```
FOnXmppMessageReceived & IXmppMessages::OnReceiveMessage()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506482"></a>

## FXmppModule::Exec_Runtime

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 45 · prototype

```
bool FXmppModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505857)

Комментарий исходника

```
Handle exec commands starting with "XMPP"

@param InWorld	the world context
@param Cmd		the exec command being executed
@param Ar		the archive to log results to

@return true if the handler consumed the input, false to continue searching handlers
```

<a id="sym-1506483"></a>

## FXmppModule::HandleXmppCommand

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 52 · prototype

```
bool FXmppModule::HandleXmppCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505856)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1506484"></a>

## FXmppModule::Get

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 62 · prototype

```
FXmppModule & FXmppModule::Get()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505858)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-1506485"></a>

## FXmppModule::IsAvailable

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 69 · prototype

```
bool FXmppModule::IsAvailable()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505859)

Комментарий исходника

```
Checks to see if this module is loaded and ready.

@return True if the module is loaded and ready to use
```

<a id="sym-1506486"></a>

## FXmppModule::CreateConnection

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 76 · prototype

```
TSharedRef<class IXmppConnection> FXmppModule::CreateConnection(const FString & UserId)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505860)

Комментарий исходника

```
Creates a new Xmpp connection for the current platform and associated it with the user

@return new Xmpp connection instance
```

<a id="sym-1506487"></a>

## FXmppModule::GetConnection

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 83 · prototype

```
TSharedPtr<class IXmppConnection> FXmppModule::GetConnection(const FString & UserId) const
```

[Разбор связанной реализации](symbols-1506.md#sym-1505861)

Комментарий исходника

```
Return an existing Xmpp connection associated with a user

@return new Xmpp connection instance
```

<a id="sym-1506488"></a>

## FXmppModule::RemoveConnection

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 90 · prototype

```
void FXmppModule::RemoveConnection(const FString & UserId)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505862)

Комментарий исходника

```
Remove an existing Xmpp connection associated with a user

@param UserId user to find connection for
```

<a id="sym-1506489"></a>

## FXmppModule::ProcessPendingRemovals

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 95 · prototype

```
void FXmppModule::ProcessPendingRemovals()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505864)

Комментарий исходника

```
Clean up any pending connection removals
```

<a id="sym-1506490"></a>

## FXmppModule::RemoveConnection

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 102 · prototype

```
void FXmppModule::RemoveConnection(const TSharedRef<class IXmppConnection> & Connection)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505865)

Комментарий исходника

```
Remove an existing Xmpp connection

@param Connection reference to find/remove
```

<a id="sym-1506491"></a>

## FXmppModule::IsXmppEnabled

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 107 · function

```
bool FXmppModule::IsXmppEnabled() const
```

AST · строки 107–110

```
109 Возвращает bEnabled
```

<a id="sym-1506492"></a>

## FXmppModule::Tick

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 113 · prototype

```
bool FXmppModule::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505863)

Комментарий исходника

```
FTSTickerObjectBase
```

<a id="sym-1506493"></a>

## FXmppModule::DECLARE_EVENT_TwoParams

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 121 · prototype

```
FXmppModule::DECLARE_EVENT_TwoParams(FXmppModule,FOnXmppConnectionAcquired,const TSharedRef<IXmppConnection> &,const FString &)
```

Явное объявление · строки 121–121

```
Объявляет событие. Аргументы объявления — (FXmppModule,FOnXmppConnectionAcquired,const TSharedRef<IXmppConnection> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1506494"></a>

## FXmppModule::DECLARE_EVENT_TwoParams

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 130 · prototype

```
FXmppModule::DECLARE_EVENT_TwoParams(FXmppModule,FOnXmppConnectionRelinquished,const TSharedRef<IXmppConnection> &,const FString &)
```

Явное объявление · строки 130–130

```
Объявляет событие. Аргументы объявления — (FXmppModule,FOnXmppConnectionRelinquished,const TSharedRef<IXmppConnection> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1506495"></a>

## FXmppModule::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 139 · prototype

```
FXmppModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnXmppConnectionCreated,const TSharedRef<IXmppConnection> &)
```

Явное объявление · строки 139–139

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppConnectionCreated,const TSharedRef<IXmppConnection> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1506496"></a>

## FXmppModule::OnXmppRoomCreated

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 147 · prototype

```
void FXmppModule::OnXmppRoomCreated(const TSharedRef<IXmppConnection> & Connection,bool bSuccess,const FXmppRoomId & RoomId,const FString & Error)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505867)

<a id="sym-1506497"></a>

## FXmppModule::OnXmppRoomConfigured

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 148 · prototype

```
void FXmppModule::OnXmppRoomConfigured(const TSharedRef<IXmppConnection> & Connection,bool bSuccess,const FXmppRoomId & RoomId,const FString & Error)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505868)

<a id="sym-1506498"></a>

## FXmppModule::StartupModule

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 154 · prototype

```
void FXmppModule::StartupModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505854)

Комментарий исходника

```
Called when Xmpp module is loaded
Initialize platform specific parts of Xmpp handling
```

<a id="sym-1506499"></a>

## FXmppModule::ShutdownModule

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 160 · prototype

```
void FXmppModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1506.md#sym-1505855)

Комментарий исходника

```
Called when Xmpp module is unloaded
Shutdown platform specific parts of Xmpp handling
```

<a id="sym-1506500"></a>

## FXmppModule::CleanupConnection

Source/Runtime/Online/XMPP/Public/XmppModule.h, строка 165 · prototype

```
void FXmppModule::CleanupConnection(const TSharedRef<class IXmppConnection> & Connection)
```

[Разбор связанной реализации](symbols-1506.md#sym-1505866)

Комментарий исходника

```
Connection cleanup before removal
```

<a id="sym-1506501"></a>

## EXmppChatMemberAffiliation::ToString

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 37 · function

```
const TCHAR * EXmppChatMemberAffiliation::ToString(Type Affiliation)
```

AST · строки 37–53

```
39 Выбор ветви — switch (Affiliation)
41   Ветка Owner
42     Возвращает TEXT("Owner")
43   Ветка Admin
44     Возвращает TEXT("Admin")
45   Ветка Member
46     Возвращает TEXT("Member")
47   Ветка Outcast
48     Возвращает TEXT("Outcast")
49   Ветка None
50   Ветка default
51     Возвращает TEXT("None")
```

<a id="sym-1506502"></a>

## EXmppChatMemberAffiliation::ToType

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 55 · function

```
Type EXmppChatMemberAffiliation::ToType(const FString & Affiliation)
```

AST · строки 55–77

```
57 Если (Affiliation == TEXT("Owner"))
59   Возвращает Owner
61 Иначе
61   Если (Affiliation == TEXT("Admin"))
63     Возвращает Admin
65   Иначе
65     Если (Affiliation == TEXT("Member"))
67       Возвращает Member
69     Иначе
69       Если (Affiliation == TEXT("Outcast"))
71         Возвращает Outcast
73       Иначе
75         Возвращает None
```

<a id="sym-1506503"></a>

## EXmppChatMemberRole::ToString

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 98 · function

```
const TCHAR * EXmppChatMemberRole::ToString(Type Role)
```

AST · строки 98–112

```
100 Выбор ветви — switch (Role)
102   Ветка Moderator
103     Возвращает TEXT("Moderator")
104   Ветка Participant
105     Возвращает TEXT("Participant")
106   Ветка Visitor
107     Возвращает TEXT("Visitor")
108   Ветка None
109   Ветка default
110     Возвращает TEXT("None")
```

<a id="sym-1506504"></a>

## EXmppChatMemberRole::ToType

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 114 · function

```
Type EXmppChatMemberRole::ToType(const FString & Role)
```

AST · строки 114–132

```
116 Если (Role == TEXT("Moderator"))
118   Возвращает Moderator
120 Иначе
120   Если (Role == TEXT("Participant"))
122     Возвращает Participant
124   Иначе
124     Если (Role == TEXT("Visitor"))
126       Возвращает Visitor
128     Иначе
130       Возвращает None
```

<a id="sym-1506505"></a>

## FXmppChatMember::FXmppChatMember

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 141 · function

```
FXmppChatMember::FXmppChatMember()
```

AST · строки 141–144

```
142 Инициализирует — : Affiliation(EXmppChatMemberAffiliation::None) , Role(EXmppChatMemberRole::None)
144 Пустое тело функции.
```

<a id="sym-1506506"></a>

## FXmppChatMember::FXmppChatMember

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 146 · function

```
FXmppChatMember::FXmppChatMember(const FXmppMucPresence & MemberPresence)
```

AST · строки 146–154

```
147 Инициализирует — : Nickname(MemberPresence.GetNickName()) , RoomMemberJid(MemberPresence.UserJid) , UserJid(MemberPresence.MemberJid) , UserPresence(MemberPresence) , Affiliation(EXmppChatMemberAffiliation::ToType(MemberPresence.Affiliation)) , Role(EXmppChatMemberRole::ToType(MemberPresence.Role))
153 Пустое тело функции.
```

<a id="sym-1506507"></a>

## FXmppChatMember::ToDebugString

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 179 · function

```
FString FXmppChatMember::ToDebugString() const
```

AST · строки 179–182

```
181 Возвращает FString::Printf(TEXT("Nick=[%s] RoomMemberJid=[%s] UserJid=[%s] Affiliation=%d Role=%d"), *Nickname, *RoomMemberJid.ToDebugString(), *UserJid.ToDebugString(), static_cast<int32>(Affiliation), static_cast<int32>(Role))
```

<a id="sym-1506508"></a>

## FXmppRoomInfo::FXmppRoomInfo

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 194 · function

```
FXmppRoomInfo::FXmppRoomInfo()
```

AST · строки 194–196

```
195 Инициализирует — : bIsPrivate(false)
196 Пустое тело функции.
```

<a id="sym-1506509"></a>

## FXmppRoomInfo::ToDebugString

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 203 · function

```
FString FXmppRoomInfo::ToDebugString() const
```

AST · строки 203–206

```
205 Возвращает FString::Printf(TEXT("%s Owner: %s Subj: %s Priv: %d"), *Id, *OwnerId, *Subject, bIsPrivate)
```

<a id="sym-1506510"></a>

## FXmppRoomConfig::FXmppRoomConfig

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 215 · function

```
FXmppRoomConfig::FXmppRoomConfig()
```

AST · строки 215–227

```
216 Инициализирует — : RoomName(TEXT("")) , RoomDesc(TEXT("")) , bIsPrivate(true) , Password(TEXT("")) , bIsPersistent(false) , bAllowPublicSearch(false) , bIsModerated(false) , bIsMembersOnly(false) , bAllowChangeSubject(false) , MaxMsgHistory(0) , RoomAnonymity(ERoomAnonymity::Semianonymous)
227 Пустое тело функции.
```

<a id="sym-1506511"></a>

## FXmppRoomConfig::ConvertRoomAnonymityToString

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 236 · function

```
const FString FXmppRoomConfig::ConvertRoomAnonymityToString(ERoomAnonymity InRoomAnonymity)
```

AST · строки 236–254

```
238 Если (InRoomAnonymity == ERoomAnonymity::Nonanonymous)
240   Возвращает TEXT("nonanonymous")
242 Иначе
242   Если (InRoomAnonymity == ERoomAnonymity::Semianonymous)
244     Возвращает TEXT("semianonymous")
246   Иначе
246     Если (InRoomAnonymity == ERoomAnonymity::Fullanonymous)
248       Возвращает TEXT("fullanonymous")
250     Иначе
252       Возвращает TEXT("INVALID ROOMANONYMITY ENUM")
```

<a id="sym-1506512"></a>

## IXmppMultiUserChat::~IXmppMultiUserChat

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 297 · prototype

```
IXmppMultiUserChat::~IXmppMultiUserChat()
```

Явное объявление · строки 297–297

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506513"></a>

## IXmppMultiUserChat::CreateRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 299 · prototype

```
bool IXmppMultiUserChat::CreateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FXmppRoomConfig & RoomConfig=FXmppRoomConfig ())
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506514"></a>

## IXmppMultiUserChat::ConfigureRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 300 · prototype

```
bool IXmppMultiUserChat::ConfigureRoom(const FXmppRoomId & RoomId,const FXmppRoomConfig & RoomConfig)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506515"></a>

## IXmppMultiUserChat::JoinPublicRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 301 · prototype

```
bool IXmppMultiUserChat::JoinPublicRoom(const FXmppRoomId & RoomId,const FString & Nickname)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506516"></a>

## IXmppMultiUserChat::JoinPrivateRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 302 · prototype

```
bool IXmppMultiUserChat::JoinPrivateRoom(const FXmppRoomId & RoomId,const FString & Nickname,const FString & Password)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506517"></a>

## IXmppMultiUserChat::RegisterMember

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 303 · prototype

```
bool IXmppMultiUserChat::RegisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506518"></a>

## IXmppMultiUserChat::UnregisterMember

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 304 · prototype

```
bool IXmppMultiUserChat::UnregisterMember(const FXmppRoomId & RoomId,const FString & Nickname)
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506519"></a>

## IXmppMultiUserChat::ExitRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 305 · prototype

```
bool IXmppMultiUserChat::ExitRoom(const FXmppRoomId & RoomId)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506520"></a>

## IXmppMultiUserChat::SendChat

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 306 · prototype

```
bool IXmppMultiUserChat::SendChat(const FXmppRoomId & RoomId,const FString & MsgBody,const FString & ChatInfo)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506521"></a>

## IXmppMultiUserChat::GetJoinedRooms

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 307 · prototype

```
void IXmppMultiUserChat::GetJoinedRooms(TArray<FXmppRoomId> & OutRooms)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506522"></a>

## IXmppMultiUserChat::RefreshRoomInfo

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 308 · prototype

```
bool IXmppMultiUserChat::RefreshRoomInfo(const FXmppRoomId & RoomId)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506523"></a>

## IXmppMultiUserChat::GetRoomInfo

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 309 · prototype

```
bool IXmppMultiUserChat::GetRoomInfo(const FXmppRoomId & RoomId,FXmppRoomInfo & OutRoomInfo)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506524"></a>

## IXmppMultiUserChat::GetMembers

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 310 · prototype

```
bool IXmppMultiUserChat::GetMembers(const FXmppRoomId & RoomId,TArray<FXmppChatMemberRef> & OutMembers)
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506525"></a>

## IXmppMultiUserChat::GetMember

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 311 · prototype

```
FXmppChatMemberPtr IXmppMultiUserChat::GetMember(const FXmppRoomId & RoomId,const FXmppUserJid & MemberJid)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506526"></a>

## IXmppMultiUserChat::GetLastMessages

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 312 · prototype

```
bool IXmppMultiUserChat::GetLastMessages(const FXmppRoomId & RoomId,int32 NumMessages,TArray<TSharedRef<FXmppChatMessage>> & OutMessages)
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506527"></a>

## IXmppMultiUserChat::HandleMucPresence

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 313 · prototype

```
void IXmppMultiUserChat::HandleMucPresence(const FXmppMucPresence & MemberPresence)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506528"></a>

## IXmppMultiUserChat::DumpMultiUserChatState

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 314 · prototype

```
void IXmppMultiUserChat::DumpMultiUserChatState() const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506529"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 316 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomCreateComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 316–316

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomCreateComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506530"></a>

## IXmppMultiUserChat::OnRoomCreated

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 318 · prototype

```
FOnXmppRoomCreateComplete & IXmppMultiUserChat::OnRoomCreated()
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506531"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 320 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomConfigureComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 320–320

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomConfigureComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506532"></a>

## IXmppMultiUserChat::OnRoomConfigured

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 322 · prototype

```
FOnXmppRoomConfigureComplete & IXmppMultiUserChat::OnRoomConfigured()
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506533"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 324 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomInfoRefreshComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 324–324

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomInfoRefreshComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506534"></a>

## IXmppMultiUserChat::OnRoomInfoRefreshed

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 326 · prototype

```
FOnXmppRoomInfoRefreshComplete & IXmppMultiUserChat::OnRoomInfoRefreshed()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506535"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 328 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomJoinPublicComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 328–328

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomJoinPublicComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506536"></a>

## IXmppMultiUserChat::OnJoinPublicRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 330 · prototype

```
FOnXmppRoomJoinPublicComplete & IXmppMultiUserChat::OnJoinPublicRoom()
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506537"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 332 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomJoinPrivateComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 332–332

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomJoinPrivateComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506538"></a>

## IXmppMultiUserChat::OnJoinPrivateRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 334 · prototype

```
FOnXmppRoomJoinPrivateComplete & IXmppMultiUserChat::OnJoinPrivateRoom()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506539"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 336 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomExitComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &)
```

Явное объявление · строки 336–336

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomExitComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppRoomId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506540"></a>

## IXmppMultiUserChat::OnExitRoom

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 338 · prototype

```
FOnXmppRoomExitComplete & IXmppMultiUserChat::OnExitRoom()
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506541"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 346 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppRoomMemberJoin,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &)
```

Явное объявление · строки 346–346

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomMemberJoin,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506542"></a>

## IXmppMultiUserChat::OnRoomMemberJoin

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 348 · prototype

```
FOnXmppRoomMemberJoin & IXmppMultiUserChat::OnRoomMemberJoin()
```

Явное объявление · строки 348–348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506543"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 350 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppRoomMemberExit,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &)
```

Явное объявление · строки 350–350

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomMemberExit,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506544"></a>

## IXmppMultiUserChat::OnRoomMemberExit

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 352 · prototype

```
FOnXmppRoomMemberExit & IXmppMultiUserChat::OnRoomMemberExit()
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506545"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 354 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppRoomMemberChanged,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &)
```

Явное объявление · строки 354–354

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomMemberChanged,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506546"></a>

## IXmppMultiUserChat::OnRoomMemberChanged

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 356 · prototype

```
FOnXmppRoomMemberChanged & IXmppMultiUserChat::OnRoomMemberChanged()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506547"></a>

## IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 358 · prototype

```
IXmppMultiUserChat::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppRoomChatReceived,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &,const TSharedRef<FXmppChatMessage> &)
```

Явное объявление · строки 358–358

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppRoomChatReceived,const TSharedRef<IXmppConnection> &,const FXmppRoomId &,const FXmppUserJid &,const TSharedRef<FXmppChatMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506548"></a>

## IXmppMultiUserChat::OnRoomChatReceived

Source/Runtime/Online/XMPP/Public/XmppMultiUserChat.h, строка 360 · prototype

```
FOnXmppRoomChatReceived & IXmppMultiUserChat::OnRoomChatReceived()
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506549"></a>

## EXmppPresenceStatus::ToString

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 30 · function

```
const TCHAR * EXmppPresenceStatus::ToString(EXmppPresenceStatus::Type EnumVal)
```

AST · строки 30–48

```
32 Выбор ветви — switch (EnumVal)
34   Ветка Online
35     Возвращает TEXT("Online")
36   Ветка Offline
37     Возвращает TEXT("Offline")
38   Ветка Away
39     Возвращает TEXT("Away")
40   Ветка ExtendedAway
41     Возвращает TEXT("ExtendedAway")
42   Ветка DoNotDisturb
43     Возвращает TEXT("DoNotDisturb")
44   Ветка Chat
45     Возвращает TEXT("Chat")
47 Возвращает TEXT("")
```

<a id="sym-1506550"></a>

## FXmppUserPresence::operator ==

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 74 · function

```
bool FXmppUserPresence::operator ==(const FXmppUserPresence & Presence) const
```

AST · строки 74–83

```
77 Возвращает Status == Presence.Status && bIsAvailable == Presence.bIsAvailable && AppId == Presence.AppId && Platform == Presence.Platform && StatusStr == Presence.StatusStr && UserJid == Presence.UserJid
```

<a id="sym-1506551"></a>

## FXmppUserPresence::operator !=

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 84 · function

```
bool FXmppUserPresence::operator !=(const FXmppUserPresence & Presence) const
```

AST · строки 84–87

```
86 Возвращает !(*this == Presence)
```

<a id="sym-1506552"></a>

## FXmppMucPresence::FXmppMucPresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 97 · function

```
FXmppMucPresence::FXmppMucPresence()
```

AST · строки 97–99

```
98 Инициализирует — : FXmppUserPresence()
99 Пустое тело функции.
```

<a id="sym-1506553"></a>

## FXmppMucPresence::GetRoomId

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 114 · function

```
const FString & FXmppMucPresence::GetRoomId() const
```

Границы Ctags · строки 114–114

```
114 Возвращает UserJid.Id
```

<a id="sym-1506554"></a>

## FXmppMucPresence::GetNickName

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 115 · function

```
const FString & FXmppMucPresence::GetNickName() const
```

Границы Ctags · строки 115–115

```
115 Возвращает UserJid.Resource
```

<a id="sym-1506555"></a>

## IXmppPresence::~IXmppPresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 126 · prototype

```
IXmppPresence::~IXmppPresence()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506556"></a>

## IXmppPresence::UpdatePresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 135 · prototype

```
bool IXmppPresence::UpdatePresence(const FXmppUserPresence & Presence)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506557"></a>

## IXmppPresence::GetPresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 142 · prototype

```
const FXmppUserPresence & IXmppPresence::GetPresence() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506558"></a>

## IXmppPresence::QueryPresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 149 · prototype

```
bool IXmppPresence::QueryPresence(const FString & UserId)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506559"></a>

## IXmppPresence::GetRosterMembers

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 156 · prototype

```
void IXmppPresence::GetRosterMembers(TArray<FXmppUserJid> & OutMembers)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506560"></a>

## IXmppPresence::GetRosterPresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 163 · prototype

```
TArray<TSharedPtr<FXmppUserPresence>> IXmppPresence::GetRosterPresence(const FString & UserId)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506561"></a>

## IXmppPresence::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 174 · prototype

```
IXmppPresence::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppPresenceReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppUserPresence> &)
```

Явное объявление · строки 174–174

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPresenceReceived,const TSharedRef<IXmppConnection> &,const FXmppUserJid &,const TSharedRef<FXmppUserPresence> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506562"></a>

## IXmppPresence::OnReceivePresence

Source/Runtime/Online/XMPP/Public/XmppPresence.h, строка 176 · prototype

```
FOnXmppPresenceReceived & IXmppPresence::OnReceivePresence()
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506563"></a>

## FXmppPubSubConfig::FXmppPubSubConfig

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 19 · function

```
FXmppPubSubConfig::FXmppPubSubConfig()
```

AST · строки 19–24

```
20 Инициализирует — : bPersistItems(false) , bCollection(false) , MaxItems(1) , MaxPayloadSize(4*1024)
24 Пустое тело функции.
```

<a id="sym-1506564"></a>

## FXmppPubSubMessage::FXmppPubSubMessage

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 45 · function

```
FXmppPubSubMessage::FXmppPubSubMessage()
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-1506565"></a>

## FXmppPubSubNode::FXmppPubSubNode

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 66 · function

```
FXmppPubSubNode::FXmppPubSubNode()
```

AST · строки 66–67

```
67 Пустое тело функции.
```

<a id="sym-1506566"></a>

## IXmppPubSub::~IXmppPubSub

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 82 · prototype

```
IXmppPubSub::~IXmppPubSub()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506567"></a>

## IXmppPubSub::CreateNode

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 84 · prototype

```
bool IXmppPubSub::CreateNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506568"></a>

## IXmppPubSub::ConfigureNode

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 85 · prototype

```
bool IXmppPubSub::ConfigureNode(const FXmppPubSubId & NodeId,const FXmppPubSubConfig & NodeConfig)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506569"></a>

## IXmppPubSub::DestroyNode

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 86 · prototype

```
bool IXmppPubSub::DestroyNode(const FXmppPubSubId & NodeId)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506570"></a>

## IXmppPubSub::QueryNode

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 87 · prototype

```
bool IXmppPubSub::QueryNode(const FXmppPubSubId & NodeId)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506571"></a>

## IXmppPubSub::QuerySubscriptions

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 88 · prototype

```
bool IXmppPubSub::QuerySubscriptions()
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506572"></a>

## IXmppPubSub::Subscribe

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 89 · prototype

```
bool IXmppPubSub::Subscribe(const FXmppPubSubId & NodeId)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506573"></a>

## IXmppPubSub::Unsubscribe

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 90 · prototype

```
bool IXmppPubSub::Unsubscribe(const FXmppPubSubId & NodeId)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506574"></a>

## IXmppPubSub::PublishMessage

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 91 · prototype

```
bool IXmppPubSub::PublishMessage(const FXmppPubSubId & NodeId,const FXmppPubSubMessage & Message)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506575"></a>

## IXmppPubSub::GetOwnedNodes

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 92 · prototype

```
TArray<FXmppPubSubId> IXmppPubSub::GetOwnedNodes() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506576"></a>

## IXmppPubSub::GetSubscribedNodes

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 93 · prototype

```
TArray<FXmppPubSubId> IXmppPubSub::GetSubscribedNodes() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506577"></a>

## IXmppPubSub::GetNodeInfo

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 94 · prototype

```
TSharedPtr<FXmppPubSubNode> IXmppPubSub::GetNodeInfo(const FXmppPubSubId & NodeId) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506578"></a>

## IXmppPubSub::GetLastMessages

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 95 · prototype

```
bool IXmppPubSub::GetLastMessages(const FXmppPubSubId & NodeId,int32 NumMessages,TArray<TSharedRef<FXmppPubSubMessage>> & OutMessages) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506579"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 97 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubCreateNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubCreateNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506580"></a>

## IXmppPubSub::OnCreateNodeComplete

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 99 · prototype

```
FOnXmppPubSubCreateNodeComplete & IXmppPubSub::OnCreateNodeComplete()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506581"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 101 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubConfigureNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &)
```

Явное объявление · строки 101–101

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubConfigureNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506582"></a>

## IXmppPubSub::OnConfigureNodeComplete

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 103 · prototype

```
FOnXmppPubSubConfigureNodeComplete & IXmppPubSub::OnConfigureNodeComplete()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506583"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 105 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubDestroyNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubDestroyNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506584"></a>

## IXmppPubSub::OnDestroyNodeComplete

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 107 · prototype

```
FOnXmppPubSubDestroyNodeComplete & IXmppPubSub::OnDestroyNodeComplete()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506585"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 109 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubQueryNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubQueryNodeComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506586"></a>

## IXmppPubSub::OnQueryNodeComplete

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 111 · prototype

```
FOnXmppPubSubQueryNodeComplete & IXmppPubSub::OnQueryNodeComplete()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506587"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 113 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubQuerySubscriptionsComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubQuerySubscriptionsComplete,const TSharedRef<IXmppConnection> &,bool,const FXmppPubSubId &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506588"></a>

## IXmppPubSub::OnQuerySubscriptionsComplete

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 115 · prototype

```
FOnXmppPubSubQuerySubscriptionsComplete & IXmppPubSub::OnQuerySubscriptionsComplete()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506589"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 117 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppPubSubSubscribed,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubSubscribed,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506590"></a>

## IXmppPubSub::OnSubscribed

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 119 · prototype

```
FOnXmppPubSubSubscribed & IXmppPubSub::OnSubscribed()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506591"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 121 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnXmppPubSubUnsubscribed,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubUnsubscribed,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1506592"></a>

## IXmppPubSub::OnUnsubscribed

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 123 · prototype

```
FOnXmppPubSubUnsubscribed & IXmppPubSub::OnUnsubscribed()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506593"></a>

## IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 125 · prototype

```
IXmppPubSub::DECLARE_MULTICAST_DELEGATE_FourParams(FOnXmppPubSubMessageReceived,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &,const TSharedRef<FXmppPubSubMessage> &)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnXmppPubSubMessageReceived,const TSharedRef<IXmppConnection> &,FXmppPubSubId &,const FXmppUserJid &,const TSharedRef<FXmppPubSubMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1506594"></a>

## IXmppPubSub::OnMessageReceived

Source/Runtime/Online/XMPP/Public/XmppPubSub.h, строка 127 · prototype

```
FOnXmppPubSubMessageReceived & IXmppPubSub::OnMessageReceived()
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506595"></a>

## IXmppStanza::~IXmppStanza

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 17 · prototype

```
IXmppStanza::~IXmppStanza()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506596"></a>

## IXmppStanza::GetName

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 23 · prototype

```
FString IXmppStanza::GetName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506597"></a>

## IXmppStanza::GetText

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 29 · prototype

```
FString IXmppStanza::GetText() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506598"></a>

## IXmppStanza::GetType

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 35 · prototype

```
FString IXmppStanza::GetType() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506599"></a>

## IXmppStanza::GetId

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 41 · prototype

```
FString IXmppStanza::GetId() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506600"></a>

## IXmppStanza::GetTo

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 47 · prototype

```
FXmppUserJid IXmppStanza::GetTo() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506601"></a>

## IXmppStanza::GetFrom

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 53 · prototype

```
FXmppUserJid IXmppStanza::GetFrom() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506602"></a>

## IXmppStanza::GetAttribute

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 60 · prototype

```
FString IXmppStanza::GetAttribute(const FString & Key) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506603"></a>

## IXmppStanza::HasAttribute

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 67 · prototype

```
bool IXmppStanza::HasAttribute(const FString & Key) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506604"></a>

## IXmppStanza::GetBodyText

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 73 · prototype

```
TOptional<FString> IXmppStanza::GetBodyText() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506605"></a>

## IXmppStanza::GetChild

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 80 · prototype

```
TUniquePtr<IXmppStanza> IXmppStanza::GetChild(const FString & ChildName) const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506606"></a>

## IXmppStanza::HasChild

Source/Runtime/Online/XMPP/Public/XmppStanza.h, строка 87 · prototype

```
bool IXmppStanza::HasChild(const FString & ChildName) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506607"></a>

## Oodle_GetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 518 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_GetConfigValues(OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506608"></a>

## Oodle_SetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 528 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetConfigValues(const OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506609"></a>

## Oodle_SetUsageWarnings

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 550 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetUsageWarnings(Oodle_UsageWarnings state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506610"></a>

## OodleCore_Plugins_SetAllocators

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 584 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetAllocators(t_fp_OodleCore_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleCore_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506611"></a>

## OodleCore_Plugins_SetJobSystem

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 648 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystem(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506612"></a>

## OodleCore_Plugins_SetJobSystemAndCount

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 657 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystemAndCount(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506613"></a>

## OodleCore_Plugins_SetPrintf

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 709 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_Printf * OOFUNC2 OodleCore_Plugins_SetPrintf(t_fp_OodleCore_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506614"></a>

## OodleCore_Plugins_SetAssertion

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 744 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_DisplayAssertion * OOFUNC2 OodleCore_Plugins_SetAssertion(t_fp_OodleCore_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506615"></a>

## OodleCore_Plugin_MallocAligned_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 763 · prototype

```
OOFUNC1 void * OOFUNC2 OodleCore_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506616"></a>

## OodleCore_Plugin_Free_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 764 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506617"></a>

## OodleCore_Plugin_Printf_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 765 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506618"></a>

## OodleCore_Plugin_Printf_Verbose

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 766 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506619"></a>

## OodleCore_Plugin_DisplayAssertion_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 767 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleCore_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506620"></a>

## OodleCore_Plugin_RunJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 768 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleCore_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506621"></a>

## OodleCore_Plugin_WaitJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 769 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_WaitJob_Default(OO_U64 job_handle,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506622"></a>

## OodleLZDecoder_Create

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 934 · prototype

```
OOFUNC1 OodleLZDecoder * OOFUNC2 OodleLZDecoder_Create(OodleLZ_Compressor compressor,OO_S64 rawLen,void * memory,OO_SINTa memorySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506623"></a>

## OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 975 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506624"></a>

## OodleLZDecoder_Destroy

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 982 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZDecoder_Destroy(OodleLZDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506625"></a>

## OodleLZDecoder_DecodeSome

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1008 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZDecoder_DecodeSome(OodleLZDecoder * decoder,OodleLZ_DecodeSome_Out * out,void * decBuf,OO_SINTa decBufPos,OO_SINTa decBufferSize,OO_SINTa decBufAvail,const void * compPtr,OO_SINTa compAvail,OodleLZ_FuzzSafe fuzzSafe OODEFAULT (OodleLZ_FuzzSafe_No),OodleLZ_CheckCRC checkCRC OODEFAULT (OodleLZ_CheckCRC_No),OodleLZ_Verbosity verbosity OODEFAULT (OodleLZ_Verbosity_None),OodleLZ_Decode_ThreadPhase threadPhase OODEFAULT (OodleLZ_Decode_Unthreaded))
```

Комментарий исходника

```
returns false if corruption detected
```

<a id="sym-1506626"></a>

## OodleLZ_MakeSeekChunkLen

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1098 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_MakeSeekChunkLen(OO_S64 rawLen,OO_S32 desiredSeekPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506627"></a>

## OodleLZ_GetNumSeekChunks

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1111 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_GetNumSeekChunks(OO_S64 rawLen,OO_S32 seekChunkLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506628"></a>

## OodleLZ_GetSeekTableMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1121 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetSeekTableMemorySizeNeeded(OO_S32 numSeekChunks,OodleLZSeekTable_Flags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506629"></a>

## OodleLZ_FillSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1135 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_FillSeekTable(OodleLZ_SeekTable * pTable,OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506630"></a>

## OodleLZ_CreateSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1154 · prototype

```
OOFUNC1 OodleLZ_SeekTable * OOFUNC2 OodleLZ_CreateSeekTable(OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506631"></a>

## OodleLZ_FreeSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1172 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_FreeSeekTable(OodleLZ_SeekTable * pTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506632"></a>

## OodleLZ_CheckSeekTableCRCs

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1176 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_CheckSeekTableCRCs(const void * rawBuf,OO_SINTa rawLen,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506633"></a>

## OodleLZ_FindSeekEntry

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1193 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_FindSeekEntry(OO_S64 rawPos,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506634"></a>

## OodleLZ_GetSeekEntryPackedPos

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1203 · prototype

```
OOFUNC1 OO_S64 OOFUNC2 OodleLZ_GetSeekEntryPackedPos(OO_S32 seekI,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506635"></a>

## OodleLZ_CompressionLevel_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1215 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_CompressionLevel_GetName(OodleLZ_CompressionLevel compressSelect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506636"></a>

## OodleLZ_Compressor_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1219 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Compressor_GetName(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506637"></a>

## OodleLZ_Jobify_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1223 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Jobify_GetName(OodleLZ_Jobify jobify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506638"></a>

## OodleLZ_CompressOptions_GetDefault

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1227 · prototype

```
OOFUNC1 const OodleLZ_CompressOptions * OOFUNC2 OodleLZ_CompressOptions_GetDefault(OodleLZ_Compressor compressor OODEFAULT (OodleLZ_Compressor_Invalid),OodleLZ_CompressionLevel lzLevel OODEFAULT (OodleLZ_CompressionLevel_Normal))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506639"></a>

## OodleLZ_CompressOptions_Validate

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1240 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_CompressOptions_Validate(OodleLZ_CompressOptions * pOptions)
```

Комментарий исходника

```
after you fiddle with options, call this to ensure they are allowed
```

<a id="sym-1506640"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1248 · prototype

```
OODEFSTART OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506641"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1254 · prototype

```
OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "whole block quantum" ; must decode in steps of
$OODLELZ_BLOCK_LEN , not $OODLELZ_QUANTUM_LEN like others.
```

<a id="sym-1506642"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1260 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "LargeWindow" or not, meaning it can benefit from
a Long-Range-Matcher and windows larger than $OODLELZ_BLOCK_LEN
```

<a id="sym-1506643"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1266 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be decoded using a fixed size circular window.
deprecated as of 2.9.0
```

<a id="sym-1506644"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1273 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with the $OodleLZ_Decode_ThreadPhase.

See $OodleLZ_About_ThreadPhasedDecode
```

<a id="sym-1506645"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1284 · prototype

```
OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with "in-place" decoding.

This is now always true (all compressors support in-place decoding).  The function is left
for backward compatibility.

All compressors in the future will support in-place, you don't need to check this property.
```

<a id="sym-1506646"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1298 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor must decode contiguous ranges of buffer with the same Decoder.

That is, most of the compressors can be Reset and restart on any block, not just seek blocks,
as long as the correct window data is provided.  That is, if this returns false then the only
state required across a non-reset block is the dictionary of previously decoded data.

But if OodleLZ_Compressor_MustDecodeWithoutResets returns true, then you cannot do that,
because the Decoder object must carry state across blocks (except reset blocks).

This does not apply to seek points - you can always reset and restart decompression at a seek point.
```

<a id="sym-1506647"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1305 · prototype

```
OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506648"></a>

## OodleLZ_Compressor_IsNewLZFamily

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1319 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_IsNewLZFamily(OodleLZ_Compressor compressor)
```

AST · строки 1319–1328

```
1321 Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra);
1327 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506649"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1330 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

AST · строки 1330–1347

```
1332 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1333   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZB16);
1342   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1343   Ветка препроцессора — #else
1345     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506650"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1349 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

AST · строки 1349–1366

```
1351 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1352   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit);
1361   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1362   Ветка препроцессора — #else
1364     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506651"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1368 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506652"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1373 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1373–1376

```
1375 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506653"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1378 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Результат определяет оператор != для левого операнда compressor и правого операнда OodleLZ_Compressor_Invalid.

AST · строки 1378–1382

```
1381 Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506654"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1384 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

AST · строки 1384–1395

```
1386 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1387   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZH) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZB16);
1390   Ветка препроцессора — #else
1391     Объявляет — const OO_U32 set = 0;
1394 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506655"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1397 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

AST · строки 1397–1401

```
1400 Возвращает ! OodleLZ_Compressor_CanDecodeInCircularWindow(compressor)
```

<a id="sym-1506656"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1403 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

AST · строки 1403–1415

```
1405 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1406   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA);
1410   Ветка препроцессора — #else
1411     Объявляет — const OO_U32 set = 0;
1414 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506657"></a>

## OodleLZ_GetCompressScratchMemBound

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1447 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBound(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506658"></a>

## OodleLZ_GetCompressScratchMemBoundEx

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1477 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBoundEx(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OodleLZ_CompressScratchMemBoundType boundType,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506659"></a>

## OodleLZ_GetCompressedBufferSizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1515 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedBufferSizeNeeded(OodleLZ_Compressor compressor,OO_SINTa rawSize)
```

Комментарий исходника

```
get maximum expanded size for compBuf alloc :
(note this is actually larger than the maximum compressed stream, it includes trash padding)
```

<a id="sym-1506660"></a>

## OodleLZ_GetDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1529 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa rawSize,OO_BOOL corruptionPossible)
```

Комментарий исходника

```
decBuf needs to be a little larger than rawLen,
this will tell you exactly how much :
```

<a id="sym-1506661"></a>

## OodleLZ_GetInPlaceDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1564 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetInPlaceDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa compLen,OO_SINTa rawLen)
```

Комментарий исходника

```
OodleLZ_GetInPlaceDecodeBufferSize :
after compressing, ask how big the in-place buffer needs to be
```

<a id="sym-1506662"></a>

## OodleLZ_GetCompressedStepForRawStep

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1587 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedStepForRawStep(const void * compPtr,OO_SINTa compAvail,OO_SINTa startRawPos,OO_SINTa rawSeekBytes,OO_SINTa * pEndRawPos OODEFAULT (NULL),OO_BOOL * pIndependent OODEFAULT (NULL))
```

Комментарий исходника

```
GetCompressedStepForRawStep is at OODLELZ_QUANTUM_LEN granularity
returns how many packed bytes to step to get the desired raw count step
```

<a id="sym-1506663"></a>

## OodleLZ_GetAllChunksCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1623 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetAllChunksCompressor(const void * compBuf,OO_SINTa compBufSize,OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506664"></a>

## OodleLZ_GetFirstChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1646 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetFirstChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506665"></a>

## OodleLZ_GetChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1666 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506666"></a>

## Oodle_CheckVersion

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1683 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 Oodle_CheckVersion(OO_U32 oodle_header_version,OO_U32 * pOodleLibVersion OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506667"></a>

## Oodle_LogHeader

Source/Runtime/OodleDataCompression/Sdks/2.9.14/include/oodle2.h, строка 1694 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_LogHeader(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506668"></a>

## Oodle_GetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 518 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_GetConfigValues(OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506669"></a>

## Oodle_SetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 528 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetConfigValues(const OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506670"></a>

## Oodle_SetUsageWarnings

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 550 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetUsageWarnings(Oodle_UsageWarnings state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506671"></a>

## OodleCore_Plugins_SetAllocators

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 584 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetAllocators(t_fp_OodleCore_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleCore_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506672"></a>

## OodleCore_Plugins_SetJobSystem

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 648 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystem(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506673"></a>

## OodleCore_Plugins_SetJobSystemAndCount

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 657 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystemAndCount(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506674"></a>

## OodleCore_Plugins_SetPrintf

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 709 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_Printf * OOFUNC2 OodleCore_Plugins_SetPrintf(t_fp_OodleCore_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506675"></a>

## OodleCore_Plugins_SetAssertion

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 744 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_DisplayAssertion * OOFUNC2 OodleCore_Plugins_SetAssertion(t_fp_OodleCore_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506676"></a>

## OodleCore_Plugin_MallocAligned_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 763 · prototype

```
OOFUNC1 void * OOFUNC2 OodleCore_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506677"></a>

## OodleCore_Plugin_Free_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 764 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506678"></a>

## OodleCore_Plugin_Printf_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 765 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506679"></a>

## OodleCore_Plugin_Printf_Verbose

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 766 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506680"></a>

## OodleCore_Plugin_DisplayAssertion_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 767 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleCore_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506681"></a>

## OodleCore_Plugin_RunJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 768 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleCore_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506682"></a>

## OodleCore_Plugin_WaitJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 769 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_WaitJob_Default(OO_U64 job_handle,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506683"></a>

## OodleLZDecoder_Create

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 934 · prototype

```
OOFUNC1 OodleLZDecoder * OOFUNC2 OodleLZDecoder_Create(OodleLZ_Compressor compressor,OO_S64 rawLen,void * memory,OO_SINTa memorySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506684"></a>

## OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 975 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506685"></a>

## OodleLZDecoder_Destroy

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 982 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZDecoder_Destroy(OodleLZDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506686"></a>

## OodleLZDecoder_DecodeSome

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1008 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZDecoder_DecodeSome(OodleLZDecoder * decoder,OodleLZ_DecodeSome_Out * out,void * decBuf,OO_SINTa decBufPos,OO_SINTa decBufferSize,OO_SINTa decBufAvail,const void * compPtr,OO_SINTa compAvail,OodleLZ_FuzzSafe fuzzSafe OODEFAULT (OodleLZ_FuzzSafe_No),OodleLZ_CheckCRC checkCRC OODEFAULT (OodleLZ_CheckCRC_No),OodleLZ_Verbosity verbosity OODEFAULT (OodleLZ_Verbosity_None),OodleLZ_Decode_ThreadPhase threadPhase OODEFAULT (OodleLZ_Decode_Unthreaded))
```

Комментарий исходника

```
returns false if corruption detected
```

<a id="sym-1506687"></a>

## OodleLZ_MakeSeekChunkLen

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1098 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_MakeSeekChunkLen(OO_S64 rawLen,OO_S32 desiredSeekPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506688"></a>

## OodleLZ_GetNumSeekChunks

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1111 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_GetNumSeekChunks(OO_S64 rawLen,OO_S32 seekChunkLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506689"></a>

## OodleLZ_GetSeekTableMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1121 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetSeekTableMemorySizeNeeded(OO_S32 numSeekChunks,OodleLZSeekTable_Flags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506690"></a>

## OodleLZ_FillSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1135 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_FillSeekTable(OodleLZ_SeekTable * pTable,OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506691"></a>

## OodleLZ_CreateSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1154 · prototype

```
OOFUNC1 OodleLZ_SeekTable * OOFUNC2 OodleLZ_CreateSeekTable(OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506692"></a>

## OodleLZ_FreeSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1172 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_FreeSeekTable(OodleLZ_SeekTable * pTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506693"></a>

## OodleLZ_CheckSeekTableCRCs

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1176 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_CheckSeekTableCRCs(const void * rawBuf,OO_SINTa rawLen,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506694"></a>

## OodleLZ_FindSeekEntry

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1193 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_FindSeekEntry(OO_S64 rawPos,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506695"></a>

## OodleLZ_GetSeekEntryPackedPos

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1203 · prototype

```
OOFUNC1 OO_S64 OOFUNC2 OodleLZ_GetSeekEntryPackedPos(OO_S32 seekI,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506696"></a>

## OodleLZ_CompressionLevel_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1215 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_CompressionLevel_GetName(OodleLZ_CompressionLevel compressSelect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506697"></a>

## OodleLZ_Compressor_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1219 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Compressor_GetName(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506698"></a>

## OodleLZ_Jobify_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1223 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Jobify_GetName(OodleLZ_Jobify jobify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506699"></a>

## OodleLZ_CompressOptions_GetDefault

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1227 · prototype

```
OOFUNC1 const OodleLZ_CompressOptions * OOFUNC2 OodleLZ_CompressOptions_GetDefault(OodleLZ_Compressor compressor OODEFAULT (OodleLZ_Compressor_Invalid),OodleLZ_CompressionLevel lzLevel OODEFAULT (OodleLZ_CompressionLevel_Normal))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506700"></a>

## OodleLZ_CompressOptions_Validate

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1240 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_CompressOptions_Validate(OodleLZ_CompressOptions * pOptions)
```

Комментарий исходника

```
after you fiddle with options, call this to ensure they are allowed
```

<a id="sym-1506701"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1248 · prototype

```
OODEFSTART OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506702"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1254 · prototype

```
OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "whole block quantum" ; must decode in steps of
$OODLELZ_BLOCK_LEN , not $OODLELZ_QUANTUM_LEN like others.
```

<a id="sym-1506703"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1260 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "LargeWindow" or not, meaning it can benefit from
a Long-Range-Matcher and windows larger than $OODLELZ_BLOCK_LEN
```

<a id="sym-1506704"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1266 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be decoded using a fixed size circular window.
deprecated as of 2.9.0
```

<a id="sym-1506705"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1273 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with the $OodleLZ_Decode_ThreadPhase.

See $OodleLZ_About_ThreadPhasedDecode
```

<a id="sym-1506706"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1284 · prototype

```
OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with "in-place" decoding.

This is now always true (all compressors support in-place decoding).  The function is left
for backward compatibility.

All compressors in the future will support in-place, you don't need to check this property.
```

<a id="sym-1506707"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1298 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor must decode contiguous ranges of buffer with the same Decoder.

That is, most of the compressors can be Reset and restart on any block, not just seek blocks,
as long as the correct window data is provided.  That is, if this returns false then the only
state required across a non-reset block is the dictionary of previously decoded data.

But if OodleLZ_Compressor_MustDecodeWithoutResets returns true, then you cannot do that,
because the Decoder object must carry state across blocks (except reset blocks).

This does not apply to seek points - you can always reset and restart decompression at a seek point.
```

<a id="sym-1506708"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1305 · prototype

```
OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506709"></a>

## OodleLZ_Compressor_IsNewLZFamily

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1319 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_IsNewLZFamily(OodleLZ_Compressor compressor)
```

AST · строки 1319–1328

```
1321 Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra);
1327 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506710"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1330 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

AST · строки 1330–1347

```
1332 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1333   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZB16);
1342   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1343   Ветка препроцессора — #else
1345     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506711"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1349 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

AST · строки 1349–1366

```
1351 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1352   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit);
1361   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1362   Ветка препроцессора — #else
1364     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506712"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1368 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506713"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1373 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1373–1376

```
1375 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506714"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1378 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Результат определяет оператор != для левого операнда compressor и правого операнда OodleLZ_Compressor_Invalid.

AST · строки 1378–1382

```
1381 Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506715"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1384 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

AST · строки 1384–1395

```
1386 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1387   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZH) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZB16);
1390   Ветка препроцессора — #else
1391     Объявляет — const OO_U32 set = 0;
1394 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506716"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1397 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

AST · строки 1397–1401

```
1400 Возвращает ! OodleLZ_Compressor_CanDecodeInCircularWindow(compressor)
```

<a id="sym-1506717"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1403 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

AST · строки 1403–1415

```
1405 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1406   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA);
1410   Ветка препроцессора — #else
1411     Объявляет — const OO_U32 set = 0;
1414 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506718"></a>

## OodleLZ_GetCompressScratchMemBound

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1447 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBound(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506719"></a>

## OodleLZ_GetCompressScratchMemBoundEx

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1477 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBoundEx(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OodleLZ_CompressScratchMemBoundType boundType,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506720"></a>

## OodleLZ_GetCompressedBufferSizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1515 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedBufferSizeNeeded(OodleLZ_Compressor compressor,OO_SINTa rawSize)
```

Комментарий исходника

```
get maximum expanded size for compBuf alloc :
(note this is actually larger than the maximum compressed stream, it includes trash padding)
```

<a id="sym-1506721"></a>

## OodleLZ_GetDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1530 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa rawSize,OO_BOOL corruptionPossible)
```

Комментарий исходника

```
decBuf needs to be a little larger than rawLen,
this will tell you exactly how much :
```

<a id="sym-1506722"></a>

## OodleLZ_GetInPlaceDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1565 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetInPlaceDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa compLen,OO_SINTa rawLen)
```

Комментарий исходника

```
OodleLZ_GetInPlaceDecodeBufferSize :
after compressing, ask how big the in-place buffer needs to be
```

<a id="sym-1506723"></a>

## OodleLZ_GetCompressedStepForRawStep

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1588 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedStepForRawStep(const void * compPtr,OO_SINTa compAvail,OO_SINTa startRawPos,OO_SINTa rawSeekBytes,OO_SINTa * pEndRawPos OODEFAULT (NULL),OO_BOOL * pIndependent OODEFAULT (NULL))
```

Комментарий исходника

```
GetCompressedStepForRawStep is at OODLELZ_QUANTUM_LEN granularity
returns how many packed bytes to step to get the desired raw count step
```

<a id="sym-1506724"></a>

## OodleLZ_GetAllChunksCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1624 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetAllChunksCompressor(const void * compBuf,OO_SINTa compBufSize,OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506725"></a>

## OodleLZ_GetFirstChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1647 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetFirstChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506726"></a>

## OodleLZ_GetChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1667 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506727"></a>

## Oodle_CheckVersion

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1684 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 Oodle_CheckVersion(OO_U32 oodle_header_version,OO_U32 * pOodleLibVersion OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506728"></a>

## Oodle_LogHeader

Source/Runtime/OodleDataCompression/Sdks/2.9.15/include/oodle2.h, строка 1695 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_LogHeader(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506729"></a>

## Oodle_GetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 518 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_GetConfigValues(OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506730"></a>

## Oodle_SetConfigValues

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 528 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetConfigValues(const OodleConfigValues * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506731"></a>

## Oodle_SetUsageWarnings

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 550 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_SetUsageWarnings(Oodle_UsageWarnings state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506732"></a>

## OodleCore_Plugins_SetAllocators

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 584 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetAllocators(t_fp_OodleCore_Plugin_MallocAligned * fp_OodleMallocAligned,t_fp_OodleCore_Plugin_Free * fp_OodleFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506733"></a>

## OodleCore_Plugins_SetJobSystem

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 648 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystem(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506734"></a>

## OodleCore_Plugins_SetJobSystemAndCount

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 657 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugins_SetJobSystemAndCount(t_fp_OodleCore_Plugin_RunJob * fp_RunJob,t_fp_OodleCore_Plugin_WaitJob * fp_WaitJob,int target_parallelism)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506735"></a>

## OodleCore_Plugins_SetPrintf

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 709 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_Printf * OOFUNC2 OodleCore_Plugins_SetPrintf(t_fp_OodleCore_Plugin_Printf * fp_rrRawPrintf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506736"></a>

## OodleCore_Plugins_SetAssertion

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 744 · prototype

```
OOFUNC1 t_fp_OodleCore_Plugin_DisplayAssertion * OOFUNC2 OodleCore_Plugins_SetAssertion(t_fp_OodleCore_Plugin_DisplayAssertion * fp_rrDisplayAssertion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506737"></a>

## OodleCore_Plugin_MallocAligned_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 763 · prototype

```
OOFUNC1 void * OOFUNC2 OodleCore_Plugin_MallocAligned_Default(OO_SINTa size,OO_S32 alignment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506738"></a>

## OodleCore_Plugin_Free_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 764 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Free_Default(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506739"></a>

## OodleCore_Plugin_Printf_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 765 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Default(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506740"></a>

## OodleCore_Plugin_Printf_Verbose

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 766 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_Printf_Verbose(int verboseLevel,const char * file,int line,const char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506741"></a>

## OodleCore_Plugin_DisplayAssertion_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 767 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleCore_Plugin_DisplayAssertion_Default(const char * file,const int line,const char * function,const char * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506742"></a>

## OodleCore_Plugin_RunJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 768 · prototype

```
OOFUNC1 OO_U64 OOFUNC2 OodleCore_Plugin_RunJob_Default(t_fp_Oodle_Job * fp_job,void * job_data,OO_U64 * dependencies,int num_dependencies,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506743"></a>

## OodleCore_Plugin_WaitJob_Default

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 769 · prototype

```
OOFUNC1 void OOFUNC2 OodleCore_Plugin_WaitJob_Default(OO_U64 job_handle,void * user_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506744"></a>

## OodleLZDecoder_Create

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 934 · prototype

```
OOFUNC1 OodleLZDecoder * OOFUNC2 OodleLZDecoder_Create(OodleLZ_Compressor compressor,OO_S64 rawLen,void * memory,OO_SINTa memorySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506745"></a>

## OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 975 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_ThreadPhased_BlockDecoderMemorySizeNeeded(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506746"></a>

## OodleLZDecoder_Destroy

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 982 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZDecoder_Destroy(OodleLZDecoder * decoder)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506747"></a>

## OodleLZDecoder_DecodeSome

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1008 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZDecoder_DecodeSome(OodleLZDecoder * decoder,OodleLZ_DecodeSome_Out * out,void * decBuf,OO_SINTa decBufPos,OO_SINTa decBufferSize,OO_SINTa decBufAvail,const void * compPtr,OO_SINTa compAvail,OodleLZ_FuzzSafe fuzzSafe OODEFAULT (OodleLZ_FuzzSafe_No),OodleLZ_CheckCRC checkCRC OODEFAULT (OodleLZ_CheckCRC_No),OodleLZ_Verbosity verbosity OODEFAULT (OodleLZ_Verbosity_None),OodleLZ_Decode_ThreadPhase threadPhase OODEFAULT (OodleLZ_Decode_Unthreaded))
```

Комментарий исходника

```
returns false if corruption detected
```

<a id="sym-1506748"></a>

## OodleLZ_MakeSeekChunkLen

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1098 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_MakeSeekChunkLen(OO_S64 rawLen,OO_S32 desiredSeekPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506749"></a>

## OodleLZ_GetNumSeekChunks

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1111 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_GetNumSeekChunks(OO_S64 rawLen,OO_S32 seekChunkLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506750"></a>

## OodleLZ_GetSeekTableMemorySizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1121 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetSeekTableMemorySizeNeeded(OO_S32 numSeekChunks,OodleLZSeekTable_Flags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506751"></a>

## OodleLZ_FillSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1135 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_FillSeekTable(OodleLZ_SeekTable * pTable,OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506752"></a>

## OodleLZ_CreateSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1154 · prototype

```
OOFUNC1 OodleLZ_SeekTable * OOFUNC2 OodleLZ_CreateSeekTable(OodleLZSeekTable_Flags flags,OO_S32 seekChunkLen,const void * rawBuf,OO_SINTa rawLen,const void * compBuf,OO_SINTa compLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506753"></a>

## OodleLZ_FreeSeekTable

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1172 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_FreeSeekTable(OodleLZ_SeekTable * pTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506754"></a>

## OodleLZ_CheckSeekTableCRCs

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1176 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 OodleLZ_CheckSeekTableCRCs(const void * rawBuf,OO_SINTa rawLen,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506755"></a>

## OodleLZ_FindSeekEntry

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1193 · prototype

```
OOFUNC1 OO_S32 OOFUNC2 OodleLZ_FindSeekEntry(OO_S64 rawPos,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506756"></a>

## OodleLZ_GetSeekEntryPackedPos

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1203 · prototype

```
OOFUNC1 OO_S64 OOFUNC2 OodleLZ_GetSeekEntryPackedPos(OO_S32 seekI,const OodleLZ_SeekTable * seekTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506757"></a>

## OodleLZ_CompressionLevel_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1215 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_CompressionLevel_GetName(OodleLZ_CompressionLevel compressSelect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506758"></a>

## OodleLZ_Compressor_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1219 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Compressor_GetName(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506759"></a>

## OodleLZ_Jobify_GetName

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1223 · prototype

```
OOFUNC1 const char * OOFUNC2 OodleLZ_Jobify_GetName(OodleLZ_Jobify jobify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506760"></a>

## OodleLZ_CompressOptions_GetDefault

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1227 · prototype

```
OOFUNC1 const OodleLZ_CompressOptions * OOFUNC2 OodleLZ_CompressOptions_GetDefault(OodleLZ_Compressor compressor OODEFAULT (OodleLZ_Compressor_Invalid),OodleLZ_CompressionLevel lzLevel OODEFAULT (OodleLZ_CompressionLevel_Normal))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506761"></a>

## OodleLZ_CompressOptions_Validate

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1240 · prototype

```
OOFUNC1 void OOFUNC2 OodleLZ_CompressOptions_Validate(OodleLZ_CompressOptions * pOptions)
```

Комментарий исходника

```
after you fiddle with options, call this to ensure they are allowed
```

<a id="sym-1506762"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1248 · prototype

```
OODEFSTART OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506763"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1254 · prototype

```
OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "whole block quantum" ; must decode in steps of
$OODLELZ_BLOCK_LEN , not $OODLELZ_QUANTUM_LEN like others.
```

<a id="sym-1506764"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1260 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor is "LargeWindow" or not, meaning it can benefit from
a Long-Range-Matcher and windows larger than $OODLELZ_BLOCK_LEN
```

<a id="sym-1506765"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1266 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be decoded using a fixed size circular window.
deprecated as of 2.9.0
```

<a id="sym-1506766"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1273 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with the $OodleLZ_Decode_ThreadPhase.

See $OodleLZ_About_ThreadPhasedDecode
```

<a id="sym-1506767"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1284 · prototype

```
OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor can be used with "in-place" decoding.

This is now always true (all compressors support in-place decoding).  The function is left
for backward compatibility.

All compressors in the future will support in-place, you don't need to check this property.
```

<a id="sym-1506768"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1298 · prototype

```
OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

Комментарий исходника

```
OodleLZ_Compressor properties helper.

Tells you if this compressor must decode contiguous ranges of buffer with the same Decoder.

That is, most of the compressors can be Reset and restart on any block, not just seek blocks,
as long as the correct window data is provided.  That is, if this returns false then the only
state required across a non-reset block is the dictionary of previously decoded data.

But if OodleLZ_Compressor_MustDecodeWithoutResets returns true, then you cannot do that,
because the Decoder object must carry state across blocks (except reset blocks).

This does not apply to seek points - you can always reset and restart decompression at a seek point.
```

<a id="sym-1506769"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1305 · prototype

```
OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506770"></a>

## OodleLZ_Compressor_IsNewLZFamily

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1319 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_IsNewLZFamily(OodleLZ_Compressor compressor)
```

AST · строки 1319–1328

```
1321 Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra);
1327 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506771"></a>

## OodleLZ_Compressor_CanDecodeFuzzSafe

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1330 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeFuzzSafe(OodleLZ_Compressor compressor)
```

AST · строки 1330–1347

```
1332 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1333   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZB16);
1342   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1343   Ветка препроцессора — #else
1345     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506772"></a>

## OodleLZ_Compressor_RespectsDictionarySize

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1349 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_RespectsDictionarySize(OodleLZ_Compressor compressor)
```

AST · строки 1349–1366

```
1351 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1352   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_None) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Kraken) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Leviathan) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Mermaid) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Selkie) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_Hydra) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit);
1361   Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
1362   Ветка препроцессора — #else
1364     Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506773"></a>

## OodleLZ_Compressor_UsesWholeBlockQuantum

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1368 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesWholeBlockQuantum(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1368–1371

```
1370 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506774"></a>

## OodleLZ_Compressor_CanDecodeThreadPhased

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1373 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeThreadPhased(OodleLZ_Compressor compressor)
```

Возвращает результат OodleLZ_Compressor_IsNewLZFamily с аргументами compressor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1373–1376

```
1375 Возвращает OodleLZ_Compressor_IsNewLZFamily(compressor)
```

<a id="sym-1506775"></a>

## OodleLZ_Compressor_CanDecodeInPlace

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1378 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInPlace(OodleLZ_Compressor compressor)
```

Результат определяет оператор != для левого операнда compressor и правого операнда OodleLZ_Compressor_Invalid.

AST · строки 1378–1382

```
1381 Возвращает compressor != OodleLZ_Compressor_Invalid
```

<a id="sym-1506776"></a>

## OodleLZ_Compressor_CanDecodeInCircularWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1384 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_CanDecodeInCircularWindow(OodleLZ_Compressor compressor)
```

AST · строки 1384–1390

```
1387 Объявляет — const OO_U32 set = 0;
1389 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506777"></a>

## OodleLZ_Compressor_UsesLargeWindow

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1392 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_UsesLargeWindow(OodleLZ_Compressor compressor)
```

AST · строки 1392–1396

```
1395 Возвращает ! OodleLZ_Compressor_CanDecodeInCircularWindow(compressor)
```

<a id="sym-1506778"></a>

## OodleLZ_Compressor_MustDecodeWithoutResets

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1398 · function

```
OOINLINEFUNC OO_BOOL OodleLZ_Compressor_MustDecodeWithoutResets(OodleLZ_Compressor compressor)
```

AST · строки 1398–1410

```
1400 Ветка препроцессора — #ifdef OODLE_ALLOW_DEPRECATED_COMPRESSORS
1401   Объявляет — const OO_U32 set = OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_BitKnit) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZA) | OODLELZ_COMPRESSOR_MASK(OodleLZ_Compressor_LZNA);
1405   Ветка препроцессора — #else
1406     Объявляет — const OO_U32 set = 0;
1409 Возвращает OODLELZ_COMPRESSOR_BOOLBIT(set,compressor)
```

<a id="sym-1506779"></a>

## OodleLZ_GetCompressScratchMemBound

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1442 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBound(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506780"></a>

## OodleLZ_GetCompressScratchMemBoundEx

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1472 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressScratchMemBoundEx(OodleLZ_Compressor compressor,OodleLZ_CompressionLevel level,OodleLZ_CompressScratchMemBoundType boundType,OO_SINTa rawLen,const OodleLZ_CompressOptions * pOptions OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506781"></a>

## OodleLZ_GetCompressedBufferSizeNeeded

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1510 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedBufferSizeNeeded(OodleLZ_Compressor compressor,OO_SINTa rawSize)
```

Комментарий исходника

```
get maximum expanded size for compBuf alloc :
(note this is actually larger than the maximum compressed stream, it includes trash padding)
```

<a id="sym-1506782"></a>

## OodleLZ_GetDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1525 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa rawSize,OO_BOOL corruptionPossible)
```

Комментарий исходника

```
decBuf needs to be a little larger than rawLen,
this will tell you exactly how much :
```

<a id="sym-1506783"></a>

## OodleLZ_GetInPlaceDecodeBufferSize

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1560 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetInPlaceDecodeBufferSize(OodleLZ_Compressor compressor,OO_SINTa compLen,OO_SINTa rawLen)
```

Комментарий исходника

```
OodleLZ_GetInPlaceDecodeBufferSize :
after compressing, ask how big the in-place buffer needs to be
```

<a id="sym-1506784"></a>

## OodleLZ_GetCompressedStepForRawStep

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1583 · prototype

```
OOFUNC1 OO_SINTa OOFUNC2 OodleLZ_GetCompressedStepForRawStep(const void * compPtr,OO_SINTa compAvail,OO_SINTa startRawPos,OO_SINTa rawSeekBytes,OO_SINTa * pEndRawPos OODEFAULT (NULL),OO_BOOL * pIndependent OODEFAULT (NULL))
```

Комментарий исходника

```
GetCompressedStepForRawStep is at OODLELZ_QUANTUM_LEN granularity
returns how many packed bytes to step to get the desired raw count step
```

<a id="sym-1506785"></a>

## OodleLZ_GetAllChunksCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1619 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetAllChunksCompressor(const void * compBuf,OO_SINTa compBufSize,OO_SINTa rawLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506786"></a>

## OodleLZ_GetFirstChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1642 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetFirstChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506787"></a>

## OodleLZ_GetChunkCompressor

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1662 · prototype

```
OOFUNC1 OodleLZ_Compressor OOFUNC2 OodleLZ_GetChunkCompressor(const void * compChunkPtr,OO_SINTa compBufAvail,OO_BOOL * pIndependent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506788"></a>

## Oodle_CheckVersion

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1679 · prototype

```
OOFUNC1 OO_BOOL OOFUNC2 Oodle_CheckVersion(OO_U32 oodle_header_version,OO_U32 * pOodleLibVersion OODEFAULT (NULL))
```

Реализация для этой записи пока не установлена.

<a id="sym-1506789"></a>

## Oodle_LogHeader

Source/Runtime/OodleDataCompression/Sdks/2.9.16/include/oodle2.h, строка 1690 · prototype

```
OOFUNC1 void OOFUNC2 Oodle_LogHeader(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506790"></a>

## OpenColorIOWrapper::MakeAnsiString

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 43 · function

```
TUniquePtr<ANSICHAR[]> OpenColorIOWrapper::MakeAnsiString(const TCHAR * Str)
```

AST · строки 43–49

```
45 Объявляет — int32 Num = FPlatformString::ConvertedLength<ANSICHAR>(Str);
46 Объявляет — TUniquePtr<ANSICHAR[]> Ret = MakeUnique<ANSICHAR[]>(Num);
47 Вызывает FMemory::Memcpy(Ret.Get(), StringCast<ANSICHAR>(Str).Get(), Num)
48 Возвращает Ret
```

<a id="sym-1506791"></a>

## OpenColorIOWrapper::GetVersion

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 52 · function

```
const TCHAR * OpenColorIOWrapper::GetVersion()
```

Возвращает результат TEXT с аргументами OCIO_VERSION. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT(OCIO_VERSION)
```

<a id="sym-1506792"></a>

## OpenColorIOWrapper::GetVersionHex

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 57 · function

```
uint32 OpenColorIOWrapper::GetVersionHex()
```

AST · строки 57–60

```
59 Возвращает OCIO_VERSION_HEX
```

<a id="sym-1506793"></a>

## OpenColorIOWrapper::ClearAllCaches

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 62 · function

```
void OpenColorIOWrapper::ClearAllCaches()
```

Передаёт управление OCIO_NAMESPACE::ClearAllCaches без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает OCIO_NAMESPACE::ClearAllCaches()
```

<a id="sym-1506794"></a>

## FOpenColorIOProcessorPimpl::GetOptimizationFlags

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 77 · function

```
OCIO_NAMESPACE::OptimizationFlags FOpenColorIOProcessorPimpl::GetOptimizationFlags()
```

AST · строки 77–83

```
79 Возвращает static_cast<OCIO_NAMESPACE::OptimizationFlags>( OCIO_NAMESPACE::OptimizationFlags::OPTIMIZATION_DEFAULT | OCIO_NAMESPACE::OptimizationFlags::OPTIMIZATION_NO_DYNAMIC_PROPERTIES )
```

<a id="sym-1506795"></a>

## __anon8c0bd7f60111::IsImageFormatSupported

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 94 · function

```
bool __anon8c0bd7f60111::IsImageFormatSupported(const FImageView & InImage)
```

AST · строки 94–106

```
96 Выбор ветви — switch (InImage.Format)
98   Ветка ERawImageFormat::BGRA8
99   Ветка ERawImageFormat::RGBA16
100   Ветка ERawImageFormat::RGBA16F
101   Ветка ERawImageFormat::RGBA32F
102     Возвращает true
103   Ветка default
104     Возвращает false
```

<a id="sym-1506796"></a>

## __anon8c0bd7f60111::GetImageDesc

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 108 · function

```
OCIO_NAMESPACE::PackedImageDesc __anon8c0bd7f60111::GetImageDesc(const FImageView & InImage)
```

AST · строки 108–147

```
110 Объявляет — OCIO_NAMESPACE::ChannelOrdering Ordering = OCIO_NAMESPACE::ChannelOrdering::CHANNEL_ORDERING_RGBA;
111 Объявляет — OCIO_NAMESPACE::BitDepth BitDepth = OCIO_NAMESPACE::BitDepth::BIT_DEPTH_UNKNOWN;
113 Выбор ветви — switch (InImage.Format)
115   Ветка ERawImageFormat::BGRA8
116     Записывает в Ordering значение OCIO_NAMESPACE::CHANNEL_ORDERING_BGRA
117     Записывает в BitDepth значение OCIO_NAMESPACE::BIT_DEPTH_UINT8
118     Выходит из ближайшего цикла или switch — break;
119   Ветка ERawImageFormat::RGBA16
120     Записывает в Ordering значение OCIO_NAMESPACE::CHANNEL_ORDERING_RGBA
121     Записывает в BitDepth значение OCIO_NAMESPACE::BIT_DEPTH_UINT16
122     Выходит из ближайшего цикла или switch — break;
123   Ветка ERawImageFormat::RGBA16F
124     Записывает в Ordering значение OCIO_NAMESPACE::CHANNEL_ORDERING_RGBA
125     Записывает в BitDepth значение OCIO_NAMESPACE::BIT_DEPTH_F16
126     Выходит из ближайшего цикла или switch — break;
127   Ветка ERawImageFormat::RGBA32F
128     Записывает в Ordering значение OCIO_NAMESPACE::CHANNEL_ORDERING_RGBA
129     Записывает в BitDepth значение OCIO_NAMESPACE::BIT_DEPTH_F32
130     Выходит из ближайшего цикла или switch — break;
131   Ветка default
134     Вызывает checkNoEntry()
137 Возвращает OCIO_NAMESPACE::PackedImageDesc( InImage.RawData, static_cast<long>(InImage.GetWidth()), static_cast<long>(InImage.GetHeight()), Ordering, BitDepth, OCIO_NAMESPACE::AutoStride, OCIO_NAMESPACE::AutoStride, OCIO_NAMESPACE::AutoStride )
```

<a id="sym-1506797"></a>

## FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 151 · function

```
FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig()
```

AST · строки 151–153

```
152 Инициализирует — : Pimpl(MakePimpl<FOpenColorIOConfigPimpl, EPimplPtrMode::DeepCopy>())
153 Пустое тело функции.
```

<a id="sym-1506798"></a>

## FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 155 · function

```
FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig(FStringView InFilePath,EAddWorkingColorSpaceOption InOption)
```

AST с фрагментами · строки 155–196

```
156 Инициализирует — : FOpenColorIOWrapperConfig()
158 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig)
159 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
161 Объявляет — using namespace OCIO_NAMESPACE;
163 Объявляет — ConstConfigRcPtr NewConfig = Config::CreateFromFile(StringCast<ANSICHAR>(InFilePath.GetData()).Get());
165 Если (NewConfig != nullptr)
167   Если (InOption == WCS_AsInterchangeSpace)
169     Объявляет — const TUniquePtr<ANSICHAR[]> AnsiWorkingColorSpaceName = OpenColorIOWrapper::MakeAnsiString(OpenColorIOWrapper::GetWorkingColorSpaceName());
170     Объявляет — ConstColorSpaceRcPtr InterchangeCS = NewConfig->getColorSpace(NewConfig->getCanonicalName(OCIO_NAMESPACE::ROLE_INTERCHANGE_SCENE));
173     Если (InterchangeCS != nullptr && NewConfig->getColorSpace(AnsiWorkingColorSpaceName.Get()) == nullptr)
175       Объявляет — ColorSpaceRcPtr WorkingCS = InterchangeCS->createEditableCopy();
176       Вызывает WorkingCS->setName(AnsiWorkingColorSpaceName.Get())
177       Вызывает WorkingCS->setFamily("UE")
178       Вызывает WorkingCS->setDescription("The global engine working color space, as defined in project settings (defaults to sRGB/Rec.709).")
179       Вызывает WorkingCS->clearAliases()
181       Объявляет — ConfigRcPtr NewConfigCopy = NewConfig->createEditableCopy();
182       Вызывает NewConfigCopy->addColorSpace(WorkingCS)
184       Записывает в NewConfig значение NewConfigCopy
187   Иначе
189     Вызывает UE_LOGF(LogOpenColorIOWrapper, Log, "Could not add the working color space since the config does not define \"aces_interchange\".")
193 Записывает в Pimpl->Config значение NewConfig
195 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Error, TEXT("Could not create OCIO configuration file for %s. Error message: %s"), InFilePath.GetData())
```

<a id="sym-1506799"></a>

## FOpenColorIOWrapperConfig::IsValid

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 198 · function

```
bool FOpenColorIOWrapperConfig::IsValid() const
```

Результат определяет оператор != для левого операнда Pimpl->Config и правого операнда nullptr.

AST · строки 198–201

```
200 Возвращает Pimpl->Config != nullptr
```

<a id="sym-1506800"></a>

## FOpenColorIOWrapperConfig::GetNumColorSpaces

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 203 · function

```
int32 FOpenColorIOWrapperConfig::GetNumColorSpaces() const
```

AST · строки 203–211

```
205 Если (IsValid())
207   Возвращает Pimpl->Config->getNumColorSpaces(OCIO_NAMESPACE::SEARCH_REFERENCE_SPACE_ALL, OCIO_NAMESPACE::COLORSPACE_ACTIVE)
210 Возвращает 0
```

<a id="sym-1506801"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 213 · function

```
FString FOpenColorIOWrapperConfig::GetColorSpaceName(int32 Index) const
```

AST · строки 213–223

```
215 Если (IsValid())
217   Объявляет — const char* ColorSpaceName = Pimpl->Config->getColorSpaceNameByIndex(OCIO_NAMESPACE::SEARCH_REFERENCE_SPACE_ALL, OCIO_NAMESPACE::COLORSPACE_ACTIVE, Index);
219   Возвращает StringCast<TCHAR>(ColorSpaceName).Get()
222 Возвращает {}
```

<a id="sym-1506802"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceIndex

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 225 · function

```
int32 FOpenColorIOWrapperConfig::GetColorSpaceIndex(const TCHAR * InColorSpaceName)
```

AST · строки 225–233

```
227 Если (IsValid())
229   Возвращает Pimpl->Config->getIndexForColorSpace(StringCast<ANSICHAR>(InColorSpaceName).Get())
232 Возвращает false
```

<a id="sym-1506803"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceFamilyName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 235 · function

```
FString FOpenColorIOWrapperConfig::GetColorSpaceFamilyName(const TCHAR * InColorSpaceName) const
```

AST · строки 235–248

```
237 Если (IsValid())
239   Объявляет — OCIO_NAMESPACE::ConstColorSpaceRcPtr ColorSpace = Pimpl->Config->getColorSpace(StringCast<ANSICHAR>(InColorSpaceName).Get());
241   Если (ColorSpace != nullptr)
243     Возвращает StringCast<TCHAR>(ColorSpace->getFamily()).Get()
247 Возвращает {}
```

<a id="sym-1506804"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceDescription

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 250 · function

```
FString FOpenColorIOWrapperConfig::GetColorSpaceDescription(const TCHAR * InColorSpaceName) const
```

AST · строки 250–263

```
252 Если (IsValid())
254   Объявляет — OCIO_NAMESPACE::ConstColorSpaceRcPtr ColorSpace = Pimpl->Config->getColorSpace(StringCast<ANSICHAR>(InColorSpaceName).Get());
256   Если (ColorSpace != nullptr)
258     Возвращает StringCast<TCHAR>(ColorSpace->getDescription()).Get()
262 Возвращает {}
```

<a id="sym-1506805"></a>

## FOpenColorIOWrapperConfig::GetNumDisplays

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 265 · function

```
int32 FOpenColorIOWrapperConfig::GetNumDisplays() const
```

AST · строки 265–273

```
267 Если (IsValid())
269   Возвращает Pimpl->Config->getNumDisplays()
272 Возвращает 0
```

<a id="sym-1506806"></a>

## FOpenColorIOWrapperConfig::GetDisplayName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 275 · function

```
FString FOpenColorIOWrapperConfig::GetDisplayName(int32 Index) const
```

AST · строки 275–285

```
277 Если (IsValid())
279   Объявляет — const char* DisplayName = Pimpl->Config->getDisplay(Index);
281   Возвращает StringCast<TCHAR>(DisplayName).Get()
284 Возвращает {}
```

<a id="sym-1506807"></a>

## FOpenColorIOWrapperConfig::GetNumViews

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 287 · function

```
int32 FOpenColorIOWrapperConfig::GetNumViews(const TCHAR * InDisplayName) const
```

AST · строки 287–295

```
289 Если (IsValid())
291   Возвращает Pimpl->Config->getNumViews(StringCast<ANSICHAR>(InDisplayName).Get())
294 Возвращает 0
```

<a id="sym-1506808"></a>

## FOpenColorIOWrapperConfig::GetViewName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 297 · function

```
FString FOpenColorIOWrapperConfig::GetViewName(const TCHAR * InDisplayName,int32 Index) const
```

AST · строки 297–307

```
299 Если (IsValid())
301   Объявляет — const char* ViewName = Pimpl->Config->getView(StringCast<ANSICHAR>(InDisplayName).Get(), Index);
303   Возвращает StringCast<TCHAR>(ViewName).Get()
306 Возвращает {}
```

<a id="sym-1506809"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewTransformName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 309 · function

```
FString FOpenColorIOWrapperConfig::GetDisplayViewTransformName(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

AST · строки 309–319

```
311 Если (IsValid())
313   Объявляет — const char* TransformName = Pimpl->Config->getDisplayViewTransformName(StringCast<ANSICHAR>(InDisplayName).Get(), StringCast<ANSICHAR>(InViewName).Get());
315   Возвращает StringCast<TCHAR>(TransformName).Get()
318 Возвращает {}
```

<a id="sym-1506810"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewDescription

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 321 · function

```
FString FOpenColorIOWrapperConfig::GetDisplayViewDescription(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

AST · строки 321–331

```
323 Если (IsValid())
325   Объявляет — const char* DisplayViewDescription = Pimpl->Config->getDisplayViewDescription(StringCast<ANSICHAR>(InDisplayName).Get(), StringCast<ANSICHAR>(InViewName).Get());
327   Возвращает StringCast<TCHAR>(DisplayViewDescription).Get()
330 Возвращает {}
```

<a id="sym-1506811"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewTransformDescription

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 333 · function

```
FString FOpenColorIOWrapperConfig::GetDisplayViewTransformDescription(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

AST · строки 333–350

```
335 Если (IsValid())
337   Объявляет — const char* TransformName = Pimpl->Config->getDisplayViewTransformName(StringCast<ANSICHAR>(InDisplayName).Get(), StringCast<ANSICHAR>(InViewName).Get());
339   Объявляет — OCIO_NAMESPACE::ConstViewTransformRcPtr ViewTransform = Pimpl->Config->getViewTransform(TransformName);
341   Если (ViewTransform != nullptr)
343     Объявляет — const char* TransformDescription = ViewTransform->getDescription();
345     Возвращает StringCast<TCHAR>(TransformDescription).Get()
349 Возвращает {}
```

<a id="sym-1506812"></a>

## FOpenColorIOWrapperConfig::GetCurrentContextStringVars

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 352 · function

```
TMap<FString,FString> FOpenColorIOWrapperConfig::GetCurrentContextStringVars() const
```

AST · строки 352–373

```
354 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
355 Если (IsValid())
357   Объявляет — TMap<FString, FString> ContextStringVars;
358   Объявляет — OCIO_NAMESPACE::ConstContextRcPtr CurrentContext = Pimpl->Config->getCurrentContext();
360   Цикл — for (int32 Index = 0; Index < CurrentContext->getNumStringVars(); ++Index)
362     Объявляет — const ANSICHAR* Key = CurrentContext->getStringVarNameByIndex(Index);
363     Объявляет — const ANSICHAR* Value = CurrentContext->getStringVarByIndex(Index);
365     Вызывает ContextStringVars.Emplace(FString(Key), FString(Value))
368   Возвращает ContextStringVars
370 Вызывает OCIO_EXCEPTION_HANDLING_CATCH_ERROR()
372 Возвращает {}
```

<a id="sym-1506813"></a>

## FOpenColorIOWrapperConfig::GetCacheID

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 375 · function

```
FString FOpenColorIOWrapperConfig::GetCacheID() const
```

AST · строки 375–385

```
377 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
378 Если (IsValid())
380   Возвращает StringCast<TCHAR>(Pimpl->Config->getCacheID()).Get()
382 Вызывает OCIO_EXCEPTION_HANDLING_CATCH_ERROR()
384 Возвращает {}
```

<a id="sym-1506814"></a>

## FOpenColorIOWrapperConfig::GetDebugString

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 387 · function

```
FString FOpenColorIOWrapperConfig::GetDebugString() const
```

AST · строки 387–438

```
389 Объявляет — TStringBuilder<1024> DebugStringBuilder;
391 Если (IsValid())
393   Объявляет — const OCIO_NAMESPACE::ConstConfigRcPtr& Config = Pimpl->Config;
394   Если (Config->getNumColorSpaces() > 0)
396     Вызывает DebugStringBuilder.Append(TEXT("** ColorSpaces **\n"))
398     Объявляет — const int32 NumCS = Config->getNumColorSpaces( OCIO_NAMESPACE::SEARCH_REFERENCE_SPACE_ALL, // Iterate over scene & display color spaces. OCIO_NAMESPACE::COLORSPACE_ALL);
402     Цикл — for (int32 IndexCS = 0; IndexCS < NumCS; ++IndexCS)
404       Объявляет — OCIO_NAMESPACE::ConstColorSpaceRcPtr cs = Config->getColorSpace(Config->getColorSpaceNameByIndex( OCIO_NAMESPACE::SEARCH_REFERENCE_SPACE_ALL, OCIO_NAMESPACE::COLORSPACE_ALL, IndexCS));
409       Вызывает DebugStringBuilder.Append(cs->getName())
410       Вызывает DebugStringBuilder.Append(TEXT("\n"))
413     Вызывает DebugStringBuilder.Append(TEXT("** (Display, View) pairs **\n"))
415     Цикл — for (int32 IndexDisplay = 0; IndexDisplay < Config->getNumDisplaysAll(); ++IndexDisplay)
417       Объявляет — const ANSICHAR* DisplayName = Config->getDisplayAll(IndexDisplay);
420       Объявляет — int32 NumViews = Config->getNumViews(DisplayName);
421       Цикл — for (int IndexView = 0; IndexView < NumViews; ++IndexView)
423         Объявляет — const ANSICHAR* ViewName = Config->getView( DisplayName, IndexView);
427         Вызывает DebugStringBuilder.Append(TEXT("("))
428         Вызывает DebugStringBuilder.Append(DisplayName)
429         Вызывает DebugStringBuilder.Append(TEXT(", "))
430         Вызывает DebugStringBuilder.Append(ViewName)
431         Вызывает DebugStringBuilder.Append(TEXT(")\n"))
437 Возвращает DebugStringBuilder.ToString()
```

<a id="sym-1506815"></a>

## FOpenColorIOWrapperConfig::GetBuiltInConfigNames

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 440 · function

```
TMap<FString,FString> FOpenColorIOWrapperConfig::GetBuiltInConfigNames(bool bRecommendedOnly,bool bShortenUIName) const
```

AST · строки 440–468

```
442 Объявляет — TMap<FString, FString> Names;
444 Объявляет — const OCIO_NAMESPACE::BuiltinConfigRegistry& Registry = OCIO_NAMESPACE::BuiltinConfigRegistry::Get();
445 Объявляет — const int32 NumBuiltIns = Registry.getNumBuiltinConfigs();
446 Вызывает Names.Reserve(NumBuiltIns)
448 Цикл — for (size_t Index = 0; Index < NumBuiltIns; ++Index)
450   Если (bRecommendedOnly && !Registry.isBuiltinConfigRecommended(Index))
452     Переходит к следующей итерации — continue;
455   Объявляет — const ANSICHAR* Name = Registry.getBuiltinConfigName(Index);
456   Объявляет — FString UIName = Registry.getBuiltinConfigUIName(Index);
458   Если (bShortenUIName)
460     Вызывает UIName.RemoveFromStart(TEXT("Academy Color Encoding System - "))
463   Вызывает Names.Emplace(Name, MoveTemp(UIName))
467 Возвращает Names
```

<a id="sym-1506816"></a>

## FOpenColorIOWrapperConfig::ResolveConfigPath

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 470 · function

```
FString FOpenColorIOWrapperConfig::ResolveConfigPath(const TCHAR * InOriginalPath)
```

AST · строки 470–473

```
472 Возвращает OCIO_NAMESPACE::ResolveConfigPath(TCHAR_TO_ANSI(InOriginalPath))
```

<a id="sym-1506817"></a>

## FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 476 · function

```
FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig()
```

AST с фрагментами · строки 476–500

```
477 Инициализирует — : FOpenColorIOWrapperConfig()
479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperConfig::CreateWorkingColorSpaceToInterchangeConfig)
480 Объявляет — using namespace OCIO_NAMESPACE;
481 Объявляет — using namespace UE::Color;
483 Объявляет — ConfigRcPtr StudioConfig = Config::CreateFromBuiltinConfig("studio-config-v1.0.0_aces-v1.3_ocio-v2.1")->createEditableCopy();
485 Объявляет — ColorSpaceRcPtr WCS = ColorSpace::Create();
486 Вызывает WCS->setName(StringCast<ANSICHAR>(OpenColorIOWrapper::GetWorkingColorSpaceName()).Get())
487 Вызывает WCS->setBitDepth(BIT_DEPTH_F32)
488 Вызывает WCS->setEncoding("scene-linear")
490 Объявляет — const FMatrix44d TransformMat = Transpose<double>(FColorSpaceTransform(FColorSpace::GetWorking(), FColorSpace(EColorSpace::ACESAP0)));
491 Объявляет — MatrixTransformRcPtr MatrixTransform = MatrixTransform::Create();
492 Вызывает MatrixTransform->setMatrix(&TransformMat.M[0][0])
493 Вызывает WCS->setTransform(MatrixTransform, COLORSPACE_DIR_TO_REFERENCE)
495 Вызывает StudioConfig->addColorSpace(WCS)
497 Записывает в Pimpl->Config значение StudioConfig
499 Вызывает check(IsValid())
```

<a id="sym-1506818"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 502 · function

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor()
```

AST · строки 502–504

```
503 Инициализирует — : Pimpl(MakePimpl<FOpenColorIOProcessorPimpl, EPimplPtrMode::DeepCopy>())
504 Пустое тело функции.
```

<a id="sym-1506819"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 506 · function

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InSourceColorSpace,FStringView InDestinationColorSpace,const TMap<FString,FString> & InContextKeyValues)
```

AST · строки 506–557

```
511 Инициализирует — : Pimpl(MakePimpl<FOpenColorIOProcessorPimpl, EPimplPtrMode::DeepCopy>())
513 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
514 Если (InConfig != nullptr && InConfig->IsValid())
516   Объявляет — const OCIO_NAMESPACE::ConstConfigRcPtr& Config = InConfig->Pimpl->Config;
517   Объявляет — OCIO_NAMESPACE::ContextRcPtr Context = Config->getCurrentContext()->createEditableCopy();
519   Перебор — for (const TPair<FString, FString>& KeyValue : InContextKeyValues)
521     Вызывает Context->setStringVar(TCHAR_TO_ANSI(*KeyValue.Key), TCHAR_TO_ANSI(*KeyValue.Value))
524   Объявляет — const TCHAR* WCSColorSpaceName = OpenColorIOWrapper::GetWorkingColorSpaceName();
525   Объявляет — const TUniquePtr<ANSICHAR[]> AnsiWorkingColorSpaceName = OpenColorIOWrapper::MakeAnsiString(WCSColorSpaceName);
527   Если (InSourceColorSpace == WCSColorSpaceName)
529     Записывает в Pimpl->Processor значение OCIO_NAMESPACE::Config::GetProcessorFromConfigs( Context, IOpenColorIOWrapperModule::Get().GetEngineBuiltInConfig().Pimpl->Config, AnsiWorkingColorSpaceName.Get(), Context, Config, StringCast<ANSICHAR>(InDestinationColorSpace.GetData()).Get())
537   Иначе
537     Если (InDestinationColorSpace == WCSColorSpaceName)
539       Записывает в Pimpl->Processor значение OCIO_NAMESPACE::Config::GetProcessorFromConfigs( Context, Config, StringCast<ANSICHAR>(InSourceColorSpace.GetData()).Get(), Context, IOpenColorIOWrapperModule::Get().GetEngineBuiltInConfig().Pimpl->Config, AnsiWorkingColorSpaceName.Get())
547     Иначе
549       Записывает в Pimpl->Processor значение Config->getProcessor( Context, StringCast<ANSICHAR>(InSourceColorSpace.GetData()).Get(), StringCast<ANSICHAR>(InDestinationColorSpace.GetData()).Get() )
556 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Log, TEXT("Failed to create processor for [%s, %s]. Error message: %s"), InSourceColorSpace.GetData(), InDestinationColorSpace.GetData())
```

<a id="sym-1506820"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 559 · function

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InSourceColorSpace,FStringView InDisplay,FStringView InView,bool bInverseDirection,const TMap<FString,FString> & InContextKeyValues)
```

AST · строки 559–606

```
566 Инициализирует — : Pimpl(MakePimpl<FOpenColorIOProcessorPimpl, EPimplPtrMode::DeepCopy>())
568 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
569 Если (InConfig != nullptr && InConfig->IsValid())
571   Объявляет — const OCIO_NAMESPACE::ConstConfigRcPtr& Config = InConfig->Pimpl->Config;
572   Объявляет — OCIO_NAMESPACE::ContextRcPtr Context = Config->getCurrentContext()->createEditableCopy();
574   Перебор — for (const TPair<FString, FString>& KeyValue : InContextKeyValues)
576     Вызывает Context->setStringVar(TCHAR_TO_ANSI(*KeyValue.Key), TCHAR_TO_ANSI(*KeyValue.Value))
579   Объявляет — const TCHAR* WCSColorSpaceName = OpenColorIOWrapper::GetWorkingColorSpaceName();
580   Объявляет — const TUniquePtr<ANSICHAR[]> AnsiWorkingColorSpaceName = OpenColorIOWrapper::MakeAnsiString(WCSColorSpaceName);
582   Если (InSourceColorSpace == WCSColorSpaceName)
584     Записывает в Pimpl->Processor значение OCIO_NAMESPACE::Config::GetProcessorFromConfigs( Context, IOpenColorIOWrapperModule::Get().GetEngineBuiltInConfig().Pimpl->Config, AnsiWorkingColorSpaceName.Get(), Context, Config, StringCast<ANSICHAR>(InDisplay.GetData()).Get(), StringCast<ANSICHAR>(InView.GetData()).Get(), static_cast<OCIO_NAMESPACE::TransformDirection>(bInverseDirection))
594   Иначе
596     Записывает в Pimpl->Processor значение Config->getProcessor( Context, StringCast<ANSICHAR>(InSourceColorSpace.GetData()).Get(), StringCast<ANSICHAR>(InDisplay.GetData()).Get(), StringCast<ANSICHAR>(InView.GetData()).Get(), static_cast<OCIO_NAMESPACE::TransformDirection>(bInverseDirection) )
605 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Log, TEXT("Failed to create processor for [%s, %s, %s, %s]. Error message: %s"), InSourceColorSpace.GetData(), InDisplay.GetData(), InView.GetData(), (bInverseDirection ? TEXT("Inverse") : TEXT("Forward")))
```

<a id="sym-1506821"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 608 · function

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InNamedTransform,bool bInverseDirection,const TMap<FString,FString> & InContextKeyValues)
```

AST · строки 608–629

```
609 Инициализирует — : Pimpl(MakePimpl<FOpenColorIOProcessorPimpl, EPimplPtrMode::DeepCopy>())
611 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
612 Если (InConfig != nullptr && InConfig->IsValid())
614   Объявляет — const OCIO_NAMESPACE::ConstConfigRcPtr& Config = InConfig->Pimpl->Config;
615   Объявляет — OCIO_NAMESPACE::ContextRcPtr Context = Config->getCurrentContext()->createEditableCopy();
617   Перебор — for (const TPair<FString, FString>& KeyValue : InContextKeyValues)
619     Вызывает Context->setStringVar(TCHAR_TO_ANSI(*KeyValue.Key), TCHAR_TO_ANSI(*KeyValue.Value))
622   Записывает в Pimpl->Processor значение Config->getProcessor( Context, StringCast<ANSICHAR>(InNamedTransform.GetData()).Get(), static_cast<OCIO_NAMESPACE::TransformDirection>(bInverseDirection) )
628 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Log, TEXT("Failed to create processor for [%s]. Error message: %s"), InNamedTransform.GetData())
```

<a id="sym-1506822"></a>

## FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 631 · function

```
FOpenColorIOWrapperProcessor FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(const FOpenColorIOWrapperSourceColorSettings & InColorSettings)
```

AST · строки 631–990

```
633 Объявляет — FOpenColorIOWrapperConfig& BuiltInConfig = IOpenColorIOWrapperModule::Get().GetEngineBuiltInConfig();
635 Объявляет — const FString TransformName = GetTransformToWorkingColorSpaceName(InColorSettings);
637 Объявляет — using namespace OCIO_NAMESPACE;
638 Объявляет — using namespace UE::Color;
640 Объявляет — static FCriticalSection BuiltInConfigCriticalSection;
641 Объявляет — FScopeLock Lock(&BuiltInConfigCriticalSection);
643 Если (BuiltInConfig.Pimpl->Config->getNamedTransform(StringCast<ANSICHAR>(*TransformName).Get()) == nullptr)
645   Объявляет — GroupTransformRcPtr TransformToWCS = GroupTransform::Create();
646   Объявляет — NamedTransformRcPtr ParentTransform = NamedTransform::Create();
647   Вызывает ParentTransform->setName(StringCast<ANSICHAR>(*TransformName).Get())
649   Выбор ветви — switch (InColorSettings.EncodingOverride)
651     Ветка EEncoding::None
652     Ветка EEncoding::Linear
653       Вызывает ParentTransform->setEncoding("scene-linear")
654       Выходит из ближайшего цикла или switch — break;
655     Ветка EEncoding::sRGB
657       Объявляет — ExponentWithLinearTransformRcPtr ChildTransform = ExponentWithLinearTransform::Create();
658       Вызывает ChildTransform->setGamma({ 2.4, 2.4, 2.4, 1.0 })
659       Вызывает ChildTransform->setOffset({ 0.055, 0.055, 0.055, 0.0 })
661       Вызывает TransformToWCS->appendTransform(ChildTransform)
662       Вызывает ParentTransform->setEncoding("sdr-video")
664       Выходит из ближайшего цикла или switch — break;
665     Ветка EEncoding::ST2084
671       Объявляет — BuiltinTransformRcPtr ChildTransform = BuiltinTransform::Create();
672       Вызывает ChildTransform->setStyle("CURVE - ST-2084_to_LINEAR")
673       Вызывает TransformToWCS->appendTransform(ChildTransform)
675       Объявляет — MatrixTransformRcPtr RescaleTransform = MatrixTransform::Create();
676       Объявляет — FMatrix44d ScaleMatrix = FMatrix44d::Identity.ApplyScale(100.0);
677       Вызывает RescaleTransform->setMatrix(&ScaleMatrix.M[0][0])
679       Вызывает TransformToWCS->appendTransform(RescaleTransform)
680       Вызывает ParentTransform->setEncoding("hdr-video")
682       Выходит из ближайшего цикла или switch — break;
683     Ветка EEncoding::Gamma22
685       Объявляет — ExponentTransformRcPtr ChildTransform = ExponentTransform::Create();
686       Вызывает ChildTransform->setValue({ 2.2, 2.2, 2.2, 1.0 })
687       Вызывает ChildTransform->setNegativeStyle(NEGATIVE_PASS_THRU)
689       Вызывает TransformToWCS->appendTransform(ChildTransform)
690       Вызывает ParentTransform->setEncoding("sdr-video")
692       Выходит из ближайшего цикла или switch — break;
693     Ветка EEncoding::BT1886
695       Объявляет — ExponentTransformRcPtr ChildTransform = ExponentTransform::Create();
696       Вызывает ChildTransform->setValue({ 2.4, 2.4, 2.4, 1.0 })
697       Вызывает ChildTransform->setNegativeStyle(NEGATIVE_PASS_THRU)
699       Вызывает TransformToWCS->appendTransform(ChildTransform)
700       Вызывает ParentTransform->setEncoding("sdr-video")
702       Выходит из ближайшего цикла или switch — break;
703     Ветка EEncoding::Gamma26
705       Объявляет — ExponentTransformRcPtr ChildTransform = ExponentTransform::Create();
706       Вызывает ChildTransform->setValue({ 2.6, 2.6, 2.6, 1.0 })
707       Вызывает ChildTransform->setNegativeStyle(NEGATIVE_PASS_THRU)
709       Вызывает TransformToWCS->appendTransform(ChildTransform)
710       Вызывает ParentTransform->setEncoding("sdr-video")
712       Выходит из ближайшего цикла или switch — break;
713     Ветка EEncoding::Cineon
715       Объявляет — const double BlackOffset = FGenericPlatformMath::Pow(10.0, (95.0 - 685.0) / 300.0);
716       Объявляет — const double LinSideSlope = 1.0 - BlackOffset;
717       Объявляет — const double LinSideOffset = BlackOffset;
718       Объявляет — static constexpr double LogSideSlope = 300.0 / 1023.0;
719       Объявляет — static constexpr double LogSideOffset = 685.0 / 1023.0;
720       Объявляет — static constexpr double Base = 10.;
722       Объявляет — LogAffineTransformRcPtr ChildTransform = LogAffineTransform::Create();
723       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
724       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
725       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
726       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
727       Вызывает ChildTransform->setBase(Base)
728       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
730       Вызывает TransformToWCS->appendTransform(ChildTransform)
731       Вызывает ParentTransform->setEncoding("log")
733       Выходит из ближайшего цикла или switch — break;
734     Ветка EEncoding::REDLog
736       Объявляет — const double BlackOffset = FGenericPlatformMath::Pow(10.0, (0.0 - 1023.0) / 511.0);
737       Объявляет — const double LinSideSlope = 1.0 - BlackOffset;
738       Объявляет — const double LinSideOffset = BlackOffset;
739       Объявляет — static constexpr double LogSideSlope = 511.0 / 1023.0;
740       Объявляет — static constexpr double LogSideOffset = 1.0;
741       Объявляет — static constexpr double Base = 10.;
743       Объявляет — LogAffineTransformRcPtr ChildTransform = LogAffineTransform::Create();
744       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
745       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
746       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
747       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
748       Вызывает ChildTransform->setBase(Base)
749       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
751       Вызывает TransformToWCS->appendTransform(ChildTransform)
752       Вызывает ParentTransform->setEncoding("log")
754       Выходит из ближайшего цикла или switch — break;
755     Ветка EEncoding::REDLog3G10
757       Объявляет — static constexpr double LinSideSlope = 155.975327;
758       Объявляет — static constexpr double LinSideOffset = 0.01 * LinSideSlope + 1.0;
759       Объявляет — static constexpr double LogSideSlope = 0.224282;
760       Объявляет — static constexpr double LogSideOffset = 0.0;
761       Объявляет — static constexpr double LinSideBreak = -0.01;
762       Объявляет — static constexpr double Base = 10.;
764       Объявляет — LogCameraTransformRcPtr ChildTransform = LogCameraTransform::Create({ LinSideBreak, LinSideBreak,LinSideBreak });
765       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
766       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
767       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
768       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
769       Вызывает ChildTransform->setBase(Base)
770       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
772       Вызывает TransformToWCS->appendTransform(ChildTransform)
773       Вызывает ParentTransform->setEncoding("log")
775       Выходит из ближайшего цикла или switch — break;
776     Ветка EEncoding::SLog1
778       Объявляет — static constexpr double LinSideSlope = 1.0 / 0.9;
779       Объявляет — static constexpr double LinSideOffset = 0.037584;
780       Объявляет — static constexpr double LogSideSlope = 0.432699 * 219.0 * 4.0 / 1023.0;
781       Объявляет — static constexpr double LogSideOffset = ((0.616596 + 0.03) * 219.0 + 16.0) * 4.0 / 1023.0;
782       Объявляет — static constexpr double Base = 10.;
784       Объявляет — LogAffineTransformRcPtr ChildTransform = LogAffineTransform::Create();
785       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
786       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
787       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
788       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
789       Вызывает ChildTransform->setBase(Base)
790       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
792       Вызывает TransformToWCS->appendTransform(ChildTransform)
793       Вызывает ParentTransform->setEncoding("log")
795       Выходит из ближайшего цикла или switch — break;
796     Ветка EEncoding::SLog2
798       Объявляет — static constexpr double LinSideSlope = 155.0 / 197.1;
799       Объявляет — static constexpr double LinSideOffset = 0.037584;
800       Объявляет — static constexpr double LogSideSlope = 876.0 * 0.432699 / 1023.0;
801       Объявляет — static constexpr double LogSideOffset = (64.0 + 876.0 * 0.646596) / 1023.0;
802       Объявляет — static constexpr double LinSideBreak = 0.0;
803       Объявляет — static constexpr double LinearSlope = 876.0 * (3.53881278538813f / 0.9) / 1023.0;
804       Объявляет — static constexpr double Base = 10.;
806       Объявляет — LogCameraTransformRcPtr ChildTransform = LogCameraTransform::Create({ LinSideBreak, LinSideBreak,LinSideBreak });
807       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
808       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
809       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
810       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
811       Вызывает ChildTransform->setLinearSlopeValue({ LinearSlope, LinearSlope, LinearSlope })
812       Вызывает ChildTransform->setBase(Base)
813       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
815       Вызывает TransformToWCS->appendTransform(ChildTransform)
816       Вызывает ParentTransform->setEncoding("log")
818       Выходит из ближайшего цикла или switch — break;
819     Ветка EEncoding::SLog3
821       Объявляет — static constexpr double LinSideSlope = 5.26315789473684;
822       Объявляет — static constexpr double LinSideOffset = 0.0526315789473684;
823       Объявляет — static constexpr double LogSideSlope = 0.255620723362659;
824       Объявляет — static constexpr double LogSideOffset = 0.410557184750733;
825       Объявляет — static constexpr double LinSideBreak = 0.01125;
826       Объявляет — static constexpr double LinearSlope = 6.62194371177582;
827       Объявляет — static constexpr double Base = 10.;
829       Объявляет — LogCameraTransformRcPtr ChildTransform = LogCameraTransform::Create({ LinSideBreak, LinSideBreak,LinSideBreak });
830       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
831       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
832       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
833       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
834       Вызывает ChildTransform->setLinearSlopeValue({ LinearSlope, LinearSlope, LinearSlope })
835       Вызывает ChildTransform->setBase(Base)
836       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
838       Вызывает TransformToWCS->appendTransform(ChildTransform)
839       Вызывает ParentTransform->setEncoding("log")
841       Выходит из ближайшего цикла или switch — break;
842     Ветка EEncoding::AlexaV3LogC
844       Объявляет — static constexpr double LinSideSlope = 5.55555555555556;
845       Объявляет — static constexpr double LinSideOffset = 0.0522722750251688;
846       Объявляет — static constexpr double LogSideSlope = 0.247189638318671;
847       Объявляет — static constexpr double LogSideOffset = 0.385536998692443;
848       Объявляет — static constexpr double LinSideBreak = 0.0105909904954696;
849       Объявляет — static constexpr double Base = 10.;
851       Объявляет — LogCameraTransformRcPtr ChildTransform = LogCameraTransform::Create({ LinSideBreak, LinSideBreak,LinSideBreak });
852       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
853       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
854       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
855       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
856       Вызывает ChildTransform->setBase(Base)
857       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
859       Вызывает TransformToWCS->appendTransform(ChildTransform)
860       Вызывает ParentTransform->setEncoding("log")
862       Выходит из ближайшего цикла или switch — break;
863     Ветка EEncoding::CanonLog
865       Объявляет — static constexpr double LinSideSlope = 10.1596;
866       Объявляет — static constexpr double LinSideOffset = 1.0;
867       Объявляет — static constexpr double LogSideSlope = 0.529136;
868       Объявляет — static constexpr double LogSideOffset = 0.0730597;
869       Объявляет — static constexpr double LinSideBreak = 0.0;
870       Объявляет — static constexpr double Base = 10.;
872       Объявляет — LogAffineTransformRcPtr ChildTransform = LogAffineTransform::Create();
873       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
874       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
875       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
876       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
877       Вызывает ChildTransform->setBase(Base)
878       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
880       Вызывает TransformToWCS->appendTransform(ChildTransform)
881       Вызывает ParentTransform->setEncoding("log")
883       Выходит из ближайшего цикла или switch — break;
884     Ветка EEncoding::ProTune
886       Объявляет — static constexpr double LinSideSlope = 112.0;
887       Объявляет — static constexpr double LinSideOffset = 1.0f;
888       Объявляет — const double LogSideSlope = 1.0 / FGenericPlatformMath::Loge(113.0);
890       Объявляет — LogAffineTransformRcPtr ChildTransform = LogAffineTransform::Create();
891       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
892       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
893       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
894       Вызывает ChildTransform->setBase(UE_DOUBLE_EULERS_NUMBER)
895       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
897       Вызывает TransformToWCS->appendTransform(ChildTransform)
898       Вызывает ParentTransform->setEncoding("log")
900       Выходит из ближайшего цикла или switch — break;
901     Ветка EEncoding::VLog
903       Объявляет — static constexpr double LinSideSlope = 1.0;
904       Объявляет — static constexpr double LinSideOffset = 0.00873;
905       Объявляет — static constexpr double LogSideSlope = 0.241514;
906       Объявляет — static constexpr double LogSideOffset = 0.598206;
907       Объявляет — static constexpr double LinSideBreak = 0.01;
908       Объявляет — static constexpr double Base = 10.;
912       Объявляет — LogCameraTransformRcPtr ChildTransform = LogCameraTransform::Create({ LinSideBreak, LinSideBreak,LinSideBreak });
913       Вызывает ChildTransform->setLinSideSlopeValue({ LinSideSlope, LinSideSlope,LinSideSlope })
914       Вызывает ChildTransform->setLinSideOffsetValue({ LinSideOffset, LinSideOffset,LinSideOffset })
915       Вызывает ChildTransform->setLogSideSlopeValue({ LogSideSlope, LogSideSlope, LogSideSlope })
916       Вызывает ChildTransform->setLogSideOffsetValue({ LogSideOffset, LogSideOffset, LogSideOffset })
918       Вызывает ChildTransform->setBase(Base)
919       Вызывает ChildTransform->setDirection(TRANSFORM_DIR_INVERSE)
921       Вызывает TransformToWCS->appendTransform(ChildTransform)
922       Вызывает ParentTransform->setEncoding("log")
924       Выходит из ближайшего цикла или switch — break;
925     Ветка EEncoding::HLG
932       Объявляет — BuiltinTransformRcPtr ChildTransform = BuiltinTransform::Create();
933       Вызывает ChildTransform->setStyle("CURVE - HLG-OETF-INVERSE")
934       Вызывает TransformToWCS->appendTransform(ChildTransform)
936       Объявляет — MatrixTransformRcPtr MatrixTransform = MatrixTransform::Create();
937       Объявляет — FMatrix44d ScaleMat = FMatrix44d::Identity * (1.0 / 3.0);
938       Записывает в ScaleMat.M[3][3] значение 1.0
939       Вызывает MatrixTransform->setMatrix(&ScaleMat.M[0][0])
940       Вызывает TransformToWCS->appendTransform(MatrixTransform)
941       Вызывает ParentTransform->setEncoding("hdr-video")
943       Выходит из ближайшего цикла или switch — break;
945     Ветка default
946       Вызывает checkNoEntry()
947       Выходит из ближайшего цикла или switch — break;
950   Объявляет — TOptional<FColorSpace> SourceColorSpace;
952   Если (InColorSettings.ColorSpaceOverride.IsSet())
954     Объявляет — const TStaticArray<FVector2d, 4>& SourceChromaticities = InColorSettings.ColorSpaceOverride.GetValue();
955     Записывает в SourceColorSpace значение FColorSpace( SourceChromaticities[0], SourceChromaticities[1], SourceChromaticities[2], SourceChromaticities[3] )
962   Иначе
962     Если (InColorSettings.ColorSpace != EColorSpace::None)
964       Записывает в SourceColorSpace значение FColorSpace(InColorSettings.ColorSpace)
967   Если (SourceColorSpace.IsSet())
969     Если (!SourceColorSpace.GetValue().Equals(FColorSpace::GetWorking()))
971       Объявляет — const EChromaticAdaptationMethod ChromaticAdaptation = static_cast<EChromaticAdaptationMethod>(InColorSettings.ChromaticAdaptationMethod);
972       Объявляет — const FMatrix44d ToWorkingMat = Transpose<double>(FColorSpaceTransform(SourceColorSpace.GetValue(), FColorSpace::GetWorking(), ChromaticAdaptation));
973       Объявляет — MatrixTransformRcPtr MatrixTransform = MatrixTransform::Create();
974       Вызывает MatrixTransform->setMatrix(&ToWorkingMat.M[0][0])
976       Вызывает TransformToWCS->appendTransform(MatrixTransform)
980   Вызывает ParentTransform->setTransform(TransformToWCS, TRANSFORM_DIR_FORWARD)
983   Объявляет — ConstConfigRcPtr& CurrentConfig = BuiltInConfig.Pimpl->Config;
984   Объявляет — ConfigRcPtr NewConfig = CurrentConfig->createEditableCopy();
985   Вызывает NewConfig->addNamedTransform(ParentTransform)
986   Записывает в CurrentConfig значение NewConfig
989 Возвращает FOpenColorIOWrapperProcessor(&BuiltInConfig, TransformName)
```

<a id="sym-1506823"></a>

## FOpenColorIOWrapperProcessor::IsValid

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 992 · function

```
bool FOpenColorIOWrapperProcessor::IsValid() const
```

Результат определяет оператор != для левого операнда Pimpl->Processor и правого операнда nullptr.

AST · строки 992–995

```
994 Возвращает Pimpl->Processor != nullptr
```

<a id="sym-1506824"></a>

## FOpenColorIOWrapperProcessor::GetCacheID

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 997 · function

```
FString FOpenColorIOWrapperProcessor::GetCacheID() const
```

AST с фрагментами · строки 997–1007

```
999 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1000 Если (IsValid())
1002   Возвращает StringCast<TCHAR>(Pimpl->Processor->getCacheID()).Get()
1004 Вызывает OCIO_EXCEPTION_HANDLING_CATCH_ERROR()
1006 Возвращает {}
```

<a id="sym-1506825"></a>

## FOpenColorIOWrapperProcessor::GetTransformToWorkingColorSpaceName

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1009 · function

```
FString FOpenColorIOWrapperProcessor::GetTransformToWorkingColorSpaceName(const FOpenColorIOWrapperSourceColorSettings & InSourceColorSettings)
```

AST · строки 1009–1025

```
1011 Объявляет — const uint32 SettingsId = (uint32)InSourceColorSettings.EncodingOverride | (uint32)InSourceColorSettings.ColorSpace << 8u | (uint32)InSourceColorSettings.ChromaticAdaptationMethod << 16u;
1012 Объявляет — FString TransformName = FString::Printf(TEXT("UE_%u"), SettingsId);
1014 Если (InSourceColorSettings.ColorSpaceOverride.IsSet())
1016   Объявляет — uint32 SrcChromaticityHash = 0;
1017   Обновляет SrcChromaticityHash операцией ^= с GetTypeHash(InSourceColorSettings.ColorSpaceOverride.GetValue()[0])
1018   Обновляет SrcChromaticityHash операцией ^= с GetTypeHash(InSourceColorSettings.ColorSpaceOverride.GetValue()[1])
1019   Обновляет SrcChromaticityHash операцией ^= с GetTypeHash(InSourceColorSettings.ColorSpaceOverride.GetValue()[2])
1020   Обновляет SrcChromaticityHash операцией ^= с GetTypeHash(InSourceColorSettings.ColorSpaceOverride.GetValue()[3])
1021   Обновляет TransformName операцией += с FString::Printf(TEXT("_%u"), SrcChromaticityHash)
1024 Возвращает TransformName
```

<a id="sym-1506826"></a>

## FOpenColorIOWrapperProcessor::TransformColor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1027 · function

```
bool FOpenColorIOWrapperProcessor::TransformColor(FLinearColor & InOutColor) const
```

AST · строки 1027–1043

```
1029 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperProcessor::TransformColor)
1030 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1032 Если (IsValid())
1035   Объявляет — OCIO_NAMESPACE::ConstCPUProcessorRcPtr CPUProcessor = Pimpl->Processor->getDefaultCPUProcessor();
1036   Вызывает CPUProcessor->applyRGBA(&InOutColor.R)
1038   Возвращает true
1040 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Error, TEXT("Failed to transform color. Error message: %s"))
1042 Возвращает false
```

<a id="sym-1506827"></a>

## FOpenColorIOWrapperProcessor::TransformImage

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1045 · function

```
bool FOpenColorIOWrapperProcessor::TransformImage(const FImageView & InOutImage) const
```

AST · строки 1045–1082

```
1047 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperProcessor::TransformImage)
1048 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1049 Объявляет — using namespace OCIO_NAMESPACE;
1051 Если (IsValid())
1053   Если (IsImageFormatSupported(InOutImage))
1055     Объявляет — const BitDepth BitDepth = GetImageDesc(InOutImage).getBitDepth();
1058     Объявляет — ConstCPUProcessorRcPtr CPUProcessor = Pimpl->Processor->getOptimizedCPUProcessor(BitDepth, BitDepth, OPTIMIZATION_DEFAULT);
1061     Если (!CPUProcessor->isNoOp())
1063       Вызывает FImageCore::ImageParallelFor(TEXT("FOpenColorIOWrapperProcessor.TransformImage.PF"), InOutImage, [&](FImageView& ImagePart,int64 RowY) { OCIO_NAMESPACE::PackedImageDesc ImagePartDesc = GetImageDesc(ImagePart); // Apply the main color transformation CPUProcessor->apply(ImagePartDesc); })
1072     Возвращает true
1074   Иначе
1076     Вызывает UE_LOGF(LogOpenColorIOWrapper, Warning, "Unsupported texture format.")
1079 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Error, TEXT("Failed to transform image. Error message: %s"))
1081 Возвращает false
```

<a id="sym-1506828"></a>

## FOpenColorIOWrapperProcessor::TransformImage::__anon8c0bd7f60202

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1064 · function

```
FOpenColorIOWrapperProcessor::TransformImage::__anon8c0bd7f60202(FImageView& ImagePart,int64 RowY)
```

Лямбда AST · строки 1064–1069

```
1063 Захват лямбды — [&]
1065 Объявляет — OCIO_NAMESPACE::PackedImageDesc ImagePartDesc = GetImageDesc(ImagePart);
1068 Вызывает CPUProcessor->apply(ImagePartDesc)
```

<a id="sym-1506829"></a>

## FOpenColorIOWrapperProcessor::TransformImage

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1084 · function

```
bool FOpenColorIOWrapperProcessor::TransformImage(const FImageView & SrcImage,const FImageView & DestImage) const
```

AST · строки 1084–1113

```
1086 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperProcessor::TransformImage)
1087 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1088 Объявляет — using namespace OCIO_NAMESPACE;
1090 Если (IsValid())
1092   Если (IsImageFormatSupported(SrcImage) && IsImageFormatSupported(DestImage))
1094     Объявляет — PackedImageDesc SrcImageDesc = GetImageDesc(SrcImage);
1095     Объявляет — PackedImageDesc DestImageDesc = GetImageDesc(DestImage);
1096     Объявляет — BitDepth SrcBitDepth = SrcImageDesc.getBitDepth();
1097     Объявляет — BitDepth DestBitDepth = DestImageDesc.getBitDepth();
1100     Объявляет — ConstCPUProcessorRcPtr CPUProcessor = Pimpl->Processor->getOptimizedCPUProcessor(SrcBitDepth, DestBitDepth, OPTIMIZATION_DEFAULT);
1101     Вызывает CPUProcessor->apply(SrcImageDesc, DestImageDesc)
1103     Возвращает true
1105   Иначе
1107     Вызывает UE_LOGF(LogOpenColorIOWrapper, Warning, "Unsupported texture format(s).")
1110 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Error, TEXT("Failed to transform image. Error message: %s"))
1112 Возвращает false
```

<a id="sym-1506830"></a>

## FOpenColorIOWrapperGPUProcessor::FOpenColorIOWrapperGPUProcessor

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1117 · function

```
FOpenColorIOWrapperGPUProcessor::FOpenColorIOWrapperGPUProcessor(FOpenColorIOWrapperProcessor InProcessor,bool bUseLegacy)
```

AST · строки 1117–1151

```
1118 Инициализирует — : ParentProcessor(MoveTemp(InProcessor)) , GPUPimpl(MakePimpl<FOpenColorIOGPUProcessorPimpl, EPimplPtrMode::DeepCopy>())
1121 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FOpenColorIOWrapperGPUProcessor::FOpenColorIOWrapperGPUProcessor)
1122 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1123 Объявляет — using namespace OCIO_NAMESPACE;
1125 Если (ParentProcessor.IsValid())
1127   Объявляет — GpuShaderDescRcPtr ShaderDescription = GpuShaderDesc::CreateShaderDesc();
1128   Вызывает ShaderDescription->setLanguage(GPU_LANGUAGE_HLSL_SM_5_0)
1129   Вызывает ShaderDescription->setFunctionName(StringCast<ANSICHAR>(OpenColorIOWrapper::GetShaderFunctionName()).Get())
1130   Вызывает ShaderDescription->setResourcePrefix("Ocio")
1131   Вызывает ShaderDescription->setAllowTexture1D(false)
1133   Объявляет — ConstGPUProcessorRcPtr GPUProcessor = nullptr;
1134   Объявляет — OptimizationFlags OptFlags = FOpenColorIOProcessorPimpl::GetOptimizationFlags();
1136   Если (bUseLegacy)
1138     Объявляет — unsigned int EdgeLength = static_cast<unsigned int>(OpenColorIOWrapper::Legacy3dEdgeLength);
1139     Записывает в GPUProcessor значение ParentProcessor.Pimpl->Processor->getOptimizedLegacyGPUProcessor(OptFlags, EdgeLength)
1141   Иначе
1143     Записывает в GPUProcessor значение ParentProcessor.Pimpl->Processor->getOptimizedGPUProcessor(FOpenColorIOProcessorPimpl::GetOptimizationFlags())
1145   Вызывает GPUProcessor->extractGpuShaderInfo(ShaderDescription)
1147   Записывает в GPUPimpl->Processor значение GPUProcessor
1148   Записывает в GPUPimpl->ShaderDescription значение ShaderDescription
1150 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Log, TEXT("Failed to fetch shader info for color transform. Error message: %s"))
```

<a id="sym-1506831"></a>

## FOpenColorIOWrapperGPUProcessor::IsValid

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1153 · function

```
bool FOpenColorIOWrapperGPUProcessor::IsValid() const
```

AST · строки 1153–1156

```
1155 Возвращает ParentProcessor.IsValid() && GPUPimpl->Processor != nullptr && GPUPimpl->ShaderDescription != nullptr
```

<a id="sym-1506832"></a>

## FOpenColorIOWrapperGPUProcessor::GetShader

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1158 · function

```
bool FOpenColorIOWrapperGPUProcessor::GetShader(FString & OutShaderCacheID,FString & OutShaderCode) const
```

AST · строки 1158–1171

```
1160 Если (IsValid())
1162   Вызывает ensureMsgf(GPUPimpl->ShaderDescription->getNumDynamicProperties() == 0, TEXT("We do not currently support dynamic properties."))
1164   Записывает в OutShaderCacheID значение StringCast<TCHAR>(GPUPimpl->ShaderDescription->getCacheID()).Get()
1165   Записывает в OutShaderCode значение StringCast<TCHAR>(GPUPimpl->ShaderDescription->getShaderText()).Get()
1167   Возвращает true
1170 Возвращает false
```

<a id="sym-1506833"></a>

## FOpenColorIOWrapperGPUProcessor::GetNum3DTextures

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1173 · function

```
uint32 FOpenColorIOWrapperGPUProcessor::GetNum3DTextures() const
```

AST · строки 1173–1181

```
1175 Если (IsValid())
1177   Возвращает GPUPimpl->ShaderDescription->getNum3DTextures()
1180 Возвращает 0
```

<a id="sym-1506834"></a>

## FOpenColorIOWrapperGPUProcessor::Get3DTexture

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1183 · function

```
bool FOpenColorIOWrapperGPUProcessor::Get3DTexture(uint32 InIndex,FName & OutName,uint32 & OutEdgeLength,TextureFilter & OutTextureFilter,const float * & OutData) const
```

AST · строки 1183–1214

```
1185 Вызывает ensure(InIndex < GetNum3DTextures())
1187 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1188 Если (IsValid())
1190   Объявляет — const ANSICHAR* TextureName = nullptr;
1191   Объявляет — const ANSICHAR* SamplerName = nullptr;
1192   Объявляет — OCIO_NAMESPACE::Interpolation Interpolation = OCIO_NAMESPACE::INTERP_TETRAHEDRAL;
1195   Вызывает GPUPimpl->ShaderDescription->get3DTexture(InIndex, TextureName, SamplerName, OutEdgeLength, Interpolation)
1198   Записывает в OutData значение 0x0
1199   Вызывает GPUPimpl->ShaderDescription->get3DTextureValues(InIndex, OutData)
1201   Записывает в OutName значение FName(TextureName)
1203   Записывает в OutTextureFilter значение TF_Bilinear
1204   Если (Interpolation == OCIO_NAMESPACE::Interpolation::INTERP_NEAREST || Interpolation == OCIO_NAMESPACE::Interpolation::INTERP_TETRAHEDRAL)
1206     Записывает в OutTextureFilter значение TF_Nearest
1209   Возвращает TextureName && OutEdgeLength > 0 && OutData
1211 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Log, TEXT("Failed to fetch 3d texture(s) info for color transform. Error message: %s"))
1213 Возвращает false
```

<a id="sym-1506835"></a>

## FOpenColorIOWrapperGPUProcessor::GetNumTextures

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1215 · function

```
uint32 FOpenColorIOWrapperGPUProcessor::GetNumTextures() const
```

AST · строки 1215–1223

```
1217 Если (IsValid())
1219   Возвращает GPUPimpl->ShaderDescription->getNumTextures()
1222 Возвращает 0
```

<a id="sym-1506836"></a>

## FOpenColorIOWrapperGPUProcessor::GetTexture

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1225 · function

```
bool FOpenColorIOWrapperGPUProcessor::GetTexture(uint32 InIndex,FName & OutName,uint32 & OutWidth,uint32 & OutHeight,TextureFilter & OutTextureFilter,bool & bOutRedChannelOnly,const float * & OutData) const
```

AST · строки 1225–1257

```
1227 Вызывает ensure(InIndex < GetNumTextures())
1229 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1230 Если (IsValid())
1232   Объявляет — const ANSICHAR* TextureName = nullptr;
1233   Объявляет — const ANSICHAR* SamplerName = nullptr;
1234   Объявляет — OCIO_NAMESPACE::GpuShaderDesc::TextureType Channel = OCIO_NAMESPACE::GpuShaderDesc::TEXTURE_RGB_CHANNEL;
1235   Объявляет — OCIO_NAMESPACE::GpuShaderDesc::TextureDimensions Dimensions = OCIO_NAMESPACE::GpuShaderDesc::TextureDimensions::TEXTURE_2D;
1236   Объявляет — OCIO_NAMESPACE::Interpolation Interpolation = OCIO_NAMESPACE::Interpolation::INTERP_LINEAR;
1239   Вызывает GPUPimpl->ShaderDescription->getTexture(InIndex, TextureName, SamplerName, OutWidth, OutHeight, Channel, Dimensions, Interpolation)
1242   Вызывает check(Dimensions == OCIO_NAMESPACE::GpuShaderDesc::TextureDimensions::TEXTURE_2D)
1245   Записывает в OutData значение 0x0
1246   Вызывает GPUPimpl->ShaderDescription->getTextureValues(InIndex, OutData)
1248   Записывает в OutName значение FName(TextureName)
1249   Записывает в OutTextureFilter значение Interpolation == OCIO_NAMESPACE::Interpolation::INTERP_NEAREST ? TF_Nearest : TF_Bilinear
1250   Записывает в bOutRedChannelOnly значение Channel == OCIO_NAMESPACE::GpuShaderCreator::TEXTURE_RED_CHANNEL
1252   Возвращает TextureName && OutWidth > 0 && OutHeight > 0 && OutData
1254 Вызывает OCIO_EXCEPTION_HANDLING_CATCH(Error, TEXT("Failed to fetch texture(s) info for color transform. Error message: %s"))
1256 Возвращает false
```

<a id="sym-1506837"></a>

## FOpenColorIOWrapperGPUProcessor::GetCacheID

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapper.cpp, строка 1259 · function

```
FString FOpenColorIOWrapperGPUProcessor::GetCacheID() const
```

AST с фрагментами · строки 1259–1269

```
1261 Вызывает OCIO_EXCEPTION_HANDLING_TRY()
1262 Если (IsValid())
1264   Возвращает StringCast<TCHAR>(GPUPimpl->Processor->getCacheID()).Get()
1266 Вызывает OCIO_EXCEPTION_HANDLING_CATCH_ERROR()
1268 Возвращает {}
```

<a id="sym-1506838"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapperModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenColorIOWrapper)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1506839"></a>

## FOpenColorIOWrapperModule::StartupModule

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapperModule.cpp, строка 17 · function

```
void FOpenColorIOWrapperModule::StartupModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1506840"></a>

## FOpenColorIOWrapperModule::ShutdownModule

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapperModule.cpp, строка 21 · function

```
void FOpenColorIOWrapperModule::ShutdownModule()
```

AST · строки 21–26

```
23 Ветка препроцессора — #if WITH_OCIO
24   Вызывает EngineBuiltInConfig.Reset()
```

<a id="sym-1506841"></a>

## FOpenColorIOWrapperModule::GetEngineBuiltInConfig

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapperModule.cpp, строка 31 · function

```
FOpenColorIOWrapperEngineConfig & FOpenColorIOWrapperModule::GetEngineBuiltInConfig()
```

Границы Ctags · строки 31–41

```
33 Объявляет — FScopeLock Lock(&ConfigCriticalSection);
35 Если (!EngineBuiltInConfig)
37   Записывает в EngineBuiltInConfig значение MakeUnique<FOpenColorIOWrapperEngineConfig>()
40 Возвращает *EngineBuiltInConfig
```

<a id="sym-1506842"></a>

## IMPLEMENT_MODULE

Source/Runtime/OpenColorIOWrapper/Private/OpenColorIOWrapperModule.cpp, строка 53 · prototype

```
IMPLEMENT_MODULE(FOpenColorIOWrapperModule,OpenColorIOWrapper)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1506843"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/OpenColorIOWrapper/Private/Tests/OpenColorIOWrapperTests.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogUnrealOpenColorIOTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1506844"></a>

## FOpenColorIOTransferFunctionsTest::RunTest

Source/Runtime/OpenColorIOWrapper/Private/Tests/OpenColorIOWrapperTests.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOpenColorIOTransferFunctionsTest,"System.OpenColorIO.DecodeToWorkingColorSpace",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOpenColorIOTransferFunctionsTest::RunTest(const FString & Parameters)
```

AST · строки 17–89

```
19 Объявляет — using namespace UE::Color;
21 Объявляет — bool bSuccess = true;
22 Объявляет — const FLinearColor TestColor = FLinearColor(0.9f, 0.5f, 0.2f, 1.0f);
24 Цикл — for (uint8 TestEncoding = static_cast<uint8>(EEncoding::None); TestEncoding < static_cast<uint8>(EEncoding::Max); ++TestEncoding)
26   Объявляет — FLinearColor Expected = UE::Color::Decode(static_cast<EEncoding>(TestEncoding), TestColor);
28   Объявляет — FOpenColorIOWrapperSourceColorSettings TestSettings;
29   Записывает в TestSettings.EncodingOverride значение static_cast<EEncoding>(TestEncoding)
31   Объявляет — FOpenColorIOWrapperProcessor Processor = FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(TestSettings);
33   Объявляет — FLinearColor Actual = TestColor;
34   Вызывает Processor.TransformColor(Actual)
37   Объявляет — const float Tolerance = UE_KINDA_SMALL_NUMBER * 0.5f * (Actual.R + Expected.R);
39   Если (!Actual.Equals(Expected, Tolerance))
41     Объявляет — const FString TestNameToPrint = FString::Printf(TEXT("OpenColorIO: %u:%u"), (uint32)TestSettings.EncodingOverride, (uint32)TestSettings.ColorSpace);
42     Вызывает AddError(FString::Printf(TEXT("Expected '%s' to be %s, but it was %s."), *TestNameToPrint, *Expected.ToString(), *Actual.ToString()), 1)
43     Записывает в bSuccess значение false
49 Объявляет — int32 Count = 0;
50 Объявляет — TSet<FString> Keys;
51 Объявляет — FRandomStream RandomStream;
52 Вызывает RandomStream.Initialize(42)
53 Цикл — for (uint8 TestEncoding = static_cast<uint8>(EEncoding::None); TestEncoding < static_cast<uint8>(EEncoding::Max); ++TestEncoding)
55   Цикл — for (uint8 TestColorSpace = static_cast<uint8>(EColorSpace::None); TestColorSpace <= static_cast<uint8>(EColorSpace::Max); ++TestColorSpace)
57     Цикл — for (uint8 TestChromatic = 0; TestChromatic < 2; ++TestChromatic)
59       Объявляет — FOpenColorIOWrapperSourceColorSettings TestSettings;
60       Записывает в TestSettings.EncodingOverride значение static_cast<EEncoding>(TestEncoding)
62       Если (TestColorSpace < static_cast<uint8>(EColorSpace::Max))
64         Записывает в TestSettings.ColorSpace значение static_cast<EColorSpace>(TestColorSpace)
66       Иначе
69         Объявляет — TStaticArray<FVector2d, 4> RandomChromaticities;
70         Записывает в RandomChromaticities[0] значение FVector2d(RandomStream.GetUnitVector())
71         Записывает в RandomChromaticities[1] значение FVector2d(RandomStream.GetUnitVector())
72         Записывает в RandomChromaticities[2] значение FVector2d(RandomStream.GetUnitVector())
73         Записывает в RandomChromaticities[3] значение FVector2d(RandomStream.GetUnitVector())
75         Записывает в TestSettings.ColorSpaceOverride значение MoveTemp(RandomChromaticities)
78       Записывает в TestSettings.ChromaticAdaptationMethod значение static_cast<EChromaticAdaptationMethod>(TestChromatic)
80       Вызывает Keys.Add(FOpenColorIOWrapperProcessor::GetTransformToWorkingColorSpaceName(TestSettings))
81       Операция — Count++
86 Обновляет bSuccess операцией &= с TestEqual(TEXT("OpenColorIO: Name hash collision test"), Keys.Num(), Count)
88 Возвращает bSuccess
```

<a id="sym-1506845"></a>

## FOpenColorIOHLGTest::RunTest

Source/Runtime/OpenColorIOWrapper/Private/Tests/OpenColorIOWrapperTests.cpp, строка 92 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOpenColorIOHLGTest,"System.OpenColorIO.HLGDecodeMatchesEngine",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOpenColorIOHLGTest::RunTest(const FString & Parameters)
```

AST · строки 92–125

```
94 Объявляет — using namespace UE::Color;
98 Объявляет — const float TestValues[] = { 0.0f, 0.1f, 0.25f, 0.5f, 0.75f, 0.9f, 1.0f };
100 Объявляет — FOpenColorIOWrapperSourceColorSettings HLGSettings;
101 Записывает в HLGSettings.EncodingOverride значение EEncoding::HLG
103 Объявляет — FOpenColorIOWrapperProcessor Processor = FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(HLGSettings);
105 Объявляет — bool bSuccess = true;
107 Перебор — for (float V : TestValues)
109   Объявляет — FLinearColor TestColor(V, V, V, 1.0f);
110   Объявляет — FLinearColor Expected = UE::Color::Decode(EEncoding::HLG, TestColor);
112   Объявляет — FLinearColor Actual = TestColor;
113   Вызывает Processor.TransformColor(Actual)
115   Объявляет — const float Tolerance = FMath::Max(UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER * 0.5f * (Actual.R + Expected.R));
117   Если (!Actual.Equals(Expected, Tolerance))
119     Вызывает AddError(FString::Printf(TEXT("HLG decode mismatch at value %.4f: expected %s, got %s."), V, *Expected.ToString(), *Actual.ToString()), 1)
120     Записывает в bSuccess значение false
124 Возвращает bSuccess
```

<a id="sym-1506846"></a>

## FOpenColorIOST2084Test::RunTest

Source/Runtime/OpenColorIOWrapper/Private/Tests/OpenColorIOWrapperTests.cpp, строка 128 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FOpenColorIOST2084Test,"System.OpenColorIO.ST2084DecodeMatchesEngine",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FOpenColorIOST2084Test::RunTest(const FString & Parameters)
```

AST · строки 128–161

```
130 Объявляет — using namespace UE::Color;
134 Объявляет — const float TestValues[] = { 0.0f, 0.1f, 0.25f, 0.5f, 0.75f, 0.9f, 1.0f };
136 Объявляет — FOpenColorIOWrapperSourceColorSettings ST2084Settings;
137 Записывает в ST2084Settings.EncodingOverride значение EEncoding::ST2084
139 Объявляет — FOpenColorIOWrapperProcessor Processor = FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(ST2084Settings);
141 Объявляет — bool bSuccess = true;
143 Перебор — for (float V : TestValues)
145   Объявляет — FLinearColor TestColor(V, V, V, 1.0f);
146   Объявляет — FLinearColor Expected = UE::Color::Decode(EEncoding::ST2084, TestColor);
148   Объявляет — FLinearColor Actual = TestColor;
149   Вызывает Processor.TransformColor(Actual)
151   Объявляет — const float Tolerance = FMath::Max(UE_KINDA_SMALL_NUMBER, UE_KINDA_SMALL_NUMBER * 0.5f * (Actual.R + Expected.R));
153   Если (!Actual.Equals(Expected, Tolerance))
155     Вызывает AddError(FString::Printf(TEXT("ST2084 decode mismatch at value %.4f: expected %s, got %s."), V, *Expected.ToString(), *Actual.ToString()), 1)
156     Записывает в bSuccess значение false
160 Возвращает bSuccess
```

<a id="sym-1506847"></a>

## OpenColorIOWrapper::GetWorkingColorSpaceName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 22 · function

```
const TCHAR * OpenColorIOWrapper::GetWorkingColorSpaceName()
```

Возвращает результат TEXT с аргументами "Working Color Space". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает TEXT("Working Color Space")
```

<a id="sym-1506848"></a>

## OpenColorIOWrapper::GetShaderFunctionName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 28 · function

```
const TCHAR * OpenColorIOWrapper::GetShaderFunctionName()
```

Возвращает результат TEXT с аргументами "OCIOConvert". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает TEXT("OCIOConvert")
```

<a id="sym-1506849"></a>

## OpenColorIOWrapper::GetVersion

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 37 · prototype

```
const TCHAR * OpenColorIOWrapper::GetVersion()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506791)

Комментарий исходника

```
Get the OpenColorIO version string.
```

<a id="sym-1506850"></a>

## OpenColorIOWrapper::GetVersionHex

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 40 · prototype

```
uint32 OpenColorIOWrapper::GetVersionHex()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506792)

Комментарий исходника

```
Get the OpenColorIO version hex value.
```

<a id="sym-1506851"></a>

## OpenColorIOWrapper::ClearAllCaches

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 43 · prototype

```
void OpenColorIOWrapper::ClearAllCaches()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506793)

Комментарий исходника

```
Calls the native function of the same name.
```

<a id="sym-1506852"></a>

## FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 63 · prototype

```
FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506797)

Комментарий исходника

```
Constructor.
```

<a id="sym-1506853"></a>

## FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 71 · prototype

```
FOpenColorIOWrapperConfig::FOpenColorIOWrapperConfig(FStringView InFilePath,EAddWorkingColorSpaceOption InOption=WCS_None)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506798)

Комментарий исходника

```
Constructor.

@param InFilePath Config absolute file path.
@param InOptions Initialization options.
```

<a id="sym-1506854"></a>

## FOpenColorIOWrapperConfig::~FOpenColorIOWrapperConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 73 · prototype

```
FOpenColorIOWrapperConfig::~FOpenColorIOWrapperConfig()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506855"></a>

## FOpenColorIOWrapperConfig::IsValid

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 76 · prototype

```
bool FOpenColorIOWrapperConfig::IsValid() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506799)

Комментарий исходника

```
Valid when the native config has been successfully created and isn't null.
```

<a id="sym-1506856"></a>

## FOpenColorIOWrapperConfig::GetNumColorSpaces

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 79 · prototype

```
int32 FOpenColorIOWrapperConfig::GetNumColorSpaces() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506800)

Комментарий исходника

```
Get the number of color spaces in the configuration.
```

<a id="sym-1506857"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 82 · prototype

```
FString FOpenColorIOWrapperConfig::GetColorSpaceName(int32 Index) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506801)

Комментарий исходника

```
Get a color space name at an index.
```

<a id="sym-1506858"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceIndex

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 85 · prototype

```
int32 FOpenColorIOWrapperConfig::GetColorSpaceIndex(const TCHAR * InColorSpaceName)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506802)

Комментарий исходника

```
Get the index of a color space, -1 if none.
```

<a id="sym-1506859"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceFamilyName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 88 · prototype

```
FString FOpenColorIOWrapperConfig::GetColorSpaceFamilyName(const TCHAR * InColorSpaceName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506803)

Комментарий исходника

```
Get the family name for a color space.
```

<a id="sym-1506860"></a>

## FOpenColorIOWrapperConfig::GetColorSpaceDescription

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 91 · prototype

```
FString FOpenColorIOWrapperConfig::GetColorSpaceDescription(const TCHAR * InColorSpaceName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506804)

Комментарий исходника

```
Get a color space description.
```

<a id="sym-1506861"></a>

## FOpenColorIOWrapperConfig::GetNumDisplays

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 94 · prototype

```
int32 FOpenColorIOWrapperConfig::GetNumDisplays() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506805)

Комментарий исходника

```
Get the number of displays in the configuration.
```

<a id="sym-1506862"></a>

## FOpenColorIOWrapperConfig::GetDisplayName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 97 · prototype

```
FString FOpenColorIOWrapperConfig::GetDisplayName(int32 Index) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506806)

Комментарий исходника

```
Get a display name at an index.
```

<a id="sym-1506863"></a>

## FOpenColorIOWrapperConfig::GetNumViews

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 100 · prototype

```
int32 FOpenColorIOWrapperConfig::GetNumViews(const TCHAR * InDisplayName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506807)

Комментарий исходника

```
Get the number of views for a display.
```

<a id="sym-1506864"></a>

## FOpenColorIOWrapperConfig::GetViewName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 103 · prototype

```
FString FOpenColorIOWrapperConfig::GetViewName(const TCHAR * InDisplayName,int32 Index) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506808)

Комментарий исходника

```
Get a view name for its display and index.
```

<a id="sym-1506865"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewTransformName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 106 · prototype

```
FString FOpenColorIOWrapperConfig::GetDisplayViewTransformName(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506809)

Комментарий исходника

```
Get a display-view transform name.
```

<a id="sym-1506866"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewDescription

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 109 · prototype

```
FString FOpenColorIOWrapperConfig::GetDisplayViewDescription(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506810)

Комментарий исходника

```
Get a display-view transform name.
```

<a id="sym-1506867"></a>

## FOpenColorIOWrapperConfig::GetDisplayViewTransformDescription

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 112 · prototype

```
FString FOpenColorIOWrapperConfig::GetDisplayViewTransformDescription(const TCHAR * InDisplayName,const TCHAR * InViewName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506811)

Комментарий исходника

```
Get a display-view transform description.
```

<a id="sym-1506868"></a>

## FOpenColorIOWrapperConfig::GetCurrentContextStringVars

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 115 · prototype

```
TMap<FString,FString> FOpenColorIOWrapperConfig::GetCurrentContextStringVars() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506812)

Комментарий исходника

```
Returns the current context key-value strings.
```

<a id="sym-1506869"></a>

## FOpenColorIOWrapperConfig::GetCacheID

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 118 · prototype

```
FString FOpenColorIOWrapperConfig::GetCacheID() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506813)

Комментарий исходника

```
Get the string hash of the config.
```

<a id="sym-1506870"></a>

## FOpenColorIOWrapperConfig::GetDebugString

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 121 · prototype

```
FString FOpenColorIOWrapperConfig::GetDebugString() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506814)

Комментарий исходника

```
Returns a config debug string.
```

<a id="sym-1506871"></a>

## FOpenColorIOWrapperConfig::GetBuiltInConfigNames

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 124 · prototype

```
TMap<FString,FString> FOpenColorIOWrapperConfig::GetBuiltInConfigNames(bool bRecommendedOnly,bool bShortenUIName) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506815)

Комментарий исходника

```
Returns all the available built-in config name/UI name pairs.
```

<a id="sym-1506872"></a>

## FOpenColorIOWrapperConfig::ResolveConfigPath

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 127 · prototype

```
FString FOpenColorIOWrapperConfig::ResolveConfigPath(const TCHAR * InOriginalPath)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506816)

Комментарий исходника

```
Make a config path forward-compatible by replacing special built-in config names with the current name.
```

<a id="sym-1506873"></a>

## FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 163 · prototype

```
FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506817)

Комментарий исходника

```
Constructor.
```

<a id="sym-1506874"></a>

## FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 165 · prototype

```
FOpenColorIOWrapperEngineConfig::FOpenColorIOWrapperEngineConfig(FStringView InFilePath,EAddWorkingColorSpaceOption InOption=WCS_None)
```

Явное объявление · строки 165–165

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1506875"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 179 · prototype

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506818)

Комментарий исходника

```
Empty constructor.
```

<a id="sym-1506876"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 189 · prototype

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InSourceColorSpace,FStringView InDestinationColorSpace,const TMap<FString,FString> & InContextKeyValues={} )
```

[Разбор связанной реализации](symbols-1507.md#sym-1506819)

Комментарий исходника

```
Constructor.

@param InConfig Owner config.
@param InSourceColorSpace Source color space name.
@param InDestinationColorSpace Destination color space name.
@param InContextKeyValues (Optional) Additional context modifiers.
```

<a id="sym-1506877"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 206 · prototype

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InSourceColorSpace,FStringView InDisplay,FStringView InView,bool bInverseDirection=false,const TMap<FString,FString> & InContextKeyValues={} )
```

[Разбор связанной реализации](symbols-1507.md#sym-1506820)

Комментарий исходника

```
Constructor.

@param InConfig Owner config.
@param InSourceColorSpace Source color space name.
@param InDisplay Display name in display-view transform.
@param InView View name in display-view transform.
@param bInverseDirection Flag for inverse transform direction.
@param InContextKeyValues (Optional) Additional context modifiers.
```

<a id="sym-1506878"></a>

## FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 223 · prototype

```
FOpenColorIOWrapperProcessor::FOpenColorIOWrapperProcessor(const FOpenColorIOWrapperConfig * InConfig,FStringView InNamedTransform,bool bInverseDirection=false,const TMap<FString,FString> & InContextKeyValues={} )
```

[Разбор связанной реализации](symbols-1507.md#sym-1506821)

Комментарий исходника

```
Constructor.

@param InConfig Owner config.
@param InNamedTransform Transform name.
@param bInverseDirection Flag for inverse transform direction.
@param InContextKeyValues (Optional) Additional context modifiers.
```

<a id="sym-1506879"></a>

## FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 235 · prototype

```
FOpenColorIOWrapperProcessor FOpenColorIOWrapperProcessor::CreateTransformToWorkingColorSpace(const FOpenColorIOWrapperSourceColorSettings & InSourceColorSettings)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506822)

Комментарий исходника

```
Create a processor from source color settings to working color space.
@param InColorSettings Source encoding and colorspace.
@return Processor of the transform
```

<a id="sym-1506880"></a>

## FOpenColorIOWrapperProcessor::IsValid

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 240 · prototype

```
bool FOpenColorIOWrapperProcessor::IsValid() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506823)

Комментарий исходника

```
Valid when the processor has been successfully created and isn't null.
```

<a id="sym-1506881"></a>

## FOpenColorIOWrapperProcessor::GetCacheID

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 243 · prototype

```
FString FOpenColorIOWrapperProcessor::GetCacheID() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506824)

Комментарий исходника

```
Get the string hash of the processor.
```

<a id="sym-1506882"></a>

## FOpenColorIOWrapperProcessor::GetTransformToWorkingColorSpaceName

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 250 · prototype

```
FString FOpenColorIOWrapperProcessor::GetTransformToWorkingColorSpaceName(const FOpenColorIOWrapperSourceColorSettings & InSourceColorSettings)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506825)

Комментарий исходника

```
Get the generated transform name from source color settings to working color space.
@param InColorSettings Source encoding and colorspace.
@return Generated name of the transform
```

<a id="sym-1506883"></a>

## FOpenColorIOWrapperProcessor::TransformColor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 253 · prototype

```
bool FOpenColorIOWrapperProcessor::TransformColor(FLinearColor & InOutColor) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506826)

Комментарий исходника

```
Apply the CPU color transform in-place to the specified color.
```

<a id="sym-1506884"></a>

## FOpenColorIOWrapperProcessor::TransformImage

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 256 · prototype

```
bool FOpenColorIOWrapperProcessor::TransformImage(const FImageView & InOutImage) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506827)

Комментарий исходника

```
Apply the CPU color transform in-place to the specified image.
```

<a id="sym-1506885"></a>

## FOpenColorIOWrapperProcessor::TransformImage

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 263 · prototype

```
bool FOpenColorIOWrapperProcessor::TransformImage(const FImageView & SrcImage,const FImageView & DestImage) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506829)

Комментарий исходника

```
Apply the CPU color transform from the source image to the destination image.
(The destination FImageView is const but what it points at is not.)

Note: This function is currently less optimal, as it is not parallelized.
```

<a id="sym-1506886"></a>

## FOpenColorIOWrapperGPUProcessor::FOpenColorIOWrapperGPUProcessor

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 285 · prototype

```
FOpenColorIOWrapperGPUProcessor::FOpenColorIOWrapperGPUProcessor(FOpenColorIOWrapperProcessor InProcessor,bool bUseLegacy=false)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506830)

Комментарий исходника

```
Constructor.

@param InProcessor Parent processor.
@param InOptions Initialization options.
```

<a id="sym-1506887"></a>

## FOpenColorIOWrapperGPUProcessor::IsValid

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 291 · prototype

```
bool FOpenColorIOWrapperGPUProcessor::IsValid() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506831)

Комментарий исходника

```
Valid when the processor has been successfully created and isn't null.
```

<a id="sym-1506888"></a>

## FOpenColorIOWrapperGPUProcessor::GetShader

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 300 · prototype

```
bool FOpenColorIOWrapperGPUProcessor::GetShader(FString & OutShaderCacheID,FString & OutShaderCode) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506832)

Комментарий исходника

```
Get the generated shader.

@param OutShaderCacheID Generated shader hash string.
@param OutShaderCode Generated shader text.
@return True when the result is valid.
```

<a id="sym-1506889"></a>

## FOpenColorIOWrapperGPUProcessor::GetNum3DTextures

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 303 · prototype

```
uint32 FOpenColorIOWrapperGPUProcessor::GetNum3DTextures() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506833)

Комментарий исходника

```
Get the number of 3D LUT textures.
```

<a id="sym-1506890"></a>

## FOpenColorIOWrapperGPUProcessor::Get3DTexture

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 315 · prototype

```
bool FOpenColorIOWrapperGPUProcessor::Get3DTexture(uint32 InIndex,FName & OutName,uint32 & OutEdgeLength,TextureFilter & OutTextureFilter,const float * & OutData) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506834)

Комментарий исходника

```
Get the index-specific 3D LUT texture used by the shader transform.

@param InIndex Index of the texture.
@param OutName Shader parameter name of the texture.
@param OutEdgeLength Size of the texture.
@param OutTextureFilter Texture filter type.
@param OutData Raw texel data.
@return True when the result is valid.
```

<a id="sym-1506891"></a>

## FOpenColorIOWrapperGPUProcessor::GetNumTextures

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 318 · prototype

```
uint32 FOpenColorIOWrapperGPUProcessor::GetNumTextures() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506835)

Комментарий исходника

```
Get the number of 2D LUT textures. (1D resources are disabled in our case.)
```

<a id="sym-1506892"></a>

## FOpenColorIOWrapperGPUProcessor::GetTexture

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 332 · prototype

```
bool FOpenColorIOWrapperGPUProcessor::GetTexture(uint32 InIndex,FName & OutName,uint32 & OutWidth,uint32 & OutHeight,TextureFilter & OutTextureFilter,bool & bOutRedChannelOnly,const float * & OutData) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506836)

Комментарий исходника

```
Get the index-specific 2D LUT texture used by the shader transform.

@param InIndex Index of the texture.
@param OutName Shader parameter name of the texture.
@param OutWidth Width of the texture.
@param OutHeight Height of the texture.
@param OutTextureFilter Texture filter type.
@param bOutRedChannelOnly Flag indicating whether the texture has a single channel or is RGB.
@param OutData Raw texel data.
@return True when the result is valid.
```

<a id="sym-1506893"></a>

## FOpenColorIOWrapperGPUProcessor::GetCacheID

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapper.h, строка 335 · prototype

```
FString FOpenColorIOWrapperGPUProcessor::GetCacheID() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506837)

Комментарий исходника

```
Get the string hash of the gpu processor.
```

<a id="sym-1506894"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapperModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenColorIOWrapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1506895"></a>

## IOpenColorIOWrapperModule::Get

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapperModule.h, строка 24 · function

```
IOpenColorIOWrapperModule & IOpenColorIOWrapperModule::Get()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static const FName ModuleName = "OpenColorIOWrapper";
27 Возвращает FModuleManager::LoadModuleChecked<IOpenColorIOWrapperModule>(ModuleName)
```

<a id="sym-1506896"></a>

## IOpenColorIOWrapperModule::IsAvailable

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapperModule.h, строка 35 · function

```
bool IOpenColorIOWrapperModule::IsAvailable()
```

AST · строки 35–39

```
37 Объявляет — static const FName ModuleName = "OpenColorIOWrapper";
38 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-1506897"></a>

## IOpenColorIOWrapperModule::GetEngineBuiltInConfig

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapperModule.h, строка 45 · prototype

```
FOpenColorIOWrapperEngineConfig & IOpenColorIOWrapperModule::GetEngineBuiltInConfig()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1506898"></a>

## IOpenColorIOWrapperModule::~IOpenColorIOWrapperModule

Source/Runtime/OpenColorIOWrapper/Public/OpenColorIOWrapperModule.h, строка 49 · prototype

```
IOpenColorIOWrapperModule::~IOpenColorIOWrapperModule()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1506899"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogEGL)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1506900"></a>

## FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 54 · function

```
FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext(void * InWindowHandle)
```

AST · строки 54–71

```
54 Инициализирует — : FPlatformOpenGLSurfaceContext()
57 Вызывает check(IsInGameThread())
59 Записывает в AndroidWindow значение (FAndroidWindow*)InWindowHandle
60 Если (FAndroidMisc::UseNewWindowBehavior())
62   Если (AndroidWindow)
64     Объявляет — FAndroidWindow::FNativeAccessor WindowContainer = AndroidWindow->GetANativeAccessor(false);
66     Записывает в Window значение WindowContainer.GetANativeWindow()
```

<a id="sym-1506901"></a>

## AndroidESPImpl::GetSurfaceFromAndroidWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 85 · function

```
FPlatformOpenGLSurfaceContext * AndroidESPImpl::GetSurfaceFromAndroidWindow(const FAndroidWindow * FindMe)
```

AST · строки 85–94

```
87 Объявляет — UE::TUniqueLock ScopeLock(SurfacesMutex);
88 Вызывает check(!GLSurfaces.IsEmpty())
89 Объявляет — TUniquePtr<FPlatformOpenGLSurfaceContext>* Found = GLSurfaces.FindByPredicate([FindMe](const TUniquePtr<FPlatformOpenGLSurfaceContext>& Item) -> bool { return Item->GetAndroidWindow() == FindMe; });
93 Возвращает Found ? Found->Get() : nullptr
```

<a id="sym-1506902"></a>

## AndroidESPImpl::GetSurfaceFromAndroidWindow::__anon5de4583c0102

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 90 · function

```
bool AndroidESPImpl::GetSurfaceFromAndroidWindow::__anon5de4583c0102(const TUniquePtr<FPlatformOpenGLSurfaceContext>& Item)
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [FindMe]
91 Возвращает Item->GetAndroidWindow() == FindMe
```

<a id="sym-1506903"></a>

## AndroidESPImpl::GetGLSurfaceFromWindowContainer

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 96 · function

```
FPlatformOpenGLSurfaceContext * AndroidESPImpl::GetGLSurfaceFromWindowContainer(const TOptional<FAndroidWindow::FNativeAccessor> & WindowContainer)
```

AST · строки 96–114

```
98 Вызывает VERIFY_GL_SCOPE()
99 Объявляет — FPlatformOpenGLSurfaceContext* Surface = nullptr;
100 Если (!FAndroidMisc::UseNewWindowBehavior())
102   Записывает в Surface значение GetSurfaceFromAndroidWindow(nullptr)
104 Иначе
104   Если (WindowContainer.IsSet())
106     Записывает в Surface значение GetSurfaceFromAndroidWindow(WindowContainer->Get())
109 Если (!Surface)
111   Вызывает UE_LOGF(LogRHI, Warning, "GetGLSurfaceFromWindowContainer: surface context not found for the given window")
113 Возвращает Surface
```

<a id="sym-1506904"></a>

## AndroidEGL::FindSurfaceContextFromWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 117 · function

```
FPlatformOpenGLSurfaceContext * AndroidEGL::FindSurfaceContextFromWindow(FAndroidWindow * InWindowHandle)
```

AST · строки 117–130

```
119 Объявляет — UE::TUniqueLock ScopeLock(PImplData->SurfacesMutex);
121 Объявляет — FAndroidWindow* FindMeAndroidWindow = (FAndroidWindow*)InWindowHandle;
122 Перебор — for (TUniquePtr<FPlatformOpenGLSurfaceContext>& Surface : PImplData->GLSurfaces)
124   Если (Surface->GetAndroidWindow() == InWindowHandle)
126     Возвращает Surface.Get()
129 Возвращает nullptr
```

<a id="sym-1506905"></a>

## AndroidEGL::CreateSurfaceContextFromWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 132 · function

```
FPlatformOpenGLSurfaceContext * AndroidEGL::CreateSurfaceContextFromWindow(FAndroidWindow * InWindowHandle)
```

AST · строки 132–140

```
134 Вызывает check(FindSurfaceContextFromWindow(InWindowHandle) == nullptr)
136 Объявляет — UE::TUniqueLock ScopeLock(PImplData->SurfacesMutex);
137 Вызывает PImplData->GLSurfaces.Add(MakeUnique<FPlatformOpenGLSurfaceContext>(InWindowHandle))
139 Возвращает FindSurfaceContextFromWindow(InWindowHandle)
```

<a id="sym-1506906"></a>

## AndroidEGL::DestroySurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 142 · function

```
void AndroidEGL::DestroySurfaceContext(FPlatformOpenGLSurfaceContext * SurfaceContext)
```

AST · строки 142–152

```
144 Объявляет — UE::TUniqueLock ScopeLock(PImplData->SurfacesMutex);
145 Вызывает DestroyBackBuffer(SurfaceContext)
146 Вызывает DestroyRenderSurface(SurfaceContext)
148 Вызывает PImplData->GLSurfaces.RemoveAll([SurfaceContext](const TUniquePtr<FPlatformOpenGLSurfaceContext>& FindSurface) { return FindSurface.Get() == SurfaceContext; })
```

<a id="sym-1506907"></a>

## AndroidEGL::DestroySurfaceContext::__anon5de4583c0202

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 149 · function

```
AndroidEGL::DestroySurfaceContext::__anon5de4583c0202(const TUniquePtr<FPlatformOpenGLSurfaceContext>& FindSurface)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [SurfaceContext]
150 Возвращает FindSurface.Get() == SurfaceContext
```

<a id="sym-1506908"></a>

## AndroidEGL::AndroidEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 169 · function

```
AndroidEGL::AndroidEGL()
```

AST · строки 169–184

```
171 Записывает в PImplData значение new AndroidESPImpl()
173 Объявляет — void* const LibNativeWindow = dlopen("libnativewindow.so", RTLD_NOW | RTLD_LOCAL);
174 Если (LibNativeWindow != nullptr)
176   Записывает в ANativeWindow_setBuffersTransform_API значение reinterpret_cast<PFN_ANativeWindow_setBuffersTransform>(dlsym(LibNativeWindow, "ANativeWindow_setBuffersTransform"))
178 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("ANativeWindow_setBuffersTransform is %s on this device"), ANativeWindow_setBuffersTransform_API == nullptr ? TEXT("not supported") : TEXT("supported"))
183 Вызывает AndroidEGL::CreateSurfaceContextFromWindow(nullptr)
```

<a id="sym-1506909"></a>

## AndroidEGL::ResetDisplay

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 186 · function

```
void AndroidEGL::ResetDisplay()
```

AST · строки 186–209

```
188 Вызывает VERIFY_EGL_SCOPE()
189 Если (PImplData->EGLDisplay.eglDisplay != EGL_NO_DISPLAY)
191   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("AndroidEGL::ResetDisplay(%p) " ), PImplData->EGLDisplay.eglDisplay)
193   Ветка препроцессора — #if USE_ANDROID_STANDALONE
194     Если (FAndroidMisc::UseNewWindowBehavior())
197       Вызывает VERIFY_GL_SCOPE()
198       Вызывает glBindFramebuffer(GL_FRAMEBUFFER, 0)
199       Вызывает glBindFramebuffer(GL_READ_FRAMEBUFFER, 0)
200       Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, 0)
204   Если (eglMakeCurrent(PImplData->EGLDisplay.eglDisplay, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT) == EGL_FALSE)
206     Вызывает UE_LOGF(LogRHI, Warning, "eglMakeCurrent failed in ResetDisplay: 0x%x", eglGetError())
```

<a id="sym-1506910"></a>

## AndroidEGL::DestroyRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 211 · function

```
void AndroidEGL::DestroyRenderSurface(FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 211–220

```
213 Вызывает VERIFY_EGL_SCOPE()
214 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::DestroyRenderSurface(%p)"), Surface)
215 Если (Surface->eglSurface != EGL_NO_SURFACE)
217   Вызывает eglDestroySurface(PImplData->EGLDisplay.eglDisplay, Surface->eglSurface)
218   Записывает в Surface->eglSurface значение EGL_NO_SURFACE
```

<a id="sym-1506911"></a>

## AndroidEGL::TerminateEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 222 · function

```
void AndroidEGL::TerminateEGL()
```

AST · строки 222–239

```
224 Вызывает VERIFY_EGL_SCOPE()
226 Если (PImplData->EGLDisplay.auxSurface != EGL_NO_SURFACE)
228   Вызывает eglDestroySurface(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.auxSurface)
229   Записывает в PImplData->EGLDisplay.auxSurface значение EGL_NO_SURFACE
232 Если (PImplData->EGLDisplay.eglDisplay != EGL_NO_DISPLAY)
234   Вызывает eglTerminate(PImplData->EGLDisplay.eglDisplay)
235   Записывает в PImplData->EGLDisplay.eglDisplay значение EGL_NO_DISPLAY
238 Записывает в PImplData->Initalized значение false
```

<a id="sym-1506912"></a>

## AndroidEGL::SetCurrentContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 242 · function

```
EGLBoolean AndroidEGL::SetCurrentContext(EGLContext InContext,FPlatformOpenGLSurfaceContext * InSurfaceInfo)
```

AST · строки 242–297

```
244 Вызывает VERIFY_EGL_SCOPE()
246 Объявляет — EGLBoolean Result = EGL_TRUE;
247 Объявляет — EGLContext CurrentContext = GetCurrentContext();
248 Объявляет — EGLSurface CurrentSurface = GetCurrentSurface(EGL_DRAW);
249 Вызывает check(GetCurrentSurface(EGL_DRAW) == GetCurrentSurface(EGL_READ))
251 Объявляет — EGLSurface WantedSurface = InSurfaceInfo ? InSurfaceInfo->eglSurface : EGL_NO_SURFACE;
253 Если (CurrentContext != InContext || CurrentSurface != WantedSurface)
255   Если (CurrentContext !=EGL_NO_CONTEXT)
257     Вызывает glFlush()
260   Если (InContext == EGL_NO_CONTEXT && InSurfaceInfo == nullptr)
263     Записывает в Result значение eglMakeCurrent(PImplData->EGLDisplay.eglDisplay, EGL_NO_SURFACE, EGL_NO_SURFACE, EGL_NO_CONTEXT)
264     Вызывает checkf(Result == EGL_TRUE, TEXT("ERROR: SetCurrentContext eglMakeCurrent EGL_NO_CONTEXT failed : 0x%x"), eglGetError())
266   Иначе
269     Объявляет — EGLSurface Surface = WantedSurface;
270     Если (!bSupportsKHRSurfacelessContext && InContext != EGL_NO_CONTEXT && Surface == EGL_NO_SURFACE)
273       Если (PImplData->EGLDisplay.auxSurface == EGL_NO_SURFACE)
275         Объявляет — EGLint PBufferAttribs[] = { EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_TEXTURE_TARGET, EGL_NO_TEXTURE, EGL_TEXTURE_FORMAT, EGL_NO_TEXTURE, EGL_NONE };
284         Записывает в PImplData->EGLDisplay.auxSurface значение eglCreatePbufferSurface(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, PBufferAttribs)
286         Вызывает checkf(PImplData->EGLDisplay.auxSurface != EGL_NO_SURFACE, TEXT("eglCreatePbufferSurface error : 0x%x"), eglGetError())
288       Записывает в Surface значение PImplData->EGLDisplay.auxSurface
292     Записывает в Result значение eglMakeCurrent(PImplData->EGLDisplay.eglDisplay, Surface, Surface, InContext)
293     Вызывает checkf(Result == EGL_TRUE, TEXT("ERROR: SetCurrentContext eglMakeCurrent failed : 0x%x"), eglGetError())
296 Возвращает Result
```

<a id="sym-1506913"></a>

## AndroidEGL::ResetInternal

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 299 · function

```
void AndroidEGL::ResetInternal()
```

Передаёт управление Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает Terminate()
```

<a id="sym-1506914"></a>

## AndroidEGL::CreateEGLRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 304 · function

```
void AndroidEGL::CreateEGLRenderSurface(FPlatformOpenGLSurfaceContext * Surface,bool bCreateWndSurface)
```

AST · строки 304–399

```
306 Вызывает VERIFY_EGL_SCOPE()
307 Вызывает check(Surface)
310 Если (Surface->eglSurface != EGL_NO_SURFACE)
312   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::CreateEGLRenderSurface() Already initialized: window=%p, %p"), Surface->Window, Surface->eglSurface)
313   Завершает вызов без значения
316 Записывает в Surface->bIsWndSurface значение bCreateWndSurface
318 Если (bCreateWndSurface)
320   Вызывает check(Surface->Window)
322   Записывает в Surface->eglSurface значение eglCreateWindowSurface(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, Surface->Window, NULL)
323   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::CreateEGLRenderSurface() eglCreateWindowSurface: window=%p, %p"), Surface->Window, Surface->eglSurface)
325   Если (FAndroidPlatformRHIFramePacer::CVarAllowFrameTimestamps.GetValueOnAnyThread())
327     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEGL::CreateEGLRenderSurface(native window = %p) using a.allowFrameTimestamps enable EGL_TIMESTAMPS_ANDROID on %p"), Surface->Window, Surface->eglSurface)
328     Вызывает eglSurfaceAttrib(PImplData->EGLDisplay.eglDisplay, Surface->eglSurface, EGL_TIMESTAMPS_ANDROID, EGL_TRUE)
330   Иначе
333     Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEGL::CreateEGLRenderSurface(native Window = %p) using a.allowFrameTimestamps disable EGL_TIMESTAMPS_ANDROID on %p"), Surface->Window, Surface->eglSurface)
334     Вызывает eglSurfaceAttrib(PImplData->EGLDisplay.eglDisplay, Surface->eglSurface, EGL_TIMESTAMPS_ANDROID, EGL_FALSE)
337   Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEGL::CreateEGLRenderSurface() window=%p %p" ), Surface->Window, Surface->eglSurface)
339   Если (Surface->eglSurface == EGL_NO_SURFACE)
341     Вызывает checkf(Surface->eglSurface != EGL_NO_SURFACE, TEXT("eglCreateWindowSurface error : 0x%x"), eglGetError())
342     Вызывает ResetInternal()
365   Объявляет — EGLBoolean result = EGL_FALSE;
366   Если (!( result = ( eglQuerySurface(PImplData->EGLDisplay.eglDisplay, Surface->eglSurface, EGL_WIDTH, &Surface->eglWidth) && eglQuerySurface(PImplData->EGLDisplay.eglDisplay, Surface->eglSurface, EGL_HEIGHT, &Surface->eglHeight) ) ) )
368     Вызывает ResetInternal()
371   Вызывает checkf(result == EGL_TRUE, TEXT("eglQuerySurface error : 0x%x"), eglGetError())
373 Иначе
376   Объявляет — EGLint pbufferAttribs[] = { EGL_WIDTH, 1, EGL_HEIGHT, 1, EGL_TEXTURE_TARGET, EGL_NO_TEXTURE, EGL_TEXTURE_FORMAT, EGL_NO_TEXTURE, EGL_NONE };
385   Вызывает checkf(Surface->eglWidth != 0, TEXT("eglWidth is ZERO; could be a problem!"))
386   Вызывает checkf(Surface->eglHeight != 0, TEXT("eglHeight is ZERO; could be a problem!"))
387   Записывает в pbufferAttribs[1] значение Surface->eglWidth
388   Записывает в pbufferAttribs[3] значение Surface->eglHeight
390   Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("AndroidEGL::CreateEGLRenderSurface(%d), eglSurface = eglCreatePbufferSurface(), %dx%d" ), int(bCreateWndSurface), pbufferAttribs[1], pbufferAttribs[3])
392   Записывает в Surface->eglSurface значение eglCreatePbufferSurface(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, pbufferAttribs)
393   Если (Surface->eglSurface== EGL_NO_SURFACE )
395     Вызывает checkf(Surface->eglSurface != EGL_NO_SURFACE, TEXT("eglCreatePbufferSurface error : 0x%x"), eglGetError())
396     Вызывает ResetInternal()
```

<a id="sym-1506915"></a>

## AndroidEGL::InitEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 401 · function

```
void AndroidEGL::InitEGL(APIVariant API)
```

AST с фрагментами · строки 401–537

```
403 Вызывает VERIFY_EGL_SCOPE()
406 Если (PImplData->Initalized)
408   Завершает вызов без значения
412 Записывает в check(PImplData->EGLDisplay.eglDisplay == EGL_NO_DISPLAY) PImplData->EGLDisplay.eglDisplay значение eglGetDisplay(EGL_DEFAULT_DISPLAY)
414 Вызывает checkf(PImplData->EGLDisplay.eglDisplay, TEXT(" eglGetDisplay error : 0x%x "), eglGetError())
416 Объявляет — EGLBoolean result = eglInitialize(PImplData->EGLDisplay.eglDisplay, 0 , 0);
417 Вызывает checkf( result == EGL_TRUE, TEXT("elgInitialize error: 0x%x "), eglGetError())
420 Объявляет — FString Extensions = ANSI_TO_TCHAR( eglQueryString( PImplData->EGLDisplay.eglDisplay, EGL_EXTENSIONS));
422 Вызывает UE_LOGF(LogAndroid, Log, "EGL Extensions: \n%ls", *Extensions)
424 Записывает в bSupportsKHRCreateContext значение Extensions.Contains(TEXT("EGL_KHR_create_context"))
425 Записывает в bSupportsKHRSurfacelessContext значение Extensions.Contains(TEXT("EGL_KHR_surfaceless_context"))
426 Записывает в bSupportsKHRNoErrorContext значение Extensions.Contains(TEXT("EGL_KHR_create_context_no_error"))
427 Записывает в bSupportsEXTRobustContext значение Extensions.Contains(TEXT("EGL_EXT_create_context_robustness"))
429 Если (API == AV_OpenGLES)
431   Записывает в result значение eglBindAPI(EGL_OPENGL_ES_API)
433 Иначе
433   Если (API == AV_OpenGLCore)
435     Записывает в result значение eglBindAPI(EGL_OPENGL_API)
437   Иначе
439     Вызывает checkf( 0, TEXT("Attempt to initialize EGL with unexpected API type"))
442 Вызывает checkf( result == EGL_TRUE, TEXT("eglBindAPI error: 0x%x "), eglGetError())
444 Ветка препроцессора — #if ENABLE_CONFIG_FILTER
446   Объявляет — EGLConfig* EGLConfigList = NULL;
447   Записывает в result значение eglChooseConfig(PImplData->EGLDisplay.eglDisplay, Attributes, NULL, 0, &PImplData->EGLDisplay.eglNumConfigs)
448   Если (result)
450     Объявляет — int NumConfigs = PImplData->EGLDisplay.eglNumConfigs;
451     Записывает в EGLConfigList значение new EGLConfig[NumConfigs]
452     Записывает в result значение eglChooseConfig(PImplData->EGLDisplay.eglDisplay, Attributes, EGLConfigList, NumConfigs, &PImplData->EGLDisplay.eglNumConfigs)
454   Если (!result)
456     Вызывает ResetInternal()
459   Вызывает checkf(result == EGL_TRUE , TEXT(" eglChooseConfig error: 0x%x"), eglGetError())
461   Вызывает checkf(PImplData->EGLDisplay.eglNumConfigs != 0 ,TEXT(" eglChooseConfig num EGLConfigLists is 0 . error: 0x%x"), eglGetError())
463   Объявляет — int ResultValue = 0 ;
464   Объявляет — bool haveConfig = false;
465   Объявляет — int64 score = LONG_MAX;
466   Цикл — for (uint32_t i = 0; i < PImplData->EGLDisplay.eglNumConfigs; i++)
468     Объявляет — int64 currScore = 0;
469     Объявляет — int r, g, b, a, d, s, sb, sc, nvi;
470     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_RED_SIZE, &ResultValue)
470     Записывает в r значение ResultValue
471     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_GREEN_SIZE, &ResultValue)
471     Записывает в g значение ResultValue
472     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_BLUE_SIZE, &ResultValue)
472     Записывает в b значение ResultValue
473     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_ALPHA_SIZE, &ResultValue)
473     Записывает в a значение ResultValue
474     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_DEPTH_SIZE, &ResultValue)
474     Записывает в d значение ResultValue
475     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_STENCIL_SIZE, &ResultValue)
475     Записывает в s значение ResultValue
476     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_SAMPLE_BUFFERS, &ResultValue)
476     Записывает в sb значение ResultValue
477     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_SAMPLES, &ResultValue)
477     Записывает в sc значение ResultValue
481     Объявляет — int bNonLinearDepth = 0;
482     Если (eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_DEPTH_ENCODING_NV, &ResultValue))
484       Записывает в bNonLinearDepth значение (ResultValue == EGL_DEPTH_ENCODING_NONLINEAR_NV) ? 1 : 0
486     Иначе
489       Вызывает GetError()
493     Записывает в currScore значение 0
494     Обновляет currScore операцией |= с ((int64)FPlatformMath::Min(FPlatformMath::Abs(sb - PImplData->EGLDisplay.Parms.sampleBuffers), 15)) << 29
495     Обновляет currScore операцией |= с ((int64)FPlatformMath::Min(FPlatformMath::Abs(sc - PImplData->EGLDisplay.Parms.sampleSamples), 31)) << 24
496     Обновляет currScore операцией |= с FPlatformMath::Min( FPlatformMath::Abs(r - PImplData->EGLDisplay.Parms.redSize) + FPlatformMath::Abs(g - PImplData->EGLDisplay.Parms.greenSize) + FPlatformMath::Abs(b - PImplData->EGLDisplay.Parms.blueSize), 127) << 17
500     Обновляет currScore операцией |= с FPlatformMath::Min(FPlatformMath::Abs(d - PImplData->EGLDisplay.Parms.depthSize), 63) << 11
501     Обновляет currScore операцией |= с FPlatformMath::Min(FPlatformMath::Abs(1 - bNonLinearDepth), 1) << 10
502     Обновляет currScore операцией |= с FPlatformMath::Min(FPlatformMath::Abs(s - PImplData->EGLDisplay.Parms.stencilSize), 31) << 6
503     Обновляет currScore операцией |= с FPlatformMath::Min(FPlatformMath::Abs(a - PImplData->EGLDisplay.Parms.alphaSize), 31) << 0
505     Ветка препроцессора — #if ENABLE_EGL_DEBUG
506       Вызывает LogConfigInfo(EGLConfigList[i])
509     Если (currScore < score || !haveConfig)
511       Записывает в PImplData->EGLDisplay.eglConfigParam значение EGLConfigList[i]
512       Записывает в PImplData->EGLDisplay.DepthSize значение d
513       Записывает в haveConfig значение true
514       Записывает в score значение currScore
515       Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[i], EGL_NATIVE_VISUAL_ID, &ResultValue)
516       Записывает в PImplData->EGLDisplay.NativeVisualID значение ResultValue
519   Вызывает check(haveConfig)
520   Операция — delete[] EGLConfigList
521   Ветка препроцессора — #else
523     Объявляет — EGLConfig EGLConfigList[1];
524     Если (!( result = eglChooseConfig(PImplData->EGLDisplay.eglDisplay, Attributes, EGLConfigList, 1, &PImplData->EGLDisplay.eglNumConfigs)))
526       Вызывает ResetInternal()
529     Вызывает checkf(result == EGL_TRUE , TEXT(" eglChooseConfig error: 0x%x"), eglGetError())
531     Вызывает checkf(PImplData->EGLDisplay.eglNumConfigs != 0 ,TEXT(" eglChooseConfig num EGLConfigLists is 0 . error: 0x%x"), eglGetError())
532     Записывает в PImplData->EGLDisplay.eglConfigParam значение EGLConfigList[0]
533     Объявляет — int ResultValue = 0 ;
534     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[0], EGL_DEPTH_SIZE, &ResultValue)
534     Записывает в PImplData->EGLDisplay.DepthSize значение ResultValue
535     Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, EGLConfigList[0], EGL_NATIVE_VISUAL_ID, &ResultValue)
535     Записывает в PImplData->EGLDisplay.NativeVisualID значение ResultValue
```

<a id="sym-1506916"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 540 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Комментарий исходника

```
call out to JNI to see if the application was packaged for XRImmersiveHMD
```

<a id="sym-1506917"></a>

## AndroidEGL::SetRenderContextWindowSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 542 · function

```
void AndroidEGL::SetRenderContextWindowSurface(const TOptional<FAndroidWindow::FNativeAccessor> & WindowContainer)
```

AST · строки 542–576

```
544 Вызывает VERIFY_GL_SCOPE()
546 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::SetRenderContextWindowSurface  recreating context! tid: %d"), FPlatformTLS::GetCurrentThreadId())
548 Объявляет — FPlatformOpenGLSurfaceContext* Surface = PImplData->GetGLSurfaceFromWindowContainer(WindowContainer);
549 Если (!Surface)
551   Вызывает UE_LOGF(LogRHI, Warning, "AndroidEGL::SetRenderContextWindowSurface: no surface context available, aborting")
552   Завершает вызов без значения
555 Вызывает UnBindRender(Surface)
557 Вызывает SetCurrentContext(EGL_NO_CONTEXT, nullptr)
558 Объявляет — bool bCreateSurface = !AndroidThunkCpp_IsXRImmersiveHMDApplication();
560 Если (!FAndroidMisc::UseNewWindowBehavior())
563   Записывает в Surface->Window значение (ANativeWindow*)FAndroidWindow::GetHardwareWindow_EventThread()
565 Иначе
567   Вызывает check(WindowContainer.IsSet())
568   Записывает в Surface->Window значение WindowContainer->GetANativeWindow()
570 Вызывает check(Surface->Window)
572 Вызывает InitRenderSurface(false, bCreateSurface, Surface)
573 Вызывает SetCurrentRenderingContext(Surface)
575 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::SetRenderContextWindowSurface  DONE! tid: %d"), FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-1506918"></a>

## AndroidEGL::ResizeRenderContextSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 578 · function

```
void AndroidEGL::ResizeRenderContextSurface(FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 578–603

```
580 Вызывает VERIFY_GL_SCOPE()
583 Если (Surface->eglWidth != (Surface->CachedWindowRect.Right - Surface->CachedWindowRect.Left) || Surface->eglHeight != (Surface->CachedWindowRect.Bottom - Surface->CachedWindowRect.Top))
586   Вызывает UE_LOGF(LogAndroid, Log, "AndroidEGL::ResizeRenderContextSurface, Surface->Window=%p, Surface->eglWidth=%d, Surface->eglHeight=%d!, CachedWidth=%d, CachedHeight=%d, tid: %d", Surface->Window, Surface->eglWidth, Surface->eglHeight, (Surface->CachedWindowRect.Right - Surface->CachedWindowRect.Left), (Surface->CachedWindowRect.Bottom - Surface->CachedWindowRect.Top), FPlatformTLS::GetCurrentThreadId() )
595   Вызывает UnBindRender(Surface)
598   Объявляет — bool bCreateSurface = !AndroidThunkCpp_IsXRImmersiveHMDApplication();
599   Вызывает InitRenderSurface(false, bCreateSurface, Surface)
600   Вызывает SetCurrentRenderingContext(Surface)
```

<a id="sym-1506919"></a>

## AndroidEGL::GetInstance

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 605 · function

```
AndroidEGL * AndroidEGL::GetInstance()
```

AST · строки 605–613

```
607 Если (!Singleton)
609   Записывает в Singleton значение new AndroidEGL()
612 Возвращает Singleton
```

<a id="sym-1506920"></a>

## AndroidEGL::DestroyBackBuffer

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 615 · function

```
void AndroidEGL::DestroyBackBuffer(FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 615–624

```
617 Если (Surface->ViewportFramebuffer)
619   Вызывает VERIFY_GL_SCOPE()
620   Вызывает glDeleteFramebuffers(1, &Surface->ViewportFramebuffer)
622   Записывает в Surface->ViewportFramebuffer значение 0
```

<a id="sym-1506921"></a>

## AndroidEGL::InitBackBuffer

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 627 · function

```
void AndroidEGL::InitBackBuffer(struct FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 627–645

```
629 Если (Surface == nullptr)
631   Если (!FAndroidMisc::UseNewWindowBehavior())
633     Записывает в Surface значение FindSurfaceContextFromWindow(nullptr)
635   Иначе
637     Завершает вызов без значения
641 Вызывает check(Surface)
642 Вызывает check(Surface->ViewportFramebuffer == 0)
643 Вызывает VERIFY_GL_SCOPE()
644 Вызывает glGenFramebuffers(1, &Surface->ViewportFramebuffer)
```

<a id="sym-1506922"></a>

## AndroidThunkCpp_SetDesiredViewSize

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 647 · prototype

```
void AndroidThunkCpp_SetDesiredViewSize(int32 Width,int32 Height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506923"></a>

## AndroidEGL::InitRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 649 · function

```
void AndroidEGL::InitRenderSurface(bool bUseSmallSurface,bool bCreateWndSurface,FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 649–726

```
651 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface %d, %d"), int(bUseSmallSurface), int(bCreateWndSurface))
652 Если (Surface == nullptr)
655   Записывает в Surface значение FindSurfaceContextFromWindow(nullptr)
658 Если (FAndroidMisc::UseNewWindowBehavior())
660   Записывает в bUseSmallSurface значение true
661   Записывает в bCreateWndSurface значение false
664   Если (Surface->Window)
666     Записывает в bUseSmallSurface значение false
667     Записывает в bCreateWndSurface значение true
668     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface window %p was supplied %d, %d"), Surface->Window, int(bUseSmallSurface), int(bCreateWndSurface))
670   Иначе
672     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface null native window was supplied %d, %d"), int(bUseSmallSurface), int(bCreateWndSurface))
676 Иначе
679   Вызывает check(Surface->Window)
682 Объявляет — int32 Width = 8, Height = 8;
683 Если (!bUseSmallSurface)
685   Объявляет — FPlatformRect WindowSize = FAndroidWindow::GetScreenRect();
687   Если (Surface->CachedWindowRect.Right > 0 && Surface->CachedWindowRect.Bottom > 0)
690     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface, Using CachedWindowRect, left: %d, top: %d, right: %d, bottom: %d "), Surface->CachedWindowRect.Left, Surface->CachedWindowRect.Top, Surface->CachedWindowRect.Right, Surface->CachedWindowRect.Bottom)
691     Записывает в WindowSize значение Surface->CachedWindowRect
693   Ветка препроцессора — #if USE_ANDROID_STANDALONE
694     Если (WindowSize.Left != 0 || WindowSize.Top != 0)
696       Вызывает STANDALONE_DEBUG_LOGf(LogAndroid, TEXT("AndroidEGL::InitRenderSurface, WARNING!!! WindowSize is offset, left: %d, top: %d, right: %d, bottom: %d "), WindowSize.Left, WindowSize.Top, WindowSize.Right, WindowSize.Bottom)
698     Записывает в Width значение WindowSize.Right - WindowSize.Left
699     Записывает в Height значение WindowSize.Bottom - WindowSize.Top
701     Если (Surface->Window)
703       Записывает в Width значение ANativeWindow_getWidth(Surface->Window)
704       Записывает в Height значение ANativeWindow_getHeight(Surface->Window)
706     Ветка препроцессора — #else
708       Записывает в Width значение WindowSize.Right
709       Записывает в Height значение WindowSize.Bottom
711       Вызывает AndroidThunkCpp_SetDesiredViewSize(Width, Height)
714   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface, Using width: %d, height %d "), Width, Height)
717 Если (Surface->Window)
719   Объявляет — FIntVector2 OriginalWindowSize(ANativeWindow_getWidth(Surface->Window), ANativeWindow_getHeight(Surface->Window));
721   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::InitRenderSurface, setting wnd: %p, width: %d->%d, height %d->%d "), Surface->Window, OriginalWindowSize.X, Width, OriginalWindowSize.Y, Height)
722   Вызывает ANativeWindow_setBuffersGeometry(Surface->Window, Width, Height, PImplData->EGLDisplay.NativeVisualID)
725 Вызывает CreateEGLRenderSurface(Surface, bCreateWndSurface)
```

<a id="sym-1506924"></a>

## AndroidEGL::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 730 · function

```
void AndroidEGL::Init(APIVariant API,uint32 MajorVersion,uint32 MinorVersion)
```

AST · строки 730–823

```
732 Вызывает check(IsInGameThread())
733 Объявляет — const bool bDebug = IsOGLDebugOutputEnabled();
734 Объявляет — const FString* ConfigRulesForceRobustGLContext = FAndroidMisc::GetConfigRulesVariable(TEXT("ForceRobustGLContext"));
735 Объявляет — bool bWantsRobustGLContext = ConfigRulesForceRobustGLContext && ConfigRulesForceRobustGLContext->Equals("true", ESearchCase::IgnoreCase);
737 Объявляет — FString RobustArg;
738 Если (FParse::Value(FCommandLine::Get(), TEXT("-OpenGLRobustContext="), RobustArg))
740   Записывает в bWantsRobustGLContext значение RobustArg.Contains(TEXT("1"))
743 Если (PImplData->Initalized)
745   Вызывает ensure(bDebug == PImplData->RenderingContext.bIsDebug)
746   Завершает вызов без значения
749 Вызывает InitEGL(API)
750 Записывает в PImplData->RenderingContext.bIsDebug значение bDebug
751 Если (bSupportsKHRCreateContext)
753   Объявляет — const uint32 MaxElements = 16;
754   Объявляет — uint32 Flags = 0;
756   Обновляет Flags операцией |= с PImplData->RenderingContext.bIsDebug ? EGL_CONTEXT_OPENGL_DEBUG_BIT_KHR : 0
758   Записывает в ContextAttributes значение new int[MaxElements]
759   Объявляет — uint32 Element = 0;
761   Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_MAJOR_VERSION_KHR
762   Записывает в ContextAttributes[Element++] значение MajorVersion
763   Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_MINOR_VERSION_KHR
764   Записывает в ContextAttributes[Element++] значение MinorVersion
765   Ветка препроцессора — #if USE_ANDROID_EGL_NO_ERROR_CONTEXT
766     Если (bSupportsKHRNoErrorContext && AndroidThunkCpp_IsXRImmersiveHMDApplication())
768       Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_OPENGL_NO_ERROR_KHR
769       Записывает в ContextAttributes[Element++] значение EGL_TRUE
773   Записывает в bIsEXTRobustContextActive значение bSupportsEXTRobustContext && bWantsRobustGLContext
774   Если (bIsEXTRobustContextActive)
776     Вызывает UE_LOGF(LogAndroid, Log, "Enabling: EGL_CONTEXT_OPENGL_ROBUST_ACCESS_EXT")
777     Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_OPENGL_ROBUST_ACCESS_EXT
778     Записывает в ContextAttributes[Element++] значение EGL_TRUE
781   Если (API == AV_OpenGLCore)
783     Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_OPENGL_PROFILE_MASK_KHR
784     Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_OPENGL_CORE_PROFILE_BIT_KHR
786   Записывает в ContextAttributes[Element++] значение EGL_CONTEXT_FLAGS_KHR
787   Записывает в ContextAttributes[Element++] значение Flags
788   Записывает в ContextAttributes[Element++] значение EGL_NONE
790   Вызывает checkf( Element <= MaxElements, TEXT("Too many elements in config list"))
792 Иначе
795   Записывает в ContextAttributes значение new int[3]
796   Записывает в ContextAttributes[0] значение EGL_CONTEXT_CLIENT_VERSION
797   Записывает в ContextAttributes[1] значение 2
798   Записывает в ContextAttributes[2] значение EGL_NONE
801 Объявляет — bool bSuccess = InitContexts();
804 Если (!bSuccess && ContextAttributes[3] > 1)
806   Обновляет ContextAttributes[3] операцией -= с 1
808   Записывает в bSuccess значение InitContexts()
810   Если (!bSuccess)
814     Записывает в ContextAttributes[0] значение EGL_CONTEXT_CLIENT_VERSION
815     Записывает в ContextAttributes[1] значение 2
816     Записывает в ContextAttributes[2] значение EGL_NONE
818     Записывает в bSuccess значение InitContexts()
822 Записывает в PImplData->Initalized значение true
```

<a id="sym-1506925"></a>

## AndroidEGL::~AndroidEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 825 · function

```
AndroidEGL::~AndroidEGL()
```

AST · строки 825–829

```
827 Операция — delete PImplData
828 Операция — delete []ContextAttributes
```

<a id="sym-1506926"></a>

## AndroidEGL::DestroyContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 831 · function

```
void AndroidEGL::DestroyContext(EGLContext InContext)
```

AST · строки 831–838

```
833 Вызывает VERIFY_EGL_SCOPE()
834 Если (InContext != EGL_NO_CONTEXT)
836   Вызывает eglDestroyContext(PImplData->EGLDisplay.eglDisplay, InContext)
```

<a id="sym-1506927"></a>

## AndroidEGL::CreateContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 840 · function

```
EGLContext AndroidEGL::CreateContext(EGLContext InParentContext)
```

AST · строки 840–844

```
842 Вызывает VERIFY_EGL_SCOPE()
843 Возвращает eglCreateContext(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, InParentContext, ContextAttributes)
```

<a id="sym-1506928"></a>

## AndroidEGL::GetError

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 846 · function

```
int32 AndroidEGL::GetError()
```

Возвращает результат eglGetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 846–849

```
848 Возвращает eglGetError()
```

<a id="sym-1506929"></a>

## AndroidEGL::IsInitialized

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 851 · function

```
bool AndroidEGL::IsInitialized()
```

AST · строки 851–854

```
853 Возвращает PImplData->Initalized
```

<a id="sym-1506930"></a>

## AndroidEGL::GetCurrentContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 856 · function

```
EGLContext AndroidEGL::GetCurrentContext()
```

AST · строки 856–860

```
858 Вызывает VERIFY_EGL_SCOPE()
859 Возвращает eglGetCurrentContext()
```

<a id="sym-1506931"></a>

## AndroidEGL::GetCurrentSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 862 · function

```
EGLSurface AndroidEGL::GetCurrentSurface(EGLint readdraw)
```

AST · строки 862–866

```
864 Вызывает VERIFY_EGL_SCOPE()
865 Возвращает eglGetCurrentSurface(readdraw)
```

<a id="sym-1506932"></a>

## AndroidEGL::GetDisplay

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 868 · function

```
EGLDisplay AndroidEGL::GetDisplay() const
```

AST · строки 868–871

```
870 Возвращает PImplData->EGLDisplay.eglDisplay
```

<a id="sym-1506933"></a>

## AndroidEGL::GetSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 873 · function

```
EGLSurface AndroidEGL::GetSurface() const
```

AST · строки 873–877

```
875 Объявляет — FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(nullptr);
876 Возвращает Surface->eglSurface
```

<a id="sym-1506934"></a>

## AndroidEGL::GetConfig

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 879 · function

```
EGLConfig AndroidEGL::GetConfig() const
```

AST · строки 879–882

```
881 Возвращает PImplData->EGLDisplay.eglConfigParam
```

<a id="sym-1506935"></a>

## AndroidEGL::IsUsingWindowedSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 884 · function

```
bool AndroidEGL::IsUsingWindowedSurface() const
```

AST · строки 884–888

```
886 Объявляет — FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(nullptr);
887 Возвращает Surface->bIsWndSurface
```

<a id="sym-1506936"></a>

## AndroidEGL::GetSwapIntervalRange

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 890 · function

```
void AndroidEGL::GetSwapIntervalRange(EGLint & OutMinSwapInterval,EGLint & OutMaxSwapInterval) const
```

AST · строки 890–894

```
892 Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, EGL_MIN_SWAP_INTERVAL, &OutMinSwapInterval)
893 Вызывает eglGetConfigAttrib(PImplData->EGLDisplay.eglDisplay, PImplData->EGLDisplay.eglConfigParam, EGL_MAX_SWAP_INTERVAL, &OutMaxSwapInterval)
```

<a id="sym-1506937"></a>

## AndroidEGL::GetNativeWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 897 · function

```
ANativeWindow * AndroidEGL::GetNativeWindow() const
```

AST · строки 897–901

```
899 Объявляет — FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(nullptr);
900 Возвращает Surface->Window
```

<a id="sym-1506938"></a>

## AndroidEGL::InitContexts

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 903 · function

```
bool AndroidEGL::InitContexts()
```

AST · строки 903–907

```
905 Записывает в PImplData->RenderingContext.eglContext значение CreateContext(EGL_NO_CONTEXT)
906 Возвращает PImplData->RenderingContext.eglContext != EGL_NO_CONTEXT
```

<a id="sym-1506939"></a>

## AndroidEGL::AcquireCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 909 · function

```
void AndroidEGL::AcquireCurrentRenderingContext()
```

Передаёт управление SetCurrentRenderingContext с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 909–913

```
912 Вызывает SetCurrentRenderingContext(nullptr)
```

<a id="sym-1506940"></a>

## AndroidEGL::SetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 915 · function

```
void AndroidEGL::SetCurrentRenderingContext(FPlatformOpenGLSurfaceContext * InSurface)
```

Передаёт управление SetCurrentContext с аргументами PImplData->RenderingContext.eglContext, InSurface. Сам вызов записан как отдельная инструкция.

AST · строки 915–918

```
917 Вызывает SetCurrentContext(PImplData->RenderingContext.eglContext, InSurface)
```

<a id="sym-1506941"></a>

## AndroidEGL::ReleaseContextOwnership

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 920 · function

```
void AndroidEGL::ReleaseContextOwnership()
```

AST · строки 920–931

```
922 Если (PlatformOpenGLThreadHasRenderingContext())
924   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::  ReleaseContextOwnership,  thread releasing rendering context tid: %d"), FPlatformTLS::GetCurrentThreadId())
925   Вызывает SetCurrentContext(EGL_NO_CONTEXT, nullptr)
927 Иначе
929   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::  ReleaseContextOwnership,  rendering context was not current to this thread tid: %d"), FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-1506942"></a>

## AndroidEGL::Terminate

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 933 · function

```
void AndroidEGL::Terminate()
```

AST · строки 933–953

```
935 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL:: Terminate! tid: %d"), FPlatformTLS::GetCurrentThreadId())
937 Вызывает ResetDisplay()
939 Вызывает DestroyContext(PImplData->RenderingContext.eglContext)
940 Вызывает PImplData->RenderingContext.Reset()
943 Объявляет — UE::TUniqueLock ScopeLock(PImplData->SurfacesMutex);
944 Перебор — for (TUniquePtr<FPlatformOpenGLSurfaceContext>& Surface : PImplData->GLSurfaces)
946   Вызывает DestroyBackBuffer(Surface.Get())
947   Вызывает DestroyRenderSurface(Surface.Get())
949 Вызывает PImplData->GLSurfaces.Empty()
952 Вызывает TerminateEGL()
```

<a id="sym-1506943"></a>

## AndroidEGL::ThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 955 · function

```
bool AndroidEGL::ThreadHasRenderingContext()
```

AST · строки 955–958

```
957 Возвращает GetCurrentContext() == PImplData->RenderingContext.eglContext
```

<a id="sym-1506944"></a>

## AndroidEGL::GetRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 960 · function

```
FPlatformOpenGLContext * AndroidEGL::GetRenderingContext()
```

Применяет унарный оператор & к PImplData->RenderingContext и возвращает результат.

AST · строки 960–963

```
962 Возвращает &PImplData->RenderingContext
```

<a id="sym-1506945"></a>

## AndroidEGL::GetSupportsNoErrorContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 965 · function

```
bool AndroidEGL::GetSupportsNoErrorContext()
```

AST · строки 965–968

```
967 Возвращает bSupportsKHRNoErrorContext
```

<a id="sym-1506946"></a>

## AndroidEGL::UnBindRender

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 970 · function

```
void AndroidEGL::UnBindRender(FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 970–976

```
972 Вызывает check(Surface)
973 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::UnBindRender(%p)"), Surface->Window)
974 Вызывает ResetDisplay()
975 Вызывает DestroyRenderSurface(Surface)
```

<a id="sym-1506947"></a>

## AndroidEGL::OnLostNativeWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 980 · function

```
void AndroidEGL::OnLostNativeWindow(FPlatformOpenGLSurfaceContext * Surface)
```

AST · строки 980–990

```
982 Вызывает check(FAndroidMisc::UseNewWindowBehavior())
984 Вызывает UnBindRender(Surface)
985 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("AndroidEGL::OnLostNativeWindow(native window = null (was %p) )"), Surface->Window)
986 Записывает в Surface->Window значение nullptr
988 Вызывает InitRenderSurface(true, false, Surface)
989 Вызывает SetCurrentRenderingContext(Surface)
```

<a id="sym-1506948"></a>

## FAndroidAppEntry::ReInitWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 993 · function

```
void FAndroidAppEntry::ReInitWindow(const TOptional<FAndroidWindow::FNativeAccessor> & WindowContainer)
```

AST · строки 993–1016

```
995 Вызывает check(IsInGameThread())
998 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("AndroidEGL::ReInitWindow()"))
1000 Записывает в GSystemResolution.bForceRefresh значение true
1005 Если (!AndroidEGL::GetInstance()->IsInitialized())
1007   Завершает вызов без значения
1011 Если (!FAndroidMisc::ShouldUseVulkan())
1014   Вызывает AndroidEGL::GetInstance()->RefreshWindowSize(WindowContainer)
```

<a id="sym-1506949"></a>

## AndroidEGL::RefreshWindowSize

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1018 · function

```
void AndroidEGL::RefreshWindowSize(const TOptional<FAndroidWindow::FNativeAccessor> & WindowContainer)
```

AST · строки 1018–1049

```
1020 Вызывает check(IsInGameThread())
1021 Вызывает check(!FAndroidMisc::ShouldUseVulkan())
1022 Объявляет — FPlatformRect WindowRect = FAndroidWindow::GetScreenRect();
1025 Объявляет — const FAndroidWindow* AndroidWindowPtr = nullptr;
1026 Если (FAndroidMisc::UseNewWindowBehavior() && WindowContainer.IsSet())
1028   Записывает в AndroidWindowPtr значение WindowContainer->Get()
1031 Вызывает ENQUEUE_RENDER_COMMAND(EGLResizeRenderContextSurface)( [this, WindowRect, AndroidWindowPtr](FRHICommandListImmediate& RHICmdList) mutable { RHICmdList.EnqueueLambda([this, WindowRect, AndroidWindowPtr](FRHICommandListImmediate&) mutable { FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(AndroidWindowPtr); if (!Surface) { UE_LOGF(LogAndroid, Warning, "AndroidEGL::RefreshWindowSize surface context not found, skipping resize"); return; } UE_LOGF(LogAndroid, Log, "AndroidEGL::RefreshWindowSize updating window size = %d, %d, cached size : %d, %d tid : %d", WindowRect.Right, WindowRect.Bottom, Surface->CachedWindowRect.Right, Surface->CachedWindowRect.Bottom, FPlatformTLS::GetCurrentThreadId()); Surface->CachedWindowRect = WindowRect; AndroidEGL::GetInstance()->ResizeRenderContextSurface(Surface); }); })
1048 Вызывает FlushRenderingCommands()
```

<a id="sym-1506950"></a>

## AndroidEGL::RefreshWindowSize::__anon5de4583c0302

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1033 · function

```
AndroidEGL::RefreshWindowSize::__anon5de4583c0302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 1033–1046

```
1032 Захват лямбды — [this, WindowRect, AndroidWindowPtr]
1034 Вызывает RHICmdList.EnqueueLambda([this, WindowRect, AndroidWindowPtr](FRHICommandListImmediate&) mutable { FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(AndroidWindowPtr); if (!Surface) { UE_LOGF(LogAndroid, Warning, "AndroidEGL::RefreshWindowSize surface context not found, skipping resize"); return; } UE_LOGF(LogAndroid, Log, "AndroidEGL::RefreshWindowSize updating window size = %d, %d, cached size : %d, %d tid : %d", WindowRect.Right, WindowRect.Bottom, Surface->CachedWindowRect.Right, Surface->CachedWindowRect.Bottom, FPlatformTLS::GetCurrentThreadId()); Surface->CachedWindowRect = WindowRect; AndroidEGL::GetInstance()->ResizeRenderContextSurface(Surface); })
```

<a id="sym-1506951"></a>

## AndroidEGL::RefreshWindowSize::__anon5de4583c0302::__anon5de4583c0402

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1035 · function

```
AndroidEGL::RefreshWindowSize::__anon5de4583c0302::__anon5de4583c0402(FRHICommandListImmediate&)
```

Лямбда AST · строки 1035–1045

```
1034 Захват лямбды — [this, WindowRect, AndroidWindowPtr]
1036 Объявляет — FPlatformOpenGLSurfaceContext* Surface = PImplData->GetSurfaceFromAndroidWindow(AndroidWindowPtr);
1037 Если (!Surface)
1039   Вызывает UE_LOGF(LogAndroid, Warning, "AndroidEGL::RefreshWindowSize surface context not found, skipping resize")
1040   Завершает вызов без значения
1042 Вызывает UE_LOGF(LogAndroid, Log, "AndroidEGL::RefreshWindowSize updating window size = %d, %d, cached size : %d, %d tid : %d", WindowRect.Right, WindowRect.Bottom, Surface->CachedWindowRect.Right, Surface->CachedWindowRect.Bottom, FPlatformTLS::GetCurrentThreadId())
1043 Записывает в Surface->CachedWindowRect значение WindowRect
1044 Вызывает AndroidEGL::GetInstance()->ResizeRenderContextSurface(Surface)
```

<a id="sym-1506952"></a>

## FAndroidAppEntry::OnPauseEvent

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1051 · function

```
void FAndroidAppEntry::OnPauseEvent()
```

AST · строки 1051–1058

```
1053 Объявляет — const auto& OnPauseCallback = FAndroidMisc::GetOnPauseCallback();
1054 Если (OnPauseCallback)
1056   Вызывает OnPauseCallback()
```

<a id="sym-1506953"></a>

## AndroidEGL::LogConfigInfo

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1060 · function

```
void AndroidEGL::LogConfigInfo(EGLConfig EGLConfigInfo)
```

AST · строки 1060–1094

```
1062 Вызывает VERIFY_EGL_SCOPE()
1063 Объявляет — EGLint ResultValue = 0 ;
1064 Объявляет — EGLDisplay eglDisplay = PImplData->EGLDisplay.eglDisplay;
1065 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_RED_SIZE, &ResultValue)
1065 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo : EGL_RED_SIZE :	%u" ), ResultValue )
1066 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_GREEN_SIZE, &ResultValue)
1066 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_GREEN_SIZE :	%u" ), ResultValue )
1067 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_BLUE_SIZE, &ResultValue)
1067 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_BLUE_SIZE :	%u" ), ResultValue )
1068 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_ALPHA_SIZE, &ResultValue)
1068 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_ALPHA_SIZE :	%u" ), ResultValue )
1069 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_DEPTH_SIZE, &ResultValue)
1069 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_DEPTH_SIZE :	%u" ), ResultValue )
1070 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_STENCIL_SIZE, &ResultValue)
1070 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_STENCIL_SIZE :	%u" ), ResultValue )
1071 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_SAMPLE_BUFFERS, &ResultValue)
1071 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_SAMPLE_BUFFERS :	%u" ), ResultValue )
1072 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_BIND_TO_TEXTURE_RGB, &ResultValue)
1072 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_BIND_TO_TEXTURE_RGB :	%u" ), ResultValue )
1073 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_SAMPLES, &ResultValue)
1073 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_SAMPLES :	%u" ), ResultValue )
1074 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_COLOR_BUFFER_TYPE, &ResultValue)
1074 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_COLOR_BUFFER_TYPE :	%u" ), ResultValue )
1075 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_CONFIG_CAVEAT, &ResultValue)
1075 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_CONFIG_CAVEAT :	%u" ), ResultValue )
1076 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_CONFIG_ID, &ResultValue)
1076 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_CONFIG_ID :	%u" ), ResultValue )
1077 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_CONFORMANT, &ResultValue)
1077 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_CONFORMANT :	%u" ), ResultValue )
1078 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_LEVEL, &ResultValue)
1078 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_LEVEL :	%u" ), ResultValue )
1079 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_LUMINANCE_SIZE, &ResultValue)
1079 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_LUMINANCE_SIZE :	%u" ), ResultValue )
1080 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_MAX_PBUFFER_WIDTH, &ResultValue)
1080 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_MAX_PBUFFER_WIDTH :	%u" ), ResultValue )
1081 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_MAX_PBUFFER_HEIGHT, &ResultValue)
1081 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_MAX_PBUFFER_HEIGHT :	%u" ), ResultValue )
1082 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_MAX_PBUFFER_PIXELS, &ResultValue)
1082 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_MAX_PBUFFER_PIXELS :	%u" ), ResultValue )
1083 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_MAX_SWAP_INTERVAL, &ResultValue)
1083 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_MAX_SWAP_INTERVAL :	%u" ), ResultValue )
1084 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_MIN_SWAP_INTERVAL, &ResultValue)
1084 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_MIN_SWAP_INTERVAL :	%u" ), ResultValue )
1085 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_NATIVE_RENDERABLE, &ResultValue)
1085 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_NATIVE_RENDERABLE :	%u" ), ResultValue )
1086 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_NATIVE_VISUAL_TYPE, &ResultValue)
1086 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_NATIVE_VISUAL_TYPE :	%u" ), ResultValue )
1087 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_NATIVE_VISUAL_ID, &ResultValue)
1087 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_NATIVE_VISUAL_ID :	%u" ), ResultValue )
1088 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_RENDERABLE_TYPE, &ResultValue)
1088 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_RENDERABLE_TYPE :	%u" ), ResultValue )
1089 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_SURFACE_TYPE, &ResultValue)
1089 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_SURFACE_TYPE :	%u" ), ResultValue )
1090 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_TRANSPARENT_TYPE, &ResultValue)
1090 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_TRANSPARENT_TYPE :	%u" ), ResultValue )
1091 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_TRANSPARENT_RED_VALUE, &ResultValue)
1091 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_TRANSPARENT_RED_VALUE :	%u" ), ResultValue )
1092 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_TRANSPARENT_GREEN_VALUE, &ResultValue)
1092 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_TRANSPARENT_GREEN_VALUE :	%u" ), ResultValue )
1093 Вызывает eglGetConfigAttrib(eglDisplay, EGLConfigInfo, EGL_TRANSPARENT_BLUE_VALUE, &ResultValue)
1093 Вызывает FPlatformMisc::LowLevelOutputDebugStringf( TEXT("EGLConfigInfo :EGL_TRANSPARENT_BLUE_VALUE :	%u" ), ResultValue )
```

<a id="sym-1506954"></a>

## AndroidEGL::UpdateBuffersTransform

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1096 · function

```
void AndroidEGL::UpdateBuffersTransform()
```

AST · строки 1096–1136

```
1098 Если (ANativeWindow_setBuffersTransform_API != nullptr && !IsOfflineSurfaceRequired())
1100   Объявляет — int32 BufferTransform = ANATIVEWINDOW_TRANSFORM_IDENTITY;
1102   Объявляет — EDeviceScreenOrientation ScreenOrientation = FPlatformMisc::GetDeviceOrientation();
1105   Если (ScreenOrientation == EDeviceScreenOrientation::Unknown)
1107     Вызывает FAndroidMisc::UpdateDeviceOrientation()
1108     Записывает в ScreenOrientation значение FPlatformMisc::GetDeviceOrientation()
1111   Выбор ветви — switch (ScreenOrientation)
1113     Ветка EDeviceScreenOrientation::Portrait
1114       Записывает в BufferTransform значение ANATIVEWINDOW_TRANSFORM_MIRROR_VERTICAL
1115       Выходит из ближайшего цикла или switch — break;
1117     Ветка EDeviceScreenOrientation::PortraitUpsideDown
1118       Записывает в BufferTransform значение ANATIVEWINDOW_TRANSFORM_MIRROR_HORIZONTAL
1119       Выходит из ближайшего цикла или switch — break;
1121     Ветка EDeviceScreenOrientation::LandscapeLeft
1122       Записывает в BufferTransform значение ANATIVEWINDOW_TRANSFORM_ROTATE_90 | ANATIVEWINDOW_TRANSFORM_MIRROR_VERTICAL
1123       Выходит из ближайшего цикла или switch — break;
1125     Ветка EDeviceScreenOrientation::LandscapeRight
1126       Записывает в BufferTransform значение ANATIVEWINDOW_TRANSFORM_ROTATE_90 | ANATIVEWINDOW_TRANSFORM_MIRROR_HORIZONTAL
1127       Выходит из ближайшего цикла или switch — break;
1129     Ветка default
1130       Вызывает ensureMsgf(false, TEXT("BufferTransform %d should be handled with no exception, otherwise wrong orientation could be displayed on device"), BufferTransform)
1131       Выходит из ближайшего цикла или switch — break;
1134   Вызывает ANativeWindow_setBuffersTransform_API(GetNativeWindow(), BufferTransform)
```

<a id="sym-1506955"></a>

## AndroidEGL::IsOfflineSurfaceRequired

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1138 · function

```
bool AndroidEGL::IsOfflineSurfaceRequired()
```

AST · строки 1138–1147

```
1140 Возвращает FAndroidMisc::SupportsBackbufferSampling() // force to use BlitFrameBuffer || CVarAndroidGLESFlipYMethod.GetValueOnAnyThread() == 2 // setBuffersTransform doesn't work on android 9 and below devices
		|| !(CVarAndroidGLESFlipYMethod.GetValueOnAnyThread() == 1 || FAndroidMisc::GetAndroidMajorVersion() >= 10)
		// setBuffersTransform doesn't work on arm and powerVR GPU devices || (CVarAndroidGLESFlipYMethod.GetValueOnAnyThread() == 0 && (GRHIVendorId == 0x13B5 || GRHIVendorId == 0x1010))
```

<a id="sym-1506956"></a>

## BlockOnLostWindowRenderCommand

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1152 · function

```
void BlockOnLostWindowRenderCommand(TSharedPtr<FEvent,ESPMode::ThreadSafe> RTBlockedTrigger)
```

AST · строки 1152–1204

```
1154 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_BlockOnLostWindowRenderCommand)
1155 Вызывает check(IsInRenderingThread())
1158 Объявляет — FGCScopeGuard GCGuard;
1160 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1161 Вызывает UE_LOGF(LogAndroid, Log, "Blocking renderer")
1162 Если (FAndroidMisc::ShouldUseVulkan())
1164   Если (IsRunningRHIInSeparateThread() && !RHICmdList.Bypass())
1166     Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock FlushRHIThread")
1167     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
1168     Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock DONE FlushRHIThread")
1171   Объявляет — const auto& OnReleaseWindowCallback = FAndroidMisc::GetOnReleaseWindowCallback();
1172   Если (OnReleaseWindowCallback)
1174     Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock release window callback")
1175     Вызывает OnReleaseWindowCallback()
1178   Вызывает RTBlockedTrigger->Trigger()
1180   Вызывает GAndroidWindowLock.Lock()
1181   Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock acquired window lock")
1182   Объявляет — const auto& OnReinitWindowCallback = FAndroidMisc::GetOnReInitWindowCallback();
1183   Если (OnReinitWindowCallback)
1185     Вызывает OnReinitWindowCallback(FAndroidWindow::GetHardwareWindow_EventThread())
1186     Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock updating window")
1188   Вызывает GAndroidWindowLock.Unlock()
1190 Иначе
1192   Вызывает RHICmdList.EnqueueLambda([RTBlockedTrigger](FRHICommandListImmediate&) { RTBlockedTrigger->Trigger(); GAndroidWindowLock.Lock(); UE_LOGF(LogAndroid, Log, "RendererBlock acquired window lock"); AndroidEGL::GetInstance()->SetRenderContextWindowSurface(TOptional<FAndroidWindow::FNativeAccessor>()); // FNativeAccessor is ignored with previous window behavior. UE_LOGF(LogAndroid, Log, "RendererBlock updating window"); GAndroidWindowLock.Unlock(); })
1201   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
1203 Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock released window lock")
```

<a id="sym-1506957"></a>

## BlockOnLostWindowRenderCommand::__anon5de4583c0502

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1193 · function

```
BlockOnLostWindowRenderCommand::__anon5de4583c0502(FRHICommandListImmediate&)
```

Лямбда AST · строки 1193–1200

```
1192 Захват лямбды — [RTBlockedTrigger]
1194 Вызывает RTBlockedTrigger->Trigger()
1195 Вызывает GAndroidWindowLock.Lock()
1196 Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock acquired window lock")
1197 Вызывает AndroidEGL::GetInstance()->SetRenderContextWindowSurface(TOptional<FAndroidWindow::FNativeAccessor>())
1198 Вызывает UE_LOGF(LogAndroid, Log, "RendererBlock updating window")
1199 Вызывает GAndroidWindowLock.Unlock()
```

<a id="sym-1506958"></a>

## SetSharedContextGameCommand

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1206 · function

```
void SetSharedContextGameCommand(TSharedPtr<FEvent,ESPMode::ThreadSafe> GTBlockedTrigger)
```

AST · строки 1206–1213

```
1208 Вызывает check(IsInGameThread())
1209 Объявляет — AndroidEGL* EGL = AndroidEGL::GetInstance();
1210 Вызывает EGL->SetCurrentContext(EGL_NO_CONTEXT, nullptr)
1212 Вызывает GTBlockedTrigger->Trigger()
```

<a id="sym-1506959"></a>

## IsInAndroidEventThread

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1215 · prototype

```
bool IsInAndroidEventThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1506960"></a>

## BlockRendering

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1216 · function

```
void BlockRendering()
```

AST · строки 1216–1250

```
1218 Вызывает check(IsInAndroidEventThread())
1219 Вызывает check(GIsRHIInitialized)
1221 Вызывает UE_LOGF(LogAndroid, Log, "Blocking renderer on suspended window.")
1223 Объявляет — TSharedPtr<FEvent, ESPMode::ThreadSafe> BlockedTrigger = MakeShareable(FPlatformProcess::GetSynchEventFromPool(), [](FEvent* EventToDelete) { FPlatformProcess::ReturnSynchEventToPool(EventToDelete); });
1228 Ветка препроцессора — #if !USE_ANDROID_ALTERNATIVE_SUSPEND
1230   Объявляет — FGraphEventRef GTBlockTask = FFunctionGraphTask::CreateAndDispatchWhenReady([BlockedTrigger]() { SetSharedContextGameCommand(BlockedTrigger); }, TStatId(), NULL, ENamedThreads::GameThread);
1235   Вызывает UE_LOGF(LogAndroid, Log, "Waiting for game thread to release EGL context/surface.")
1236   Вызывает BlockedTrigger->Wait()
1240 Объявляет — FGCScopeGuard GCGuard;
1242 Объявляет — FGraphEventRef RTBlockTask = FFunctionGraphTask::CreateAndDispatchWhenReady([BlockedTrigger]() { BlockOnLostWindowRenderCommand(BlockedTrigger); }, TStatId(), NULL, ENamedThreads::GetRenderThread());
1248 Вызывает UE_LOGF(LogAndroid, Log, "Waiting for renderer to encounter blocking command.")
1249 Вызывает BlockedTrigger->Wait()
```

<a id="sym-1506961"></a>

## BlockRendering::__anon5de4583c0602

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1224 · function

```
BlockRendering::__anon5de4583c0602(FEvent* EventToDelete)
```

Лямбда AST · строки 1224–1226

```
1223 Захват лямбды — []
1225 Вызывает FPlatformProcess::ReturnSynchEventToPool(EventToDelete)
```

<a id="sym-1506962"></a>

## BlockRendering::__anon5de4583c0702

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1231 · function

```
BlockRendering::__anon5de4583c0702()
```

Лямбда AST · строки 1231–1233

```
1230 Захват лямбды — [BlockedTrigger]
1232 Вызывает SetSharedContextGameCommand(BlockedTrigger)
```

<a id="sym-1506963"></a>

## BlockRendering::__anon5de4583c0802

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.cpp, строка 1243 · function

```
BlockRendering::__anon5de4583c0802()
```

Лямбда AST · строки 1243–1245

```
1242 Захват лямбды — [BlockedTrigger]
1244 Вызывает BlockOnLostWindowRenderCommand(BlockedTrigger)
```

<a id="sym-1506964"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEGL,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1506965"></a>

## EGLConfigParms::EGLConfigParms

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 55 · function

```
EGLConfigParms::EGLConfigParms()
```

AST · строки 55–68

```
58 Объявляет — int DepthBufferPreference = (int)FAndroidWindow::GetDepthBufferPreference();
59 Если (DepthBufferPreference > 0)
61   Записывает в depthSize значение DepthBufferPreference
64 Если (FAndroidMisc::GetMobilePropagateAlphaSetting() > 0)
66   Записывает в alphaSize значение 8
```

<a id="sym-1506966"></a>

## FPlatformOpenGLContext::FPlatformOpenGLContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 88 · function

```
FPlatformOpenGLContext::FPlatformOpenGLContext()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Reset()
```

<a id="sym-1506967"></a>

## FPlatformOpenGLContext::Reset

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 93 · function

```
void FPlatformOpenGLContext::Reset()
```

AST · строки 93–98

```
95 Записывает в eglContext значение EGL_NO_CONTEXT
96 Записывает в DefaultVertexArrayObject значение 0
97 Записывает в bIsDebug значение false
```

<a id="sym-1506968"></a>

## FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 108 · prototype

```
FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext(void * InWindowHandle)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506900)

<a id="sym-1506969"></a>

## FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 109 · prototype

```
FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext(TOptional<FAndroidWindow::FNativeAccessor> WindowContainerIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1506970"></a>

## FPlatformOpenGLSurfaceContext::GetSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 128 · function

```
EGLSurface FPlatformOpenGLSurfaceContext::GetSurface() const
```

AST · строки 128–128

```
128 Возвращает eglSurface
```

<a id="sym-1506971"></a>

## FPlatformOpenGLSurfaceContext::GetAndroidWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 135 · function

```
FAndroidWindow * FPlatformOpenGLSurfaceContext::GetAndroidWindow()
```

AST · строки 135–135

```
135 Возвращает AndroidWindow
```

<a id="sym-1506972"></a>

## FPlatformOpenGLSurfaceContext::IsUsingWindowedSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 137 · function

```
bool FPlatformOpenGLSurfaceContext::IsUsingWindowedSurface() const
```

AST · строки 137–137

```
137 Возвращает bIsWndSurface
```

<a id="sym-1506973"></a>

## FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 139 · function

```
FPlatformOpenGLSurfaceContext::FPlatformOpenGLSurfaceContext()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает Reset()
```

<a id="sym-1506974"></a>

## FPlatformOpenGLSurfaceContext::Reset

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 144 · function

```
void FPlatformOpenGLSurfaceContext::Reset()
```

AST · строки 144–159

```
146 Записывает в ViewportFramebuffer значение 0
147 Записывает в BackBufferResource значение 0
148 Записывает в BackBufferTarget значение 0
149 Записывает в CachedWindowRect значение FPlatformRect()
150 Записывает в TargetDirty значение false
151 Записывает в eglFormat значение -1
152 Записывает в eglSurface значение EGL_NO_SURFACE
153 Записывает в eglWidth значение 8
154 Записывает в eglHeight значение 8
155 Записывает в eglRatio значение 0
156 Записывает в Window значение nullptr
157 Записывает в AndroidWindow значение nullptr
158 Записывает в bIsWndSurface значение false
```

<a id="sym-1506975"></a>

## AndroidEGL::GetInstance

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 171 · prototype

```
AndroidEGL * AndroidEGL::GetInstance()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506919)

<a id="sym-1506976"></a>

## AndroidEGL::~AndroidEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 172 · prototype

```
AndroidEGL::~AndroidEGL()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506925)

<a id="sym-1506977"></a>

## AndroidEGL::IsInitialized

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 174 · prototype

```
bool AndroidEGL::IsInitialized()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506929)

<a id="sym-1506978"></a>

## AndroidEGL::InitBackBuffer

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 176 · prototype

```
void AndroidEGL::InitBackBuffer(struct FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506921)

<a id="sym-1506979"></a>

## AndroidEGL::DestroyBackBuffer

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 177 · prototype

```
void AndroidEGL::DestroyBackBuffer(struct FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506920)

<a id="sym-1506980"></a>

## AndroidEGL::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 179 · prototype

```
void AndroidEGL::Init(APIVariant API,uint32 MajorVersion,uint32 MinorVersion)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506924)

<a id="sym-1506981"></a>

## AndroidEGL::UnBindRender

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 181 · prototype

```
void AndroidEGL::UnBindRender(struct FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506946)

<a id="sym-1506982"></a>

## AndroidEGL::OnLostNativeWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 182 · prototype

```
void AndroidEGL::OnLostNativeWindow(FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506947)

<a id="sym-1506983"></a>

## AndroidEGL::Terminate

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 184 · prototype

```
void AndroidEGL::Terminate()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506942)

<a id="sym-1506984"></a>

## AndroidEGL::InitRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 189 · prototype

```
void AndroidEGL::InitRenderSurface(bool bUseSmallSurface,bool bCreateWndSurface,FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506923)

Комментарий исходника

```
Initialize the surface of the context.
when using the new window locking behavior, if WindowContainer is not set an off screen surface will be used.
TODO: remove bCreateWndSurface (and possibly bUseSmallSurface), these can be inferred from WindowContainer.
```

<a id="sym-1506985"></a>

## AndroidEGL::UpdateBuffersTransform

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 190 · prototype

```
void AndroidEGL::UpdateBuffersTransform()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506954)

<a id="sym-1506986"></a>

## AndroidEGL::IsOfflineSurfaceRequired

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 191 · prototype

```
bool AndroidEGL::IsOfflineSurfaceRequired()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506955)

<a id="sym-1506987"></a>

## AndroidEGL::IsUsingRobustContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 193 · function

```
bool AndroidEGL::IsUsingRobustContext() const
```

AST · строки 193–193

```
193 Возвращает bIsEXTRobustContextActive
```

<a id="sym-1506988"></a>

## AndroidEGL::GetDisplay

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 195 · prototype

```
EGLDisplay AndroidEGL::GetDisplay() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506932)

<a id="sym-1506989"></a>

## AndroidEGL::GetSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 196 · prototype

```
EGLSurface AndroidEGL::GetSurface() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506933)

<a id="sym-1506990"></a>

## AndroidEGL::GetConfig

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 197 · prototype

```
EGLConfig AndroidEGL::GetConfig() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506934)

<a id="sym-1506991"></a>

## AndroidEGL::GetNativeWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 198 · prototype

```
ANativeWindow * AndroidEGL::GetNativeWindow() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506937)

<a id="sym-1506992"></a>

## AndroidEGL::GetSwapIntervalRange

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 199 · prototype

```
void AndroidEGL::GetSwapIntervalRange(EGLint & OutMinSwapInterval,EGLint & OutMaxSwapInterval) const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506936)

<a id="sym-1506993"></a>

## AndroidEGL::CreateContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 201 · prototype

```
EGLContext AndroidEGL::CreateContext(EGLContext InParentContext)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506927)

<a id="sym-1506994"></a>

## AndroidEGL::GetError

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 202 · prototype

```
int32 AndroidEGL::GetError()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506928)

<a id="sym-1506995"></a>

## AndroidEGL::SetCurrentContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 203 · prototype

```
EGLBoolean AndroidEGL::SetCurrentContext(EGLContext InContext,FPlatformOpenGLSurfaceContext * InSurfaceInfo)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506912)

<a id="sym-1506996"></a>

## AndroidEGL::AcquireCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 205 · prototype

```
void AndroidEGL::AcquireCurrentRenderingContext()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506939)

<a id="sym-1506997"></a>

## AndroidEGL::ReleaseContextOwnership

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 206 · prototype

```
void AndroidEGL::ReleaseContextOwnership()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506941)

<a id="sym-1506998"></a>

## AndroidEGL::SetWaitingForWindowCreated

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 209 · function

```
void AndroidEGL::SetWaitingForWindowCreated(bool bWaiting)
```

Передаёт управление bWaitingForWindowCreated.store с аргументами bWaiting. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает bWaitingForWindowCreated.store(bWaiting)
```

<a id="sym-1506999"></a>

## AndroidEGL::IsWaitingForWindowCreated

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 210 · function

```
bool AndroidEGL::IsWaitingForWindowCreated() const
```

Возвращает результат bWaitingForWindowCreated.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает bWaitingForWindowCreated.load()
```

<a id="sym-1507000"></a>

## AndroidEGL::GetCurrentContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 212 · prototype

```
EGLContext AndroidEGL::GetCurrentContext()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506930)

