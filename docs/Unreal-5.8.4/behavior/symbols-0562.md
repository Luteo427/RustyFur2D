# Записи 561001–562000

[По модулям](README.md) · [Предыдущий том](symbols-0561.md) · [Следующий том](symbols-0563.md)

<a id="sym-561001"></a>

## FSocketSteam::Accept

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 127 · prototype

```
class:FSocket * FSocketSteam::Accept(const FString & SocketDescription)
```

[Разбор связанной реализации](symbols-0561.md#sym-560966)

Комментарий исходника

```
Accepts a connection that is pending

@param		SocketDescription debug description of socket
@return		The new (heap-allocated) socket, or NULL if unsuccessful.
```

<a id="sym-561002"></a>

## FSocketSteam::Accept

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 137 · prototype

```
class:FSocket * FSocketSteam::Accept(FInternetAddr & OutAddr,const FString & SocketDescription)
```

[Разбор связанной реализации](symbols-0561.md#sym-560967)

Комментарий исходника

```
Accepts a connection that is pending

@param OutAddr the address of the connection
@param		SocketDescription debug description of socket

@return		The new (heap-allocated) socket, or NULL if unsuccessful.
```

<a id="sym-561003"></a>

## FSocketSteam::SendTo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 147 · prototype

```
bool FSocketSteam::SendTo(const uint8 * Data,int32 Count,int32 & BytesSent,const FInternetAddr & Destination)
```

[Разбор связанной реализации](symbols-0561.md#sym-560968)

Комментарий исходника

```
Sends a buffer to a network byte ordered address

@param Data the buffer to send
@param Count the size of the data to send
@param BytesSent out param indicating how much was sent
@param Destination the network byte ordered address to send to
```

<a id="sym-561004"></a>

## FSocketSteam::Send

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 156 · prototype

```
bool FSocketSteam::Send(const uint8 * Data,int32 Count,int32 & BytesSent)
```

[Разбор связанной реализации](symbols-0561.md#sym-560969)

Комментарий исходника

```
Sends a buffer on a connected socket

@param Data the buffer to send
@param Count the size of the data to send
@param BytesSent out param indicating how much was sent
```

<a id="sym-561005"></a>

## FSocketSteam::RecvFrom

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 167 · prototype

```
bool FSocketSteam::RecvFrom(uint8 * Data,int32 BufferSize,int32 & BytesRead,FInternetAddr & Source,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0561.md#sym-560970)

Комментарий исходника

```
Reads a chunk of data from the socket. Gathers the source address too

@param Data the buffer to read into
@param BufferSize the max size of the buffer
@param BytesRead out param indicating how many bytes were read from the socket
@param Source out param receiving the address of the sender of the data
@param Flags the receive flags (must be ESocketReceiveFlags::None)
```

<a id="sym-561006"></a>

## FSocketSteam::Recv

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 177 · prototype

```
bool FSocketSteam::Recv(uint8 * Data,int32 BufferSize,int32 & BytesRead,ESocketReceiveFlags::Type Flags=ESocketReceiveFlags::None)
```

[Разбор связанной реализации](symbols-0561.md#sym-560971)

Комментарий исходника

```
Reads a chunk of data from a connected socket

@param Data the buffer to read into
@param BufferSize the max size of the buffer
@param BytesRead out param indicating how many bytes were read from the socket
@param Flags the receive flags
```

<a id="sym-561007"></a>

## FSocketSteam::Wait

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 179 · prototype

```
bool FSocketSteam::Wait(ESocketWaitConditions::Type Condition,FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560972)

<a id="sym-561008"></a>

## FSocketSteam::GetConnectionState

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 184 · prototype

```
ESocketConnectionState FSocketSteam::GetConnectionState()
```

[Разбор связанной реализации](symbols-0561.md#sym-560973)

Комментарий исходника

```
Determines the connection state of the socket
```

<a id="sym-561009"></a>

## FSocketSteam::GetAddress

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 191 · prototype

```
void FSocketSteam::GetAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560974)

Комментарий исходника

```
Reads the address the socket is bound to and returns it

@param OutAddr address the socket is bound to
```

<a id="sym-561010"></a>

## FSocketSteam::GetPeerAddress

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 198 · prototype

```
bool FSocketSteam::GetPeerAddress(FInternetAddr & OutAddr)
```

[Разбор связанной реализации](symbols-0561.md#sym-560975)

Комментарий исходника

```
Reads the address of the peer the socket is connected to and returns it

@param OutAddr address of the peer the socket is connected to
```

<a id="sym-561011"></a>

## FSocketSteam::SetNonBlocking

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 207 · prototype

```
bool FSocketSteam::SetNonBlocking(bool bIsNonBlocking=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560976)

Комментарий исходника

```
Sets this socket into non-blocking mode

@param bIsNonBlocking whether to enable blocking or not

@return true if successful, false otherwise
```

<a id="sym-561012"></a>

## FSocketSteam::SetBroadcast

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 216 · prototype

```
bool FSocketSteam::SetBroadcast(bool bAllowBroadcast=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560977)

Комментарий исходника

```
Sets a socket into broadcast mode (UDP only)

@param bAllowBroadcast whether to enable broadcast or not

@return true if successful, false otherwise
```

<a id="sym-561013"></a>

## FSocketSteam::SetNoDelay

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 218 · function

```
bool FSocketSteam::SetNoDelay(bool bIsNoDelay=true)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 218–221

```
220 Возвращает true
```

<a id="sym-561014"></a>

## FSocketSteam::JoinMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 223 · prototype

```
bool FSocketSteam::JoinMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560978)

<a id="sym-561015"></a>

## FSocketSteam::LeaveMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 225 · prototype

```
bool FSocketSteam::LeaveMulticastGroup(const FInternetAddr & GroupAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560979)

<a id="sym-561016"></a>

## FSocketSteam::JoinMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 227 · prototype

```
bool FSocketSteam::JoinMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560980)

<a id="sym-561017"></a>

## FSocketSteam::LeaveMulticastGroup

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 229 · prototype

```
bool FSocketSteam::LeaveMulticastGroup(const FInternetAddr & GroupAddress,const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560981)

<a id="sym-561018"></a>

## FSocketSteam::SetMulticastLoopback

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 231 · prototype

```
bool FSocketSteam::SetMulticastLoopback(bool bLoopback)
```

[Разбор связанной реализации](symbols-0561.md#sym-560982)

<a id="sym-561019"></a>

## FSocketSteam::SetMulticastTtl

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 233 · prototype

```
bool FSocketSteam::SetMulticastTtl(uint8 TimeToLive)
```

[Разбор связанной реализации](symbols-0561.md#sym-560983)

<a id="sym-561020"></a>

## FSocketSteam::SetMulticastInterface

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 235 · prototype

```
bool FSocketSteam::SetMulticastInterface(const FInternetAddr & InterfaceAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560984)

<a id="sym-561021"></a>

## FSocketSteam::SetReuseAddr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 244 · prototype

```
bool FSocketSteam::SetReuseAddr(bool bAllowReuse=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560985)

Комментарий исходника

```
Sets whether a socket can be bound to an address in use

@param bAllowReuse whether to allow reuse or not

@return true if the call succeeded, false otherwise
```

<a id="sym-561022"></a>

## FSocketSteam::SetLinger

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 254 · prototype

```
bool FSocketSteam::SetLinger(bool bShouldLinger=true,int32 Timeout=0)
```

[Разбор связанной реализации](symbols-0561.md#sym-560986)

Комментарий исходника

```
Sets whether and how long a socket will linger after closing

@param bShouldLinger whether to have the socket remain open for a time period after closing or not
@param Timeout the amount of time to linger before closing

@return true if the call succeeded, false otherwise
```

<a id="sym-561023"></a>

## FSocketSteam::SetRecvErr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 263 · prototype

```
bool FSocketSteam::SetRecvErr(bool bUseErrorQueue=true)
```

[Разбор связанной реализации](symbols-0561.md#sym-560987)

Комментарий исходника

```
Enables error queue support for the socket

@param bUseErrorQueue whether to enable error queueing or not

@return true if the call succeeded, false otherwise
```

<a id="sym-561024"></a>

## FSocketSteam::SetSendBufferSize

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 273 · prototype

```
bool FSocketSteam::SetSendBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560988)

Комментарий исходника

```
Sets the size of the send buffer to use

@param Size the size to change it to
@param NewSize the out value returning the size that was set (in case OS can't set that)

@return true if the call succeeded, false otherwise
```

<a id="sym-561025"></a>

## FSocketSteam::SetReceiveBufferSize

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 283 · prototype

```
bool FSocketSteam::SetReceiveBufferSize(int32 Size,int32 & NewSize)
```

[Разбор связанной реализации](symbols-0561.md#sym-560989)

Комментарий исходника

```
Sets the size of the receive buffer to use

@param Size the size to change it to
@param NewSize the out value returning the size that was set (in case OS can't set that)

@return true if the call succeeded, false otherwise
```

<a id="sym-561026"></a>

## FSocketSteam::GetPortNo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SocketsSteam.h, строка 288 · prototype

```
int32 FSocketSteam::GetPortNo()
```

[Разбор связанной реализации](symbols-0561.md#sym-560990)

Комментарий исходника

```
Reads the port this socket is bound to.
```

<a id="sym-561027"></a>

## USteamNetConnection::USteamNetConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetConnection.cpp, строка 9 · function

```
USteamNetConnection::USteamNetConnection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
9 Инициализирует — : Super(ObjectInitializer), bIsPassthrough(false)
12 Пустое тело функции.
```

<a id="sym-561028"></a>

## USteamNetConnection::InitLocalConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetConnection.cpp, строка 15 · function

```
void USteamNetConnection::InitLocalConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 15–32

```
17 Записывает в bIsPassthrough значение InURL.Host.StartsWith(STEAM_URL_PREFIX) ? false : true
18 Если (!bIsPassthrough)
20   Вызывает DisableAddressResolution()
23 Вызывает Super::InitLocalConnection(InDriver, InSocket, InURL, InState, InMaxPacket, InPacketOverhead)
24 Если (!bIsPassthrough && RemoteAddr.IsValid())
26   Объявляет — FSocketSubsystemSteam* SocketSubsystem = (FSocketSubsystemSteam*)ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
27   Если (SocketSubsystem)
29     Вызывает SocketSubsystem->RegisterConnection(this)
```

<a id="sym-561029"></a>

## USteamNetConnection::InitRemoteConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetConnection.cpp, строка 34 · function

```
void USteamNetConnection::InitRemoteConnection(UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket,int32 InPacketOverhead)
```

AST · строки 34–51

```
36 Записывает в bIsPassthrough значение ((USteamNetDriver*)InDriver)->bIsPassthrough
37 Если (!bIsPassthrough)
39   Вызывает DisableAddressResolution()
42 Вызывает Super::InitRemoteConnection(InDriver, InSocket, InURL, InRemoteAddr, InState, InMaxPacket, InPacketOverhead)
43 Если (!bIsPassthrough && RemoteAddr.IsValid())
45   Объявляет — FSocketSubsystemSteam* SocketSubsystem = (FSocketSubsystemSteam*)ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
46   Если (SocketSubsystem)
48     Вызывает SocketSubsystem->RegisterConnection(this)
```

<a id="sym-561030"></a>

## USteamNetConnection::CleanUp

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetConnection.cpp, строка 53 · function

```
void USteamNetConnection::CleanUp()
```

AST · строки 53–66

```
55 Вызывает Super::CleanUp()
57 Если (!bIsPassthrough)
59   Объявляет — FSocketSubsystemSteam* SocketSubsystem = (FSocketSubsystemSteam*)ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
60   Если (SocketSubsystem)
63     Вызывает SocketSubsystem->UnregisterConnection(this)
```

<a id="sym-561031"></a>

## USteamNetDriver::USteamNetDriver

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 12 · function

```
USteamNetDriver::USteamNetDriver(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
12 Инициализирует — : Super(ObjectInitializer), bIsPassthrough(false)
15 Пустое тело функции.
```

<a id="sym-561032"></a>

## USteamNetDriver::PostInitProperties

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 18 · function

```
void USteamNetDriver::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Super::PostInitProperties()
```

<a id="sym-561033"></a>

## USteamNetDriver::IsAvailable

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 23 · function

```
bool USteamNetDriver::IsAvailable() const
```

AST · строки 23–32

```
25 Объявляет — ISocketSubsystem* SteamSockets = ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
26 Если (SteamSockets)
28   Возвращает true
31 Возвращает false
```

<a id="sym-561034"></a>

## USteamNetDriver::GetSocketSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 34 · function

```
ISocketSubsystem * USteamNetDriver::GetSocketSubsystem()
```

Возвращает результат ISocketSubsystem::Get с аргументами bIsPassthrough ? PLATFORM_SOCKETSUBSYSTEM : STEAMIP_SUBSYSTEMNAME. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает ISocketSubsystem::Get(bIsPassthrough ? PLATFORM_SOCKETSUBSYSTEM : STEAMIP_SUBSYSTEMNAME)
```

<a id="sym-561035"></a>

## USteamNetDriver::InitBase

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 39 · function

```
bool USteamNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 39–77

```
41 Если (bIsPassthrough)
43   Возвращает UIpNetDriver::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error)
47 Если (!UNetDriver::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error))
49   Возвращает false
52 Объявляет — ISocketSubsystem* SocketSubsystem = GetSocketSubsystem();
53 Если (SocketSubsystem == NULL)
55   Вызывает UE_LOGF(LogNet, Warning, "Unable to find socket subsystem")
56   Записывает в Error значение TEXT("Unable to find socket subsystem")
57   Возвращает false
60 Если (GetSocket() == nullptr)
62   Записывает в Error значение FString::Printf( TEXT("SteamSockets: socket failed (%i)"), (int32)SocketSubsystem->GetLastErrorCode() )
63   Возвращает false
67 Записывает в LocalAddr значение SocketSubsystem->GetLocalBindAddr(*GLog)
70 Вызывает LocalAddr->SetPort(URL.Port)
72 Объявляет — int32 AttemptPort = LocalAddr->GetPort();
73 Объявляет — int32 BoundPort = SocketSubsystem->BindNextPort(GetSocket(), *LocalAddr, MaxPortCountToTry + 1, 1);
74 Вызывает UE_LOGF(LogNet, Display, "%ls bound to port %d", *GetName(), BoundPort)
76 Возвращает true
```

<a id="sym-561036"></a>

## USteamNetDriver::InitConnect

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 79 · function

```
bool USteamNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 79–101

```
81 Объявляет — ISocketSubsystem* SteamSockets = ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
82 Если (SteamSockets)
85   Если (ConnectURL.Host.StartsWith(STEAM_URL_PREFIX))
87     Объявляет — FUniqueSocket NewSocket = SteamSockets->CreateUniqueSocket(FName(TEXT("SteamClientSocket")), TEXT("Unreal client (Steam)"), FNetworkProtocolTypes::SteamSocketsIP);
90     Объявляет — TSharedPtr<FSocket> SharedSocket(NewSocket.Release(), FSocketDeleter(NewSocket.GetDeleter()));
92     Вызывает SetSocketAndLocalAddress(SharedSocket)
94   Иначе
96     Записывает в bIsPassthrough значение true
100 Возвращает Super::InitConnect(InNotify, ConnectURL, Error)
```

<a id="sym-561037"></a>

## USteamNetDriver::InitListen

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 103 · function

```
bool USteamNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 103–121

```
105 Объявляет — ISocketSubsystem* SteamSockets = ISocketSubsystem::Get(STEAMIP_SUBSYSTEMNAME);
106 Если (SteamSockets && !ListenURL.HasOption(TEXT("bIsLanMatch")) && !FParse::Param(FCommandLine::Get(), TEXT("forcepassthrough")))
108   Объявляет — FName SocketTypeName = IsRunningDedicatedServer() ? FName(TEXT("SteamServerSocket")) : FName(TEXT("SteamClientSocket"));
109   Объявляет — FUniqueSocket NewSocket = SteamSockets->CreateUniqueSocket(SocketTypeName, TEXT("Unreal server (Steam)"), FNetworkProtocolTypes::SteamSocketsIP);
110   Объявляет — TSharedPtr<FSocket> SharedSocket(NewSocket.Release(), FSocketDeleter(NewSocket.GetDeleter()));
112   Вызывает SetSocketAndLocalAddress(SharedSocket)
114 Иначе
117   Записывает в bIsPassthrough значение true
120 Возвращает Super::InitListen(InNotify, ListenURL, bReuseAddressAndPort, Error)
```

<a id="sym-561038"></a>

## USteamNetDriver::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 123 · function

```
void USteamNetDriver::Shutdown()
```

AST · строки 123–135

```
125 Если (!bIsPassthrough)
127   Объявляет — FSocketSteam* SteamSocket = (FSocketSteam*)GetSocket();
128   Если (SteamSocket)
130     Вызывает SteamSocket->SetSteamSendMode(k_EP2PSendUnreliableNoDelay)
134 Вызывает Super::Shutdown()
```

<a id="sym-561039"></a>

## USteamNetDriver::IsNetResourceValid

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Private/SteamNetDriver.cpp, строка 137 · function

```
bool USteamNetDriver::IsNetResourceValid()
```

AST · строки 137–142

```
139 Объявляет — bool bIsValidSteamSocket = !bIsPassthrough && (GetSocket() != nullptr) && ((FSocketSteam*)GetSocket())->LocalSteamId != CSteamID();
140 Объявляет — bool bIsValidPassthroughSocket = bIsPassthrough && UIpNetDriver::IsNetResourceValid();
141 Возвращает bIsValidSteamSocket || bIsValidPassthroughSocket
```

<a id="sym-561040"></a>

## CreateSteamSocketSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 25 · prototype

```
FName CreateSteamSocketSubsystem()
```

Комментарий исходника

```
Create the socket subsystem for the given platform service
```

<a id="sym-561041"></a>

## DestroySteamSocketSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 30 · prototype

```
void DestroySteamSocketSubsystem()
```

Комментарий исходника

```
Tear down the socket subsystem for the given platform service
```

<a id="sym-561042"></a>

## FSocketSubsystemSteam::FSteamP2PConnectionInfo::FSteamP2PConnectionInfo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 68 · function

```
FSocketSubsystemSteam::FSteamP2PConnectionInfo::FSteamP2PConnectionInfo(ISteamNetworking * InNetworkPtr=nullptr)
```

AST · строки 68–72

```
68 Инициализирует — : SteamNetworkingPtr(InNetworkPtr), LastReceivedTime(FPlatformTime::Seconds())
71 Пустое тело функции.
```

<a id="sym-561043"></a>

## FSocketSubsystemSteam::FSteamP2PConnectionInfo::AddOrUpdateChannel

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 76 · function

```
void FSocketSubsystemSteam::FSteamP2PConnectionInfo::AddOrUpdateChannel(int32 InChannel,double InTime)
```

AST · строки 76–80

```
78 Вызывает ConnectedChannels.AddUnique(InChannel)
79 Записывает в LastReceivedTime значение FMath::Max(LastReceivedTime, InTime)
```

<a id="sym-561044"></a>

## FSocketSubsystemSteam::AddSocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 125 · function

```
void FSocketSubsystemSteam::AddSocket(class FSocketSteam * InSocket)
```

Передаёт управление SteamSockets.Add с аргументами InSocket. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает SteamSockets.Add(InSocket)
```

<a id="sym-561045"></a>

## FSocketSubsystemSteam::RemoveSocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 135 · function

```
void FSocketSubsystemSteam::RemoveSocket(class FSocketSteam * InSocket)
```

Передаёт управление SteamSockets.RemoveSingleSwap с аргументами InSocket. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает SteamSockets.RemoveSingleSwap(InSocket)
```

<a id="sym-561046"></a>

## FSocketSubsystemSteam::Destroy

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 151 · prototype

```
UE_API void FSocketSubsystemSteam::Destroy()
```

[Разбор связанной реализации](symbols-0561.md#sym-560922)

Комментарий исходника

```
Performs Windows specific socket clean up
```

<a id="sym-561047"></a>

## FSocketSubsystemSteam::CleanupDeadConnections

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 159 · prototype

```
UE_API void FSocketSubsystemSteam::CleanupDeadConnections(bool bSkipLinger)
```

[Разбор связанной реализации](symbols-0561.md#sym-560948)

Комментарий исходника

```
Iterate through the pending dead connections and permanently remove any that have been around
long enough to flush their contents

@param bSkipLinger skips the timeout reserved for lingering connection information to a race condition
```

<a id="sym-561048"></a>

## FSocketSubsystemSteam::FixupSockets

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 166 · prototype

```
UE_API void FSocketSubsystemSteam::FixupSockets(const CSteamID & GameServerId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560927)

Комментарий исходника

```
Associate the game server steam id with any sockets that were created prior to successful login

@param GameServerId id assigned to this game server
```

<a id="sym-561049"></a>

## FSocketSubsystemSteam::RegisterConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 173 · prototype

```
UE_API void FSocketSubsystemSteam::RegisterConnection(class USteamNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0561.md#sym-560928)

Комментарий исходника

```
Adds a steam connection for tracking

@param Connection The connection to add for tracking
```

<a id="sym-561050"></a>

## FSocketSubsystemSteam::UnregisterConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 180 · prototype

```
UE_API void FSocketSubsystemSteam::UnregisterConnection(class USteamNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0561.md#sym-560929)

Комментарий исходника

```
Removes a steam connection from tracking

@param Connection The connection to remove from tracking
```

<a id="sym-561051"></a>

## FSocketSubsystemSteam::ConnectFailure

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 187 · prototype

```
UE_API void FSocketSubsystemSteam::ConnectFailure(const CSteamID & RemoteId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560930)

Комментарий исходника

```
Notification from the Steam event layer that a remote connection has completely failed

@param RemoteId failure address
```

<a id="sym-561052"></a>

## FSocketSubsystemSteam::AcceptP2PConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 197 · prototype

```
UE_API bool FSocketSubsystemSteam::AcceptP2PConnection(ISteamNetworking * SteamNetworkingPtr,const CSteamID & RemoteId)
```

[Разбор связанной реализации](symbols-0561.md#sym-560941)

Комментарий исходника

```
Potentially accept an incoming connection from a Steam P2P request

@param SteamNetworkingPtr the interface for access the P2P calls (Client/GameServer)
@param RemoteId the id of the incoming request

@return true if accepted, false otherwise
```

<a id="sym-561053"></a>

## FSocketSubsystemSteam::P2PTouch

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 208 · prototype

```
UE_API bool FSocketSubsystemSteam::P2PTouch(ISteamNetworking * SteamNetworkingPtr,const CSteamID & SessionId,int32 ChannelId=-1)
```

[Разбор связанной реализации](symbols-0561.md#sym-560942)

Комментарий исходника

```
Add/update a Steam P2P connection as being recently accessed

@param SteamNetworkingPtr proper networking interface that this session is communicating on
@param SessionId P2P session recently heard from
@param ChannelId the channel id that the update happened on

@return true if the connection is active, false if this is in the dead connections list
```

<a id="sym-561054"></a>

## FSocketSubsystemSteam::P2PRemove

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 216 · prototype

```
UE_API void FSocketSubsystemSteam::P2PRemove(const CSteamID & SessionId,int32 Channel=-1)
```

[Разбор связанной реализации](symbols-0561.md#sym-560943)

Комментарий исходника

```
Remove a Steam P2P session from tracking and close the connection

@param SessionId P2P session to remove
@param Channel channel to close, -1 to close all communication
```

<a id="sym-561055"></a>

## FSocketSubsystemSteam::IsConnectionPendingRemoval

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 227 · prototype

```
UE_API bool FSocketSubsystemSteam::IsConnectionPendingRemoval(const CSteamID & SteamId,int32 Channel)
```

[Разбор связанной реализации](symbols-0561.md#sym-560944)

Комментарий исходника

```
Checks to see if a Steam P2P Connection is pending close on the given channel.

Before checking the given channel, this function checks if the session is marked for
global disconnection.

@param SessionId the user id tied to the session disconnection
@param Channel the communications channel id for the user if it exists
```

<a id="sym-561056"></a>

## FSocketSubsystemSteam::ShouldOverrideDefaultSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 241 · prototype

```
UE_API bool FSocketSubsystemSteam::ShouldOverrideDefaultSubsystem() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560945)

Комментарий исходника

```
Determines if the SocketSubsystemSteam should override the platform
socket subsystem. This means ISocketSubsystem::Get() will return this subsystem
by default. However, the platform subsystem will still be accessible by
specifying ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM) as well as via
passthrough operations.

If the project does not want to use SteamNetworking features, add
bUseSteamNetworking=false to your OnlineSubsystemSteam configuration

@return if SteamNetworking should be the default socketsubsystem.
```

<a id="sym-561057"></a>

## FSocketSubsystemSteam::DumpSteamP2PSessionInfo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 248 · prototype

```
UE_API void FSocketSubsystemSteam::DumpSteamP2PSessionInfo(P2PSessionState_t & SessionInfo)
```

[Разбор связанной реализации](symbols-0561.md#sym-560949)

Комментарий исходника

```
Dumps the Steam P2P networking information for a given session state

@param SessionInfo struct from Steam call to GetP2PSessionState
```

<a id="sym-561058"></a>

## FSocketSubsystemSteam::DumpAllOpenSteamSessions

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 253 · prototype

```
UE_API void FSocketSubsystemSteam::DumpAllOpenSteamSessions()
```

[Разбор связанной реализации](symbols-0561.md#sym-560950)

Комментарий исходника

```
Dumps all connection information for each user connection over SteamNet.
```

<a id="sym-561059"></a>

## FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 260 · prototype

```
FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK(FSocketSubsystemSteam,OnSteamServersConnectedGS,SteamServersConnected_t,OnSteamServersConnectedGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a server (gameserver API) is connected to the Steam servers.  Initiated with a LogOnAnonymous() call
```

<a id="sym-561060"></a>

## FSocketSubsystemSteam::STEAM_CALLBACK

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 264 · prototype

```
FSocketSubsystemSteam::STEAM_CALLBACK(FSocketSubsystemSteam,OnP2PSessionRequest,P2PSessionRequest_t,OnP2PSessionRequestCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when another Steam client makes a P2P call to this instance
```

<a id="sym-561061"></a>

## FSocketSubsystemSteam::STEAM_CALLBACK

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 266 · prototype

```
FSocketSubsystemSteam::STEAM_CALLBACK(FSocketSubsystemSteam,OnP2PSessionConnectFail,P2PSessionConnectFail_t,OnP2PSessionConnectFailCallback)
```

[Одноимённые определения макроса](macros.md#macro-1839)

Комментарий исходника

```
Delegate registered with Steam to trigger when a connection between two steam P2P endpoints fails
```

<a id="sym-561062"></a>

## FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 268 · prototype

```
FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK(FSocketSubsystemSteam,OnP2PSessionRequestGS,P2PSessionRequest_t,OnP2PSessionRequestGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when another Steam client makes a P2P call to this instance (gameserver API)
```

<a id="sym-561063"></a>

## FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 270 · prototype

```
FSocketSubsystemSteam::STEAM_GAMESERVER_CALLBACK(FSocketSubsystemSteam,OnP2PSessionConnectFailGS,P2PSessionConnectFail_t,OnP2PSessionConnectFailGSCallback)
```

[Одноимённые определения макроса](macros.md#macro-1845)

Комментарий исходника

```
Delegate registered with Steam to trigger when a connection between two steam P2P endpoints fails (gameserver API)
```

<a id="sym-561064"></a>

## FSocketSubsystemSteam::UpdateGameServerId

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 277 · function

```
void FSocketSubsystemSteam::UpdateGameServerId(const CSteamID & InGameServerCSID)
```

Выполняет присваивание GameServerCSID из InGameServerCSID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в GameServerCSID значение InGameServerCSID
```

<a id="sym-561065"></a>

## FSocketSubsystemSteam::FSocketSubsystemSteam

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 287 · function

```
FSocketSubsystemSteam::FSocketSubsystemSteam()
```

AST · строки 287–300

```
287 Инициализирует — : bAllowP2PPacketRelay(false), P2PConnectionTimeout(45.0f), P2PDumpCounter(0.0), P2PDumpInterval(10.0), P2PCleanupTimeout(1.5), OnSteamServersConnectedGSCallback(this, &FSocketSubsystemSteam::OnSteamServersConnectedGS), OnP2PSessionRequestCallback(this, &FSocketSubsystemSteam::OnP2PSessionRequest), OnP2PSessionConnectFailCallback(this, &FSocketSubsystemSteam::OnP2PSessionConnectFail), OnP2PSessionRequestGSCallback(this, &FSocketSubsystemSteam::OnP2PSessionRequestGS), OnP2PSessionConnectFailGSCallback(this, &FSocketSubsystemSteam::OnP2PSessionConnectFailGS), LastSocketError(0)
299 Пустое тело функции.
```

<a id="sym-561066"></a>

## FSocketSubsystemSteam::Init

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 309 · prototype

```
UE_API bool FSocketSubsystemSteam::Init(FString & Error)
```

[Разбор связанной реализации](symbols-0561.md#sym-560923)

Комментарий исходника

```
Does Windows platform initialization of the sockets library

@param Error a string that is filled with error information

@return true if initialized ok, false otherwise
```

<a id="sym-561067"></a>

## FSocketSubsystemSteam::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 314 · prototype

```
UE_API void FSocketSubsystemSteam::Shutdown()
```

[Разбор связанной реализации](symbols-0561.md#sym-560924)

Комментарий исходника

```
Performs platform specific socket clean up
```

<a id="sym-561068"></a>

## FSocketSubsystemSteam::CreateSocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 326 · prototype

```
UE_API class FSocket * FSocketSubsystemSteam::CreateSocket(const FName & SocketType,const FString & SocketDescription,const FName & ProtocolType)
```

[Разбор связанной реализации](symbols-0561.md#sym-560925)

<a id="sym-561069"></a>

## FSocketSubsystemSteam::DestroySocket

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 333 · prototype

```
UE_API void FSocketSubsystemSteam::DestroySocket(class FSocket * Socket)
```

[Разбор связанной реализации](symbols-0561.md#sym-560926)

Комментарий исходника

```
Cleans up a socket class

@param Socket the socket object to destroy
```

<a id="sym-561070"></a>

## FSocketSubsystemSteam::GetAddressInfo

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 350 · prototype

```
UE_API FAddressInfoResult FSocketSubsystemSteam::GetAddressInfo(const TCHAR * HostName,const TCHAR * ServiceName=nullptr,EAddressInfoFlags QueryFlags=EAddressInfoFlags::Default,const FName ProtocolTypeName=NAME_None,ESocketType SocketType=ESocketType::SOCKTYPE_Unknown)
```

[Разбор связанной реализации](symbols-0561.md#sym-560931)

Комментарий исходника

```
Gets the address information of the given hostname and outputs it into an array of resolvable addresses.
It is up to the caller to determine which one is valid for their environment.

@param HostName string version of the queryable hostname or ip address
@param ServiceName string version of a service name ("http") or a port number ("80")
@param QueryFlags What flags are used in making the getaddrinfo call. Several flags can be used at once by ORing the values together.
                  Platforms are required to translate this value into a the correct flag representation.
@param ProtocolType this is used to limit results from the call. Specifying None will search all valid protocols.
				   Callers will find they rarely have to specify this flag.
@param SocketType What socket type should the results be formatted for. This typically does not change any formatting results and can
                  be safely left to the default value.

@return the array of results from GetAddrInfo
```

<a id="sym-561071"></a>

## FSocketSubsystemSteam::GetAddressFromString

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 370 · prototype

```
UE_API TSharedPtr<FInternetAddr> FSocketSubsystemSteam::GetAddressFromString(const FString & IPAddress)
```

[Разбор связанной реализации](symbols-0561.md#sym-560932)

Комментарий исходника

```
Serializes a string that only contains an address.

On Steam, this will take SteamIDs and serialize them into FInternetAddrSteam if it is determined
the input string is an ID. Otherwise, this will give you back a FInternetAddrBSD.

This is a what you see is what you get, there is no DNS resolution of the input string, 
so only use this if you know you already have a valid ip address. 
Otherwise, feed the address to GetAddressInfo for guaranteed results.

@param IPAddress the ip address to serialize

@return The FInternetAddr of the given string address. This will point to nullptr on failure.
```

<a id="sym-561072"></a>

## FSocketSubsystemSteam::RequiresChatDataBeSeparate

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 377 · function

```
bool FSocketSubsystemSteam::RequiresChatDataBeSeparate()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 377–380

```
379 Возвращает false
```

<a id="sym-561073"></a>

## FSocketSubsystemSteam::RequiresEncryptedPackets

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 386 · function

```
bool FSocketSubsystemSteam::RequiresEncryptedPackets()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 386–389

```
388 Возвращает false
```

<a id="sym-561074"></a>

## FSocketSubsystemSteam::GetHostName

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 398 · prototype

```
UE_API bool FSocketSubsystemSteam::GetHostName(FString & HostName)
```

[Разбор связанной реализации](symbols-0561.md#sym-560933)

Комментарий исходника

```
Determines the name of the local machine

@param HostName the string that receives the data

@return true if successful, false otherwise
```

<a id="sym-561075"></a>

## FSocketSubsystemSteam::CreateInternetAddr

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 403 · prototype

```
UE_API TSharedRef<FInternetAddr> FSocketSubsystemSteam::CreateInternetAddr()
```

[Разбор связанной реализации](symbols-0561.md#sym-560934)

Комментарий исходника

```
Create a proper FInternetAddr representation
```

<a id="sym-561076"></a>

## FSocketSubsystemSteam::HasNetworkDevice

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 408 · prototype

```
UE_API bool FSocketSubsystemSteam::HasNetworkDevice()
```

[Разбор связанной реализации](symbols-0561.md#sym-560935)

Комментарий исходника

```
@return Whether the machine has a properly configured network device or not
```

<a id="sym-561077"></a>

## FSocketSubsystemSteam::GetSocketAPIName

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 414 · prototype

```
UE_API const TCHAR * FSocketSubsystemSteam::GetSocketAPIName() const
```

[Разбор связанной реализации](symbols-0561.md#sym-560936)

Комментарий исходника

```
Get the name of the socket subsystem
@return a string naming this subsystem
```

<a id="sym-561078"></a>

## FSocketSubsystemSteam::GetLastErrorCode

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 419 · prototype

```
UE_API ESocketErrors FSocketSubsystemSteam::GetLastErrorCode()
```

[Разбор связанной реализации](symbols-0561.md#sym-560937)

Комментарий исходника

```
Returns the last error that has happened
```

<a id="sym-561079"></a>

## FSocketSubsystemSteam::TranslateErrorCode

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 424 · prototype

```
UE_API ESocketErrors FSocketSubsystemSteam::TranslateErrorCode(int32 Code)
```

[Разбор связанной реализации](symbols-0561.md#sym-560938)

Комментарий исходника

```
Translates the platform error code to a ESocketErrors enum
```

<a id="sym-561080"></a>

## FSocketSubsystemSteam::GetLocalAdapterAddresses

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 433 · prototype

```
UE_API bool FSocketSubsystemSteam::GetLocalAdapterAddresses(TArray<TSharedPtr<FInternetAddr>> & OutAddresses)
```

[Разбор связанной реализации](symbols-0561.md#sym-560939)

Комментарий исходника

```
Gets the list of addresses associated with the adapters on the local computer.

@param OutAdresses - Will hold the address list.

@return true on success, false otherwise.
```

<a id="sym-561081"></a>

## FSocketSubsystemSteam::GetLocalBindAddresses

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 438 · prototype

```
UE_API TArray<TSharedRef<FInternetAddr>> FSocketSubsystemSteam::GetLocalBindAddresses()
```

[Разбор связанной реализации](symbols-0561.md#sym-560940)

Комментарий исходника

```
Get local IP to bind to
```

<a id="sym-561082"></a>

## FSocketSubsystemSteam::Tick

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 445 · prototype

```
UE_API bool FSocketSubsystemSteam::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0561.md#sym-560946)

Комментарий исходника

```
Chance for the socket subsystem to get some time

@param DeltaTime time since last tick
```

<a id="sym-561083"></a>

## FSocketSubsystemSteam::IsSocketWaitSupported

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 450 · function

```
bool FSocketSubsystemSteam::IsSocketWaitSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 450–450

```
450 Возвращает false
```

<a id="sym-561084"></a>

## FSocketSubsystemSteam::Exec_Dev

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteam.h, строка 454 · prototype

```
UE_API bool FSocketSubsystemSteam::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0561.md#sym-560947)

Комментарий исходника

```
FSelfRegisteringExec
```

<a id="sym-561085"></a>

## FSocketSubsystemSteamIPModule::FSocketSubsystemSteamIPModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 15 · function

```
FSocketSubsystemSteamIPModule::FSocketSubsystemSteamIPModule()
```

AST · строки 15–18

```
15 Инициализирует — : bEnabled(false)
16 Пустое тело функции.
```

<a id="sym-561086"></a>

## FSocketSubsystemSteamIPModule::~FSocketSubsystemSteamIPModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 20 · function

```
FSocketSubsystemSteamIPModule::~FSocketSubsystemSteamIPModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-561087"></a>

## FSocketSubsystemSteamIPModule::StartupModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 26 · prototype

```
UE_API void FSocketSubsystemSteamIPModule::StartupModule()
```

[Разбор связанной реализации](symbols-0561.md#sym-560957)

<a id="sym-561088"></a>

## FSocketSubsystemSteamIPModule::ShutdownModule

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 27 · prototype

```
UE_API void FSocketSubsystemSteamIPModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0561.md#sym-560958)

<a id="sym-561089"></a>

## FSocketSubsystemSteamIPModule::SupportsDynamicReloading

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 29 · function

```
bool FSocketSubsystemSteamIPModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–32

```
31 Возвращает false
```

<a id="sym-561090"></a>

## FSocketSubsystemSteamIPModule::Get

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 34 · function

```
class:FSocketSubsystemSteamIPModule & FSocketSubsystemSteamIPModule::Get()
```

Границы Ctags · строки 34–37

```
36 Возвращает FModuleManager::LoadModuleChecked<class FSocketSubsystemSteamIPModule>("SocketSubsystemSteamIP")
```

<a id="sym-561091"></a>

## FSocketSubsystemSteamIPModule::IsAvailable

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 39 · function

```
bool FSocketSubsystemSteamIPModule::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded("SocketSubsystemSteamIP")
```

<a id="sym-561092"></a>

## FSocketSubsystemSteamIPModule::IsEnabled

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SocketSubsystemSteamIPModule.h, строка 44 · function

```
bool FSocketSubsystemSteamIPModule::IsEnabled() const
```

AST · строки 44–44

```
44 Возвращает bEnabled
```

<a id="sym-561093"></a>

## USteamNetConnection::InitRemoteConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetConnection.h, строка 20 · prototype

```
void USteamNetConnection::InitRemoteConnection(class UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,const class FInternetAddr & InRemoteAddr,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0562.md#sym-561029)

Комментарий исходника

```
~ Begin UIpConnection Interface
```

<a id="sym-561094"></a>

## USteamNetConnection::InitLocalConnection

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetConnection.h, строка 21 · prototype

```
void USteamNetConnection::InitLocalConnection(class UNetDriver * InDriver,class FSocket * InSocket,const FURL & InURL,EConnectionState InState,int32 InMaxPacket=0,int32 InPacketOverhead=0)
```

[Разбор связанной реализации](symbols-0562.md#sym-561028)

<a id="sym-561095"></a>

## USteamNetConnection::CleanUp

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetConnection.h, строка 22 · prototype

```
void USteamNetConnection::CleanUp()
```

[Разбор связанной реализации](symbols-0562.md#sym-561030)

<a id="sym-561096"></a>

## USteamNetDriver::PostInitProperties

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 26 · prototype

```
void USteamNetDriver::PostInitProperties()
```

[Разбор связанной реализации](symbols-0562.md#sym-561032)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-561097"></a>

## USteamNetDriver::GetSocketSubsystem

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 31 · prototype

```
class:ISocketSubsystem * USteamNetDriver::GetSocketSubsystem()
```

[Разбор связанной реализации](symbols-0562.md#sym-561034)

<a id="sym-561098"></a>

## USteamNetDriver::IsAvailable

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 32 · prototype

```
bool USteamNetDriver::IsAvailable() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561033)

<a id="sym-561099"></a>

## USteamNetDriver::InitBase

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 33 · prototype

```
bool USteamNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0562.md#sym-561035)

<a id="sym-561100"></a>

## USteamNetDriver::InitConnect

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 34 · prototype

```
bool USteamNetDriver::InitConnect(FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-0562.md#sym-561036)

<a id="sym-561101"></a>

## USteamNetDriver::InitListen

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 35 · prototype

```
bool USteamNetDriver::InitListen(FNetworkNotify * InNotify,FURL & ListenURL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0562.md#sym-561037)

<a id="sym-561102"></a>

## USteamNetDriver::Shutdown

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 36 · prototype

```
void USteamNetDriver::Shutdown()
```

[Разбор связанной реализации](symbols-0562.md#sym-561038)

<a id="sym-561103"></a>

## USteamNetDriver::IsNetResourceValid

Plugins/Online/SocketSubsystemSteamIP/Source/SocketSubsystemSteamIP/Public/SteamNetDriver.h, строка 37 · prototype

```
bool USteamNetDriver::IsNetResourceValid()
```

[Разбор связанной реализации](symbols-0562.md#sym-561039)

<a id="sym-561104"></a>

## FAndroidEOSVoiceChat::FAndroidEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChat.cpp, строка 9 · function

```
FAndroidEOSVoiceChat::FAndroidEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

AST · строки 9–12

```
10 Инициализирует — : FEOSVoiceChat(InSDKManager)
11 Пустое тело функции.
```

<a id="sym-561105"></a>

## FAndroidEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChat.cpp, строка 14 · function

```
IVoiceChatUser * FAndroidEOSVoiceChat::CreateUser()
```

AST · строки 14–18

```
16 Объявляет — const FEOSVoiceChatUserRef& User = VoiceChatUsers.Emplace_GetRef(MakeShared<FAndroidEOSVoiceChatUser, ESPMode::ThreadSafe>(*this));
17 Возвращает &User.Get()
```

<a id="sym-561106"></a>

## FAndroidEOSVoiceChat::FAndroidEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChat.h, строка 12 · prototype

```
FAndroidEOSVoiceChat::FAndroidEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

[Разбор связанной реализации](symbols-0562.md#sym-561104)

<a id="sym-561107"></a>

## FAndroidEOSVoiceChat::~FAndroidEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChat.h, строка 13 · prototype

```
FAndroidEOSVoiceChat::~FAndroidEOSVoiceChat()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561108"></a>

## FAndroidEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChat.h, строка 16 · prototype

```
IVoiceChatUser * FAndroidEOSVoiceChat::CreateUser()
```

[Разбор связанной реализации](symbols-0562.md#sym-561105)

Комментарий исходника

```
~Begin IVoiceChat Interface
```

<a id="sym-561109"></a>

## FAndroidEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.cpp, строка 7 · function

```
void FAndroidEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

AST · строки 7–18

```
9 Если (Name == TEXT("BluetoothMicrophone"))
11   Записывает в bEnableBluetoothMicrophone значение FCString::ToBool(*Value)
14 Иначе
16   Вызывает FEOSVoiceChatUser::SetSetting(Name, Value)
```

<a id="sym-561110"></a>

## FAndroidEOSVoiceChatUser::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.cpp, строка 20 · function

```
FString FAndroidEOSVoiceChatUser::GetSetting(const FString & Name)
```

AST · строки 20–30

```
22 Если (Name == TEXT("BluetoothMicrophone"))
24   Возвращает LexToString(bEnableBluetoothMicrophone)
26 Иначе
28   Возвращает FEOSVoiceChatUser::GetSetting(Name)
```

<a id="sym-561111"></a>

## FAndroidEOSVoiceChatUser::FAndroidEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.h, строка 12 · function

```
FAndroidEOSVoiceChatUser::FAndroidEOSVoiceChatUser(FEOSVoiceChat & InEOSVoiceChat)
```

AST · строки 12–12

```
12 Инициализирует — : FEOSVoiceChatUser(InEOSVoiceChat)
12 Пустое тело функции.
```

<a id="sym-561112"></a>

## FAndroidEOSVoiceChatUser::~FAndroidEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.h, строка 13 · prototype

```
FAndroidEOSVoiceChatUser::~FAndroidEOSVoiceChatUser()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561113"></a>

## FAndroidEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.h, строка 16 · prototype

```
void FAndroidEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561109)

Комментарий исходника

```
~Begin IVoiceChatUser Interface
```

<a id="sym-561114"></a>

## FAndroidEOSVoiceChatUser::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Android/AndroidEOSVoiceChatUser.h, строка 17 · prototype

```
FString FAndroidEOSVoiceChatUser::GetSetting(const FString & Name)
```

[Разбор связанной реализации](symbols-0562.md#sym-561110)

<a id="sym-561115"></a>

## EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState::FRefreshAudioDevicesState

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 22 · function

```
EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState::FRefreshAudioDevicesState(FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate InDelegate)
```

AST · строки 22–25

```
23 Инициализирует — : Delegate(MoveTemp(InDelegate))
24 Пустое тело функции.
```

<a id="sym-561116"></a>

## EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState::~FRefreshAudioDevicesState

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 27 · function

```
EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState::~FRefreshAudioDevicesState()
```

AST · строки 27–30

```
29 Вызывает Delegate.ExecuteIfBound(MoveTemp(Result))
```

<a id="sym-561117"></a>

## FEOSAudioDevicePool::FEOSAudioDevicePool

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 37 · function

```
FEOSAudioDevicePool::FEOSAudioDevicePool(EOS_HRTC & InEosRtcInterface)
```

AST · строки 37–40

```
38 Инициализирует — : EosRtcInterface{ InEosRtcInterface }
39 Пустое тело функции.
```

<a id="sym-561118"></a>

## FEOSAudioDevicePool::RefreshAudioDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 42 · function

```
void FEOSAudioDevicePool::RefreshAudioDevices(const FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate & Delegate)
```

AST · строки 42–66

```
46 Объявляет — TSharedRef<EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState> RefreshAudioDevicesState = MakeShared<EOSAudioDevicePoolPrivate::FRefreshAudioDevicesState>(Delegate);
48 Вызывает RefreshAudioInputDevices(FOnAudioDevicePoolRefreshAudioInputDevicesCompleteDelegate::CreateLambda([RefreshAudioDevicesState](const FVoiceChatResult& InResult) -> void { if (!InResult.IsSuccess()) { UE_LOGF(LogEOSVoiceChat, Warning, "RefreshAudioInputDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(InResult)); RefreshAudioDevicesState->Result = InResult; } }))
57 Вызывает RefreshAudioOutputDevices(FOnAudioDevicePoolRefreshAudioOutputDevicesCompleteDelegate::CreateLambda([RefreshAudioDevicesState](const FVoiceChatResult& InResult) -> void { if (!InResult.IsSuccess()) { UE_LOGF(LogEOSVoiceChat, Warning, "RefreshAudioOutputDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(InResult)); RefreshAudioDevicesState->Result = InResult; } }))
```

<a id="sym-561119"></a>

## FEOSAudioDevicePool::RefreshAudioDevices::__anon2b2885250102

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 49 · function

```
void FEOSAudioDevicePool::RefreshAudioDevices::__anon2b2885250102(const FVoiceChatResult& InResult)
```

Лямбда AST · строки 49–56

```
48 Захват лямбды — [RefreshAudioDevicesState]
50 Если (!InResult.IsSuccess())
52   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "RefreshAudioInputDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(InResult))
54   Записывает в RefreshAudioDevicesState->Result значение InResult
```

<a id="sym-561120"></a>

## FEOSAudioDevicePool::RefreshAudioDevices::__anon2b2885250202

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 58 · function

```
void FEOSAudioDevicePool::RefreshAudioDevices::__anon2b2885250202(const FVoiceChatResult& InResult)
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [RefreshAudioDevicesState]
59 Если (!InResult.IsSuccess())
61   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "RefreshAudioOutputDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(InResult))
63   Записывает в RefreshAudioDevicesState->Result значение InResult
```

<a id="sym-561121"></a>

## FEOSAudioDevicePool::RefreshAudioInputDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 68 · function

```
void FEOSAudioDevicePool::RefreshAudioInputDevices(const FOnAudioDevicePoolRefreshAudioInputDevicesCompleteDelegate & Delegate)
```

AST · строки 68–75

```
70 Записывает в CachedInputDeviceInfos значение GetRtcInputDeviceInfos(DefaultInputDeviceInfoIdx)
72 Вызывает UE_LOGF(LogEOSVoiceChat, Verbose, "RefreshAudioInputDevices InputDeviceInfos=[%ls] DefaultInputDeviceInfoIdx=[%d]", *FString::JoinBy(CachedInputDeviceInfos, TEXT(", "), &FVoiceChatDeviceInfo::ToDebugString), DefaultInputDeviceInfoIdx)
74 Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
```

<a id="sym-561122"></a>

## FEOSAudioDevicePool::RefreshAudioOutputDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 77 · function

```
void FEOSAudioDevicePool::RefreshAudioOutputDevices(const FOnAudioDevicePoolRefreshAudioOutputDevicesCompleteDelegate & Delegate)
```

AST · строки 77–84

```
79 Записывает в CachedOutputDeviceInfos значение GetRtcOutputDeviceInfos(DefaultOutputDeviceInfoIdx)
81 Вызывает UE_LOGF(LogEOSVoiceChat, Verbose, "RefreshAudioOutputDevices OutputDeviceInfos=[%ls] DefaultOutputDeviceInfoIdx=[%d]", *FString::JoinBy(CachedOutputDeviceInfos, TEXT(", "), &FVoiceChatDeviceInfo::ToDebugString), DefaultOutputDeviceInfoIdx)
83 Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
```

<a id="sym-561123"></a>

## FEOSAudioDevicePool::GetRtcInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 86 · function

```
TArray<FVoiceChatDeviceInfo> FEOSAudioDevicePool::GetRtcInputDeviceInfos(int32 & OutDefaultDeviceIdx) const
```

AST · строки 86–129

```
88 Объявляет — TArray<FVoiceChatDeviceInfo> InputDeviceInfos;
89 Объявляет — EOS_HRTCAudio RTCAudioHandle = EOS_RTC_GetAudioInterface(EosRtcInterface);
91 Объявляет — EOS_RTCAudio_GetAudioInputDevicesCountOptions CountOptions = {};
92 Записывает в CountOptions.ApiVersion значение 1
93 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_GETAUDIOINPUTDEVICESCOUNT_API_LATEST, 1)
95 Объявляет — uint32_t Count = EOS_RTCAudio_GetAudioInputDevicesCount(RTCAudioHandle, &CountOptions);
97 Цикл — for (uint32_t Index = 0; Index < Count; Index++)
99   Объявляет — EOS_RTCAudio_GetAudioInputDeviceByIndexOptions GetByIndexOptions = {};
100   Записывает в GetByIndexOptions.ApiVersion значение 1
101   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_GETAUDIOINPUTDEVICEBYINDEX_API_LATEST, 1)
102   Записывает в GetByIndexOptions.DeviceInfoIndex значение Index
103   Если (const EOS_RTCAudio_AudioInputDeviceInfo* DeviceInfo = EOS_RTCAudio_GetAudioInputDeviceByIndex(RTCAudioHandle, &GetByIndexOptions))
105     Объявляет — FString DeviceName = UTF8_TO_TCHAR(DeviceInfo->DeviceName);
106     Если (DeviceName != TEXT("Default Device"))
108       Объявляет — FVoiceChatDeviceInfo& InputDeviceInfo = InputDeviceInfos.Emplace_GetRef();
109       Записывает в InputDeviceInfo.DisplayName значение MoveTemp(DeviceName)
110       Записывает в InputDeviceInfo.Id значение UTF8_TO_TCHAR(DeviceInfo->DeviceId)
111       Если (DeviceInfo->bDefaultDevice)
113         Записывает в OutDefaultDeviceIdx значение InputDeviceInfos.Num() - 1
117   Иначе
119     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "EOS_RTCAudio_GetAudioInputDeviceByIndex failed: DevicesInfo=nullptr")
123 Если (Count == 0)
125   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "EOS_RTCAudio_GetAudioInputDevicesCount failed: DevicesCount=0")
128 Возвращает InputDeviceInfos
```

<a id="sym-561124"></a>

## FEOSAudioDevicePool::GetRtcOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 131 · function

```
TArray<FVoiceChatDeviceInfo> FEOSAudioDevicePool::GetRtcOutputDeviceInfos(int32 & OutDefaultDeviceIdx) const
```

AST · строки 131–175

```
133 Записывает в OutDefaultDeviceIdx значение -1
134 Объявляет — TArray<FVoiceChatDeviceInfo> OutputDeviceInfos;
135 Объявляет — EOS_HRTCAudio RTCAudioHandle = EOS_RTC_GetAudioInterface(EosRtcInterface);
137 Объявляет — EOS_RTCAudio_GetAudioOutputDevicesCountOptions CountOptions = {};
138 Записывает в CountOptions.ApiVersion значение 1
139 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_GETAUDIOOUTPUTDEVICESCOUNT_API_LATEST, 1)
141 Объявляет — uint32_t Count = EOS_RTCAudio_GetAudioOutputDevicesCount(RTCAudioHandle, &CountOptions);
143 Цикл — for (uint32_t Index = 0; Index < Count; Index++)
145   Объявляет — EOS_RTCAudio_GetAudioOutputDeviceByIndexOptions GetByIndexOptions = {};
146   Записывает в GetByIndexOptions.ApiVersion значение 1
147   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_GETAUDIOOUTPUTDEVICEBYINDEX_API_LATEST, 1)
148   Записывает в GetByIndexOptions.DeviceInfoIndex значение Index
149   Если (const EOS_RTCAudio_AudioOutputDeviceInfo* DeviceInfo = EOS_RTCAudio_GetAudioOutputDeviceByIndex(RTCAudioHandle, &GetByIndexOptions))
151     Объявляет — FString DeviceName = UTF8_TO_TCHAR(DeviceInfo->DeviceName);
152     Если (DeviceName != TEXT("Default Device"))
154       Объявляет — FVoiceChatDeviceInfo& InputDeviceInfo = OutputDeviceInfos.Emplace_GetRef();
155       Записывает в InputDeviceInfo.DisplayName значение MoveTemp(DeviceName)
156       Записывает в InputDeviceInfo.Id значение UTF8_TO_TCHAR(DeviceInfo->DeviceId)
157       Если (DeviceInfo->bDefaultDevice)
159         Записывает в OutDefaultDeviceIdx значение OutputDeviceInfos.Num() - 1
163   Иначе
165     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "EOS_RTCAudio_GetAudioOutputDeviceByIndex failed: DevicesInfo=nullptr")
169 Если (Count == 0)
171   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "EOS_RTCAudio_GetAudioOutputDevicesCount failed: DevicesCount=0")
174 Возвращает OutputDeviceInfos
```

<a id="sym-561125"></a>

## FEOSAudioDevicePool::GetCachedInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 177 · function

```
const TArray<FVoiceChatDeviceInfo> & FEOSAudioDevicePool::GetCachedInputDeviceInfos() const
```

Границы Ctags · строки 177–180

```
179 Возвращает CachedInputDeviceInfos
```

<a id="sym-561126"></a>

## FEOSAudioDevicePool::GetCachedOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 182 · function

```
const TArray<FVoiceChatDeviceInfo> & FEOSAudioDevicePool::GetCachedOutputDeviceInfos() const
```

Границы Ctags · строки 182–185

```
184 Возвращает CachedOutputDeviceInfos
```

<a id="sym-561127"></a>

## FEOSAudioDevicePool::GetDefaultInputDeviceInfoIdx

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 187 · function

```
int32 FEOSAudioDevicePool::GetDefaultInputDeviceInfoIdx() const
```

AST · строки 187–190

```
189 Возвращает DefaultInputDeviceInfoIdx
```

<a id="sym-561128"></a>

## FEOSAudioDevicePool::GetDefaultOutputDeviceInfoIdx

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.cpp, строка 192 · function

```
int32 FEOSAudioDevicePool::GetDefaultOutputDeviceInfoIdx() const
```

AST · строки 192–195

```
194 Возвращает DefaultOutputDeviceInfoIdx
```

<a id="sym-561129"></a>

## FEOSAudioDevicePool::FEOSAudioDevicePool

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 12 · prototype

```
FEOSAudioDevicePool::FEOSAudioDevicePool(EOS_HRTC & InEosRtcInterface)
```

[Разбор связанной реализации](symbols-0562.md#sym-561117)

<a id="sym-561130"></a>

## FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 15 · prototype

```
FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam(FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561131"></a>

## FEOSAudioDevicePool::RefreshAudioDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 16 · prototype

```
void FEOSAudioDevicePool::RefreshAudioDevices(const FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561118)

<a id="sym-561132"></a>

## FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 18 · prototype

```
FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam(FOnAudioDevicePoolRefreshAudioInputDevicesCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioDevicePoolRefreshAudioInputDevicesCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561133"></a>

## FEOSAudioDevicePool::RefreshAudioInputDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 19 · prototype

```
void FEOSAudioDevicePool::RefreshAudioInputDevices(const FOnAudioDevicePoolRefreshAudioInputDevicesCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561121)

<a id="sym-561134"></a>

## FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 21 · prototype

```
FEOSAudioDevicePool::DECLARE_DELEGATE_OneParam(FOnAudioDevicePoolRefreshAudioOutputDevicesCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAudioDevicePoolRefreshAudioOutputDevicesCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561135"></a>

## FEOSAudioDevicePool::RefreshAudioOutputDevices

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 22 · prototype

```
void FEOSAudioDevicePool::RefreshAudioOutputDevices(const FOnAudioDevicePoolRefreshAudioOutputDevicesCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561122)

<a id="sym-561136"></a>

## FEOSAudioDevicePool::GetCachedInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 24 · prototype

```
const TArray<FVoiceChatDeviceInfo> & FEOSAudioDevicePool::GetCachedInputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561125)

<a id="sym-561137"></a>

## FEOSAudioDevicePool::GetCachedOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 25 · prototype

```
const TArray<FVoiceChatDeviceInfo> & FEOSAudioDevicePool::GetCachedOutputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561126)

<a id="sym-561138"></a>

## FEOSAudioDevicePool::GetDefaultInputDeviceInfoIdx

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 27 · prototype

```
int32 FEOSAudioDevicePool::GetDefaultInputDeviceInfoIdx() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561127)

<a id="sym-561139"></a>

## FEOSAudioDevicePool::GetDefaultOutputDeviceInfoIdx

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 28 · prototype

```
int32 FEOSAudioDevicePool::GetDefaultOutputDeviceInfoIdx() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561128)

<a id="sym-561140"></a>

## FEOSAudioDevicePool::GetRtcInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 30 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSAudioDevicePool::GetRtcInputDeviceInfos(int32 & OutDefaultDeviceIdx) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561123)

<a id="sym-561141"></a>

## FEOSAudioDevicePool::GetRtcOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSAudioDevicePool.h, строка 31 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSAudioDevicePool::GetRtcOutputDeviceInfos(int32 & OutDefaultDeviceIdx) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561124)

<a id="sym-561142"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 32 · prototype

```
DEFINE_LOG_CATEGORY(LogEOSVoiceChat)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-561143"></a>

## __anon2bf192bf0111::LexToString

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 54 · function

```
const TCHAR * __anon2bf192bf0111::LexToString(EEOSVoiceInitializationPath Path)
```

AST · строки 54–63

```
56 Выбор ветви — switch (Path)
58   Ветка default
58   Ветка EEOSVoiceInitializationPath::None
58     Возвращает TEXT("None")
59   Ветка EEOSVoiceInitializationPath::PlatformHandleInjected
59     Возвращает TEXT("PlatformHandleInjected")
60   Ветка EEOSVoiceInitializationPath::NamedConfig
60     Возвращает TEXT("NamedConfig")
61   Ветка EEOSVoiceInitializationPath::LegacyInlineConfig
61     Возвращает TEXT("LegacyInlineConfig")
```

<a id="sym-561144"></a>

## FEOSVoiceChat::FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 67 · function

```
FEOSVoiceChat::FEOSVoiceChat(IEOSSDKManager & InSDKManager,const IEOSPlatformHandlePtr & InPlatformHandle)
```

AST · строки 67–74

```
68 Инициализирует — : SDKManager(InSDKManager)
70 Вызывает SetPlatformHandle(InPlatformHandle)
71 Ветка препроцессора — #if !UE_BUILD_SHIPPING
72   Записывает в InitializationPath значение static_cast<uint8>(EEOSVoiceInitializationPath::None)
```

<a id="sym-561145"></a>

## FEOSVoiceChat::FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 76 · function

```
FEOSVoiceChat::FEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

AST · строки 76–79

```
77 Инициализирует — : SDKManager(InSDKManager)
78 Пустое тело функции.
```

<a id="sym-561146"></a>

## FEOSVoiceChat::~FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 81 · function

```
FEOSVoiceChat::~FEOSVoiceChat()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-561147"></a>

## FEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 86 · function

```
bool FEOSVoiceChat::Initialize()
```

AST · строки 86–94

```
88 Если (!IsInitialized())
90   Вызывает Initialize(FOnVoiceChatInitializeCompleteDelegate())
93 Возвращает IsInitialized()
```

<a id="sym-561148"></a>

## FEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 96 · function

```
bool FEOSVoiceChat::Uninitialize()
```

AST · строки 96–110

```
98 Объявляет — bool bIsDone = false;
99 Вызывает Uninitialize(FOnVoiceChatUninitializeCompleteDelegate::CreateLambda([&bIsDone](const FVoiceChatResult& Result) { bIsDone = true; }))
104 Цикл с условием — while (!bIsDone)
106   Вызывает EosPlatformHandle->Tick()
109 Возвращает !IsInitialized()
```

<a id="sym-561149"></a>

## FEOSVoiceChat::Uninitialize::__anon2bf192bf0202

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 100 · function

```
FEOSVoiceChat::Uninitialize::__anon2bf192bf0202(const FVoiceChatResult& Result)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&bIsDone]
101 Записывает в bIsDone значение true
```

<a id="sym-561150"></a>

## FEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 112 · function

```
void FEOSVoiceChat::Initialize(const FOnVoiceChatInitializeCompleteDelegate & InitCompleteDelegate)
```

AST · строки 112–283

```
114 Объявляет — FVoiceChatResult Result(FVoiceChatResult::CreateSuccess());
116 Выбор ветви — switch (InitSession.State)
118   Ветка EInitializationState::Uninitialized
120     Объявляет — bool bEnabled = true;
121     Вызывает GConfig->GetBool(CONFIG_SECTION_NAME, TEXT("bEnabled"), bEnabled, CONFIG_FILE)
122     Объявляет — FString PlatformConfigName;
123     Если (OverridePlatformConfigName.IsSet())
125       Записывает в PlatformConfigName значение OverridePlatformConfigName.GetValue()
127     Иначе
127       Если (!GConfig->GetString(CONFIG_SECTION_NAME, TEXT("PlatformConfigName"), PlatformConfigName, CONFIG_FILE) || PlatformConfigName.IsEmpty())
129         Записывает в PlatformConfigName значение SDKManager.GetDefaultPlatformConfigName()
132     Если (bEnabled)
134       Записывает в InitSession.State значение EInitializationState::Initializing
136       Ветка препроцессора — #if !UE_BUILD_SHIPPING
137         Если (EosPlatformHandle)
139           Записывает в InitializationPath значение static_cast<uint8>(EEOSVoiceInitializationPath::PlatformHandleInjected)
143       Если (!EosPlatformHandle)
145         Если (SDKManager.IsInitialized())
147           Если (!PlatformConfigName.IsEmpty())
150             Записывает в EosPlatformHandle значение SDKManager.CreatePlatform(PlatformConfigName)
152             Ветка препроцессора — #if !UE_BUILD_SHIPPING
153               Записывает в InitializationPath значение static_cast<uint8>(EEOSVoiceInitializationPath::NamedConfig)
157           Иначе
160             Объявляет — FString ConfigProductId;
161             Объявляет — FString ConfigSandboxId;
162             Объявляет — FString ConfigDeploymentId;
163             Объявляет — FString ConfigClientId;
164             Объявляет — FString ConfigClientSecret;
165             Объявляет — FString ConfigEncryptionKey;
166             Объявляет — FString ConfigOverrideCountryCode;
167             Объявляет — FString ConfigOverrideLocaleCode;
168             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("ProductId"), ConfigProductId, CONFIG_FILE)
169             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("SandboxId"), ConfigSandboxId, CONFIG_FILE)
170             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("DeploymentId"), ConfigDeploymentId, CONFIG_FILE)
171             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("ClientId"), ConfigClientId, CONFIG_FILE)
172             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("ClientSecret"), ConfigClientSecret, CONFIG_FILE)
173             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("ClientEncryptionKey"), ConfigEncryptionKey, CONFIG_FILE)
174             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("OverrideCountryCode"), ConfigOverrideCountryCode, CONFIG_FILE)
175             Вызывает GConfig->GetString(CONFIG_SECTION_NAME, TEXT("OverrideLocaleCode"), ConfigOverrideLocaleCode, CONFIG_FILE)
176             Объявляет — const FTCHARToUTF8 Utf8ProductId(*ConfigProductId);
177             Объявляет — const FTCHARToUTF8 Utf8SandboxId(*ConfigSandboxId);
178             Объявляет — const FTCHARToUTF8 Utf8DeploymentId(*ConfigDeploymentId);
179             Объявляет — const FTCHARToUTF8 Utf8ClientId(*ConfigClientId);
180             Объявляет — const FTCHARToUTF8 Utf8ClientSecret(*ConfigClientSecret);
181             Объявляет — const FTCHARToUTF8 Utf8EncryptionKey(*ConfigEncryptionKey);
182             Объявляет — const FTCHARToUTF8 Utf8OverrideCountryCode(*ConfigOverrideCountryCode);
183             Объявляет — const FTCHARToUTF8 Utf8OverrideLocaleCode(*ConfigOverrideLocaleCode);
184             Объявляет — EOS_Platform_Options PlatformOptions = { };
185             Записывает в PlatformOptions.ApiVersion значение 14
186             Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_OPTIONS_API_LATEST, 15)
187             Записывает в PlatformOptions.Reserved значение nullptr
188             Записывает в PlatformOptions.SystemSpecificOptions значение nullptr
189             Записывает в PlatformOptions.ProductId значение ConfigProductId.IsEmpty() ? nullptr : Utf8ProductId.Get()
190             Записывает в PlatformOptions.SandboxId значение ConfigSandboxId.IsEmpty() ? nullptr : Utf8SandboxId.Get()
191             Записывает в PlatformOptions.ClientCredentials.ClientId значение ConfigClientId.IsEmpty() ? nullptr : Utf8ClientId.Get()
192             Записывает в PlatformOptions.ClientCredentials.ClientSecret значение ConfigClientSecret.IsEmpty() ? nullptr : Utf8ClientSecret.Get()
193             Записывает в PlatformOptions.bIsServer значение false
194             Записывает в PlatformOptions.EncryptionKey значение ConfigEncryptionKey.IsEmpty() ? nullptr : Utf8EncryptionKey.Get()
195             Записывает в PlatformOptions.OverrideCountryCode значение ConfigOverrideCountryCode.IsEmpty() ? nullptr : Utf8OverrideCountryCode.Get()
196             Записывает в PlatformOptions.OverrideLocaleCode значение ConfigOverrideLocaleCode.IsEmpty() ? nullptr : Utf8OverrideLocaleCode.Get()
197             Записывает в PlatformOptions.DeploymentId значение ConfigDeploymentId.IsEmpty() ? nullptr : Utf8DeploymentId.Get()
198             Записывает в PlatformOptions.Flags значение EOS_PF_DISABLE_OVERLAY
199             Записывает в PlatformOptions.CacheDirectory значение nullptr
200             Записывает в PlatformOptions.TickBudgetInMilliseconds значение 1
201             Записывает в PlatformOptions.IntegratedPlatformOptionsContainerHandle значение nullptr
202             Записывает в PlatformOptions.TaskNetworkTimeoutSeconds значение nullptr
203             Ветка препроцессора — #if UE_EDITOR
206             Объявляет — EOS_Platform_RTCOptions PlatformRTCOptions = {};
207             Записывает в PlatformRTCOptions.ApiVersion значение 3
208             Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_PLATFORM_RTCOPTIONS_API_LATEST, 3)
209             Записывает в PlatformRTCOptions.Reserved значение nullptr
210             Записывает в PlatformRTCOptions.BackgroundMode значение EOS_ERTCBackgroundMode::EOS_RTCBM_KeepRoomsAlive
211             Объявляет — FString RTCBackgroundModeStr;
212             Если (GConfig->GetString(CONFIG_SECTION_NAME, TEXT("RTCBackgroundMode"), RTCBackgroundModeStr, CONFIG_FILE))
214               Вызывает LexFromString(PlatformRTCOptions.BackgroundMode, *RTCBackgroundModeStr)
216             Записывает в PlatformOptions.RTCOptions значение &PlatformRTCOptions
217             Записывает в EosPlatformHandle значение EOSPlatformCreate(PlatformOptions)
219             Ветка препроцессора — #if !UE_BUILD_SHIPPING
220               Записывает в InitializationPath значение static_cast<uint8>(EEOSVoiceInitializationPath::LegacyInlineConfig)
225           Если (!EosPlatformHandle)
227             Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Initialize CreatePlatform failed")
228             Записывает в Result значение FVoiceChatResult(EVoiceChatResult::ImplementationError)
231         Иначе
233           Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Initialize SDKManager not initialized")
234           Записывает в Result значение FVoiceChatResult(EVoiceChatResult::ImplementationError)
238       Если (Result.IsSuccess())
240         Записывает в InitSession.EosRtcInterface значение EOS_Platform_GetRTCInterface(*EosPlatformHandle)
241         Записывает в InitSession.EosLobbyInterface значение EOS_Platform_GetLobbyInterface(*EosPlatformHandle)
242         Если (InitSession.EosRtcInterface && InitSession.EosLobbyInterface)
244           Вызывает BindInitCallbacks()
245           Записывает в InitSession.State значение EInitializationState::Initialized
246           Вызывает PostInitialize()
247           Записывает в Result значение FVoiceChatResult::CreateSuccess()
249         Иначе
251           Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Initialize failed to get interface handles")
252           Записывает в Result значение FVoiceChatResult(EVoiceChatResult::ImplementationError)
256     Иначе
258       Записывает в Result значение VoiceChat::Errors::NotEnabled()
261     Если (!Result.IsSuccess())
263       Вызывает InitSession.Reset()
266     Выходит из ближайшего цикла или switch — break;
268   Ветка EInitializationState::Uninitializing
269     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Initialize call unexpected while State=Uninitializing")
270     Записывает в Result значение VoiceChat::Errors::InvalidState()
271     Выходит из ближайшего цикла или switch — break;
272   Ветка EInitializationState::Initializing
273     Вызывает checkNoEntry()
274     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Initialize call unexpected while State=Initializing")
275     Записывает в Result значение VoiceChat::Errors::InvalidState()
276     Выходит из ближайшего цикла или switch — break;
277   Ветка EInitializationState::Initialized
278     Записывает в Result значение FVoiceChatResult::CreateSuccess()
279     Выходит из ближайшего цикла или switch — break;
282 Вызывает InitCompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-561151"></a>

## FEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 285 · function

```
void FEOSVoiceChat::Uninitialize(const FOnVoiceChatUninitializeCompleteDelegate & UninitCompleteDelegate)
```

AST · строки 285–344

```
287 Выбор ветви — switch (InitSession.State)
289   Ветка EInitializationState::Uninitialized
290     Вызывает UninitCompleteDelegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EInitializationState::Uninitializing
293     Вызывает InitSession.UninitializeCompleteDelegates.Emplace(UninitCompleteDelegate)
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EInitializationState::Initializing
296     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Uninitialize call unexpected while State=Initializing")
297     Вызывает UninitCompleteDelegate.ExecuteIfBound(VoiceChat::Errors::InvalidState())
298     Выходит из ближайшего цикла или switch — break;
299   Ветка EInitializationState::Initialized
300     Записывает в InitSession.State значение EInitializationState::Uninitializing
301     Вызывает InitSession.UninitializeCompleteDelegates.Emplace(UninitCompleteDelegate)
303     Объявляет — auto CompleteUninitialize = [this]() { PreUninitialize(); UnbindInitCallbacks(); const TArray<FOnVoiceChatUninitializeCompleteDelegate> UninitializeCompleteDelegates = MoveTemp(InitSession.UninitializeCompleteDelegates); InitSession.Reset(); for (const FOnVoiceChatUninitializeCompleteDelegate& UninitializeCompleteDelegate : UninitializeCompleteDelegates) { UninitializeCompleteDelegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess()); } };
316     Если (IsConnected())
318       Вызывает Disconnect(FOnVoiceChatDisconnectCompleteDelegate::CreateLambda([this, CompleteUninitialize](const FVoiceChatResult& Result) { if (Result.IsSuccess()) { CompleteUninitialize(); } else { UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Uninitialize failed %ls", *LexToString(Result)); InitSession.State = EInitializationState::Initialized; const TArray<FOnVoiceChatUninitializeCompleteDelegate> Delegates = MoveTemp(InitSession.UninitializeCompleteDelegates); for (const FOnVoiceChatUninitializeCompleteDelegate& Delegate : Delegates) { Delegate.ExecuteIfBound(Result); } } }))
338     Иначе
340       Вызывает CompleteUninitialize()
342     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-561152"></a>

## FEOSVoiceChat::Uninitialize::__anon2bf192bf0302

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 304 · function

```
FEOSVoiceChat::Uninitialize::__anon2bf192bf0302()
```

Лямбда AST · строки 304–314

```
303 Захват лямбды — [this]
305 Вызывает PreUninitialize()
306 Вызывает UnbindInitCallbacks()
308 Объявляет — const TArray<FOnVoiceChatUninitializeCompleteDelegate> UninitializeCompleteDelegates = MoveTemp(InitSession.UninitializeCompleteDelegates);
309 Вызывает InitSession.Reset()
310 Перебор — for (const FOnVoiceChatUninitializeCompleteDelegate& UninitializeCompleteDelegate : UninitializeCompleteDelegates)
312   Вызывает UninitializeCompleteDelegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
```

<a id="sym-561153"></a>

## FEOSVoiceChat::Uninitialize::__anon2bf192bf0402

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 319 · function

```
FEOSVoiceChat::Uninitialize::__anon2bf192bf0402(const FVoiceChatResult& Result)
```

Лямбда AST · строки 319–336

```
318 Захват лямбды — [this, CompleteUninitialize]
320 Если (Result.IsSuccess())
322   Вызывает CompleteUninitialize()
324 Иначе
326   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "FEOSVoiceChat::Uninitialize failed %ls", *LexToString(Result))
328   Записывает в InitSession.State значение EInitializationState::Initialized
330   Объявляет — const TArray<FOnVoiceChatUninitializeCompleteDelegate> Delegates = MoveTemp(InitSession.UninitializeCompleteDelegates);
331   Перебор — for (const FOnVoiceChatUninitializeCompleteDelegate& Delegate : Delegates)
333     Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-561154"></a>

## FEOSVoiceChat::IsInitialized

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 346 · function

```
bool FEOSVoiceChat::IsInitialized() const
```

Результат определяет оператор == для левого операнда InitSession.State и правого операнда EInitializationState::Initialized.

AST · строки 346–349

```
348 Возвращает InitSession.State == EInitializationState::Initialized
```

<a id="sym-561155"></a>

## FEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 351 · function

```
IVoiceChatUser * FEOSVoiceChat::CreateUser()
```

AST · строки 351–356

```
353 Объявляет — const FEOSVoiceChatUserRef& User = VoiceChatUsers.Emplace_GetRef(MakeShared<FEOSVoiceChatUser, ESPMode::ThreadSafe>(*this));
355 Возвращает &User.Get()
```

<a id="sym-561156"></a>

## FEOSVoiceChat::ReleaseUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 358 · function

```
void FEOSVoiceChat::ReleaseUser(IVoiceChatUser * User)
```

AST с фрагментами · строки 358–384

```
360 Если (User)
362   Если (IsInitialized() && IsConnected() && User->IsLoggedIn())
366     Вызывает UE_LOGF(LogEOSVoiceChat, Log, "ReleaseUser User=[%p] Logging out", User)
367     Вызывает User->Logout(FOnVoiceChatLogoutCompleteDelegate::CreateLambda([this, WeakThis = AsWeak(), User](const FString& PlayerName, const FVoiceChatResult& Result) { CHECKPIN(); if (!Result.IsSuccess()) { UE_LOGF(LogEOSVoiceChat, Warning, "ReleaseUser User=[%p] Logout failed, Result=[%ls]", User, *LexToString(Result)) } ScheduleReleaseUser(User); }))
379   Иначе
381     Вызывает ScheduleReleaseUser(User)
```

<a id="sym-561157"></a>

## FEOSVoiceChat::ReleaseUser::__anon2bf192bf0502

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 368 · function

```
FEOSVoiceChat::ReleaseUser::__anon2bf192bf0502(const FString& PlayerName, const FVoiceChatResult& Result)
```

Лямбда AST с фрагментами · строки 368–377

```
367 Захват лямбды — [this, WeakThis = AsWeak(), User]
369 Вызывает CHECKPIN()
371 Если (!Result.IsSuccess())
373   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "ReleaseUser User=[%p] Logout failed, Result=[%ls]", User, *LexToString(Result))
376 Вызывает ScheduleReleaseUser(User)
```

<a id="sym-561158"></a>

## FEOSVoiceChat::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 388 · function

```
void FEOSVoiceChat::SetSetting(const FString & Name,const FString & Value)
```

AST · строки 388–391

```
390 Вызывает GetVoiceChatUser().SetSetting(Name, Value)
```

<a id="sym-561159"></a>

## FEOSVoiceChat::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 393 · function

```
FString FEOSVoiceChat::GetSetting(const FString & Name)
```

AST · строки 393–396

```
395 Возвращает GetVoiceChatUser().GetSetting(Name)
```

<a id="sym-561160"></a>

## FEOSVoiceChat::SetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 398 · function

```
void FEOSVoiceChat::SetAudioInputVolume(float Volume)
```

AST · строки 398–401

```
400 Вызывает GetVoiceChatUser().SetAudioInputVolume(Volume)
```

<a id="sym-561161"></a>

## FEOSVoiceChat::SetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 403 · function

```
void FEOSVoiceChat::SetAudioOutputVolume(float Volume)
```

AST · строки 403–406

```
405 Вызывает GetVoiceChatUser().SetAudioOutputVolume(Volume)
```

<a id="sym-561162"></a>

## FEOSVoiceChat::GetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 408 · function

```
float FEOSVoiceChat::GetAudioInputVolume() const
```

AST · строки 408–411

```
410 Возвращает GetVoiceChatUser().GetAudioInputVolume()
```

<a id="sym-561163"></a>

## FEOSVoiceChat::GetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 413 · function

```
float FEOSVoiceChat::GetAudioOutputVolume() const
```

AST · строки 413–416

```
415 Возвращает GetVoiceChatUser().GetAudioOutputVolume()
```

<a id="sym-561164"></a>

## FEOSVoiceChat::SetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 418 · function

```
void FEOSVoiceChat::SetAudioInputDeviceMuted(bool bIsMuted)
```

AST · строки 418–421

```
420 Вызывает GetVoiceChatUser().SetAudioInputDeviceMuted(bIsMuted)
```

<a id="sym-561165"></a>

## FEOSVoiceChat::SetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 423 · function

```
void FEOSVoiceChat::SetAudioOutputDeviceMuted(bool bIsMuted)
```

AST · строки 423–426

```
425 Вызывает GetVoiceChatUser().SetAudioOutputDeviceMuted(bIsMuted)
```

<a id="sym-561166"></a>

## FEOSVoiceChat::GetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 428 · function

```
bool FEOSVoiceChat::GetAudioInputDeviceMuted() const
```

AST · строки 428–431

```
430 Возвращает GetVoiceChatUser().GetAudioInputDeviceMuted()
```

<a id="sym-561167"></a>

## FEOSVoiceChat::GetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 433 · function

```
bool FEOSVoiceChat::GetAudioOutputDeviceMuted() const
```

AST · строки 433–436

```
435 Возвращает GetVoiceChatUser().GetAudioOutputDeviceMuted()
```

<a id="sym-561168"></a>

## FEOSVoiceChat::GetAvailableInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 438 · function

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChat::GetAvailableInputDeviceInfos() const
```

AST · строки 438–441

```
440 Возвращает GetVoiceChatUser().GetAvailableInputDeviceInfos()
```

<a id="sym-561169"></a>

## FEOSVoiceChat::GetAvailableOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 443 · function

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChat::GetAvailableOutputDeviceInfos() const
```

AST · строки 443–446

```
445 Возвращает GetVoiceChatUser().GetAvailableOutputDeviceInfos()
```

<a id="sym-561170"></a>

## FEOSVoiceChat::OnVoiceChatAvailableAudioDevicesChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 448 · function

```
FOnVoiceChatAvailableAudioDevicesChangedDelegate & FEOSVoiceChat::OnVoiceChatAvailableAudioDevicesChanged()
```

Границы Ctags · строки 448–451

```
450 Возвращает GetVoiceChatUser().OnVoiceChatAvailableAudioDevicesChanged()
```

<a id="sym-561171"></a>

## FEOSVoiceChat::SetInputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 453 · function

```
void FEOSVoiceChat::SetInputDeviceId(const FString & InputDeviceId)
```

AST · строки 453–456

```
455 Вызывает GetVoiceChatUser().SetInputDeviceId(InputDeviceId)
```

<a id="sym-561172"></a>

## FEOSVoiceChat::SetOutputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 458 · function

```
void FEOSVoiceChat::SetOutputDeviceId(const FString & OutputDeviceId)
```

AST · строки 458–461

```
460 Вызывает GetVoiceChatUser().SetOutputDeviceId(OutputDeviceId)
```

<a id="sym-561173"></a>

## FEOSVoiceChat::GetInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 463 · function

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetInputDeviceInfo() const
```

AST · строки 463–466

```
465 Возвращает GetVoiceChatUser().GetInputDeviceInfo()
```

<a id="sym-561174"></a>

## FEOSVoiceChat::GetOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 468 · function

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetOutputDeviceInfo() const
```

AST · строки 468–471

```
470 Возвращает GetVoiceChatUser().GetOutputDeviceInfo()
```

<a id="sym-561175"></a>

## FEOSVoiceChat::GetDefaultInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 473 · function

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetDefaultInputDeviceInfo() const
```

AST · строки 473–476

```
475 Возвращает GetVoiceChatUser().GetDefaultInputDeviceInfo()
```

<a id="sym-561176"></a>

## FEOSVoiceChat::GetDefaultOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 478 · function

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetDefaultOutputDeviceInfo() const
```

AST · строки 478–481

```
480 Возвращает GetVoiceChatUser().GetDefaultOutputDeviceInfo()
```

<a id="sym-561177"></a>

## FEOSVoiceChat::Connect

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 483 · function

```
void FEOSVoiceChat::Connect(const FOnVoiceChatConnectCompleteDelegate & Delegate)
```

AST · строки 483–511

```
485 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
487 Если (!IsInitialized())
489   Записывает в Result значение VoiceChat::Errors::NotInitialized()
491 Иначе
491   Если (ConnectionState == EConnectionState::Disconnecting)
493     Записывает в Result значение VoiceChat::Errors::DisconnectInProgress()
496 Если (!Result.IsSuccess())
498   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "Connect %ls", *LexToString(Result))
499   Вызывает Delegate.ExecuteIfBound(Result)
501 Иначе
501   Если (IsConnected())
503     Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
505   Иначе
507     Записывает в ConnectionState значение EConnectionState::Connected
508     Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
509     Вызывает OnVoiceChatConnected().Broadcast()
```

<a id="sym-561178"></a>

## FEOSVoiceChat::Disconnect

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 513 · function

```
void FEOSVoiceChat::Disconnect(const FOnVoiceChatDisconnectCompleteDelegate & Delegate)
```

AST · строки 513–589

```
516 Если (IsConnected())
518   Записывает в ConnectionState значение EConnectionState::Disconnecting
520   Объявляет — TSet<FEOSVoiceChatUser*> UsersToLogout;
522   Если (SingleUserVoiceChatUser)
524     Объявляет — FEOSVoiceChatUser::ELoginState LoginState = SingleUserVoiceChatUser->LoginSession.State;
525     Если (LoginState == FEOSVoiceChatUser::ELoginState::LoggedIn || LoginState == FEOSVoiceChatUser::ELoginState::LoggingOut)
527       Вызывает UsersToLogout.Emplace(SingleUserVoiceChatUser)
530   Иначе
532     Перебор — for (const FEOSVoiceChatUserRef& VoiceChatUser : VoiceChatUsers)
534       Объявляет — FEOSVoiceChatUser::ELoginState LoginState = VoiceChatUser->LoginSession.State;
535       Если (LoginState == FEOSVoiceChatUser::ELoginState::LoggedIn || LoginState == FEOSVoiceChatUser::ELoginState::LoggingOut)
537         Вызывает UsersToLogout.Emplace(&VoiceChatUser.Get())
542   Если (UsersToLogout.Num() > 0)
544     Операция — struct FEOSVoiceChatDisconnectState { FVoiceChatResult Result = FVoiceChatResult::CreateSuccess(); FOnVoiceChatDisconnectCompleteDelegate CompletionDelegate; int32 UsersToLogoutCount; }
550     Объявляет — TSharedPtr<FEOSVoiceChatDisconnectState> DisconnectState = MakeShared<FEOSVoiceChatDisconnectState>();
551     Записывает в DisconnectState->UsersToLogoutCount значение UsersToLogout.Num()
552     Записывает в DisconnectState->CompletionDelegate значение Delegate
554     Перебор — for (FEOSVoiceChatUser* User : UsersToLogout)
556       Вызывает User->LogoutInternal(FOnVoiceChatLogoutCompleteDelegate::CreateLambda([this, User, DisconnectState](const FString& PlayerName, const FVoiceChatResult& PlayerResult) { if (!PlayerResult.IsSuccess()) { UE_LOGF(LogEOSVoiceChat, Warning, "Disconnect LogoutCompleteDelegate PlayerName=[%ls] Result=%ls", *PlayerName, *LexToString(PlayerResult)); DisconnectState->Result = PlayerResult; } DisconnectState->UsersToLogoutCount--; if (DisconnectState->UsersToLogoutCount == 0) { ConnectionState = DisconnectState->Result.IsSuccess() ? EConnectionState::Disconnected : EConnectionState::Connected; DisconnectState->CompletionDelegate.ExecuteIfBound(DisconnectState->Result); if (ConnectionState == EConnectionState::Disconnected) { OnVoiceChatDisconnected().Broadcast(DisconnectState->Result); } } }))
578   Иначе
580     Записывает в ConnectionState значение EConnectionState::Disconnected
581     Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
582     Вызывает OnVoiceChatDisconnected().Broadcast(FVoiceChatResult::CreateSuccess())
585 Иначе
587   Вызывает Delegate.ExecuteIfBound(FVoiceChatResult::CreateSuccess())
```

<a id="sym-561179"></a>

## FEOSVoiceChat::Disconnect::__anon2bf192bf0602

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 557 · function

```
FEOSVoiceChat::Disconnect::__anon2bf192bf0602(const FString& PlayerName, const FVoiceChatResult& PlayerResult)
```

Лямбда AST · строки 557–575

```
556 Захват лямбды — [this, User, DisconnectState]
558 Если (!PlayerResult.IsSuccess())
560   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "Disconnect LogoutCompleteDelegate PlayerName=[%ls] Result=%ls", *PlayerName, *LexToString(PlayerResult))
561   Записывает в DisconnectState->Result значение PlayerResult
564 Операция — DisconnectState->UsersToLogoutCount--
566 Если (DisconnectState->UsersToLogoutCount == 0)
568   Записывает в ConnectionState значение DisconnectState->Result.IsSuccess() ? EConnectionState::Disconnected : EConnectionState::Connected
569   Вызывает DisconnectState->CompletionDelegate.ExecuteIfBound(DisconnectState->Result)
570   Если (ConnectionState == EConnectionState::Disconnected)
572     Вызывает OnVoiceChatDisconnected().Broadcast(DisconnectState->Result)
```

<a id="sym-561180"></a>

## FEOSVoiceChat::IsConnecting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 591 · function

```
bool FEOSVoiceChat::IsConnecting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 591–594

```
593 Возвращает false
```

<a id="sym-561181"></a>

## FEOSVoiceChat::IsConnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 596 · function

```
bool FEOSVoiceChat::IsConnected() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EConnectionState::Connected.

AST · строки 596–599

```
598 Возвращает ConnectionState == EConnectionState::Connected
```

<a id="sym-561182"></a>

## FEOSVoiceChat::Login

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 601 · function

```
void FEOSVoiceChat::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & Delegate)
```

AST · строки 601–604

```
603 Вызывает GetVoiceChatUser().Login(PlatformId, PlayerName, Credentials, Delegate)
```

<a id="sym-561183"></a>

## FEOSVoiceChat::Logout

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 606 · function

```
void FEOSVoiceChat::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

AST · строки 606–609

```
608 Вызывает GetVoiceChatUser().Logout(Delegate)
```

<a id="sym-561184"></a>

## FEOSVoiceChat::IsLoggingIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 611 · function

```
bool FEOSVoiceChat::IsLoggingIn() const
```

AST · строки 611–614

```
613 Возвращает GetVoiceChatUser().IsLoggingIn()
```

<a id="sym-561185"></a>

## FEOSVoiceChat::IsLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 616 · function

```
bool FEOSVoiceChat::IsLoggedIn() const
```

AST · строки 616–619

```
618 Возвращает GetVoiceChatUser().IsLoggedIn()
```

<a id="sym-561186"></a>

## FEOSVoiceChat::OnVoiceChatLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 621 · function

```
FOnVoiceChatLoggedInDelegate & FEOSVoiceChat::OnVoiceChatLoggedIn()
```

Границы Ctags · строки 621–624

```
623 Возвращает GetVoiceChatUser().OnVoiceChatLoggedIn()
```

<a id="sym-561187"></a>

## FEOSVoiceChat::OnVoiceChatLoggedOut

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 626 · function

```
FOnVoiceChatLoggedOutDelegate & FEOSVoiceChat::OnVoiceChatLoggedOut()
```

Границы Ctags · строки 626–629

```
628 Возвращает GetVoiceChatUser().OnVoiceChatLoggedOut()
```

<a id="sym-561188"></a>

## FEOSVoiceChat::GetLoggedInPlayerName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 631 · function

```
FString FEOSVoiceChat::GetLoggedInPlayerName() const
```

AST · строки 631–634

```
633 Возвращает GetVoiceChatUser().GetLoggedInPlayerName()
```

<a id="sym-561189"></a>

## FEOSVoiceChat::BlockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 636 · function

```
void FEOSVoiceChat::BlockPlayers(const TArray<FString> & PlayerNames)
```

AST · строки 636–639

```
638 Вызывает GetVoiceChatUser().BlockPlayers(PlayerNames)
```

<a id="sym-561190"></a>

## FEOSVoiceChat::UnblockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 641 · function

```
void FEOSVoiceChat::UnblockPlayers(const TArray<FString> & PlayerNames)
```

AST · строки 641–644

```
643 Вызывает GetVoiceChatUser().UnblockPlayers(PlayerNames)
```

<a id="sym-561191"></a>

## FEOSVoiceChat::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 646 · function

```
void FEOSVoiceChat::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

AST · строки 646–649

```
648 Вызывает GetVoiceChatUser().JoinChannel(ChannelName, ChannelCredentials, ChannelType, Delegate, Channel3dProperties)
```

<a id="sym-561192"></a>

## FEOSVoiceChat::LeaveChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 651 · function

```
void FEOSVoiceChat::LeaveChannel(const FString & Channel,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

AST · строки 651–654

```
653 Вызывает GetVoiceChatUser().LeaveChannel(Channel, Delegate)
```

<a id="sym-561193"></a>

## FEOSVoiceChat::OnVoiceChatChannelJoined

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 656 · function

```
FOnVoiceChatChannelJoinedDelegate & FEOSVoiceChat::OnVoiceChatChannelJoined()
```

Границы Ctags · строки 656–659

```
658 Возвращает GetVoiceChatUser().OnVoiceChatChannelJoined()
```

<a id="sym-561194"></a>

## FEOSVoiceChat::OnVoiceChatChannelExited

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 661 · function

```
FOnVoiceChatChannelExitedDelegate & FEOSVoiceChat::OnVoiceChatChannelExited()
```

Границы Ctags · строки 661–664

```
663 Возвращает GetVoiceChatUser().OnVoiceChatChannelExited()
```

<a id="sym-561195"></a>

## FEOSVoiceChat::OnVoiceChatCallStatsUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 667 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate & FEOSVoiceChat::OnVoiceChatCallStatsUpdated()
```

Границы Ctags · строки 667–670

```
669 Возвращает GetVoiceChatUser().OnVoiceChatCallStatsUpdated()
```

<a id="sym-561196"></a>

## FEOSVoiceChat::OnVoiceChatCallStatsUpdated2

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 673 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate2 & FEOSVoiceChat::OnVoiceChatCallStatsUpdated2()
```

Границы Ctags · строки 673–676

```
675 Возвращает GetVoiceChatUser().OnVoiceChatCallStatsUpdated2()
```

<a id="sym-561197"></a>

## FEOSVoiceChat::GetChannelCallStats

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 678 · function

```
TOptional<FVoiceChatCallStats> FEOSVoiceChat::GetChannelCallStats(const FString & ChannelName) const
```

AST · строки 678–681

```
680 Возвращает GetVoiceChatUser().GetChannelCallStats(ChannelName)
```

<a id="sym-561198"></a>

## FEOSVoiceChat::Set3DPosition

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 683 · function

```
void FEOSVoiceChat::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

AST · строки 683–686

```
685 Вызывает GetVoiceChatUser().Set3DPosition(ChannelName, Position)
```

<a id="sym-561199"></a>

## FEOSVoiceChat::GetChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 688 · function

```
TArray<FString> FEOSVoiceChat::GetChannels() const
```

AST · строки 688–691

```
690 Возвращает GetVoiceChatUser().GetChannels()
```

<a id="sym-561200"></a>

## FEOSVoiceChat::GetPlayersInChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 693 · function

```
TArray<FString> FEOSVoiceChat::GetPlayersInChannel(const FString & ChannelName) const
```

AST · строки 693–696

```
695 Возвращает GetVoiceChatUser().GetPlayersInChannel(ChannelName)
```

<a id="sym-561201"></a>

## FEOSVoiceChat::GetChannelType

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 698 · function

```
EVoiceChatChannelType FEOSVoiceChat::GetChannelType(const FString & ChannelName) const
```

AST · строки 698–701

```
700 Возвращает GetVoiceChatUser().GetChannelType(ChannelName)
```

<a id="sym-561202"></a>

## FEOSVoiceChat::OnVoiceChatPlayerAdded

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 703 · function

```
FOnVoiceChatPlayerAddedDelegate & FEOSVoiceChat::OnVoiceChatPlayerAdded()
```

Границы Ctags · строки 703–706

```
705 Возвращает GetVoiceChatUser().OnVoiceChatPlayerAdded()
```

<a id="sym-561203"></a>

## FEOSVoiceChat::OnVoiceChatPlayerRemoved

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 708 · function

```
FOnVoiceChatPlayerRemovedDelegate & FEOSVoiceChat::OnVoiceChatPlayerRemoved()
```

Границы Ctags · строки 708–711

```
710 Возвращает GetVoiceChatUser().OnVoiceChatPlayerRemoved()
```

<a id="sym-561204"></a>

## FEOSVoiceChat::IsPlayerTalking

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 713 · function

```
bool FEOSVoiceChat::IsPlayerTalking(const FString & PlayerName) const
```

AST · строки 713–716

```
715 Возвращает GetVoiceChatUser().IsPlayerTalking(PlayerName)
```

<a id="sym-561205"></a>

## FEOSVoiceChat::OnVoiceChatPlayerTalkingUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 718 · function

```
FOnVoiceChatPlayerTalkingUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerTalkingUpdated()
```

Границы Ctags · строки 718–721

```
720 Возвращает GetVoiceChatUser().OnVoiceChatPlayerTalkingUpdated()
```

<a id="sym-561206"></a>

## FEOSVoiceChat::SetPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 723 · function

```
void FEOSVoiceChat::SetPlayerMuted(const FString & PlayerName,bool bMuted)
```

AST · строки 723–726

```
725 Вызывает GetVoiceChatUser().SetPlayerMuted(PlayerName, bMuted)
```

<a id="sym-561207"></a>

## FEOSVoiceChat::IsPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 728 · function

```
bool FEOSVoiceChat::IsPlayerMuted(const FString & PlayerName) const
```

AST · строки 728–731

```
730 Возвращает GetVoiceChatUser().IsPlayerMuted(PlayerName)
```

<a id="sym-561208"></a>

## FEOSVoiceChat::SetChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 733 · function

```
void FEOSVoiceChat::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bMuted)
```

AST · строки 733–736

```
735 Вызывает GetVoiceChatUser().SetChannelPlayerMuted(ChannelName, PlayerName, bMuted)
```

<a id="sym-561209"></a>

## FEOSVoiceChat::IsChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 738 · function

```
bool FEOSVoiceChat::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

AST · строки 738–741

```
740 Возвращает GetVoiceChatUser().IsChannelPlayerMuted(ChannelName, PlayerName)
```

<a id="sym-561210"></a>

## FEOSVoiceChat::OnVoiceChatPlayerMuteUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 743 · function

```
FOnVoiceChatPlayerMuteUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerMuteUpdated()
```

Границы Ctags · строки 743–746

```
745 Возвращает GetVoiceChatUser().OnVoiceChatPlayerMuteUpdated()
```

<a id="sym-561211"></a>

## FEOSVoiceChat::SetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 748 · function

```
void FEOSVoiceChat::SetPlayerVolume(const FString & PlayerName,float Volume)
```

AST · строки 748–751

```
750 Вызывает GetVoiceChatUser().SetPlayerVolume(PlayerName, Volume)
```

<a id="sym-561212"></a>

## FEOSVoiceChat::GetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 753 · function

```
float FEOSVoiceChat::GetPlayerVolume(const FString & PlayerName) const
```

AST · строки 753–756

```
755 Возвращает GetVoiceChatUser().GetPlayerVolume(PlayerName)
```

<a id="sym-561213"></a>

## FEOSVoiceChat::OnVoiceChatPlayerVolumeUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 758 · function

```
FOnVoiceChatPlayerVolumeUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerVolumeUpdated()
```

Границы Ctags · строки 758–761

```
760 Возвращает GetVoiceChatUser().OnVoiceChatPlayerVolumeUpdated()
```

<a id="sym-561214"></a>

## FEOSVoiceChat::TransmitToAllChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 763 · function

```
void FEOSVoiceChat::TransmitToAllChannels()
```

AST · строки 763–766

```
765 Вызывает GetVoiceChatUser().TransmitToAllChannels()
```

<a id="sym-561215"></a>

## FEOSVoiceChat::TransmitToNoChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 768 · function

```
void FEOSVoiceChat::TransmitToNoChannels()
```

AST · строки 768–771

```
770 Вызывает GetVoiceChatUser().TransmitToNoChannels()
```

<a id="sym-561216"></a>

## FEOSVoiceChat::TransmitToSpecificChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 773 · function

```
void FEOSVoiceChat::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

AST · строки 773–776

```
775 Вызывает GetVoiceChatUser().TransmitToSpecificChannels(ChannelNames)
```

<a id="sym-561217"></a>

## FEOSVoiceChat::GetTransmitMode

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 778 · function

```
EVoiceChatTransmitMode FEOSVoiceChat::GetTransmitMode() const
```

AST · строки 778–781

```
780 Возвращает GetVoiceChatUser().GetTransmitMode()
```

<a id="sym-561218"></a>

## FEOSVoiceChat::GetTransmitChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 783 · function

```
TSet<FString> FEOSVoiceChat::GetTransmitChannels() const
```

AST · строки 783–786

```
785 Возвращает GetVoiceChatUser().GetTransmitChannels()
```

<a id="sym-561219"></a>

## FEOSVoiceChat::StartRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 788 · function

```
FDelegateHandle FEOSVoiceChat::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

AST · строки 788–791

```
790 Возвращает GetVoiceChatUser().StartRecording(Delegate)
```

<a id="sym-561220"></a>

## FEOSVoiceChat::StopRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 793 · function

```
void FEOSVoiceChat::StopRecording(FDelegateHandle Handle)
```

AST · строки 793–796

```
795 Вызывает GetVoiceChatUser().StopRecording(Handle)
```

<a id="sym-561221"></a>

## FEOSVoiceChat::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 798 · function

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

AST · строки 798–801

```
800 Возвращает GetVoiceChatUser().RegisterOnVoiceChatAfterCaptureAudioReadDelegate(Delegate)
```

<a id="sym-561222"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 803 · function

```
void FEOSVoiceChat::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

AST · строки 803–806

```
805 Вызывает GetVoiceChatUser().UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(Handle)
```

<a id="sym-561223"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 808 · function

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

AST · строки 808–811

```
810 Возвращает GetVoiceChatUser().RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(Delegate)
```

<a id="sym-561224"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 813 · function

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

AST · строки 813–816

```
815 Вызывает GetVoiceChatUser().UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(Handle)
```

<a id="sym-561225"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 818 · function

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

AST · строки 818–821

```
820 Возвращает GetVoiceChatUser().RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Delegate)
```

<a id="sym-561226"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 823 · function

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

AST · строки 823–826

```
825 Вызывает GetVoiceChatUser().UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Handle)
```

<a id="sym-561227"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 828 · function

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

AST · строки 828–831

```
830 Возвращает GetVoiceChatUser().RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(Delegate)
```

<a id="sym-561228"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 833 · function

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

AST · строки 833–836

```
835 Вызывает GetVoiceChatUser().UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(Handle)
```

<a id="sym-561229"></a>

## FEOSVoiceChat::InsecureGetLoginToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 838 · function

```
FString FEOSVoiceChat::InsecureGetLoginToken(const FString & PlayerName)
```

AST · строки 838–841

```
840 Возвращает GetVoiceChatUser().InsecureGetLoginToken(PlayerName)
```

<a id="sym-561230"></a>

## FEOSVoiceChat::InsecureGetJoinToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 843 · function

```
FString FEOSVoiceChat::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

AST · строки 843–846

```
845 Возвращает GetVoiceChatUser().InsecureGetJoinToken(ChannelName, ChannelType, Channel3dProperties)
```

<a id="sym-561231"></a>

## FEOSVoiceChat::BindInitCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 849 · function

```
void FEOSVoiceChat::BindInitCallbacks()
```

AST · строки 849–864

```
851 Объявляет — EOS_RTCAudio_AddNotifyAudioDevicesChangedOptions AudioDevicesChangedOptions = {};
852 Записывает в AudioDevicesChangedOptions.ApiVersion значение 1
853 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYAUDIODEVICESCHANGED_API_LATEST, 1)
854 Записывает в InitSession.OnAudioDevicesChangedNotificationId значение EOS_RTCAudio_AddNotifyAudioDevicesChanged(EOS_RTC_GetAudioInterface(GetRtcInterface()), &AudioDevicesChangedOptions, this, &FEOSVoiceChat::OnAudioDevicesChangedStatic)
855 Если (InitSession.OnAudioDevicesChangedNotificationId == EOS_INVALID_NOTIFICATIONID)
857   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "BindInitCallbacks EOS_RTC_AddNotifyAudioDevicesChanged failed")
860 Вызывает OnAudioDevicesChanged()
862 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().AddThreadSafeSP(this, &FEOSVoiceChat::OnConfigSectionsChanged)
863 Вызывает LoadConfig()
```

<a id="sym-561232"></a>

## FEOSVoiceChat::UnbindInitCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 866 · function

```
void FEOSVoiceChat::UnbindInitCallbacks()
```

AST · строки 866–875

```
868 Если (InitSession.OnAudioDevicesChangedNotificationId != EOS_INVALID_NOTIFICATIONID)
870   Вызывает EOS_RTCAudio_RemoveNotifyAudioDevicesChanged(EOS_RTC_GetAudioInterface(GetRtcInterface()), InitSession.OnAudioDevicesChangedNotificationId)
871   Записывает в InitSession.OnAudioDevicesChangedNotificationId значение EOS_INVALID_NOTIFICATIONID
874 Вызывает FCoreDelegates::TSOnConfigSectionsChanged().RemoveAll(this)
```

<a id="sym-561233"></a>

## FEOSVoiceChat::OnAudioDevicesChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 877 · function

```
void FEOSVoiceChat::OnAudioDevicesChangedStatic(const EOS_RTCAudio_AudioDevicesChangedCallbackInfo * CallbackInfo)
```

AST · строки 877–894

```
879 Если (CallbackInfo)
881   Если (FEOSVoiceChat* EosVoiceChatPtr = static_cast<FEOSVoiceChat*>(CallbackInfo->ClientData))
883     Вызывает EosVoiceChatPtr->OnAudioDevicesChanged()
885   Иначе
887     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnAudioDevicesChangedStatic Error EosVoiceChatPtr=nullptr")
890 Иначе
892   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnAudioDevicesChangedStatic Error CallbackInfo=nullptr")
```

<a id="sym-561234"></a>

## FEOSVoiceChat::OnAudioDevicesChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 896 · function

```
void FEOSVoiceChat::OnAudioDevicesChanged()
```

AST · строки 896–909

```
898 Вызывает InitSession.EosAudioDevicePool->RefreshAudioDevices(FEOSAudioDevicePool::FOnAudioDevicePoolRefreshAudioDevicesCompleteDelegate::CreateLambda([WeakThis = AsWeak()](const FVoiceChatResult& Result) -> void { CHECKPIN(); if (!Result.IsSuccess()) { UE_LOGF(LogEOSVoiceChat, Warning, "OnAudioDevicesChanged RefreshAudioDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(Result)); } StrongThis->OnVoiceChatAvailableAudioDevicesChangedDelegate.Broadcast(); }))
```

<a id="sym-561235"></a>

## FEOSVoiceChat::OnAudioDevicesChanged::__anon2bf192bf0702

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 899 · function

```
void FEOSVoiceChat::OnAudioDevicesChanged::__anon2bf192bf0702(const FVoiceChatResult& Result)
```

Лямбда AST · строки 899–908

```
898 Захват лямбды — [WeakThis = AsWeak()]
900 Вызывает CHECKPIN()
902 Если (!Result.IsSuccess())
904   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnAudioDevicesChanged RefreshAudioDevicesCompletionDelegate failed, Result=[%ls]", *LexToString(Result))
907 Вызывает StrongThis->OnVoiceChatAvailableAudioDevicesChangedDelegate.Broadcast()
```

<a id="sym-561236"></a>

## FEOSVoiceChat::OnConfigSectionsChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 911 · function

```
void FEOSVoiceChat::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

AST · строки 911–917

```
913 Если (IniFilename == CONFIG_FILE)
915   Вызывает LoadConfig()
```

<a id="sym-561237"></a>

## FEOSVoiceChat::LoadConfig

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 919 · function

```
void FEOSVoiceChat::LoadConfig()
```

AST · строки 919–963

```
922 Объявляет — auto ApplyRTCSetting = [this](const TCHAR* SettingName, const TCHAR* SettingValue) { const FTCHARToUTF8 Utf8Key(SettingName); const FTCHARToUTF8 Utf8Value(SettingValue); EOS_RTC_SetSettingOptions SetSettingOptions = { }; SetSettingOptions.ApiVersion = EOS_RTC_SETSETTING_API_LATEST; static_assert(EOS_RTC_SETSETTING_API_LATEST == 1, "EOS_RTC_SetSettingOptions updated, check new fields"); SetSettingOptions.SettingName = Utf8Key.Get(); SetSettingOptions.SettingValue = Utf8Value.Get(); const EOS_EResult Result = EOS_RTC_SetSetting(GetRtcInterface(), &SetSettingOptions); UE_CLOGF(Result != EOS_EResult::EOS_Success, LogEOSVoiceChat, Warning, "SetSetting Key=%ls Value=%ls Result=%ls", SettingName, SettingValue, *LexToString(Result)); };
938 Объявляет — auto SetFromConfig = [this, &ApplyRTCSetting](const TCHAR* InSettingName) { const FString ConfigKey(FString::Printf(TEXT("RTCSetting_%s"), InSettingName)); FString ConfigValue; if (GConfig->GetString(CONFIG_SECTION_NAME, *ConfigKey, ConfigValue, CONFIG_FILE)) { ApplyRTCSetting(InSettingName, *ConfigValue); } };
947 Вызывает SetFromConfig(TEXT("MaxTickInterval"))
950 Объявляет — TArray<FString> RTCSettings;
951 Вызывает GConfig->GetArray(CONFIG_SECTION_NAME, TEXT("RTCSettings"), RTCSettings, CONFIG_FILE)
952 Перебор — for (const FString& RTCSetting : RTCSettings)
954   Объявляет — TArray<FString> Split;
955   Вызывает RTCSetting.ParseIntoArray(Split, TEXT("="))
956   Вызывает UE_CLOGF(Split.Num() != 2, LogEOSVoiceChat, Warning, "LoadConfig Cannot parse [%ls]", *RTCSetting)
958   Если (Split.Num() == 2)
960     Вызывает ApplyRTCSetting(*Split[0], *Split[1])
```

<a id="sym-561238"></a>

## FEOSVoiceChat::LoadConfig::__anon2bf192bf0802

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 923 · function

```
FEOSVoiceChat::LoadConfig::__anon2bf192bf0802(const TCHAR* SettingName, const TCHAR* SettingValue)
```

Лямбда AST · строки 923–935

```
922 Захват лямбды — [this]
924 Объявляет — const FTCHARToUTF8 Utf8Key(SettingName);
925 Объявляет — const FTCHARToUTF8 Utf8Value(SettingValue);
927 Объявляет — EOS_RTC_SetSettingOptions SetSettingOptions = { };
928 Записывает в SetSettingOptions.ApiVersion значение EOS_RTC_SETSETTING_API_LATEST
929 Операция — static_assert(EOS_RTC_SETSETTING_API_LATEST == 1, "EOS_RTC_SetSettingOptions updated, check new fields");
930 Записывает в SetSettingOptions.SettingName значение Utf8Key.Get()
931 Записывает в SetSettingOptions.SettingValue значение Utf8Value.Get()
932 Объявляет — const EOS_EResult Result = EOS_RTC_SetSetting(GetRtcInterface(), &SetSettingOptions);
933 Вызывает UE_CLOGF(Result != EOS_EResult::EOS_Success, LogEOSVoiceChat, Warning, "SetSetting Key=%ls Value=%ls Result=%ls", SettingName, SettingValue, *LexToString(Result))
```

<a id="sym-561239"></a>

## FEOSVoiceChat::LoadConfig::__anon2bf192bf0902

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 939 · function

```
FEOSVoiceChat::LoadConfig::__anon2bf192bf0902(const TCHAR* InSettingName)
```

Лямбда AST · строки 939–946

```
938 Захват лямбды — [this, &ApplyRTCSetting]
940 Объявляет — const FString ConfigKey(FString::Printf(TEXT("RTCSetting_%s"), InSettingName));
941 Объявляет — FString ConfigValue;
942 Если (GConfig->GetString(CONFIG_SECTION_NAME, *ConfigKey, ConfigValue, CONFIG_FILE))
944   Вызывает ApplyRTCSetting(InSettingName, *ConfigValue)
```

<a id="sym-561240"></a>

## FEOSVoiceChat::ScheduleReleaseUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 965 · function

```
void FEOSVoiceChat::ScheduleReleaseUser(IVoiceChatUser * User)
```

AST · строки 965–981

```
967 Объявляет — FEOSVoiceChatUserRef UserRef = static_cast<FEOSVoiceChatUser*>(User)->AsShared();
968 Вызывает ReleasedVoiceChatUsers.Add(UserRef)
969 Вызывает VoiceChatUsers.Remove(UserRef)
971 Вызывает AsyncTask(ENamedThreads::GameThread, [this, WeakThis = AsWeak()]() { CHECKPIN(); while (ReleasedVoiceChatUsers.Num() > 0) { UE_LOGF(LogEOSVoiceChat, Log, "Releasing User=[%p]", &ReleasedVoiceChatUsers[0].Get()); ReleasedVoiceChatUsers.RemoveAtSwap(0); } })
```

<a id="sym-561241"></a>

## FEOSVoiceChat::ScheduleReleaseUser::__anon2bf192bf0a02

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 972 · function

```
FEOSVoiceChat::ScheduleReleaseUser::__anon2bf192bf0a02()
```

Лямбда AST · строки 972–980

```
971 Захват лямбды — [this, WeakThis = AsWeak()]
973 Вызывает CHECKPIN()
975 Цикл с условием — while (ReleasedVoiceChatUsers.Num() > 0)
977   Вызывает UE_LOGF(LogEOSVoiceChat, Log, "Releasing User=[%p]", &ReleasedVoiceChatUsers[0].Get())
978   Вызывает ReleasedVoiceChatUsers.RemoveAtSwap(0)
```

<a id="sym-561242"></a>

## FEOSVoiceChat::GetVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 983 · function

```
FEOSVoiceChatUser & FEOSVoiceChat::GetVoiceChatUser()
```

Границы Ctags · строки 983–992

```
985 Если (!SingleUserVoiceChatUser)
987   Записывает в SingleUserVoiceChatUser значение static_cast<FEOSVoiceChatUser*>(CreateUser())
988   Вызывает ensureMsgf(VoiceChatUsers.Num() == 1, TEXT("When using multiple users, all connections should be managed by an IVoiceChatUser"))
991 Возвращает *SingleUserVoiceChatUser
```

<a id="sym-561243"></a>

## FEOSVoiceChat::GetVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 994 · function

```
FEOSVoiceChatUser & FEOSVoiceChat::GetVoiceChatUser() const
```

Границы Ctags · строки 994–997

```
996 Возвращает const_cast<FEOSVoiceChat*>(this)->GetVoiceChatUser()
```

<a id="sym-561244"></a>

## FEOSVoiceChat::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 999 · function

```
bool FEOSVoiceChat::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 999–1173

```
1001 Ветка препроцессора — #if !NO_LOGGING
1002   Операция — #define EOS_EXEC_LOG(Fmt, ...) Ar.CategorizedLogf(LogEOSVoiceChat.GetCategoryName(), ELogVerbosity::Log, Fmt, ##__VA_ARGS__)
1003   Ветка препроцессора — #else
1004     Операция — #define EOS_EXEC_LOG(Fmt, ...) #endif
1007     Если (FParse::Command(&Cmd, CONFIG_SECTION_NAME))
1009       Объявляет — const TCHAR* SubCmd = Cmd;
1010       Если (FParse::Command(&Cmd, TEXT("LIST")))
1012         Вызывает EOS_EXEC_LOG(TEXT("InstanceId=%d Users=%d"), InstanceId, VoiceChatUsers.Num())
1013         Если (VoiceChatUsers.Num() > 0)
1015           Цикл — for (int UserIndex = 0; UserIndex < VoiceChatUsers.Num(); ++UserIndex)
1017             Объявляет — const FEOSVoiceChatUserRef& User = VoiceChatUsers[UserIndex];
1018             Вызывает EOS_EXEC_LOG(TEXT("  EOSUser Index:%i PlayerName:%s"), UserIndex, *User->GetLoggedInPlayerName())
1021         Возвращает true
1024       Объявляет — int64 InstanceIdParam = 0;
1025       Вызывает FParse::Value(Cmd, TEXT("InstanceId="), InstanceIdParam)
1026       Если (InstanceIdParam == InstanceId)
1028         Если (FParse::Command(&Cmd, TEXT("INFO")))
1030           Вызывает EOS_EXEC_LOG(TEXT("Initialized: %s"), *LexToString(IsInitialized()))
1032           Ветка препроцессора — #if !UE_BUILD_SHIPPING
1033             Вызывает EOS_EXEC_LOG(TEXT("Initialization Path: %s"), LexToString(static_cast<EEOSVoiceInitializationPath>(InitializationPath)))
1034             Если (OverridePlatformConfigName.IsSet())
1036               Вызывает EOS_EXEC_LOG(TEXT("OverridePlatformConfigName: %s"), *OverridePlatformConfigName.GetValue())
1040           Если (IsInitialized())
1042             Вызывает EOS_EXEC_LOG(TEXT("Connection Status: %s"), LexToString(ConnectionState))
1044             Цикл — for (int UserIndex = 0; UserIndex < VoiceChatUsers.Num(); ++UserIndex)
1046               Объявляет — const FEOSVoiceChatUserRef& User = VoiceChatUsers[UserIndex];
1047               Вызывает EOS_EXEC_LOG(TEXT("  User Index:%i PlayerName:%s"), UserIndex, *User->GetLoggedInPlayerName())
1048               Вызывает User->Exec(InWorld, SubCmd, Ar)
1051           Возвращает true
1053         Ветка препроцессора — #if !UE_BUILD_SHIPPING
1054           Объявляет — else if (FParse::Command(&Cmd, TEXT("INITIALIZE")))
1056           Вызывает Initialize(FOnVoiceChatInitializeCompleteDelegate::CreateLambda([this](const FVoiceChatResult& Result) { UE_LOGF(LogEOSVoiceChat, Display, "EOS INITIALIZE success:%ls, Initialization Path: %ls", *LexToString(Result), LexToString(static_cast<EEOSVoiceInitializationPath>(InitializationPath))); if (OverridePlatformConfigName.IsSet()) { UE_LOGF(LogEOSVoiceChat, Display, "OverridePlatformConfigName: %ls", *OverridePlatformConfigName.GetValue()); } }))
1064           Возвращает true
1066           Объявляет — else if (FParse::Command(&Cmd, TEXT("UNINITIALIZE")))
1068           Вызывает Uninitialize(FOnVoiceChatUninitializeCompleteDelegate::CreateLambda([](const FVoiceChatResult& Result) { UE_LOGF(LogEOSVoiceChat, Display, "EOS UNINITIALIZE success:%ls", *LexToString(Result)); }))
1072           Возвращает true
1074           Объявляет — else if (FParse::Command(&Cmd, TEXT("CONNECT")))
1076           Вызывает Connect(FOnVoiceChatConnectCompleteDelegate::CreateLambda([](const FVoiceChatResult& Result) { UE_LOGF(LogEOSVoiceChat, Display, "EOS CONNECT result:%ls", *LexToString(Result)); }))
1080           Возвращает true
1082           Объявляет — else if (FParse::Command(&Cmd, TEXT("DISCONNECT")))
1084           Вызывает Disconnect(FOnVoiceChatDisconnectCompleteDelegate::CreateLambda([](const FVoiceChatResult& Result) { UE_LOGF(LogEOSVoiceChat, Display, "EOS DISCONNECT result:%ls", *LexToString(Result)); }))
1088           Возвращает true
1090           Объявляет — else if (FParse::Command(&Cmd, TEXT("CREATEUSER")))
1092           Если (!SingleUserVoiceChatUser)
1094             Вызывает UsersCreatedByConsoleCommand.Add(CreateUser())
1095             Вызывает EOS_EXEC_LOG(TEXT("EOS CREATEUSER success"))
1096             Возвращает true
1098           Иначе
1100             Вызывает EOS_EXEC_LOG(TEXT("EOS CREATEUSER failed, single user set."))
1101             Возвращает true
1104           Объявляет — else if (FParse::Command(&Cmd, TEXT("CREATESINGLEUSER")))
1106           Если (SingleUserVoiceChatUser)
1108             Вызывает EOS_EXEC_LOG(TEXT("EOS CREATESINGLEUSER already exists"))
1109             Возвращает true
1111           Иначе
1111             Если (VoiceChatUsers.Num() == 0)
1113               Вызывает GetVoiceChatUser()
1114               Вызывает EOS_EXEC_LOG(TEXT("EOS CREATESINGLEUSER success"))
1115               Возвращает true
1117             Иначе
1119               Вызывает EOS_EXEC_LOG(TEXT("EOS CREATESINGLEUSER failed, VoiceChatUsers not empty."))
1120               Возвращает true
1123           Операция — else { int UserIndex = 0
1126           Если (FParse::Value(Cmd, TEXT("UserIndex="), UserIndex))
1128             Если (UserIndex < VoiceChatUsers.Num())
1130               Объявляет — const FEOSVoiceChatUserRef& UserRef = VoiceChatUsers[UserIndex];
1131               Если (FParse::Command(&Cmd, TEXT("RELEASEUSER")))
1133                 Объявляет — IVoiceChatUser* User = &UserRef.Get();
1134                 Если (UsersCreatedByConsoleCommand.RemoveSwap(User))
1136                   Вызывает EOS_EXEC_LOG(TEXT("EOS RELEASEUSER releasing UserIndex=%d..."), UserIndex)
1137                   Вызывает ReleaseUser(User)
1139                 Иначе
1141                   Вызывает EOS_EXEC_LOG(TEXT("EOS RELEASEUSER UserIndex=%d not created by CREATEUSER call."), UserIndex)
1143                 Возвращает true
1145               Иначе
1147                 Возвращает UserRef->Exec(InWorld, Cmd, Ar)
1150             Иначе
1152               Вызывает EOS_EXEC_LOG(TEXT("EOS RELEASEUSER UserIndex=%d not found, VoiceChatUsers.Num=%d"), UserIndex, VoiceChatUsers.Num())
1153               Возвращает true
1156           Иначе
1156             Если (SingleUserVoiceChatUser)
1158               Возвращает SingleUserVoiceChatUser->Exec(InWorld, SubCmd, Ar)
1160             Иначе
1162               Вызывает EOS_EXEC_LOG(TEXT("EOS User index not specified, and no single user created. Either CREATEUSER and specify UserIndex=n in subsequent commands, or CREATESINGLEUSER (no UserIndex=n necessary in subsequent commands)"))
1163               Возвращает true
1165           Фрагмент с неоднозначным синтаксисом — }
1170     Операция — #undef EOS_EXEC_LOG
1172     Возвращает false
```

<a id="sym-561245"></a>

## FEOSVoiceChat::Exec::__anon2bf192bf0b02

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1057 · function

```
FEOSVoiceChat::Exec::__anon2bf192bf0b02(const FVoiceChatResult& Result)
```

Лямбда AST · строки 1057–1063

```
1056 Захват лямбды — [this]
1058 Вызывает UE_LOGF(LogEOSVoiceChat, Display, "EOS INITIALIZE success:%ls, Initialization Path: %ls", *LexToString(Result), LexToString(static_cast<EEOSVoiceInitializationPath>(InitializationPath)))
1059 Если (OverridePlatformConfigName.IsSet())
1061   Вызывает UE_LOGF(LogEOSVoiceChat, Display, "OverridePlatformConfigName: %ls", *OverridePlatformConfigName.GetValue())
```

<a id="sym-561246"></a>

## FEOSVoiceChat::Exec::__anon2bf192bf0c02

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1069 · function

```
FEOSVoiceChat::Exec::__anon2bf192bf0c02(const FVoiceChatResult& Result)
```

Лямбда AST · строки 1069–1071

```
1068 Захват лямбды — []
1070 Вызывает UE_LOGF(LogEOSVoiceChat, Display, "EOS UNINITIALIZE success:%ls", *LexToString(Result))
```

<a id="sym-561247"></a>

## FEOSVoiceChat::Exec::__anon2bf192bf0d02

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1077 · function

```
FEOSVoiceChat::Exec::__anon2bf192bf0d02(const FVoiceChatResult& Result)
```

Лямбда AST · строки 1077–1079

```
1076 Захват лямбды — []
1078 Вызывает UE_LOGF(LogEOSVoiceChat, Display, "EOS CONNECT result:%ls", *LexToString(Result))
```

<a id="sym-561248"></a>

## FEOSVoiceChat::Exec::__anon2bf192bf0e02

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1085 · function

```
FEOSVoiceChat::Exec::__anon2bf192bf0e02(const FVoiceChatResult& Result)
```

Лямбда AST · строки 1085–1087

```
1084 Захват лямбды — []
1086 Вызывает UE_LOGF(LogEOSVoiceChat, Display, "EOS DISCONNECT result:%ls", *LexToString(Result))
```

<a id="sym-561249"></a>

## FEOSVoiceChat::FInitSession::FInitSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1175 · function

```
FEOSVoiceChat::FInitSession::FInitSession()
```

Границы Ctags · строки 1175–1178

```
1177 Пустое тело функции.
```

<a id="sym-561250"></a>

## FEOSVoiceChat::FInitSession::Reset

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1180 · function

```
void FEOSVoiceChat::FInitSession::Reset()
```

Границы Ctags · строки 1180–1192

```
1182 Записывает в State значение EInitializationState::Uninitialized
1184 Записывает в UninitializeCompleteDelegates значение TArray<FOnVoiceChatUninitializeCompleteDelegate>{}
1186 Записывает в EosRtcInterface значение nullptr
1187 Записывает в EosLobbyInterface значение nullptr
1189 Записывает в OnAudioDevicesChangedNotificationId значение EOS_INVALID_NOTIFICATIONID
1191 Записывает в EosAudioDevicePool значение MakeShared<FEOSAudioDevicePool>(EosRtcInterface)
```

<a id="sym-561251"></a>

## FEOSVoiceChat::EOSPlatformCreate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1194 · function

```
IEOSPlatformHandlePtr FEOSVoiceChat::EOSPlatformCreate(EOS_Platform_Options & PlatformOptions)
```

Возвращает результат SDKManager.CreatePlatform с аргументами PlatformOptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1194–1197

```
1196 Возвращает SDKManager.CreatePlatform(PlatformOptions)
```

<a id="sym-561252"></a>

## LexToString

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChat.cpp, строка 1199 · function

```
const TCHAR * LexToString(FEOSVoiceChat::EConnectionState State)
```

AST · строки 1199–1209

```
1201 Выбор ветви — switch (State)
1203   Ветка FEOSVoiceChat::EConnectionState::Disconnected
1203     Возвращает TEXT("Disconnected")
1204   Ветка FEOSVoiceChat::EConnectionState::Disconnecting
1204     Возвращает TEXT("Disconnecting")
1205   Ветка FEOSVoiceChat::EConnectionState::Connecting
1205     Возвращает TEXT("Connecting")
1206   Ветка FEOSVoiceChat::EConnectionState::Connected
1206     Возвращает TEXT("Connected")
1207   Ветка default
1207     Возвращает TEXT("Unknown")
```

<a id="sym-561253"></a>

## ResultFromEOSResult

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatErrors.cpp, строка 15 · function

```
FVoiceChatResult ResultFromEOSResult(const EOS_EResult EosResult)
```

AST · строки 15–121

```
17 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
18 Если (EosResult != EOS_EResult::EOS_Success)
20   Выбор ветви — switch (EosResult)
22     Ветка EOS_EResult::EOS_InvalidCredentials
23     Ветка EOS_EResult::EOS_InvalidAuth
24     Ветка EOS_EResult::EOS_Token_Not_Account
25       Записывает в Result значение VoiceChat::Errors::CredentialsInvalid()
26       Выходит из ближайшего цикла или switch — break;
27     Ветка EOS_EResult::EOS_InvalidUser
28     Ветка EOS_EResult::EOS_InvalidParameters
29     Ветка EOS_EResult::EOS_LimitExceeded
30       Записывает в Result значение VoiceChat::Errors::InvalidArgument()
31       Выходит из ближайшего цикла или switch — break;
32     Ветка EOS_EResult::EOS_AccessDenied
33     Ветка EOS_EResult::EOS_MissingPermissions
34     Ветка EOS_EResult::EOS_InvalidRequest
35       Записывает в Result значение VoiceChat::Errors::NotPermitted()
36       Выходит из ближайшего цикла или switch — break;
37     Ветка EOS_EResult::EOS_TooManyRequests
38       Записывает в Result значение VoiceChat::Errors::Throttled()
39       Выходит из ближайшего цикла или switch — break;
40     Ветка EOS_EResult::EOS_AlreadyPending
41       Записывает в Result значение VoiceChat::Errors::AlreadyInProgress()
42       Выходит из ближайшего цикла или switch — break;
43     Ветка EOS_EResult::EOS_NotConfigured
44       Записывает в Result значение VoiceChat::Errors::MissingConfig()
45       Выходит из ближайшего цикла или switch — break;
46     Ветка EOS_EResult::EOS_AlreadyConfigured
47       Записывает в Result значение VoiceChat::Errors::InvalidState()
48       Выходит из ближайшего цикла или switch — break;
51     Ветка EOS_EResult::EOS_OperationWillRetry
52     Ветка EOS_EResult::EOS_NoChange
53     Ветка EOS_EResult::EOS_VersionMismatch
54     Ветка EOS_EResult::EOS_Disabled
55     Ветка EOS_EResult::EOS_DuplicateNotAllowed
58     Ветка EOS_EResult::EOS_Auth_AccountLocked
59     Ветка EOS_EResult::EOS_Auth_AccountLockedForUpdate
60     Ветка EOS_EResult::EOS_Auth_InvalidRefreshToken
61     Ветка EOS_EResult::EOS_Auth_InvalidToken
62     Ветка EOS_EResult::EOS_Auth_AuthenticationFailure
63     Ветка EOS_EResult::EOS_Auth_InvalidPlatformToken
64     Ветка EOS_EResult::EOS_Auth_WrongAccount
65     Ветка EOS_EResult::EOS_Auth_WrongClient
66     Ветка EOS_EResult::EOS_Auth_FullAccountRequired
67     Ветка EOS_EResult::EOS_Auth_HeadlessAccountRequired
68     Ветка EOS_EResult::EOS_Auth_PasswordResetRequired
69     Ветка EOS_EResult::EOS_Auth_PasswordCannotBeReused
70     Ветка EOS_EResult::EOS_Auth_Expired
71     Ветка EOS_EResult::EOS_Auth_PinGrantCode
72     Ветка EOS_EResult::EOS_Auth_PinGrantExpired
73     Ветка EOS_EResult::EOS_Auth_PinGrantPending
74     Ветка EOS_EResult::EOS_Auth_ExternalAuthNotLinked
75     Ветка EOS_EResult::EOS_Auth_ExternalAuthRevoked
76     Ветка EOS_EResult::EOS_Auth_ExternalAuthInvalid
77     Ветка EOS_EResult::EOS_Auth_ExternalAuthRestricted
78     Ветка EOS_EResult::EOS_Auth_ExternalAuthCannotLogin
79     Ветка EOS_EResult::EOS_Auth_ExternalAuthExpired
80     Ветка EOS_EResult::EOS_Auth_ExternalAuthIsLastLoginType
81     Ветка EOS_EResult::EOS_Auth_ExchangeCodeNotFound
82     Ветка EOS_EResult::EOS_Auth_OriginatingExchangeCodeSessionExpired
83     Ветка EOS_EResult::EOS_Auth_AccountNotActive
84     Ветка EOS_EResult::EOS_Auth_MFARequired
85     Ветка EOS_EResult::EOS_Auth_ParentalControls
86     Ветка EOS_EResult::EOS_Auth_NoRealId
87     Ветка EOS_EResult::EOS_Friends_InviteAwaitingAcceptance
88     Ветка EOS_EResult::EOS_Friends_NoInvitation
89     Ветка EOS_EResult::EOS_Friends_AlreadyFriends
90     Ветка EOS_EResult::EOS_Friends_NotFriends
91     Ветка EOS_EResult::EOS_Presence_DataInvalid
92     Ветка EOS_EResult::EOS_Presence_DataLengthInvalid
93     Ветка EOS_EResult::EOS_Presence_DataKeyInvalid
94     Ветка EOS_EResult::EOS_Presence_DataKeyLengthInvalid
95     Ветка EOS_EResult::EOS_Presence_DataValueInvalid
96     Ветка EOS_EResult::EOS_Presence_DataValueLengthInvalid
97     Ветка EOS_EResult::EOS_Presence_RichTextInvalid
98     Ветка EOS_EResult::EOS_Presence_RichTextLengthInvalid
99     Ветка EOS_EResult::EOS_Presence_StatusInvalid
100     Ветка EOS_EResult::EOS_Ecom_EntitlementStale
103     Ветка EOS_EResult::EOS_NoConnection
104     Ветка EOS_EResult::EOS_Canceled
105     Ветка EOS_EResult::EOS_IncompatibleVersion
106     Ветка EOS_EResult::EOS_UnrecognizedResponse
107     Ветка EOS_EResult::EOS_NotImplemented
108     Ветка EOS_EResult::EOS_NotFound
109     Ветка EOS_EResult::EOS_UnexpectedError
110     Ветка default
112       Записывает в Result значение EOSVOICECHAT_ERROR(EVoiceChatResult::ImplementationError, *LexToString(EosResult))
113       Выходит из ближайшего цикла или switch — break;
116   Записывает в Result.ErrorNum значение static_cast<int>(EosResult)
117   Записывает в Result.ErrorDesc значение FString::Printf(TEXT("EOS_EResult=%s"), *LexToString(EosResult))
120 Возвращает Result
```

<a id="sym-561254"></a>

## ResultFromEOSResult

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatErrors.h, строка 14 · prototype

```
FVoiceChatResult ResultFromEOSResult(const EOS_EResult EosResult)
```

[Разбор связанной реализации](symbols-0562.md#sym-561253)

<a id="sym-561255"></a>

## FEOSVoiceChatFactory::CreateInstance

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatFactory.cpp, строка 13 · function

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstance()
```

AST · строки 13–21

```
15 Объявляет — IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get();
16 Вызывает check(EOSSDKManager)
18 Объявляет — FEOSVoiceChatPtr VoiceChat = MakeShared<FPlatformEOSVoiceChat, ESPMode::ThreadSafe>(*EOSSDKManager);
19 Вызывает Instances.Emplace(VoiceChat)
20 Возвращает VoiceChat
```

<a id="sym-561256"></a>

## FEOSVoiceChatFactory::CreateInstanceWithPlatform

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatFactory.cpp, строка 23 · function

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstanceWithPlatform(const IEOSPlatformHandlePtr & PlatformHandle)
```

AST · строки 23–33

```
25 Объявляет — IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get();
26 Вызывает check(EOSSDKManager)
28 Объявляет — FEOSVoiceChatPtr VoiceChat = MakeShared<FPlatformEOSVoiceChat, ESPMode::ThreadSafe>(*EOSSDKManager);
29 Вызывает VoiceChat->SetPlatformHandle(PlatformHandle)
30 Вызывает Instances.Emplace(VoiceChat)
32 Возвращает VoiceChat
```

<a id="sym-561257"></a>

## FEOSVoiceChatFactory::CreateInstanceWithPlatformConfig

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatFactory.cpp, строка 35 · function

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstanceWithPlatformConfig(const FString & PlatformConfigName)
```

AST · строки 35–45

```
37 Объявляет — IEOSSDKManager* EOSSDKManager = IEOSSDKManager::Get();
38 Вызывает check(EOSSDKManager)
40 Объявляет — FEOSVoiceChatPtr VoiceChat = MakeShared<FPlatformEOSVoiceChat, ESPMode::ThreadSafe>(*EOSSDKManager);
41 Вызывает VoiceChat->SetPlatformConfigName(PlatformConfigName)
42 Вызывает Instances.Emplace(VoiceChat)
44 Возвращает VoiceChat
```

<a id="sym-561258"></a>

## FEOSVoiceChatFactory::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatFactory.cpp, строка 48 · function

```
bool FEOSVoiceChatFactory::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 48–80

```
51 Объявляет — bool bListRequested = false;
53 Объявляет — const TCHAR* CmdCopy = Cmd;
54 Если (FParse::Command(&CmdCopy, TEXT("EOSVOICECHAT")))
56   Если (FParse::Command(&CmdCopy, TEXT("LIST")))
58     Записывает в bListRequested значение true
62 Цикл — for (TArray<IVoiceChatWeakPtr>::TIterator Iter = Instances.CreateIterator(); Iter; ++Iter)
64   Если (IVoiceChatPtr StrongPtr = Iter->Pin())
66     Объявляет — FEOSVoiceChat& EosVoiceChat = static_cast<FEOSVoiceChat&>(*StrongPtr);
67     Объявляет — const bool bExecResult = EosVoiceChat.Exec(InWorld, Cmd, Ar);
68     Если (!bListRequested && bExecResult)
70       Возвращает true
73   Иначе
75     Вызывает Iter.RemoveCurrent()
79 Возвращает bListRequested
```

<a id="sym-561259"></a>

## IMPLEMENT_MODULE

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FEOSVoiceChatModule,EOSVoiceChat)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-561260"></a>

## FEOSVoiceChatModule::StartupModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.cpp, строка 16 · function

```
void FEOSVoiceChatModule::StartupModule()
```

AST · строки 16–45

```
18 Ветка препроцессора — #if WITH_EOSVOICECHAT
19   Если (FParse::Param(FCommandLine::Get(), TEXT("NoEOS")))
21     Завершает вызов без значения
24   Объявляет — const FName EOSSharedModuleName = TEXT("EOSShared");
25   Объявляет — const FName EOSSDKManagerFeatureName = TEXT("EOSSDKManager");
27   Если (!FModuleManager::Get().IsModuleLoaded(EOSSharedModuleName))
29     Вызывает FModuleManager::Get().LoadModule(EOSSharedModuleName)
32   Объявляет — IEOSSDKManager* EOSSDKManager = nullptr;
33   Если (IModularFeatures::Get().IsModularFeatureAvailable(EOSSDKManagerFeatureName))
35     Записывает в EOSSDKManager значение &IModularFeatures::Get().GetModularFeature<IEOSSDKManager>(EOSSDKManagerFeatureName)
37   Вызывает check(EOSSDKManager)
39   Записывает в EOSFactory значение MakeShared<FEOSVoiceChatFactory, ESPMode::ThreadSafe>()
40   Вызывает IModularFeatures::Get().RegisterModularFeature(FEOSVoiceChatFactory::GetModularFeatureName(), EOSFactory.Get())
42   Записывает в EOSObj значение EOSFactory->CreateInstance()
43   Вызывает IModularFeatures::Get().RegisterModularFeature(IVoiceChat::GetModularFeatureName(), EOSObj.Get())
```

<a id="sym-561261"></a>

## FEOSVoiceChatModule::ShutdownModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.cpp, строка 47 · function

```
void FEOSVoiceChatModule::ShutdownModule()
```

AST · строки 47–63

```
49 Ветка препроцессора — #if WITH_EOSVOICECHAT
50   Если (EOSObj.IsValid())
52     Вызывает IModularFeatures::Get().UnregisterModularFeature(IVoiceChat::GetModularFeatureName(), EOSObj.Get())
53     Вызывает EOSObj->Uninitialize()
54     Вызывает EOSObj.Reset()
57   Если (EOSFactory.IsValid())
59     Вызывает IModularFeatures::Get().UnregisterModularFeature(FEOSVoiceChatFactory::GetModularFeatureName(), EOSFactory.Get())
60     Вызывает EOSFactory.Reset()
```

<a id="sym-561262"></a>

## FEOSVoiceChatModule::FEOSVoiceChatModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.h, строка 14 · prototype

```
FEOSVoiceChatModule::FEOSVoiceChatModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561263"></a>

## FEOSVoiceChatModule::~FEOSVoiceChatModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.h, строка 15 · prototype

```
FEOSVoiceChatModule::~FEOSVoiceChatModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561264"></a>

## FEOSVoiceChatModule::StartupModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.h, строка 19 · prototype

```
void FEOSVoiceChatModule::StartupModule()
```

[Разбор связанной реализации](symbols-0562.md#sym-561260)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-561265"></a>

## FEOSVoiceChatModule::ShutdownModule

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatModule.h, строка 20 · prototype

```
void FEOSVoiceChatModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0562.md#sym-561261)

<a id="sym-561266"></a>

## __anond02c741e0111::TriggerCompletionDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 34 · function

```
void __anond02c741e0111::TriggerCompletionDelegate(TDelegate & InOutDelegate,const TArgs &...Args)
```

AST · строки 34–39

```
36 Объявляет — TDelegate Delegate = InOutDelegate;
37 Вызывает InOutDelegate.Unbind()
38 Вызывает Delegate.ExecuteIfBound(Args...)
```

<a id="sym-561267"></a>

## __anond02c741e0111::TriggerCompletionDelegates

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 42 · function

```
void __anond02c741e0111::TriggerCompletionDelegates(TArray<TDelegate> & InOutDelegates,const TArgs &...Args)
```

AST · строки 42–49

```
44 Объявляет — TArray<TDelegate> Delegates = MoveTemp(InOutDelegates);
45 Перебор — for (TDelegate& Delegate : Delegates)
47   Вызывает Delegate.ExecuteIfBound(Args...)
```

<a id="sym-561268"></a>

## __anond02c741e0111::EOSNameContainsValidCharacters

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 51 · function

```
bool __anond02c741e0111::EOSNameContainsValidCharacters(const FString & Name)
```

AST · строки 51–66

```
53 Объявляет — static const FString AdditionalValidCharacters = TEXT("-_.");
54 Перебор — for (const TCHAR& Char : Name)
56   Объявляет — int32 Index;
57   Если (FChar::IsAlnum(Char) || AdditionalValidCharacters.FindChar(Char, Index))
59     Переходит к следующей итерации — continue;
62   Возвращает false
65 Возвращает true
```

<a id="sym-561269"></a>

## __anond02c741e0111::LexToString

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 68 · function

```
FString __anond02c741e0111::LexToString(EOS_ERTCAudioStatus Status)
```

AST · строки 68–81

```
70 Выбор ветви — switch (Status)
72   Ветка EOS_ERTCAudioStatus::EOS_RTCAS_Unsupported
72     Возвращает TEXT("EOS_RTCAS_Unsupported")
73   Ветка EOS_ERTCAudioStatus::EOS_RTCAS_Enabled
73     Возвращает TEXT("EOS_RTCAS_Enabled")
74   Ветка EOS_ERTCAudioStatus::EOS_RTCAS_Disabled
74     Возвращает TEXT("EOS_RTCAS_Disabled")
75   Ветка EOS_ERTCAudioStatus::EOS_RTCAS_AdminDisabled
75     Возвращает TEXT("EOS_RTCAS_AdminDisabled")
76   Ветка EOS_ERTCAudioStatus::EOS_RTCAS_NotListeningDisabled
76     Возвращает TEXT("EOS_RTCAS_NotListeningDisabled")
77   Ветка default
78     Вызывает checkNoEntry()
79     Возвращает TEXT("Unknown")
```

<a id="sym-561270"></a>

## FEOSVoiceChatUser::FEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 99 · function

```
FEOSVoiceChatUser::FEOSVoiceChatUser(FEOSVoiceChat & InEOSVoiceChat)
```

AST · строки 99–102

```
100 Инициализирует — : EOSVoiceChat(InEOSVoiceChat)
101 Пустое тело функции.
```

<a id="sym-561271"></a>

## FEOSVoiceChatUser::~FEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 104 · function

```
FEOSVoiceChatUser::~FEOSVoiceChatUser()
```

AST · строки 104–108

```
106 Записывает в bInDestructor значение true
107 Вызывает ClearLoginSession()
```

<a id="sym-561272"></a>

## FEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 111 · function

```
void FEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

AST · строки 111–144

```
113 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("SetSetting - %s - Parameter: %s"), *Name, *Value)
115 Если (Name.Equals(TEXT("HardwareAEC"), ESearchCase::IgnoreCase))
117   Вызывает SetHardwareAECEnabled(Value.ToBool())
119 Иначе
119   Если (Name.Equals(TEXT("NotListening")))
121     Объявляет — FString ChannelName;
122     Объявляет — FString Enabled;
123     Если (Value.Split(":", &ChannelName, &Enabled))
125       Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
126       Объявляет — bool bIsNotListening = FCString::ToBool(*Enabled);
127       Если (bIsNotListening != ChannelSession.bIsNotListening)
129         Записывает в ChannelSession.bIsNotListening значение bIsNotListening
130         Вызывает ApplySendingOptions(ChannelSession)
131         Вызывает ApplyReceivingOptions(ChannelSession)
132         Перебор — for (TPair<FString, FChannelParticipant>& ChannelParticipantPair : ChannelSession.Participants)
134           Объявляет — const FString& ChannelParticipantName = ChannelParticipantPair.Key;
135           Объявляет — FChannelParticipant& ChannelParticipant = ChannelParticipantPair.Value;
136           Если (!ChannelSession.IsLocalUser(ChannelParticipant))
138             Вызывает ApplyPlayerReceivingOptions(GetGlobalParticipant(ChannelParticipantName), ChannelSession, ChannelParticipant)
```

<a id="sym-561273"></a>

## FEOSVoiceChatUser::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 146 · function

```
FString FEOSVoiceChatUser::GetSetting(const FString & Name)
```

AST · строки 146–154

```
148 Если (Name.Equals(TEXT("HardwareAEC"), ESearchCase::IgnoreCase))
150   Возвращает LexToString(AudioInputOptions.bPlatformAEC)
153 Возвращает FString()
```

<a id="sym-561274"></a>

## FEOSVoiceChatUser::SetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 156 · function

```
void FEOSVoiceChatUser::SetAudioInputVolume(float InVolume)
```

AST · строки 156–168

```
158 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("SetAudioInputVolume %f"), InVolume)
160 Записывает в InVolume значение FMath::Clamp(InVolume, 0.0f, 2.0f)
162 Если (AudioInputOptions.Volume != InVolume)
164   Записывает в AudioInputOptions.Volume значение InVolume
166   Вызывает ApplyAudioInputOptions()
```

<a id="sym-561275"></a>

## FEOSVoiceChatUser::SetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 170 · function

```
void FEOSVoiceChatUser::SetAudioOutputVolume(float InVolume)
```

AST · строки 170–182

```
172 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("SetAudioOutputVolume %f"), InVolume)
174 Записывает в InVolume значение FMath::Clamp(InVolume, 0.0f, 2.0f)
176 Если (AudioOutputOptions.Volume != InVolume)
178   Записывает в AudioOutputOptions.Volume значение InVolume
180   Вызывает ApplyAudioOutputOptions()
```

<a id="sym-561276"></a>

## FEOSVoiceChatUser::GetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 184 · function

```
float FEOSVoiceChatUser::GetAudioInputVolume() const
```

AST · строки 184–187

```
186 Возвращает AudioInputOptions.Volume
```

<a id="sym-561277"></a>

## FEOSVoiceChatUser::GetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 189 · function

```
float FEOSVoiceChatUser::GetAudioOutputVolume() const
```

AST · строки 189–192

```
191 Возвращает AudioOutputOptions.Volume
```

<a id="sym-561278"></a>

## FEOSVoiceChatUser::SetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 194 · function

```
void FEOSVoiceChatUser::SetAudioInputDeviceMuted(bool bIsMuted)
```

AST · строки 194–204

```
196 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetAudioInputDeviceMuted %s"), *LexToString(bIsMuted))
198 Если (AudioInputOptions.bMuted != bIsMuted)
200   Записывает в AudioInputOptions.bMuted значение bIsMuted
202   Вызывает ApplySendingOptions()
```

<a id="sym-561279"></a>

## FEOSVoiceChatUser::SetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 206 · function

```
void FEOSVoiceChatUser::SetAudioOutputDeviceMuted(bool bIsMuted)
```

AST · строки 206–216

```
208 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetAudioOutputDeviceMuted %s"), *LexToString(bIsMuted))
210 Если (AudioOutputOptions.bMuted != bIsMuted)
212   Записывает в AudioOutputOptions.bMuted значение bIsMuted
214   Вызывает ApplyAudioOutputOptions()
```

<a id="sym-561280"></a>

## FEOSVoiceChatUser::GetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 218 · function

```
bool FEOSVoiceChatUser::GetAudioInputDeviceMuted() const
```

AST · строки 218–221

```
220 Возвращает AudioInputOptions.bMuted
```

<a id="sym-561281"></a>

## FEOSVoiceChatUser::GetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 223 · function

```
bool FEOSVoiceChatUser::GetAudioOutputDeviceMuted() const
```

AST · строки 223–226

```
225 Возвращает AudioOutputOptions.bMuted
```

<a id="sym-561282"></a>

## FEOSVoiceChatUser::GetAvailableInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 228 · function

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChatUser::GetAvailableInputDeviceInfos() const
```

Возвращает результат EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedInputDeviceInfos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedInputDeviceInfos()
```

<a id="sym-561283"></a>

## FEOSVoiceChatUser::GetAvailableOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 233 · function

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChatUser::GetAvailableOutputDeviceInfos() const
```

Возвращает результат EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedOutputDeviceInfos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedOutputDeviceInfos()
```

<a id="sym-561284"></a>

## FEOSVoiceChatUser::SetInputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 238 · function

```
void FEOSVoiceChatUser::SetInputDeviceId(const FString & InputDeviceId)
```

AST · строки 238–260

```
240 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetInputDeviceId [%s]"), *InputDeviceId)
242 Вызывает AudioInputOptions.SpecificDeviceInfo.Reset()
244 Если (!InputDeviceId.IsEmpty())
246   Перебор — for (const FVoiceChatDeviceInfo& AvailableInputDevice : GetAvailableInputDeviceInfos())
248     Если (InputDeviceId == AvailableInputDevice.Id)
250       Вызывает AudioInputOptions.SpecificDeviceInfo.Emplace(AvailableInputDevice)
251       Выходит из ближайшего цикла или switch — break;
256 Объявляет — const FVoiceChatDeviceInfo& EffectiveDevice = GetInputDeviceInfo();
257 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetInputDeviceId effective device Id=[%s] DisplayName=[%s]"), *EffectiveDevice.Id, *EffectiveDevice.DisplayName)
259 Вызывает ApplyAudioInputOptions()
```

<a id="sym-561285"></a>

## FEOSVoiceChatUser::SetOutputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 262 · function

```
void FEOSVoiceChatUser::SetOutputDeviceId(const FString & OutputDeviceId)
```

AST · строки 262–284

```
264 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetOutputDeviceId [%s]"), *OutputDeviceId)
266 Вызывает AudioOutputOptions.SpecificDeviceInfo.Reset()
268 Если (!OutputDeviceId.IsEmpty())
270   Перебор — for (const FVoiceChatDeviceInfo& AvailableOutputDevice : GetAvailableOutputDeviceInfos())
272     Если (OutputDeviceId == AvailableOutputDevice.Id)
274       Вызывает AudioOutputOptions.SpecificDeviceInfo.Emplace(AvailableOutputDevice)
275       Выходит из ближайшего цикла или switch — break;
280 Объявляет — const FVoiceChatDeviceInfo& EffectiveDevice = GetOutputDeviceInfo();
281 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetOutputDeviceId effective device Id=[%s] DisplayName=[%s]"), *EffectiveDevice.Id, *EffectiveDevice.DisplayName)
283 Вызывает ApplyAudioOutputOptions()
```

<a id="sym-561286"></a>

## FEOSVoiceChatUser::GetInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 286 · function

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetInputDeviceInfo() const
```

AST · строки 286–296

```
288 Если (AudioInputOptions.SpecificDeviceInfo.IsSet())
290   Возвращает AudioInputOptions.SpecificDeviceInfo.GetValue()
292 Иначе
294   Возвращает GetDefaultInputDeviceInfo()
```

<a id="sym-561287"></a>

## FEOSVoiceChatUser::GetOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 298 · function

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetOutputDeviceInfo() const
```

AST · строки 298–308

```
300 Если (AudioOutputOptions.SpecificDeviceInfo.IsSet())
302   Возвращает AudioOutputOptions.SpecificDeviceInfo.GetValue()
304 Иначе
306   Возвращает GetDefaultOutputDeviceInfo()
```

<a id="sym-561288"></a>

## FEOSVoiceChatUser::GetDefaultInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 310 · function

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetDefaultInputDeviceInfo() const
```

AST · строки 310–320

```
312 Объявляет — FVoiceChatDeviceInfo DefaultDeviceInfo;
314 Если (EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedInputDeviceInfos().IsValidIndex(EOSVoiceChat.InitSession.EosAudioDevicePool->GetDefaultInputDeviceInfoIdx()))
316   Записывает в DefaultDeviceInfo значение EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedInputDeviceInfos()[EOSVoiceChat.InitSession.EosAudioDevicePool->GetDefaultInputDeviceInfoIdx()]
319 Возвращает DefaultDeviceInfo
```

<a id="sym-561289"></a>

## FEOSVoiceChatUser::GetDefaultOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 322 · function

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetDefaultOutputDeviceInfo() const
```

AST · строки 322–332

```
324 Объявляет — FVoiceChatDeviceInfo DefaultDeviceInfo;
326 Если (EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedOutputDeviceInfos().IsValidIndex(EOSVoiceChat.InitSession.EosAudioDevicePool->GetDefaultOutputDeviceInfoIdx()))
328   Записывает в DefaultDeviceInfo значение EOSVoiceChat.InitSession.EosAudioDevicePool->GetCachedOutputDeviceInfos()[EOSVoiceChat.InitSession.EosAudioDevicePool->GetDefaultOutputDeviceInfoIdx()]
331 Возвращает DefaultDeviceInfo
```

<a id="sym-561290"></a>

## FEOSVoiceChatUser::Login

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 334 · function

```
void FEOSVoiceChatUser::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & LoginCompleteDelegate)
```

AST · строки 334–401

```
336 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
338 Если (!IsInitialized())
340   Записывает в Result значение VoiceChat::Errors::NotInitialized()
342 Иначе
342   Если (!IsConnected())
344     Записывает в Result значение VoiceChat::Errors::NotConnected()
346   Иначе
346     Если (IsLoggedIn())
348       Если (PlayerName == GetLoggedInPlayerName())
350         Вызывает LoginCompleteDelegate.ExecuteIfBound(PlayerName, FVoiceChatResult::CreateSuccess())
351         Завершает вызов без значения
353       Иначе
355         Записывает в Result значение VoiceChat::Errors::OtherUserLoggedIn()
358     Иначе
358       Если (LoginSession.State == ELoginState::LoggingIn)
360         Записывает в Result значение VoiceChat::Errors::AlreadyInProgress()
362       Иначе
362         Если (PlayerName.IsEmpty())
364           Записывает в Result значение VoiceChat::Errors::InvalidArgument(TEXT("PlayerName empty"))
366         Иначе
366           Если (!EOSNameContainsValidCharacters(PlayerName))
368             Записывает в Result значение VoiceChat::Errors::InvalidArgument(TEXT("PlayerName invalid characters"))
371 Если (!Result.IsSuccess())
373   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("Login PlayerName:%s %s"), *PlayerName, *LexToString(Result))
374   Вызывает LoginCompleteDelegate.ExecuteIfBound(PlayerName, Result)
375   Завершает вызов без значения
378 Объявляет — const EOS_ProductUserId LocalUserProductUserId = EOSProductUserIdFromString(*PlayerName);
379 Если (EOS_ProductUserId_IsValid(LocalUserProductUserId))
381   Записывает в LoginSession.PlatformId значение PlatformId
382   Записывает в LoginSession.PlayerName значение PlayerName
383   Записывает в LoginSession.LocalUserProductUserId значение LocalUserProductUserId
384   Записывает в LoginSession.State значение ELoginState::LoggedIn
386   Вызывает BindLoginCallbacks()
388   Вызывает LoginCompleteDelegate.ExecuteIfBound(LoginSession.PlayerName, FVoiceChatResult::CreateSuccess())
389   Вызывает OnVoiceChatLoggedInDelegate.Broadcast(LoginSession.PlayerName)
391   Вызывает ApplyAudioInputOptions()
392   Вызывает ApplyAudioOutputOptions()
394 Иначе
396   Записывает в Result значение VoiceChat::Errors::InvalidArgument(TEXT("PlayerName->ProductUserId conversion failed"))
397   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("Login PlayerName:%s %s"), *PlayerName, *LexToString(Result))
399   Вызывает LoginCompleteDelegate.ExecuteIfBound(PlayerName, Result)
```

<a id="sym-561291"></a>

## FEOSVoiceChatUser::Logout

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 403 · function

```
void FEOSVoiceChatUser::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

AST · строки 403–429

```
405 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
407 Если (!IsInitialized())
409   Записывает в Result значение VoiceChat::Errors::NotInitialized()
411 Иначе
411   Если (!IsConnected())
413     Записывает в Result значение VoiceChat::Errors::NotConnected()
415   Иначе
415     Если (LoginSession.State != ELoginState::LoggedIn && LoginSession.State != ELoginState::LoggingOut)
418       Записывает в Result значение VoiceChat::Errors::NotLoggedIn()
421 Если (!Result.IsSuccess())
423   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("Logout %s"), *LexToString(Result))
424   Вызывает Delegate.ExecuteIfBound(FString(), Result)
425   Завершает вызов без значения
428 Вызывает LogoutInternal(Delegate)
```

<a id="sym-561292"></a>

## FEOSVoiceChatUser::IsLoggingIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 431 · function

```
bool FEOSVoiceChatUser::IsLoggingIn() const
```

Результат определяет оператор == для левого операнда LoginSession.State и правого операнда ELoginState::LoggingIn.

AST · строки 431–434

```
433 Возвращает LoginSession.State == ELoginState::LoggingIn
```

<a id="sym-561293"></a>

## FEOSVoiceChatUser::IsLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 436 · function

```
bool FEOSVoiceChatUser::IsLoggedIn() const
```

Результат определяет оператор == для левого операнда LoginSession.State и правого операнда ELoginState::LoggedIn.

AST · строки 436–439

```
438 Возвращает LoginSession.State == ELoginState::LoggedIn
```

<a id="sym-561294"></a>

## FEOSVoiceChatUser::GetLoggedInPlayerName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 441 · function

```
FString FEOSVoiceChatUser::GetLoggedInPlayerName() const
```

AST · строки 441–444

```
443 Возвращает IsLoggedIn() ? LoginSession.PlayerName : FString()
```

<a id="sym-561295"></a>

## FEOSVoiceChatUser::BlockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 446 · function

```
void FEOSVoiceChatUser::BlockPlayers(const TArray<FString> & PlayerNames)
```

AST · строки 446–474

```
448 Если (IsLoggedIn())
450   Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("BlockPlayers PlayerNames=[%s]"), *FString::Join(PlayerNames, TEXT(", ")))
452   Перебор — for (const FString& PlayerName : PlayerNames)
454     Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
455     Записывает в GlobalParticipant.bBlocked значение true
457     Перебор — for (TPair<FString, FChannelSession>& ChannelSessionPair : LoginSession.ChannelSessions)
459       Объявляет — FChannelSession& ChannelSession = ChannelSessionPair.Value;
460       Если (ChannelSession.JoinState == EChannelJoinState::Joined)
462         Если (FChannelParticipant* ChannelParticipant = ChannelSession.Participants.Find(PlayerName))
464           Вызывает ApplyPlayerBlock(GlobalParticipant, ChannelSession, *ChannelParticipant)
470 Иначе
472   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BlockPlayers called while logged out"))
```

<a id="sym-561296"></a>

## FEOSVoiceChatUser::UnblockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 476 · function

```
void FEOSVoiceChatUser::UnblockPlayers(const TArray<FString> & PlayerNames)
```

AST · строки 476–504

```
478 Если (IsLoggedIn())
480   Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("UnblockPlayers PlayerNames=[%s]"), *FString::Join(PlayerNames, TEXT(", ")))
482   Перебор — for (const FString& PlayerName : PlayerNames)
484     Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
485     Записывает в GlobalParticipant.bBlocked значение false
487     Перебор — for (TPair<FString, FChannelSession>& ChannelSessionPair : LoginSession.ChannelSessions)
489       Объявляет — FChannelSession& ChannelSession = ChannelSessionPair.Value;
490       Если (ChannelSession.JoinState == EChannelJoinState::Joined)
492         Если (FChannelParticipant* ChannelParticipant = ChannelSession.Participants.Find(PlayerName))
494           Вызывает ApplyPlayerBlock(GlobalParticipant, ChannelSession, *ChannelParticipant)
500 Иначе
502   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("UnblockPlayers called while logged out"))
```

<a id="sym-561297"></a>

## FEOSVoiceChatUser::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 506 · function

```
void FEOSVoiceChatUser::JoinChannel(const FString & ChannelName,const FString & ChannelCredentialsStr,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

AST · строки 506–606

```
508 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
509 Объявляет — FEOSVoiceChatChannelCredentials ChannelCredentials;
511 Если (!IsInitialized())
513   Записывает в Result значение VoiceChat::Errors::NotInitialized()
515 Иначе
515   Если (!IsConnected())
517     Записывает в Result значение VoiceChat::Errors::NotConnected()
519   Иначе
519     Если (!IsLoggedIn())
521       Записывает в Result значение VoiceChat::Errors::NotLoggedIn()
523     Иначе
523       Если (ChannelName.IsEmpty())
525         Записывает в Result значение VoiceChat::Errors::InvalidArgument(TEXT("ChannelName empty"))
527       Иначе
527         Если (!EOSNameContainsValidCharacters(ChannelName))
529           Записывает в Result значение VoiceChat::Errors::InvalidArgument(TEXT("ChannelName invalid characters"))
531         Иначе
531           Если (!ChannelCredentials.FromJson(ChannelCredentialsStr))
533             Записывает в Result значение VoiceChat::Errors::CredentialsInvalid(TEXT("Failed to deserialize ChannelCredentials"))
536 Если (Result.IsSuccess())
538   Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
539   Если (ChannelSession.JoinState == EChannelJoinState::Joined)
541     Вызывает Delegate.ExecuteIfBound(ChannelName, FVoiceChatResult::CreateSuccess())
542     Завершает вызов без значения
544   Иначе
544     Если (ChannelSession.JoinState == EChannelJoinState::Joining)
546       Записывает в Result значение VoiceChat::Errors::ChannelJoinInProgress()
548     Иначе
548       Если (ChannelSession.JoinState == EChannelJoinState::Leaving)
550         Записывает в Result значение VoiceChat::Errors::ChannelLeaveInProgress()
552       Иначе
554         Если (!ChannelCredentials.OverrideUserId.IsEmpty())
556           Записывает в ChannelSession.PlayerName значение ChannelCredentials.OverrideUserId
558         Иначе
560           Записывает в ChannelSession.PlayerName значение LoginSession.PlayerName
562         Записывает в ChannelSession.ChannelName значение ChannelName
563         Записывает в ChannelSession.ChannelType значение ChannelType
564         Записывает в ChannelSession.JoinState значение EChannelJoinState::Joining
565         Записывает в ChannelSession.JoinDelegate значение Delegate
567         Записывает в bFakeAudioInput значение CVarFakeAudioInputEnabled.GetValueOnAnyThread()
568         Вызывает ApplyAudioInputOptions()
570         Вызывает BindChannelCallbacks(ChannelSession)
571         Вызывает ApplySendingOptions(ChannelSession)
572         Вызывает ApplyReceivingOptions(ChannelSession)
574         Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelName);
575         Объявляет — const FTCHARToUTF8 Utf8ClientBaseUrl(*ChannelCredentials.ClientBaseUrl);
576         Объявляет — const FTCHARToUTF8 Utf8ParticipantToken(*ChannelCredentials.ParticipantToken);
577         Объявляет — const EOS_ProductUserId ParticipantId = EOSProductUserIdFromString(*ChannelSession.PlayerName);
581         Объявляет — EOS_RTC_JoinRoomOptions JoinOptions = {};
582         Записывает в JoinOptions.ApiVersion значение 1
583         Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_JOINROOM_API_LATEST, 1)
584         Записывает в JoinOptions.LocalUserId значение LoginSession.LocalUserProductUserId
585         Записывает в JoinOptions.RoomName значение Utf8RoomName.Get()
586         Записывает в JoinOptions.ClientBaseUrl значение Utf8ClientBaseUrl.Get()
587         Записывает в JoinOptions.ParticipantId значение ParticipantId
588         Записывает в JoinOptions.ParticipantToken значение Utf8ParticipantToken.Get()
589         Ветка препроцессора — #if !UE_BUILD_SHIPPING
590           Объявляет — const bool bEnableEcho = ChannelSession.ChannelType == EVoiceChatChannelType::Echo || CVarChannelEchoEnabled.GetValueOnAnyThread();
591           Обновляет JoinOptions.Flags операцией |= с bEnableEcho ? EOS_RTC_JOINROOMFLAGS_ENABLE_ECHO : 0x0
593         Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
594         Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_JoinRoom)
595         Вызывает EOS_RTC_JoinRoom(GetRtcInterface(), &JoinOptions, this, &FEOSVoiceChatUser::OnJoinRoomStatic)
600 Если (!Result.IsSuccess())
602   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("JoinChannel ChannelName:%s %s"), *ChannelName, *LexToString(Result))
603   Вызывает Delegate.ExecuteIfBound(ChannelName, Result)
604   Завершает вызов без значения
```

<a id="sym-561298"></a>

## FEOSVoiceChatUser::LeaveChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 608 · function

```
void FEOSVoiceChatUser::LeaveChannel(const FString & ChannelName,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

AST · строки 608–650

```
610 Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
612 Если (!IsInitialized())
614   Записывает в Result значение VoiceChat::Errors::NotInitialized()
616 Иначе
616   Если (!IsConnected())
618     Записывает в Result значение VoiceChat::Errors::NotConnected()
620   Иначе
620     Если (!IsLoggedIn())
622       Записывает в Result значение VoiceChat::Errors::NotLoggedIn()
624     Иначе
624       Если (ChannelName.IsEmpty())
626         Записывает в Result значение VoiceChat::Errors::InvalidArgument()
628       Иначе
630         Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
631         Если (ChannelSession.JoinState != EChannelJoinState::Joined)
633           Записывает в Result значение VoiceChat::Errors::NotInChannel()
635         Иначе
635           Если (ChannelSession.IsLobbySession())
637             Вызывает EOSVOICECHATUSER_LOG(Error, TEXT("LeaveChannel ChannelName: lobby rooms can only be removed with RemoveLobbyRoom."))
638             Записывает в Result значение VoiceChat::Errors::NotPermitted()
642 Если (!Result.IsSuccess())
644   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("LeaveChannel ChannelName:%s %s"), *ChannelName, *LexToString(Result))
645   Вызывает Delegate.ExecuteIfBound(ChannelName, Result)
646   Завершает вызов без значения
649 Вызывает LeaveChannelInternal(ChannelName, Delegate)
```

<a id="sym-561299"></a>

## FEOSVoiceChatUser::Set3DPosition

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 652 · function

```
void FEOSVoiceChatUser::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

AST · строки 652–655

```
653 Пустое тело функции.
```

<a id="sym-561300"></a>

## FEOSVoiceChatUser::GetChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 657 · function

```
TArray<FString> FEOSVoiceChatUser::GetChannels() const
```

AST · строки 657–670

```
659 Объявляет — TArray<FString> ChannelNames;
660 Перебор — for (const TPair<FString, FChannelSession>& ChannelSessionPair : LoginSession.ChannelSessions)
662   Объявляет — const FString& ChannelName = ChannelSessionPair.Key;
663   Объявляет — const FChannelSession& ChannelSession = ChannelSessionPair.Value;
664   Если (ChannelSession.JoinState == EChannelJoinState::Joined)
666     Вызывает ChannelNames.Add(ChannelName)
669 Возвращает ChannelNames
```

<a id="sym-561301"></a>

## FEOSVoiceChatUser::GetPlayersInChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 672 · function

```
TArray<FString> FEOSVoiceChatUser::GetPlayersInChannel(const FString & ChannelName) const
```

AST · строки 672–677

```
674 Объявляет — TArray<FString> PlayerNames;
675 Вызывает GetChannelSession(ChannelName).Participants.GenerateKeyArray(PlayerNames)
676 Возвращает PlayerNames
```

<a id="sym-561302"></a>

## FEOSVoiceChatUser::GetChannelType

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 679 · function

```
EVoiceChatChannelType FEOSVoiceChatUser::GetChannelType(const FString & ChannelName) const
```

AST · строки 679–682

```
681 Возвращает GetChannelSession(ChannelName).ChannelType
```

<a id="sym-561303"></a>

## FEOSVoiceChatUser::IsPlayerTalking

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 684 · function

```
bool FEOSVoiceChatUser::IsPlayerTalking(const FString & PlayerName) const
```

AST · строки 684–687

```
686 Возвращает GetGlobalParticipant(PlayerName).bTalking
```

<a id="sym-561304"></a>

## FEOSVoiceChatUser::SetPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 689 · function

```
void FEOSVoiceChatUser::SetPlayerMuted(const FString & PlayerName,bool bAudioMuted)
```

AST · строки 689–709

```
691 Если (!IsLoggedIn())
693   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("SetPlayerMuted called while logged out"))
694   Завершает вызов без значения
697 Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
698 Объявляет — const bool bAudioMutedChanged = GlobalParticipant.bAudioMuted != bAudioMuted;
700 Вызывает EOSVOICECHATUSER_CLOG(bAudioMutedChanged, Log, TEXT("SetPlayerMuted PlayerName=[%s] bAudioMuted=[%s]"), *PlayerName, *LexToString(bAudioMuted))
701 Вызывает EOSVOICECHATUSER_CLOG(!bAudioMutedChanged, Verbose, TEXT("SetPlayerMuted PlayerName=[%s] bAudioMuted=[%s] (No change)"), *PlayerName, *LexToString(bAudioMuted))
703 Если (bAudioMutedChanged)
705   Записывает в GlobalParticipant.bAudioMuted значение bAudioMuted
707   Вызывает ApplyPlayerReceivingOptions(PlayerName)
```

<a id="sym-561305"></a>

## FEOSVoiceChatUser::IsPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 711 · function

```
bool FEOSVoiceChatUser::IsPlayerMuted(const FString & PlayerName) const
```

AST · строки 711–720

```
713 Если (!IsLoggedIn())
715   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("IsPlayerMuted called while logged out"))
716   Возвращает false
719 Возвращает GetGlobalParticipant(PlayerName).bAudioMuted
```

<a id="sym-561306"></a>

## FEOSVoiceChatUser::SetChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 722 · function

```
void FEOSVoiceChatUser::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bAudioMuted)
```

AST · строки 722–742

```
724 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
726   Если (FChannelParticipant* ChannelParticipant = ChannelSession->Participants.Find(PlayerName))
728     Объявляет — const bool bMutedInChannelChanged = ChannelParticipant->bMutedInChannel != bAudioMuted;
730     Вызывает EOSVOICECHATUSER_CLOG(bMutedInChannelChanged, Log, TEXT("SetChannelPlayerMuted PlayerName=[%s] bMutedInChannel=[%s]"), *PlayerName, *LexToString(bAudioMuted))
731     Вызывает EOSVOICECHATUSER_CLOG(!bMutedInChannelChanged, Verbose, TEXT("SetChannelPlayerMuted PlayerName=[%s] bMutedInChannel=[%s] (No change)"), *PlayerName, *LexToString(bAudioMuted))
733     Если (bMutedInChannelChanged)
735       Записывает в ChannelParticipant->bMutedInChannel значение bAudioMuted
737       Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
738       Вызывает ApplyPlayerReceivingOptions(GlobalParticipant, *ChannelSession, *ChannelParticipant)
```

<a id="sym-561307"></a>

## FEOSVoiceChatUser::IsChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 744 · function

```
bool FEOSVoiceChatUser::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

AST · строки 744–755

```
746 Если (const FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
748   Если (const FChannelParticipant* ChannelParticipant = ChannelSession->Participants.Find(PlayerName))
750     Возвращает ChannelParticipant->bMutedInChannel
754 Возвращает false
```

<a id="sym-561308"></a>

## FEOSVoiceChatUser::SetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 757 · function

```
void FEOSVoiceChatUser::SetPlayerVolume(const FString & PlayerName,float Volume)
```

AST · строки 757–765

```
759 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("SetPlayerVolume PlayerName=[%s] Volume=[%s]"), *PlayerName, *LexToString(Volume))
761 Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
762 Записывает в GlobalParticipant.Volume значение FMath::Clamp(Volume, 0.0f, 2.0f)
764 Вызывает ApplyPlayerReceivingOptions(PlayerName)
```

<a id="sym-561309"></a>

## FEOSVoiceChatUser::GetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 767 · function

```
float FEOSVoiceChatUser::GetPlayerVolume(const FString & PlayerName) const
```

AST · строки 767–770

```
769 Возвращает GetGlobalParticipant(PlayerName).Volume
```

<a id="sym-561310"></a>

## FEOSVoiceChatUser::TransmitToAllChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 772 · function

```
void FEOSVoiceChatUser::TransmitToAllChannels()
```

AST · строки 772–779

```
774 Если (TransmitState.Mode != EVoiceChatTransmitMode::All)
776   Записывает в TransmitState.Mode значение EVoiceChatTransmitMode::All
777   Вызывает ApplySendingOptions()
```

<a id="sym-561311"></a>

## FEOSVoiceChatUser::TransmitToNoChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 781 · function

```
void FEOSVoiceChatUser::TransmitToNoChannels()
```

AST · строки 781–788

```
783 Если (TransmitState.Mode != EVoiceChatTransmitMode::None)
785   Записывает в TransmitState.Mode значение EVoiceChatTransmitMode::None
786   Вызывает ApplySendingOptions()
```

<a id="sym-561312"></a>

## FEOSVoiceChatUser::TransmitToSpecificChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 790 · function

```
void FEOSVoiceChatUser::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

AST · строки 790–800

```
792 Если (TransmitState.Mode != EVoiceChatTransmitMode::SpecificChannels || !TransmitState.SpecificChannels.Difference(ChannelNames).IsEmpty() || !ChannelNames.Difference(TransmitState.SpecificChannels).IsEmpty())
796   Записывает в TransmitState.Mode значение EVoiceChatTransmitMode::SpecificChannels
797   Записывает в TransmitState.SpecificChannels значение ChannelNames
798   Вызывает ApplySendingOptions()
```

<a id="sym-561313"></a>

## FEOSVoiceChatUser::GetTransmitMode

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 802 · function

```
EVoiceChatTransmitMode FEOSVoiceChatUser::GetTransmitMode() const
```

AST · строки 802–805

```
804 Возвращает TransmitState.Mode
```

<a id="sym-561314"></a>

## FEOSVoiceChatUser::GetTransmitChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 807 · function

```
TSet<FString> FEOSVoiceChatUser::GetTransmitChannels() const
```

AST · строки 807–814

```
809 Если (TransmitState.Mode == EVoiceChatTransmitMode::SpecificChannels)
811   Возвращает TransmitState.SpecificChannels
813 Возвращает TSet<FString>()
```

<a id="sym-561315"></a>

## FEOSVoiceChatUser::StartRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 816 · function

```
FDelegateHandle FEOSVoiceChatUser::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

AST · строки 816–825

```
818 Ветка препроцессора — #if EOS_VOICE_TODO
820   Объявляет — FScopeLock Lock(&AudioRecordLock);
821   Возвращает OnVoiceChatRecordSamplesAvailableDelegate.Add(Delegate)
822   Ветка препроцессора — #else
823     Возвращает FDelegateHandle()
```

<a id="sym-561316"></a>

## FEOSVoiceChatUser::StopRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 827 · function

```
void FEOSVoiceChatUser::StopRecording(FDelegateHandle Handle)
```

AST · строки 827–834

```
829 Ветка препроцессора — #if EOS_VOICE_TODO
831   Объявляет — FScopeLock Lock(&AudioRecordLock);
832   Вызывает OnVoiceChatRecordSamplesAvailableDelegate.Remove(Handle)
```

<a id="sym-561317"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 836 · function

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

AST · строки 836–841

```
838 Объявляет — FScopeLock Lock(&BeforeCaptureAudioSentLock);
840 Возвращает OnVoiceChatAfterCaptureAudioReadDelegate.Add(Delegate)
```

<a id="sym-561318"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 843 · function

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

AST · строки 843–848

```
845 Объявляет — FScopeLock Lock(&BeforeCaptureAudioSentLock);
847 Вызывает OnVoiceChatAfterCaptureAudioReadDelegate.Remove(Handle)
```

<a id="sym-561319"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 850 · function

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

AST · строки 850–855

```
852 Объявляет — FScopeLock Lock(&BeforeCaptureAudioSentLock);
854 Возвращает OnVoiceChatBeforeCaptureAudioSentDelegate.Add(Delegate)
```

<a id="sym-561320"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 857 · function

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

AST · строки 857–862

```
859 Объявляет — FScopeLock Lock(&BeforeCaptureAudioSentLock);
861 Вызывает OnVoiceChatBeforeCaptureAudioSentDelegate.Remove(Handle)
```

<a id="sym-561321"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 864 · function

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

AST · строки 864–868

```
866 Объявляет — FScopeLock Lock(&BeforeRecvMixedAudioRenderedLock);
867 Возвращает OnVoiceChatBeforeRecvMixedAudioRenderedDelegate.Add(Delegate)
```

<a id="sym-561322"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 870 · function

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

AST · строки 870–874

```
872 Объявляет — FScopeLock Lock(&BeforeRecvMixedAudioRenderedLock);
873 Вызывает OnVoiceChatBeforeRecvMixedAudioRenderedDelegate.Remove(Handle)
```

<a id="sym-561323"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 876 · function

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

AST · строки 876–880

```
878 Объявляет — FScopeLock Lock(&BeforeRecvUnmixedAudioRenderedLock);
879 Возвращает OnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate.Add(Delegate)
```

<a id="sym-561324"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 882 · function

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

AST · строки 882–886

```
884 Объявляет — FScopeLock Lock(&BeforeRecvUnmixedAudioRenderedLock);
885 Вызывает OnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate.Remove(Handle)
```

<a id="sym-561325"></a>

## FEOSVoiceChatUser::InsecureGetLoginToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 888 · function

```
FString FEOSVoiceChatUser::InsecureGetLoginToken(const FString & PlayerName)
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 888–891

```
890 Возвращает FString()
```

<a id="sym-561326"></a>

## FEOSVoiceChatUser::InsecureGetJoinToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 893 · function

```
FString FEOSVoiceChatUser::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

AST · строки 893–903

```
895 Объявляет — FEOSVoiceChatChannelCredentials ChannelCredentials;
896 Вызывает GConfig->GetString(TEXT("EOSVoiceChat"), TEXT("InsecureClientBaseUrl"), ChannelCredentials.ClientBaseUrl, GEngineIni)
898 Записывает в ChannelCredentials.ParticipantToken значение TEXT("0:EOSVoiceChatTest:`RoomName:`UserName:sss")
899 Вызывает ChannelCredentials.ParticipantToken.ReplaceInline(TEXT("`UserName"), *GetLoggedInPlayerName())
900 Вызывает ChannelCredentials.ParticipantToken.ReplaceInline(TEXT("`RoomName"), *ChannelName)
902 Возвращает ChannelCredentials.ToJson(false)
```

<a id="sym-561327"></a>

## FEOSVoiceChatUser::AddLobbyRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 906 · function

```
bool FEOSVoiceChatUser::AddLobbyRoom(const FString & LobbyId)
```

AST · строки 906–988

```
908 Если (!GetLobbyInterface())
910   Вызывает EOSVOICECHATUSER_LOG(Error, TEXT("AddLobbyRoom Lobby interface invalid."))
911   Возвращает false
914 Объявляет — const FTCHARToUTF8 Utf8LobbyId(*LobbyId);
916 Объявляет — EOS_Lobby_GetRTCRoomNameOptions GetRoomNameOptions = {};
917 Записывает в GetRoomNameOptions.ApiVersion значение 1
918 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_GETRTCROOMNAME_API_LATEST, 1)
919 Записывает в GetRoomNameOptions.LobbyId значение Utf8LobbyId.Get()
920 Записывает в GetRoomNameOptions.LocalUserId значение LoginSession.LocalUserProductUserId
921 Объявляет — char Utf8RoomName[256];
922 Объявляет — uint32_t Utf8RoomNameLength = UE_ARRAY_COUNT(Utf8RoomName);
923 Объявляет — EOS_EResult EosResult = EOS_Lobby_GetRTCRoomName(GetLobbyInterface(), &GetRoomNameOptions, Utf8RoomName, &Utf8RoomNameLength);
924 Если (EosResult == EOS_EResult::EOS_Success)
926   Объявляет — const FString ChannelName = UTF8_TO_TCHAR(Utf8RoomName);
927   Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
928   Записывает в ChannelSession.LobbyId значение LobbyId
929   Записывает в ChannelSession.JoinState значение EChannelJoinState::Joined
930   Записывает в ChannelSession.PlayerName значение LoginSession.PlayerName
932   Вызывает LoginSession.LobbyIdToChannelName.Emplace(ChannelSession.LobbyId, ChannelSession.ChannelName)
934   Записывает в bFakeAudioInput значение CVarFakeAudioInputEnabled.GetValueOnAnyThread()
935   Вызывает ApplyAudioInputOptions()
937   Вызывает BindChannelCallbacks(ChannelSession)
938   Вызывает ApplySendingOptions(ChannelSession)
942   Объявляет — EOS_RTCAudio_UpdateReceivingOptions UpdateReceivingOptions = {};
943   Записывает в UpdateReceivingOptions.ApiVersion значение 1
944   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UPDATERECEIVING_API_LATEST, 1)
945   Записывает в UpdateReceivingOptions.LocalUserId значение LoginSession.LocalUserProductUserId
946   Записывает в UpdateReceivingOptions.RoomName значение Utf8RoomName
947   Записывает в UpdateReceivingOptions.ParticipantId значение nullptr
948   Записывает в UpdateReceivingOptions.bAudioEnabled значение ChannelSession.bIsNotListening ? EOS_FALSE : EOS_TRUE
950   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
951   Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_UpdateReceiving)
952   Вызывает EOS_RTCAudio_UpdateReceiving(EOS_RTC_GetAudioInterface(GetRtcInterface()), &UpdateReceivingOptions, this, &FEOSVoiceChatUser::OnUpdateReceivingAudioStatic)
956   Объявляет — EOS_Lobby_IsRTCRoomConnectedOptions IsRoomConnectedOptions = {};
957   Записывает в IsRoomConnectedOptions.ApiVersion значение 1
958   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_ISRTCROOMCONNECTED_API_LATEST, 1)
959   Записывает в IsRoomConnectedOptions.LobbyId значение Utf8LobbyId.Get()
960   Записывает в IsRoomConnectedOptions.LocalUserId значение LoginSession.LocalUserProductUserId
961   Объявляет — EOS_Bool bLobbyChannelConnected = false;
962   Записывает в EosResult значение EOS_Lobby_IsRTCRoomConnected(GetLobbyInterface(), &IsRoomConnectedOptions, &bLobbyChannelConnected)
963   Если (EosResult == EOS_EResult::EOS_Success)
965     Записывает в ChannelSession.bLobbyChannelConnected значение bLobbyChannelConnected == EOS_TRUE
967   Иначе
969     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("EOS_Lobby_IsLobbyRTCRoomConnected failed error=%s"), *LexToString(EosResult))
972   Вызывает OnVoiceChatChannelJoinedDelegate.Broadcast(ChannelSession.ChannelName)
974   Объявляет — FChannelParticipant& ChannelParticipant = ChannelSession.Participants.Add(ChannelSession.PlayerName);
975   Записывает в ChannelParticipant.PlayerName значение ChannelSession.PlayerName
976   Вызывает OnVoiceChatPlayerAddedDelegate.Broadcast(ChannelSession.ChannelName, ChannelSession.PlayerName)
980   Возвращает true
982 Иначе
984   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("EOS_Lobby_GetLobbyRTCRoomName failed error=%s"), *LexToString(EosResult))
987 Возвращает false
```

<a id="sym-561328"></a>

## FEOSVoiceChatUser::RemoveLobbyRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 990 · function

```
bool FEOSVoiceChatUser::RemoveLobbyRoom(const FString & LobbyId)
```

AST · строки 990–1018

```
992 Если (!GetLobbyInterface())
994   Вызывает EOSVOICECHATUSER_LOG(Error, TEXT("RemoveLobbyRoom Lobby interface invalid."))
995   Возвращает false
998 Если (const FString* ChannelName = LoginSession.LobbyIdToChannelName.Find(LobbyId))
1000   Объявляет — FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(*ChannelName);
1001   Если (ensure(ChannelSession))
1003     Записывает в ChannelSession->JoinState значение EChannelJoinState::NotJoined
1005     Вызывает OnVoiceChatChannelExitedDelegate.Broadcast(ChannelSession->ChannelName, FVoiceChatResult::CreateSuccess())
1007     Вызывает LoginSession.LobbyIdToChannelName.Remove(ChannelSession->LobbyId)
1008     Вызывает RemoveChannelSession(ChannelSession->ChannelName)
1009     Возвращает true
1012 Иначе
1014   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("RemoveLobbyRoom LobbyId=[%s] not found"), *LobbyId)
1017 Возвращает false
```

<a id="sym-561329"></a>

## FEOSVoiceChatUser::RtcRegisterUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1020 · function

```
void FEOSVoiceChatUser::RtcRegisterUser(const FString & UserId,const FOnVoiceChatUserRtcRegisterUserCompleteDelegate & Delegate)
```

AST · строки 1020–1038

```
1022 Объявляет — const FTCHARToUTF8 Utf8UserId(*UserId);
1024 Объявляет — EOS_RTCAudio_RegisterPlatformAudioUserOptions Options = {};
1025 Записывает в Options.ApiVersion значение 1
1026 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_REGISTERPLATFORMAUDIOUSER_API_LATEST, 1)
1027 Записывает в Options.UserId значение Utf8UserId.Get()
1029 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1030 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_RegisterAudioUser)
1031 Объявляет — const EOS_EResult EosResult = EOS_RTCAudio_RegisterPlatformAudioUser(EOS_RTC_GetAudioInterface(GetRtcInterface()), &Options);
1032 Если (EosResult != EOS_EResult::EOS_Success)
1034   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("RtcRegisterUser failed: %s"), *LexToString(EosResult))
1037 Вызывает Delegate.ExecuteIfBound(EosResult)
```

<a id="sym-561330"></a>

## FEOSVoiceChatUser::RtcUnregisterUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1040 · function

```
void FEOSVoiceChatUser::RtcUnregisterUser(const FString & UserId,const FOnVoiceChatUserRtcUnregisterUserCompleteDelegate & Delegate)
```

AST · строки 1040–1058

```
1042 Объявляет — const FTCHARToUTF8 Utf8UserId(*UserId);
1044 Объявляет — EOS_RTCAudio_UnregisterPlatformAudioUserOptions Options = {};
1045 Записывает в Options.ApiVersion значение 1
1046 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UNREGISTERPLATFORMAUDIOUSER_API_LATEST, 1)
1047 Записывает в Options.UserId значение Utf8UserId.Get()
1049 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1050 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_UnregisterAudioUser)
1051 Объявляет — const EOS_EResult EosResult = EOS_RTCAudio_UnregisterPlatformAudioUser(EOS_RTC_GetAudioInterface(GetRtcInterface()), &Options);
1052 Если (EosResult != EOS_EResult::EOS_Success)
1054   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("RtcUnregisterUser failed: %s"), *LexToString(EosResult))
1057 Вызывает Delegate.ExecuteIfBound(EosResult)
```

<a id="sym-561331"></a>

## FEOSVoiceChatUser::SetHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1060 · function

```
void FEOSVoiceChatUser::SetHardwareAECEnabled(bool bEnabled)
```

AST · строки 1060–1064

```
1062 Записывает в AudioInputOptions.bPlatformAEC значение bEnabled
1063 Вызывает ApplyAudioInputOptions()
```

<a id="sym-561332"></a>

## FEOSVoiceChatUser::IsInitialized

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1066 · function

```
bool FEOSVoiceChatUser::IsInitialized()
```

Возвращает результат EOSVoiceChat.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1066–1069

```
1068 Возвращает EOSVoiceChat.IsInitialized()
```

<a id="sym-561333"></a>

## FEOSVoiceChatUser::IsConnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1071 · function

```
bool FEOSVoiceChatUser::IsConnected()
```

Возвращает результат EOSVoiceChat.IsConnected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1071–1074

```
1073 Возвращает EOSVoiceChat.IsConnected()
```

<a id="sym-561334"></a>

## FEOSVoiceChatUser::GetGlobalParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1076 · function

```
FEOSVoiceChatUser::FGlobalParticipant & FEOSVoiceChatUser::GetGlobalParticipant(const FString & PlayerName)
```

Границы Ctags · строки 1076–1086

```
1078 Если (FGlobalParticipant* Participant = LoginSession.Participants.Find(PlayerName))
1080   Возвращает *Participant
1083 Объявляет — FGlobalParticipant& NewParticipant = LoginSession.Participants.Add(PlayerName);
1084 Записывает в NewParticipant.PlayerName значение PlayerName
1085 Возвращает NewParticipant
```

<a id="sym-561335"></a>

## FEOSVoiceChatUser::GetGlobalParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1088 · function

```
const FEOSVoiceChatUser::FGlobalParticipant & FEOSVoiceChatUser::GetGlobalParticipant(const FString & PlayerName) const
```

Границы Ctags · строки 1088–1099

```
1090 Если (const FGlobalParticipant* Participant = LoginSession.Participants.Find(PlayerName))
1092   Возвращает *Participant
1094 Иначе
1096   Объявляет — static FGlobalParticipant NullParticipant;
1097   Возвращает NullParticipant
```

<a id="sym-561336"></a>

## FEOSVoiceChatUser::GetChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1101 · function

```
FEOSVoiceChatUser::FChannelSession & FEOSVoiceChatUser::GetChannelSession(const FString & ChannelName)
```

Границы Ctags · строки 1101–1112

```
1103 Если (FChannelSession* Session = LoginSession.ChannelSessions.Find(ChannelName))
1105   Возвращает *Session
1108 Объявляет — FChannelSession& NewSession = LoginSession.ChannelSessions.Add(ChannelName);
1109 Записывает в NewSession.ChannelName значение ChannelName
1110 Записывает в NewSession.ChannelType значение EVoiceChatChannelType::NonPositional
1111 Возвращает NewSession
```

<a id="sym-561337"></a>

## FEOSVoiceChatUser::GetChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1114 · function

```
const FEOSVoiceChatUser::FChannelSession & FEOSVoiceChatUser::GetChannelSession(const FString & ChannelName) const
```

Границы Ctags · строки 1114–1125

```
1116 Если (const FChannelSession* Session = LoginSession.ChannelSessions.Find(ChannelName))
1118   Возвращает *Session
1120 Иначе
1122   Объявляет — static FChannelSession NullSession;
1123   Возвращает NullSession
```

<a id="sym-561338"></a>

## FEOSVoiceChatUser::RemoveChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1127 · function

```
void FEOSVoiceChatUser::RemoveChannelSession(const FString & ChannelName)
```

AST · строки 1127–1134

```
1129 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
1131   Вызывает UnbindChannelCallbacks(*ChannelSession)
1132   Вызывает LoginSession.ChannelSessions.Remove(ChannelName)
```

<a id="sym-561339"></a>

## FEOSVoiceChatUser::ApplyAudioInputOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1136 · function

```
void FEOSVoiceChatUser::ApplyAudioInputOptions()
```

AST · строки 1136–1160

```
1138 Если (IsLoggedIn())
1140   Объявляет — const TCHAR* DeviceIdPtr = AudioInputOptions.SpecificDeviceInfo.IsSet() ? *AudioInputOptions.SpecificDeviceInfo.GetValue().Id : nullptr;
1142   Объявляет — const FTCHARToUTF8 Utf8DeviceId(DeviceIdPtr);
1144   Объявляет — EOS_RTCAudio_SetAudioInputSettingsOptions Options = {};
1145   Записывает в Options.ApiVersion значение 1
1146   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_SETAUDIOINPUTSETTINGS_API_LATEST, 1)
1147   Записывает в Options.LocalUserId значение LoginSession.LocalUserProductUserId
1148   Записывает в Options.DeviceId значение Utf8DeviceId.Get()
1149   Записывает в Options.Volume значение AudioInputOptions.Volume * 50.0
1150   Записывает в Options.bPlatformAEC значение AudioInputOptions.bPlatformAEC ? EOS_TRUE : EOS_FALSE
1152   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1153   Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_UpdateAudioInput)
1154   Объявляет — const EOS_EResult EosResult = EOS_RTCAudio_SetAudioInputSettings(EOS_RTC_GetAudioInterface(GetRtcInterface()), &Options);
1155   Если (EosResult != EOS_EResult::EOS_Success)
1157     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("ApplyAudioInputOptions failed: %s"), *LexToString(EosResult))
```

<a id="sym-561340"></a>

## FEOSVoiceChatUser::ApplyAudioOutputOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1162 · function

```
void FEOSVoiceChatUser::ApplyAudioOutputOptions()
```

AST · строки 1162–1185

```
1164 Если (IsLoggedIn())
1166   Объявляет — const TCHAR* DeviceIdPtr = AudioOutputOptions.SpecificDeviceInfo.IsSet() ? *AudioOutputOptions.SpecificDeviceInfo.GetValue().Id : nullptr;
1168   Объявляет — const FTCHARToUTF8 Utf8DeviceId(DeviceIdPtr);
1170   Объявляет — EOS_RTCAudio_SetAudioOutputSettingsOptions Options = {};
1171   Записывает в Options.ApiVersion значение 1
1172   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_SETAUDIOOUTPUTSETTINGS_API_LATEST, 1)
1173   Записывает в Options.LocalUserId значение LoginSession.LocalUserProductUserId
1174   Записывает в Options.DeviceId значение Utf8DeviceId.Get()
1175   Записывает в Options.Volume значение AudioOutputOptions.bMuted ? 0.0f : AudioOutputOptions.Volume * 50.0
1177   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1178   Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_UpdateAudioOutput)
1179   Объявляет — const EOS_EResult EosResult = EOS_RTCAudio_SetAudioOutputSettings(EOS_RTC_GetAudioInterface(GetRtcInterface()), &Options);
1180   Если (EosResult != EOS_EResult::EOS_Success)
1182     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("ApplyAudioOutputOptions failed: %s"), *LexToString(EosResult))
```

<a id="sym-561341"></a>

## FEOSVoiceChatUser::ApplyPlayerBlock

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1187 · function

```
void FEOSVoiceChatUser::ApplyPlayerBlock(const FGlobalParticipant & GlobalParticipant,const FChannelSession & ChannelSession,FChannelParticipant & ChannelParticipant)
```

AST · строки 1187–1205

```
1189 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("ApplyPlayerBlock ChannelName=[%s] PlayerName=[%s] bBlocked=%s"), *ChannelSession.ChannelName, *GlobalParticipant.PlayerName, *LexToString(GlobalParticipant.bBlocked))
1191 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelSession.ChannelName);
1192 Объявляет — const EOS_ProductUserId ParticipantId = EOSProductUserIdFromString(*GlobalParticipant.PlayerName);
1194 Объявляет — EOS_RTC_BlockParticipantOptions Options = {};
1195 Записывает в Options.ApiVersion значение 1
1196 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_BLOCKPARTICIPANT_API_LATEST, 1)
1197 Записывает в Options.LocalUserId значение LoginSession.LocalUserProductUserId
1198 Записывает в Options.RoomName значение Utf8RoomName.Get()
1199 Записывает в Options.ParticipantId значение ParticipantId
1200 Записывает в Options.bBlocked значение GlobalParticipant.bBlocked
1202 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1203 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_BlockParticipant)
1204 Вызывает EOS_RTC_BlockParticipant(GetRtcInterface(), &Options, this, &FEOSVoiceChatUser::OnBlockParticipantStatic)
```

<a id="sym-561342"></a>

## FEOSVoiceChatUser::ApplyReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1207 · function

```
void FEOSVoiceChatUser::ApplyReceivingOptions(const FChannelSession & ChannelSession)
```

AST · строки 1207–1222

```
1209 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelSession.ChannelName);
1211 Объявляет — EOS_RTCAudio_UpdateReceivingOptions UpdateReceivingOptions = {};
1212 Записывает в UpdateReceivingOptions.ApiVersion значение 1
1213 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UPDATERECEIVING_API_LATEST, 1)
1214 Записывает в UpdateReceivingOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1215 Записывает в UpdateReceivingOptions.RoomName значение Utf8RoomName.Get()
1216 Записывает в UpdateReceivingOptions.ParticipantId значение nullptr
1217 Записывает в UpdateReceivingOptions.bAudioEnabled значение ChannelSession.bIsNotListening ? EOS_FALSE : EOS_TRUE
1219 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1220 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_UpdateReceiving)
1221 Вызывает EOS_RTCAudio_UpdateReceiving(EOS_RTC_GetAudioInterface(GetRtcInterface()), &UpdateReceivingOptions, this, &FEOSVoiceChatUser::OnUpdateReceivingAudioStatic)
```

<a id="sym-561343"></a>

## FEOSVoiceChatUser::ApplyPlayerReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1224 · function

```
void FEOSVoiceChatUser::ApplyPlayerReceivingOptions(const FString & PlayerName)
```

AST · строки 1224–1238

```
1226 Вызывает check(IsLoggedIn())
1228 Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
1230 Перебор — for (TPair<FString, FChannelSession>& Pair : LoginSession.ChannelSessions)
1232   Объявляет — FChannelSession& ChannelSession = Pair.Value;
1233   Если (FChannelParticipant* ChannelParticipant = ChannelSession.Participants.Find(PlayerName))
1235     Вызывает ApplyPlayerReceivingOptions(GlobalParticipant, ChannelSession, *ChannelParticipant)
```

<a id="sym-561344"></a>

## FEOSVoiceChatUser::ApplyPlayerReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1240 · function

```
void FEOSVoiceChatUser::ApplyPlayerReceivingOptions(const FGlobalParticipant & GlobalParticipant,const FChannelSession & ChannelSession,FChannelParticipant & ChannelParticipant)
```

AST · строки 1240–1278

```
1243 Вызывает check(IsLoggedIn())
1245 Записывает в ChannelParticipant.bAudioDisabled значение GlobalParticipant.bAudioMuted || ChannelSession.bIsNotListening || ChannelParticipant.bMutedInChannel
1246 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("ApplyPlayerReceivingOptions ChannelName=[%s] PlayerName=[%s] bAudioMuted=[%s]"), *ChannelSession.ChannelName, *GlobalParticipant.PlayerName, *LexToString(GlobalParticipant.bAudioMuted))
1248 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelSession.ChannelName);
1249 Объявляет — const EOS_ProductUserId ParticipantId = EOSProductUserIdFromString(*GlobalParticipant.PlayerName);
1252 Объявляет — EOS_RTCAudio_UpdateReceivingOptions UpdateReceivingOptions = {};
1253 Записывает в UpdateReceivingOptions.ApiVersion значение 1
1254 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UPDATERECEIVING_API_LATEST, 1)
1255 Записывает в UpdateReceivingOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1256 Записывает в UpdateReceivingOptions.RoomName значение Utf8RoomName.Get()
1257 Записывает в UpdateReceivingOptions.ParticipantId значение ParticipantId
1258 Записывает в UpdateReceivingOptions.bAudioEnabled значение ChannelParticipant.bAudioDisabled ? EOS_FALSE : EOS_TRUE
1260 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1261 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTCAudio_UpdateReceiving)
1262 Вызывает EOS_RTCAudio_UpdateReceiving(EOS_RTC_GetAudioInterface(GetRtcInterface()), &UpdateReceivingOptions, this, &FEOSVoiceChatUser::OnUpdateReceivingAudioStatic)
1266 Объявляет — EOS_RTCAudio_UpdateParticipantVolumeOptions UpdateParticipantVolumeOptions = {};
1267 Записывает в UpdateParticipantVolumeOptions.ApiVersion значение 1
1268 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UPDATEPARTICIPANTVOLUME_API_LATEST, 1)
1269 Записывает в UpdateParticipantVolumeOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1270 Записывает в UpdateParticipantVolumeOptions.RoomName значение Utf8RoomName.Get()
1271 Записывает в UpdateParticipantVolumeOptions.ParticipantId значение ParticipantId
1272 Записывает в UpdateParticipantVolumeOptions.Volume значение GlobalParticipant.Volume * 50.f
1274 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1275 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTCAudio_UpdateParticipantVolume)
1276 Вызывает EOS_RTCAudio_UpdateParticipantVolume(EOS_RTC_GetAudioInterface(GetRtcInterface()), &UpdateParticipantVolumeOptions, this, &FEOSVoiceChatUser::OnUpdateParticipantVolumeStatic)
```

<a id="sym-561345"></a>

## FEOSVoiceChatUser::ApplySendingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1280 · function

```
void FEOSVoiceChatUser::ApplySendingOptions()
```

AST · строки 1280–1290

```
1282 Перебор — for (TPair<FString, FChannelSession>& Pair : LoginSession.ChannelSessions)
1284   Объявляет — FChannelSession& ChannelSession = Pair.Value;
1285   Если (ChannelSession.JoinState == EChannelJoinState::Joined)
1287     Вызывает ApplySendingOptions(ChannelSession)
```

<a id="sym-561346"></a>

## FEOSVoiceChatUser::ApplySendingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1292 · function

```
void FEOSVoiceChatUser::ApplySendingOptions(FChannelSession & ChannelSession)
```

AST · строки 1292–1319

```
1294 Объявляет — const bool bCanTransmitToChannel = TransmitState.Mode == EVoiceChatTransmitMode::All || (TransmitState.Mode == EVoiceChatTransmitMode::SpecificChannels && TransmitState.SpecificChannels.Contains(ChannelSession.ChannelName));
1297 Записывает в ChannelSession.DesiredSendingState.bAudioEnabled значение bCanTransmitToChannel && !AudioInputOptions.bMuted && !ChannelSession.bIsNotListening
1299 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelSession.ChannelName);
1301 Объявляет — EOS_RTCAudio_UpdateSendingOptions UpdateSendingOptions = {};
1302 Записывает в UpdateSendingOptions.ApiVersion значение 1
1303 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_UPDATESENDING_API_LATEST, 1)
1304 Записывает в UpdateSendingOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1305 Записывает в UpdateSendingOptions.RoomName значение Utf8RoomName.Get()
1306 Записывает в UpdateSendingOptions.AudioStatus значение ChannelSession.bIsNotListening ? EOS_ERTCAudioStatus::EOS_RTCAS_NotListeningDisabled : ChannelSession.DesiredSendingState.bAudioEnabled ? EOS_ERTCAudioStatus::EOS_RTCAS_Enabled : EOS_ERTCAudioStatus::EOS_RTCAS_Disabled
1313 Объявляет — FUpdateSendingAudioCallback* Callback = new FUpdateSendingAudioCallback(AsWeak());
1314 Записывает в Callback->CallbackLambda значение [this](const EOS_RTCAudio_UpdateSendingCallbackInfo* Data) { OnUpdateSendingAudio(Data); }
1316 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1317 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTCAudio_UpdateSending)
1318 Вызывает EOS_RTCAudio_UpdateSending(EOS_RTC_GetAudioInterface(GetRtcInterface()), &UpdateSendingOptions, Callback, Callback->GetCallbackPtr())
```

<a id="sym-561347"></a>

## FEOSVoiceChatUser::ApplySendingOptions::__anond02c741e0202

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1314 · function

```
FEOSVoiceChatUser::ApplySendingOptions::__anond02c741e0202(const EOS_RTCAudio_UpdateSendingCallbackInfo* Data)
```

Лямбда AST · строки 1314–1314

```
1314 Захват лямбды — [this]
1314 Вызывает OnUpdateSendingAudio(Data)
```

<a id="sym-561348"></a>

## FEOSVoiceChatUser::BindLoginCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1321 · function

```
void FEOSVoiceChatUser::BindLoginCallbacks()
```

AST · строки 1321–1334

```
1325 Объявляет — EOS_Lobby_AddNotifyRTCRoomConnectionChangedOptions Options = {};
1326 Записывает в Options.ApiVersion значение 2
1327 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_LOBBY_ADDNOTIFYRTCROOMCONNECTIONCHANGED_API_LATEST, 2)
1328 Записывает в LoginSession.OnLobbyChannelConnectionChangedNotificationId значение EOS_Lobby_AddNotifyRTCRoomConnectionChanged(GetLobbyInterface(), &Options, this, &FEOSVoiceChatUser::OnLobbyChannelConnectionChangedStatic)
1329 Если (LoginSession.OnLobbyChannelConnectionChangedNotificationId == EOS_INVALID_NOTIFICATIONID)
1331   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindLoginCallbacks EOS_Lobby_AddNotifyRTCRoomConnectionChanged failed"))
```

<a id="sym-561349"></a>

## FEOSVoiceChatUser::UnbindLoginCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1336 · function

```
void FEOSVoiceChatUser::UnbindLoginCallbacks()
```

AST · строки 1336–1343

```
1338 Если (LoginSession.OnLobbyChannelConnectionChangedNotificationId != EOS_INVALID_NOTIFICATIONID)
1340   Вызывает EOS_Lobby_RemoveNotifyRTCRoomConnectionChanged(GetLobbyInterface(), LoginSession.OnLobbyChannelConnectionChangedNotificationId)
1341   Записывает в LoginSession.OnLobbyChannelConnectionChangedNotificationId значение EOS_INVALID_NOTIFICATIONID
```

<a id="sym-561350"></a>

## FEOSVoiceChatUser::BindChannelCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1345 · function

```
void FEOSVoiceChatUser::BindChannelCallbacks(FChannelSession & ChannelSession)
```

AST · строки 1345–1462

```
1347 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("BindChannelCallbacks ChannelName=[%s]"), *ChannelSession.ChannelName)
1349 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelSession.ChannelName);
1350 Объявляет — const FTCHARToUTF8 Utf8LobbyId(*ChannelSession.LobbyId);
1353 Если (!ChannelSession.IsLobbySession())
1355   Объявляет — EOS_RTC_AddNotifyDisconnectedOptions DisconnectedOptions = {};
1356   Записывает в DisconnectedOptions.ApiVersion значение 1
1357   Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_ADDNOTIFYDISCONNECTED_API_LATEST, 1)
1358   Записывает в DisconnectedOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1359   Записывает в DisconnectedOptions.RoomName значение Utf8RoomName.Get()
1360   Записывает в ChannelSession.OnChannelDisconnectedNotificationId значение EOS_RTC_AddNotifyDisconnected(GetRtcInterface(), &DisconnectedOptions, this, &FEOSVoiceChatUser::OnChannelDisconnectedStatic)
1361   Если (ChannelSession.OnChannelDisconnectedNotificationId == EOS_INVALID_NOTIFICATIONID)
1363     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTC_AddNotifyDisconnected failed"))
1369 Объявляет — EOS_RTC_AddNotifyParticipantStatusChangedOptions ParticipantStatusChangedOptions = {};
1370 Записывает в ParticipantStatusChangedOptions.ApiVersion значение 1
1371 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_ADDNOTIFYPARTICIPANTSTATUSCHANGED_API_LATEST, 1)
1372 Записывает в ParticipantStatusChangedOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1373 Записывает в ParticipantStatusChangedOptions.RoomName значение Utf8RoomName.Get()
1374 Записывает в ChannelSession.OnParticipantStatusChangedNotificationId значение EOS_RTC_AddNotifyParticipantStatusChanged(GetRtcInterface(), &ParticipantStatusChangedOptions, this, &FEOSVoiceChatUser::OnChannelParticipantStatusChangedStatic)
1375 Если (ChannelSession.OnParticipantStatusChangedNotificationId == EOS_INVALID_NOTIFICATIONID)
1377   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTC_AddNotifyParticipantStatusChanged failed"))
1383 Объявляет — EOS_RTCAudio_AddNotifyParticipantUpdatedOptions ParticipantAudioUpdatedOptions = {};
1384 Записывает в ParticipantAudioUpdatedOptions.ApiVersion значение 1
1385 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYPARTICIPANTUPDATED_API_LATEST, 1)
1386 Записывает в ParticipantAudioUpdatedOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1387 Записывает в ParticipantAudioUpdatedOptions.RoomName значение Utf8RoomName.Get()
1388 Записывает в ChannelSession.OnParticipantAudioUpdatedNotificationId значение EOS_RTCAudio_AddNotifyParticipantUpdated(EOS_RTC_GetAudioInterface(GetRtcInterface()), &ParticipantAudioUpdatedOptions, this, &FEOSVoiceChatUser::OnChannelParticipantAudioUpdatedStatic)
1389 Если (ChannelSession.OnParticipantAudioUpdatedNotificationId == EOS_INVALID_NOTIFICATIONID)
1391   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTCAudio_AddNotifyParticipantUpdated failed"))
1397 Объявляет — EOS_RTCAudio_AddNotifyAudioBeforeSendOptions AudioBeforeSendOptions = {};
1398 Записывает в AudioBeforeSendOptions.ApiVersion значение 1
1399 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYAUDIOBEFORESEND_API_LATEST, 1)
1400 Записывает в AudioBeforeSendOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1401 Записывает в AudioBeforeSendOptions.RoomName значение Utf8RoomName.Get()
1404 Объявляет — TUniquePtr<FAudioBeforeSendCallback> Callback = MakeUnique<FAudioBeforeSendCallback>(AsWeak());
1405 Записывает в Callback->CallbackLambda значение [this](const EOS_RTCAudio_AudioBeforeSendCallbackInfo* Data) { OnChannelAudioBeforeSend(Data); }
1406 Записывает в Callback->bIsGameThreadCallback значение false
1408 Записывает в ChannelSession.OnAudioBeforeSendNotificationId значение EOS_RTCAudio_AddNotifyAudioBeforeSend(EOS_RTC_GetAudioInterface(GetRtcInterface()), &AudioBeforeSendOptions, Callback.Get(), Callback->GetCallbackPtr())
1409 Если (ChannelSession.OnAudioBeforeSendNotificationId == EOS_INVALID_NOTIFICATIONID)
1411   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTCAudio_AddNotifyAudioBeforeSend failed"))
1413 Иначе
1415   Записывает в ChannelSession.AudioBeforeSendCallback значение MoveTemp(Callback)
1421 Объявляет — EOS_RTCAudio_AddNotifyAudioBeforeRenderOptions AudioBeforeRenderOptions = {};
1422 Записывает в AudioBeforeRenderOptions.ApiVersion значение 1
1423 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYAUDIOBEFORERENDER_API_LATEST, 1)
1424 Записывает в AudioBeforeRenderOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1425 Записывает в AudioBeforeRenderOptions.RoomName значение Utf8RoomName.Get()
1426 Записывает в AudioBeforeRenderOptions.bUnmixedAudio значение false
1427 Записывает в ChannelSession.OnMixedAudioBeforeRenderNotificationId значение EOS_RTCAudio_AddNotifyAudioBeforeRender(EOS_RTC_GetAudioInterface(GetRtcInterface()), &AudioBeforeRenderOptions, this, &FEOSVoiceChatUser::OnChannelMixedAudioBeforeRenderStatic)
1428 Если (ChannelSession.OnMixedAudioBeforeRenderNotificationId == EOS_INVALID_NOTIFICATIONID)
1430   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTCAudio_AddNotifyAudioBeforeRender (Mixed) failed"))
1436 Объявляет — EOS_RTCAudio_AddNotifyAudioBeforeRenderOptions AudioBeforeRenderOptions = {};
1437 Записывает в AudioBeforeRenderOptions.ApiVersion значение 1
1438 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYAUDIOBEFORERENDER_API_LATEST, 1)
1439 Записывает в AudioBeforeRenderOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1440 Записывает в AudioBeforeRenderOptions.RoomName значение Utf8RoomName.Get()
1441 Записывает в AudioBeforeRenderOptions.bUnmixedAudio значение true
1442 Записывает в ChannelSession.OnUnmixedAudioBeforeRenderNotificationId значение EOS_RTCAudio_AddNotifyAudioBeforeRender(EOS_RTC_GetAudioInterface(GetRtcInterface()), &AudioBeforeRenderOptions, this, &FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRenderStatic)
1443 Если (ChannelSession.OnUnmixedAudioBeforeRenderNotificationId == EOS_INVALID_NOTIFICATIONID)
1445   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTCAudio_AddNotifyAudioBeforeRender (Unmixed) failed"))
1451 Объявляет — EOS_RTCAudio_AddNotifyAudioInputStateOptions AudioInputStateOptions = {};
1452 Записывает в AudioInputStateOptions.ApiVersion значение 1
1453 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTCAUDIO_ADDNOTIFYAUDIOINPUTSTATE_API_LATEST, 1)
1454 Записывает в AudioInputStateOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1455 Записывает в AudioInputStateOptions.RoomName значение Utf8RoomName.Get()
1456 Записывает в ChannelSession.OnAudioInputStateNotificationId значение EOS_RTCAudio_AddNotifyAudioInputState(EOS_RTC_GetAudioInterface(GetRtcInterface()), &AudioInputStateOptions, this, &FEOSVoiceChatUser::OnChannelAudioInputStateStatic)
1457 Если (ChannelSession.OnAudioInputStateNotificationId == EOS_INVALID_NOTIFICATIONID)
1459   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("BindChannelCallbacks EOS_RTCAudio_AddNotifyAudioInputState failed"))
```

<a id="sym-561351"></a>

## FEOSVoiceChatUser::BindChannelCallbacks::__anond02c741e0302

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1405 · function

```
FEOSVoiceChatUser::BindChannelCallbacks::__anond02c741e0302(const EOS_RTCAudio_AudioBeforeSendCallbackInfo* Data)
```

Лямбда AST · строки 1405–1405

```
1405 Захват лямбды — [this]
1405 Вызывает OnChannelAudioBeforeSend(Data)
```

<a id="sym-561352"></a>

## FEOSVoiceChatUser::UnbindChannelCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1464 · function

```
void FEOSVoiceChatUser::UnbindChannelCallbacks(FChannelSession & ChannelSession)
```

AST · строки 1464–1522

```
1466 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("UnbindChannelCallbacks ChannelName=[%s]"), *ChannelSession.ChannelName)
1468 Если (ChannelSession.OnChannelDisconnectedNotificationId != EOS_INVALID_NOTIFICATIONID)
1470   Вызывает EOS_RTC_RemoveNotifyDisconnected(GetRtcInterface(), ChannelSession.OnChannelDisconnectedNotificationId)
1471   Записывает в ChannelSession.OnChannelDisconnectedNotificationId значение EOS_INVALID_NOTIFICATIONID
1474 Если (ChannelSession.OnParticipantStatusChangedNotificationId != EOS_INVALID_NOTIFICATIONID)
1476   Вызывает EOS_RTC_RemoveNotifyParticipantStatusChanged(GetRtcInterface(), ChannelSession.OnParticipantStatusChangedNotificationId)
1477   Записывает в ChannelSession.OnParticipantStatusChangedNotificationId значение EOS_INVALID_NOTIFICATIONID
1480 Если (ChannelSession.OnParticipantAudioUpdatedNotificationId != EOS_INVALID_NOTIFICATIONID)
1482   Вызывает EOS_RTCAudio_RemoveNotifyParticipantUpdated(EOS_RTC_GetAudioInterface(GetRtcInterface()), ChannelSession.OnParticipantAudioUpdatedNotificationId)
1483   Записывает в ChannelSession.OnParticipantAudioUpdatedNotificationId значение EOS_INVALID_NOTIFICATIONID
1486 Если (ChannelSession.OnAudioBeforeSendNotificationId != EOS_INVALID_NOTIFICATIONID)
1488   Вызывает EOS_RTCAudio_RemoveNotifyAudioBeforeSend(EOS_RTC_GetAudioInterface(GetRtcInterface()), ChannelSession.OnAudioBeforeSendNotificationId)
1489   Записывает в ChannelSession.OnAudioBeforeSendNotificationId значение EOS_INVALID_NOTIFICATIONID
1491   Если (ChannelSession.AudioBeforeSendCallback)
1493     Если (bInDestructor)
1499       Вызывает EOSVoiceChat.SDKManager.AddCallbackObject(MoveTemp(ChannelSession.AudioBeforeSendCallback))
1501     Вызывает ChannelSession.AudioBeforeSendCallback.Reset()
1505 Если (ChannelSession.OnMixedAudioBeforeRenderNotificationId != EOS_INVALID_NOTIFICATIONID)
1507   Вызывает EOS_RTCAudio_RemoveNotifyAudioBeforeRender(EOS_RTC_GetAudioInterface(GetRtcInterface()), ChannelSession.OnMixedAudioBeforeRenderNotificationId)
1508   Записывает в ChannelSession.OnMixedAudioBeforeRenderNotificationId значение EOS_INVALID_NOTIFICATIONID
1511 Если (ChannelSession.OnUnmixedAudioBeforeRenderNotificationId != EOS_INVALID_NOTIFICATIONID)
1513   Вызывает EOS_RTCAudio_RemoveNotifyAudioBeforeRender(EOS_RTC_GetAudioInterface(GetRtcInterface()), ChannelSession.OnUnmixedAudioBeforeRenderNotificationId)
1514   Записывает в ChannelSession.OnUnmixedAudioBeforeRenderNotificationId значение EOS_INVALID_NOTIFICATIONID
1517 Если (ChannelSession.OnAudioInputStateNotificationId != EOS_INVALID_NOTIFICATIONID)
1519   Вызывает EOS_RTCAudio_RemoveNotifyAudioInputState(EOS_RTC_GetAudioInterface(GetRtcInterface()), ChannelSession.OnAudioInputStateNotificationId)
1520   Записывает в ChannelSession.OnAudioInputStateNotificationId значение EOS_INVALID_NOTIFICATIONID
```

<a id="sym-561353"></a>

## FEOSVoiceChatUser::LeaveChannelInternal

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1524 · function

```
void FEOSVoiceChatUser::LeaveChannelInternal(const FString & ChannelName,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

AST · строки 1524–1541

```
1526 Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
1527 Записывает в ChannelSession.JoinState значение EChannelJoinState::Leaving
1528 Записывает в ChannelSession.LeaveDelegates значение { Delegate }
1530 Объявляет — const FTCHARToUTF8 Utf8RoomName(*ChannelName);
1532 Объявляет — EOS_RTC_LeaveRoomOptions LeaveOptions = {};
1533 Записывает в LeaveOptions.ApiVersion значение 1
1534 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_RTC_LEAVEROOM_API_LATEST, 1)
1535 Записывает в LeaveOptions.LocalUserId значение LoginSession.LocalUserProductUserId
1536 Записывает в LeaveOptions.RoomName значение Utf8RoomName.Get()
1538 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1539 Вызывает QUICK_SCOPE_CYCLE_COUNTER(EOS_RTC_LeaveRoom)
1540 Вызывает EOS_RTC_LeaveRoom(GetRtcInterface(), &LeaveOptions, this, &FEOSVoiceChatUser::OnLeaveRoomStatic)
```

<a id="sym-561354"></a>

## FEOSVoiceChatUser::LogoutInternal

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1543 · function

```
void FEOSVoiceChatUser::LogoutInternal(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

AST · строки 1543–1655

```
1545 Если (ensure(LoginSession.State == ELoginState::LoggedIn || LoginSession.State == ELoginState::LoggingOut))
1547   Если (LoginSession.State == ELoginState::LoggingOut)
1549     Вызывает check(LoginSession.LogoutState.IsSet())
1550     Вызывает LoginSession.LogoutState->CompletionDelegates.Emplace(Delegate)
1552   Иначе
1554     Записывает в LoginSession.State значение ELoginState::LoggingOut
1557     Объявляет — TSet<FString> JoinedChannelNames;
1558     Объявляет — TSet<FString> LeavingChannelNames;
1559     Объявляет — TSet<FString> LobbyIds;
1561     Перебор — for (const TPair<FString, FChannelSession>& Pair : LoginSession.ChannelSessions)
1563       Объявляет — const FChannelSession& ChannelSession = Pair.Value;
1564       Если (ChannelSession.IsLobbySession())
1566         Вызывает LobbyIds.Add(ChannelSession.LobbyId)
1568       Иначе
1568         Если (ChannelSession.JoinState >= EChannelJoinState::Joining)
1570           Вызывает JoinedChannelNames.Add(ChannelSession.ChannelName)
1572         Иначе
1572           Если (ChannelSession.JoinState == EChannelJoinState::Leaving)
1574             Вызывает LeavingChannelNames.Add(ChannelSession.ChannelName)
1579     Перебор — for (const FString& LobbyId : LobbyIds)
1581       Вызывает RemoveLobbyRoom(LobbyId)
1584     Объявляет — FVoiceChatResult Result = FVoiceChatResult::CreateSuccess();
1585     Если (JoinedChannelNames.Num() > 0 || LeavingChannelNames.Num() > 0)
1588       Объявляет — FLoginSession::FLogoutState& LogoutState = LoginSession.LogoutState.Emplace();
1589       Вызывает LogoutState.CompletionDelegates.Emplace(Delegate)
1590       Вызывает LogoutState.ChannelNamesExpectingCallback.Reserve(JoinedChannelNames.Num() + LeavingChannelNames.Num())
1591       Вызывает LogoutState.ChannelNamesExpectingCallback.Append(JoinedChannelNames)
1592       Вызывает LogoutState.ChannelNamesExpectingCallback.Append(LeavingChannelNames)
1594       Объявляет — FOnVoiceChatChannelLeaveCompleteDelegate LeaveCompleteDelegate = FOnVoiceChatChannelLeaveCompleteDelegate::CreateLambda([this](const FString& ChannelName, const FVoiceChatResult& LambdaResult) { if (!LambdaResult.IsSuccess()) { EOSVOICECHATUSER_LOG(Warning, TEXT("LogoutInternal LeaveChannelInternal ChannelName=[%s] %s"), *ChannelName, *LexToString(LambdaResult)); LoginSession.LogoutState->Result = LambdaResult; } LoginSession.LogoutState->ChannelNamesExpectingCallback.Remove(ChannelName); if (LoginSession.LogoutState->ChannelNamesExpectingCallback.Num() == 0) { const FVoiceChatResult Result = MoveTemp(LoginSession.LogoutState->Result); const TArray<FOnVoiceChatLogoutCompleteDelegate> LogoutCompleteDelegates = MoveTemp(LoginSession.LogoutState->CompletionDelegates); if (Result.IsSuccess()) { // All the LeaveChannel requests succeeded, so clear the login session const FString PlayerName = MoveTemp(LoginSession.PlayerName); ClearLoginSession(); for (const FOnVoiceChatLogoutCompleteDelegate& Delegate : LogoutCompleteDelegates) { Delegate.ExecuteIfBound(PlayerName, FVoiceChatResult::CreateSuccess()); } OnVoiceChatLoggedOutDelegate.Broadcast(PlayerName); } else { // One of the LeaveChannel requests failed, so we stay logged in LoginSession.State = ELoginState::LoggedIn; LoginSession.LogoutState.Reset(); for (const FOnVoiceChatLogoutCompleteDelegate& Delegate : LogoutCompleteDelegates) { Delegate.ExecuteIfBound(LoginSession.PlayerName, Result); } } } });
1632       Перебор — for (const FString& ChannelName : JoinedChannelNames)
1635         Вызывает LeaveChannelInternal(ChannelName, LeaveCompleteDelegate)
1638       Перебор — for (const FString& ChannelName : LeavingChannelNames)
1641         Вызывает GetChannelSession(ChannelName).LeaveDelegates.Add(LeaveCompleteDelegate)
1644     Иначе
1647       Объявляет — const FString PlayerName = MoveTemp(LoginSession.PlayerName);
1648       Вызывает ClearLoginSession()
1650       Вызывает Delegate.ExecuteIfBound(PlayerName, FVoiceChatResult::CreateSuccess())
1651       Вызывает OnVoiceChatLoggedOutDelegate.Broadcast(PlayerName)
```

<a id="sym-561355"></a>

## FEOSVoiceChatUser::LogoutInternal::__anond02c741e0402

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1595 · function

```
FEOSVoiceChatUser::LogoutInternal::__anond02c741e0402(const FString& ChannelName, const FVoiceChatResult& LambdaResult)
```

Лямбда AST · строки 1595–1630

```
1594 Захват лямбды — [this]
1596 Если (!LambdaResult.IsSuccess())
1598   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("LogoutInternal LeaveChannelInternal ChannelName=[%s] %s"), *ChannelName, *LexToString(LambdaResult))
1599   Записывает в LoginSession.LogoutState->Result значение LambdaResult
1601 Вызывает LoginSession.LogoutState->ChannelNamesExpectingCallback.Remove(ChannelName)
1602 Если (LoginSession.LogoutState->ChannelNamesExpectingCallback.Num() == 0)
1604   Объявляет — const FVoiceChatResult Result = MoveTemp(LoginSession.LogoutState->Result);
1605   Объявляет — const TArray<FOnVoiceChatLogoutCompleteDelegate> LogoutCompleteDelegates = MoveTemp(LoginSession.LogoutState->CompletionDelegates);
1606   Если (Result.IsSuccess())
1609     Объявляет — const FString PlayerName = MoveTemp(LoginSession.PlayerName);
1610     Вызывает ClearLoginSession()
1612     Перебор — for (const FOnVoiceChatLogoutCompleteDelegate& Delegate : LogoutCompleteDelegates)
1614       Вызывает Delegate.ExecuteIfBound(PlayerName, FVoiceChatResult::CreateSuccess())
1616     Вызывает OnVoiceChatLoggedOutDelegate.Broadcast(PlayerName)
1618   Иначе
1621     Записывает в LoginSession.State значение ELoginState::LoggedIn
1622     Вызывает LoginSession.LogoutState.Reset()
1624     Перебор — for (const FOnVoiceChatLogoutCompleteDelegate& Delegate : LogoutCompleteDelegates)
1626       Вызывает Delegate.ExecuteIfBound(LoginSession.PlayerName, Result)
```

<a id="sym-561356"></a>

## FEOSVoiceChatUser::ClearLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1657 · function

```
void FEOSVoiceChatUser::ClearLoginSession()
```

AST · строки 1657–1665

```
1659 Перебор — for (TPair<FString, FChannelSession>& Pair : LoginSession.ChannelSessions)
1661   Вызывает UnbindChannelCallbacks(Pair.Value)
1663 Вызывает UnbindLoginCallbacks()
1664 Записывает в LoginSession значение FLoginSession()
```

<a id="sym-561357"></a>

## FEOSVoiceChatUser::OnJoinRoomStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1668 · function

```
void EOS_CALL FEOSVoiceChatUser::OnJoinRoomStatic(const EOS_RTC_JoinRoomCallbackInfo * CallbackInfo)
```

AST · строки 1668–1685

```
1670 Если (CallbackInfo)
1672   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
1674     Вызывает EosVoiceChatPtr->OnJoinRoom(CallbackInfo)
1676   Иначе
1678     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnJoinRoomStatic Error EosVoiceChatPtr=nullptr")
1681 Иначе
1683   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnJoinRoomStatic Error CallbackInfo=nullptr")
```

<a id="sym-561358"></a>

## FEOSVoiceChatUser::OnJoinRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1687 · function

```
void FEOSVoiceChatUser::OnJoinRoom(const EOS_RTC_JoinRoomCallbackInfo * CallbackInfo)
```

AST · строки 1687–1746

```
1689 Если (!IsInitialized())
1693   Завершает вызов без значения
1696 Объявляет — FVoiceChatResult Result = ResultFromEOSResult(CallbackInfo->ResultCode);
1697 Объявляет — FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1699 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
1701   Объявляет — const FString& ParticipantId = ChannelSession->PlayerName;
1702   Если (ChannelSession->JoinState == EChannelJoinState::Joining)
1704     Если (Result.IsSuccess())
1706       Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnJoinRoom ChannelName=[%s] Result=[%s] RoomOptions=[%s]"), *ChannelName, *LexToString(Result), *FString::JoinBy(TArrayView<const EOS_RTC_Option>(CallbackInfo->RoomOptions, CallbackInfo->RoomOptionsCount), TEXT(", "), UE_PROJECTION(LexToString)) )
1712       Записывает в ChannelSession->JoinState значение EChannelJoinState::Joined
1713       Вызывает TriggerCompletionDelegate(ChannelSession->JoinDelegate, ChannelSession->ChannelName, FVoiceChatResult::CreateSuccess())
1714       Вызывает OnVoiceChatChannelJoinedDelegate.Broadcast(ChannelSession->ChannelName)
1716       Объявляет — FChannelParticipant& ChannelParticipant = ChannelSession->Participants.Add(ChannelSession->PlayerName);
1717       Записывает в ChannelParticipant.PlayerName значение ChannelSession->PlayerName
1718       Вызывает OnVoiceChatPlayerAddedDelegate.Broadcast(ChannelSession->ChannelName, ChannelSession->PlayerName)
1720       Вызывает ApplySendingOptions(*ChannelSession)
1722     Иначе
1724       Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnJoinRoom ChannelName=[%s] Result=[%s]"), *ChannelName, *LexToString(Result))
1726       Записывает в ChannelSession->JoinState значение EChannelJoinState::NotJoined
1728       Вызывает TriggerCompletionDelegate(ChannelSession->JoinDelegate, ChannelSession->ChannelName, Result)
1729       Вызывает RemoveChannelSession(ChannelSession->ChannelName)
1732   Иначе
1732     Если (ChannelSession->JoinState == EChannelJoinState::Leaving)
1735       Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnJoinRoom ChannelName=[%s] Result=[%s] Ignoring due to State=Leaving"), *ChannelName, *LexToString(Result))
1737     Иначе
1739       Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnJoinRoom ChannelName=[%s] Result=[%s] Unexpected State=%s"), *ChannelName, *LexToString(Result), LexToString(ChannelSession->JoinState))
1742 Иначе
1744   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnJoinRoom ChannelName=[%s] not found"), *ChannelName)
```

<a id="sym-561359"></a>

## FEOSVoiceChatUser::OnLeaveRoomStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1748 · function

```
void EOS_CALL FEOSVoiceChatUser::OnLeaveRoomStatic(const EOS_RTC_LeaveRoomCallbackInfo * CallbackInfo)
```

AST с фрагментами · строки 1748–1765

```
1750 Если (CallbackInfo)
1752   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
1754     Вызывает EosVoiceChatPtr->OnLeaveRoom(CallbackInfo)
1756   Иначе
1758     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnLeaveRoomStatic Error EosVoiceChatPtr=nullptr")
1761 Иначе
1763   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnLeaveRoomStatic Error CallbackInfo=nullptr")
```

<a id="sym-561360"></a>

## FEOSVoiceChatUser::OnLeaveRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1767 · function

```
void FEOSVoiceChatUser::OnLeaveRoom(const EOS_RTC_LeaveRoomCallbackInfo * CallbackInfo)
```

AST · строки 1767–1818

```
1769 Вызывает check(LoginSession.State == ELoginState::LoggedIn || LoginSession.State == ELoginState::LoggingOut)
1772 Объявляет — FVoiceChatResult Result = ResultFromEOSResult(CallbackInfo->ResultCode);
1773 Объявляет — FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1775 Если (Result.IsSuccess())
1777   Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnLeaveRoom ChannelName=[%s] Result=[%s]"), *ChannelName, *LexToString(Result))
1779 Иначе
1781   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnLeaveRoom ChannelName=[%s] Result=[%s]"), *ChannelName, *LexToString(Result))
1784 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
1786   Объявляет — const bool bWasLeaving = ChannelSession->JoinState == EChannelJoinState::Leaving;
1788   Если (Result.IsSuccess())
1790     Записывает в ChannelSession->JoinState значение EChannelJoinState::NotJoined
1792   Иначе
1794     Записывает в ChannelSession->JoinState значение EChannelJoinState::Joined
1797   Если (bWasLeaving)
1799     Вызывает TriggerCompletionDelegates(ChannelSession->LeaveDelegates, ChannelSession->ChannelName, Result)
1801   Иначе
1803     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnLeaveRoom ChannelName=[%s] unexpected, not in Leaving state"), *ChannelName)
1806   Если (Result.IsSuccess())
1809     Вызывает OnVoiceChatChannelExitedDelegate.Broadcast(ChannelName, Result)
1811     Вызывает RemoveChannelSession(ChannelName)
1814 Иначе
1816   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnLeaveRoom ChannelName=[%s] not found"), *ChannelName)
```

<a id="sym-561361"></a>

## FEOSVoiceChatUser::OnBlockParticipantStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1820 · function

```
void EOS_CALL FEOSVoiceChatUser::OnBlockParticipantStatic(const EOS_RTC_BlockParticipantCallbackInfo * CallbackInfo)
```

AST · строки 1820–1837

```
1822 Если (CallbackInfo)
1824   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
1826     Вызывает EosVoiceChatPtr->OnBlockParticipant(CallbackInfo)
1828   Иначе
1830     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnBlockUserStatic Error EosVoiceChatPtr=nullptr")
1833 Иначе
1835   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnBlockUserStatic Error CallbackInfo=nullptr")
```

<a id="sym-561362"></a>

## FEOSVoiceChatUser::OnBlockParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1839 · function

```
void FEOSVoiceChatUser::OnBlockParticipant(const EOS_RTC_BlockParticipantCallbackInfo * CallbackInfo)
```

AST · строки 1839–1854

```
1841 Вызывает check(IsInitialized())
1843 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1844 Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
1846 Если (CallbackInfo->ResultCode == EOS_EResult::EOS_Success)
1848   Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnBlockUser ChannelName=[%s] PlayerName=[%s] Block=[%s] Success"), *ChannelName, *PlayerName, *LexToString(CallbackInfo->bBlocked))
1850 Иначе
1852   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnBlockUser ChannelName=[%s] PlayerName=[%s] Block=[%s] failed error=[%s]"), *ChannelName, *PlayerName, *LexToString(CallbackInfo->bBlocked), *LexToString(CallbackInfo->ResultCode))
```

<a id="sym-561363"></a>

## FEOSVoiceChatUser::OnUpdateParticipantVolumeStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1856 · function

```
void EOS_CALL FEOSVoiceChatUser::OnUpdateParticipantVolumeStatic(const EOS_RTCAudio_UpdateParticipantVolumeCallbackInfo * CallbackInfo)
```

AST · строки 1856–1876

```
1858 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(EOSVoiceChat)
1859 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEOSVoiceChat_OnUpdateParticipantVolumeStatic)
1861 Если (CallbackInfo)
1863   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
1865     Вызывает EosVoiceChatPtr->OnUpdateParticipantVolume(CallbackInfo)
1867   Иначе
1869     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnUpdateParticipantVolumeStatic Error EosVoiceChatPtr=nullptr")
1872 Иначе
1874   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnUpdateParticipantVolumeStatic Error CallbackInfo=nullptr")
```

<a id="sym-561364"></a>

## FEOSVoiceChatUser::OnUpdateParticipantVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1878 · function

```
void FEOSVoiceChatUser::OnUpdateParticipantVolume(const EOS_RTCAudio_UpdateParticipantVolumeCallbackInfo * CallbackInfo)
```

AST · строки 1878–1904

```
1880 Вызывает check(IsInitialized())
1882 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1883 Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
1884 Объявляет — const EOS_EResult& ResultCode = CallbackInfo->ResultCode;
1886 Если (ResultCode == EOS_EResult::EOS_Success)
1888   Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnUpdateParticipantVolume ChannelName=[%s] PlayerName=[%s] Success"), *ChannelName, *PlayerName)
1889   Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
1890   Если (FChannelParticipant* ChannelParticipant = ChannelSession.Participants.Find(PlayerName))
1892     Объявляет — const FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
1893     Вызывает OnVoiceChatPlayerVolumeUpdatedDelegate.Broadcast(ChannelSession.ChannelName, ChannelParticipant->PlayerName, GlobalParticipant.Volume)
1895   Иначе
1897     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateParticipantVolume ChannelName=[%s] PlayerName=[%s] failed to find player in channel."), *ChannelName, *PlayerName)
1900 Иначе
1902   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateParticipantVolume ChannelName=[%s] PlayerName=[%s] failed error=[%s]"), *ChannelName, *PlayerName, *LexToString(ResultCode))
```

<a id="sym-561365"></a>

## FEOSVoiceChatUser::OnUpdateReceivingAudioStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1906 · function

```
void EOS_CALL FEOSVoiceChatUser::OnUpdateReceivingAudioStatic(const EOS_RTCAudio_UpdateReceivingCallbackInfo * CallbackInfo)
```

AST · строки 1906–1923

```
1908 Если (CallbackInfo)
1910   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
1912     Вызывает EosVoiceChatPtr->OnUpdateReceivingAudio(CallbackInfo)
1914   Иначе
1916     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnUpdateReceivingStatic Error EosVoiceChatPtr=nullptr")
1919 Иначе
1921   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnUpdateReceivingStatic Error CallbackInfo=nullptr")
```

<a id="sym-561366"></a>

## FEOSVoiceChatUser::OnUpdateReceivingAudio

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1925 · function

```
void FEOSVoiceChatUser::OnUpdateReceivingAudio(const EOS_RTCAudio_UpdateReceivingCallbackInfo * CallbackInfo)
```

AST · строки 1925–1956

```
1927 Вызывает check(IsInitialized())
1929 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1930 Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
1931 Объявляет — const EOS_EResult& ResultCode = CallbackInfo->ResultCode;
1933 Если (ResultCode == EOS_EResult::EOS_Success)
1935   Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnUpdateReceiving ChannelName=[%s] PlayerName=[%s] Success"), *ChannelName, *PlayerName)
1938   Если (!PlayerName.IsEmpty())
1940     Объявляет — FChannelSession& ChannelSession = GetChannelSession(ChannelName);
1941     Если (FChannelParticipant* ChannelParticipant = ChannelSession.Participants.Find(PlayerName))
1943       Объявляет — const FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
1944       Вызывает OnVoiceChatPlayerMuteUpdatedDelegate.Broadcast(ChannelSession.ChannelName, ChannelParticipant->PlayerName, GlobalParticipant.bAudioMuted)
1946     Иначе
1948       Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateReceiving ChannelName=[%s] PlayerName=[%s] failed to find player in channel."), *ChannelName, *PlayerName)
1952 Иначе
1954   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateReceiving ChannelName=[%s] PlayerName=[%s] failed error=[%s]"), *ChannelName, *PlayerName, *LexToString(ResultCode))
```

<a id="sym-561367"></a>

## FEOSVoiceChatUser::OnUpdateSendingAudio

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 1958 · function

```
void FEOSVoiceChatUser::OnUpdateSendingAudio(const EOS_RTCAudio_UpdateSendingCallbackInfo * CallbackInfo)
```

AST · строки 1958–2002

```
1960 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
1961 Объявляет — const bool bAudioEnabled = CallbackInfo->AudioStatus == EOS_ERTCAudioStatus::EOS_RTCAS_Enabled;
1963 Если (CallbackInfo->ResultCode == EOS_EResult::EOS_Success)
1965   Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnUpdateSending ChannelName=[%s] Success"), *ChannelName)
1967   Если (IsLoggedIn())
1969     Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
1971       Если (bAudioEnabled != ChannelSession->ActiveSendingState.bAudioEnabled)
1973         Записывает в ChannelSession->ActiveSendingState.bAudioEnabled значение bAudioEnabled
1975         Если (FChannelParticipant* LocalChannelParticipant = ChannelSession->Participants.Find(ChannelSession->PlayerName))
1978           Если (LocalChannelParticipant->bTalking)
1980             Объявляет — FGlobalParticipant& LocalGlobalParticipant = GetGlobalParticipant(LocalChannelParticipant->PlayerName);
1981             Записывает в LocalGlobalParticipant.bTalking значение bAudioEnabled
1982             Вызывает OnVoiceChatPlayerTalkingUpdatedDelegate.Broadcast(ChannelSession->ChannelName, ChannelSession->PlayerName, LocalGlobalParticipant.bTalking)
1985         Иначе
1988           Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("OnUpdateSending ChannelName=[%s] PlayerName=[%s] not found"), *ChannelName, *ChannelSession->PlayerName)
1992     Иначе
1994       Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateSending ChannelName=[%s] not found"), *ChannelName)
1998 Иначе
2000   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnUpdateSending ChannelName=[%s] failed error=[%s]"), *ChannelName, *LexToString(CallbackInfo->ResultCode))
```

<a id="sym-561368"></a>

## FEOSVoiceChatUser::OnChannelDisconnectedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2004 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelDisconnectedStatic(const EOS_RTC_DisconnectedCallbackInfo * CallbackInfo)
```

AST · строки 2004–2021

```
2006 Если (CallbackInfo)
2008   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2010     Вызывает EosVoiceChatPtr->OnChannelDisconnected(CallbackInfo)
2012   Иначе
2014     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelDisconnectedStatic Error EosVoiceChatPtr=nullptr")
2017 Иначе
2019   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelDisconnectedStatic Error CallbackInfo=nullptr")
```

<a id="sym-561369"></a>

## FEOSVoiceChatUser::OnChannelDisconnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2023 · function

```
void FEOSVoiceChatUser::OnChannelDisconnected(const EOS_RTC_DisconnectedCallbackInfo * CallbackInfo)
```

AST · строки 2023–2049

```
2025 Объявляет — FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2026 Объявляет — FVoiceChatResult Result = ResultFromEOSResult(CallbackInfo->ResultCode);
2028 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnChannelDisconnected ChannelName=[%s] Result=[%s]"), *ChannelName, *LexToString(Result))
2030 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
2032   Если (ChannelSession->JoinState == EChannelJoinState::Leaving)
2034     Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("OnChannelDisconnected ChannelName=[%s] State=Leaving waiting for LeaveRoom callback"), *ChannelName)
2036   Иначе
2038     Записывает в ChannelSession->JoinState значение EChannelJoinState::NotJoined
2040     Вызывает OnVoiceChatChannelExitedDelegate.Broadcast(ChannelName, Result)
2042     Вызывает RemoveChannelSession(ChannelName)
2045 Иначе
2047   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelDisconnected ChannelName=[%s] not found"), *ChannelName)
```

<a id="sym-561370"></a>

## FEOSVoiceChatUser::OnLobbyChannelConnectionChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2051 · function

```
void EOS_CALL FEOSVoiceChatUser::OnLobbyChannelConnectionChangedStatic(const EOS_Lobby_RTCRoomConnectionChangedCallbackInfo * CallbackInfo)
```

AST · строки 2051–2068

```
2053 Если (CallbackInfo)
2055   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2057     Вызывает EosVoiceChatPtr->OnLobbyChannelConnectionChanged(CallbackInfo)
2059   Иначе
2061     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnLobbyChannelConnectionChangedStatic Error EosVoiceChatPtr=nullptr")
2064 Иначе
2066   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnLobbyChannelConnectionChangedStatic Error CallbackInfo=nullptr")
```

<a id="sym-561371"></a>

## FEOSVoiceChatUser::OnLobbyChannelConnectionChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2070 · function

```
void FEOSVoiceChatUser::OnLobbyChannelConnectionChanged(const EOS_Lobby_RTCRoomConnectionChangedCallbackInfo * CallbackInfo)
```

AST · строки 2070–2099

```
2072 Объявляет — const EOS_ProductUserId LocalUserId = CallbackInfo->LocalUserId;
2073 Объявляет — const FString LobbyId = UTF8_TO_TCHAR(CallbackInfo->LobbyId);
2074 Объявляет — const bool bIsConnected = CallbackInfo->bIsConnected == EOS_TRUE;
2075 Объявляет — const FVoiceChatResult Reason = ResultFromEOSResult(CallbackInfo->DisconnectReason);
2077 Если (LocalUserId != LoginSession.LocalUserProductUserId)
2079   Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnLobbyChannelConnectionChanged LocalUserId=[%s] LobbyId=[%s] bIsConnected=[%s] Reason=[%s] Skipping notification for other user"), *LexToString(LocalUserId), *LobbyId, *LexToString(bIsConnected), *LexToString(Reason))
2083 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnLobbyChannelConnectionChanged LobbyId=[%s] bIsConnected=[%s] Reason=[%s]"), *LobbyId, *LexToString(bIsConnected), *LexToString(Reason))
2085 Если (FString* ChannelName = LoginSession.LobbyIdToChannelName.Find(LobbyId))
2087   Объявляет — FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(*ChannelName);
2088   Если (ensure(ChannelSession))
2090     Записывает в ChannelSession->bLobbyChannelConnected значение bIsConnected
2095 Иначе
2097   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnLobbyChannelConnectionChanged LobbyId=[%s] not found"), *LobbyId)
```

<a id="sym-561372"></a>

## FEOSVoiceChatUser::OnChannelParticipantStatusChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2101 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelParticipantStatusChangedStatic(const EOS_RTC_ParticipantStatusChangedCallbackInfo * CallbackInfo)
```

AST · строки 2101–2118

```
2103 Если (CallbackInfo)
2105   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2107     Вызывает EosVoiceChatPtr->OnChannelParticipantStatusChanged(CallbackInfo)
2109   Иначе
2111     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelParticipantStatusChangedStatic Error EosVoiceChatPtr=nullptr")
2114 Иначе
2116   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelParticipantStatusChangedStatic Error CallbackInfo=nullptr")
```

<a id="sym-561373"></a>

## FEOSVoiceChatUser::OnChannelParticipantStatusChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2120 · function

```
void FEOSVoiceChatUser::OnChannelParticipantStatusChanged(const EOS_RTC_ParticipantStatusChangedCallbackInfo * CallbackInfo)
```

AST · строки 2120–2173

```
2122 Вызывает check(LoginSession.State == ELoginState::LoggedIn)
2124 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2125 Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
2127 Если (CallbackInfo->ParticipantStatus == EOS_ERTCParticipantStatus::EOS_RTCPS_Joined)
2129   Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
2131     Если (PlayerName != ChannelSession->PlayerName)
2133       Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("OnChannelParticipantJoined ChannelName=[%s] PlayerName=[%s]"), *ChannelName, *PlayerName)
2135       Объявляет — const FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
2136       Объявляет — FChannelParticipant& ChannelParticipant = ChannelSession->Participants.Add(PlayerName);
2137       Записывает в ChannelParticipant.PlayerName значение PlayerName
2139       Объявляет — TArray<FVoiceChatMetadataItem> Metadata;
2140       Цикл — for (uint32 i = 0; i < CallbackInfo->ParticipantMetadataCount; ++i)
2142         Объявляет — FString Key(UTF8_TO_TCHAR(CallbackInfo->ParticipantMetadata[i].Key));
2143         Объявляет — FString Value(UTF8_TO_TCHAR(CallbackInfo->ParticipantMetadata[i].Value));
2144         Вызывает Metadata.Emplace(FVoiceChatMetadataItem{ MoveTemp(Key), MoveTemp(Value) })
2147       Вызывает OnVoiceChatPlayerAddedDelegate.Broadcast(ChannelName, PlayerName)
2148       Вызывает FEOSVoiceChatDelegates::OnVoiceChatPlayerAddedMetadata.Broadcast(LoginSession.PlayerName, ChannelName, PlayerName, Metadata)
2150       Вызывает ApplyPlayerReceivingOptions(GlobalParticipant, *ChannelSession, ChannelParticipant)
2151       Вызывает ApplyPlayerBlock(GlobalParticipant, *ChannelSession, ChannelParticipant)
2154   Иначе
2156     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelParticipantJoined ChannelName=[%s] not found"), *ChannelName)
2159 Иначе
2161   Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("OnChannelParticipantLeft ChannelName=[%s] PlayerName=[%s]"), *ChannelName, *PlayerName)
2163   Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
2165     Вызывает ChannelSession->Participants.Remove(PlayerName)
2166     Вызывает OnVoiceChatPlayerRemovedDelegate.Broadcast(ChannelSession->ChannelName, PlayerName)
2168   Иначе
2170     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelParticipantLeft ChannelName=[%s] not found"), *ChannelName)
```

<a id="sym-561374"></a>

## FEOSVoiceChatUser::OnChannelParticipantAudioUpdatedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2175 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelParticipantAudioUpdatedStatic(const EOS_RTCAudio_ParticipantUpdatedCallbackInfo * CallbackInfo)
```

AST · строки 2175–2192

```
2177 Если (CallbackInfo)
2179   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2181     Вызывает EosVoiceChatPtr->OnChannelParticipantAudioUpdated(CallbackInfo)
2183   Иначе
2185     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelParticipantAudioUpdatedStatic Error EosVoiceChatPtr=nullptr")
2188 Иначе
2190   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelParticipantAudioUpdatedStatic Error CallbackInfo=nullptr")
```

<a id="sym-561375"></a>

## FEOSVoiceChatUser::OnChannelParticipantAudioUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2194 · function

```
void FEOSVoiceChatUser::OnChannelParticipantAudioUpdated(const EOS_RTCAudio_ParticipantUpdatedCallbackInfo * CallbackInfo)
```

AST · строки 2194–2240

```
2196 Вызывает check(LoginSession.State == ELoginState::LoggedIn)
2198 Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2199 Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
2201 Объявляет — const bool bTalking = CallbackInfo->bSpeaking == EOS_TRUE;
2202 Объявляет — const EOS_ERTCAudioStatus AudioStatus = CallbackInfo->AudioStatus;
2204 Если (FChannelSession* ChannelSession = LoginSession.ChannelSessions.Find(ChannelName))
2206   Если (FChannelParticipant* ChannelParticipant = ChannelSession->Participants.Find(PlayerName))
2208     Если (ChannelParticipant->bTalking != bTalking)
2210       Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnChannelParticipantAudioUpdated ChannelName=[%s] PlayerName=[%s] bTalking=[%s]"), *ChannelName, *PlayerName, *LexToString(bTalking))
2211       Записывает в ChannelParticipant->bTalking значение bTalking
2213       Объявляет — FGlobalParticipant& GlobalParticipant = GetGlobalParticipant(PlayerName);
2214       Объявляет — const bool bIsThisUser = PlayerName == ChannelSession->PlayerName;
2215       Если (!bIsThisUser // For the local user, the "Talking" state exposed via IVoiceChat is bTalking && bAudioEnabled. If bAudioEnabled == false there is no change. || ChannelSession->ActiveSendingState.bAudioEnabled)
2219         Записывает в GlobalParticipant.bTalking значение bTalking
2220         Вызывает OnVoiceChatPlayerTalkingUpdatedDelegate.Broadcast(ChannelSession->ChannelName, PlayerName, GlobalParticipant.bTalking)
2224     Если (!ChannelParticipant->AudioStatus.IsSet() || ChannelParticipant->AudioStatus.GetValue() != AudioStatus)
2226       Вызывает EOSVOICECHATUSER_LOG(VeryVerbose, TEXT("OnChannelParticipantAudioUpdated ChannelName=[%s] PlayerName=[%s] AudioStatus=[%s]"), *ChannelName, *PlayerName, *LexToString(AudioStatus))
2227       Вызывает ChannelParticipant->AudioStatus.Emplace(AudioStatus)
2228       Вызывает FEOSVoiceChatDelegates::OnAudioStatusChanged.Broadcast(LoginSession.PlayerName, ChannelSession->ChannelName, PlayerName, AudioStatus)
2231   Иначе
2233     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelParticipantAudioUpdated ChannelName=[%s] PlayerName=[%s] not found"), *ChannelName, *PlayerName)
2236 Иначе
2238   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelParticipantAudioUpdated ChannelName=[%s] not found"), *ChannelName)
```

<a id="sym-561376"></a>

## FEOSVoiceChatUser::OnChannelAudioBeforeSend

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2242 · function

```
void FEOSVoiceChatUser::OnChannelAudioBeforeSend(const EOS_RTCAudio_AudioBeforeSendCallbackInfo * CallbackInfo)
```

AST · строки 2242–2287

```
2244 Если (EOS_RTCAudio_AudioBuffer* Buffer = CallbackInfo->Buffer)
2246   Если (Buffer->Frames)
2248     Объявляет — TArrayView<const int16> Samples = MakeArrayView(Buffer->Frames, Buffer->FramesCount * Buffer->Channels);
2249     Объявляет — TArrayView<int16> WriteableSamples = MakeArrayView(Buffer->Frames, Buffer->FramesCount * Buffer->Channels);
2252     Объявляет — const bool bSpeaking = true;
2254     Если (bFakeAudioInput)
2256       Объявляет — static float Envelope = 0x7fff;
2257       Объявляет — static float freq = 440.0f;
2258       Цикл — for (uint32 FrameIndex = 0; FrameIndex < Buffer->FramesCount; FrameIndex++)
2260         Объявляет — float SineOutput = Envelope * FMath::Sin((2 * PI * freq * FrameIndex) / (float)Buffer->SampleRate);
2261         Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < Buffer->Channels; ChannelIndex++)
2263           Записывает в WriteableSamples[FrameIndex * Buffer->Channels + ChannelIndex] значение SineOutput
2268     Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2270     Объявляет — FScopeLock Lock(&BeforeCaptureAudioSentLock);
2273     Вызывает OnVoiceChatAfterCaptureAudioReadDelegate.Broadcast(ChannelName, WriteableSamples, Buffer->SampleRate, Buffer->Channels)
2275     Вызывает OnVoiceChatBeforeCaptureAudioSentDelegate.Broadcast(ChannelName, Samples, Buffer->SampleRate, Buffer->Channels, bSpeaking)
2278   Иначе
2280     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelAudioBeforeRender Error Frames=nullptr"))
2283 Иначе
2285   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelAudioBeforeRender Error Buffer=nullptr"))
```

<a id="sym-561377"></a>

## FEOSVoiceChatUser::OnChannelMixedAudioBeforeRenderStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2289 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelMixedAudioBeforeRenderStatic(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

AST · строки 2289–2306

```
2291 Если (CallbackInfo)
2293   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2295     Вызывает EosVoiceChatPtr->OnChannelMixedAudioBeforeRender(CallbackInfo)
2297   Иначе
2299     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelMixedAudioBeforeRenderStatic Error EosVoiceChatPtr=nullptr")
2302 Иначе
2304   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelMixedAudioBeforeRenderStatic Error CallbackInfo=nullptr")
```

<a id="sym-561378"></a>

## FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRenderStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2308 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRenderStatic(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

AST · строки 2308–2325

```
2310 Если (CallbackInfo)
2312   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2314     Вызывает EosVoiceChatPtr->OnChannelUnmixedAudioBeforeRender(CallbackInfo)
2316   Иначе
2318     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelUnmixedAudioBeforeRenderStatic Error EosVoiceChatPtr=nullptr")
2321 Иначе
2323   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelUnmixedAudioBeforeRenderStatic Error CallbackInfo=nullptr")
```

<a id="sym-561379"></a>

## FEOSVoiceChatUser::OnChannelMixedAudioBeforeRender

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2327 · function

```
void FEOSVoiceChatUser::OnChannelMixedAudioBeforeRender(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

AST · строки 2327–2352

```
2329 Если (EOS_RTCAudio_AudioBuffer* Buffer = CallbackInfo->Buffer)
2331   Если (Buffer->Frames)
2333     Объявляет — TArrayView<int16> Samples = MakeArrayView(Buffer->Frames, Buffer->FramesCount * Buffer->Channels);
2336     Объявляет — const bool bIsSilence = false;
2337     Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
2338     Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2340     Объявляет — FScopeLock Lock(&BeforeRecvMixedAudioRenderedLock);
2341     Вызывает OnVoiceChatBeforeRecvMixedAudioRenderedDelegate.Broadcast(Samples, Buffer->SampleRate, Buffer->Channels, bIsSilence, ChannelName, PlayerName)
2343   Иначе
2345     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelMixedAudioBeforeRender Error Frames=nullptr"))
2348 Иначе
2350   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelMixedAudioBeforeRender Error Buffer=nullptr"))
```

<a id="sym-561380"></a>

## FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRender

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2354 · function

```
void FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRender(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

AST · строки 2354–2379

```
2356 Если (EOS_RTCAudio_AudioBuffer* Buffer = CallbackInfo->Buffer)
2358   Если (Buffer->Frames)
2360     Объявляет — TArrayView<int16> Samples = MakeArrayView(Buffer->Frames, Buffer->FramesCount * Buffer->Channels);
2363     Объявляет — const bool bIsSilence = false;
2364     Объявляет — const FString PlayerName = LexToString(CallbackInfo->ParticipantId);
2365     Объявляет — const FString ChannelName = UTF8_TO_TCHAR(CallbackInfo->RoomName);
2367     Объявляет — FScopeLock Lock(&BeforeRecvUnmixedAudioRenderedLock);
2368     Вызывает OnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate.Broadcast(Samples, Buffer->SampleRate, Buffer->Channels, bIsSilence, ChannelName, PlayerName)
2370   Иначе
2372     Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelUnmixedAudioBeforeRender Error Frames=nullptr"))
2375 Иначе
2377   Вызывает EOSVOICECHATUSER_LOG(Warning, TEXT("OnChannelUnmixedAudioBeforeRender Error Buffer=nullptr"))
```

<a id="sym-561381"></a>

## FEOSVoiceChatUser::OnChannelAudioInputStateStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2381 · function

```
void EOS_CALL FEOSVoiceChatUser::OnChannelAudioInputStateStatic(const EOS_RTCAudio_AudioInputStateCallbackInfo * CallbackInfo)
```

AST · строки 2381–2398

```
2383 Если (CallbackInfo)
2385   Если (FEOSVoiceChatUser* EosVoiceChatPtr = static_cast<FEOSVoiceChatUser*>(CallbackInfo->ClientData))
2387     Вызывает EosVoiceChatPtr->OnChannelAudioInputState(CallbackInfo)
2389   Иначе
2391     Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelAudioInputStateStatic Error EosVoiceChatPtr=nullptr")
2394 Иначе
2396   Вызывает UE_LOGF(LogEOSVoiceChat, Warning, "OnChannelAudioInputStateStatic Error CallbackInfo=nullptr")
```

<a id="sym-561382"></a>

## FEOSVoiceChatUser::OnChannelAudioInputState

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2400 · function

```
void FEOSVoiceChatUser::OnChannelAudioInputState(const EOS_RTCAudio_AudioInputStateCallbackInfo * CallbackInfo)
```

AST · строки 2400–2405

```
2402 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnChannelAudioInputState ChannelName=[%s] State=[%s]"), UTF8_TO_TCHAR(CallbackInfo->RoomName), LexToString(CallbackInfo->Status))
2404 Вызывает FEOSVoiceChatDelegates::OnAudioInputDeviceStatusChanged.Broadcast(LoginSession.PlayerName, CallbackInfo->Status)
```

<a id="sym-561383"></a>

## FEOSVoiceChatUser::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2409 · function

```
bool FEOSVoiceChatUser::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST с фрагментами · строки 2409–2743

```
2411 Ветка препроцессора — #if !NO_LOGGING
2412   Операция — #define EOS_EXEC_LOG(Fmt, ...) Ar.CategorizedLogf(LogEOSVoiceChat.GetCategoryName(), ELogVerbosity::Log, Fmt, ##__VA_ARGS__)
2413   Ветка препроцессора — #else
2414     Операция — #define EOS_EXEC_LOG(Fmt, ...) #endif
2416     Если (FParse::Command(&Cmd, TEXT("INFO")))
2418       Если (IsInitialized())
2420         Вызывает EOS_EXEC_LOG(TEXT("    Input Devices: muted:%s volume:%.2f aec:%s"), *LexToString(GetAudioInputDeviceMuted()), GetAudioInputVolume(), *LexToString(AudioInputOptions.bPlatformAEC))
2421         Объявляет — const FVoiceChatDeviceInfo InputDevice = GetInputDeviceInfo();
2422         Объявляет — const FVoiceChatDeviceInfo DefaultInputDevice = GetDefaultInputDeviceInfo();
2423         Если (InputDevice == DefaultInputDevice)
2425           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Selected) (Default)"), *LexToString(DefaultInputDevice))
2427         Иначе
2429           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Selected)"), *LexToString(InputDevice))
2430           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Default)"), *LexToString(DefaultInputDevice))
2432         Перебор — for (const FVoiceChatDeviceInfo& Device : GetAvailableInputDeviceInfos())
2434           Если (Device != DefaultInputDevice && Device != InputDevice)
2436             Вызывает EOS_EXEC_LOG(TEXT("      [%s]"), *LexToString(Device))
2440         Вызывает EOS_EXEC_LOG(TEXT("    Output Devices: muted:%s volume:%.2f"), *LexToString(GetAudioOutputDeviceMuted()), GetAudioOutputVolume())
2441         Объявляет — const FVoiceChatDeviceInfo OutputDevice = GetOutputDeviceInfo();
2442         Объявляет — const FVoiceChatDeviceInfo DefaultOutputDevice = GetDefaultOutputDeviceInfo();
2443         Если (OutputDevice == DefaultOutputDevice)
2445           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Selected) (Default)"), *LexToString(DefaultOutputDevice))
2447         Иначе
2449           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Selected)"), *LexToString(OutputDevice))
2450           Вызывает EOS_EXEC_LOG(TEXT("      [%s] (Default)"), *LexToString(DefaultOutputDevice))
2452         Перебор — for (const FVoiceChatDeviceInfo& Device : GetAvailableOutputDeviceInfos())
2454           Если (Device != DefaultOutputDevice && Device != OutputDevice)
2456             Вызывает EOS_EXEC_LOG(TEXT("      [%s]"), *LexToString(Device))
2460         Если (IsConnected())
2462           Вызывает EOS_EXEC_LOG(TEXT("    Login Status: %s"), LexToString(LoginSession.State))
2463           Если (IsLoggedIn())
2465             Вызывает EOS_EXEC_LOG(TEXT("      PlayerName: %s"), *LoginSession.PlayerName)
2467             Объявляет — FString TransmitString;
2468             Выбор ветви — switch (GetTransmitMode())
2470               Ветка EVoiceChatTransmitMode::All
2471                 Записывает в TransmitString значение TEXT("ALL")
2472                 Выходит из ближайшего цикла или switch — break;
2473               Ветка EVoiceChatTransmitMode::None
2474                 Записывает в TransmitString значение TEXT("NONE")
2475                 Выходит из ближайшего цикла или switch — break;
2476               Ветка EVoiceChatTransmitMode::SpecificChannels
2477                 Записывает в TransmitString значение FString::Printf(TEXT("CHANNELS:[%s]"), *FString::Join(GetTransmitChannels(), TEXT(", ")))
2478                 Выходит из ближайшего цикла или switch — break;
2480             Вызывает EOS_EXEC_LOG(TEXT("    Channels: transmitting:%s"), *TransmitString)
2481             Перебор — for (const TPair<FString, FChannelSession>& ChannelSessionPair : LoginSession.ChannelSessions)
2483               Объявляет — const FString& ChannelName = ChannelSessionPair.Key;
2484               Объявляет — const FChannelSession& ChannelSession = ChannelSessionPair.Value;
2485               Вызывает EOS_EXEC_LOG(TEXT("      %s"), *ChannelName)
2486               Вызывает EOS_EXEC_LOG(TEXT("        PlayerName: %s"), *ChannelSession.PlayerName)
2487               Вызывает EOS_EXEC_LOG(TEXT("        Join Status: %s"), LexToString(ChannelSession.JoinState))
2488               Вызывает EOS_EXEC_LOG(TEXT("        bIsNotListeningDisabled: %s"), *LexToString(ChannelSession.bIsNotListening))
2489               Вызывает EOS_EXEC_LOG(TEXT("        bAudioEnabled: Desired:%s Actual:%s"), *LexToString(ChannelSession.DesiredSendingState.bAudioEnabled), *LexToString(ChannelSession.ActiveSendingState.bAudioEnabled))
2490               Вызывает EOS_EXEC_LOG(TEXT("        bIsLobby: %s"), *LexToString(ChannelSession.IsLobbySession()))
2491               Если (ChannelSession.IsLobbySession())
2493                 Вызывает EOS_EXEC_LOG(TEXT("          LobbyId: %s"), *ChannelSession.LobbyId)
2494                 Вызывает EOS_EXEC_LOG(TEXT("          bLobbyChannelConnected: %s"), *LexToString(ChannelSession.bLobbyChannelConnected))
2496               Вызывает EOS_EXEC_LOG(TEXT("        Participants:"))
2497               Перебор — for (const TPair<FString, FChannelParticipant>& ParticipantPair : ChannelSession.Participants)
2499                 Объявляет — const FString& ParticipantName = ParticipantPair.Key;
2500                 Объявляет — const FChannelParticipant& Participant = ParticipantPair.Value;
2501                 Вызывает EOS_EXEC_LOG(TEXT("          %s talking:%s bAudioDisabled:%s"), *ParticipantName, *LexToString(Participant.bTalking), *LexToString(Participant.bAudioDisabled))
2507       Возвращает true
2509     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2510       Объявляет — else if (FParse::Command(&Cmd, TEXT("INPUT")))
2512       Если (FParse::Command(&Cmd, TEXT("SETVOLUME")))
2514         Объявляет — FString Volume;
2515         Если (FParse::Value(Cmd, TEXT("Volume="), Volume))
2517           Вызывает SetAudioInputVolume(FCString::Atof(*Volume))
2518           Возвращает true
2521       Иначе
2521         Если (FParse::Command(&Cmd, TEXT("MUTE")))
2523           Вызывает SetAudioInputDeviceMuted(true)
2524           Возвращает true
2526         Иначе
2526           Если (FParse::Command(&Cmd, TEXT("UNMUTE")))
2528             Вызывает SetAudioInputDeviceMuted(false)
2529             Возвращает true
2531           Иначе
2531             Если (FParse::Command(&Cmd, TEXT("LISTDEVICES")))
2533               Вызывает EOS_EXEC_LOG(TEXT("Input Devices:"))
2534               Перебор — for (const FVoiceChatDeviceInfo& Device : GetAvailableInputDeviceInfos())
2536                 Вызывает EOS_EXEC_LOG(TEXT("  %s"), *LexToString(Device))
2538               Возвращает true
2540             Иначе
2540               Если (FParse::Command(&Cmd, TEXT("SETDEVICE")))
2542                 Объявляет — FString DeviceId;
2543                 Если (FParse::Value(Cmd, TEXT("DeviceId="), DeviceId))
2545                   Вызывает SetInputDeviceId(DeviceId)
2546                   Возвращает true
2549               Иначе
2549                 Если (FParse::Command(&Cmd, TEXT("SETDEFAULTDEVICE")))
2551                   Вызывает SetInputDeviceId(FString())
2552                   Возвращает true
2555       Объявляет — else if (FParse::Command(&Cmd, TEXT("OUTPUT")))
2557       Если (FParse::Command(&Cmd, TEXT("SETVOLUME")))
2559         Объявляет — FString Volume;
2560         Если (FParse::Value(Cmd, TEXT("Volume="), Volume))
2562           Вызывает SetAudioOutputVolume(FCString::Atof(*Volume))
2563           Возвращает true
2566       Иначе
2566         Если (FParse::Command(&Cmd, TEXT("MUTE")))
2568           Вызывает SetAudioOutputDeviceMuted(true)
2569           Возвращает true
2571         Иначе
2571           Если (FParse::Command(&Cmd, TEXT("UNMUTE")))
2573             Вызывает SetAudioOutputDeviceMuted(false)
2574             Возвращает true
2576           Иначе
2576             Если (FParse::Command(&Cmd, TEXT("LISTDEVICES")))
2578               Вызывает EOS_EXEC_LOG(TEXT("Output Devices:"))
2579               Перебор — for (const FVoiceChatDeviceInfo& Device : GetAvailableOutputDeviceInfos())
2581                 Вызывает EOS_EXEC_LOG(TEXT("  %s"), *LexToString(Device))
2583               Возвращает true
2585             Иначе
2585               Если (FParse::Command(&Cmd, TEXT("SETDEVICE")))
2587                 Объявляет — FString DeviceId;
2588                 Если (FParse::Value(Cmd, TEXT("DeviceId="), DeviceId))
2590                   Вызывает SetOutputDeviceId(DeviceId)
2591                   Возвращает true
2594               Иначе
2594                 Если (FParse::Command(&Cmd, TEXT("SETDEFAULTDEVICE")))
2596                   Вызывает SetOutputDeviceId(FString())
2597                   Возвращает true
2600       Объявляет — else if (FParse::Command(&Cmd, TEXT("LOGIN")))
2602       Объявляет — FString PlayerName;
2603       Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2605         Объявляет — FString Token = InsecureGetLoginToken(PlayerName);
2607         Объявляет — FPlatformUserId FirstUser = FPlatformMisc::GetPlatformUserForUserIndex(0);
2608         Вызывает Login(FirstUser, PlayerName, Token, FOnVoiceChatLoginCompleteDelegate::CreateLambda([this, &Ar](const FString& LoggedInPlayerName, const FVoiceChatResult& Result) { EOSVOICECHATUSER_LOG(Display, TEXT("EOS LOGIN playername:%s result:%s"), *LoggedInPlayerName, *LexToString(Result)); }))
2612         Возвращает true
2615       Объявляет — else if (FParse::Command(&Cmd, TEXT("LOGOUT")))
2617       Вызывает Logout(FOnVoiceChatLogoutCompleteDelegate::CreateLambda([this, &Ar](const FString& PlayerName, const FVoiceChatResult& Result) { EOSVOICECHATUSER_LOG(Display, TEXT("EOS LOGOUT playername:%s result:%s"), *PlayerName, *LexToString(Result)); }))
2621       Возвращает true
2623       Объявляет — else if (FParse::Command(&Cmd, TEXT("CHANNEL")))
2625       Если (FParse::Command(&Cmd, TEXT("JOIN")))
2627         Объявляет — FString ChannelName;
2628         Если (FParse::Value(Cmd, TEXT("ChannelName="), ChannelName))
2630           Объявляет — FString ChannelTypeString;
2631           Объявляет — EVoiceChatChannelType ChannelType = EVoiceChatChannelType::NonPositional;
2632           Объявляет — TOptional<FVoiceChatChannel3dProperties> Channel3dProperties;
2633           Если (FParse::Value(Cmd, TEXT("ChannelType="), ChannelTypeString))
2635             Если (ChannelTypeString.Compare(TEXT("POSITIONAL"), ESearchCase::IgnoreCase) == 0)
2637               Записывает в ChannelType значение EVoiceChatChannelType::Positional
2639             Иначе
2639               Если (ChannelTypeString.Compare(TEXT("ECHO"), ESearchCase::IgnoreCase) == 0)
2641                 Записывает в ChannelType значение EVoiceChatChannelType::Echo
2645           Объявляет — FString Token = InsecureGetJoinToken(ChannelName, ChannelType, Channel3dProperties);
2647           Вызывает JoinChannel(ChannelName, Token, ChannelType, FOnVoiceChatChannelJoinCompleteDelegate::CreateLambda([this, &Ar](const FString& JoinedChannelName, const FVoiceChatResult& Result) { EOSVOICECHATUSER_LOG(Display, TEXT("EOS CHANNEL JOIN channelname:%s result:%s"), *JoinedChannelName, *LexToString(Result)); }), Channel3dProperties)
2651           Возвращает true
2654       Иначе
2654         Если (FParse::Command(&Cmd, TEXT("LEAVE")))
2656           Объявляет — FString ChannelName;
2657           Если (FParse::Value(Cmd, TEXT("ChannelName="), ChannelName))
2659             Вызывает LeaveChannel(ChannelName, FOnVoiceChatChannelLeaveCompleteDelegate::CreateLambda([this, &Ar](const FString& LeftChannelName, const FVoiceChatResult& Result) { EOSVOICECHATUSER_LOG(Display, TEXT("EOS CHANNEL LEAVE channelname:%s result:%s"), *LeftChannelName, *LexToString(Result)); }))
2663             Возвращает true
2666         Иначе
2666           Если (FParse::Command(&Cmd, TEXT("TRANSMIT")))
2668             Объявляет — FString ChannelName;
2669             Если (FParse::Value(Cmd, TEXT("ChannelName="), ChannelName))
2671               Вызывает TransmitToSpecificChannels({ ChannelName })
2672               Возвращает true
2675           Иначе
2675             Если (FParse::Command(&Cmd, TEXT("TRANSMITALL")))
2677               Вызывает TransmitToAllChannels()
2678               Возвращает true
2680             Иначе
2680               Если (FParse::Command(&Cmd, TEXT("TRANSMITNONE")))
2682                 Вызывает TransmitToNoChannels()
2683                 Возвращает true
2686       Объявляет — else if (FParse::Command(&Cmd, TEXT("PLAYER")))
2688       Если (FParse::Command(&Cmd, TEXT("MUTE")))
2690         Объявляет — FString PlayerName;
2691         Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2693           Вызывает SetPlayerMuted(PlayerName, true)
2694           Возвращает true
2697       Иначе
2697         Если (FParse::Command(&Cmd, TEXT("UNMUTE")))
2699           Объявляет — FString PlayerName;
2700           Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2702             Вызывает SetPlayerMuted(PlayerName, false)
2703             Возвращает true
2706         Иначе
2706           Если (FParse::Command(&Cmd, TEXT("SETVOLUME")))
2708             Объявляет — FString PlayerName;
2709             Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2711               Объявляет — FString Volume;
2712               Если (FParse::Value(Cmd, TEXT("Volume="), Volume))
2714                 Вызывает SetPlayerVolume(PlayerName, FCString::Atof(*Volume))
2715                 Возвращает true
2719           Иначе
2719             Если (FParse::Command(&Cmd, TEXT("BLOCK")))
2721               Объявляет — FString PlayerName;
2722               Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2724                 Вызывает BlockPlayers({ PlayerName })
2725                 Возвращает true
2728             Иначе
2728               Если (FParse::Command(&Cmd, TEXT("UNBLOCK")))
2730                 Объявляет — FString PlayerName;
2731                 Если (FParse::Value(Cmd, TEXT("PlayerName="), PlayerName))
2733                   Вызывает UnblockPlayers({ PlayerName })
2734                   Возвращает true
2740     Операция — #undef EOS_EXEC_LOG
2742     Возвращает false
```

<a id="sym-561384"></a>

## FEOSVoiceChatUser::Exec::__anond02c741e0502

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2609 · function

```
FEOSVoiceChatUser::Exec::__anond02c741e0502(const FString& LoggedInPlayerName, const FVoiceChatResult& Result)
```

Лямбда AST · строки 2609–2611

```
2608 Захват лямбды — [this, &Ar]
2610 Вызывает EOSVOICECHATUSER_LOG(Display, TEXT("EOS LOGIN playername:%s result:%s"), *LoggedInPlayerName, *LexToString(Result))
```

<a id="sym-561385"></a>

## FEOSVoiceChatUser::Exec::__anond02c741e0602

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2618 · function

```
FEOSVoiceChatUser::Exec::__anond02c741e0602(const FString& PlayerName, const FVoiceChatResult& Result)
```

Лямбда AST · строки 2618–2620

```
2617 Захват лямбды — [this, &Ar]
2619 Вызывает EOSVOICECHATUSER_LOG(Display, TEXT("EOS LOGOUT playername:%s result:%s"), *PlayerName, *LexToString(Result))
```

<a id="sym-561386"></a>

## FEOSVoiceChatUser::Exec::__anond02c741e0702

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2648 · function

```
FEOSVoiceChatUser::Exec::__anond02c741e0702(const FString& JoinedChannelName, const FVoiceChatResult& Result)
```

Лямбда AST · строки 2648–2650

```
2647 Захват лямбды — [this, &Ar]
2649 Вызывает EOSVOICECHATUSER_LOG(Display, TEXT("EOS CHANNEL JOIN channelname:%s result:%s"), *JoinedChannelName, *LexToString(Result))
```

<a id="sym-561387"></a>

## FEOSVoiceChatUser::Exec::__anond02c741e0802

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2660 · function

```
FEOSVoiceChatUser::Exec::__anond02c741e0802(const FString& LeftChannelName, const FVoiceChatResult& Result)
```

Лямбда AST · строки 2660–2662

```
2659 Захват лямбды — [this, &Ar]
2661 Вызывает EOSVOICECHATUSER_LOG(Display, TEXT("EOS CHANNEL LEAVE channelname:%s result:%s"), *LeftChannelName, *LexToString(Result))
```

<a id="sym-561388"></a>

## FEOSVoiceChatUser::FChannelSession::~FChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2745 · function

```
FEOSVoiceChatUser::FChannelSession::~FChannelSession()
```

Границы Ctags · строки 2745–2754

```
2747 Вызывает check(OnChannelDisconnectedNotificationId == EOS_INVALID_NOTIFICATIONID)
2748 Вызывает check(OnParticipantStatusChangedNotificationId == EOS_INVALID_NOTIFICATIONID)
2749 Вызывает check(OnParticipantAudioUpdatedNotificationId == EOS_INVALID_NOTIFICATIONID)
2750 Вызывает check(OnAudioBeforeSendNotificationId == EOS_INVALID_NOTIFICATIONID)
2751 Вызывает check(OnMixedAudioBeforeRenderNotificationId == EOS_INVALID_NOTIFICATIONID)
2752 Вызывает check(OnUnmixedAudioBeforeRenderNotificationId == EOS_INVALID_NOTIFICATIONID)
2753 Вызывает check(OnAudioInputStateNotificationId == EOS_INVALID_NOTIFICATIONID)
```

<a id="sym-561389"></a>

## FEOSVoiceChatUser::FChannelSession::IsLocalUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2756 · function

```
bool FEOSVoiceChatUser::FChannelSession::IsLocalUser(const FChannelParticipant & Participant)
```

Результат определяет оператор == для левого операнда PlayerName и правого операнда Participant.PlayerName.

Границы Ctags · строки 2756–2759

```
2758 Возвращает PlayerName == Participant.PlayerName
```

<a id="sym-561390"></a>

## FEOSVoiceChatUser::FChannelSession::IsLobbySession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2761 · function

```
bool FEOSVoiceChatUser::FChannelSession::IsLobbySession() const
```

Границы Ctags · строки 2761–2764

```
2763 Возвращает !LobbyId.IsEmpty()
```

<a id="sym-561391"></a>

## FEOSVoiceChatUser::FLoginSession::~FLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2766 · function

```
FEOSVoiceChatUser::FLoginSession::~FLoginSession()
```

Передаёт управление check с аргументами OnLobbyChannelConnectionChangedNotificationId == EOS_INVALID_NOTIFICATIONID. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2766–2769

```
2768 Вызывает check(OnLobbyChannelConnectionChangedNotificationId == EOS_INVALID_NOTIFICATIONID)
```

<a id="sym-561392"></a>

## LexToString

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2771 · function

```
const TCHAR * LexToString(FEOSVoiceChatUser::ELoginState State)
```

AST · строки 2771–2783

```
2773 Выбор ветви — switch (State)
2775   Ветка FEOSVoiceChatUser::ELoginState::LoggedOut
2775     Возвращает TEXT("LoggedOut")
2776   Ветка FEOSVoiceChatUser::ELoginState::LoggingOut
2776     Возвращает TEXT("LoggingOut")
2777   Ветка FEOSVoiceChatUser::ELoginState::LoggingIn
2777     Возвращает TEXT("LoggingIn")
2778   Ветка FEOSVoiceChatUser::ELoginState::LoggedIn
2778     Возвращает TEXT("LoggedIn")
2779   Ветка default
2780     Вызывает checkNoEntry()
2781     Возвращает TEXT("Unknown")
```

<a id="sym-561393"></a>

## LexToString

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/EOSVoiceChatUser.cpp, строка 2785 · function

```
const TCHAR * LexToString(FEOSVoiceChatUser::EChannelJoinState State)
```

AST · строки 2785–2797

```
2787 Выбор ветви — switch (State)
2789   Ветка FEOSVoiceChatUser::EChannelJoinState::NotJoined
2789     Возвращает TEXT("NotJoined")
2790   Ветка FEOSVoiceChatUser::EChannelJoinState::Leaving
2790     Возвращает TEXT("Leaving")
2791   Ветка FEOSVoiceChatUser::EChannelJoinState::Joining
2791     Возвращает TEXT("Joining")
2792   Ветка FEOSVoiceChatUser::EChannelJoinState::Joined
2792     Возвращает TEXT("Joined")
2793   Ветка default
2794     Вызывает checkNoEntry()
2795     Возвращает TEXT("Unknown")
```

<a id="sym-561394"></a>

## FIOSEOSVoiceChat::FIOSEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 13 · function

```
FIOSEOSVoiceChat::FIOSEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

AST · строки 13–16

```
14 Инициализирует — : FEOSVoiceChat(InSDKManager)
15 Пустое тело функции.
```

<a id="sym-561395"></a>

## FIOSEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 18 · function

```
void FIOSEOSVoiceChat::Initialize(const FOnVoiceChatInitializeCompleteDelegate & Delegate)
```

AST · строки 18–39

```
20 Вызывает FEOSVoiceChat::Initialize(FOnVoiceChatInitializeCompleteDelegate::CreateLambda([this, Delegate](const FVoiceChatResult& Result) { if (Result.IsSuccess()) { GConfig->GetBool(TEXT("EOSVoiceChat"), TEXT("bEnableHardwareAEC"), bEnableHardwareAEC, GEngineIni); GConfig->GetBool(TEXT("EOSVoiceChat"), TEXT("bEnableBluetoothMicrophone"), bEnableBluetoothMicrophone, GEngineIni); if (!ApplicationDidEnterForegroundHandle.IsValid()) { ApplicationDidEnterForegroundHandle = FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground); } if (!AudioRouteChangedHandle.IsValid()) { AudioRouteChangedHandle = FCoreDelegates::AudioRouteChangedDelegate.AddRaw(this, &FIOSEOSVoiceChat::HandleAudioRouteChanged); } } Delegate.ExecuteIfBound(Result); }))
```

<a id="sym-561396"></a>

## FIOSEOSVoiceChat::Initialize::__anonb833d9040102

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 21 · function

```
FIOSEOSVoiceChat::Initialize::__anonb833d9040102(const FVoiceChatResult& Result)
```

Лямбда AST · строки 21–38

```
20 Захват лямбды — [this, Delegate]
22 Если (Result.IsSuccess())
24   Вызывает GConfig->GetBool(TEXT("EOSVoiceChat"), TEXT("bEnableHardwareAEC"), bEnableHardwareAEC, GEngineIni)
25   Вызывает GConfig->GetBool(TEXT("EOSVoiceChat"), TEXT("bEnableBluetoothMicrophone"), bEnableBluetoothMicrophone, GEngineIni)
27   Если (!ApplicationDidEnterForegroundHandle.IsValid())
29     Записывает в ApplicationDidEnterForegroundHandle значение FCoreDelegates::ApplicationHasReactivatedDelegate.AddRaw(this, &FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground)
31   Если (!AudioRouteChangedHandle.IsValid())
33     Записывает в AudioRouteChangedHandle значение FCoreDelegates::AudioRouteChangedDelegate.AddRaw(this, &FIOSEOSVoiceChat::HandleAudioRouteChanged)
37 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-561397"></a>

## FIOSEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 41 · function

```
void FIOSEOSVoiceChat::Uninitialize(const FOnVoiceChatUninitializeCompleteDelegate & Delegate)
```

AST · строки 41–66

```
43 Если (ApplicationDidEnterForegroundHandle.IsValid())
45   Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.Remove(ApplicationDidEnterForegroundHandle)
46   Вызывает ApplicationDidEnterForegroundHandle.Reset()
48 Если (AudioRouteChangedHandle.IsValid())
50   Вызывает FCoreDelegates::AudioRouteChangedDelegate.Remove(AudioRouteChangedHandle)
51   Вызывает AudioRouteChangedHandle.Reset()
54 Вызывает FEOSVoiceChat::Uninitialize(FOnVoiceChatUninitializeCompleteDelegate::CreateLambda([this, Delegate](const FVoiceChatResult& Result) { if (Result.IsSuccess()) { while (VoiceChatEnableCount > 0) { EnableVoiceChat(false); } } Delegate.ExecuteIfBound(Result); }))
```

<a id="sym-561398"></a>

## FIOSEOSVoiceChat::Uninitialize::__anonb833d9040202

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 55 · function

```
FIOSEOSVoiceChat::Uninitialize::__anonb833d9040202(const FVoiceChatResult& Result)
```

Лямбда AST · строки 55–65

```
54 Захват лямбды — [this, Delegate]
56 Если (Result.IsSuccess())
58   Цикл с условием — while (VoiceChatEnableCount > 0)
60     Вызывает EnableVoiceChat(false)
64 Вызывает Delegate.ExecuteIfBound(Result)
```

<a id="sym-561399"></a>

## FIOSEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 68 · function

```
IVoiceChatUser * FIOSEOSVoiceChat::CreateUser()
```

AST · строки 68–72

```
70 Объявляет — const FEOSVoiceChatUserRef& User = VoiceChatUsers.Emplace_GetRef(MakeShared<FIOSEOSVoiceChatUser, ESPMode::ThreadSafe>(*this));
71 Возвращает &User.Get()
```

<a id="sym-561400"></a>

## FIOSEOSVoiceChat::IsHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 74 · function

```
bool FIOSEOSVoiceChat::IsHardwareAECEnabled() const
```

Возвращает результат OverrideEnableHardwareAEC.Get с аргументами bEnableHardwareAEC. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает OverrideEnableHardwareAEC.Get(bEnableHardwareAEC)
```

<a id="sym-561401"></a>

## FIOSEOSVoiceChat::SetHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 79 · function

```
void FIOSEOSVoiceChat::SetHardwareAECEnabled(bool bEnabled)
```

AST · строки 79–83

```
81 Записывает в OverrideEnableHardwareAEC значение bEnabled
82 Вызывает UpdateVoiceChatSettings()
```

<a id="sym-561402"></a>

## FIOSEOSVoiceChat::IsBluetoothMicrophoneEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 85 · function

```
bool FIOSEOSVoiceChat::IsBluetoothMicrophoneEnabled() const
```

Возвращает результат OverrideEnableBluetoothMicrophone.Get с аргументами bEnableBluetoothMicrophone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает OverrideEnableBluetoothMicrophone.Get(bEnableBluetoothMicrophone)
```

<a id="sym-561403"></a>

## FIOSEOSVoiceChat::SetBluetoothMicrophoneEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 90 · function

```
void FIOSEOSVoiceChat::SetBluetoothMicrophoneEnabled(bool bEnabled)
```

AST · строки 90–94

```
92 Записывает в OverrideEnableBluetoothMicrophone значение bEnabled
93 Вызывает UpdateVoiceChatSettings()
```

<a id="sym-561404"></a>

## FIOSEOSVoiceChat::EnableVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 96 · function

```
void FIOSEOSVoiceChat::EnableVoiceChat(bool bEnable)
```

AST с фрагментами · строки 96–124

```
98 Если (bEnable)
100   Операция — ++VoiceChatEnableCount
101   Если (VoiceChatEnableCount == 1)
103     Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Playback Active:true];
104     Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Record Active:true];
106     Объявляет — const bool bEnableAEC = IsHardwareAECEnabled() && IsUsingBuiltInSpeaker();
107     Вызывает SendAECSettingToUsers(bEnableAEC)
110 Иначе
112   Если (ensureMsgf(VoiceChatEnableCount > 0, TEXT("Attempted to disable voice chat when it was already disabled")))
114     Операция — --VoiceChatEnableCount
115     Если (VoiceChatEnableCount == 0)
117       Вызывает SendAECSettingToUsers(false)
119       Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Record Active:false];
120       Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::Playback Active:false];
```

<a id="sym-561405"></a>

## FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 126 · function

```
void FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground()
```

AST · строки 126–132

```
128 Вызывает EOSVOICECHATUSER_LOG(Log, TEXT("OnApplicationHasEnteredForegoundDelegate"))
131 Вызывает UpdateVoiceChatSettings()
```

<a id="sym-561406"></a>

## FIOSEOSVoiceChat::HandleAudioRouteChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 134 · function

```
void FIOSEOSVoiceChat::HandleAudioRouteChanged(bool)
```

AST · строки 134–138

```
136 Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("Audio route changed"))
137 Вызывает UpdateVoiceChatSettings()
```

<a id="sym-561407"></a>

## FIOSEOSVoiceChat::UpdateVoiceChatSettings

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 140 · function

```
void FIOSEOSVoiceChat::UpdateVoiceChatSettings()
```

AST с фрагментами · строки 140–161

```
142 Если (bBluetoothMicrophoneFeatureEnabled != IsBluetoothMicrophoneEnabled())
144   Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::BluetoothMicrophone Active:IsBluetoothMicrophoneEnabled()];
145   Записывает в bBluetoothMicrophoneFeatureEnabled значение IsBluetoothMicrophoneEnabled()
148 Объявляет — const bool bEnableAEC = IsHardwareAECEnabled() && IsUsingBuiltInSpeaker();
150 Если (bVoiceChatModeEnabled != bEnableAEC)
152   Операция — [[IOSAppDelegate GetDelegate] SetFeature:EAudioFeature::VoiceChat Active:bEnableAEC];
153   Записывает в bVoiceChatModeEnabled значение bEnableAEC
156 Если (VoiceChatEnableCount > 0)
158   Вызывает EOSVOICECHATUSER_LOG(Verbose, TEXT("%s AEC"), bEnableAEC ? TEXT("Enabling") : TEXT("Disabling"))
159   Вызывает SendAECSettingToUsers(bEnableAEC)
```

<a id="sym-561408"></a>

## FIOSEOSVoiceChat::IsUsingBuiltInSpeaker

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 163 · function

```
bool FIOSEOSVoiceChat::IsUsingBuiltInSpeaker()
```

AST с фрагментами · строки 163–178

```
165 Если (AVAudioSessionRouteDescription* CurrentRoute = [[AVAudioSession sharedInstance] currentRoute]) { for (AVAudioSessionPortDescription* Port in[CurrentRoute outputs]) { if ([[Port portType] isEqualToString:AVAudioSessionPortBuiltInReceiver] || [[Port portType] isEqualToString:AVAudioSessionPortBuiltInSpeaker]) { return true; } } }
177   Возвращает false
```

<a id="sym-561409"></a>

## FIOSEOSVoiceChat::SendAECSettingToUsers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.cpp, строка 180 · function

```
void FIOSEOSVoiceChat::SendAECSettingToUsers(bool bEnableAEC)
```

AST · строки 180–193

```
182 Если (SingleUserVoiceChatUser)
184   Вызывает static_cast<FIOSEOSVoiceChatUser*>(SingleUserVoiceChatUser)->SetHardwareAECEnabled(bEnableAEC)
186 Иначе
188   Перебор — for (const FEOSVoiceChatUserRef& VoiceChatUser : VoiceChatUsers)
190     Вызывает StaticCastSharedRef<FIOSEOSVoiceChatUser>(VoiceChatUser)->SetHardwareAECEnabled(bEnableAEC)
```

<a id="sym-561410"></a>

## FIOSEOSVoiceChat::FIOSEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 12 · prototype

```
FIOSEOSVoiceChat::FIOSEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

[Разбор связанной реализации](symbols-0562.md#sym-561394)

<a id="sym-561411"></a>

## FIOSEOSVoiceChat::~FIOSEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 13 · prototype

```
FIOSEOSVoiceChat::~FIOSEOSVoiceChat()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561412"></a>

## FIOSEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 16 · prototype

```
void FIOSEOSVoiceChat::Initialize(const FOnVoiceChatInitializeCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561395)

Комментарий исходника

```
~Begin IVoiceChat Interface
```

<a id="sym-561413"></a>

## FIOSEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 17 · prototype

```
void FIOSEOSVoiceChat::Uninitialize(const FOnVoiceChatUninitializeCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561397)

<a id="sym-561414"></a>

## FIOSEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 18 · prototype

```
IVoiceChatUser * FIOSEOSVoiceChat::CreateUser()
```

[Разбор связанной реализации](symbols-0562.md#sym-561399)

<a id="sym-561415"></a>

## FIOSEOSVoiceChat::IsHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 21 · prototype

```
bool FIOSEOSVoiceChat::IsHardwareAECEnabled() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561400)

<a id="sym-561416"></a>

## FIOSEOSVoiceChat::SetHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 22 · prototype

```
void FIOSEOSVoiceChat::SetHardwareAECEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0562.md#sym-561401)

<a id="sym-561417"></a>

## FIOSEOSVoiceChat::IsBluetoothMicrophoneEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 23 · prototype

```
bool FIOSEOSVoiceChat::IsBluetoothMicrophoneEnabled() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561402)

<a id="sym-561418"></a>

## FIOSEOSVoiceChat::SetBluetoothMicrophoneEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 24 · prototype

```
void FIOSEOSVoiceChat::SetBluetoothMicrophoneEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0562.md#sym-561403)

<a id="sym-561419"></a>

## FIOSEOSVoiceChat::EnableVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 25 · prototype

```
void FIOSEOSVoiceChat::EnableVoiceChat(bool bEnable)
```

[Разбор связанной реализации](symbols-0562.md#sym-561404)

<a id="sym-561420"></a>

## FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 42 · prototype

```
void FIOSEOSVoiceChat::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0562.md#sym-561405)

<a id="sym-561421"></a>

## FIOSEOSVoiceChat::HandleAudioRouteChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 43 · prototype

```
void FIOSEOSVoiceChat::HandleAudioRouteChanged(bool)
```

[Разбор связанной реализации](symbols-0562.md#sym-561406)

<a id="sym-561422"></a>

## FIOSEOSVoiceChat::UpdateVoiceChatSettings

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 45 · prototype

```
void FIOSEOSVoiceChat::UpdateVoiceChatSettings()
```

[Разбор связанной реализации](symbols-0562.md#sym-561407)

<a id="sym-561423"></a>

## FIOSEOSVoiceChat::IsUsingBuiltInSpeaker

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 46 · prototype

```
bool FIOSEOSVoiceChat::IsUsingBuiltInSpeaker()
```

[Разбор связанной реализации](symbols-0562.md#sym-561408)

<a id="sym-561424"></a>

## FIOSEOSVoiceChat::SendAECSettingToUsers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChat.h, строка 47 · prototype

```
void FIOSEOSVoiceChat::SendAECSettingToUsers(bool bEnableAEC)
```

[Разбор связанной реализации](symbols-0562.md#sym-561409)

<a id="sym-561425"></a>

## FIOSEOSVoiceChatUser::FIOSEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 7 · function

```
FIOSEOSVoiceChatUser::FIOSEOSVoiceChatUser(FEOSVoiceChat & InEOSVoiceChat)
```

AST · строки 7–11

```
8 Инициализирует — : FEOSVoiceChatUser(InEOSVoiceChat)
10 Вызывает OnVoiceChatChannelExited().AddRaw(this, &FIOSEOSVoiceChatUser::HandleVoiceChatChannelExited)
```

<a id="sym-561426"></a>

## FIOSEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 13 · function

```
void FIOSEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

AST · строки 13–27

```
15 Если (Name == TEXT("HardwareAEC"))
17   Вызывает GetIOSVoiceChat().SetHardwareAECEnabled(FCString::ToBool(*Value))
19 Иначе
19   Если (Name == TEXT("BluetoothMicrophone"))
21     Вызывает GetIOSVoiceChat().SetBluetoothMicrophoneEnabled(FCString::ToBool(*Value))
23   Иначе
25     Вызывает FEOSVoiceChatUser::SetSetting(Name, Value)
```

<a id="sym-561427"></a>

## FIOSEOSVoiceChatUser::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 29 · function

```
void FIOSEOSVoiceChatUser::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

AST · строки 29–44

```
31 Вызывает GetIOSVoiceChat().EnableVoiceChat(true)
33 Объявляет — FOnVoiceChatChannelJoinCompleteDelegate DelegateWrapper = FOnVoiceChatChannelJoinCompleteDelegate::CreateLambda( [this, Delegate](const FString& ChannelName, const FVoiceChatResult& Result) { if (!Result.IsSuccess()) { GetIOSVoiceChat().EnableVoiceChat(false); } Delegate.ExecuteIfBound(ChannelName, Result); });
43 Вызывает FEOSVoiceChatUser::JoinChannel(ChannelName, ChannelCredentials, ChannelType, DelegateWrapper, Channel3dProperties)
```

<a id="sym-561428"></a>

## FIOSEOSVoiceChatUser::JoinChannel::__anona50254e30102

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 35 · function

```
FIOSEOSVoiceChatUser::JoinChannel::__anona50254e30102(const FString& ChannelName, const FVoiceChatResult& Result)
```

Лямбда AST · строки 35–41

```
34 Захват лямбды — [this, Delegate]
36 Если (!Result.IsSuccess())
38   Вызывает GetIOSVoiceChat().EnableVoiceChat(false)
40 Вызывает Delegate.ExecuteIfBound(ChannelName, Result)
```

<a id="sym-561429"></a>

## FIOSEOSVoiceChatUser::GetIOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 46 · function

```
FIOSEOSVoiceChat & FIOSEOSVoiceChatUser::GetIOSVoiceChat()
```

Границы Ctags · строки 46–49

```
48 Возвращает static_cast<FIOSEOSVoiceChat&>(EOSVoiceChat)
```

<a id="sym-561430"></a>

## FIOSEOSVoiceChatUser::HandleVoiceChatChannelExited

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.cpp, строка 51 · function

```
void FIOSEOSVoiceChatUser::HandleVoiceChatChannelExited(const FString & ChannelName,const FVoiceChatResult & Reason)
```

AST · строки 51–54

```
53 Вызывает GetIOSVoiceChat().EnableVoiceChat(false)
```

<a id="sym-561431"></a>

## FIOSEOSVoiceChatUser::FIOSEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 14 · prototype

```
FIOSEOSVoiceChatUser::FIOSEOSVoiceChatUser(FEOSVoiceChat & InEOSVoiceChat)
```

[Разбор связанной реализации](symbols-0562.md#sym-561425)

<a id="sym-561432"></a>

## FIOSEOSVoiceChatUser::~FIOSEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 15 · prototype

```
FIOSEOSVoiceChatUser::~FIOSEOSVoiceChatUser()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561433"></a>

## FIOSEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 18 · prototype

```
void FIOSEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561426)

Комментарий исходника

```
~Begin IVoiceChatUser
```

<a id="sym-561434"></a>

## FIOSEOSVoiceChatUser::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 19 · prototype

```
void FIOSEOSVoiceChatUser::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties)
```

[Разбор связанной реализации](symbols-0562.md#sym-561427)

<a id="sym-561435"></a>

## FIOSEOSVoiceChatUser::GetIOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 22 · prototype

```
FIOSEOSVoiceChat & FIOSEOSVoiceChatUser::GetIOSVoiceChat()
```

[Разбор связанной реализации](symbols-0562.md#sym-561429)

<a id="sym-561436"></a>

## FIOSEOSVoiceChatUser::HandleVoiceChatChannelExited

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/IOS/IOSEOSVoiceChatUser.h, строка 26 · prototype

```
void FIOSEOSVoiceChatUser::HandleVoiceChatChannelExited(const FString & ChannelName,const FVoiceChatResult & Reason)
```

[Разбор связанной реализации](symbols-0562.md#sym-561430)

<a id="sym-561437"></a>

## FWindowsEOSVoiceChat::FWindowsEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Windows/WindowsEOSVoiceChat.cpp, строка 11 · function

```
FWindowsEOSVoiceChat::FWindowsEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

AST · строки 11–14

```
12 Инициализирует — : FEOSVoiceChat(InSDKManager)
13 Пустое тело функции.
```

<a id="sym-561438"></a>

## FWindowsEOSVoiceChat::EOSPlatformCreate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Windows/WindowsEOSVoiceChat.cpp, строка 16 · function

```
IEOSPlatformHandlePtr FWindowsEOSVoiceChat::EOSPlatformCreate(EOS_Platform_Options & PlatformOptions)
```

AST · строки 16–29

```
18 Объявляет — const FString XAudioPath = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/ThirdParty/Windows/XAudio2_9/x64/xaudio2_9redist.dll")));
19 Объявляет — const FTCHARToUTF8 Utf8XAudioPath(*XAudioPath);
21 Объявляет — EOS_Windows_RTCOptions WindowsRTCOptions = { 0 };
22 Записывает в WindowsRTCOptions.ApiVersion значение 1
23 Вызывает UE_EOS_CHECK_API_MISMATCH(EOS_WINDOWS_RTCOPTIONS_API_LATEST, 1)
24 Записывает в WindowsRTCOptions.XAudio29DllPath значение Utf8XAudioPath.Get()
26 Записывает в const_cast<EOS_Platform_RTCOptions*>(PlatformOptions.RTCOptions)->PlatformSpecificOptions значение &WindowsRTCOptions
28 Возвращает FEOSVoiceChat::EOSPlatformCreate(PlatformOptions)
```

<a id="sym-561439"></a>

## FWindowsEOSVoiceChat::FWindowsEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Windows/WindowsEOSVoiceChat.h, строка 12 · prototype

```
FWindowsEOSVoiceChat::FWindowsEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

[Разбор связанной реализации](symbols-0562.md#sym-561437)

<a id="sym-561440"></a>

## FWindowsEOSVoiceChat::~FWindowsEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Windows/WindowsEOSVoiceChat.h, строка 13 · prototype

```
FWindowsEOSVoiceChat::~FWindowsEOSVoiceChat()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561441"></a>

## FWindowsEOSVoiceChat::EOSPlatformCreate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Private/Windows/WindowsEOSVoiceChat.h, строка 16 · prototype

```
IEOSPlatformHandlePtr FWindowsEOSVoiceChat::EOSPlatformCreate(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0562.md#sym-561438)

<a id="sym-561442"></a>

## FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 31 · prototype

```
FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAudioInputDeviceStatusChanged,FString,EOS_ERTCAudioInputStatus)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioInputDeviceStatusChanged,FString,EOS_ERTCAudioInputStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561443"></a>

## FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 34 · prototype

```
FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FOnVoiceChatPlayerAddedMetadataDelegate,const FString &,const FString &,const FString &,const TArray<FVoiceChatMetadataItem> &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerAddedMetadataDelegate,const FString &,const FString &,const FString &,const TArray<FVoiceChatMetadataItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-561444"></a>

## FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 37 · prototype

```
FEOSVoiceChatDelegates::DECLARE_MULTICAST_DELEGATE_FourParams(FOnAudioStatusChanged,const FString &,const FString &,const FString &,const EOS_ERTCAudioStatus)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAudioStatusChanged,const FString &,const FString &,const FString &,const EOS_ERTCAudioStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-561445"></a>

## FEOSVoiceChat::FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 53 · prototype

```
FEOSVoiceChat::FEOSVoiceChat(IEOSSDKManager & InSDKManager)
```

[Разбор связанной реализации](symbols-0562.md#sym-561145)

<a id="sym-561446"></a>

## FEOSVoiceChat::FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 56 · prototype

```
FEOSVoiceChat::FEOSVoiceChat(IEOSSDKManager & InSDKManager,const IEOSPlatformHandlePtr & PlatformHandle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561144)

<a id="sym-561447"></a>

## FEOSVoiceChat::~FEOSVoiceChat

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 58 · prototype

```
FEOSVoiceChat::~FEOSVoiceChat()
```

[Разбор связанной реализации](symbols-0562.md#sym-561146)

<a id="sym-561448"></a>

## FEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 61 · prototype

```
bool FEOSVoiceChat::Initialize()
```

[Разбор связанной реализации](symbols-0562.md#sym-561147)

Комментарий исходника

```
~Begin IVoiceChat Interface
```

<a id="sym-561449"></a>

## FEOSVoiceChat::Initialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 62 · prototype

```
void FEOSVoiceChat::Initialize(const FOnVoiceChatInitializeCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561150)

<a id="sym-561450"></a>

## FEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 63 · prototype

```
bool FEOSVoiceChat::Uninitialize()
```

[Разбор связанной реализации](symbols-0562.md#sym-561148)

<a id="sym-561451"></a>

## FEOSVoiceChat::Uninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 64 · prototype

```
void FEOSVoiceChat::Uninitialize(const FOnVoiceChatUninitializeCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561151)

<a id="sym-561452"></a>

## FEOSVoiceChat::IsInitialized

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 65 · prototype

```
bool FEOSVoiceChat::IsInitialized() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561154)

<a id="sym-561453"></a>

## FEOSVoiceChat::Connect

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 66 · prototype

```
void FEOSVoiceChat::Connect(const FOnVoiceChatConnectCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561177)

<a id="sym-561454"></a>

## FEOSVoiceChat::Disconnect

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 67 · prototype

```
void FEOSVoiceChat::Disconnect(const FOnVoiceChatDisconnectCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561178)

<a id="sym-561455"></a>

## FEOSVoiceChat::IsConnecting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 68 · prototype

```
bool FEOSVoiceChat::IsConnecting() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561180)

<a id="sym-561456"></a>

## FEOSVoiceChat::IsConnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 69 · prototype

```
bool FEOSVoiceChat::IsConnected() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561181)

<a id="sym-561457"></a>

## FEOSVoiceChat::OnVoiceChatConnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 70 · function

```
FOnVoiceChatConnectedDelegate & FEOSVoiceChat::OnVoiceChatConnected()
```

Границы Ctags · строки 70–70

```
70 Возвращает OnVoiceChatConnectedDelegate
```

<a id="sym-561458"></a>

## FEOSVoiceChat::OnVoiceChatDisconnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 71 · function

```
FOnVoiceChatDisconnectedDelegate & FEOSVoiceChat::OnVoiceChatDisconnected()
```

Границы Ctags · строки 71–71

```
71 Возвращает OnVoiceChatDisconnectedDelegate
```

<a id="sym-561459"></a>

## FEOSVoiceChat::OnVoiceChatReconnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 72 · function

```
FOnVoiceChatReconnectedDelegate & FEOSVoiceChat::OnVoiceChatReconnected()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnVoiceChatReconnectedDelegate
```

<a id="sym-561460"></a>

## FEOSVoiceChat::CreateUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 73 · prototype

```
IVoiceChatUser * FEOSVoiceChat::CreateUser()
```

[Разбор связанной реализации](symbols-0562.md#sym-561155)

<a id="sym-561461"></a>

## FEOSVoiceChat::ReleaseUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 74 · prototype

```
void FEOSVoiceChat::ReleaseUser(IVoiceChatUser * VoiceChatUser)
```

[Разбор связанной реализации](symbols-0562.md#sym-561156)

<a id="sym-561462"></a>

## FEOSVoiceChat::SetPlatformConfigName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 78 · function

```
void FEOSVoiceChat::SetPlatformConfigName(const FString & PlatformConfigName)
```

Выполняет присваивание OverridePlatformConfigName из PlatformConfigName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–78

```
78 Записывает в OverridePlatformConfigName значение PlatformConfigName
```

<a id="sym-561463"></a>

## FEOSVoiceChat::SetPlatformHandle

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 82 · function

```
void FEOSVoiceChat::SetPlatformHandle(const IEOSPlatformHandlePtr & PlatformHandle)
```

Выполняет присваивание EosPlatformHandle из PlatformHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в EosPlatformHandle значение PlatformHandle
```

<a id="sym-561464"></a>

## FEOSVoiceChat::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 85 · prototype

```
void FEOSVoiceChat::SetSetting(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561158)

Комментарий исходника

```
~Begin IVoiceChatUser Interface
```

<a id="sym-561465"></a>

## FEOSVoiceChat::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 86 · prototype

```
FString FEOSVoiceChat::GetSetting(const FString & Name)
```

[Разбор связанной реализации](symbols-0562.md#sym-561159)

<a id="sym-561466"></a>

## FEOSVoiceChat::SetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 87 · prototype

```
void FEOSVoiceChat::SetAudioInputVolume(float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561160)

<a id="sym-561467"></a>

## FEOSVoiceChat::SetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 88 · prototype

```
void FEOSVoiceChat::SetAudioOutputVolume(float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561161)

<a id="sym-561468"></a>

## FEOSVoiceChat::GetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 89 · prototype

```
float FEOSVoiceChat::GetAudioInputVolume() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561162)

<a id="sym-561469"></a>

## FEOSVoiceChat::GetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 90 · prototype

```
float FEOSVoiceChat::GetAudioOutputVolume() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561163)

<a id="sym-561470"></a>

## FEOSVoiceChat::SetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 91 · prototype

```
void FEOSVoiceChat::SetAudioInputDeviceMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561164)

<a id="sym-561471"></a>

## FEOSVoiceChat::SetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 92 · prototype

```
void FEOSVoiceChat::SetAudioOutputDeviceMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561165)

<a id="sym-561472"></a>

## FEOSVoiceChat::GetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 93 · prototype

```
bool FEOSVoiceChat::GetAudioInputDeviceMuted() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561166)

<a id="sym-561473"></a>

## FEOSVoiceChat::GetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 94 · prototype

```
bool FEOSVoiceChat::GetAudioOutputDeviceMuted() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561167)

<a id="sym-561474"></a>

## FEOSVoiceChat::GetAvailableInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 95 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChat::GetAvailableInputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561168)

<a id="sym-561475"></a>

## FEOSVoiceChat::GetAvailableOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 96 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChat::GetAvailableOutputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561169)

<a id="sym-561476"></a>

## FEOSVoiceChat::OnVoiceChatAvailableAudioDevicesChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 97 · prototype

```
FOnVoiceChatAvailableAudioDevicesChangedDelegate & FEOSVoiceChat::OnVoiceChatAvailableAudioDevicesChanged()
```

[Разбор связанной реализации](symbols-0562.md#sym-561170)

<a id="sym-561477"></a>

## FEOSVoiceChat::SetInputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 98 · prototype

```
void FEOSVoiceChat::SetInputDeviceId(const FString & InputDeviceId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561171)

<a id="sym-561478"></a>

## FEOSVoiceChat::SetOutputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 99 · prototype

```
void FEOSVoiceChat::SetOutputDeviceId(const FString & OutputDeviceId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561172)

<a id="sym-561479"></a>

## FEOSVoiceChat::GetInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 100 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetInputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561173)

<a id="sym-561480"></a>

## FEOSVoiceChat::GetOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 101 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetOutputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561174)

<a id="sym-561481"></a>

## FEOSVoiceChat::GetDefaultInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 102 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetDefaultInputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561175)

<a id="sym-561482"></a>

## FEOSVoiceChat::GetDefaultOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 103 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChat::GetDefaultOutputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561176)

<a id="sym-561483"></a>

## FEOSVoiceChat::Login

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 104 · prototype

```
void FEOSVoiceChat::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561182)

<a id="sym-561484"></a>

## FEOSVoiceChat::Logout

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 105 · prototype

```
void FEOSVoiceChat::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561183)

<a id="sym-561485"></a>

## FEOSVoiceChat::IsLoggingIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 106 · prototype

```
bool FEOSVoiceChat::IsLoggingIn() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561184)

<a id="sym-561486"></a>

## FEOSVoiceChat::IsLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 107 · prototype

```
bool FEOSVoiceChat::IsLoggedIn() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561185)

<a id="sym-561487"></a>

## FEOSVoiceChat::OnVoiceChatLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 108 · prototype

```
FOnVoiceChatLoggedInDelegate & FEOSVoiceChat::OnVoiceChatLoggedIn()
```

[Разбор связанной реализации](symbols-0562.md#sym-561186)

<a id="sym-561488"></a>

## FEOSVoiceChat::OnVoiceChatLoggedOut

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 109 · prototype

```
FOnVoiceChatLoggedOutDelegate & FEOSVoiceChat::OnVoiceChatLoggedOut()
```

[Разбор связанной реализации](symbols-0562.md#sym-561187)

<a id="sym-561489"></a>

## FEOSVoiceChat::GetLoggedInPlayerName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 110 · prototype

```
FString FEOSVoiceChat::GetLoggedInPlayerName() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561188)

<a id="sym-561490"></a>

## FEOSVoiceChat::BlockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 111 · prototype

```
void FEOSVoiceChat::BlockPlayers(const TArray<FString> & PlayerNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561189)

<a id="sym-561491"></a>

## FEOSVoiceChat::UnblockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 112 · prototype

```
void FEOSVoiceChat::UnblockPlayers(const TArray<FString> & PlayerNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561190)

<a id="sym-561492"></a>

## FEOSVoiceChat::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 113 · prototype

```
void FEOSVoiceChat::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

[Разбор связанной реализации](symbols-0562.md#sym-561191)

<a id="sym-561493"></a>

## FEOSVoiceChat::LeaveChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 114 · prototype

```
void FEOSVoiceChat::LeaveChannel(const FString & Channel,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561192)

<a id="sym-561494"></a>

## FEOSVoiceChat::OnVoiceChatChannelJoined

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 115 · prototype

```
FOnVoiceChatChannelJoinedDelegate & FEOSVoiceChat::OnVoiceChatChannelJoined()
```

[Разбор связанной реализации](symbols-0562.md#sym-561193)

<a id="sym-561495"></a>

## FEOSVoiceChat::OnVoiceChatChannelExited

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 116 · prototype

```
FOnVoiceChatChannelExitedDelegate & FEOSVoiceChat::OnVoiceChatChannelExited()
```

[Разбор связанной реализации](symbols-0562.md#sym-561194)

<a id="sym-561496"></a>

## FEOSVoiceChat::OnVoiceChatCallStatsUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 118 · prototype

```
FOnVoiceChatCallStatsUpdatedDelegate & FEOSVoiceChat::OnVoiceChatCallStatsUpdated()
```

[Разбор связанной реализации](symbols-0562.md#sym-561195)

<a id="sym-561497"></a>

## FEOSVoiceChat::OnVoiceChatCallStatsUpdated2

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 119 · prototype

```
FOnVoiceChatCallStatsUpdatedDelegate2 & FEOSVoiceChat::OnVoiceChatCallStatsUpdated2()
```

[Разбор связанной реализации](symbols-0562.md#sym-561196)

<a id="sym-561498"></a>

## FEOSVoiceChat::GetChannelCallStats

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 120 · prototype

```
TOptional<FVoiceChatCallStats> FEOSVoiceChat::GetChannelCallStats(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561197)

<a id="sym-561499"></a>

## FEOSVoiceChat::Set3DPosition

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 121 · prototype

```
void FEOSVoiceChat::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

[Разбор связанной реализации](symbols-0562.md#sym-561198)

<a id="sym-561500"></a>

## FEOSVoiceChat::GetChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 122 · prototype

```
TArray<FString> FEOSVoiceChat::GetChannels() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561199)

<a id="sym-561501"></a>

## FEOSVoiceChat::GetPlayersInChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 123 · prototype

```
TArray<FString> FEOSVoiceChat::GetPlayersInChannel(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561200)

<a id="sym-561502"></a>

## FEOSVoiceChat::GetChannelType

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 124 · prototype

```
EVoiceChatChannelType FEOSVoiceChat::GetChannelType(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561201)

<a id="sym-561503"></a>

## FEOSVoiceChat::OnVoiceChatPlayerAdded

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 125 · prototype

```
FOnVoiceChatPlayerAddedDelegate & FEOSVoiceChat::OnVoiceChatPlayerAdded()
```

[Разбор связанной реализации](symbols-0562.md#sym-561202)

<a id="sym-561504"></a>

## FEOSVoiceChat::OnVoiceChatPlayerRemoved

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 126 · prototype

```
FOnVoiceChatPlayerRemovedDelegate & FEOSVoiceChat::OnVoiceChatPlayerRemoved()
```

[Разбор связанной реализации](symbols-0562.md#sym-561203)

<a id="sym-561505"></a>

## FEOSVoiceChat::IsPlayerTalking

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 127 · prototype

```
bool FEOSVoiceChat::IsPlayerTalking(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561204)

<a id="sym-561506"></a>

## FEOSVoiceChat::OnVoiceChatPlayerTalkingUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 128 · prototype

```
FOnVoiceChatPlayerTalkingUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerTalkingUpdated()
```

[Разбор связанной реализации](symbols-0562.md#sym-561205)

<a id="sym-561507"></a>

## FEOSVoiceChat::SetPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 129 · prototype

```
void FEOSVoiceChat::SetPlayerMuted(const FString & PlayerName,bool bMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561206)

<a id="sym-561508"></a>

## FEOSVoiceChat::IsPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 130 · prototype

```
bool FEOSVoiceChat::IsPlayerMuted(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561207)

<a id="sym-561509"></a>

## FEOSVoiceChat::SetChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 131 · prototype

```
void FEOSVoiceChat::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561208)

<a id="sym-561510"></a>

## FEOSVoiceChat::IsChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 132 · prototype

```
bool FEOSVoiceChat::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561209)

<a id="sym-561511"></a>

## FEOSVoiceChat::OnVoiceChatPlayerMuteUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 133 · prototype

```
FOnVoiceChatPlayerMuteUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerMuteUpdated()
```

[Разбор связанной реализации](symbols-0562.md#sym-561210)

<a id="sym-561512"></a>

## FEOSVoiceChat::SetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 134 · prototype

```
void FEOSVoiceChat::SetPlayerVolume(const FString & PlayerName,float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561211)

<a id="sym-561513"></a>

## FEOSVoiceChat::GetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 135 · prototype

```
float FEOSVoiceChat::GetPlayerVolume(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561212)

<a id="sym-561514"></a>

## FEOSVoiceChat::OnVoiceChatPlayerVolumeUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 136 · prototype

```
FOnVoiceChatPlayerVolumeUpdatedDelegate & FEOSVoiceChat::OnVoiceChatPlayerVolumeUpdated()
```

[Разбор связанной реализации](symbols-0562.md#sym-561213)

<a id="sym-561515"></a>

## FEOSVoiceChat::TransmitToAllChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 137 · prototype

```
void FEOSVoiceChat::TransmitToAllChannels()
```

[Разбор связанной реализации](symbols-0562.md#sym-561214)

<a id="sym-561516"></a>

## FEOSVoiceChat::TransmitToNoChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 138 · prototype

```
void FEOSVoiceChat::TransmitToNoChannels()
```

[Разбор связанной реализации](symbols-0562.md#sym-561215)

<a id="sym-561517"></a>

## FEOSVoiceChat::TransmitToSpecificChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 139 · prototype

```
void FEOSVoiceChat::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561216)

<a id="sym-561518"></a>

## FEOSVoiceChat::GetTransmitMode

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 140 · prototype

```
EVoiceChatTransmitMode FEOSVoiceChat::GetTransmitMode() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561217)

<a id="sym-561519"></a>

## FEOSVoiceChat::GetTransmitChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 141 · prototype

```
TSet<FString> FEOSVoiceChat::GetTransmitChannels() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561218)

<a id="sym-561520"></a>

## FEOSVoiceChat::StartRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 142 · prototype

```
FDelegateHandle FEOSVoiceChat::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561219)

<a id="sym-561521"></a>

## FEOSVoiceChat::StopRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 143 · prototype

```
void FEOSVoiceChat::StopRecording(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561220)

<a id="sym-561522"></a>

## FEOSVoiceChat::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 144 · prototype

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561221)

<a id="sym-561523"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 145 · prototype

```
void FEOSVoiceChat::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561222)

<a id="sym-561524"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 146 · prototype

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561223)

<a id="sym-561525"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 147 · prototype

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561224)

<a id="sym-561526"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 148 · prototype

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561225)

<a id="sym-561527"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 149 · prototype

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561226)

<a id="sym-561528"></a>

## FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 150 · prototype

```
FDelegateHandle FEOSVoiceChat::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561227)

<a id="sym-561529"></a>

## FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 151 · prototype

```
void FEOSVoiceChat::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561228)

<a id="sym-561530"></a>

## FEOSVoiceChat::InsecureGetLoginToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 152 · prototype

```
FString FEOSVoiceChat::InsecureGetLoginToken(const FString & PlayerName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561229)

<a id="sym-561531"></a>

## FEOSVoiceChat::InsecureGetJoinToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 153 · prototype

```
FString FEOSVoiceChat::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

[Разбор связанной реализации](symbols-0562.md#sym-561230)

<a id="sym-561532"></a>

## FEOSVoiceChat::GetPlatformHandle

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 156 · function

```
IEOSPlatformHandlePtr FEOSVoiceChat::GetPlatformHandle() const
```

AST · строки 156–156

```
156 Возвращает EosPlatformHandle
```

<a id="sym-561533"></a>

## FEOSVoiceChat::GetRtcInterface

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 157 · function

```
EOS_HRTC FEOSVoiceChat::GetRtcInterface() const
```

AST · строки 157–157

```
157 Возвращает InitSession.EosRtcInterface
```

<a id="sym-561534"></a>

## FEOSVoiceChat::GetLobbyInterface

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 158 · function

```
EOS_HLobby FEOSVoiceChat::GetLobbyInterface() const
```

AST · строки 158–158

```
158 Возвращает InitSession.EosLobbyInterface
```

<a id="sym-561535"></a>

## FEOSVoiceChat::PostInitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 161 · function

```
void FEOSVoiceChat::PostInitialize()
```

Границы Ctags · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-561536"></a>

## FEOSVoiceChat::PreUninitialize

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 162 · function

```
void FEOSVoiceChat::PreUninitialize()
```

Границы Ctags · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-561537"></a>

## FEOSVoiceChat::FInitSession::FInitSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 178 · prototype

```
FEOSVoiceChat::FInitSession::FInitSession()
```

[Разбор связанной реализации](symbols-0562.md#sym-561249)

<a id="sym-561538"></a>

## FEOSVoiceChat::FInitSession::UE_NONCOPYABLE

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 181 · prototype

```
FEOSVoiceChat::FInitSession::UE_NONCOPYABLE(FInitSession)
```

[Одноимённые определения макроса](macros.md#macro-1969)

Комментарий исходника

```
`FEOSAudioDevicePool` holds a ref to an object field itself which can't be copied or moved
```

<a id="sym-561539"></a>

## FEOSVoiceChat::BindInitCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 199 · prototype

```
void FEOSVoiceChat::BindInitCallbacks()
```

[Разбор связанной реализации](symbols-0562.md#sym-561231)

<a id="sym-561540"></a>

## FEOSVoiceChat::UnbindInitCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 200 · prototype

```
void FEOSVoiceChat::UnbindInitCallbacks()
```

[Разбор связанной реализации](symbols-0562.md#sym-561232)

<a id="sym-561541"></a>

## FEOSVoiceChat::OnAudioDevicesChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 201 · prototype

```
void EOS_CALL FEOSVoiceChat::OnAudioDevicesChangedStatic(const EOS_RTCAudio_AudioDevicesChangedCallbackInfo * CallbackInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-561542"></a>

## FEOSVoiceChat::OnAudioDevicesChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 202 · prototype

```
void FEOSVoiceChat::OnAudioDevicesChanged()
```

[Разбор связанной реализации](symbols-0562.md#sym-561234)

<a id="sym-561543"></a>

## FEOSVoiceChat::OnConfigSectionsChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 204 · prototype

```
void FEOSVoiceChat::OnConfigSectionsChanged(const FString & IniFilename,const TSet<FString> & SectionNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561236)

<a id="sym-561544"></a>

## FEOSVoiceChat::LoadConfig

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 205 · prototype

```
void FEOSVoiceChat::LoadConfig()
```

[Разбор связанной реализации](symbols-0562.md#sym-561237)

<a id="sym-561545"></a>

## FEOSVoiceChat::ScheduleReleaseUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 226 · prototype

```
void FEOSVoiceChat::ScheduleReleaseUser(IVoiceChatUser * User)
```

[Разбор связанной реализации](symbols-0562.md#sym-561240)

<a id="sym-561546"></a>

## FEOSVoiceChat::GetVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 228 · prototype

```
FEOSVoiceChatUser & FEOSVoiceChat::GetVoiceChatUser()
```

[Разбор связанной реализации](symbols-0562.md#sym-561242)

<a id="sym-561547"></a>

## FEOSVoiceChat::GetVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 229 · prototype

```
FEOSVoiceChatUser & FEOSVoiceChat::GetVoiceChatUser() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561243)

<a id="sym-561548"></a>

## FEOSVoiceChat::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 233 · prototype

```
bool FEOSVoiceChat::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0562.md#sym-561244)

Комментарий исходника

```
~Begin FSelfRegisteringExec Interface
```

<a id="sym-561549"></a>

## FEOSVoiceChat::EOSPlatformCreate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChat.h, строка 239 · prototype

```
IEOSPlatformHandlePtr FEOSVoiceChat::EOSPlatformCreate(EOS_Platform_Options & PlatformOptions)
```

[Разбор связанной реализации](symbols-0562.md#sym-561251)

<a id="sym-561550"></a>

## FEOSVoiceChatFactory::Get

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 20 · function

```
FEOSVoiceChatFactory * FEOSVoiceChatFactory::Get()
```

AST · строки 20–27

```
22 Если (IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName()))
24   Возвращает &IModularFeatures::Get().GetModularFeature<FEOSVoiceChatFactory>(GetModularFeatureName())
26 Возвращает nullptr
```

<a id="sym-561551"></a>

## FEOSVoiceChatFactory::GetModularFeatureName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 29 · function

```
FName FEOSVoiceChatFactory::GetModularFeatureName()
```

AST · строки 29–33

```
31 Объявляет — static const FName FeatureName = TEXT("EOSVoiceChatFactory");
32 Возвращает FeatureName
```

<a id="sym-561552"></a>

## FEOSVoiceChatFactory::~FEOSVoiceChatFactory

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 35 · prototype

```
FEOSVoiceChatFactory::~FEOSVoiceChatFactory()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561553"></a>

## FEOSVoiceChatFactory::CreateInstance

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 38 · prototype

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstance()
```

[Разбор связанной реализации](symbols-0562.md#sym-561255)

Комментарий исходника

```
Create an instance with its own EOS platform.
```

<a id="sym-561554"></a>

## FEOSVoiceChatFactory::CreateInstanceWithPlatform

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 40 · prototype

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstanceWithPlatform(const IEOSPlatformHandlePtr & PlatformHandle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561256)

Комментарий исходника

```
Create an instance sharing an existing EOS platform. Used to enable interaction with e.g. lobby voice channels via an IVoiceChat interface.
```

<a id="sym-561555"></a>

## FEOSVoiceChatFactory::CreateInstanceWithPlatformConfig

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 42 · prototype

```
IVoiceChatPtr FEOSVoiceChatFactory::CreateInstanceWithPlatformConfig(const FString & PlatformConfigName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561257)

Комментарий исходника

```
Create an instance using a specific named platform config. Used to enable interaction with e.g. lobby voice channels via an IVoiceChat interface.
```

<a id="sym-561556"></a>

## FEOSVoiceChatFactory::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatFactory.h, строка 45 · prototype

```
bool FEOSVoiceChatFactory::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0562.md#sym-561258)

<a id="sym-561557"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEOSVoiceChat,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-561558"></a>

## FEOSVoiceChatUser::FEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 17 · prototype

```
FEOSVoiceChatUser::FEOSVoiceChatUser(FEOSVoiceChat & InEOSVoiceChat)
```

[Разбор связанной реализации](symbols-0562.md#sym-561270)

<a id="sym-561559"></a>

## FEOSVoiceChatUser::~FEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 18 · prototype

```
FEOSVoiceChatUser::~FEOSVoiceChatUser()
```

[Разбор связанной реализации](symbols-0562.md#sym-561271)

<a id="sym-561560"></a>

## FEOSVoiceChatUser::FEOSVoiceChatUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 20 · prototype

```
FEOSVoiceChatUser::FEOSVoiceChatUser(const FEOSVoiceChatUser &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-561561"></a>

## FEOSVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 23 · prototype

```
void FEOSVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561272)

Комментарий исходника

```
~Begin IVoiceChatUser Interface
```

<a id="sym-561562"></a>

## FEOSVoiceChatUser::GetSetting

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 24 · prototype

```
FString FEOSVoiceChatUser::GetSetting(const FString & Name)
```

[Разбор связанной реализации](symbols-0562.md#sym-561273)

<a id="sym-561563"></a>

## FEOSVoiceChatUser::SetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 25 · prototype

```
void FEOSVoiceChatUser::SetAudioInputVolume(float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561274)

<a id="sym-561564"></a>

## FEOSVoiceChatUser::SetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 26 · prototype

```
void FEOSVoiceChatUser::SetAudioOutputVolume(float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561275)

<a id="sym-561565"></a>

## FEOSVoiceChatUser::GetAudioInputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 27 · prototype

```
float FEOSVoiceChatUser::GetAudioInputVolume() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561276)

<a id="sym-561566"></a>

## FEOSVoiceChatUser::GetAudioOutputVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 28 · prototype

```
float FEOSVoiceChatUser::GetAudioOutputVolume() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561277)

<a id="sym-561567"></a>

## FEOSVoiceChatUser::SetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 29 · prototype

```
void FEOSVoiceChatUser::SetAudioInputDeviceMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561278)

<a id="sym-561568"></a>

## FEOSVoiceChatUser::SetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 30 · prototype

```
void FEOSVoiceChatUser::SetAudioOutputDeviceMuted(bool bIsMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561279)

<a id="sym-561569"></a>

## FEOSVoiceChatUser::GetAudioInputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 31 · prototype

```
bool FEOSVoiceChatUser::GetAudioInputDeviceMuted() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561280)

<a id="sym-561570"></a>

## FEOSVoiceChatUser::GetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 32 · prototype

```
bool FEOSVoiceChatUser::GetAudioOutputDeviceMuted() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561281)

<a id="sym-561571"></a>

## FEOSVoiceChatUser::GetAvailableInputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 33 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChatUser::GetAvailableInputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561282)

<a id="sym-561572"></a>

## FEOSVoiceChatUser::GetAvailableOutputDeviceInfos

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 34 · prototype

```
TArray<FVoiceChatDeviceInfo> FEOSVoiceChatUser::GetAvailableOutputDeviceInfos() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561283)

<a id="sym-561573"></a>

## FEOSVoiceChatUser::OnVoiceChatAvailableAudioDevicesChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 35 · function

```
FOnVoiceChatAvailableAudioDevicesChangedDelegate & FEOSVoiceChatUser::OnVoiceChatAvailableAudioDevicesChanged()
```

Границы Ctags · строки 35–35

```
35 Возвращает EOSVoiceChat.OnVoiceChatAvailableAudioDevicesChangedDelegate
```

<a id="sym-561574"></a>

## FEOSVoiceChatUser::SetInputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 36 · prototype

```
void FEOSVoiceChatUser::SetInputDeviceId(const FString & InputDeviceId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561284)

<a id="sym-561575"></a>

## FEOSVoiceChatUser::SetOutputDeviceId

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 37 · prototype

```
void FEOSVoiceChatUser::SetOutputDeviceId(const FString & OutputDeviceId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561285)

<a id="sym-561576"></a>

## FEOSVoiceChatUser::GetInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 38 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetInputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561286)

<a id="sym-561577"></a>

## FEOSVoiceChatUser::GetOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 39 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetOutputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561287)

<a id="sym-561578"></a>

## FEOSVoiceChatUser::GetDefaultInputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 40 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetDefaultInputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561288)

<a id="sym-561579"></a>

## FEOSVoiceChatUser::GetDefaultOutputDeviceInfo

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 41 · prototype

```
FVoiceChatDeviceInfo FEOSVoiceChatUser::GetDefaultOutputDeviceInfo() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561289)

<a id="sym-561580"></a>

## FEOSVoiceChatUser::Login

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 42 · prototype

```
void FEOSVoiceChatUser::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561290)

<a id="sym-561581"></a>

## FEOSVoiceChatUser::Logout

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 43 · prototype

```
void FEOSVoiceChatUser::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561291)

<a id="sym-561582"></a>

## FEOSVoiceChatUser::IsLoggingIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 44 · prototype

```
bool FEOSVoiceChatUser::IsLoggingIn() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561292)

<a id="sym-561583"></a>

## FEOSVoiceChatUser::IsLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 45 · prototype

```
bool FEOSVoiceChatUser::IsLoggedIn() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561293)

<a id="sym-561584"></a>

## FEOSVoiceChatUser::OnVoiceChatLoggedIn

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 46 · function

```
FOnVoiceChatLoggedInDelegate & FEOSVoiceChatUser::OnVoiceChatLoggedIn()
```

Границы Ctags · строки 46–46

```
46 Возвращает OnVoiceChatLoggedInDelegate
```

<a id="sym-561585"></a>

## FEOSVoiceChatUser::OnVoiceChatLoggedOut

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 47 · function

```
FOnVoiceChatLoggedOutDelegate & FEOSVoiceChatUser::OnVoiceChatLoggedOut()
```

Границы Ctags · строки 47–47

```
47 Возвращает OnVoiceChatLoggedOutDelegate
```

<a id="sym-561586"></a>

## FEOSVoiceChatUser::GetLoggedInPlayerName

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 48 · prototype

```
FString FEOSVoiceChatUser::GetLoggedInPlayerName() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561294)

<a id="sym-561587"></a>

## FEOSVoiceChatUser::BlockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 49 · prototype

```
void FEOSVoiceChatUser::BlockPlayers(const TArray<FString> & PlayerNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561295)

<a id="sym-561588"></a>

## FEOSVoiceChatUser::UnblockPlayers

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 50 · prototype

```
void FEOSVoiceChatUser::UnblockPlayers(const TArray<FString> & PlayerNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561296)

<a id="sym-561589"></a>

## FEOSVoiceChatUser::JoinChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 51 · prototype

```
void FEOSVoiceChatUser::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

[Разбор связанной реализации](symbols-0562.md#sym-561297)

<a id="sym-561590"></a>

## FEOSVoiceChatUser::LeaveChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 52 · prototype

```
void FEOSVoiceChatUser::LeaveChannel(const FString & Channel,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561298)

<a id="sym-561591"></a>

## FEOSVoiceChatUser::OnVoiceChatChannelJoined

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 53 · function

```
FOnVoiceChatChannelJoinedDelegate & FEOSVoiceChatUser::OnVoiceChatChannelJoined()
```

Границы Ctags · строки 53–53

```
53 Возвращает OnVoiceChatChannelJoinedDelegate
```

<a id="sym-561592"></a>

## FEOSVoiceChatUser::OnVoiceChatChannelExited

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 54 · function

```
FOnVoiceChatChannelExitedDelegate & FEOSVoiceChatUser::OnVoiceChatChannelExited()
```

Границы Ctags · строки 54–54

```
54 Возвращает OnVoiceChatChannelExitedDelegate
```

<a id="sym-561593"></a>

## FEOSVoiceChatUser::OnVoiceChatCallStatsUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 56 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate & FEOSVoiceChatUser::OnVoiceChatCallStatsUpdated()
```

Границы Ctags · строки 56–56

```
56 Возвращает OnVoiceChatCallStatsUpdatedDelegate
```

<a id="sym-561594"></a>

## FEOSVoiceChatUser::OnVoiceChatCallStatsUpdated2

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 58 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FOnVoiceChatCallStatsUpdatedDelegate2 & FEOSVoiceChatUser::OnVoiceChatCallStatsUpdated2()
```

Границы Ctags · строки 58–58

```
58 Возвращает OnVoiceChatCallStatsUpdatedDelegate2
```

<a id="sym-561595"></a>

## FEOSVoiceChatUser::GetChannelCallStats

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 59 · function

```
TOptional<FVoiceChatCallStats> FEOSVoiceChatUser::GetChannelCallStats(const FString & ChannelName) const
```

AST · строки 59–59

```
59 Возвращает {}
```

<a id="sym-561596"></a>

## FEOSVoiceChatUser::Set3DPosition

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 60 · prototype

```
void FEOSVoiceChatUser::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

[Разбор связанной реализации](symbols-0562.md#sym-561299)

<a id="sym-561597"></a>

## FEOSVoiceChatUser::GetChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 61 · prototype

```
TArray<FString> FEOSVoiceChatUser::GetChannels() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561300)

<a id="sym-561598"></a>

## FEOSVoiceChatUser::GetPlayersInChannel

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 62 · prototype

```
TArray<FString> FEOSVoiceChatUser::GetPlayersInChannel(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561301)

<a id="sym-561599"></a>

## FEOSVoiceChatUser::GetChannelType

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 63 · prototype

```
EVoiceChatChannelType FEOSVoiceChatUser::GetChannelType(const FString & ChannelName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561302)

<a id="sym-561600"></a>

## FEOSVoiceChatUser::OnVoiceChatPlayerAdded

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 64 · function

```
FOnVoiceChatPlayerAddedDelegate & FEOSVoiceChatUser::OnVoiceChatPlayerAdded()
```

Границы Ctags · строки 64–64

```
64 Возвращает OnVoiceChatPlayerAddedDelegate
```

<a id="sym-561601"></a>

## FEOSVoiceChatUser::OnVoiceChatPlayerRemoved

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 65 · function

```
FOnVoiceChatPlayerRemovedDelegate & FEOSVoiceChatUser::OnVoiceChatPlayerRemoved()
```

Границы Ctags · строки 65–65

```
65 Возвращает OnVoiceChatPlayerRemovedDelegate
```

<a id="sym-561602"></a>

## FEOSVoiceChatUser::IsPlayerTalking

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 66 · prototype

```
bool FEOSVoiceChatUser::IsPlayerTalking(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561303)

<a id="sym-561603"></a>

## FEOSVoiceChatUser::OnVoiceChatPlayerTalkingUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 67 · function

```
FOnVoiceChatPlayerTalkingUpdatedDelegate & FEOSVoiceChatUser::OnVoiceChatPlayerTalkingUpdated()
```

Границы Ctags · строки 67–67

```
67 Возвращает OnVoiceChatPlayerTalkingUpdatedDelegate
```

<a id="sym-561604"></a>

## FEOSVoiceChatUser::SetPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 68 · prototype

```
void FEOSVoiceChatUser::SetPlayerMuted(const FString & PlayerName,bool bAudioMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561304)

<a id="sym-561605"></a>

## FEOSVoiceChatUser::IsPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 69 · prototype

```
bool FEOSVoiceChatUser::IsPlayerMuted(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561305)

<a id="sym-561606"></a>

## FEOSVoiceChatUser::SetChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 70 · prototype

```
void FEOSVoiceChatUser::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bAudioMuted)
```

[Разбор связанной реализации](symbols-0562.md#sym-561306)

<a id="sym-561607"></a>

## FEOSVoiceChatUser::IsChannelPlayerMuted

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 71 · prototype

```
bool FEOSVoiceChatUser::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561307)

<a id="sym-561608"></a>

## FEOSVoiceChatUser::OnVoiceChatPlayerMuteUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 72 · function

```
FOnVoiceChatPlayerMuteUpdatedDelegate & FEOSVoiceChatUser::OnVoiceChatPlayerMuteUpdated()
```

Границы Ctags · строки 72–72

```
72 Возвращает OnVoiceChatPlayerMuteUpdatedDelegate
```

<a id="sym-561609"></a>

## FEOSVoiceChatUser::SetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 73 · prototype

```
void FEOSVoiceChatUser::SetPlayerVolume(const FString & PlayerName,float Volume)
```

[Разбор связанной реализации](symbols-0562.md#sym-561308)

<a id="sym-561610"></a>

## FEOSVoiceChatUser::GetPlayerVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 74 · prototype

```
float FEOSVoiceChatUser::GetPlayerVolume(const FString & PlayerName) const
```

[Разбор связанной реализации](symbols-0562.md#sym-561309)

<a id="sym-561611"></a>

## FEOSVoiceChatUser::OnVoiceChatPlayerVolumeUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 75 · function

```
FOnVoiceChatPlayerVolumeUpdatedDelegate & FEOSVoiceChatUser::OnVoiceChatPlayerVolumeUpdated()
```

Границы Ctags · строки 75–75

```
75 Возвращает OnVoiceChatPlayerVolumeUpdatedDelegate
```

<a id="sym-561612"></a>

## FEOSVoiceChatUser::TransmitToAllChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 76 · prototype

```
void FEOSVoiceChatUser::TransmitToAllChannels()
```

[Разбор связанной реализации](symbols-0562.md#sym-561310)

<a id="sym-561613"></a>

## FEOSVoiceChatUser::TransmitToNoChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 77 · prototype

```
void FEOSVoiceChatUser::TransmitToNoChannels()
```

[Разбор связанной реализации](symbols-0562.md#sym-561311)

<a id="sym-561614"></a>

## FEOSVoiceChatUser::TransmitToSpecificChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 78 · prototype

```
void FEOSVoiceChatUser::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

[Разбор связанной реализации](symbols-0562.md#sym-561312)

<a id="sym-561615"></a>

## FEOSVoiceChatUser::GetTransmitMode

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 79 · prototype

```
EVoiceChatTransmitMode FEOSVoiceChatUser::GetTransmitMode() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561313)

<a id="sym-561616"></a>

## FEOSVoiceChatUser::GetTransmitChannels

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 80 · prototype

```
TSet<FString> FEOSVoiceChatUser::GetTransmitChannels() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561314)

<a id="sym-561617"></a>

## FEOSVoiceChatUser::StartRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 81 · prototype

```
FDelegateHandle FEOSVoiceChatUser::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561315)

<a id="sym-561618"></a>

## FEOSVoiceChatUser::StopRecording

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 82 · prototype

```
void FEOSVoiceChatUser::StopRecording(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561316)

<a id="sym-561619"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 83 · prototype

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561317)

<a id="sym-561620"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 84 · prototype

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561318)

<a id="sym-561621"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 85 · prototype

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561319)

<a id="sym-561622"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 86 · prototype

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561320)

<a id="sym-561623"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 87 · prototype

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561321)

<a id="sym-561624"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 88 · prototype

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561322)

<a id="sym-561625"></a>

## FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 89 · prototype

```
FDelegateHandle FEOSVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561323)

<a id="sym-561626"></a>

## FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 90 · prototype

```
void FEOSVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0562.md#sym-561324)

<a id="sym-561627"></a>

## FEOSVoiceChatUser::InsecureGetLoginToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 91 · prototype

```
FString FEOSVoiceChatUser::InsecureGetLoginToken(const FString & PlayerName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561325)

<a id="sym-561628"></a>

## FEOSVoiceChatUser::InsecureGetJoinToken

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 92 · prototype

```
FString FEOSVoiceChatUser::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

[Разбор связанной реализации](symbols-0562.md#sym-561326)

<a id="sym-561629"></a>

## FEOSVoiceChatUser::AddLobbyRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 95 · prototype

```
bool FEOSVoiceChatUser::AddLobbyRoom(const FString & LobbyId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561327)

<a id="sym-561630"></a>

## FEOSVoiceChatUser::RemoveLobbyRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 96 · prototype

```
bool FEOSVoiceChatUser::RemoveLobbyRoom(const FString & LobbyId)
```

[Разбор связанной реализации](symbols-0562.md#sym-561328)

<a id="sym-561631"></a>

## FEOSVoiceChatUser::FChannelSession::FChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 155 · prototype

```
FEOSVoiceChatUser::FChannelSession::FChannelSession()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561632"></a>

## FEOSVoiceChatUser::FChannelSession::FChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 156 · prototype

```
FEOSVoiceChatUser::FChannelSession::FChannelSession(FChannelSession &&)
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561633"></a>

## FEOSVoiceChatUser::FChannelSession::~FChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 157 · prototype

```
FEOSVoiceChatUser::FChannelSession::~FChannelSession()
```

[Разбор связанной реализации](symbols-0562.md#sym-561388)

<a id="sym-561634"></a>

## FEOSVoiceChatUser::FChannelSession::FChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 159 · prototype

```
FEOSVoiceChatUser::FChannelSession::FChannelSession(const FChannelSession &)
```

Явное объявление · строки 159–159

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-561635"></a>

## FEOSVoiceChatUser::FChannelSession::IsLocalUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 161 · prototype

```
bool FEOSVoiceChatUser::FChannelSession::IsLocalUser(const FChannelParticipant & Participant)
```

[Разбор связанной реализации](symbols-0562.md#sym-561389)

<a id="sym-561636"></a>

## FEOSVoiceChatUser::FChannelSession::IsLobbySession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 162 · prototype

```
bool FEOSVoiceChatUser::FChannelSession::IsLobbySession() const
```

[Разбор связанной реализации](symbols-0562.md#sym-561390)

<a id="sym-561637"></a>

## FEOSVoiceChatUser::FLoginSession::FLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 215 · prototype

```
FEOSVoiceChatUser::FLoginSession::FLoginSession()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561638"></a>

## FEOSVoiceChatUser::FLoginSession::operator =

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 216 · prototype

```
FLoginSession & FEOSVoiceChatUser::FLoginSession::operator =(FLoginSession &&)
```

Явное объявление · строки 216–216

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-561639"></a>

## FEOSVoiceChatUser::FLoginSession::~FLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 217 · prototype

```
FEOSVoiceChatUser::FLoginSession::~FLoginSession()
```

[Разбор связанной реализации](symbols-0562.md#sym-561391)

<a id="sym-561640"></a>

## FEOSVoiceChatUser::FLoginSession::FLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 219 · prototype

```
FEOSVoiceChatUser::FLoginSession::FLoginSession(const FLoginSession &)
```

Явное объявление · строки 219–219

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-561641"></a>

## FEOSVoiceChatUser::IsInitialized

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 312 · prototype

```
bool FEOSVoiceChatUser::IsInitialized()
```

[Разбор связанной реализации](symbols-0562.md#sym-561332)

Комментарий исходника

```
Helper methods
```

<a id="sym-561642"></a>

## FEOSVoiceChatUser::IsConnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 313 · prototype

```
bool FEOSVoiceChatUser::IsConnected()
```

[Разбор связанной реализации](symbols-0562.md#sym-561333)

<a id="sym-561643"></a>

## FEOSVoiceChatUser::GetRtcInterface

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 314 · function

```
EOS_HRTC FEOSVoiceChatUser::GetRtcInterface() const
```

Возвращает результат EOSVoiceChat.GetRtcInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–314

```
314 Возвращает EOSVoiceChat.GetRtcInterface()
```

<a id="sym-561644"></a>

## FEOSVoiceChatUser::GetLobbyInterface

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 315 · function

```
EOS_HLobby FEOSVoiceChatUser::GetLobbyInterface() const
```

Возвращает результат EOSVoiceChat.GetLobbyInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает EOSVoiceChat.GetLobbyInterface()
```

<a id="sym-561645"></a>

## FEOSVoiceChatUser::GetGlobalParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 316 · prototype

```
FGlobalParticipant & FEOSVoiceChatUser::GetGlobalParticipant(const FString & PlayerName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561334)

<a id="sym-561646"></a>

## FEOSVoiceChatUser::GetGlobalParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 317 · prototype

```
const FGlobalParticipant & FEOSVoiceChatUser::GetGlobalParticipant(const FString & PlayerName) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 686](symbols-0562.md#sym-561303) · [строка 719](symbols-0562.md#sym-561305) · [строка 769](symbols-0562.md#sym-561309)

<a id="sym-561647"></a>

## FEOSVoiceChatUser::GetChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 318 · prototype

```
FChannelSession & FEOSVoiceChatUser::GetChannelSession(const FString & ChannelName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561336)

<a id="sym-561648"></a>

## FEOSVoiceChatUser::GetChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 319 · prototype

```
const FChannelSession & FEOSVoiceChatUser::GetChannelSession(const FString & ChannelName) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 675](symbols-0562.md#sym-561301) · [строка 681](symbols-0562.md#sym-561302) · [строка 1641](symbols-0562.md#sym-561354)

<a id="sym-561649"></a>

## FEOSVoiceChatUser::RemoveChannelSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 320 · prototype

```
void FEOSVoiceChatUser::RemoveChannelSession(const FString & ChannelName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561338)

<a id="sym-561650"></a>

## FEOSVoiceChatUser::ApplyAudioInputOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 321 · prototype

```
void FEOSVoiceChatUser::ApplyAudioInputOptions()
```

[Разбор связанной реализации](symbols-0562.md#sym-561339)

<a id="sym-561651"></a>

## FEOSVoiceChatUser::ApplyAudioOutputOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 322 · prototype

```
void FEOSVoiceChatUser::ApplyAudioOutputOptions()
```

[Разбор связанной реализации](symbols-0562.md#sym-561340)

<a id="sym-561652"></a>

## FEOSVoiceChatUser::ApplyPlayerBlock

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 323 · prototype

```
void FEOSVoiceChatUser::ApplyPlayerBlock(const FGlobalParticipant & GlobalParticipant,const FChannelSession & ChannelSession,FChannelParticipant & ChannelParticipant)
```

[Разбор связанной реализации](symbols-0562.md#sym-561341)

<a id="sym-561653"></a>

## FEOSVoiceChatUser::ApplyReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 324 · prototype

```
void FEOSVoiceChatUser::ApplyReceivingOptions(const FChannelSession & ChannelSession)
```

[Разбор связанной реализации](symbols-0562.md#sym-561342)

<a id="sym-561654"></a>

## FEOSVoiceChatUser::ApplyPlayerReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 325 · prototype

```
void FEOSVoiceChatUser::ApplyPlayerReceivingOptions(const FString & PlayerName)
```

[Разбор связанной реализации](symbols-0562.md#sym-561343)

<a id="sym-561655"></a>

## FEOSVoiceChatUser::ApplyPlayerReceivingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 326 · prototype

```
void FEOSVoiceChatUser::ApplyPlayerReceivingOptions(const FGlobalParticipant & GlobalParticipant,const FChannelSession & ChannelSession,FChannelParticipant & ChannelParticipant)
```

[Разбор связанной реализации](symbols-0562.md#sym-561344)

<a id="sym-561656"></a>

## FEOSVoiceChatUser::ApplySendingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 327 · prototype

```
void FEOSVoiceChatUser::ApplySendingOptions()
```

[Разбор связанной реализации](symbols-0562.md#sym-561345)

<a id="sym-561657"></a>

## FEOSVoiceChatUser::ApplySendingOptions

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 328 · prototype

```
void FEOSVoiceChatUser::ApplySendingOptions(FChannelSession & ChannelSession)
```

[Разбор связанной реализации](symbols-0562.md#sym-561346)

<a id="sym-561658"></a>

## FEOSVoiceChatUser::BindLoginCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 329 · prototype

```
void FEOSVoiceChatUser::BindLoginCallbacks()
```

[Разбор связанной реализации](symbols-0562.md#sym-561348)

<a id="sym-561659"></a>

## FEOSVoiceChatUser::UnbindLoginCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 330 · prototype

```
void FEOSVoiceChatUser::UnbindLoginCallbacks()
```

[Разбор связанной реализации](symbols-0562.md#sym-561349)

<a id="sym-561660"></a>

## FEOSVoiceChatUser::BindChannelCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 331 · prototype

```
void FEOSVoiceChatUser::BindChannelCallbacks(FChannelSession & ChannelSession)
```

[Разбор связанной реализации](symbols-0562.md#sym-561350)

<a id="sym-561661"></a>

## FEOSVoiceChatUser::UnbindChannelCallbacks

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 332 · prototype

```
void FEOSVoiceChatUser::UnbindChannelCallbacks(FChannelSession & ChannelSession)
```

[Разбор связанной реализации](symbols-0562.md#sym-561352)

<a id="sym-561662"></a>

## FEOSVoiceChatUser::LeaveChannelInternal

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 333 · prototype

```
void FEOSVoiceChatUser::LeaveChannelInternal(const FString & ChannelName,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561353)

<a id="sym-561663"></a>

## FEOSVoiceChatUser::LogoutInternal

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 334 · prototype

```
void FEOSVoiceChatUser::LogoutInternal(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561354)

<a id="sym-561664"></a>

## FEOSVoiceChatUser::ClearLoginSession

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 335 · prototype

```
void FEOSVoiceChatUser::ClearLoginSession()
```

[Разбор связанной реализации](symbols-0562.md#sym-561356)

<a id="sym-561665"></a>

## FEOSVoiceChatUser::DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 337 · prototype

```
FEOSVoiceChatUser::DECLARE_DELEGATE_OneParam(FOnVoiceChatUserRtcRegisterUserCompleteDelegate,const EOS_EResult)
```

Явное объявление · строки 337–337

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatUserRtcRegisterUserCompleteDelegate,const EOS_EResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561666"></a>

## FEOSVoiceChatUser::RtcRegisterUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 338 · prototype

```
void FEOSVoiceChatUser::RtcRegisterUser(const FString & UserId,const FOnVoiceChatUserRtcRegisterUserCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561329)

<a id="sym-561667"></a>

## FEOSVoiceChatUser::DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 339 · prototype

```
FEOSVoiceChatUser::DECLARE_DELEGATE_OneParam(FOnVoiceChatUserRtcUnregisterUserCompleteDelegate,const EOS_EResult)
```

Явное объявление · строки 339–339

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatUserRtcUnregisterUserCompleteDelegate,const EOS_EResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561668"></a>

## FEOSVoiceChatUser::RtcUnregisterUser

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 340 · prototype

```
void FEOSVoiceChatUser::RtcUnregisterUser(const FString & UserId,const FOnVoiceChatUserRtcUnregisterUserCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561330)

<a id="sym-561669"></a>

## FEOSVoiceChatUser::SetHardwareAECEnabled

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 342 · prototype

```
void FEOSVoiceChatUser::SetHardwareAECEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-0562.md#sym-561331)

<a id="sym-561670"></a>

## FEOSVoiceChatUser::OnJoinRoomStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 345 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnJoinRoomStatic(const EOS_RTC_JoinRoomCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561357)

Комментарий исходника

```
EOS operation callbacks
```

<a id="sym-561671"></a>

## FEOSVoiceChatUser::OnJoinRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 346 · prototype

```
void FEOSVoiceChatUser::OnJoinRoom(const EOS_RTC_JoinRoomCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561358)

<a id="sym-561672"></a>

## FEOSVoiceChatUser::OnLeaveRoomStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 347 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnLeaveRoomStatic(const EOS_RTC_LeaveRoomCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561359)

<a id="sym-561673"></a>

## FEOSVoiceChatUser::OnLeaveRoom

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 348 · prototype

```
void FEOSVoiceChatUser::OnLeaveRoom(const EOS_RTC_LeaveRoomCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561360)

<a id="sym-561674"></a>

## FEOSVoiceChatUser::OnBlockParticipantStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 349 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnBlockParticipantStatic(const EOS_RTC_BlockParticipantCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561361)

<a id="sym-561675"></a>

## FEOSVoiceChatUser::OnBlockParticipant

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 350 · prototype

```
void FEOSVoiceChatUser::OnBlockParticipant(const EOS_RTC_BlockParticipantCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561362)

<a id="sym-561676"></a>

## FEOSVoiceChatUser::OnUpdateParticipantVolumeStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 351 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnUpdateParticipantVolumeStatic(const EOS_RTCAudio_UpdateParticipantVolumeCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561363)

<a id="sym-561677"></a>

## FEOSVoiceChatUser::OnUpdateParticipantVolume

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 352 · prototype

```
void FEOSVoiceChatUser::OnUpdateParticipantVolume(const EOS_RTCAudio_UpdateParticipantVolumeCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561364)

<a id="sym-561678"></a>

## FEOSVoiceChatUser::OnUpdateReceivingAudioStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 353 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnUpdateReceivingAudioStatic(const EOS_RTCAudio_UpdateReceivingCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561365)

<a id="sym-561679"></a>

## FEOSVoiceChatUser::OnUpdateReceivingAudio

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 354 · prototype

```
void FEOSVoiceChatUser::OnUpdateReceivingAudio(const EOS_RTCAudio_UpdateReceivingCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561366)

<a id="sym-561680"></a>

## FEOSVoiceChatUser::OnUpdateSendingAudio

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 355 · prototype

```
void FEOSVoiceChatUser::OnUpdateSendingAudio(const EOS_RTCAudio_UpdateSendingCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561367)

<a id="sym-561681"></a>

## FEOSVoiceChatUser::OnChannelDisconnectedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 358 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelDisconnectedStatic(const EOS_RTC_DisconnectedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561368)

Комментарий исходника

```
EOS notification callbacks
```

<a id="sym-561682"></a>

## FEOSVoiceChatUser::OnChannelDisconnected

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 359 · prototype

```
void FEOSVoiceChatUser::OnChannelDisconnected(const EOS_RTC_DisconnectedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561369)

<a id="sym-561683"></a>

## FEOSVoiceChatUser::OnLobbyChannelConnectionChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 360 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnLobbyChannelConnectionChangedStatic(const EOS_Lobby_RTCRoomConnectionChangedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561370)

<a id="sym-561684"></a>

## FEOSVoiceChatUser::OnLobbyChannelConnectionChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 361 · prototype

```
void FEOSVoiceChatUser::OnLobbyChannelConnectionChanged(const EOS_Lobby_RTCRoomConnectionChangedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561371)

<a id="sym-561685"></a>

## FEOSVoiceChatUser::OnChannelParticipantStatusChangedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 362 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelParticipantStatusChangedStatic(const EOS_RTC_ParticipantStatusChangedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561372)

<a id="sym-561686"></a>

## FEOSVoiceChatUser::OnChannelParticipantStatusChanged

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 363 · prototype

```
void FEOSVoiceChatUser::OnChannelParticipantStatusChanged(const EOS_RTC_ParticipantStatusChangedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561373)

<a id="sym-561687"></a>

## FEOSVoiceChatUser::OnChannelParticipantAudioUpdatedStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 364 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelParticipantAudioUpdatedStatic(const EOS_RTCAudio_ParticipantUpdatedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561374)

<a id="sym-561688"></a>

## FEOSVoiceChatUser::OnChannelParticipantAudioUpdated

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 365 · prototype

```
void FEOSVoiceChatUser::OnChannelParticipantAudioUpdated(const EOS_RTCAudio_ParticipantUpdatedCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561375)

<a id="sym-561689"></a>

## FEOSVoiceChatUser::OnChannelAudioBeforeSend

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 366 · prototype

```
void FEOSVoiceChatUser::OnChannelAudioBeforeSend(const EOS_RTCAudio_AudioBeforeSendCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561376)

<a id="sym-561690"></a>

## FEOSVoiceChatUser::OnChannelMixedAudioBeforeRenderStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 367 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelMixedAudioBeforeRenderStatic(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561377)

<a id="sym-561691"></a>

## FEOSVoiceChatUser::OnChannelMixedAudioBeforeRender

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 368 · prototype

```
void FEOSVoiceChatUser::OnChannelMixedAudioBeforeRender(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561379)

<a id="sym-561692"></a>

## FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRenderStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 369 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRenderStatic(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561378)

<a id="sym-561693"></a>

## FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRender

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 370 · prototype

```
void FEOSVoiceChatUser::OnChannelUnmixedAudioBeforeRender(const EOS_RTCAudio_AudioBeforeRenderCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561380)

<a id="sym-561694"></a>

## FEOSVoiceChatUser::OnChannelAudioInputStateStatic

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 371 · prototype

```
void EOS_CALL FEOSVoiceChatUser::OnChannelAudioInputStateStatic(const EOS_RTCAudio_AudioInputStateCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561381)

<a id="sym-561695"></a>

## FEOSVoiceChatUser::OnChannelAudioInputState

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 372 · prototype

```
void FEOSVoiceChatUser::OnChannelAudioInputState(const EOS_RTCAudio_AudioInputStateCallbackInfo * CallbackInfo)
```

[Разбор связанной реализации](symbols-0562.md#sym-561382)

<a id="sym-561696"></a>

## FEOSVoiceChatUser::Exec

Plugins/Online/VoiceChat/EOSVoiceChat/Source/EOSVoiceChat/Public/EOSVoiceChatUser.h, строка 374 · prototype

```
bool FEOSVoiceChatUser::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0562.md#sym-561383)

<a id="sym-561697"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Private/VoiceChat.cpp, строка 5 · function

```
const TCHAR * LexToString(const EVoiceChatChannelType Value)
```

AST · строки 5–14

```
7 Выбор ветви — switch (Value)
9   Ветка EVoiceChatChannelType::NonPositional
9     Возвращает TEXT("NonPositional")
10   Ветка EVoiceChatChannelType::Positional
10     Возвращает TEXT("Positional")
11   Ветка EVoiceChatChannelType::Echo
11     Возвращает TEXT("Echo")
12   Ветка default
12     Вызывает checkNoEntry()
12     Возвращает TEXT("Invalid")
```

<a id="sym-561698"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Private/VoiceChat.cpp, строка 16 · function

```
const TCHAR * LexToString(const EVoiceChatAttenuationModel Value)
```

AST · строки 16–26

```
18 Выбор ветви — switch (Value)
20   Ветка EVoiceChatAttenuationModel::None
20     Возвращает TEXT("None")
21   Ветка EVoiceChatAttenuationModel::InverseByDistance
21     Возвращает TEXT("InverseByDistance")
22   Ветка EVoiceChatAttenuationModel::LinearByDistance
22     Возвращает TEXT("LinearByDistance")
23   Ветка EVoiceChatAttenuationModel::ExponentialByDistance
23     Возвращает TEXT("ExponentialByDistance")
24   Ветка default
24     Вызывает checkNoEntry()
24     Возвращает TEXT("Invalid")
```

<a id="sym-561699"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Private/VoiceChat.cpp, строка 28 · function

```
const TCHAR * LexToString(const EVoiceChatTransmitMode Value)
```

AST · строки 28–37

```
30 Выбор ветви — switch (Value)
32   Ветка EVoiceChatTransmitMode::None
32     Возвращает TEXT("None")
33   Ветка EVoiceChatTransmitMode::All
33     Возвращает TEXT("All")
34   Ветка EVoiceChatTransmitMode::SpecificChannels
34     Возвращает TEXT("SpecificChannels")
35   Ветка default
35     Вызывает checkNoEntry()
35     Возвращает TEXT("Invalid")
```

<a id="sym-561700"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 21 · prototype

```
const TCHAR * LexToString(const EVoiceChatChannelType Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561697)

<a id="sym-561701"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 35 · prototype

```
const TCHAR * LexToString(const EVoiceChatAttenuationModel Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561698)

<a id="sym-561702"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 59 · prototype

```
const TCHAR * LexToString(const EVoiceChatTransmitMode Value)
```

[Разбор связанной реализации](symbols-0562.md#sym-561699)

<a id="sym-561703"></a>

## FVoiceChatDeviceInfo::operator ==

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 84 · function

```
bool FVoiceChatDeviceInfo::operator ==(const FVoiceChatDeviceInfo & Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 84–84

```
84 Возвращает Id == Other.Id
```

<a id="sym-561704"></a>

## FVoiceChatDeviceInfo::operator !=

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 85 · function

```
bool FVoiceChatDeviceInfo::operator !=(const FVoiceChatDeviceInfo & Other) const
```

AST · строки 85–85

```
85 Возвращает !operator==(Other)
```

<a id="sym-561705"></a>

## FVoiceChatDeviceInfo::ToDebugString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 87 · function

```
FString FVoiceChatDeviceInfo::ToDebugString() const
```

AST · строки 87–87

```
87 Возвращает FString::Printf(TEXT("DisplayName=[%s] Id=[%s]"), *DisplayName, *Id)
```

<a id="sym-561706"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 90 · function

```
FString LexToString(const FVoiceChatDeviceInfo & DeviceInfo)
```

Возвращает результат DeviceInfo.ToDebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает DeviceInfo.ToDebugString()
```

<a id="sym-561707"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 95 · prototype

```
DECLARE_DELEGATE_OneParam(FOnVoiceChatInitializeCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 95–95

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatInitializeCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561708"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 96 · prototype

```
DECLARE_DELEGATE_OneParam(FOnVoiceChatUninitializeCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatUninitializeCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561709"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 97 · prototype

```
DECLARE_DELEGATE_OneParam(FOnVoiceChatConnectCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 97–97

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatConnectCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561710"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 98 · prototype

```
DECLARE_DELEGATE_OneParam(FOnVoiceChatDisconnectCompleteDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 98–98

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatDisconnectCompleteDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561711"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 99 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatLoginCompleteDelegate,const FString &,const FVoiceChatResult &)
```

Явное объявление · строки 99–99

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatLoginCompleteDelegate,const FString &,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561712"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 100 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatLogoutCompleteDelegate,const FString &,const FVoiceChatResult &)
```

Явное объявление · строки 100–100

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatLogoutCompleteDelegate,const FString &,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561713"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 101 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatChannelJoinCompleteDelegate,const FString &,const FVoiceChatResult &)
```

Явное объявление · строки 101–101

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatChannelJoinCompleteDelegate,const FString &,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561714"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 102 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnVoiceChatChannelLeaveCompleteDelegate,const FString &,const FVoiceChatResult &)
```

Явное объявление · строки 102–102

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnVoiceChatChannelLeaveCompleteDelegate,const FString &,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561715"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 104 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVoiceChatAvailableAudioDevicesChangedDelegate)
```

Явное объявление · строки 104–104

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatAvailableAudioDevicesChangedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-561716"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 105 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVoiceChatReconnectedDelegate)
```

Явное объявление · строки 105–105

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatReconnectedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-561717"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 106 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnVoiceChatConnectedDelegate)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatConnectedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-561718"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 107 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnVoiceChatDisconnectedDelegate,const FVoiceChatResult &)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatDisconnectedDelegate,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561719"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 108 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnVoiceChatLoggedInDelegate,const FString &)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatLoggedInDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561720"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 109 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnVoiceChatLoggedOutDelegate,const FString &)
```

Явное объявление · строки 109–109

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatLoggedOutDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561721"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 110 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnVoiceChatCallStatsUpdatedDelegate,const FVoiceChatCallStats &)
```

Явное объявление · строки 110–110

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatCallStatsUpdatedDelegate,const FVoiceChatCallStats &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561722"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 111 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnVoiceChatCallStatsUpdatedDelegate2,const FString &,const FVoiceChatCallStats &)
```

Явное объявление · строки 111–111

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatCallStatsUpdatedDelegate2,const FString &,const FVoiceChatCallStats &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561723"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 112 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnVoiceChatChannelJoinedDelegate,const FString &)
```

Явное объявление · строки 112–112

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatChannelJoinedDelegate,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-561724"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 113 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnVoiceChatChannelExitedDelegate,const FString &,const FVoiceChatResult &)
```

Явное объявление · строки 113–113

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatChannelExitedDelegate,const FString &,const FVoiceChatResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561725"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 114 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnVoiceChatPlayerAddedDelegate,const FString &,const FString &)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerAddedDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561726"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 115 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnVoiceChatPlayerRemovedDelegate,const FString &,const FString &)
```

Явное объявление · строки 115–115

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerRemovedDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561727"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 116 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVoiceChatPlayerTalkingUpdatedDelegate,const FString &,const FString &,bool)
```

Явное объявление · строки 116–116

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerTalkingUpdatedDelegate,const FString &,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-561728"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 117 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVoiceChatPlayerMuteUpdatedDelegate,const FString &,const FString &,bool)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerMuteUpdatedDelegate,const FString &,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-561729"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 118 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVoiceChatPlayerVolumeUpdatedDelegate,const FString &,const FString &,float)
```

Явное объявление · строки 118–118

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatPlayerVolumeUpdatedDelegate,const FString &,const FString &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-561730"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 120 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVoiceChatRecordSamplesAvailableDelegate,TArrayView<const int16>,int,int)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatRecordSamplesAvailableDelegate,TArrayView<const int16>,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-561731"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 121 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnVoiceChatAfterCaptureAudioReadDelegate2,const FString &,TArrayView<int16>,int,int)
```

Явное объявление · строки 121–121

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatAfterCaptureAudioReadDelegate2,const FString &,TArrayView<int16>,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-561732"></a>

## DECLARE_MULTICAST_DELEGATE_FiveParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 122 · prototype

```
DECLARE_MULTICAST_DELEGATE_FiveParams(FOnVoiceChatBeforeCaptureAudioSentDelegate2,const FString &,TArrayView<const int16>,int,int,bool)
```

Явное объявление · строки 122–122

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatBeforeCaptureAudioSentDelegate2,const FString &,TArrayView<const int16>,int,int,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-561733"></a>

## DECLARE_MULTICAST_DELEGATE_SixParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 123 · prototype

```
DECLARE_MULTICAST_DELEGATE_SixParams(FOnVoiceChatBeforeRecvAudioRenderedDelegate,TArrayView<int16>,int,int,bool,const FString &,const FString &)
```

Явное объявление · строки 123–123

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatBeforeRecvAudioRenderedDelegate,TArrayView<int16>,int,int,bool,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:94  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type, Param6Type))
```

<a id="sym-561734"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 125 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnVoiceChatAfterCaptureAudioReadDelegate,TArrayView<int16>,int,int)
```

Явное объявление · строки 125–125

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatAfterCaptureAudioReadDelegate,TArrayView<int16>,int,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-561735"></a>

## DECLARE_MULTICAST_DELEGATE_FourParams

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 126 · prototype

```
DECLARE_MULTICAST_DELEGATE_FourParams(FOnVoiceChatBeforeCaptureAudioSentDelegate,TArrayView<const int16>,int,int,bool)
```

Явное объявление · строки 126–126

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVoiceChatBeforeCaptureAudioSentDelegate,TArrayView<const int16>,int,int,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-561736"></a>

## IVoiceChatUser::~IVoiceChatUser

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 131 · prototype

```
IVoiceChatUser::~IVoiceChatUser()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561737"></a>

## IVoiceChatUser::SetSetting

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 139 · prototype

```
void IVoiceChatUser::SetSetting(const FString & Name,const FString & Value)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561738"></a>

## IVoiceChatUser::GetSetting

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 148 · prototype

```
FString IVoiceChatUser::GetSetting(const FString & Name)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561739"></a>

## IVoiceChatUser::SetAudioInputVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 155 · prototype

```
void IVoiceChatUser::SetAudioInputVolume(float Volume)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561740"></a>

## IVoiceChatUser::SetAudioOutputVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 162 · prototype

```
void IVoiceChatUser::SetAudioOutputVolume(float Volume)
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561741"></a>

## IVoiceChatUser::GetAudioInputVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 169 · prototype

```
float IVoiceChatUser::GetAudioInputVolume() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561742"></a>

## IVoiceChatUser::GetAudioOutputVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 176 · prototype

```
float IVoiceChatUser::GetAudioOutputVolume() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561743"></a>

## IVoiceChatUser::SetAudioInputDeviceMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 183 · prototype

```
void IVoiceChatUser::SetAudioInputDeviceMuted(bool bIsMuted)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561744"></a>

## IVoiceChatUser::SetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 190 · prototype

```
void IVoiceChatUser::SetAudioOutputDeviceMuted(bool bIsMuted)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561745"></a>

## IVoiceChatUser::GetAudioInputDeviceMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 197 · prototype

```
bool IVoiceChatUser::GetAudioInputDeviceMuted() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561746"></a>

## IVoiceChatUser::GetAudioOutputDeviceMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 204 · prototype

```
bool IVoiceChatUser::GetAudioOutputDeviceMuted() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561747"></a>

## IVoiceChatUser::GetAvailableInputDevices

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 212 · function

```
TArray<FString> IVoiceChatUser::GetAvailableInputDevices() const
```

AST · строки 212–220

```
214 Объявляет — TArray<FString> DeviceNames;
215 Перебор — for (const FVoiceChatDeviceInfo& DeviceInfo : GetAvailableInputDeviceInfos())
217   Вызывает DeviceNames.Emplace(DeviceInfo.DisplayName)
219 Возвращает DeviceNames
```

<a id="sym-561748"></a>

## IVoiceChatUser::GetAvailableInputDeviceInfos

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 227 · prototype

```
TArray<FVoiceChatDeviceInfo> IVoiceChatUser::GetAvailableInputDeviceInfos() const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561749"></a>

## IVoiceChatUser::GetAvailableOutputDevices

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 235 · function

```
TArray<FString> IVoiceChatUser::GetAvailableOutputDevices() const
```

AST · строки 235–243

```
237 Объявляет — TArray<FString> DeviceNames;
238 Перебор — for (const FVoiceChatDeviceInfo& DeviceInfo : GetAvailableOutputDeviceInfos())
240   Вызывает DeviceNames.Emplace(DeviceInfo.DisplayName)
242 Возвращает DeviceNames
```

<a id="sym-561750"></a>

## IVoiceChatUser::GetAvailableOutputDeviceInfos

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 250 · prototype

```
TArray<FVoiceChatDeviceInfo> IVoiceChatUser::GetAvailableOutputDeviceInfos() const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561751"></a>

## IVoiceChatUser::OnVoiceChatAvailableAudioDevicesChanged

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 255 · prototype

```
FOnVoiceChatAvailableAudioDevicesChangedDelegate & IVoiceChatUser::OnVoiceChatAvailableAudioDevicesChanged()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561752"></a>

## IVoiceChatUser::SetInputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 263 · function

```
void IVoiceChatUser::SetInputDevice(const FString & InputDeviceName)
```

AST · строки 263–275

```
265 Объявляет — FString InputDeviceId = InputDeviceName;
266 Перебор — for (const FVoiceChatDeviceInfo& DeviceInfo : GetAvailableInputDeviceInfos())
268   Если (InputDeviceName == DeviceInfo.DisplayName)
270     Записывает в InputDeviceId значение DeviceInfo.Id
271     Выходит из ближайшего цикла или switch — break;
274 Вызывает SetInputDeviceId(InputDeviceId)
```

<a id="sym-561753"></a>

## IVoiceChatUser::SetInputDeviceId

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 282 · prototype

```
void IVoiceChatUser::SetInputDeviceId(const FString & InputDeviceId)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561754"></a>

## IVoiceChatUser::SetOutputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 290 · function

```
void IVoiceChatUser::SetOutputDevice(const FString & OutputDeviceName)
```

AST · строки 290–302

```
292 Объявляет — FString OutputDeviceId = OutputDeviceName;
293 Перебор — for (const FVoiceChatDeviceInfo& DeviceInfo : GetAvailableOutputDeviceInfos())
295   Если (OutputDeviceName == DeviceInfo.DisplayName)
297     Записывает в OutputDeviceId значение DeviceInfo.Id
298     Выходит из ближайшего цикла или switch — break;
301 Вызывает SetOutputDeviceId(OutputDeviceId)
```

<a id="sym-561755"></a>

## IVoiceChatUser::SetOutputDeviceId

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 309 · prototype

```
void IVoiceChatUser::SetOutputDeviceId(const FString & OutputDeviceId)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561756"></a>

## IVoiceChatUser::GetInputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 315 · function

```
FString IVoiceChatUser::GetInputDevice() const
```

AST · строки 315–318

```
317 Возвращает GetInputDeviceInfo().DisplayName
```

<a id="sym-561757"></a>

## IVoiceChatUser::GetInputDeviceInfo

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 323 · prototype

```
FVoiceChatDeviceInfo IVoiceChatUser::GetInputDeviceInfo() const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561758"></a>

## IVoiceChatUser::GetOutputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 329 · function

```
FString IVoiceChatUser::GetOutputDevice() const
```

AST · строки 329–332

```
331 Возвращает GetOutputDeviceInfo().DisplayName
```

<a id="sym-561759"></a>

## IVoiceChatUser::GetOutputDeviceInfo

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 337 · prototype

```
FVoiceChatDeviceInfo IVoiceChatUser::GetOutputDeviceInfo() const
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561760"></a>

## IVoiceChatUser::GetDefaultInputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 343 · function

```
FString IVoiceChatUser::GetDefaultInputDevice() const
```

AST · строки 343–346

```
345 Возвращает GetDefaultInputDeviceInfo().DisplayName
```

<a id="sym-561761"></a>

## IVoiceChatUser::GetDefaultInputDeviceInfo

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 351 · prototype

```
FVoiceChatDeviceInfo IVoiceChatUser::GetDefaultInputDeviceInfo() const
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561762"></a>

## IVoiceChatUser::GetDefaultOutputDevice

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 357 · function

```
FString IVoiceChatUser::GetDefaultOutputDevice() const
```

AST · строки 357–360

```
359 Возвращает GetDefaultOutputDeviceInfo().DisplayName
```

<a id="sym-561763"></a>

## IVoiceChatUser::GetDefaultOutputDeviceInfo

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 365 · prototype

```
FVoiceChatDeviceInfo IVoiceChatUser::GetDefaultOutputDeviceInfo() const
```

Явное объявление · строки 365–365

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561764"></a>

## IVoiceChatUser::Login

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 375 · prototype

```
void IVoiceChatUser::Login(FPlatformUserId PlatformId,const FString & PlayerName,const FString & Credentials,const FOnVoiceChatLoginCompleteDelegate & Delegate)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561765"></a>

## IVoiceChatUser::Logout

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 382 · prototype

```
void IVoiceChatUser::Logout(const FOnVoiceChatLogoutCompleteDelegate & Delegate)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561766"></a>

## IVoiceChatUser::IsLoggingIn

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 389 · prototype

```
bool IVoiceChatUser::IsLoggingIn() const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561767"></a>

## IVoiceChatUser::IsLoggedIn

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 396 · prototype

```
bool IVoiceChatUser::IsLoggedIn() const
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561768"></a>

## IVoiceChatUser::OnVoiceChatLoggedIn

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 401 · prototype

```
FOnVoiceChatLoggedInDelegate & IVoiceChatUser::OnVoiceChatLoggedIn()
```

Явное объявление · строки 401–401

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561769"></a>

## IVoiceChatUser::OnVoiceChatLoggedOut

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 406 · prototype

```
FOnVoiceChatLoggedOutDelegate & IVoiceChatUser::OnVoiceChatLoggedOut()
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561770"></a>

## IVoiceChatUser::GetLoggedInPlayerName

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 413 · prototype

```
FString IVoiceChatUser::GetLoggedInPlayerName() const
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561771"></a>

## IVoiceChatUser::BlockPlayers

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 425 · prototype

```
void IVoiceChatUser::BlockPlayers(const TArray<FString> & PlayerNames)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561772"></a>

## IVoiceChatUser::UnblockPlayers

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 432 · prototype

```
void IVoiceChatUser::UnblockPlayers(const TArray<FString> & PlayerNames)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561773"></a>

## IVoiceChatUser::JoinChannel

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 443 · prototype

```
void IVoiceChatUser::JoinChannel(const FString & ChannelName,const FString & ChannelCredentials,EVoiceChatChannelType ChannelType,const FOnVoiceChatChannelJoinCompleteDelegate & Delegate,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561774"></a>

## IVoiceChatUser::LeaveChannel

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 451 · prototype

```
void IVoiceChatUser::LeaveChannel(const FString & ChannelName,const FOnVoiceChatChannelLeaveCompleteDelegate & Delegate)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561775"></a>

## IVoiceChatUser::OnVoiceChatChannelJoined

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 456 · prototype

```
FOnVoiceChatChannelJoinedDelegate & IVoiceChatUser::OnVoiceChatChannelJoined()
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561776"></a>

## IVoiceChatUser::OnVoiceChatChannelExited

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 461 · prototype

```
FOnVoiceChatChannelExitedDelegate & IVoiceChatUser::OnVoiceChatChannelExited()
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561777"></a>

## IVoiceChatUser::OnVoiceChatCallStatsUpdated

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 467 · prototype

```
FOnVoiceChatCallStatsUpdatedDelegate & IVoiceChatUser::OnVoiceChatCallStatsUpdated()
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561778"></a>

## IVoiceChatUser::OnVoiceChatCallStatsUpdated2

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 474 · prototype

```
FOnVoiceChatCallStatsUpdatedDelegate2 & IVoiceChatUser::OnVoiceChatCallStatsUpdated2()
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561779"></a>

## IVoiceChatUser::GetChannelCallStats

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 481 · prototype

```
TOptional<FVoiceChatCallStats> IVoiceChatUser::GetChannelCallStats(const FString & ChannelName) const
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561780"></a>

## IVoiceChatUser::Set3DPosition

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 489 · prototype

```
void IVoiceChatUser::Set3DPosition(const FString & ChannelName,const FVector & Position)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561781"></a>

## IVoiceChatUser::GetChannels

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 496 · prototype

```
TArray<FString> IVoiceChatUser::GetChannels() const
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561782"></a>

## IVoiceChatUser::GetPlayersInChannel

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 504 · prototype

```
TArray<FString> IVoiceChatUser::GetPlayersInChannel(const FString & ChannelName) const
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561783"></a>

## IVoiceChatUser::GetChannelType

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 512 · prototype

```
EVoiceChatChannelType IVoiceChatUser::GetChannelType(const FString & ChannelName) const
```

Явное объявление · строки 512–512

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561784"></a>

## IVoiceChatUser::OnVoiceChatPlayerAdded

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 517 · prototype

```
FOnVoiceChatPlayerAddedDelegate & IVoiceChatUser::OnVoiceChatPlayerAdded()
```

Явное объявление · строки 517–517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561785"></a>

## IVoiceChatUser::OnVoiceChatPlayerRemoved

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 522 · prototype

```
FOnVoiceChatPlayerRemovedDelegate & IVoiceChatUser::OnVoiceChatPlayerRemoved()
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561786"></a>

## IVoiceChatUser::IsPlayerTalking

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 528 · prototype

```
bool IVoiceChatUser::IsPlayerTalking(const FString & PlayerName) const
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561787"></a>

## IVoiceChatUser::OnVoiceChatPlayerTalkingUpdated

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 533 · prototype

```
FOnVoiceChatPlayerTalkingUpdatedDelegate & IVoiceChatUser::OnVoiceChatPlayerTalkingUpdated()
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561788"></a>

## IVoiceChatUser::SetPlayerMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 541 · prototype

```
void IVoiceChatUser::SetPlayerMuted(const FString & PlayerName,bool bMuted)
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561789"></a>

## IVoiceChatUser::IsPlayerMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 547 · prototype

```
bool IVoiceChatUser::IsPlayerMuted(const FString & PlayerName) const
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561790"></a>

## IVoiceChatUser::SetChannelPlayerMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 558 · prototype

```
void IVoiceChatUser::SetChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName,bool bAudioMuted)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561791"></a>

## IVoiceChatUser::IsChannelPlayerMuted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 565 · prototype

```
bool IVoiceChatUser::IsChannelPlayerMuted(const FString & ChannelName,const FString & PlayerName) const
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561792"></a>

## IVoiceChatUser::OnVoiceChatPlayerMuteUpdated

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 570 · prototype

```
FOnVoiceChatPlayerMuteUpdatedDelegate & IVoiceChatUser::OnVoiceChatPlayerMuteUpdated()
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561793"></a>

## IVoiceChatUser::SetPlayerVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 578 · prototype

```
void IVoiceChatUser::SetPlayerVolume(const FString & PlayerName,float Volume)
```

Явное объявление · строки 578–578

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561794"></a>

## IVoiceChatUser::GetPlayerVolume

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 584 · prototype

```
float IVoiceChatUser::GetPlayerVolume(const FString & PlayerName) const
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561795"></a>

## IVoiceChatUser::OnVoiceChatPlayerVolumeUpdated

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 589 · prototype

```
FOnVoiceChatPlayerVolumeUpdatedDelegate & IVoiceChatUser::OnVoiceChatPlayerVolumeUpdated()
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561796"></a>

## IVoiceChatUser::TransmitToAllChannels

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 594 · prototype

```
void IVoiceChatUser::TransmitToAllChannels()
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561797"></a>

## IVoiceChatUser::TransmitToNoChannels

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 599 · prototype

```
void IVoiceChatUser::TransmitToNoChannels()
```

Явное объявление · строки 599–599

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561798"></a>

## IVoiceChatUser::TransmitToSpecificChannels

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 605 · prototype

```
void IVoiceChatUser::TransmitToSpecificChannels(const TSet<FString> & ChannelNames)
```

Явное объявление · строки 605–605

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561799"></a>

## IVoiceChatUser::AddSpecificChannelsToTransmit

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 611 · function

```
void IVoiceChatUser::AddSpecificChannelsToTransmit(const TSet<FString> & ChannelNames)
```

AST · строки 611–611

```
611 Вызывает TransmitToSpecificChannels(GetTransmitChannels().Union(ChannelNames))
```

<a id="sym-561800"></a>

## IVoiceChatUser::RemoveSpecificChannelsFromTransmit

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 617 · function

```
void IVoiceChatUser::RemoveSpecificChannelsFromTransmit(const TSet<FString> & ChannelNames)
```

AST · строки 617–617

```
617 Вызывает TransmitToSpecificChannels(GetTransmitChannels().Difference(ChannelNames))
```

<a id="sym-561801"></a>

## IVoiceChatUser::GetTransmitMode

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 624 · prototype

```
EVoiceChatTransmitMode IVoiceChatUser::GetTransmitMode() const
```

Явное объявление · строки 624–624

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561802"></a>

## IVoiceChatUser::GetTransmitChannels

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 631 · prototype

```
TSet<FString> IVoiceChatUser::GetTransmitChannels() const
```

Явное объявление · строки 631–631

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561803"></a>

## IVoiceChatUser::StartRecording

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 640 · prototype

```
FDelegateHandle IVoiceChatUser::StartRecording(const FOnVoiceChatRecordSamplesAvailableDelegate::FDelegate & Delegate)
```

Явное объявление · строки 640–640

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561804"></a>

## IVoiceChatUser::StopRecording

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 647 · prototype

```
void IVoiceChatUser::StopRecording(FDelegateHandle Handle)
```

Явное объявление · строки 647–647

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561805"></a>

## IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 652 · prototype

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate & Delegate)
```

Явное объявление · строки 652–652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561806"></a>

## IVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 653 · prototype

```
void IVoiceChatUser::UnregisterOnVoiceChatAfterCaptureAudioReadDelegate(FDelegateHandle Handle)
```

Явное объявление · строки 653–653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561807"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 655 · prototype

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate & Delegate)
```

Явное объявление · строки 655–655

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561808"></a>

## IVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 656 · prototype

```
void IVoiceChatUser::UnregisterOnVoiceChatBeforeCaptureAudioSentDelegate(FDelegateHandle Handle)
```

Явное объявление · строки 656–656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561809"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 658 · prototype

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561810"></a>

## IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 659 · prototype

```
void IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(FDelegateHandle Handle)
```

Явное объявление · строки 659–659

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561811"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 661 · prototype

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561812"></a>

## IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 662 · prototype

```
void IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvUnmixedAudioRenderedDelegate(FDelegateHandle Handle)
```

Явное объявление · строки 662–662

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561813"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeRecvAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 665 · function

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatBeforeRecvAudioRenderedDelegate(const FOnVoiceChatBeforeRecvAudioRenderedDelegate::FDelegate & Delegate)
```

Возвращает результат RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate с аргументами Delegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–668

```
667 Возвращает RegisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Delegate)
```

<a id="sym-561814"></a>

## IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvAudioRenderedDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 670 · function

```
void IVoiceChatUser::UnregisterOnVoiceChatBeforeRecvAudioRenderedDelegate(FDelegateHandle Handle)
```

Передаёт управление UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 670–673

```
672 Вызывает UnregisterOnVoiceChatBeforeRecvMixedAudioRenderedDelegate(Handle)
```

<a id="sym-561815"></a>

## IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 676 · function

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate(const FOnVoiceChatAfterCaptureAudioReadDelegate::FDelegate & Delegate)
```

AST · строки 676–682

```
678 Возвращает RegisterOnVoiceChatAfterCaptureAudioReadDelegate(FOnVoiceChatAfterCaptureAudioReadDelegate2::FDelegate::CreateLambda([Delegate](const FString& /* ChannelName */, TArrayView<int16> PcmSamples, int SampleRate, int Channels) { Delegate.ExecuteIfBound(PcmSamples, SampleRate, Channels); }))
```

<a id="sym-561816"></a>

## IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate::__anon5936d78e0102

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 679 · function

```
IVoiceChatUser::RegisterOnVoiceChatAfterCaptureAudioReadDelegate::__anon5936d78e0102(const FString& , TArrayView<int16> PcmSamples, int SampleRate, int Channels)
```

Лямбда AST · строки 679–681

```
678 Захват лямбды — [Delegate]
680 Вызывает Delegate.ExecuteIfBound(PcmSamples, SampleRate, Channels)
```

<a id="sym-561817"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 685 · function

```
FDelegateHandle IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(const FOnVoiceChatBeforeCaptureAudioSentDelegate::FDelegate & Delegate)
```

AST · строки 685–691

```
687 Возвращает RegisterOnVoiceChatBeforeCaptureAudioSentDelegate(FOnVoiceChatBeforeCaptureAudioSentDelegate2::FDelegate::CreateLambda([Delegate](const FString& /* ChannelName */, TArrayView<const int16> PcmSamples, int SampleRate, int Channels, bool bIsSpeaking) { Delegate.ExecuteIfBound(PcmSamples, SampleRate, Channels, bIsSpeaking); }))
```

<a id="sym-561818"></a>

## IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate::__anon5936d78e0202

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 688 · function

```
IVoiceChatUser::RegisterOnVoiceChatBeforeCaptureAudioSentDelegate::__anon5936d78e0202(const FString& , TArrayView<const int16> PcmSamples, int SampleRate, int Channels, bool bIsSpeaking)
```

Лямбда AST · строки 688–690

```
687 Захват лямбды — [Delegate]
689 Вызывает Delegate.ExecuteIfBound(PcmSamples, SampleRate, Channels, bIsSpeaking)
```

<a id="sym-561819"></a>

## IVoiceChatUser::InsecureGetLoginToken

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 696 · prototype

```
FString IVoiceChatUser::InsecureGetLoginToken(const FString & PlayerName)
```

Явное объявление · строки 696–696

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561820"></a>

## IVoiceChatUser::InsecureGetJoinToken

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 697 · prototype

```
FString IVoiceChatUser::InsecureGetJoinToken(const FString & ChannelName,EVoiceChatChannelType ChannelType,TOptional<FVoiceChatChannel3dProperties> Channel3dProperties=TOptional<FVoiceChatChannel3dProperties> ())
```

Явное объявление · строки 697–697

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561821"></a>

## IVoiceChat::Get

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 707 · function

```
IVoiceChat * IVoiceChat::Get()
```

AST · строки 707–714

```
709 Если (IModularFeatures::Get().IsModularFeatureAvailable(GetModularFeatureName()))
711   Возвращает &IModularFeatures::Get().GetModularFeature<IVoiceChat>(GetModularFeatureName())
713 Возвращает nullptr
```

<a id="sym-561822"></a>

## IVoiceChat::GetModularFeatureName

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 716 · function

```
FName IVoiceChat::GetModularFeatureName()
```

AST · строки 716–720

```
718 Объявляет — static FName FeatureName = FName(TEXT("VoiceChat"));
719 Возвращает FeatureName
```

<a id="sym-561823"></a>

## IVoiceChat::Initialize

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 725 · prototype

```
bool IVoiceChat::Initialize()
```

Явное объявление · строки 725–725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561824"></a>

## IVoiceChat::Initialize

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 730 · prototype

```
void IVoiceChat::Initialize(const FOnVoiceChatInitializeCompleteDelegate & Delegate)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561825"></a>

## IVoiceChat::Uninitialize

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 735 · prototype

```
bool IVoiceChat::Uninitialize()
```

Явное объявление · строки 735–735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561826"></a>

## IVoiceChat::Uninitialize

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 740 · prototype

```
void IVoiceChat::Uninitialize(const FOnVoiceChatUninitializeCompleteDelegate & Delegate)
```

Явное объявление · строки 740–740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561827"></a>

## IVoiceChat::IsInitialized

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 747 · prototype

```
bool IVoiceChat::IsInitialized() const
```

Явное объявление · строки 747–747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561828"></a>

## IVoiceChat::Connect

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 754 · prototype

```
void IVoiceChat::Connect(const FOnVoiceChatConnectCompleteDelegate & Delegate)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561829"></a>

## IVoiceChat::Disconnect

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 761 · prototype

```
void IVoiceChat::Disconnect(const FOnVoiceChatDisconnectCompleteDelegate & Delegate)
```

Явное объявление · строки 761–761

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561830"></a>

## IVoiceChat::IsConnecting

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 768 · prototype

```
bool IVoiceChat::IsConnecting() const
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561831"></a>

## IVoiceChat::IsConnected

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 775 · prototype

```
bool IVoiceChat::IsConnected() const
```

Явное объявление · строки 775–775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561832"></a>

## IVoiceChat::OnVoiceChatConnected

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 780 · prototype

```
FOnVoiceChatConnectedDelegate & IVoiceChat::OnVoiceChatConnected()
```

Явное объявление · строки 780–780

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561833"></a>

## IVoiceChat::OnVoiceChatDisconnected

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 785 · prototype

```
FOnVoiceChatDisconnectedDelegate & IVoiceChat::OnVoiceChatDisconnected()
```

Явное объявление · строки 785–785

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561834"></a>

## IVoiceChat::OnVoiceChatReconnected

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 792 · prototype

```
FOnVoiceChatReconnectedDelegate & IVoiceChat::OnVoiceChatReconnected()
```

Явное объявление · строки 792–792

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561835"></a>

## IVoiceChat::CreateUser

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 799 · prototype

```
IVoiceChatUser * IVoiceChat::CreateUser()
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561836"></a>

## IVoiceChat::ReleaseUser

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChat.h, строка 806 · prototype

```
void IVoiceChat::ReleaseUser(IVoiceChatUser * VoiceChatUser)
```

Явное объявление · строки 806–806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561837"></a>

## VoiceChat::Errors::NotEnabled

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 12 · function

```
FVoiceChatResult VoiceChat::Errors::NotEnabled()
```

AST · строки 12–12

```
12 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("not_enabled"))
```

<a id="sym-561838"></a>

## VoiceChat::Errors::NotInitialized

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 13 · function

```
FVoiceChatResult VoiceChat::Errors::NotInitialized()
```

AST · строки 13–13

```
13 Возвращает VOICECHAT_ERROR(EVoiceChatResult::NotInitialized, TEXT("not_initialized"))
```

<a id="sym-561839"></a>

## VoiceChat::Errors::NotConnected

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 14 · function

```
FVoiceChatResult VoiceChat::Errors::NotConnected()
```

AST · строки 14–14

```
14 Возвращает VOICECHAT_ERROR(EVoiceChatResult::NotConnected, TEXT("not_connected"))
```

<a id="sym-561840"></a>

## VoiceChat::Errors::NotLoggedIn

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 15 · function

```
FVoiceChatResult VoiceChat::Errors::NotLoggedIn()
```

AST · строки 15–15

```
15 Возвращает VOICECHAT_ERROR(EVoiceChatResult::NotLoggedIn, TEXT("not_logged_in"))
```

<a id="sym-561841"></a>

## VoiceChat::Errors::NotPermitted

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 17 · function

```
FVoiceChatResult VoiceChat::Errors::NotPermitted()
```

AST · строки 17–17

```
17 Возвращает VOICECHAT_ERROR(EVoiceChatResult::NotPermitted, TEXT("not_permitted"))
```

<a id="sym-561842"></a>

## VoiceChat::Errors::Throttled

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 18 · function

```
FVoiceChatResult VoiceChat::Errors::Throttled()
```

AST · строки 18–18

```
18 Возвращает VOICECHAT_ERROR(EVoiceChatResult::Throttled, TEXT("throttled"))
```

<a id="sym-561843"></a>

## VoiceChat::Errors::InvalidState

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 20 · function

```
FVoiceChatResult VoiceChat::Errors::InvalidState()
```

AST · строки 20–20

```
20 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("invalid_state"))
```

<a id="sym-561844"></a>

## VoiceChat::Errors::MissingConfig

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 21 · function

```
FVoiceChatResult VoiceChat::Errors::MissingConfig()
```

AST · строки 21–21

```
21 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("missing_config"))
```

<a id="sym-561845"></a>

## VoiceChat::Errors::AlreadyInProgress

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 22 · function

```
FVoiceChatResult VoiceChat::Errors::AlreadyInProgress()
```

AST · строки 22–22

```
22 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("already_in_progress"))
```

<a id="sym-561846"></a>

## VoiceChat::Errors::DisconnectInProgress

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 23 · function

```
FVoiceChatResult VoiceChat::Errors::DisconnectInProgress()
```

AST · строки 23–23

```
23 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("disconnect_in_progress"))
```

<a id="sym-561847"></a>

## VoiceChat::Errors::OtherUserLoggedIn

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 24 · function

```
FVoiceChatResult VoiceChat::Errors::OtherUserLoggedIn()
```

AST · строки 24–24

```
24 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("other_user_logged_in"))
```

<a id="sym-561848"></a>

## VoiceChat::Errors::NotInChannel

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 25 · function

```
FVoiceChatResult VoiceChat::Errors::NotInChannel()
```

AST · строки 25–25

```
25 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("not_in_channel"))
```

<a id="sym-561849"></a>

## VoiceChat::Errors::ChannelJoinInProgress

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 26 · function

```
FVoiceChatResult VoiceChat::Errors::ChannelJoinInProgress()
```

AST · строки 26–26

```
26 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("channel_join_in_progress"))
```

<a id="sym-561850"></a>

## VoiceChat::Errors::ChannelLeaveInProgress

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 27 · function

```
FVoiceChatResult VoiceChat::Errors::ChannelLeaveInProgress()
```

AST · строки 27–27

```
27 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("channel_leave_in_progress"))
```

<a id="sym-561851"></a>

## VoiceChat::Errors::PlatformPartyChatActive

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 28 · function

```
FVoiceChatResult VoiceChat::Errors::PlatformPartyChatActive()
```

AST · строки 28–28

```
28 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidState, TEXT("platform_party_chat_active"))
```

<a id="sym-561852"></a>

## VoiceChat::Errors::InvalidArgument

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 30 · function

```
FVoiceChatResult VoiceChat::Errors::InvalidArgument(const FString & ErrorDesc=FString ())
```

AST · строки 30–30

```
30 Возвращает VOICECHAT_ERROR(EVoiceChatResult::InvalidArgument, TEXT("invalid_argument"), ErrorDesc)
```

<a id="sym-561853"></a>

## VoiceChat::Errors::CredentialsInvalid

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 31 · function

```
FVoiceChatResult VoiceChat::Errors::CredentialsInvalid(const FString & ErrorDesc=FString ())
```

AST · строки 31–31

```
31 Возвращает VOICECHAT_ERROR(EVoiceChatResult::CredentialsInvalid, TEXT("credentials_invalid"), ErrorDesc)
```

<a id="sym-561854"></a>

## VoiceChat::Errors::CredentialsExpired

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 32 · function

```
FVoiceChatResult VoiceChat::Errors::CredentialsExpired()
```

AST · строки 32–32

```
32 Возвращает VOICECHAT_ERROR(EVoiceChatResult::CredentialsExpired, TEXT("credentials_expired"))
```

<a id="sym-561855"></a>

## VoiceChat::Errors::ClientTimeout

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 34 · function

```
FVoiceChatResult VoiceChat::Errors::ClientTimeout()
```

AST · строки 34–34

```
34 Возвращает VOICECHAT_ERROR(EVoiceChatResult::ClientTimeout, TEXT("client_timeout"))
```

<a id="sym-561856"></a>

## VoiceChat::Errors::ServerTimeout

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 35 · function

```
FVoiceChatResult VoiceChat::Errors::ServerTimeout()
```

AST · строки 35–35

```
35 Возвращает VOICECHAT_ERROR(EVoiceChatResult::ServerTimeout, TEXT("server_timeout"))
```

<a id="sym-561857"></a>

## VoiceChat::Errors::DnsFailure

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 36 · function

```
FVoiceChatResult VoiceChat::Errors::DnsFailure()
```

AST · строки 36–36

```
36 Возвращает VOICECHAT_ERROR(EVoiceChatResult::DnsFailure, TEXT("dns_failure"))
```

<a id="sym-561858"></a>

## VoiceChat::Errors::ConnectionFailure

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatErrors.h, строка 37 · function

```
FVoiceChatResult VoiceChat::Errors::ConnectionFailure()
```

AST · строки 37–37

```
37 Возвращает VOICECHAT_ERROR(EVoiceChatResult::ConnectionFailure, TEXT("connection_failure"))
```

<a id="sym-561859"></a>

## FVoiceChatResult::IsSuccess

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 45 · function

```
bool FVoiceChatResult::IsSuccess() const
```

Результат определяет оператор == для левого операнда ResultCode и правого операнда EVoiceChatResult::Success.

AST · строки 45–45

```
45 Возвращает ResultCode == EVoiceChatResult::Success
```

<a id="sym-561860"></a>

## FVoiceChatResult::operator ==

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 47 · function

```
bool FVoiceChatResult::operator ==(const FVoiceChatResult & Other) const
```

AST · строки 47–50

```
49 Возвращает ResultCode == Other.ResultCode && ErrorCode == Other.ErrorCode
```

<a id="sym-561861"></a>

## FVoiceChatResult::operator !=

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 52 · function

```
bool FVoiceChatResult::operator !=(const FVoiceChatResult & Other) const
```

AST · строки 52–55

```
54 Возвращает !(FVoiceChatResult::operator==(Other))
```

<a id="sym-561862"></a>

## FVoiceChatResult::FVoiceChatResult

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 57 · function

```
FVoiceChatResult::FVoiceChatResult(EVoiceChatResult ResultCode)
```

AST · строки 57–57

```
57 Инициализирует — : ResultCode(ResultCode)
57 Пустое тело функции.
```

<a id="sym-561863"></a>

## FVoiceChatResult::FVoiceChatResult

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 58 · function

```
FVoiceChatResult::FVoiceChatResult(EVoiceChatResult ResultCode,const FString & ErrorCode)
```

AST · строки 58–58

```
58 Инициализирует — : ResultCode(ResultCode), ErrorCode(ErrorCode)
58 Пустое тело функции.
```

<a id="sym-561864"></a>

## FVoiceChatResult::FVoiceChatResult

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 59 · function

```
FVoiceChatResult::FVoiceChatResult(EVoiceChatResult ResultCode,const FString & ErrorCode,const FString & ErrorDesc)
```

AST · строки 59–59

```
59 Инициализирует — : ResultCode(ResultCode), ErrorCode(ErrorCode), ErrorDesc(ErrorDesc)
59 Пустое тело функции.
```

<a id="sym-561865"></a>

## FVoiceChatResult::FVoiceChatResult

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 60 · function

```
FVoiceChatResult::FVoiceChatResult(EVoiceChatResult ResultCode,const FString & ErrorCode,int ErrorNum)
```

AST · строки 60–60

```
60 Инициализирует — : ResultCode(ResultCode), ErrorCode(ErrorCode), ErrorNum(ErrorNum)
60 Пустое тело функции.
```

<a id="sym-561866"></a>

## FVoiceChatResult::FVoiceChatResult

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 61 · function

```
FVoiceChatResult::FVoiceChatResult(EVoiceChatResult ResultCode,const FString & ErrorCode,int ErrorNum,const FString & ErrorDesc)
```

AST · строки 61–61

```
61 Инициализирует — : ResultCode(ResultCode), ErrorCode(ErrorCode), ErrorDesc(ErrorDesc)
61 Пустое тело функции.
```

<a id="sym-561867"></a>

## FVoiceChatResult::CreateSuccess

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 63 · function

```
FVoiceChatResult FVoiceChatResult::CreateSuccess()
```

Возвращает результат FVoiceChatResult с аргументами EVoiceChatResult::Success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FVoiceChatResult(EVoiceChatResult::Success)
```

<a id="sym-561868"></a>

## FVoiceChatResult::CreateError

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 66 · function

```
FVoiceChatResult FVoiceChatResult::CreateError(const FString & ErrorNamespace,EVoiceChatResult ResultCode,const FString & ErrorCode,const FString & ErrorDesc=FString ())
```

AST · строки 66–78

```
68 Объявляет — FVoiceChatResult Error(ResultCode, ErrorCode, ErrorDesc);
69 Если (!Error.ErrorCode.IsEmpty() && !Error.ErrorCode.StartsWith(TEXT("errors.com.")))
71   Объявляет — FString NamespacedError = ErrorNamespace;
72   Обновляет NamespacedError операцией += с TEXT(".")
73   Обновляет NamespacedError операцией += с MoveTemp(Error.ErrorCode)
74   Записывает в Error.ErrorCode значение MoveTemp(NamespacedError)
77 Возвращает Error
```

<a id="sym-561869"></a>

## FVoiceChatResult::CreateError

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 81 · function

```
FVoiceChatResult FVoiceChatResult::CreateError(const FString & ErrorNamespace,EVoiceChatResult ResultCode,const FString & ErrorCode,int ErrorNum,const FString & ErrorDesc=FString ())
```

AST · строки 81–86

```
83 Объявляет — FVoiceChatResult Error = CreateError(ErrorNamespace, ResultCode, ErrorCode, ErrorDesc);
84 Записывает в Error.ErrorNum значение ErrorNum
85 Возвращает Error
```

<a id="sym-561870"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 89 · function

```
FString LexToString(const EVoiceChatResult Result)
```

AST · строки 89–116

```
91 Выбор ветви — switch (Result)
93   Ветка EVoiceChatResult::Success
93     Возвращает TEXT("Success")
95   Ветка EVoiceChatResult::InvalidState
95     Возвращает TEXT("InvalidState")
96   Ветка EVoiceChatResult::NotInitialized
96     Возвращает TEXT("NotInitialized")
97   Ветка EVoiceChatResult::NotConnected
97     Возвращает TEXT("NotConnected")
98   Ветка EVoiceChatResult::NotLoggedIn
98     Возвращает TEXT("NotLoggedIn")
99   Ветка EVoiceChatResult::NotPermitted
99     Возвращает TEXT("NotPermitted")
100   Ветка EVoiceChatResult::Throttled
100     Возвращает TEXT("Throttled")
102   Ветка EVoiceChatResult::InvalidArgument
102     Возвращает TEXT("InvalidArgument")
103   Ветка EVoiceChatResult::CredentialsInvalid
103     Возвращает TEXT("AccessTokenInvalid")
104   Ветка EVoiceChatResult::CredentialsExpired
104     Возвращает TEXT("AccessTokenExpired")
106   Ветка EVoiceChatResult::ClientTimeout
106     Возвращает TEXT("ClientTimeout")
107   Ветка EVoiceChatResult::ServerTimeout
107     Возвращает TEXT("ServerTimeout")
108   Ветка EVoiceChatResult::DnsFailure
108     Возвращает TEXT("DnsFailure")
109   Ветка EVoiceChatResult::ConnectionFailure
109     Возвращает TEXT("ConnectionFailure")
111   Ветка EVoiceChatResult::ImplementationError
111     Возвращает TEXT("ImplementationError")
112   Ветка default
113     Вызывает checkNoEntry()
114     Возвращает TEXT("UNKNOWN")
```

<a id="sym-561871"></a>

## LexToString

Plugins/Online/VoiceChat/VoiceChat/Source/Public/VoiceChatResult.h, строка 118 · function

```
FString LexToString(const FVoiceChatResult & Result)
```

AST · строки 118–132

```
120 Если (Result.IsSuccess())
122   Возвращает TEXT("Success")
124 Иначе
124   Если (Result.ErrorDesc.IsEmpty())
126     Возвращает FString::Printf(TEXT("Failed with ResultCode=[%s], ErrorCode=[%s]"), *LexToString(Result.ResultCode), *Result.ErrorCode)
128   Иначе
130     Возвращает FString::Printf(TEXT("Failed with ResultCode=[%s], ErrorCode=[%s], ErrorDesc=[%s]"), *LexToString(Result.ResultCode), *Result.ErrorCode, *Result.ErrorDesc)
```

<a id="sym-561872"></a>

## UE::Jni::FWebAuth::handleAuthSessionResponse

Plugins/Online/WebAuth/Source/Private/Android/AndroidJniWebAuth.h, строка 15 · prototype

```
void JNICALL UE::Jni::FWebAuth::handleAuthSessionResponse(JNIEnv * env,jobject thiz,jstring redirectURL)
```

[Разбор связанной реализации](symbols-0562.md#sym-561881)

<a id="sym-561873"></a>

## AndroidWebAuthPtr

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 11 · prototype

```
TAtomic<FAndroidWebAuth * > AndroidWebAuthPtr(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-561874"></a>

## FAndroidWebAuth::AuthSessionWithURL

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 16 · function

```
bool FAndroidWebAuth::AuthSessionWithURL(const FString & UrlStr,const FString & SchemeStr,const FWebAuthSessionCompleteDelegate & Delegate)
```

AST · строки 16–35

```
18 Объявляет — bool bSessionInProgress = false;
20 Ветка препроцессора — #if USE_ANDROID_JNI
21   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
23     Объявляет — auto JUrlStr = FJavaHelper::ToJavaString(Env, UrlStr);
24     Объявляет — static jmethodID AndroidThunkJava_StartAuthSession = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_StartAuthSession", "(Ljava/lang/String;)V", false);
25     Вызывает check(AndroidThunkJava_StartAuthSession != NULL)
27     Записывает в AuthSessionCompleteDelegate значение Delegate
28     Записывает в bSessionInProgress значение true
30     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_StartAuthSession, *JUrlStr)
34 Возвращает bSessionInProgress
```

<a id="sym-561875"></a>

## FAndroidWebAuth::OnAuthSessionComplete

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 37 · function

```
void FAndroidWebAuth::OnAuthSessionComplete(const FString & RedirectURL,bool bHasResponse)
```

AST · строки 37–41

```
39 Вызывает AuthSessionCompleteDelegate.ExecuteIfBound(RedirectURL, bHasResponse)
40 Записывает в AuthSessionCompleteDelegate значение nullptr
```

<a id="sym-561876"></a>

## FAndroidWebAuth::SaveCredentials

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 43 · function

```
bool FAndroidWebAuth::SaveCredentials(const FString & IdStr,const FString & TokenStr,const FString & EnvironmentNameStr)
```

AST · строки 43–73

```
45 Ветка препроцессора — #if USE_ANDROID_JNI
46   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
48     Объявляет — auto Id = FJavaHelper::ToJavaString(Env, IdStr);
49     Объявляет — auto Token = FJavaHelper::ToJavaString(Env, TokenStr);
50     Объявляет — auto EnvironmentName = FJavaHelper::ToJavaString(Env, EnvironmentNameStr);
53     Если (IdStr.IsEmpty() || TokenStr.IsEmpty())
55       Объявляет — static jmethodID AndroidThunkJava_WebAuthClearCredentials = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_WebAuthClearCredentials", "(Ljava/lang/String;)V", false);
56       Вызывает check(AndroidThunkJava_WebAuthClearCredentials != NULL)
58       Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_WebAuthClearCredentials, *EnvironmentName)
59       Возвращает true
61     Иначе
63       Объявляет — static jmethodID AndroidThunkJava_WebAuthStoreCredentials = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_WebAuthStoreCredentials", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", false);
64       Вызывает check(AndroidThunkJava_WebAuthStoreCredentials != NULL)
66       Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_WebAuthStoreCredentials, *Id, *Token, *EnvironmentName)
67       Возвращает true
72 Возвращает false
```

<a id="sym-561877"></a>

## FAndroidWebAuth::LoadCredentials

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 75 · function

```
bool FAndroidWebAuth::LoadCredentials(FString & OutIdStr,FString & OutTokenStr,const FString & EnvironmentNameStr)
```

AST · строки 75–95

```
77 Ветка препроцессора — #if USE_ANDROID_JNI
78   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
80     Объявляет — auto EnvironmentName = FJavaHelper::ToJavaString(Env, EnvironmentNameStr);
82     Объявляет — static jmethodID AndroidThunkJava_WebAuthGetId = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_WebAuthGetId", "(Ljava/lang/String;)Ljava/lang/String;", false);
83     Вызывает check(AndroidThunkJava_WebAuthGetId != NULL)
84     Записывает в OutIdStr значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_WebAuthGetId, *EnvironmentName))
86     Объявляет — static jmethodID AndroidThunkJava_WebAuthGetToken = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_WebAuthGetToken", "(Ljava/lang/String;)Ljava/lang/String;", false);
87     Вызывает check(AndroidThunkJava_WebAuthGetToken != NULL)
88     Записывает в OutTokenStr значение FJavaHelper::FStringFromLocalRef(Env, (jstring)FJavaWrapper::CallObjectMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_WebAuthGetToken, *EnvironmentName))
90     Возвращает true
94 Возвращает false
```

<a id="sym-561878"></a>

## FAndroidWebAuth::DeleteLoginCookies

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 97 · function

```
void FAndroidWebAuth::DeleteLoginCookies(const FString & PrefixStr,const FString & SchemeStr,const FString & DomainStr,const FString & PathStr)
```

AST · строки 97–118

```
99 Ветка препроцессора — #if USE_ANDROID_JNI
100   Если (JNIEnv* Env = FAndroidApplication::GetJavaEnv())
102     Объявляет — auto Prefix = FJavaHelper::ToJavaString(Env, PrefixStr);
103     Объявляет — auto Scheme = FJavaHelper::ToJavaString(Env, SchemeStr);
104     Объявляет — auto Domain = FJavaHelper::ToJavaString(Env, DomainStr);
105     Объявляет — auto Path = FJavaHelper::ToJavaString(Env, PathStr);
107     Объявляет — static jmethodID AndroidThunkJava_WebAuthDeleteLoginCookies = FJavaWrapper::FindMethod(Env, FJavaWrapper::GameActivityClassID, "AndroidThunkJava_WebAuthDeleteLoginCookies", "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V", false);
108     Вызывает check(AndroidThunkJava_WebAuthDeleteLoginCookies != NULL)
109     Если (AndroidThunkJava_WebAuthDeleteLoginCookies == NULL)
113       Завершает вызов без значения
115     Вызывает FJavaWrapper::CallVoidMethod(Env, FJavaWrapper::GameActivityThis, AndroidThunkJava_WebAuthDeleteLoginCookies, *Prefix, *Scheme, *Domain, *Path)
```

<a id="sym-561879"></a>

## FAndroidWebAuth::FAndroidWebAuth

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 120 · function

```
FAndroidWebAuth::FAndroidWebAuth()
```

AST · строки 120–124

```
121 Инициализирует — : AuthSessionCompleteDelegate(nullptr)
123 Вызывает verify(AndroidWebAuthPtr.Exchange(this) == nullptr)
```

<a id="sym-561880"></a>

## FAndroidWebAuth::~FAndroidWebAuth

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 126 · function

```
FAndroidWebAuth::~FAndroidWebAuth()
```

AST · строки 126–129

```
128 Вызывает verify(AndroidWebAuthPtr.Exchange(nullptr) == this)
```

<a id="sym-561881"></a>

## UE::Jni::FWebAuth::handleAuthSessionResponse

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 135 · function

```
void JNICALL UE::Jni::FWebAuth::handleAuthSessionResponse(JNIEnv * jenv,jobject thiz,jstring redirectURL)
```

Границы Ctags · строки 135–148

```
137 Объявляет — auto RedirectURL = FJavaHelper::FStringFromParam(jenv, redirectURL);
139 Ветка препроцессора — #if !UE_BUILD_SHIPPING
140   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("FAndroidPlatformWebAuth::AuthSessionComplete: RedirectURL=[%s]"), *RedirectURL)
143 Объявляет — FAndroidWebAuth* AndroidWebAuthInterface = AndroidWebAuthPtr;
144 Если (AndroidWebAuthInterface != nullptr)
146   Вызывает AndroidWebAuthInterface->OnAuthSessionComplete(RedirectURL, true)
```

<a id="sym-561882"></a>

## FAndroidPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Private/Android/AndroidPlatformWebAuth.cpp, строка 152 · function

```
IWebAuth * FAndroidPlatformWebAuth::CreatePlatformWebAuth()
```

AST · строки 152–155

```
154 Возвращает new FAndroidWebAuth()
```

<a id="sym-561883"></a>

## GetStoredCredentialsData

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 35 · prototype

```
NSData * GetStoredCredentialsData(NSString * EnvironmentName,bool bUseDeprecatedLocation,OSStatus & OutStatus)
```

[Разбор связанной реализации](symbols-0562.md#sym-561888)

<a id="sym-561884"></a>

## MigrateCredentialsData

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 36 · prototype

```
void MigrateCredentialsData(NSString * EnvironmentName,NSData * CredentialsData)
```

[Разбор связанной реализации](symbols-0562.md#sym-561889)

<a id="sym-561885"></a>

## FIOSWebAuth::AuthSessionWithURL

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 39 · function

```
bool FIOSWebAuth::AuthSessionWithURL(const FString & UrlStr,const FString & SchemeStr,const FWebAuthSessionCompleteDelegate & Delegate)
```

Текст тела в диапазоне Ctags · строки 39–111

```
41 Строка реализации — FTCHARToUTF8 TCUrlStr(*UrlStr);
42 Строка реализации — NSString *NSUrlStr = [NSString stringWithUTF8String:TCUrlStr.Get()];
43 Строка реализации — NSURL *Url = [NSURL URLWithString:NSUrlStr];
45 Строка реализации — FTCHARToUTF8 TCSchemeStr(*SchemeStr);
46 Строка реализации — NSString *Scheme = [NSString stringWithUTF8String:TCSchemeStr.Get()];
48 Строка реализации — NSLog(@"AuthSessionWithURL Url=[%@], CallbackUrlScheme=[%@]", NSUrlStr, Scheme);
50 Строка реализации — AuthSessionCompleteDelegate = Delegate;
51 Строка реализации — FIOSCoreDelegates::OnOpenURL.Remove(OpenUrlHandle);
53 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^ {
54 Строка реализации — ASWebAuthenticationSession* SavedAuthSession = [[ASWebAuthenticationSession alloc] initWithURL:Url callbackURLScheme: Scheme completionHandler:^(NSURL * _Nullable callbackURL, NSError * _Nullable error)
56 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
58 Строка реализации — FIOSCoreDelegates::OnOpenURL.Remove(OpenUrlHandle);
60 Условие в исходнике — if (callbackURL != nil)
62 Строка реализации — const char *StrCallbackURL = [callbackURL.absoluteString UTF8String];
63 Строка реализации — AuthSessionCompleteDelegate.ExecuteIfBound(UTF8_TO_TCHAR(StrCallbackURL), true);
66 Альтернативная ветвь — else
68 Строка реализации — AuthSessionCompleteDelegate.ExecuteIfBound(FString(), false);
70 Строка реализации — AuthSessionCompleteDelegate = nullptr;
71 Возвращает — return true;
72 Строка реализации — }];
73 Строка реализации — }];
75 Строка реализации — check(PresentationContextProvider);
76 Строка реализации — SavedAuthSession.presentationContextProvider = PresentationContextProvider;
78 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
80 Строка реализации — OpenUrlHandle = FIOSCoreDelegates::OnOpenURL.AddLambda([this, AppScheme = FString(Scheme), SavedAuthSession](UIApplication* application, NSURL* url, NSString* sourceApplication, id annotation)
82 Условие в исходнике — if (FString(url.scheme) == AppScheme)
88 Строка реализации — [SavedAuthSession retain];
89 Строка реализации — [SavedAuthSession cancel];
90 Строка реализации — [SavedAuthSession release];
92 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock : ^ bool(void)
94 Строка реализации — FIOSCoreDelegates::OnOpenURL.Remove(OpenUrlHandle);
95 Строка реализации — const char* StrCallbackURL = [url.absoluteString UTF8String];
96 Строка реализации — AuthSessionCompleteDelegate.ExecuteIfBound(UTF8_TO_TCHAR(StrCallbackURL), true);
97 Строка реализации — AuthSessionCompleteDelegate = nullptr;
98 Возвращает — return true;
99 Строка реализации — }];
101 Строка реализации — });
102 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^ {
103 Строка реализации — [SavedAuthSession start];
104 Строка реализации — [SavedAuthSession release];
105 Строка реализации — });
106 Возвращает — return true;
107 Строка реализации — }];
108 Строка реализации — });
110 Возвращает — return true;
```

<a id="sym-561886"></a>

## FIOSWebAuth::AuthSessionWithURL::__anoneb6ac93e0102

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 81 · function

```
FIOSWebAuth::AuthSessionWithURL::__anoneb6ac93e0102(UIApplication* application, NSURL* url, NSString* sourceApplication, id annotation)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-561886)

<a id="sym-561887"></a>

## NewSearchDictionary

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 113 · function

```
NSMutableDictionary * NewSearchDictionary(NSString * EnvironmentName,bool bUseDeprecatedLocation)
```

AST с фрагментами · строки 113–134

```
115 Объявляет — NSString* ServiceName = nil;
116 Если (bUseDeprecatedLocation)
118   Обновляет ServiceName операцией = [[UIDevice currentDevice] identifierForVendor]. с UUIDString
120 Иначе
122   Операция — ServiceName
122   Фрагмент с неоднозначным синтаксисом — = [[NSBundle mainBundle] bundleIdentifier]
124 Объявляет — NSString* keyName = [NSString stringWithFormat:@"DeviceCredentials_%@", EnvironmentName];
125 Объявляет — NSData* EncodedIdentifier = [keyName dataUsingEncoding:NSUTF8StringEncoding]; NSMutableDictionary* SearchDictionary = [[NSMutableDictionary alloc] init]; [SearchDictionary setObject:(id)kSecClassGenericPassword forKey:(id)kSecClass]; [SearchDictionary setObject:EncodedIdentifier forKey:(id)kSecAttrGeneric]; [SearchDictionary setObject:EncodedIdentifier forKey:(id)kSecAttrAccount]; [SearchDictionary setObject:ServiceName forKey:(id)kSecAttrService];
133 Возвращает SearchDictionary
```

<a id="sym-561888"></a>

## GetStoredCredentialsData

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 136 · function

```
NSData * GetStoredCredentialsData(NSString * EnvironmentName,bool bUseDeprecatedLocation,OSStatus & OutStatus)
```

AST с фрагментами · строки 136–156

```
138 Объявляет — NSMutableDictionary* SearchDictionary = NewSearchDictionary(EnvironmentName, bUseDeprecatedLocation);
141 Фрагмент с неоднозначным синтаксисом — [SearchDictionary setObject:(id)kSecMatchLimitOne forKey:(id)kSecMatchLimit]; // Add search return types [SearchDictionary setObject:(id)kCFBooleanTrue forKey:(id)kSecReturnData]
143 Операция — ;
145 Объявляет — CFTypeRef CFResult = nil;
146 Записывает в OutStatus значение SecItemCopyMatching((__bridge CFDictionaryRef)SearchDictionary, (CFTypeRef *)&CFResult)
147 Фрагмент с неоднозначным синтаксисом — [SearchDictionary release]
147 Операция — ;
149 Объявляет — NSData* Result = nil;
150 Если (OutStatus == errSecSuccess)
153   Записывает в Result значение (__bridge NSData*)CFResult
155 Возвращает Result
```

<a id="sym-561889"></a>

## MigrateCredentialsData

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 158 · function

```
void MigrateCredentialsData(NSString * EnvironmentName,NSData * CredentialsData)
```

AST с фрагментами · строки 158–181

```
160 Объявляет — NSMutableDictionary* NewLocationSearchDictionary = NewSearchDictionary(EnvironmentName, false);
163 Фрагмент с неоднозначным синтаксисом — [NewLocationSearchDictionary setObject:CredentialsData forKey:(id)kSecValueData]
163 Операция — ;
164 Объявляет — OSStatus Status = SecItemAdd((CFDictionaryRef)NewLocationSearchDictionary, NULL);
166 Если (Status == errSecSuccess)
169   Объявляет — NSMutableDictionary* OldLocationSearchDictionary = NewSearchDictionary(EnvironmentName, true);
170   Вызывает SecItemDelete((CFDictionaryRef)OldLocationSearchDictionary)
171   Фрагмент с неоднозначным синтаксисом — [OldLocationSearchDictionary release]
171   Операция — ;
173   Вызывает UE_LOGF(LogWebAuth, Verbose, "Migrated credentials to new location.")
175 Иначе
177   Вызывает UE_LOGF(LogWebAuth, Warning, "Failed to migrate credentials. Status = %d", Status)
180 Фрагмент с неоднозначным синтаксисом — [NewLocationSearchDictionary release]
180 Операция — ;
```

<a id="sym-561890"></a>

## FIOSWebAuth::SaveCredentials

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 183 · function

```
bool FIOSWebAuth::SaveCredentials(const FString & IdStr,const FString & TokenStr,const FString & EnvironmentNameStr)
```

AST с фрагментами · строки 183–221

```
185 Объявляет — FTCHARToUTF8 TCIdStr(*IdStr);
186 Операция — NSString *Id = [NSString stringWithUTF8String:TCIdStr.Get()
187 Объявляет — FTCHARToUTF8 TCTokenStr(*TokenStr);
188 Объявляет — NSString *Token = [NSString stringWithUTF8String:TCTokenStr.Get()]; FTCHARToUTF8 TCEnvironmentNameStr(*EnvironmentNameStr);
190 Объявляет — NSString *EnvironmentName = [NSString stringWithUTF8String:TCEnvironmentNameStr.Get()]; NSMutableDictionary* SearchDictionary = NewSearchDictionary(EnvironmentName, false);
195 Вызывает SecItemDelete((CFDictionaryRef)SearchDictionary)
198 Если (Id == nil || Id.length == 0 || Token == nil || Token.length == 0)
200   Вызывает UE_LOGF(LogWebAuth, Verbose, "Cleared existing credentials")
201   Возвращает true
205 Объявляет — NSData* CredentialsData = [NSKeyedArchiver archivedDataWithRootObject:@[Id, Token] requiringSecureCoding:NO error:nil]; [SearchDictionary setObject:CredentialsData forKey:(id)kSecValueData];
209 Объявляет — OSStatus Status = SecItemAdd((CFDictionaryRef)SearchDictionary, NULL);
210 Если (Status == errSecSuccess)
212   Вызывает UE_LOGF(LogWebAuth, Verbose, "Saved credentials")
214 Иначе
216   Вызывает UE_LOGF(LogWebAuth, Warning, "Failed to save credentials. Status = %d", Status)
219 Фрагмент с неоднозначным синтаксисом — [SearchDictionary release]
219 Операция — ;
220 Возвращает Status == errSecSuccess
```

<a id="sym-561891"></a>

## FIOSWebAuth::LoadCredentials

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 223 · function

```
bool FIOSWebAuth::LoadCredentials(FString & OutIdStr,FString & OutTokenStr,const FString & EnvironmentNameStr)
```

AST с фрагментами · строки 223–283

```
225 Объявляет — FTCHARToUTF8 TCEnvironmentNameStr(*EnvironmentNameStr);
226 Объявляет — NSString *EnvironmentName = [NSString stringWithUTF8String:TCEnvironmentNameStr.Get()]; OSStatus Status = errSecSuccess;
229 Объявляет — NSData* Result = GetStoredCredentialsData(EnvironmentName, false, Status);
230 Если (Result == nil)
232   Записывает в Result значение GetStoredCredentialsData(EnvironmentName, true, Status)
234   Если (Result != nil)
237     Вызывает MigrateCredentialsData(EnvironmentName, Result)
241 Если (Result)
244   Объявляет — NSArray* CredentialsArray = [NSKeyedUnarchiver unarchivedObjectOfClass:[NSArray class] fromData:Result error:nil];
245   Если ([CredentialsArray count] == 2 && [[CredentialsArray objectAtIndex:0] isKindOfClass:[NSString class]] && [[CredentialsArray objectAtIndex:1] isKindOfClass:[NSString class]]) { NSString* Id = [CredentialsArray objectAtIndex:0]; NSString* Token = [CredentialsArray objectAtIndex:1]; const char *CStr = [Id UTF8String]; OutIdStr = FString(CStr); CStr = [Token UTF8String]; OutTokenStr = FString(CStr); UE_LOGF(LogWebAuth, Verbose, "Retrieved credentials successfully"); } else { UE_LOGF(LogWebAuth, Warning, "Retrieved credentials, but they were poorly formatted, failing."); Status = errSecParam; } } else { if (Status == errSecItemNotFound) { UE_LOGF(LogWebAuth, Log, "Failed to retrieve credentials, no credentials found"); }
270     Операция — else { UE_LOGF(LogWebAuth, Warning, "Failed to retrieve credentials, status = %d", Status)
```

<a id="sym-561892"></a>

## FIOSWebAuth::DeleteLoginCookies

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 285 · function

```
void FIOSWebAuth::DeleteLoginCookies(const FString & PrefixStr,const FString & SchemeStr,const FString & DomainStr,const FString & PathStr)
```

Текст тела в диапазоне Ctags · строки 285–306

```
287 Строка реализации — FTCHARToUTF8 TCPrefixStrStr(*PrefixStr);
288 Строка реализации — NSString *Prefix = [NSString stringWithUTF8String:TCPrefixStrStr.Get()];
290 Строка реализации — FTCHARToUTF8 TCDomainStr(*DomainStr);
291 Строка реализации — NSString *LoginDomain = [NSString stringWithUTF8String:TCDomainStr.Get()];
293 Строка реализации — WKHTTPCookieStore* CookieStore = [[WKWebsiteDataStore defaultDataStore] httpCookieStore];
295 Строка реализации — [CookieStore getAllCookies:^(NSArray<NSHTTPCookie*>* Cookies)
297 Строка реализации — NSLog(@"Clearing cookies for domain %@", LoginDomain);
298 Цикл — for (NSHTTPCookie* Cookie in Cookies)
300 Условие в исходнике — if ([[Cookie domain] hasSuffix:LoginDomain] && [[Cookie name] hasPrefix:Prefix])
302 Строка реализации — [CookieStore deleteCookie:Cookie completionHandler:nil];
305 Строка реализации — }];
```

<a id="sym-561893"></a>

## FIOSWebAuth::FIOSWebAuth

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 308 · function

```
FIOSWebAuth::FIOSWebAuth()
```

AST с фрагментами · строки 308–311

```
310 Операция — PresentationContextProvider
310 Фрагмент с неоднозначным синтаксисом — = [PresentationContext new]
```

<a id="sym-561894"></a>

## FIOSWebAuth::~FIOSWebAuth

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 313 · function

```
FIOSWebAuth::~FIOSWebAuth()
```

AST с фрагментами · строки 313–321

```
315 Вызывает FIOSCoreDelegates::OnOpenURL.Remove(OpenUrlHandle)
316 Если (PresentationContextProvider != nil)
318   Фрагмент с неоднозначным синтаксисом — [PresentationContextProvider release]
318   Операция — ;
319   Записывает в PresentationContextProvider значение nil
```

<a id="sym-561895"></a>

## FIOSPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Private/IOS/IOSPlatformWebAuth.cpp, строка 324 · function

```
IWebAuth * FIOSPlatformWebAuth::CreatePlatformWebAuth()
```

AST · строки 324–327

```
326 Возвращает new FIOSWebAuth()
```

<a id="sym-561896"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAuth)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-561897"></a>

## IMPLEMENT_MODULE

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FWebAuthModule,WebAuth)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-561898"></a>

## FWebAuthModule::StartupModule

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 19 · function

```
void FWebAuthModule::StartupModule()
```

AST · строки 19–31

```
21 Вызывает UE_LOGF(LogWebAuth, Display, "FWebAuthModule::StartupModule: Starting WebAuth Module")
22 Записывает в Singleton значение this
25 Записывает в WebAuth значение FPlatformWebAuth::CreatePlatformWebAuth()
26 Если (WebAuth == nullptr)
29   Вызывает UE_LOGF(LogWebAuth, Display, "FWebAuthModule::StartupModule: WebAuth Module not implemented on this platform")
```

<a id="sym-561899"></a>

## FWebAuthModule::ShutdownModule

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 33 · function

```
void FWebAuthModule::ShutdownModule()
```

AST · строки 33–40

```
35 Вызывает UE_LOGF(LogWebAuth, Display, "FWebAuthModule::ShutdownModule:")
36 Операция — delete WebAuth
38 Записывает в WebAuth значение nullptr
39 Записывает в Singleton значение nullptr
```

<a id="sym-561900"></a>

## FWebAuthModule::HandleWebAuthCommand

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 42 · function

```
bool FWebAuthModule::HandleWebAuthCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 42–76

```
45 Ветка препроцессора — #if !UE_BUILD_SHIPPING
46   Если (FParse::Command(&Cmd, TEXT("Session")))
48     Объявляет — FString Url = FParse::Token(Cmd, false);
49     Объявляет — FString AppScheme = FParse::Token(Cmd, false);
50     Если (Url.IsEmpty() || AppScheme.IsEmpty())
52       Вызывает UE_LOGF(LogWebAuth, Warning, "usage: WebAuth Session <url> <app scheme>")
54     Иначе
56       Если (IsAvailable())
58         Вызывает UE_LOGF(LogWebAuth, Display, "Starting auth session")
60         Вызывает GetWebAuth().AuthSessionWithURL( Url, AppScheme, FWebAuthSessionCompleteDelegate::CreateLambda([this](const FString &RedirectURL, bool bHasResponse) { UE_LOGF(LogWebAuth, Display, "WebAuth Session RedirectURL=[%ls], bHasResponse=[%d]", *RedirectURL, bHasResponse); }))
67       Иначе
69         Вызывает UE_LOGF(LogWebAuth, Warning, "WebAuth not available")
75 Возвращает true
```

<a id="sym-561901"></a>

## FWebAuthModule::HandleWebAuthCommand::__anon2eb0efda0102

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 63 · function

```
FWebAuthModule::HandleWebAuthCommand::__anon2eb0efda0102(const FString &RedirectURL, bool bHasResponse)
```

Лямбда AST · строки 63–65

```
63 Захват лямбды — [this]
64 Вызывает UE_LOGF(LogWebAuth, Display, "WebAuth Session RedirectURL=[%ls], bHasResponse=[%d]", *RedirectURL, bHasResponse)
```

<a id="sym-561902"></a>

## FWebAuthModule::Exec_Dev

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 78 · function

```
bool FWebAuthModule::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 78–86

```
81 Если (FParse::Command(&Cmd, TEXT("WebAuth")))
83   Возвращает HandleWebAuthCommand(Cmd, Ar)
85 Возвращает false
```

<a id="sym-561903"></a>

## FWebAuthModule::Get

Plugins/Online/WebAuth/Source/Private/WebAuthModule.cpp, строка 88 · function

```
FWebAuthModule & FWebAuthModule::Get()
```

Границы Ctags · строки 88–99

```
90 Вызывает UE_LOGF(LogWebAuth, Display, "FWebAuthModule::Get:")
92 Если (Singleton == nullptr)
94   Вызывает check(IsInGameThread())
95   Вызывает FModuleManager::LoadModuleChecked<FWebAuthModule>("WebAuth")
97 Вызывает check(Singleton != nullptr)
98 Возвращает *Singleton
```

<a id="sym-561904"></a>

## FAndroidWebAuth::AuthSessionWithURL

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 18 · prototype

```
bool FAndroidWebAuth::AuthSessionWithURL(const FString & UrlStr,const FString & SchemeStr,const FWebAuthSessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561874)

Комментарий исходника

```
~ Begin IWebAuth Interface
```

<a id="sym-561905"></a>

## FAndroidWebAuth::SaveCredentials

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 20 · prototype

```
bool FAndroidWebAuth::SaveCredentials(const FString & IdStr,const FString & TokenStr,const FString & EnvironmentNameStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561876)

<a id="sym-561906"></a>

## FAndroidWebAuth::LoadCredentials

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 21 · prototype

```
bool FAndroidWebAuth::LoadCredentials(FString & OutIdStr,FString & OutTokenStr,const FString & EnvironmentNameStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561877)

<a id="sym-561907"></a>

## FAndroidWebAuth::DeleteLoginCookies

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 23 · prototype

```
void FAndroidWebAuth::DeleteLoginCookies(const FString & PrefixStr,const FString & SchemeStr,const FString & DomainStr,const FString & PathStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561878)

<a id="sym-561908"></a>

## FAndroidWebAuth::OnAuthSessionComplete

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 26 · prototype

```
void FAndroidWebAuth::OnAuthSessionComplete(const FString & RedirectURL,bool bHasResponse)
```

[Разбор связанной реализации](symbols-0562.md#sym-561875)

<a id="sym-561909"></a>

## FAndroidWebAuth::FAndroidWebAuth

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 31 · prototype

```
FAndroidWebAuth::FAndroidWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561879)

Комментарий исходника

```
Constructor
```

<a id="sym-561910"></a>

## FAndroidWebAuth::~FAndroidWebAuth

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 36 · prototype

```
FAndroidWebAuth::~FAndroidWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561880)

Комментарий исходника

```
Destructor
```

<a id="sym-561911"></a>

## FAndroidPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Public/Android/AndroidPlatformWebAuth.h, строка 50 · prototype

```
UE_API IWebAuth * FAndroidPlatformWebAuth::CreatePlatformWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561882)

<a id="sym-561912"></a>

## FGenericPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Public/GenericPlatform/GenericPlatformWebAuth.h, строка 19 · function

```
IWebAuth * FGenericPlatformWebAuth::CreatePlatformWebAuth()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 19–22

```
21 Возвращает nullptr
```

<a id="sym-561913"></a>

## FIOSWebAuth::AuthSessionWithURL

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 20 · prototype

```
bool FIOSWebAuth::AuthSessionWithURL(const FString & UrlStr,const FString & SchemeStr,const FWebAuthSessionCompleteDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0562.md#sym-561885)

Комментарий исходника

```
~ Begin IWebAuth Interface
```

<a id="sym-561914"></a>

## FIOSWebAuth::SaveCredentials

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 22 · prototype

```
bool FIOSWebAuth::SaveCredentials(const FString & IdStr,const FString & TokenStr,const FString & EnvironmentNameStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561890)

<a id="sym-561915"></a>

## FIOSWebAuth::LoadCredentials

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 23 · prototype

```
bool FIOSWebAuth::LoadCredentials(FString & OutIdStr,FString & OutTokenStr,const FString & EnvironmentNameStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561891)

<a id="sym-561916"></a>

## FIOSWebAuth::DeleteLoginCookies

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 25 · prototype

```
void FIOSWebAuth::DeleteLoginCookies(const FString & PrefixStr,const FString & SchemeStr,const FString & DomainStr,const FString & PathStr)
```

[Разбор связанной реализации](symbols-0562.md#sym-561892)

<a id="sym-561917"></a>

## FIOSWebAuth::FIOSWebAuth

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 31 · prototype

```
FIOSWebAuth::FIOSWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561893)

Комментарий исходника

```
Constructor
```

<a id="sym-561918"></a>

## FIOSWebAuth::~FIOSWebAuth

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 36 · prototype

```
FIOSWebAuth::~FIOSWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561894)

Комментарий исходника

```
Destructor
```

<a id="sym-561919"></a>

## FIOSPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Public/IOS/IOSPlatformWebAuth.h, строка 52 · prototype

```
IWebAuth * FIOSPlatformWebAuth::CreatePlatformWebAuth()
```

[Разбор связанной реализации](symbols-0562.md#sym-561895)

<a id="sym-561920"></a>

## FNullPlatformWebAuth::CreatePlatformWebAuth

Plugins/Online/WebAuth/Source/Public/NullPlatformWebAuth.h, строка 18 · function

```
IWebAuth * FNullPlatformWebAuth::CreatePlatformWebAuth()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–21

```
20 Возвращает nullptr
```

<a id="sym-561921"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 15 · prototype

```
DECLARE_DELEGATE_TwoParams(FWebAuthSessionCompleteDelegate,const FString &,bool)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FWebAuthSessionCompleteDelegate,const FString &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-561922"></a>

## IWebAuth::AuthSessionWithURL

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 20 · prototype

```
bool IWebAuth::AuthSessionWithURL(const FString & UrlStr,const FString & SchemeStr,const FWebAuthSessionCompleteDelegate & Delegate)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561923"></a>

## IWebAuth::SaveCredentials

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 22 · prototype

```
bool IWebAuth::SaveCredentials(const FString & IdStr,const FString & TokenStr,const FString & EnvironmentNameStr)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561924"></a>

## IWebAuth::LoadCredentials

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 23 · prototype

```
bool IWebAuth::LoadCredentials(FString & OutIdStr,FString & OutTokenStr,const FString & EnvironmentNameStr)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561925"></a>

## IWebAuth::DeleteLoginCookies

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 25 · prototype

```
void IWebAuth::DeleteLoginCookies(const FString & PrefixStr,const FString & SchemeStr,const FString & DomainStr,const FString & PathStr)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-561926"></a>

## IWebAuth::~IWebAuth

Plugins/Online/WebAuth/Source/Public/WebAuth.h, строка 30 · prototype

```
IWebAuth::~IWebAuth()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-561927"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAuth,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-561928"></a>

## FWebAuthModule::HandleWebAuthCommand

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 29 · prototype

```
bool FWebAuthModule::HandleWebAuthCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0562.md#sym-561900)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-561929"></a>

## FWebAuthModule::Get

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 39 · prototype

```
FWebAuthModule & FWebAuthModule::Get()
```

[Разбор связанной реализации](symbols-0562.md#sym-561903)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-561930"></a>

## FWebAuthModule::GetWebAuth

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 46 · function

```
IWebAuth & FWebAuthModule::GetWebAuth()
```

Границы Ctags · строки 46–50

```
48 Вызывает check(WebAuth != nullptr)
49 Возвращает *WebAuth
```

<a id="sym-561931"></a>

## FWebAuthModule::IsAvailable

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 58 · function

```
bool FWebAuthModule::IsAvailable()
```

Результат определяет оператор != для левого операнда WebAuth и правого операнда nullptr.

AST · строки 58–61

```
60 Возвращает WebAuth != nullptr
```

<a id="sym-561932"></a>

## FWebAuthModule::Exec_Dev

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 75 · prototype

```
bool FWebAuthModule::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0562.md#sym-561902)

Комментарий исходника

```
Handle exec commands starting with "WebAuth"

@param InWorld	the world context
@param Cmd		the exec command being executed
@param Ar		the archive to log results to

@return true if the handler consumed the input, false to continue searching handlers
```

<a id="sym-561933"></a>

## FWebAuthModule::StartupModule

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 84 · prototype

```
void FWebAuthModule::StartupModule()
```

[Разбор связанной реализации](symbols-0562.md#sym-561898)

Комментарий исходника

```
Called when WebAuth module is loaded
load dependant modules
```

<a id="sym-561934"></a>

## FWebAuthModule::ShutdownModule

Plugins/Online/WebAuth/Source/Public/WebAuthModule.h, строка 89 · prototype

```
void FWebAuthModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0562.md#sym-561899)

Комментарий исходника

```
Called when WebAuth module is unloaded
```

<a id="sym-561935"></a>

## InitializeValueKey

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGCountUniqueAttributeValues.usf, строка 11 · function

```
void InitializeValueKey(uint InDataIndex,uint InValueKey)
```

AST · строки 11–25

```
13 Ветка препроцессора — #if PCG_OUTPUT_TO_RAW_BUFFER
14   Объявляет — const uint FirstElementIndex = InValueKey * 2u;
15   Если (FirstElementIndex < Out_GetNumElements())
18     Вызывает Out_Store(FirstElementIndex, InValueKey)
20   Ветка препроцессора — #else
22     Объявляет — const int OutputValueAttributeId = CountUniqueValues_GetOutputValueAttributeId();
23     Вызывает Out_SetInt(InDataIndex, InValueKey, OutputValueAttributeId, InValueKey)
```

<a id="sym-561936"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 26 · prototype

```
Out_RemovePoint(Out_DataIndex,Out_ElementIndex)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается Out_RemovePoint(Out_DataIndex, Out_ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561937"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 54 · prototype

```
Out_RemovePoint(Out_DataIndex,Out_ElementIndex)
```

Вхождение вызова · строки 54–54

```
54 В теле другой функции вызывается Out_RemovePoint(Out_DataIndex, Out_ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561938"></a>

## PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 59 · prototype

```
PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT(Out,In,Out_DataIndex,Out_ElementIndex,In_DataIndex,In_ElementIndex)
```

Вхождение вызова · строки 59–59

```
59 В теле другой функции вызывается PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT(Out, In, Out_DataIndex, Out_ElementIndex, In_DataIndex, In_ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561939"></a>

## Out_SetPosition

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 63 · prototype

```
Out_SetPosition(Out_DataIndex,Out_ElementIndex,HitPosition)
```

Вхождение вызова · строки 63–63

```
63 В теле другой функции вызывается Out_SetPosition(Out_DataIndex, Out_ElementIndex, HitPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561940"></a>

## Out_SetFloat2

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 74 · prototype

```
Out_SetFloat2(Out_DataIndex,Out_ElementIndex,TexCoordsAttributeId,TexCoords)
```

Вхождение вызова · строки 74–74

```
74 В теле другой функции вызывается Out_SetFloat2(Out_DataIndex, Out_ElementIndex, TexCoordsAttributeId, TexCoords). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561941"></a>

## Out_SetFloat3

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPostRayTrace.usf, строка 90 · prototype

```
Out_SetFloat3(Out_DataIndex,Out_ElementIndex,NormalsAttributeId,Normals)
```

Вхождение вызова · строки 90–90

```
90 В теле другой функции вызывается Out_SetFloat3(Out_DataIndex, Out_ElementIndex, NormalsAttributeId, Normals). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561942"></a>

## Out_Store4

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGPreRayTrace.usf, строка 109 · prototype

```
Out_Store4(PackedDirectionIndex,uint4 (asuint (RayDirection),asuint (RayLength)))
```

Вхождение вызова · строки 109–109

```
109 В теле другой функции вызывается Out_Store4(PackedDirectionIndex, uint4(asuint(RayDirection), asuint(RayLength))). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561943"></a>

## InitializeValueKey

Plugins/PCG/Shaders/Private/BuiltInKernels/PCGSMSpawnerAnalysis.usf, строка 15 · function

```
void InitializeValueKey(uint InDataIndex,uint InValueKey,uint InCullingCellIndex)
```

AST · строки 15–30

```
17 Ветка препроцессора — #if PCG_OUTPUT_TO_RAW_BUFFER
18   Объявляет — const uint FirstElementIndex = (InValueKey * SMSpawnerAnalysis_GetNumCullingCellsTotal() + InCullingCellIndex) * 2u;
19   Если (FirstElementIndex < Out_GetNumElements())
22     Вызывает Out_Store(FirstElementIndex, InValueKey)
24   Ветка препроцессора — #else
26     Объявляет — const uint ElementIndex = InValueKey * SMSpawnerAnalysis_GetNumCullingCellsTotal() + InCullingCellIndex;
27     Объявляет — const int OutputValueAttributeId = SMSpawnerAnalysis_GetOutputValueAttributeId();
28     Вызывает Out_SetInt(InDataIndex, ElementIndex, OutputValueAttributeId, InValueKey)
```

<a id="sym-561944"></a>

## CopyPoints_GetSourceAndTargetDataIndices

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 21 · prototype

```
CopyPoints_GetSourceAndTargetDataIndices(Out_DataIndex,SourceNumData,TargetNumData,SourceDataIndex,TargetDataIndex)
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается CopyPoints_GetSourceAndTargetDataIndices(Out_DataIndex, SourceNumData, TargetNumData, SourceDataIndex, TargetDataIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561945"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 30 · prototype

```
Out_RemovePoint(Out_DataIndex,Out_ElemIndex)
```

Вхождение вызова · строки 30–30

```
30 В теле другой функции вызывается Out_RemovePoint(Out_DataIndex, Out_ElemIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561946"></a>

## Out_SetPosition

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 136 · prototype

```
Out_SetPosition(Out_DataIndex,Out_ElemIndex,OutPosition)
```

Комментарий исходника

```
Write output
```

<a id="sym-561947"></a>

## Out_SetRotation

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 137 · prototype

```
Out_SetRotation(Out_DataIndex,Out_ElemIndex,OutRotation)
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается Out_SetRotation(Out_DataIndex, Out_ElemIndex, OutRotation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561948"></a>

## Out_SetScale

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 138 · prototype

```
Out_SetScale(Out_DataIndex,Out_ElemIndex,OutScale)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Out_SetScale(Out_DataIndex, Out_ElemIndex, OutScale). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561949"></a>

## Out_SetColor

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 139 · prototype

```
Out_SetColor(Out_DataIndex,Out_ElemIndex,OutColor)
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается Out_SetColor(Out_DataIndex, Out_ElemIndex, OutColor). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561950"></a>

## Out_SetSeed

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 140 · prototype

```
Out_SetSeed(Out_DataIndex,Out_ElemIndex,OutSeed)
```

Вхождение вызова · строки 140–140

```
140 В теле другой функции вызывается Out_SetSeed(Out_DataIndex, Out_ElemIndex, OutSeed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561951"></a>

## Out_SetBoundsMin

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 143 · prototype

```
Out_SetBoundsMin(Out_DataIndex,Out_ElemIndex,Source_GetBoundsMin (SourceDataIndex,SourcePointIndexInData))
```

Комментарий исходника

```
These properties do not have an inheritance mode, simply copy from the source data.
```

<a id="sym-561952"></a>

## Out_SetBoundsMax

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 144 · prototype

```
Out_SetBoundsMax(Out_DataIndex,Out_ElemIndex,Source_GetBoundsMax (SourceDataIndex,SourcePointIndexInData))
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается Out_SetBoundsMax(Out_DataIndex, Out_ElemIndex, Source_GetBoundsMax(SourceDataIndex, SourcePointIndexInData)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561953"></a>

## Out_SetDensity

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 145 · prototype

```
Out_SetDensity(Out_DataIndex,Out_ElemIndex,Source_GetDensity (SourceDataIndex,SourcePointIndexInData))
```

Вхождение вызова · строки 145–145

```
145 В теле другой функции вызывается Out_SetDensity(Out_DataIndex, Out_ElemIndex, Source_GetDensity(SourceDataIndex, SourcePointIndexInData)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561954"></a>

## Out_SetSteepness

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 146 · prototype

```
Out_SetSteepness(Out_DataIndex,Out_ElemIndex,Source_GetSteepness (SourceDataIndex,SourcePointIndexInData))
```

Вхождение вызова · строки 146–146

```
146 В теле другой функции вызывается Out_SetSteepness(Out_DataIndex, Out_ElemIndex, Source_GetSteepness(SourceDataIndex, SourcePointIndexInData)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561955"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 151 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Source,Out_DataIndex,Out_ElemIndex,SourceDataIndex,SourcePointIndexInData,true,true)
```

Вхождение вызова · строки 151–151

```
151 В теле другой функции вызывается PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out, Source, Out_DataIndex, Out_ElemIndex, SourceDataIndex, SourcePointIndexInData, /*bMetadataOnly=*/true, /*bInitNonCopiedAttributes=*/true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561956"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 155 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Target,Out_DataIndex,Out_ElemIndex,TargetDataIndex,TargetPointIndexInData,true,true)
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out, Target, Out_DataIndex, Out_ElemIndex, TargetDataIndex, TargetPointIndexInData, /*bMetadataOnly=*/true, /*bInitNonCopiedAttributes=*/true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561957"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 159 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Target,Out_DataIndex,Out_ElemIndex,TargetDataIndex,TargetPointIndexInData,true,true)
```

Вхождение вызова · строки 159–159

```
159 В теле другой функции вызывается PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out, Target, Out_DataIndex, Out_ElemIndex, TargetDataIndex, TargetPointIndexInData, /*bMetadataOnly=*/true, /*bInitNonCopiedAttributes=*/true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561958"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 162 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Source,Out_DataIndex,Out_ElemIndex,SourceDataIndex,SourcePointIndexInData,true,false)
```

Комментарий исходника

```
Don't allow Source to initialize non-copied attributes in the output, otherwise it will overwrite attributes from Target.
```

<a id="sym-561959"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 166 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Source,Out_DataIndex,Out_ElemIndex,SourceDataIndex,SourcePointIndexInData,true,true)
```

Вхождение вызова · строки 166–166

```
166 В теле другой функции вызывается PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out, Source, Out_DataIndex, Out_ElemIndex, SourceDataIndex, SourcePointIndexInData, /*bMetadataOnly=*/true, /*bInitNonCopiedAttributes=*/true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561960"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCopyPoints.usf, строка 169 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,Target,Out_DataIndex,Out_ElemIndex,TargetDataIndex,TargetPointIndexInData,true,false)
```

Комментарий исходника

```
Don't allow Target to initialize non-copied attributes in the output, otherwise it will overwrite attributes from Source.
```

<a id="sym-561961"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGCullPointsOutsideActorBounds.usf, строка 24 · prototype

```
Out_RemovePoint(OutDataIndex,OutElemIndex)
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается Out_RemovePoint(OutDataIndex, OutElemIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561962"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGCullPointsOutsideActorBounds.usf, строка 36 · prototype

```
Out_RemovePoint(OutDataIndex,OutElemIndex)
```

Вхождение вызова · строки 36–36

```
36 В теле другой функции вызывается Out_RemovePoint(OutDataIndex, OutElemIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561963"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGCullPointsOutsideActorBounds.usf, строка 40 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,In,OutDataIndex,OutElemIndex,InDataIndex,InElemIndex,false,true)
```

Вхождение вызова · строки 40–40

```
40 В теле другой функции вызывается PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out, In, OutDataIndex, OutElemIndex, InDataIndex, InElemIndex, /*bMetadataOnly=*/false, /*bInitNonCopiedAttributes=*/true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561964"></a>

## MetadataPartition_GetOutputIndices

Plugins/PCG/Shaders/Private/Elements/PCGMetadataPartition.usf, строка 26 · prototype

```
MetadataPartition_GetOutputIndices(In_DataIndex,AttributeValue,Out_DataIndex,Out_ElementIndex)
```

Вхождение вызова · строки 26–26

```
26 В теле другой функции вызывается MetadataPartition_GetOutputIndices(In_DataIndex, AttributeValue, Out_DataIndex, Out_ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561965"></a>

## PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGMetadataPartition.usf, строка 29 · prototype

```
PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT(Out,In,Out_DataIndex,Out_ElementIndex,In_DataIndex,In_ElementIndex)
```

Комментарий исходника

```
Write output point.
```

<a id="sym-561966"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGNormalToDensity.usf, строка 33 · prototype

```
Out_RemovePoint(OutDataIndex,OutElemIndex)
```

Вхождение вызова · строки 33–33

```
33 В теле другой функции вызывается Out_RemovePoint(OutDataIndex, OutElemIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561967"></a>

## PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGNormalToDensity.usf, строка 80 · prototype

```
PCG_COPY_ALL_ATTRIBUTES_TO_OUTPUT(Out,In,OutDataIndex,OutElemIndex,InDataIndex,InElemIndex)
```

Комментарий исходника

```
Copy all attributes
```

<a id="sym-561968"></a>

## Out_SetDensity

Plugins/PCG/Shaders/Private/Elements/PCGNormalToDensity.usf, строка 83 · prototype

```
Out_SetDensity(OutDataIndex,OutElemIndex,OutDensity)
```

Комментарий исходника

```
Write output density.
```

<a id="sym-561969"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 34 · prototype

```
Out_RemovePoint(Out_DataIndex,Out_ElementIndex)
```

Комментарий исходника

```
Propagate the 'Removed' status to the output point if input point is removed. Otherwise, this point will not be culled.
```

<a id="sym-561970"></a>

## InstanceData_WriteInstanceLocalToWorld

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 103 · prototype

```
InstanceData_WriteInstanceLocalToWorld(InstanceIndex,transpose (Transform))
```

Вхождение вызова · строки 103–103

```
103 В теле другой функции вызывается InstanceData_WriteInstanceLocalToWorld(InstanceIndex, transpose(Transform)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561971"></a>

## Out_SetPosition

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 128 · prototype

```
Out_SetPosition(Out_DataIndex,Out_ElementIndex,In_GetPosition (In_DataIndex,In_ElementIndex))
```

Комментарий исходника

```
Write output point data (pass through).
```

<a id="sym-561972"></a>

## Out_SetRotation

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 129 · prototype

```
Out_SetRotation(Out_DataIndex,Out_ElementIndex,In_GetRotation (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 129–129

```
129 В теле другой функции вызывается Out_SetRotation(Out_DataIndex, Out_ElementIndex, In_GetRotation(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561973"></a>

## Out_SetScale

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 130 · prototype

```
Out_SetScale(Out_DataIndex,Out_ElementIndex,In_GetScale (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 130–130

```
130 В теле другой функции вызывается Out_SetScale(Out_DataIndex, Out_ElementIndex, In_GetScale(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561974"></a>

## Out_SetColor

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 131 · prototype

```
Out_SetColor(Out_DataIndex,Out_ElementIndex,In_GetColor (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается Out_SetColor(Out_DataIndex, Out_ElementIndex, In_GetColor(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561975"></a>

## Out_SetSeed

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 132 · prototype

```
Out_SetSeed(Out_DataIndex,Out_ElementIndex,In_GetSeed (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается Out_SetSeed(Out_DataIndex, Out_ElementIndex, In_GetSeed(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561976"></a>

## Out_SetDensity

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 133 · prototype

```
Out_SetDensity(Out_DataIndex,Out_ElementIndex,In_GetDensity (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается Out_SetDensity(Out_DataIndex, Out_ElementIndex, In_GetDensity(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561977"></a>

## Out_SetSteepness

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 134 · prototype

```
Out_SetSteepness(Out_DataIndex,Out_ElementIndex,In_GetSteepness (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 134–134

```
134 В теле другой функции вызывается Out_SetSteepness(Out_DataIndex, Out_ElementIndex, In_GetSteepness(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561978"></a>

## Out_SetBoundsMin

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 139 · prototype

```
Out_SetBoundsMin(Out_DataIndex,Out_ElementIndex,SMSpawner_GetPrimitiveMeshBoundsMin (PrimitiveIndex))
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается Out_SetBoundsMin(Out_DataIndex, Out_ElementIndex, SMSpawner_GetPrimitiveMeshBoundsMin(PrimitiveIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561979"></a>

## Out_SetBoundsMax

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 140 · prototype

```
Out_SetBoundsMax(Out_DataIndex,Out_ElementIndex,SMSpawner_GetPrimitiveMeshBoundsMax (PrimitiveIndex))
```

Вхождение вызова · строки 140–140

```
140 В теле другой функции вызывается Out_SetBoundsMax(Out_DataIndex, Out_ElementIndex, SMSpawner_GetPrimitiveMeshBoundsMax(PrimitiveIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561980"></a>

## Out_SetBoundsMin

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 144 · prototype

```
Out_SetBoundsMin(Out_DataIndex,Out_ElementIndex,In_GetBoundsMin (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается Out_SetBoundsMin(Out_DataIndex, Out_ElementIndex, In_GetBoundsMin(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561981"></a>

## Out_SetBoundsMax

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 145 · prototype

```
Out_SetBoundsMax(Out_DataIndex,Out_ElementIndex,In_GetBoundsMax (In_DataIndex,In_ElementIndex))
```

Вхождение вызова · строки 145–145

```
145 В теле другой функции вызывается Out_SetBoundsMax(Out_DataIndex, Out_ElementIndex, In_GetBoundsMax(In_DataIndex, In_ElementIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561982"></a>

## PCG_COPY_METADATA_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 148 · prototype

```
PCG_COPY_METADATA_ATTRIBUTES_TO_OUTPUT(Out,In,Out_DataIndex,Out_ElementIndex,In_DataIndex,In_ElementIndex)
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается PCG_COPY_METADATA_ATTRIBUTES_TO_OUTPUT(Out, In, Out_DataIndex, Out_ElementIndex, In_DataIndex, In_ElementIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561983"></a>

## Out_SetStringKey

Plugins/PCG/Shaders/Private/Elements/PCGStaticMeshSpawner.usf, строка 158 · prototype

```
Out_SetStringKey(Out_DataIndex,Out_ElementIndex,SMSpawner_GetSelectedMeshAttributeId (),OutputMeshStringKey)
```

Вхождение вызова · строки 158–158

```
158 В теле другой функции вызывается Out_SetStringKey(Out_DataIndex, Out_ElementIndex, SMSpawner_GetSelectedMeshAttributeId(), OutputMeshStringKey). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561984"></a>

## Out_RemovePoint

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 24 · prototype

```
Out_RemovePoint(OutDataIndex,OutElemIndex)
```

Вхождение вызова · строки 24–24

```
24 В теле другой функции вызывается Out_RemovePoint(OutDataIndex, OutElemIndex). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561985"></a>

## PCG_COPY_ATTRIBUTES_TO_OUTPUT

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 111 · prototype

```
PCG_COPY_ATTRIBUTES_TO_OUTPUT(Out,In,OutDataIndex,OutElemIndex,InDataIndex,InElemIndex,true,true)
```

Комментарий исходника

```
Copy metadata attributes first.
```

<a id="sym-561986"></a>

## Out_SetTransform

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 128 · prototype

```
Out_SetTransform(OutDataIndex,OutElemIndex,AttributeId,OutTransform)
```

Вхождение вызова · строки 128–128

```
128 В теле другой функции вызывается Out_SetTransform(OutDataIndex, OutElemIndex, AttributeId, OutTransform). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561987"></a>

## Out_SetPosition

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 131 · prototype

```
Out_SetPosition(OutDataIndex,OutElemIndex,In_GetPosition (InDataIndex,InElemIndex))
```

Комментарий исходника

```
Copy original
```

<a id="sym-561988"></a>

## Out_SetRotation

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 132 · prototype

```
Out_SetRotation(OutDataIndex,OutElemIndex,In_GetRotation (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 132–132

```
132 В теле другой функции вызывается Out_SetRotation(OutDataIndex, OutElemIndex, In_GetRotation(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561989"></a>

## Out_SetScale

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 133 · prototype

```
Out_SetScale(OutDataIndex,OutElemIndex,In_GetScale (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 133–133

```
133 В теле другой функции вызывается Out_SetScale(OutDataIndex, OutElemIndex, In_GetScale(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561990"></a>

## Out_SetPosition

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 137 · prototype

```
Out_SetPosition(OutDataIndex,OutElemIndex,OutPosition)
```

Вхождение вызова · строки 137–137

```
137 В теле другой функции вызывается Out_SetPosition(OutDataIndex, OutElemIndex, OutPosition). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561991"></a>

## Out_SetRotation

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 138 · prototype

```
Out_SetRotation(OutDataIndex,OutElemIndex,OutRotation)
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается Out_SetRotation(OutDataIndex, OutElemIndex, OutRotation). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561992"></a>

## Out_SetScale

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 139 · prototype

```
Out_SetScale(OutDataIndex,OutElemIndex,OutScale)
```

Вхождение вызова · строки 139–139

```
139 В теле другой функции вызывается Out_SetScale(OutDataIndex, OutElemIndex, OutScale). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561993"></a>

## Out_SetSeed

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 144 · prototype

```
Out_SetSeed(OutDataIndex,OutElemIndex,InSeed)
```

Вхождение вызова · строки 144–144

```
144 В теле другой функции вызывается Out_SetSeed(OutDataIndex, OutElemIndex, InSeed). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561994"></a>

## Out_SetSeed

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 148 · prototype

```
Out_SetSeed(OutDataIndex,OutElemIndex,ComputeSeedFromPosition (OutPosition))
```

Вхождение вызова · строки 148–148

```
148 В теле другой функции вызывается Out_SetSeed(OutDataIndex, OutElemIndex, ComputeSeedFromPosition(OutPosition)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561995"></a>

## Out_SetColor

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 152 · prototype

```
Out_SetColor(OutDataIndex,OutElemIndex,In_GetColor (InDataIndex,InElemIndex))
```

Комментарий исходника

```
We didn't modify these properties, so simply copy from the input data.
```

<a id="sym-561996"></a>

## Out_SetBoundsMin

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 153 · prototype

```
Out_SetBoundsMin(OutDataIndex,OutElemIndex,In_GetBoundsMin (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 153–153

```
153 В теле другой функции вызывается Out_SetBoundsMin(OutDataIndex, OutElemIndex, In_GetBoundsMin(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561997"></a>

## Out_SetBoundsMax

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 154 · prototype

```
Out_SetBoundsMax(OutDataIndex,OutElemIndex,In_GetBoundsMax (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Out_SetBoundsMax(OutDataIndex, OutElemIndex, In_GetBoundsMax(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561998"></a>

## Out_SetDensity

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 155 · prototype

```
Out_SetDensity(OutDataIndex,OutElemIndex,In_GetDensity (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 155–155

```
155 В теле другой функции вызывается Out_SetDensity(OutDataIndex, OutElemIndex, In_GetDensity(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-561999"></a>

## Out_SetSteepness

Plugins/PCG/Shaders/Private/Elements/PCGTransformPoints.usf, строка 156 · prototype

```
Out_SetSteepness(OutDataIndex,OutElemIndex,In_GetSteepness (InDataIndex,InElemIndex))
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается Out_SetSteepness(OutDataIndex, OutElemIndex, In_GetSteepness(InDataIndex, InElemIndex)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-562000"></a>

## ReadInput

Plugins/PCG/Shaders/Private/PCGRayTrace.usf, строка 41 · function

```
void ReadInput(int InRayIndex,out float3 OutOrigin,out float3 OutDirection,out float OutLength,out int OutStatus)
```

AST · строки 41–53

```
43 Объявляет — const uint PackedPositionAddress = InRayIndex * (PCG_RAY_TRACE_PACKED_BUFFER_STRIDE_UINTS << 2);
44 Объявляет — const uint PackedDirectionAddress = PackedPositionAddress + (4 << 2);
45 Объявляет — const uint4 PositionAndValid = InOutPackedData.Load4(PackedPositionAddress);
46 Объявляет — const uint4 DirectionAndLength = InOutPackedData.Load4(PackedDirectionAddress);
49 Записывает в OutOrigin значение asfloat(PositionAndValid.xyz) + InPreViewTranslation
50 Записывает в OutDirection значение asfloat(DirectionAndLength.xyz)
51 Записывает в OutLength значение asfloat(DirectionAndLength.w)
52 Записывает в OutStatus значение PositionAndValid.w
```

