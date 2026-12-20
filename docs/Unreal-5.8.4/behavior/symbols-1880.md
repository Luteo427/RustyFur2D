# Записи 1879001–1880000

[По модулям](README.md) · [Предыдущий том](symbols-1879.md) · [Следующий том](symbols-1881.md)

<a id="sym-1879001"></a>

## NetBuffer::NetBuffer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 82 · prototype

```
NetBuffer::NetBuffer(NetTransport * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879002"></a>

## NetBuffer::~NetBuffer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 83 · prototype

```
NetBuffer::~NetBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879003"></a>

## NetBuffer::HasAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 87 · function

```
bool NetBuffer::HasAddress()
```

Возвращает результат transport->HasAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–88

```
88 Возвращает transport->HasAddress()
```

<a id="sym-1879004"></a>

## NetBuffer::GetAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 89 · function

```
StrPtr * NetBuffer::GetAddress(int raf_flags)
```

Возвращает результат transport->GetAddress с аргументами  raf_flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–90

```
90 Возвращает transport->GetAddress( raf_flags )
```

<a id="sym-1879005"></a>

## NetBuffer::GetPeerAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 91 · function

```
StrPtr * NetBuffer::GetPeerAddress(int raf_flags)
```

Возвращает результат transport->GetPeerAddress с аргументами  raf_flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–92

```
92 Возвращает transport->GetPeerAddress( raf_flags )
```

<a id="sym-1879006"></a>

## NetBuffer::GetPortNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 93 · function

```
int NetBuffer::GetPortNum()
```

Возвращает результат transport->GetPortNum без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–94

```
94 Возвращает transport->GetPortNum()
```

<a id="sym-1879007"></a>

## NetBuffer::IsSockIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 95 · function

```
bool NetBuffer::IsSockIPv6()
```

Возвращает результат transport->IsSockIPv6 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–96

```
96 Возвращает transport->IsSockIPv6()
```

<a id="sym-1879008"></a>

## NetBuffer::ClientMismatch

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 97 · function

```
void NetBuffer::ClientMismatch(Error * e)
```

AST · строки 97–98

```
98 Если ( transport )
98   Вызывает transport->ClientMismatch(e)
```

<a id="sym-1879009"></a>

## NetBuffer::SetMaxWait

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 99 · function

```
void NetBuffer::SetMaxWait(const int maxWait)
```

AST · строки 99–100

```
100 Если ( transport )
100   Вызывает transport->SetMaxWait( maxWait )
```

<a id="sym-1879010"></a>

## NetBuffer::DoHandshake

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 101 · function

```
void NetBuffer::DoHandshake(Error * e)
```

AST · строки 101–102

```
102 Если ( transport )
102   Вызывает transport->DoHandshake(e)
```

<a id="sym-1879011"></a>

## NetBuffer::Send

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 104 · prototype

```
void NetBuffer::Send(const char * buffer,int length,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879012"></a>

## NetBuffer::Receive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 105 · prototype

```
int NetBuffer::Receive(char * buffer,int length,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879013"></a>

## NetBuffer::IsAccepted

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 106 · function

```
bool NetBuffer::IsAccepted()
```

AST · строки 106–110

```
108 Если ( transport )
108   Возвращает transport->IsAccepted()
109 Иначе
109   Возвращает false
```

<a id="sym-1879014"></a>

## NetBuffer::Flush

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 113 · function

```
void NetBuffer::Flush(Error * e)
```

Передаёт управление Flush с аргументами  e, e . Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает Flush( e, e )
```

<a id="sym-1879015"></a>

## NetBuffer::Close

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 115 · function

```
void NetBuffer::Close()
```

Передаёт управление transport->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–116

```
116 Вызывает transport->Close()
```

<a id="sym-1879016"></a>

## NetBuffer::IsAlive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 118 · prototype

```
int NetBuffer::IsAlive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879017"></a>

## NetBuffer::SetBreak

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 119 · function

```
void NetBuffer::SetBreak(KeepAlive * breakCallback)
```

Передаёт управление transport->SetBreak с аргументами  breakCallback . Сам вызов записан как отдельная инструкция.

AST · строки 119–120

```
120 Вызывает transport->SetBreak( breakCallback )
```

<a id="sym-1879018"></a>

## NetBuffer::GetSendBuffering

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 121 · function

```
int NetBuffer::GetSendBuffering()
```

Возвращает результат transport->GetSendBuffering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–122

```
122 Возвращает transport->GetSendBuffering()
```

<a id="sym-1879019"></a>

## NetBuffer::GetRecvBuffering

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 123 · function

```
int NetBuffer::GetRecvBuffering()
```

Возвращает результат transport->GetRecvBuffering без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–124

```
124 Возвращает transport->GetRecvBuffering()
```

<a id="sym-1879020"></a>

## NetBuffer::GetEncryptionType

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 125 · function

```
void NetBuffer::GetEncryptionType(StrBuf & value)
```

Передаёт управление transport->GetEncryptionType с аргументами  value . Сам вызов записан как отдельная инструкция.

AST · строки 125–126

```
126 Вызывает transport->GetEncryptionType( value )
```

<a id="sym-1879021"></a>

## NetBuffer::GetPeerFingerprint

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 127 · function

```
void NetBuffer::GetPeerFingerprint(StrBuf & value)
```

Передаёт управление transport->GetPeerFingerprint с аргументами  value . Сам вызов записан как отдельная инструкция.

AST · строки 127–128

```
128 Вызывает transport->GetPeerFingerprint( value )
```

<a id="sym-1879022"></a>

## NetBuffer::GetPeerCredentials

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 129 · function

```
NetSslCredentials * NetBuffer::GetPeerCredentials()
```

Возвращает результат transport->GetPeerCredentials без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–130

```
130 Возвращает transport->GetPeerCredentials()
```

<a id="sym-1879023"></a>

## NetBuffer::Receive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 137 · prototype

```
int NetBuffer::Receive(char * buf,int len,Error * re,Error * se)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879024"></a>

## NetBuffer::Send

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 138 · prototype

```
void NetBuffer::Send(const char * buf,int len,Error * re,Error * se)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879025"></a>

## NetBuffer::Flush

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 139 · prototype

```
void NetBuffer::Flush(Error * re,Error * se)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879026"></a>

## NetBuffer::Fill

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 140 · prototype

```
int NetBuffer::Fill(Error * re,Error * se)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879027"></a>

## NetBuffer::SetBufferSizes

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 142 · prototype

```
void NetBuffer::SetBufferSizes(int recvSize,int sendSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879028"></a>

## NetBuffer::ResizeBuffer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 143 · prototype

```
void NetBuffer::ResizeBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879029"></a>

## NetBuffer::SendCompression

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 145 · prototype

```
void NetBuffer::SendCompression(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879030"></a>

## NetBuffer::RecvCompression

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 146 · prototype

```
void NetBuffer::RecvCompression(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879031"></a>

## NetBuffer::RecvReady

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 148 · function

```
int NetBuffer::RecvReady()
```

AST · строки 148–148

```
148 Возвращает ioPtrs.recvPtr - recvPtr
```

<a id="sym-1879032"></a>

## NetBuffer::DuplexReady

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 149 · function

```
int NetBuffer::DuplexReady()
```

AST · строки 149–149

```
149 Возвращает RecvReady() || transport->DuplexReady()
```

<a id="sym-1879033"></a>

## NetBuffer::GetFd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 150 · function

```
int NetBuffer::GetFd()
```

AST · строки 150–150

```
150 Возвращает transport ? transport->GetFd() : -1
```

<a id="sym-1879034"></a>

## NetBuffer::GetInfo

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 152 · function

```
int NetBuffer::GetInfo(StrBuf * b)
```

Возвращает результат transport->GetInfo с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–153

```
153 Возвращает transport->GetInfo( b )
```

<a id="sym-1879035"></a>

## NetBuffer::RecvDone

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 158 · function

```
int NetBuffer::RecvDone()
```

AST · строки 158–158

```
158 Возвращает recvPtr - recvBuf.Text()
```

<a id="sym-1879036"></a>

## NetBuffer::RecvRoom

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 159 · function

```
int NetBuffer::RecvRoom()
```

AST · строки 159–159

```
159 Возвращает ioPtrs.recvEnd - ioPtrs.recvPtr
```

<a id="sym-1879037"></a>

## NetBuffer::SendDone

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 160 · function

```
int NetBuffer::SendDone()
```

AST · строки 160–160

```
160 Возвращает ioPtrs.sendPtr - sendBuf.Text()
```

<a id="sym-1879038"></a>

## NetBuffer::SendReady

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 161 · function

```
int NetBuffer::SendReady()
```

AST · строки 161–161

```
161 Возвращает ioPtrs.sendEnd - ioPtrs.sendPtr
```

<a id="sym-1879039"></a>

## NetBuffer::SendRoom

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 162 · function

```
int NetBuffer::SendRoom()
```

AST · строки 162–162

```
162 Возвращает sendBuf.End() - ioPtrs.sendEnd
```

<a id="sym-1879040"></a>

## NetBuffer::ResetRecv

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 164 · function

```
void NetBuffer::ResetRecv()
```

AST · строки 164–169

```
166 Записывает в recvPtr значение recvBuf.Text()
167 Записывает в ioPtrs.recvPtr значение recvBuf.Text()
168 Записывает в ioPtrs.recvEnd значение recvBuf.End()
```

<a id="sym-1879041"></a>

## NetBuffer::ResetSend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 171 · function

```
void NetBuffer::ResetSend()
```

AST · строки 171–175

```
173 Записывает в ioPtrs.sendPtr значение sendBuf.Text()
174 Записывает в ioPtrs.sendEnd значение sendBuf.Text()
```

<a id="sym-1879042"></a>

## NetBuffer::PackRecv

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 177 · function

```
void NetBuffer::PackRecv()
```

AST · строки 177–193

```
179 Если ( RecvDone() )
181   Объявляет — int l = RecvReady();
182   Если ( l == 0 )
184     Записывает в recvPtr значение ioPtrs.recvPtr = recvBuf.Text()
186   Иначе
186     Если ( !RecvRoom() )
188       Вызывает memmove( recvBuf.Text(), recvPtr, l )
189       Записывает в recvPtr значение recvBuf.Text()
190       Записывает в ioPtrs.recvPtr значение recvBuf.Text() + l
```

<a id="sym-1879043"></a>

## NetBuffer::PackSend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netbuffer.h, строка 195 · function

```
void NetBuffer::PackSend()
```

AST · строки 195–208

```
197 Если ( !SendReady() )
199   Вызывает ResetSend()
201 Иначе
201   Если ( !SendRoom() && SendDone() )
203     Объявляет — int l = SendReady();
204     Вызывает memmove( sendBuf.Text(), ioPtrs.sendPtr, l )
205     Записывает в ioPtrs.sendPtr значение sendBuf.Text()
206     Записывает в ioPtrs.sendEnd значение sendBuf.Text() + l
```

<a id="sym-1879044"></a>

## NetEndPoint::Create

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 75 · prototype

```
NetEndPoint * NetEndPoint::Create(const char * addr,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879045"></a>

## NetEndPoint::GetAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 76 · function

```
StrPtr NetEndPoint::GetAddress()
```

Возвращает результат ppaddr.HostPort без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает ppaddr.HostPort()
```

<a id="sym-1879046"></a>

## NetEndPoint::GetExpiration

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 77 · prototype

```
void NetEndPoint::GetExpiration(StrBuf & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879047"></a>

## NetEndPoint::~NetEndPoint

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 79 · prototype

```
NetEndPoint::~NetEndPoint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879048"></a>

## NetEndPoint::GetListenAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 81 · prototype

```
StrPtr * NetEndPoint::GetListenAddress(int raf_flags)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879049"></a>

## NetEndPoint::GetHost

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 82 · prototype

```
StrPtr * NetEndPoint::GetHost()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879050"></a>

## NetEndPoint::GetPrintableHost

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 85 · function

```
StrBuf NetEndPoint::GetPrintableHost()
```

AST · строки 85–88

```
87 Возвращает *GetHost()
```

<a id="sym-1879051"></a>

## NetEndPoint::GetMyFingerprint

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 90 · function

```
void NetEndPoint::GetMyFingerprint(StrBuf & value)
```

Передаёт управление value.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает value.Clear()
```

<a id="sym-1879052"></a>

## NetEndPoint::SetCipherList

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 95 · function

```
void NetEndPoint::SetCipherList(const StrPtr * value)
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1879053"></a>

## NetEndPoint::SetCipherSuites

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 96 · function

```
void NetEndPoint::SetCipherSuites(const StrPtr * value)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1879054"></a>

## NetEndPoint::IsAccepted

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 97 · function

```
bool NetEndPoint::IsAccepted()
```

AST · строки 97–100

```
99 Возвращает isAccepted
```

<a id="sym-1879055"></a>

## NetEndPoint::Listen

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 102 · prototype

```
void NetEndPoint::Listen(Error * e)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879056"></a>

## NetEndPoint::ListenCheck

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 103 · prototype

```
void NetEndPoint::ListenCheck(Error * e)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879057"></a>

## NetEndPoint::CheaterCheck

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 104 · prototype

```
int NetEndPoint::CheaterCheck(const char * port)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879058"></a>

## NetEndPoint::Unlisten

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 105 · prototype

```
void NetEndPoint::Unlisten()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879059"></a>

## NetEndPoint::Connect

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 107 · prototype

```
NetTransport * NetEndPoint::Connect(Error * e)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879060"></a>

## NetEndPoint::Accept

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 108 · prototype

```
NetTransport * NetEndPoint::Accept(KeepAlive *,Error * e)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879061"></a>

## NetEndPoint::IsSingle

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 110 · prototype

```
int NetEndPoint::IsSingle()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879062"></a>

## NetEndPoint::IsSSL

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 111 · function

```
int NetEndPoint::IsSSL()
```

AST · строки 111–111

```
111 Возвращает 0
```

<a id="sym-1879063"></a>

## NetEndPoint::GetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 113 · function

```
NetPortParser & NetEndPoint::GetPortParser()
```

Границы Ctags · строки 113–113

```
113 Возвращает ppaddr
```

<a id="sym-1879064"></a>

## NetEndPoint::GetFd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 119 · function

```
int NetEndPoint::GetFd()
```

AST · строки 119–119

```
119 Возвращает -1
```

<a id="sym-1879065"></a>

## NetTransport::~NetTransport

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 125 · prototype

```
NetTransport::~NetTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879066"></a>

## NetTransport::ClientMismatch

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 126 · prototype

```
void NetTransport::ClientMismatch(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879067"></a>

## NetTransport::SetMaxWait

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 127 · function

```
void NetTransport::SetMaxWait(const int maxWait)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1879068"></a>

## NetTransport::DoHandshake

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 128 · function

```
void NetTransport::DoHandshake(Error *)
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1879069"></a>

## NetTransport::HasAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 130 · prototype

```
bool NetTransport::HasAddress()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879070"></a>

## NetTransport::GetAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 131 · prototype

```
StrPtr * NetTransport::GetAddress(int raf_flags)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879071"></a>

## NetTransport::GetPeerAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 132 · prototype

```
StrPtr * NetTransport::GetPeerAddress(int raf_flags)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879072"></a>

## NetTransport::GetPortNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 133 · function

```
int NetTransport::GetPortNum()
```

AST · строки 133–136

```
135 Возвращает -1
```

<a id="sym-1879073"></a>

## NetTransport::IsSockIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 137 · function

```
bool NetTransport::IsSockIPv6()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–140

```
139 Возвращает false
```

<a id="sym-1879074"></a>

## NetTransport::IsAccepted

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 141 · prototype

```
bool NetTransport::IsAccepted()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879075"></a>

## NetTransport::Send

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 143 · prototype

```
void NetTransport::Send(const char * buffer,int length,Error * e)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879076"></a>

## NetTransport::Receive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 144 · prototype

```
int NetTransport::Receive(char * buffer,int length,Error * e)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879077"></a>

## NetTransport::Close

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 145 · prototype

```
void NetTransport::Close()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879078"></a>

## NetTransport::SetBreak

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 146 · prototype

```
void NetTransport::SetBreak(KeepAlive * breakCallback)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879079"></a>

## NetTransport::GetSendBuffering

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 147 · prototype

```
int NetTransport::GetSendBuffering()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879080"></a>

## NetTransport::GetRecvBuffering

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 148 · prototype

```
int NetTransport::GetRecvBuffering()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879081"></a>

## NetTransport::GetEncryptionType

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 149 · function

```
void NetTransport::GetEncryptionType(StrBuf & value)
```

Передаёт управление value.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает value.Clear()
```

<a id="sym-1879082"></a>

## NetTransport::GetPeerFingerprint

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 154 · function

```
void NetTransport::GetPeerFingerprint(StrBuf & value)
```

Передаёт управление value.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает value.Clear()
```

<a id="sym-1879083"></a>

## NetTransport::GetPeerCredentials

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 159 · function

```
NetSslCredentials * NetTransport::GetPeerCredentials()
```

AST · строки 159–162

```
161 Возвращает 0
```

<a id="sym-1879084"></a>

## NetTransport::SendOrReceive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 165 · prototype

```
int NetTransport::SendOrReceive(NetIoPtrs & io,Error * se,Error * re)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879085"></a>

## NetTransport::DuplexReady

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 166 · prototype

```
int NetTransport::DuplexReady()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879086"></a>

## NetTransport::GetInfo

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 169 · function

```
int NetTransport::GetInfo(StrBuf *)
```

AST · строки 169–169

```
169 Возвращает 0
```

<a id="sym-1879087"></a>

## NetTransport::GetFd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 173 · function

```
int NetTransport::GetFd()
```

AST · строки 173–173

```
173 Возвращает -1
```

<a id="sym-1879088"></a>

## NetTransport::CheckForHandshake

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 176 · prototype

```
PeekResults NetTransport::CheckForHandshake(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879089"></a>

## NetTransport::Peek

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netconnect.h, строка 177 · prototype

```
int NetTransport::Peek(int fd,char * buffer,int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879090"></a>

## NetPortParser::NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 29 · prototype

```
NetPortParser::NetPortParser()
```

Комментарий исходника

```
Orthodox Canonical Form (OCF) methods
```

<a id="sym-1879091"></a>

## NetPortParser::NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 31 · prototype

```
NetPortParser::NetPortParser(const StrRef & portstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879092"></a>

## NetPortParser::NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 34 · prototype

```
NetPortParser::NetPortParser(const StrRef & portstr,const Prefix * extraTransports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879093"></a>

## NetPortParser::NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 38 · prototype

```
NetPortParser::NetPortParser(const char * portstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879094"></a>

## NetPortParser::NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 41 · prototype

```
NetPortParser::NetPortParser(const NetPortParser & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879095"></a>

## NetPortParser::~NetPortParser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 45 · prototype

```
NetPortParser::~NetPortParser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879096"></a>

## NetPortParser::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 48 · prototype

```
const NetPortParser & NetPortParser::operator =(const NetPortParser & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879097"></a>

## NetPortParser::operator ==

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 52 · prototype

```
bool NetPortParser::operator ==(const NetPortParser & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879098"></a>

## NetPortParser::operator !=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 56 · prototype

```
bool NetPortParser::operator !=(const NetPortParser & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879099"></a>

## NetPortParser::MustRfc3484

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 62 · prototype

```
bool NetPortParser::MustRfc3484() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879100"></a>

## NetPortParser::MayIPv4

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 65 · prototype

```
bool NetPortParser::MayIPv4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879101"></a>

## NetPortParser::MayIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 68 · prototype

```
bool NetPortParser::MayIPv6() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879102"></a>

## NetPortParser::PreferIPv4

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 71 · prototype

```
bool NetPortParser::PreferIPv4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879103"></a>

## NetPortParser::PreferIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 74 · prototype

```
bool NetPortParser::PreferIPv6() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879104"></a>

## NetPortParser::WantIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 78 · prototype

```
bool NetPortParser::WantIPv6() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879105"></a>

## NetPortParser::MayJSH

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 81 · prototype

```
bool NetPortParser::MayJSH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879106"></a>

## NetPortParser::MustJSH

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 84 · prototype

```
bool NetPortParser::MustJSH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879107"></a>

## NetPortParser::MayRSH

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 87 · prototype

```
bool NetPortParser::MayRSH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879108"></a>

## NetPortParser::MustRSH

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 90 · prototype

```
bool NetPortParser::MustRSH() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879109"></a>

## NetPortParser::MustSSL

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 93 · prototype

```
bool NetPortParser::MustSSL() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879110"></a>

## NetPortParser::MustIPv4

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 96 · prototype

```
bool NetPortParser::MustIPv4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879111"></a>

## NetPortParser::MustIPv6

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 99 · prototype

```
bool NetPortParser::MustIPv6() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879112"></a>

## NetPortParser::Transport

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 102 · function

```
const StrBuf & NetPortParser::Transport() const
```

AST · строки 102–105

```
104 Возвращает mTransport
```

<a id="sym-1879113"></a>

## NetPortParser::Port

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 108 · function

```
const StrPtr & NetPortParser::Port() const
```

AST · строки 108–111

```
110 Возвращает mPort
```

<a id="sym-1879114"></a>

## NetPortParser::PortNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 114 · prototype

```
int NetPortParser::PortNum() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879115"></a>

## NetPortParser::Host

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 117 · function

```
const StrPtr & NetPortParser::Host() const
```

AST · строки 117–120

```
119 Возвращает mHost
```

<a id="sym-1879116"></a>

## NetPortParser::HostPort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 123 · function

```
const StrPtr & NetPortParser::HostPort() const
```

AST · строки 123–126

```
125 Возвращает mHostPort
```

<a id="sym-1879117"></a>

## NetPortParser::String

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 129 · function

```
const StrBuf & NetPortParser::String() const
```

AST · строки 129–132

```
131 Возвращает mPortString
```

<a id="sym-1879118"></a>

## NetPortParser::ZoneID

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 135 · function

```
const StrPtr & NetPortParser::ZoneID() const
```

AST · строки 135–138

```
137 Возвращает mZoneID
```

<a id="sym-1879119"></a>

## NetPortParser::String

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 142 · prototype

```
const StrBuf NetPortParser::String(PPOpts opts) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879120"></a>

## NetPortParser::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 150 · prototype

```
void NetPortParser::Parse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879121"></a>

## NetPortParser::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 153 · prototype

```
void NetPortParser::Parse(const StrRef & portstr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879122"></a>

## NetPortParser::IsValid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 156 · prototype

```
bool NetPortParser::IsValid(Error * e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879123"></a>

## NetPortParser::GetQualifiedP4Port

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 159 · prototype

```
const StrBuf NetPortParser::GetQualifiedP4Port(StrBuf & serverSpecAddr,Error & e) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879124"></a>

## NetPortParser::FindPrefix

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/netportparser.h, строка 196 · prototype

```
const Prefix * NetPortParser::FindPrefix(const char * prefix,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879125"></a>

## NtDemanglePath

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntmangle.h, строка 16 · prototype

```
void NtDemanglePath(char * path83,StrBuf * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879126"></a>

## NtService::NtService

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 49 · prototype

```
NtService::NtService()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879127"></a>

## NtService::~NtService

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 50 · prototype

```
NtService::~NtService()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879128"></a>

## NtService::Start

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 54 · prototype

```
void NtService::Start(int (* entryPt)(DWORD,char **),char * svc,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879129"></a>

## NtService::SetStatus

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 59 · prototype

```
void NtService::SetStatus(states state=no_change,DWORD win32_exitcode=0,DWORD specific_code=0,DWORD wait_hint=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879130"></a>

## NtService::ControlHandler

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 73 · prototype

```
void WINAPI NtService::ControlHandler(DWORD opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879131"></a>

## NtService::StaticRun

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 74 · prototype

```
void NtService::StaticRun(DWORD argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879132"></a>

## NtService::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 78 · prototype

```
void NtService::Run(DWORD argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879133"></a>

## NtService::Stop

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ntservice.h, строка 79 · prototype

```
void NtService::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879134"></a>

## Options::Options

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 48 · function

```
Options::Options()
```

Выполняет присваивание optc из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в optc значение 0
```

<a id="sym-1879135"></a>

## Options::Options

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 49 · prototype

```
Options::Options(const Options & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879136"></a>

## Options::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 50 · function

```
void Options::Reset()
```

Выполняет присваивание optc из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 50–50

```
50 Записывает в optc значение 0
```

<a id="sym-1879137"></a>

## Options::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 414 · prototype

```
void Options::Parse(int & argc,char ** & argv,const char * opts,int flag,const ErrorId & usage,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879138"></a>

## Options::ParseLong

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 417 · prototype

```
void Options::ParseLong(int & argc,char ** & argv,const char * opts,const int * longOpts,int flag,const ErrorId & usage,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879139"></a>

## Options::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 421 · prototype

```
void Options::Parse(int & argc,StrPtr * & argv,const char * opts,int flag,const ErrorId & usage,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879140"></a>

## Options::ParseLong

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 424 · prototype

```
void Options::ParseLong(int & argc,StrPtr * & argv,const char * opts,const int * longOpts,int flag,const ErrorId & usage,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879141"></a>

## Options::ParseTest

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 428 · prototype

```
void Options::ParseTest(int & argc,StrPtr * & argv,const char * opts,const int * longOpts,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879142"></a>

## Options::operator []

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 431 · function

```
StrPtr * Options::operator [](int opt)
```

Возвращает результат GetValue с аргументами  opt, 0, 0 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–432

```
432 Возвращает GetValue( opt, 0, 0 )
```

<a id="sym-1879143"></a>

## Options::GetValue

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 434 · function

```
StrPtr * Options::GetValue(int opt,int subopt)
```

Возвращает результат GetValue с аргументами  opt, 0, subopt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–435

```
435 Возвращает GetValue( opt, 0, subopt )
```

<a id="sym-1879144"></a>

## Options::GetValue

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 437 · prototype

```
StrPtr * Options::GetValue(int opt,char flag2,int subopt)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 432](symbols-1880.md#sym-1879142)

<a id="sym-1879145"></a>

## Options::FormatOption

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 439 · prototype

```
int Options::FormatOption(int i,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879146"></a>

## Options::FormatOption

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 440 · prototype

```
int Options::FormatOption(int i,StrBuf & f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879147"></a>

## Options::HasOption

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 441 · prototype

```
int Options::HasOption(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879148"></a>

## Options::GetOptionName

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 442 · prototype

```
void Options::GetOptionName(int i,StrBuf & sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879149"></a>

## Options::GetOptionValue

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 443 · prototype

```
void Options::GetOptionValue(int i,StrBuf & sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879150"></a>

## Options::FindCode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 445 · prototype

```
int Options::FindCode(const int code,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879151"></a>

## Options::GetShortForm

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 446 · prototype

```
int Options::GetShortForm(const int ilist,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879152"></a>

## Options::GetLongForm

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/options.h, строка 447 · prototype

```
const char * Options::GetLongForm(const int ilist,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879153"></a>

## P4Libraries::Initialize

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 60 · prototype

```
void P4Libraries::Initialize(const int libraries,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879154"></a>

## P4Libraries::Shutdown

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 61 · prototype

```
void P4Libraries::Shutdown(const int libraries,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879155"></a>

## P4Libraries::DisableZlibOptimization

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 62 · prototype

```
void P4Libraries::DisableZlibOptimization()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879156"></a>

## P4Libraries::DisableFileSysCreateOnIntr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 63 · prototype

```
void P4Libraries::DisableFileSysCreateOnIntr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879157"></a>

## P4Libraries::EnableFileSysCreateOnIntr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 64 · prototype

```
void P4Libraries::EnableFileSysCreateOnIntr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879158"></a>

## P4Libraries::InitializeThread

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 68 · prototype

```
void P4Libraries::InitializeThread(const int libraries,Error * e)
```

Комментарий исходника

```
Note that these are internal routines for Perforce products
and are not necessary to call for general P4API use.
```

<a id="sym-1879159"></a>

## P4Libraries::ShutdownThread

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/p4libs.h, строка 69 · prototype

```
void P4Libraries::ShutdownThread(const int libraries,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879160"></a>

## std::default_delete::operator ()

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 55 · prototype

```
void std::default_delete::operator ()(PathSys ** ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879161"></a>

## PathSys::~PathSys

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 68 · prototype

```
PathSys::~PathSys()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879162"></a>

## PathSys::SetCanon

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 70 · prototype

```
void PathSys::SetCanon(const StrPtr & root,const StrPtr & canon)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879163"></a>

## PathSys::SetLocal

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 71 · prototype

```
void PathSys::SetLocal(const StrPtr & root,const StrPtr & local)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879164"></a>

## PathSys::GetCanon

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 73 · prototype

```
int PathSys::GetCanon(const StrPtr & root,StrBuf & t)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879165"></a>

## PathSys::ToParent

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 74 · prototype

```
int PathSys::ToParent(StrBuf * file=0)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879166"></a>

## PathSys::IsUnderRoot

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 75 · prototype

```
int PathSys::IsUnderRoot(const StrPtr & root)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879167"></a>

## PathSys::SetCharSet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 76 · prototype

```
void PathSys::SetCharSet(int=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879168"></a>

## PathSys::Expand

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 78 · prototype

```
void PathSys::Expand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879169"></a>

## PathSys::Create

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 80 · prototype

```
PathSys * PathSys::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879170"></a>

## PathSys::Create

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 81 · prototype

```
PathSys * PathSys::Create(const StrPtr & os,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879171"></a>

## PathSys::CreateUPtr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 83 · prototype

```
PathSysUPtr PathSys::CreateUPtr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879172"></a>

## PathSys::CreateUPtr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 84 · prototype

```
PathSysUPtr PathSys::CreateUPtr(const StrPtr & os,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879173"></a>

## PathSys::GetOS

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 86 · prototype

```
const char * PathSys::GetOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879174"></a>

## PathSys::Create

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/pathsys.h, строка 89 · prototype

```
PathSys * PathSys::Create(int os)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879175"></a>

## RunArgs::RunArgs

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 105 · function

```
RunArgs::RunArgs()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1879176"></a>

## RunArgs::RunArgs

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 106 · function

```
RunArgs::RunArgs(const StrPtr & cmd)
```

Выполняет присваивание buf из cmd. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в buf значение cmd
```

<a id="sym-1879177"></a>

## RunArgs::AddArg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 108 · prototype

```
void RunArgs::AddArg(const StrPtr & arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-1880.md#sym-1879182) · [строка 116](symbols-1880.md#sym-1879183)

<a id="sym-1879178"></a>

## RunArgs::AddArg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 109 · prototype

```
void RunArgs::AddArg(const char * arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 115](symbols-1880.md#sym-1879182) · [строка 116](symbols-1880.md#sym-1879183)

<a id="sym-1879179"></a>

## RunArgs::SetArgs

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 110 · prototype

```
void RunArgs::SetArgs(int argc,const char * const * argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879180"></a>

## RunArgs::AddCmd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 111 · prototype

```
void RunArgs::AddCmd(const char * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879181"></a>

## RunArgs::SetBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 113 · function

```
StrBuf & RunArgs::SetBuf()
```

Границы Ctags · строки 113–113

```
113 Вызывает buf.Clear()
113 Возвращает buf
```

<a id="sym-1879182"></a>

## RunArgs::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 115 · function

```
RunArgs & RunArgs::operator <<(const char * a)
```

Границы Ctags · строки 115–115

```
115 Вызывает AddArg( a )
115 Возвращает *this
```

<a id="sym-1879183"></a>

## RunArgs::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 116 · function

```
RunArgs & RunArgs::operator <<(const StrPtr & a)
```

Границы Ctags · строки 116–116

```
116 Вызывает AddArg( a )
116 Возвращает *this
```

<a id="sym-1879184"></a>

## RunArgs::Text

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 118 · function

```
char * RunArgs::Text()
```

Возвращает результат buf.Text без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает buf.Text()
```

<a id="sym-1879185"></a>

## RunArgs::Argc

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 124 · prototype

```
int RunArgs::Argc(char ** argv,int nargv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879186"></a>

## RunArgv::RunArgv

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 138 · prototype

```
RunArgv::RunArgv()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879187"></a>

## RunArgv::~RunArgv

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 140 · prototype

```
RunArgv::~RunArgv()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879188"></a>

## RunArgv::AddArg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 142 · prototype

```
void RunArgv::AddArg(const StrPtr & arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1880.md#sym-1879192) · [строка 148](symbols-1880.md#sym-1879193)

<a id="sym-1879189"></a>

## RunArgv::AddArg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 143 · prototype

```
void RunArgv::AddArg(const char * arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 147](symbols-1880.md#sym-1879192) · [строка 148](symbols-1880.md#sym-1879193)

<a id="sym-1879190"></a>

## RunArgv::SetArgs

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 144 · prototype

```
void RunArgv::SetArgs(int argc,const char * const * argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879191"></a>

## RunArgv::AddCmd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 145 · prototype

```
void RunArgv::AddCmd(const char * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879192"></a>

## RunArgv::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 147 · function

```
RunArgv & RunArgv::operator <<(const char * a)
```

Границы Ctags · строки 147–147

```
147 Вызывает AddArg( a )
147 Возвращает *this
```

<a id="sym-1879193"></a>

## RunArgv::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 148 · function

```
RunArgv & RunArgv::operator <<(const StrPtr & a)
```

Границы Ctags · строки 148–148

```
148 Вызывает AddArg( a )
148 Возвращает *this
```

<a id="sym-1879194"></a>

## RunArgv::Text

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 150 · prototype

```
char * RunArgv::Text(StrBuf & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879195"></a>

## RunArgv::Argc

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 156 · prototype

```
int RunArgv::Argc(char ** argv,int nargv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879196"></a>

## RunCommand::RunShell

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 164 · prototype

```
int RunCommand::RunShell(const StrPtr * cmd,int & canLaunch,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879197"></a>

## RunCommand::RunCommand

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 166 · prototype

```
RunCommand::RunCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879198"></a>

## RunCommand::~RunCommand

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 167 · prototype

```
RunCommand::~RunCommand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879199"></a>

## RunCommand::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 169 · prototype

```
int RunCommand::Run(RunArgs & cmd,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879200"></a>

## RunCommand::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 170 · prototype

```
int RunCommand::Run(RunArgv & cmd,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879201"></a>

## RunCommand::RunInWindow

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 171 · prototype

```
int RunCommand::RunInWindow(RunArgs & cmd,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879202"></a>

## RunCommand::RunInWindow

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 172 · prototype

```
int RunCommand::RunInWindow(RunArgv & cmd,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879203"></a>

## RunCommand::RunChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 173 · prototype

```
void RunCommand::RunChild(RunArgs & cmd,int opts,int f[2],Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879204"></a>

## RunCommand::RunChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 174 · prototype

```
void RunCommand::RunChild(RunArgv & cmd,int opts,int f[2],Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879205"></a>

## RunCommand::DoRunChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 175 · prototype

```
void RunCommand::DoRunChild(char * cmdText,char * argv[],int opts,int fds[2],Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879206"></a>

## RunCommand::SetAbandon

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 177 · function

```
void RunCommand::SetAbandon()
```

Выполняет присваивание abandon из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в abandon значение true
```

<a id="sym-1879207"></a>

## RunCommand::WaitChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 178 · prototype

```
int RunCommand::WaitChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879208"></a>

## RunCommand::StopChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 179 · prototype

```
void RunCommand::StopChild()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879209"></a>

## RunCommand::PollChild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 180 · prototype

```
bool RunCommand::PollChild(unsigned long millisecs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879210"></a>

## RunCommandIo::RunCommandIo

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 199 · prototype

```
RunCommandIo::RunCommandIo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879211"></a>

## RunCommandIo::~RunCommandIo

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 200 · prototype

```
RunCommandIo::~RunCommandIo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879212"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 202 · prototype

```
int RunCommandIo::Run(RunArgs & cmd,const StrPtr & in,StrBuf & out,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879213"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 204 · function

```
int RunCommandIo::Run(RunArgs & cmd,StrBuf & result,Error * e)
```

AST · строки 204–205

```
205 Возвращает Run( cmd, StrRef::Null(), result, e )
```

<a id="sym-1879214"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 207 · function

```
void RunCommandIo::Run(RunArgs & cmd,Error * e)
```

Передаёт управление RunChild с аргументами  cmd, RCO_AS_SHELL, fds, e . Сам вызов записан как отдельная инструкция.

AST · строки 207–208

```
208 Вызывает RunChild( cmd, RCO_AS_SHELL, fds, e )
```

<a id="sym-1879215"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 211 · prototype

```
int RunCommandIo::Run(RunArgv & cmd,const StrPtr & in,StrBuf & out,Error * e)
```

Комментарий исходника

```
RunArgv flavors
```

<a id="sym-1879216"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 213 · function

```
int RunCommandIo::Run(RunArgv & cmd,StrBuf & result,Error * e)
```

AST · строки 213–214

```
214 Возвращает Run( cmd, StrRef::Null(), result, e )
```

<a id="sym-1879217"></a>

## RunCommandIo::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 216 · function

```
void RunCommandIo::Run(RunArgv & cmd,Error * e)
```

Передаёт управление RunChild с аргументами  cmd, RCO_AS_SHELL, fds, e . Сам вызов записан как отдельная инструкция.

AST · строки 216–217

```
217 Вызывает RunChild( cmd, RCO_AS_SHELL, fds, e )
```

<a id="sym-1879218"></a>

## RunCommandIo::ProcessRunResults

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 219 · prototype

```
int RunCommandIo::ProcessRunResults(const StrPtr & in,StrBuf & out,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879219"></a>

## RunCommandIo::Write

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 221 · prototype

```
void RunCommandIo::Write(const StrPtr & in,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879220"></a>

## RunCommandIo::Read

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 222 · prototype

```
int RunCommandIo::Read(const StrPtr & out,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879221"></a>

## RunCommandIo::ReadError

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 223 · prototype

```
StrPtr * RunCommandIo::ReadError(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879222"></a>

## RunCommandIo::Read

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/runcmd.h, строка 226 · prototype

```
int RunCommandIo::Read(char * buf,int length,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879223"></a>

## ServerHelperApi::ServerHelperApi

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 188 · prototype

```
ServerHelperApi::ServerHelperApi(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879224"></a>

## ServerHelperApi::~ServerHelperApi

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 189 · prototype

```
ServerHelperApi::~ServerHelperApi()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879225"></a>

## ServerHelperApi::Exists

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 193 · prototype

```
int ServerHelperApi::Exists(ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879226"></a>

## ServerHelperApi::CopyConfiguration

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 194 · prototype

```
int ServerHelperApi::CopyConfiguration(ServerHelperApi * remoteServer,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879227"></a>

## ServerHelperApi::PrepareToCloneRemote

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 196 · prototype

```
int ServerHelperApi::PrepareToCloneRemote(ServerHelperApi * remoteServer,const char * remote,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879228"></a>

## ServerHelperApi::PrepareToCloneRemote

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 198 · prototype

```
int ServerHelperApi::PrepareToCloneRemote(ServerHelperApi * remoteServer,const StrPtr * remote,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879229"></a>

## ServerHelperApi::PrepareToCloneFilepath

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 200 · prototype

```
int ServerHelperApi::PrepareToCloneFilepath(ServerHelperApi * remoteServer,const StrPtr * filePath,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879230"></a>

## ServerHelperApi::PrepareToCloneFilepath

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 202 · prototype

```
int ServerHelperApi::PrepareToCloneFilepath(ServerHelperApi * remoteServer,const char * filePath,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879231"></a>

## ServerHelperApi::InitLocalServer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 204 · prototype

```
int ServerHelperApi::InitLocalServer(ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879232"></a>

## ServerHelperApi::CloneFromRemote

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 205 · prototype

```
int ServerHelperApi::CloneFromRemote(int depth,int noArchivesFlag,const StrPtr * debugFlag,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879233"></a>

## ServerHelperApi::CloneFromRemote

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 209 · prototype

```
int ServerHelperApi::CloneFromRemote(int depth,int noArchivesFlag,const char * debugFlag,ClientUser * ui,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879234"></a>

## ServerHelperApi::SetDebug

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 217 · prototype

```
void ServerHelperApi::SetDebug(StrPtr * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879235"></a>

## ServerHelperApi::SetQuiet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 218 · prototype

```
void ServerHelperApi::SetQuiet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879236"></a>

## ServerHelperApi::GetQuiet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 219 · prototype

```
int ServerHelperApi::GetQuiet()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879237"></a>

## ServerHelperApi::SetDefaultStream

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 223 · prototype

```
void ServerHelperApi::SetDefaultStream(const char * s,Error * e)
```

Комментарий исходника

```
Sets the default mainline stream
Must be called before CopyConfiguration() and InitLocalServer().
```

<a id="sym-1879238"></a>

## ServerHelperApi::SetDefaultStream

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 224 · prototype

```
void ServerHelperApi::SetDefaultStream(const StrPtr * s,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879239"></a>

## ServerHelperApi::SetApplication

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 227 · prototype

```
void ServerHelperApi::SetApplication(const StrPtr * a)
```

Комментарий исходника

```
Sets the application (server is licensed only for a single application)
```

<a id="sym-1879240"></a>

## ServerHelperApi::SetCaseFlag

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 230 · prototype

```
void ServerHelperApi::SetCaseFlag(const StrPtr * c,Error * e)
```

Комментарий исходника

```
Alternatives to Discover()
```

<a id="sym-1879241"></a>

## ServerHelperApi::SetCaseFlag

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 231 · prototype

```
void ServerHelperApi::SetCaseFlag(const char * c,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879242"></a>

## ServerHelperApi::SetUnicode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 232 · prototype

```
void ServerHelperApi::SetUnicode(int u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879243"></a>

## ServerHelperApi::GetCaseFlag

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 233 · prototype

```
StrPtr ServerHelperApi::GetCaseFlag()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879244"></a>

## ServerHelperApi::GetUnicode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 234 · prototype

```
int ServerHelperApi::GetUnicode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879245"></a>

## ServerHelperApi::SetDvcsDir

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 237 · prototype

```
int ServerHelperApi::SetDvcsDir(const char * c,Error * e)
```

Комментарий исходника

```
Generic Getters/Setters
```

<a id="sym-1879246"></a>

## ServerHelperApi::SetServerExecutable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 238 · prototype

```
void ServerHelperApi::SetServerExecutable(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879247"></a>

## ServerHelperApi::SetPort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 239 · prototype

```
int ServerHelperApi::SetPort(const char * c,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879248"></a>

## ServerHelperApi::SetUser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 240 · prototype

```
void ServerHelperApi::SetUser(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879249"></a>

## ServerHelperApi::SetClient

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 241 · prototype

```
void ServerHelperApi::SetClient(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879250"></a>

## ServerHelperApi::SetPassword

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 242 · prototype

```
void ServerHelperApi::SetPassword(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879251"></a>

## ServerHelperApi::SetProg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 243 · prototype

```
void ServerHelperApi::SetProg(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879252"></a>

## ServerHelperApi::SetVersion

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 244 · prototype

```
void ServerHelperApi::SetVersion(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879253"></a>

## ServerHelperApi::SetCharset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 245 · prototype

```
void ServerHelperApi::SetCharset(const char * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879254"></a>

## ServerHelperApi::SetDvcsDir

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 247 · prototype

```
int ServerHelperApi::SetDvcsDir(const StrPtr * c,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879255"></a>

## ServerHelperApi::SetServerExecutable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 248 · prototype

```
void ServerHelperApi::SetServerExecutable(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879256"></a>

## ServerHelperApi::SetPort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 249 · prototype

```
int ServerHelperApi::SetPort(const StrPtr * c,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879257"></a>

## ServerHelperApi::SetUser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 250 · prototype

```
void ServerHelperApi::SetUser(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879258"></a>

## ServerHelperApi::SetClient

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 251 · prototype

```
void ServerHelperApi::SetClient(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879259"></a>

## ServerHelperApi::SetPassword

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 252 · prototype

```
void ServerHelperApi::SetPassword(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879260"></a>

## ServerHelperApi::SetProg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 253 · prototype

```
void ServerHelperApi::SetProg(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879261"></a>

## ServerHelperApi::SetVersion

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 254 · prototype

```
void ServerHelperApi::SetVersion(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879262"></a>

## ServerHelperApi::SetCharset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 255 · prototype

```
void ServerHelperApi::SetCharset(const StrPtr * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879263"></a>

## ServerHelperApi::SetTrans

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 257 · prototype

```
void ServerHelperApi::SetTrans(int output,int content=-2,int fnames=-2,int dialog=-2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879264"></a>

## ServerHelperApi::GetDvcsDir

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 260 · prototype

```
const StrPtr & ServerHelperApi::GetDvcsDir()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879265"></a>

## ServerHelperApi::GetServerExecutable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 261 · prototype

```
const StrPtr & ServerHelperApi::GetServerExecutable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879266"></a>

## ServerHelperApi::GetPort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 262 · prototype

```
const StrPtr & ServerHelperApi::GetPort()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879267"></a>

## ServerHelperApi::GetUser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 263 · prototype

```
const StrPtr & ServerHelperApi::GetUser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879268"></a>

## ServerHelperApi::GetClient

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 264 · prototype

```
const StrPtr & ServerHelperApi::GetClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879269"></a>

## ServerHelperApi::GetPassword

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 265 · prototype

```
const StrPtr & ServerHelperApi::GetPassword()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879270"></a>

## ServerHelperApi::GetProg

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 266 · prototype

```
const StrPtr & ServerHelperApi::GetProg()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879271"></a>

## ServerHelperApi::GetVersion

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 267 · prototype

```
const StrPtr & ServerHelperApi::GetVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879272"></a>

## ServerHelperApi::GetClient

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 271 · prototype

```
ClientApi * ServerHelperApi::GetClient(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879273"></a>

## ServerHelperApi::SetProtocol

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 273 · prototype

```
void ServerHelperApi::SetProtocol(const char * p,const char * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879274"></a>

## ServerHelperApi::SetProtocolV

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 274 · prototype

```
void ServerHelperApi::SetProtocolV(const char * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879275"></a>

## ServerHelperApi::ClearProtocol

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/serverhelperapi.h, строка 275 · prototype

```
void ServerHelperApi::ClearProtocol()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879276"></a>

## Sha1::Sha1

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 23 · function

```
Sha1::Sha1()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Clear()
```

<a id="sym-1879277"></a>

## Sha1::Sha1

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 24 · function

```
Sha1::Sha1(unsigned const char * bytes)
```

Передаёт управление Import с аргументами  bytes . Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Import( bytes )
```

<a id="sym-1879278"></a>

## Sha1::~Sha1

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 26 · function

```
Sha1::~Sha1()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1879279"></a>

## Sha1::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 28 · function

```
void Sha1::Clear()
```

Передаёт управление memset с аргументами  data, 0, Sha1Length . Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает memset( data, 0, Sha1Length )
```

<a id="sym-1879280"></a>

## Sha1::Import

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 30 · function

```
void Sha1::Import(unsigned const char * bytes)
```

Передаёт управление memcpy с аргументами  data, bytes, Sha1Length . Сам вызов записан как отдельная инструкция.

AST · строки 30–31

```
31 Вызывает memcpy( data, bytes, Sha1Length )
```

<a id="sym-1879281"></a>

## Sha1::Export

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 33 · function

```
void Sha1::Export(unsigned char * bytes) const
```

Передаёт управление memcpy с аргументами  bytes, data, Sha1Length . Сам вызов записан как отдельная инструкция.

AST · строки 33–34

```
34 Вызывает memcpy( bytes, data, Sha1Length )
```

<a id="sym-1879282"></a>

## Sha1::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 36 · function

```
int Sha1::Compare(const Sha1 & other) const
```

Возвращает результат memcmp с аргументами  data, other.data, Sha1Length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает memcmp( data, other.data, Sha1Length )
```

<a id="sym-1879283"></a>

## Sha1::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 39 · function

```
int Sha1::Compare(unsigned const char * bytes) const
```

Возвращает результат memcmp с аргументами  data, bytes, Sha1Length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–40

```
40 Возвращает memcmp( data, bytes, Sha1Length )
```

<a id="sym-1879284"></a>

## Sha1::FromString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 42 · prototype

```
void Sha1::FromString(const StrPtr * sha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879285"></a>

## Sha1::Fmt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 44 · prototype

```
void Sha1::Fmt(StrBuf & buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879286"></a>

## Sha1::IsSet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 46 · prototype

```
int Sha1::IsSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879287"></a>

## Sha1Digester::Sha1Digester

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 55 · prototype

```
Sha1Digester::Sha1Digester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879288"></a>

## Sha1Digester::~Sha1Digester

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 56 · prototype

```
Sha1Digester::~Sha1Digester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879289"></a>

## Sha1Digester::Update

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 57 · prototype

```
void Sha1Digester::Update(const StrPtr & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879290"></a>

## Sha1Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 58 · prototype

```
void Sha1Digester::Final(StrBuf & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879291"></a>

## Sha1Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 59 · prototype

```
void Sha1Digester::Final(unsigned char digest[Sha1Length])
```

Реализация для этой записи пока не установлена.

<a id="sym-1879292"></a>

## Sha1Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha1.h, строка 60 · prototype

```
void Sha1Digester::Final(Sha1 & sha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879293"></a>

## Sha256::Sha256

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 23 · function

```
Sha256::Sha256()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Clear()
```

<a id="sym-1879294"></a>

## Sha256::Sha256

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 24 · function

```
Sha256::Sha256(unsigned const char * bytes)
```

Передаёт управление Import с аргументами  bytes . Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Import( bytes )
```

<a id="sym-1879295"></a>

## Sha256::~Sha256

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 26 · function

```
Sha256::~Sha256()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1879296"></a>

## Sha256::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 28 · function

```
void Sha256::Clear()
```

Передаёт управление memset с аргументами  data, 0, Sha256Length . Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает memset( data, 0, Sha256Length )
```

<a id="sym-1879297"></a>

## Sha256::Import

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 30 · function

```
void Sha256::Import(unsigned const char * bytes)
```

Передаёт управление memcpy с аргументами  data, bytes, Sha256Length . Сам вызов записан как отдельная инструкция.

AST · строки 30–31

```
31 Вызывает memcpy( data, bytes, Sha256Length )
```

<a id="sym-1879298"></a>

## Sha256::Export

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 33 · function

```
void Sha256::Export(unsigned char * bytes) const
```

Передаёт управление memcpy с аргументами  bytes, data, Sha256Length . Сам вызов записан как отдельная инструкция.

AST · строки 33–34

```
34 Вызывает memcpy( bytes, data, Sha256Length )
```

<a id="sym-1879299"></a>

## Sha256::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 36 · function

```
int Sha256::Compare(const Sha256 & other) const
```

Возвращает результат memcmp с аргументами  data, other.data, Sha256Length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–37

```
37 Возвращает memcmp( data, other.data, Sha256Length )
```

<a id="sym-1879300"></a>

## Sha256::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 39 · function

```
int Sha256::Compare(unsigned const char * bytes) const
```

Возвращает результат memcmp с аргументами  data, bytes, Sha256Length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–40

```
40 Возвращает memcmp( data, bytes, Sha256Length )
```

<a id="sym-1879301"></a>

## Sha256::FromString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 42 · prototype

```
void Sha256::FromString(const StrPtr * sha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879302"></a>

## Sha256::Fmt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 44 · prototype

```
void Sha256::Fmt(StrBuf & buf) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879303"></a>

## Sha256::IsSet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 46 · prototype

```
int Sha256::IsSet() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879304"></a>

## Sha256Digester::Sha256Digester

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 55 · prototype

```
Sha256Digester::Sha256Digester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879305"></a>

## Sha256Digester::~Sha256Digester

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 56 · prototype

```
Sha256Digester::~Sha256Digester()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879306"></a>

## Sha256Digester::Update

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 57 · prototype

```
void Sha256Digester::Update(const StrPtr & buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879307"></a>

## Sha256Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 58 · prototype

```
void Sha256Digester::Final(StrBuf & output)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879308"></a>

## Sha256Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 59 · prototype

```
void Sha256Digester::Final(unsigned char digest[Sha256Length])
```

Реализация для этой записи пока не установлена.

<a id="sym-1879309"></a>

## Sha256Digester::Final

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/sha256.h, строка 60 · prototype

```
void Sha256Digester::Final(Sha256 & sha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879310"></a>

## Signaler::Signaler

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 40 · prototype

```
Signaler::Signaler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879311"></a>

## Signaler::~Signaler

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 41 · prototype

```
Signaler::~Signaler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879312"></a>

## Signaler::Init

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 42 · prototype

```
void Signaler::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879313"></a>

## Signaler::Block

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 44 · prototype

```
void Signaler::Block()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879314"></a>

## Signaler::Catch

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 45 · prototype

```
void Signaler::Catch()
```

[Одноимённые определения макроса](macros.md#macro-216)

<a id="sym-1879315"></a>

## Signaler::Disable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 46 · prototype

```
void Signaler::Disable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879316"></a>

## Signaler::Enable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 47 · prototype

```
void Signaler::Enable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879317"></a>

## Signaler::GetState

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 48 · prototype

```
bool Signaler::GetState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879318"></a>

## Signaler::IsIntr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 49 · prototype

```
bool Signaler::IsIntr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879319"></a>

## Signaler::OnIntr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 51 · prototype

```
void Signaler::OnIntr(SignalFunc callback,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879320"></a>

## Signaler::DeleteOnIntr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 52 · prototype

```
void Signaler::DeleteOnIntr(void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879321"></a>

## Signaler::Intr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 54 · prototype

```
void Signaler::Intr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879322"></a>

## Signaler::GetMutex

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/signaler.h, строка 72 · prototype

```
std::mutex & Signaler::GetMutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879323"></a>

## Spec::Spec

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 165 · prototype

```
Spec::Spec()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879324"></a>

## Spec::Spec

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 166 · prototype

```
Spec::Spec(const char * encoded,const char * cmt,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879325"></a>

## Spec::~Spec

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 167 · prototype

```
Spec::~Spec()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879326"></a>

## Spec::Format

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 171 · function

```
StrBuf * Spec::Format(SpecData * data)
```

AST · строки 171–172

```
172 Объявляет — StrBuf *s = new StrBuf;
172 Вызывает Format( data, s )
172 Возвращает s
```

<a id="sym-1879327"></a>

## Spec::Format

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 174 · prototype

```
void Spec::Format(SpecData * data,StrBuf * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879328"></a>

## Spec::Format

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 175 · prototype

```
void Spec::Format(SpecData * data,StrDict * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879329"></a>

## Spec::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 177 · prototype

```
void Spec::Parse(const char * buf,SpecData * data,Error * e,int valid)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 182](symbols-1880.md#sym-1879331)

<a id="sym-1879330"></a>

## Spec::Parse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 179 · function

```
void Spec::Parse(const char * buf,SpecData * data,Error * e)
```

Передаёт управление Parse с аргументами  buf, data, e, 1 . Сам вызов записан как отдельная инструкция.

AST · строки 179–180

```
180 Вызывает Parse( buf, data, e, 1 )
```

<a id="sym-1879331"></a>

## Spec::ParseNoValid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 181 · function

```
void Spec::ParseNoValid(const char * buf,SpecData * data,Error * e)
```

Передаёт управление Parse с аргументами  buf, data, e, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 181–182

```
182 Вызывает Parse( buf, data, e, 0 )
```

<a id="sym-1879332"></a>

## Spec::Add

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 186 · prototype

```
SpecElem * Spec::Add(const StrPtr & tag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879333"></a>

## Spec::Add

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 187 · prototype

```
SpecElem * Spec::Add(const SpecElem * se,int atIndex,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879334"></a>

## Spec::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 188 · prototype

```
SpecElem * Spec::Get(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879335"></a>

## Spec::Find

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 189 · prototype

```
SpecElem * Spec::Find(const StrPtr & tag,Error * e=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879336"></a>

## Spec::Find

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 190 · prototype

```
SpecElem * Spec::Find(int code,Error * e=0,const StrPtr * fixedTag=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879337"></a>

## Spec::Count

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 191 · prototype

```
int Spec::Count()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879338"></a>

## Spec::Decode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 193 · prototype

```
void Spec::Decode(StrPtr * encoded,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879339"></a>

## Spec::Encode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 194 · prototype

```
void Spec::Encode(StrBuf * encoded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879340"></a>

## Spec::ExtractFieldMapToDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 195 · prototype

```
void Spec::ExtractFieldMapToDict(StrDict * map,Error * e,int skipAuto=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879341"></a>

## Spec::EncodeFieldMapToString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 196 · prototype

```
void Spec::EncodeFieldMapToString(StrBuf * s,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879342"></a>

## Spec::GetComment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 198 · function

```
const StrPtr * Spec::GetComment()
```

Применяет унарный оператор & к comment и возвращает результат.

AST · строки 198–198

```
198 Возвращает &comment
```

<a id="sym-1879343"></a>

## Spec::SetComment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 199 · function

```
void Spec::SetComment(const StrPtr & c)
```

Выполняет присваивание comment из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 199–199

```
199 Записывает в comment значение c
```

<a id="sym-1879344"></a>

## Spec::Add

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 201 · function

```
SpecElem * Spec::Add(char * t)
```

AST · строки 201–201

```
201 Возвращает Add( StrRef( t ) )
```

<a id="sym-1879345"></a>

## Spec::Dump

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 202 · prototype

```
void Spec::Dump(const char * msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879346"></a>

## SpecElem::IsDate

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 217 · function

```
int SpecElem::IsDate()
```

Результат определяет оператор == для левого операнда type и правого операнда SDT_DATE.

AST · строки 217–217

```
217 Возвращает type == SDT_DATE
```

<a id="sym-1879347"></a>

## SpecElem::IsSelect

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 218 · function

```
int SpecElem::IsSelect()
```

Результат определяет оператор == для левого операнда type и правого операнда SDT_SELECT.

AST · строки 218–218

```
218 Возвращает type == SDT_SELECT
```

<a id="sym-1879348"></a>

## SpecElem::IsText

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 219 · function

```
int SpecElem::IsText()
```

AST · строки 219–220

```
219 Возвращает type == SDT_TEXT || type == SDT_BULK
```

<a id="sym-1879349"></a>

## SpecElem::IsList

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 221 · function

```
int SpecElem::IsList()
```

AST · строки 221–222

```
221 Возвращает type == SDT_WLIST || type == SDT_LLIST
```

<a id="sym-1879350"></a>

## SpecElem::IsWords

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 223 · function

```
int SpecElem::IsWords()
```

AST · строки 223–225

```
223 Возвращает type == SDT_WORD || type == SDT_WLIST || type == SDT_SELECT
```

<a id="sym-1879351"></a>

## SpecElem::IsSingle

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 226 · function

```
int SpecElem::IsSingle()
```

AST · строки 226–229

```
226 Возвращает type == SDT_WORD || type == SDT_SELECT || type == SDT_LINE || type == SDT_DATE
```

<a id="sym-1879352"></a>

## SpecElem::CheckValue

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 231 · prototype

```
int SpecElem::CheckValue(StrBuf & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879353"></a>

## SpecElem::IsRequired

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 235 · function

```
int SpecElem::IsRequired()
```

AST · строки 235–237

```
235 Возвращает opt == SDO_REQUIRED || opt == SDO_KEY || opt == SDO_EMPTY
```

<a id="sym-1879354"></a>

## SpecElem::IsReadOnly

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 239 · function

```
int SpecElem::IsReadOnly()
```

AST · строки 239–241

```
239 Возвращает opt == SDO_ONCE || opt == SDO_ALWAYS || opt == SDO_KEY
```

<a id="sym-1879355"></a>

## SpecElem::NeedsDefault

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 243 · function

```
int SpecElem::NeedsDefault()
```

AST · строки 243–247

```
243 Возвращает opt == SDO_DEFAULT || opt == SDO_ALWAYS || opt == SDO_ONCE || opt == SDO_KEY || opt == SDO_EMPTY
```

<a id="sym-1879356"></a>

## SpecElem::AllowEmpty

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 249 · function

```
int SpecElem::AllowEmpty()
```

Результат определяет оператор == для левого операнда opt и правого операнда SDO_EMPTY.

AST · строки 249–249

```
249 Возвращает opt == SDO_EMPTY
```

<a id="sym-1879357"></a>

## SpecElem::GetPreset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 253 · prototype

```
const StrPtr SpecElem::GetPreset(const char * name=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1880.md#sym-1879358)

<a id="sym-1879358"></a>

## SpecElem::HasPreset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 254 · function

```
int SpecElem::HasPreset()
```

AST · строки 254–254

```
254 Возвращает GetPreset().Length()
```

<a id="sym-1879359"></a>

## SpecElem::SetPresets

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 256 · function

```
void SpecElem::SetPresets(const char * x)
```

Выполняет присваивание presets из x. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–256

```
256 Записывает в presets значение x
```

<a id="sym-1879360"></a>

## SpecElem::GetPresets

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 257 · function

```
StrPtr & SpecElem::GetPresets()
```

Границы Ctags · строки 257–257

```
257 Возвращает presets
```

<a id="sym-1879361"></a>

## SpecElem::HasPresets

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 258 · function

```
int SpecElem::HasPresets()
```

Возвращает результат presets.Length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает presets.Length()
```

<a id="sym-1879362"></a>

## SpecElem::GetFmt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 262 · function

```
SpecFmt SpecElem::GetFmt()
```

AST · строки 262–262

```
262 Возвращает fmt
```

<a id="sym-1879363"></a>

## SpecElem::GetSeq

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 263 · function

```
int SpecElem::GetSeq()
```

AST · строки 263–263

```
263 Возвращает seq
```

<a id="sym-1879364"></a>

## SpecElem::IsOpenable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 267 · function

```
int SpecElem::IsOpenable()
```

Результат определяет оператор != для левого операнда open и правого операнда SDO_NOTOPEN.

AST · строки 267–267

```
267 Возвращает open != SDO_NOTOPEN
```

<a id="sym-1879365"></a>

## SpecElem::IsPropagating

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 268 · function

```
int SpecElem::IsPropagating()
```

Результат определяет оператор == для левого операнда open и правого операнда SDO_PROPAGATE.

AST · строки 268–268

```
268 Возвращает open == SDO_PROPAGATE
```

<a id="sym-1879366"></a>

## SpecElem::FmtOpt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 272 · prototype

```
const char * SpecElem::FmtOpt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879367"></a>

## SpecElem::FmtType

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 273 · prototype

```
const char * SpecElem::FmtType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879368"></a>

## SpecElem::FmtFmt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 274 · prototype

```
const char * SpecElem::FmtFmt()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879369"></a>

## SpecElem::FmtOpen

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 275 · prototype

```
const char * SpecElem::FmtOpen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879370"></a>

## SpecElem::SetSeq

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 276 · function

```
void SpecElem::SetSeq(int s)
```

Выполняет присваивание seq из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–276

```
276 Записывает в seq значение s
```

<a id="sym-1879371"></a>

## SpecElem::SetOpt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 277 · prototype

```
void SpecElem::SetOpt(const char * optName,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879372"></a>

## SpecElem::SetFmt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 278 · prototype

```
void SpecElem::SetFmt(const char * fmtName,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879373"></a>

## SpecElem::SetType

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 279 · prototype

```
void SpecElem::SetType(const char * s,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879374"></a>

## SpecElem::SetOpen

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 280 · prototype

```
void SpecElem::SetOpen(const char * openName,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879375"></a>

## SpecElem::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 282 · prototype

```
int SpecElem::Compare(const SpecElem & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879376"></a>

## SpecElem::Decode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 302 · prototype

```
void SpecElem::Decode(StrRef * s,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879377"></a>

## SpecElem::Encode

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 303 · prototype

```
void SpecElem::Encode(StrBuf * s,int code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879378"></a>

## SpecWords::Split

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 325 · prototype

```
int SpecWords::Split()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879379"></a>

## SpecWords::Join

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 326 · prototype

```
void SpecWords::Join(int wc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879380"></a>

## SpecData::~SpecData

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 333 · function

```
SpecData::~SpecData()
```

AST · строки 333–333

```
333 Пустое тело функции.
```

<a id="sym-1879381"></a>

## SpecData::GetLine

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 343 · prototype

```
StrPtr * SpecData::GetLine(SpecElem * sd,int x,const char ** cmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879382"></a>

## SpecData::SetLine

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 344 · prototype

```
void SpecData::SetLine(SpecElem * sd,int x,const StrPtr * val,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879383"></a>

## SpecData::SetComment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 346 · prototype

```
void SpecData::SetComment(SpecElem * sd,int x,const StrPtr * val,int nl,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879384"></a>

## SpecData::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 355 · prototype

```
int SpecData::Get(SpecElem * sd,int x,const char ** wv,const char ** cmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879385"></a>

## SpecData::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 356 · prototype

```
void SpecData::Set(SpecElem * sd,int x,const char ** wv,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879386"></a>

## SpecData::Comment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 357 · prototype

```
void SpecData::Comment(SpecElem * sd,int x,const char ** wv,int nl,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879387"></a>

## SpecData::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 359 · prototype

```
int SpecData::Get(SpecElem * sd,int x,char ** wv,char ** cmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879388"></a>

## SpecData::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 360 · prototype

```
void SpecData::Set(SpecElem * sd,int x,char ** wv,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879389"></a>

## SpecData::Comment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 361 · prototype

```
void SpecData::Comment(SpecElem * sd,int x,char ** wv,int nl,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879390"></a>

## SpecDataTable::SpecDataTable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 372 · prototype

```
SpecDataTable::SpecDataTable(StrDict * dict=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879391"></a>

## SpecDataTable::~SpecDataTable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 373 · prototype

```
SpecDataTable::~SpecDataTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879392"></a>

## SpecDataTable::GetLine

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 375 · prototype

```
StrPtr * SpecDataTable::GetLine(SpecElem * sd,int x,const char ** cmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879393"></a>

## SpecDataTable::SetLine

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 376 · prototype

```
void SpecDataTable::SetLine(SpecElem * sd,int x,const StrPtr * val,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879394"></a>

## SpecDataTable::SetComment

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 378 · prototype

```
void SpecDataTable::SetComment(SpecElem * sd,int x,const StrPtr * val,int nl,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879395"></a>

## SpecDataTable::Dict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/spec.h, строка 381 · function

```
StrDict * SpecDataTable::Dict()
```

AST · строки 381–381

```
381 Возвращает table
```

<a id="sym-1879396"></a>

## flock

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 249 · prototype

```
int flock(int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879397"></a>

## getcwd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 276 · prototype

```
char * getcwd(char * buf,size_t size)
```

[Одноимённые определения макроса](macros.md#macro-2293)

<a id="sym-1879398"></a>

## gethostname

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 302 · prototype

```
int gethostname(char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879399"></a>

## gethostname

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 307 · prototype

```
int __stdcall gethostname(char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879400"></a>

## mmap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 439 · prototype

```
caddr_t mmap(const caddr_t,size_t,int,int,int,off_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879401"></a>

## munmap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 440 · prototype

```
int munmap(const caddr_t,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879402"></a>

## pclose

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 457 · prototype

```
int pclose(FILE *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879403"></a>

## popen

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 458 · prototype

```
FILE * popen(const char *,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879404"></a>

## socketpair

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 501 · prototype

```
int socketpair(int,int,int,int *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879405"></a>

## memccpy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 637 · prototype

```
void * memccpy(void *,const void *,int,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879406"></a>

## bcopy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 646 · prototype

```
void bcopy(const void * src,void * dst,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879407"></a>

## closelog

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 647 · prototype

```
int closelog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879408"></a>

## fsync

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 648 · prototype

```
int fsync(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879409"></a>

## ftruncate

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 649 · prototype

```
int ftruncate(int fd,off_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879410"></a>

## gethostname

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 650 · prototype

```
int gethostname(char * name,int namelen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879411"></a>

## getrusage

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 651 · prototype

```
int getrusage(int who,struct rusage * rusage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879412"></a>

## gettimeofday

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 652 · prototype

```
int gettimeofday(struct timeval * tp,struct timezone * tzp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879413"></a>

## lstat

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 653 · prototype

```
int lstat(const char * path,struct stat * sb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879414"></a>

## munmap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 654 · prototype

```
int munmap(void * addr,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879415"></a>

## openlog

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 655 · prototype

```
int openlog(const char * ident,int logopt,int facility)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879416"></a>

## readlink

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 656 · prototype

```
int readlink(const char * path,char * buf,int bufsiz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879417"></a>

## sbrk

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 657 · prototype

```
caddr_t sbrk(int inc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879418"></a>

## socketpair

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 658 · prototype

```
int socketpair(int d,int type,int protocol,int * sv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879419"></a>

## symlink

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 659 · prototype

```
int symlink(const char * name1,const char * name2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879420"></a>

## syslog

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 660 · prototype

```
int syslog(int priority,const char * message...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879421"></a>

## tolower

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 661 · prototype

```
int tolower(int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879422"></a>

## toupper

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 662 · prototype

```
int toupper(int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879423"></a>

## truncate

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/stdhdrs.h, строка 663 · prototype

```
int truncate(const char * path,off_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879424"></a>

## StrArray::StrArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 24 · prototype

```
StrArray::StrArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879425"></a>

## StrArray::~StrArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 25 · prototype

```
StrArray::~StrArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879426"></a>

## StrArray::Put

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 27 · prototype

```
StrBuf * StrArray::Put()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879427"></a>

## StrArray::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 28 · prototype

```
const StrBuf * StrArray::Get(int i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879428"></a>

## StrArray::Edit

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 29 · prototype

```
StrBuf * StrArray::Edit(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879429"></a>

## StrArray::Count

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 30 · prototype

```
int StrArray::Count() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879430"></a>

## StrArray::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 31 · prototype

```
void StrArray::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879431"></a>

## StrArray::Sort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 32 · prototype

```
void StrArray::Sort(int caseFolding)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879432"></a>

## StrArray::Remove

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 33 · prototype

```
void StrArray::Remove(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879433"></a>

## StrArray::Search

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 34 · prototype

```
int StrArray::Search(const StrBuf * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879434"></a>

## StrArray::Find

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 35 · prototype

```
const StrBuf * StrArray::Find(const StrBuf * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879435"></a>

## StrArray::Copy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 36 · prototype

```
void StrArray::Copy(const StrArray * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879436"></a>

## StrPtrArray::StrPtrArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 46 · prototype

```
StrPtrArray::StrPtrArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879437"></a>

## StrPtrArray::~StrPtrArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 47 · prototype

```
StrPtrArray::~StrPtrArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879438"></a>

## StrPtrArray::Put

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 49 · prototype

```
void StrPtrArray::Put(const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879439"></a>

## StrPtrArray::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 50 · function

```
const StrPtr * StrPtrArray::Get(int i) const
```

AST · строки 50–50

```
50 Возвращает &tabVal[i]
```

<a id="sym-1879440"></a>

## StrPtrArray::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 51 · function

```
void StrPtrArray::Clear()
```

Выполняет присваивание tabLength из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в tabLength значение 0
```

<a id="sym-1879441"></a>

## StrPtrArray::Count

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 52 · function

```
int StrPtrArray::Count() const
```

AST · строки 52–52

```
52 Возвращает tabLength
```

<a id="sym-1879442"></a>

## StrPtrArray::Table

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strarray.h, строка 53 · function

```
StrPtr * StrPtrArray::Table() const
```

AST · строки 53–53

```
53 Возвращает tabVal
```

<a id="sym-1879443"></a>

## StrPtr::Text

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 106 · function

```
char * StrPtr::Text() const
```

AST · строки 106–107

```
107 Возвращает buffer
```

<a id="sym-1879444"></a>

## StrPtr::Value

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 109 · function

```
char * StrPtr::Value() const
```

AST · строки 109–110

```
110 Возвращает buffer
```

<a id="sym-1879445"></a>

## StrPtr::UText

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 112 · function

```
unsigned char * StrPtr::UText() const
```

AST · строки 112–113

```
113 Возвращает (unsigned char *)Text()
```

<a id="sym-1879446"></a>

## StrPtr::Length

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 115 · function

```
p4size_t StrPtr::Length() const
```

AST · строки 115–116

```
116 Возвращает length
```

<a id="sym-1879447"></a>

## StrPtr::End

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 118 · function

```
char * StrPtr::End() const
```

AST · строки 118–119

```
119 Возвращает Text() + length
```

<a id="sym-1879448"></a>

## StrPtr::UEnd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 121 · function

```
unsigned char * StrPtr::UEnd() const
```

AST · строки 121–122

```
122 Возвращает UText() + length
```

<a id="sym-1879449"></a>

## StrPtr::Atoi

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 124 · function

```
int StrPtr::Atoi() const
```

Возвращает результат Atoi с аргументами  buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–125

```
125 Возвращает Atoi( buffer )
```

<a id="sym-1879450"></a>

## StrPtr::IsNumeric

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 127 · prototype

```
bool StrPtr::IsNumeric() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879451"></a>

## StrPtr::StartsWith

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 129 · prototype

```
int StrPtr::StartsWith(const char * s,int l) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879452"></a>

## StrPtr::EndsWith

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 131 · prototype

```
int StrPtr::EndsWith(const char * s,int l) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879453"></a>

## StrPtr::Atoi64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 133 · function

```
P4INT64 StrPtr::Atoi64() const
```

Возвращает результат Atoi64 с аргументами  buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–134

```
134 Возвращает Atoi64( buffer )
```

<a id="sym-1879454"></a>

## StrPtr::Atoi64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 136 · prototype

```
bool StrPtr::Atoi64(const char * p,P4INT64 * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879455"></a>

## StrPtr::Atoi64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 138 · function

```
bool StrPtr::Atoi64(P4INT64 * result) const
```

Возвращает результат Atoi64 с аргументами  buffer, result . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–139

```
139 Возвращает Atoi64( buffer, result )
```

<a id="sym-1879456"></a>

## StrPtr::SetLength

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 141 · function

```
void StrPtr::SetLength()
```

AST · строки 141–142

```
142 Записывает в length значение (p4size_t)strlen( buffer )
```

<a id="sym-1879457"></a>

## StrPtr::SetLength

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 144 · function

```
void StrPtr::SetLength(p4size_t len)
```

Выполняет присваивание length из len. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–145

```
145 Записывает в length значение len
```

<a id="sym-1879458"></a>

## StrPtr::SetEnd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 147 · function

```
void StrPtr::SetEnd(char * p)
```

AST · строки 147–148

```
148 Записывает в length значение (p4size_t)(p - buffer)
```

<a id="sym-1879459"></a>

## StrPtr::operator []

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 150 · function

```
char StrPtr::operator [](p4size_t x) const
```

Возвращает результат индексирования buffer значением x. Проверка допустимости индекса внутри оператора [] зависит от типа buffer.

AST · строки 150–151

```
151 Возвращает buffer[x]
```

<a id="sym-1879460"></a>

## StrPtr::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 155 · function

```
int StrPtr::Compare(const StrPtr & s) const
```

Возвращает результат SCompare с аргументами  s . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–156

```
156 Возвращает SCompare( s )
```

<a id="sym-1879461"></a>

## StrPtr::CCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 160 · function

```
int StrPtr::CCompare(const StrPtr & s) const
```

Возвращает результат CCompare с аргументами  buffer, s.buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–161

```
161 Возвращает CCompare( buffer, s.buffer )
```

<a id="sym-1879462"></a>

## StrPtr::SCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 163 · function

```
int StrPtr::SCompare(const StrPtr & s) const
```

Возвращает результат SCompare с аргументами  buffer, s.buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–164

```
164 Возвращает SCompare( buffer, s.buffer )
```

<a id="sym-1879463"></a>

## StrPtr::NCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 166 · function

```
int StrPtr::NCompare(const StrPtr & s) const
```

Возвращает результат NCompare с аргументами  buffer, s.buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–167

```
167 Возвращает NCompare( buffer, s.buffer )
```

<a id="sym-1879464"></a>

## StrPtr::CCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 169 · prototype

```
int StrPtr::CCompare(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879465"></a>

## StrPtr::SCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 170 · prototype

```
int StrPtr::SCompare(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 156](symbols-1880.md#sym-1879460)

<a id="sym-1879466"></a>

## StrPtr::NCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 171 · prototype

```
int StrPtr::NCompare(const char * a,const char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879467"></a>

## StrPtr::SCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 173 · function

```
int StrPtr::SCompare(unsigned char a,unsigned char b)
```

AST · строки 173–176

```
175 Возвращает a==b ? 0 : SCompareF( a, b )
```

<a id="sym-1879468"></a>

## StrPtr::SEqual

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 178 · function

```
int StrPtr::SEqual(unsigned char a,unsigned char b)
```

AST · строки 178–186

```
180 Выбор ветви — switch( a^b )
182   Ветка default
182     Возвращает 0
183   Ветка 0
183     Возвращает 1
184   Ветка 'A'^'a'
184     Возвращает SEqualF( a, b )
```

<a id="sym-1879469"></a>

## StrPtr::SCompareN

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 188 · prototype

```
int StrPtr::SCompareN(const StrPtr & s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879470"></a>

## StrPtr::XCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 190 · function

```
int StrPtr::XCompare(const StrPtr & s) const
```

Возвращает результат strcmp с аргументами  buffer, s.buffer . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–191

```
191 Возвращает strcmp( buffer, s.buffer )
```

<a id="sym-1879471"></a>

## StrPtr::XCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 193 · function

```
int StrPtr::XCompare(const char * a,const char * b)
```

Возвращает результат strcmp с аргументами  a, b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–194

```
194 Возвращает strcmp( a, b )
```

<a id="sym-1879472"></a>

## StrPtr::XCompareN

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 196 · function

```
int StrPtr::XCompareN(const StrPtr & s) const
```

Возвращает результат strncmp с аргументами  buffer, s.buffer, length . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–197

```
197 Возвращает strncmp( buffer, s.buffer, length )
```

<a id="sym-1879473"></a>

## StrPtr::Contains

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 201 · function

```
const char * StrPtr::Contains(const StrPtr & s) const
```

AST · строки 201–202

```
202 Возвращает strstr( Text(), s.Text() )
```

<a id="sym-1879474"></a>

## StrPtr::operator ==

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 204 · function

```
bool StrPtr::operator ==(const char * buf) const
```

AST · строки 204–205

```
205 Возвращает strcmp( buffer, buf ) == 0
```

<a id="sym-1879475"></a>

## StrPtr::operator !=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 207 · function

```
bool StrPtr::operator !=(const char * buf) const
```

AST · строки 207–208

```
208 Возвращает strcmp( buffer, buf ) != 0
```

<a id="sym-1879476"></a>

## StrPtr::operator <

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 210 · function

```
bool StrPtr::operator <(const char * buf) const
```

AST · строки 210–211

```
211 Возвращает strcmp( buffer, buf ) < 0
```

<a id="sym-1879477"></a>

## StrPtr::operator <=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 213 · function

```
bool StrPtr::operator <=(const char * buf) const
```

AST · строки 213–214

```
214 Возвращает strcmp( buffer, buf ) <= 0
```

<a id="sym-1879478"></a>

## StrPtr::operator >

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 216 · function

```
bool StrPtr::operator >(const char * buf) const
```

AST · строки 216–217

```
217 Возвращает strcmp( buffer, buf ) > 0
```

<a id="sym-1879479"></a>

## StrPtr::operator >=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 219 · function

```
bool StrPtr::operator >=(const char * buf) const
```

AST · строки 219–220

```
220 Возвращает strcmp( buffer, buf ) >= 0
```

<a id="sym-1879480"></a>

## StrPtr::operator ==

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 222 · function

```
bool StrPtr::operator ==(const StrPtr & s) const
```

AST · строки 222–223

```
223 Возвращает strcmp( buffer, s.buffer ) == 0
```

<a id="sym-1879481"></a>

## StrPtr::operator !=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 225 · function

```
bool StrPtr::operator !=(const StrPtr & s) const
```

AST · строки 225–226

```
226 Возвращает strcmp( buffer, s.buffer ) != 0
```

<a id="sym-1879482"></a>

## StrPtr::operator <

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 228 · function

```
bool StrPtr::operator <(const StrPtr & s) const
```

AST · строки 228–229

```
229 Возвращает strcmp( buffer, s.buffer ) < 0
```

<a id="sym-1879483"></a>

## StrPtr::operator <=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 231 · function

```
bool StrPtr::operator <=(const StrPtr & s) const
```

AST · строки 231–232

```
232 Возвращает strcmp( buffer, s.buffer ) <= 0
```

<a id="sym-1879484"></a>

## StrPtr::operator >

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 234 · function

```
bool StrPtr::operator >(const StrPtr & s) const
```

AST · строки 234–235

```
235 Возвращает strcmp( buffer, s.buffer ) > 0
```

<a id="sym-1879485"></a>

## StrPtr::operator >=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 237 · function

```
bool StrPtr::operator >=(const StrPtr & s) const
```

AST · строки 237–238

```
238 Возвращает strcmp( buffer, s.buffer ) >= 0
```

<a id="sym-1879486"></a>

## StrPtr::StrCpy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 243 · function

```
void StrPtr::StrCpy(char * b) const
```

Передаёт управление memcpy с аргументами  b, buffer, length + 1 . Сам вызов записан как отдельная инструкция.

AST · строки 243–244

```
244 Вызывает memcpy( b, buffer, length + 1 )
```

<a id="sym-1879487"></a>

## StrPtr::StrCat

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 246 · function

```
void StrPtr::StrCat(char * b) const
```

AST · строки 246–247

```
247 Вызывает memcpy( b + strlen( b ), buffer, length + 1 )
```

<a id="sym-1879488"></a>

## StrPtr::CheckSame

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 251 · function

```
bool StrPtr::CheckSame(const StrPtr * a) const
```

AST · строки 251–252

```
252 Возвращает Text() == a->Text() && Length() == a->Length()
```

<a id="sym-1879489"></a>

## StrPtr::CheckOverlap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 253 · function

```
bool StrPtr::CheckOverlap(const StrPtr * a) const
```

AST · строки 253–254

```
254 Возвращает End() > a->Text() && a->End() > Text()
```

<a id="sym-1879490"></a>

## StrPtr::Atoi

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 258 · function

```
int StrPtr::Atoi(const char * b)
```

Возвращает результат atoi с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает atoi( b )
```

<a id="sym-1879491"></a>

## StrPtr::Itoa

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 259 · function

```
char * StrPtr::Itoa(int v,char * e)
```

Возвращает результат Itoa64 с аргументами  v, e . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–259

```
259 Возвращает Itoa64( v, e )
```

<a id="sym-1879492"></a>

## StrPtr::Atoi64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 261 · prototype

```
P4INT64 StrPtr::Atoi64(const char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879493"></a>

## StrPtr::Itoa64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 262 · prototype

```
char * StrPtr::Itoa64(P4INT64 v,char * endbuf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 259](symbols-1880.md#sym-1879491)

<a id="sym-1879494"></a>

## StrPtr::Itox

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 263 · prototype

```
char * StrPtr::Itox(unsigned int v,char * endbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879495"></a>

## StrPtr::CaseFolding

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 276 · function

```
bool StrPtr::CaseFolding()
```

Результат определяет оператор != для левого операнда caseUse и правого операнда ST_UNIX.

AST · строки 276–277

```
277 Возвращает caseUse != ST_UNIX
```

<a id="sym-1879496"></a>

## StrPtr::CaseIgnored

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 279 · function

```
bool StrPtr::CaseIgnored()
```

Результат определяет оператор == для левого операнда caseUse и правого операнда ST_WINDOWS.

AST · строки 279–280

```
280 Возвращает caseUse == ST_WINDOWS
```

<a id="sym-1879497"></a>

## StrPtr::CaseHybrid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 282 · function

```
bool StrPtr::CaseHybrid()
```

Результат определяет оператор == для левого операнда caseUse и правого операнда ST_HYBRID.

AST · строки 282–283

```
283 Возвращает caseUse == ST_HYBRID
```

<a id="sym-1879498"></a>

## StrPtr::SetCaseFolding

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 285 · function

```
void StrPtr::SetCaseFolding(int c)
```

AST · строки 285–286

```
286 Записывает в caseUse значение (CaseUse)c
286 Записывает в foldingSet значение true
```

<a id="sym-1879499"></a>

## StrPtr::CaseFoldingAlreadySet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 288 · function

```
bool StrPtr::CaseFoldingAlreadySet()
```

AST · строки 288–289

```
289 Возвращает foldingSet
```

<a id="sym-1879500"></a>

## StrPtr::CaseUsage

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 293 · function

```
CaseUse StrPtr::CaseUsage()
```

AST · строки 293–293

```
293 Возвращает caseUse
```

<a id="sym-1879501"></a>

## StrPtr::SEqualF

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 300 · prototype

```
int StrPtr::SEqualF(unsigned char a,unsigned char b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 184](symbols-1880.md#sym-1879468)

<a id="sym-1879502"></a>

## StrPtr::SCompareF

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 301 · prototype

```
int StrPtr::SCompareF(unsigned char a,unsigned char b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879503"></a>

## StrPtr::NCompareLeft

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 303 · prototype

```
int StrPtr::NCompareLeft(const unsigned char * a,const unsigned char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879504"></a>

## StrPtr::NCompareRight

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 305 · prototype

```
int StrPtr::NCompareRight(const unsigned char * a,const unsigned char * b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879505"></a>

## StrRef::StrRef

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 313 · function

```
StrRef::StrRef()
```

AST · строки 313–313

```
313 Пустое тело функции.
```

<a id="sym-1879506"></a>

## StrRef::StrRef

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 315 · function

```
StrRef::StrRef(const StrRef & s)
```

Передаёт управление Set с аргументами  &s . Сам вызов записан как отдельная инструкция.

AST · строки 315–316

```
316 Вызывает Set( &s )
```

<a id="sym-1879507"></a>

## StrRef::StrRef

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 318 · function

```
StrRef::StrRef(const StrPtr & s)
```

Передаёт управление Set с аргументами  &s . Сам вызов записан как отдельная инструкция.

AST · строки 318–319

```
319 Вызывает Set( &s )
```

<a id="sym-1879508"></a>

## StrRef::StrRef

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 321 · function

```
StrRef::StrRef(const char * buf)
```

AST · строки 321–322

```
322 Вызывает Set( (char *)buf )
```

<a id="sym-1879509"></a>

## StrRef::StrRef

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 324 · function

```
StrRef::StrRef(const char * buf,p4size_t len)
```

AST · строки 324–325

```
325 Вызывает Set( (char *)buf, len )
```

<a id="sym-1879510"></a>

## StrRef::Null

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 327 · function

```
const StrPtr & StrRef::Null()
```

Возвращаемое значение этой реализации — null.

Границы Ctags · строки 327–328

```
328 Возвращает null
```

<a id="sym-1879511"></a>

## StrRef::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 330 · function

```
const StrRef & StrRef::operator =(const StrRef & s)
```

Границы Ctags · строки 330–331

```
331 Вызывает Set( &s )
331 Возвращает *this
```

<a id="sym-1879512"></a>

## StrRef::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 333 · function

```
const StrRef & StrRef::operator =(const StrPtr & s)
```

Границы Ctags · строки 333–334

```
334 Вызывает Set( &s )
334 Возвращает *this
```

<a id="sym-1879513"></a>

## StrRef::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 336 · function

```
const StrRef & StrRef::operator =(const char * buf)
```

Границы Ctags · строки 336–337

```
337 Вызывает Set( (char *)buf )
337 Возвращает *this
```

<a id="sym-1879514"></a>

## StrRef::operator +=

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 339 · function

```
void StrRef::operator +=(int l)
```

AST · строки 339–340

```
340 Обновляет buffer операцией += с l
340 Обновляет length операцией -= с l
```

<a id="sym-1879515"></a>

## StrRef::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 342 · function

```
void StrRef::Set(char * buf)
```

AST · строки 342–343

```
343 Вызывает Set( buf, (p4size_t)strlen( buf ) )
```

<a id="sym-1879516"></a>

## StrRef::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 345 · function

```
void StrRef::Set(char * buf,p4size_t len)
```

AST · строки 345–346

```
346 Записывает в buffer значение buf
346 Записывает в length значение len
```

<a id="sym-1879517"></a>

## StrRef::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 348 · function

```
void StrRef::Set(const StrPtr * s)
```

Передаёт управление Set с аргументами  s->buffer, s->length . Сам вызов записан как отдельная инструкция.

AST · строки 348–349

```
349 Вызывает Set( s->buffer, s->length )
```

<a id="sym-1879518"></a>

## StrRef::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 351 · function

```
void StrRef::Set(const StrPtr & s)
```

Передаёт управление Set с аргументами  s.buffer, s.length . Сам вызов записан как отдельная инструкция.

AST · строки 351–352

```
352 Вызывает Set( s.buffer, s.length )
```

<a id="sym-1879519"></a>

## StrBuf::StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 362 · function

```
StrBuf::StrBuf()
```

Передаёт управление StringInit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 362–363

```
363 Вызывает StringInit()
```

<a id="sym-1879520"></a>

## StrBuf::StringInit

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 365 · function

```
void StrBuf::StringInit()
```

AST · строки 365–366

```
366 Записывает в length значение size = 0
366 Записывает в buffer значение nullStrBuf
```

<a id="sym-1879521"></a>

## StrBuf::~StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 368 · function

```
StrBuf::~StrBuf()
```

AST · строки 368–369

```
369 Если ( buffer != nullStrBuf )
369   Операция — delete []buffer
```

<a id="sym-1879522"></a>

## StrBuf::StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 373 · function

```
StrBuf::StrBuf(const StrBuf & s)
```

AST · строки 373–374

```
374 Вызывает StringInit()
374 Вызывает Set( &s )
```

<a id="sym-1879523"></a>

## StrBuf::StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 376 · function

```
StrBuf::StrBuf(const StrRef & s)
```

AST · строки 376–377

```
377 Вызывает StringInit()
377 Вызывает Set( &s )
```

<a id="sym-1879524"></a>

## StrBuf::StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 379 · function

```
StrBuf::StrBuf(const StrPtr & s)
```

AST · строки 379–380

```
380 Вызывает StringInit()
380 Вызывает Set( &s )
```

<a id="sym-1879525"></a>

## StrBuf::StrBuf

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 382 · function

```
StrBuf::StrBuf(const char * buf)
```

AST · строки 382–383

```
383 Вызывает StringInit()
383 Вызывает Set( buf )
```

<a id="sym-1879526"></a>

## StrBuf::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 385 · function

```
const StrBuf & StrBuf::operator =(const StrBuf & s)
```

Границы Ctags · строки 385–386

```
386 Вызывает Set( &s )
386 Возвращает *this
```

<a id="sym-1879527"></a>

## StrBuf::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 388 · function

```
const StrBuf & StrBuf::operator =(const StrRef & s)
```

Границы Ctags · строки 388–389

```
389 Вызывает Set( &s )
389 Возвращает *this
```

<a id="sym-1879528"></a>

## StrBuf::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 391 · function

```
const StrBuf & StrBuf::operator =(const StrPtr & s)
```

Границы Ctags · строки 391–392

```
392 Вызывает Set( &s )
392 Возвращает *this
```

<a id="sym-1879529"></a>

## StrBuf::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 394 · function

```
const StrBuf & StrBuf::operator =(const char * buf)
```

Границы Ctags · строки 394–395

```
395 Если ( (const char*)this != buf )
395   Вызывает Set( buf )
395 Возвращает *this
```

<a id="sym-1879530"></a>

## StrBuf::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 399 · function

```
void StrBuf::Clear(void)
```

Выполняет присваивание length из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 399–400

```
400 Записывает в length значение 0
```

<a id="sym-1879531"></a>

## StrBuf::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 402 · function

```
void StrBuf::Reset(void)
```

AST · строки 402–411

```
404 Если ( buffer != nullStrBuf )
406   Операция — delete []buffer
408   Записывает в length значение size = 0
409   Записывает в buffer значение nullStrBuf
```

<a id="sym-1879532"></a>

## StrBuf::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 413 · function

```
void StrBuf::Reset(const char * buf)
```

AST · строки 413–414

```
414 Вызывает Reset()
414 Вызывает UAppend( buf )
```

<a id="sym-1879533"></a>

## StrBuf::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 416 · function

```
void StrBuf::Reset(const StrPtr * s)
```

AST · строки 416–417

```
417 Вызывает Reset()
417 Вызывает UAppend( s )
```

<a id="sym-1879534"></a>

## StrBuf::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 419 · function

```
void StrBuf::Reset(const StrPtr & s)
```

AST · строки 419–420

```
420 Вызывает Reset()
420 Вызывает UAppend( &s )
```

<a id="sym-1879535"></a>

## StrBuf::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 422 · function

```
void StrBuf::Set(const char * buf)
```

AST · строки 422–423

```
423 Если ( buf == Text() )
423   Вызывает SetLength()
423 Иначе
423   Вызывает Clear()
423   Вызывает Append( buf )
```

<a id="sym-1879536"></a>

## StrBuf::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 425 · function

```
void StrBuf::Set(const StrPtr * s)
```

AST · строки 425–426

```
426 Если ( s->Text() != Text() )
426   Вызывает Clear()
426   Вызывает UAppend( s )
```

<a id="sym-1879537"></a>

## StrBuf::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 428 · function

```
void StrBuf::Set(const StrPtr & s)
```

AST · строки 428–429

```
429 Если ( s.Text() != Text() )
429   Вызывает Clear()
429   Вызывает UAppend( &s )
```

<a id="sym-1879538"></a>

## StrBuf::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 431 · function

```
void StrBuf::Set(const char * buf,p4size_t len)
```

AST · строки 431–432

```
432 Если ( buf == Text() )
432   Вызывает SetLength( len )
432 Иначе
432   Вызывает Clear()
432   Вызывает Append( buf, len )
```

<a id="sym-1879539"></a>

## StrBuf::Extend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 434 · function

```
void StrBuf::Extend(const char * buf,p4size_t len)
```

AST · строки 434–435

```
435 Вызывает memcpy( Alloc( len ), buf, len )
```

<a id="sym-1879540"></a>

## StrBuf::Extend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 437 · function

```
void StrBuf::Extend(char c)
```

AST · строки 437–438

```
438 Записывает в *Alloc(1) значение c
```

<a id="sym-1879541"></a>

## StrBuf::Terminate

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 440 · function

```
void StrBuf::Terminate()
```

AST · строки 440–441

```
441 Вызывает Extend(0)
441 Операция — --length
```

<a id="sym-1879542"></a>

## StrBuf::TruncateBlanks

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 443 · prototype

```
void StrBuf::TruncateBlanks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879543"></a>

## StrBuf::TrimBlanks

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 444 · prototype

```
void StrBuf::TrimBlanks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879544"></a>

## StrBuf::Append

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 446 · prototype

```
void StrBuf::Append(const char * buf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 423](symbols-1880.md#sym-1879535) · [строка 432](symbols-1880.md#sym-1879538) · [строка 514](symbols-1880.md#sym-1879565) · [строка 517](symbols-1880.md#sym-1879566)

<a id="sym-1879545"></a>

## StrBuf::Append

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 448 · prototype

```
void StrBuf::Append(const StrPtr * s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 423](symbols-1880.md#sym-1879535) · [строка 432](symbols-1880.md#sym-1879538) · [строка 514](symbols-1880.md#sym-1879565) · [строка 517](symbols-1880.md#sym-1879566)

<a id="sym-1879546"></a>

## StrBuf::Append

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 450 · prototype

```
void StrBuf::Append(const char * buf,p4size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 423](symbols-1880.md#sym-1879535) · [строка 432](symbols-1880.md#sym-1879538) · [строка 514](symbols-1880.md#sym-1879565) · [строка 517](symbols-1880.md#sym-1879566)

<a id="sym-1879547"></a>

## StrBuf::UAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 452 · prototype

```
void StrBuf::UAppend(const char * buf)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 414](symbols-1880.md#sym-1879532) · [строка 417](symbols-1880.md#sym-1879533) · [строка 420](symbols-1880.md#sym-1879534) · [строка 426](symbols-1880.md#sym-1879536)

<a id="sym-1879548"></a>

## StrBuf::UAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 454 · prototype

```
void StrBuf::UAppend(const StrPtr * s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 414](symbols-1880.md#sym-1879532) · [строка 417](symbols-1880.md#sym-1879533) · [строка 420](symbols-1880.md#sym-1879534) · [строка 426](symbols-1880.md#sym-1879536)

<a id="sym-1879549"></a>

## StrBuf::UAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 456 · prototype

```
void StrBuf::UAppend(const char * buf,p4size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 414](symbols-1880.md#sym-1879532) · [строка 417](symbols-1880.md#sym-1879533) · [строка 420](symbols-1880.md#sym-1879534) · [строка 426](symbols-1880.md#sym-1879536)

<a id="sym-1879550"></a>

## StrBuf::BlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 459 · prototype

```
void StrBuf::BlockAppend(const char * buf)
```

Комментарий исходника

```
large-block append
```

<a id="sym-1879551"></a>

## StrBuf::BlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 461 · prototype

```
void StrBuf::BlockAppend(const StrPtr * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879552"></a>

## StrBuf::BlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 463 · prototype

```
void StrBuf::BlockAppend(const char * buf,p4size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879553"></a>

## StrBuf::UBlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 465 · prototype

```
void StrBuf::UBlockAppend(const char * buf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879554"></a>

## StrBuf::UBlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 467 · prototype

```
void StrBuf::UBlockAppend(const StrPtr * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879555"></a>

## StrBuf::UBlockAppend

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 469 · prototype

```
void StrBuf::UBlockAppend(const char * buf,p4size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879556"></a>

## StrBuf::Alloc

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 471 · function

```
char * StrBuf::Alloc(p4size_t len)
```

AST · строки 471–479

```
473 Объявляет — p4size_t oldlen = length;
475 Если ( ( length += len ) > size )
476   Вызывает Grow( oldlen )
478 Возвращает buffer + oldlen
```

<a id="sym-1879557"></a>

## StrBuf::BlockAlloc

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 482 · function

```
char * StrBuf::BlockAlloc(p4size_t len)
```

AST · строки 482–490

```
484 Объявляет — p4size_t oldlen = length;
486 Если ( ( length += len ) > size )
487   Вызывает Reserve( oldlen )
489 Возвращает buffer + oldlen
```

<a id="sym-1879558"></a>

## StrBuf::Fill

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 492 · prototype

```
void StrBuf::Fill(const char * buf,p4size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879559"></a>

## StrBuf::Fill

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 494 · function

```
void StrBuf::Fill(const char * buf)
```

AST · строки 494–497

```
496 Вызывает Fill( buf, Length() )
```

<a id="sym-1879560"></a>

## StrBuf::BufSize

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 499 · function

```
p4size_t StrBuf::BufSize() const
```

AST · строки 499–500

```
500 Возвращает size
```

<a id="sym-1879561"></a>

## StrBuf::Compress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 504 · prototype

```
void StrBuf::Compress(StrPtr * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879562"></a>

## StrBuf::UnCompress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 505 · prototype

```
void StrBuf::UnCompress(StrPtr * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879563"></a>

## StrBuf::EncodeTail

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 508 · prototype

```
int StrBuf::EncodeTail(StrPtr & s,const char * replaceBytes)
```

Комментарий исходника

```
trailing-string compression
```

<a id="sym-1879564"></a>

## StrBuf::DecodeTail

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 509 · prototype

```
int StrBuf::DecodeTail(StrPtr & s,const char * replaceBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879565"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 513 · function

```
StrBuf & StrBuf::operator <<(const char * s)
```

Границы Ctags · строки 513–514

```
514 Вызывает Append( s )
514 Возвращает *this
```

<a id="sym-1879566"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 516 · function

```
StrBuf & StrBuf::operator <<(const StrPtr * s)
```

Границы Ctags · строки 516–517

```
517 Вызывает Append( s )
517 Возвращает *this
```

<a id="sym-1879567"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 519 · function

```
StrBuf & StrBuf::operator <<(const StrPtr & s)
```

Границы Ctags · строки 519–520

```
520 Вызывает Append( &s )
520 Возвращает *this
```

<a id="sym-1879568"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 522 · function

```
StrBuf & StrBuf::operator <<(const StrNum & s)
```

Границы Ctags · строки 522–523

```
523 Вызывает UAppend( (const StrPtr *)&s )
523 Возвращает *this
```

<a id="sym-1879569"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 525 · prototype

```
StrBuf & StrBuf::operator <<(int v)
```

[Разбор связанной реализации](symbols-1880.md#sym-1879589)

<a id="sym-1879570"></a>

## StrBuf::Grow

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 530 · prototype

```
void StrBuf::Grow(p4size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 476](symbols-1880.md#sym-1879556)

<a id="sym-1879571"></a>

## StrBuf::Reserve

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 533 · prototype

```
void StrBuf::Reserve(p4size_t oldlen)
```

Комментарий исходника

```
reserve a large block of memory (>= 128 KB); don't over-allocate
```

<a id="sym-1879572"></a>

## StrFixed::StrFixed

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 545 · function

```
StrFixed::StrFixed(p4size_t l)
```

AST · строки 545–546

```
546 Записывает в this->length значение l
546 Записывает в this->buffer значение new char[ l ]
```

<a id="sym-1879573"></a>

## StrFixed::~StrFixed

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 548 · function

```
StrFixed::~StrFixed()
```

AST · строки 548–549

```
549 Операция — delete []buffer
```

<a id="sym-1879574"></a>

## StrFixed::SetBufferSize

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 551 · prototype

```
void StrFixed::SetBufferSize(p4size_t l)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879575"></a>

## StrNum::StrNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 558 · function

```
StrNum::StrNum()
```

AST · строки 558–558

```
558 Пустое тело функции.
```

<a id="sym-1879576"></a>

## StrNum::StrNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 560 · function

```
StrNum::StrNum(int v)
```

Передаёт управление Set с аргументами  v . Сам вызов записан как отдельная инструкция.

AST · строки 560–561

```
561 Вызывает Set( v )
```

<a id="sym-1879577"></a>

## StrNum::StrNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 563 · function

```
StrNum::StrNum(int ok,int v)
```

AST · строки 563–564

```
564 Если ( ok )
564   Вызывает Set( v )
564 Иначе
564   Операция — buffer = buf, length = 0
```

<a id="sym-1879578"></a>

## StrNum::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 566 · function

```
void StrNum::Set(int v)
```

AST · строки 566–570

```
568 Записывает в buffer значение Itoa( v, buf + sizeof( buf ) )
569 Записывает в length значение (p4size_t)(buf + sizeof( buf ) - buffer - 1)
```

<a id="sym-1879579"></a>

## StrNum::SetHex

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 572 · function

```
void StrNum::SetHex(int v)
```

AST · строки 572–576

```
574 Записывает в buffer значение Itox( v, buf + sizeof( buf ) )
575 Записывает в length значение (p4size_t)(buf + sizeof( buf ) - buffer - 1)
```

<a id="sym-1879580"></a>

## StrNum::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 578 · function

```
void StrNum::Set(int v,int digits)
```

AST · строки 578–584

```
580 Вызывает Set( v )
582 Цикл с условием — while( (int)length < digits )
583   Операция — *--buffer = '0', ++length
```

<a id="sym-1879581"></a>

## StrNum::StrNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 588 · function

```
StrNum::StrNum(long v)
```

AST · строки 588–588

```
588 Вызывает Set( (P4INT64)v )
```

<a id="sym-1879582"></a>

## StrNum::StrNum

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 590 · function

```
StrNum::StrNum(P4INT64 v)
```

Передаёт управление Set с аргументами  v . Сам вызов записан как отдельная инструкция.

AST · строки 590–591

```
591 Вызывает Set( v )
```

<a id="sym-1879583"></a>

## StrNum::Set

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 593 · function

```
void StrNum::Set(P4INT64 v)
```

AST · строки 593–597

```
595 Записывает в buffer значение Itoa64( v, buf + sizeof( buf ) )
596 Записывает в length значение (p4size_t)(buf + sizeof( buf ) - buffer - 1)
```

<a id="sym-1879584"></a>

## StrHuman::StrHuman

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 608 · function

```
StrHuman::StrHuman()
```

AST · строки 608–608

```
608 Пустое тело функции.
```

<a id="sym-1879585"></a>

## StrHuman::StrHuman

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 610 · function

```
StrHuman::StrHuman(long v,int f=1024)
```

AST · строки 610–611

```
611 Вызывает Convert( (P4INT64)v, f )
```

<a id="sym-1879586"></a>

## StrHuman::StrHuman

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 613 · function

```
StrHuman::StrHuman(P4INT64 v,int f=1024)
```

Передаёт управление Convert с аргументами  v, f . Сам вызов записан как отдельная инструкция.

AST · строки 613–614

```
614 Вызывает Convert( v, f )
```

<a id="sym-1879587"></a>

## StrHuman::Itoa64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 616 · prototype

```
char * StrHuman::Itoa64(P4INT64 v,char * endbuf,int f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879588"></a>

## StrHuman::Convert

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 619 · function

```
void StrHuman::Convert(P4INT64 v,int f)
```

AST · строки 619–623

```
621 Записывает в buffer значение Itoa64( v, buf + sizeof( buf ), f )
622 Записывает в length значение (p4size_t)(buf + sizeof( buf ) - buffer - 1)
```

<a id="sym-1879589"></a>

## StrBuf::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strbuf.h, строка 629 · function

```
StrBuf & StrBuf::operator <<(int v)
```

AST · строки 629–632

```
631 Возвращает operator <<( StrNum( v ) )
```

<a id="sym-1879590"></a>

## StrVarName::StrVarName

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 23 · function

```
StrVarName::StrVarName(const char * buf,p4size_t length)
```

AST · строки 23–30

```
25 Если ( length >= sizeof( varName ) )
26   Записывает в length значение sizeof( varName ) - 1
27 Вызывает memcpy( varName, buf, length )
28 Записывает в varName[ length ] значение 0
29 Вызывает Set( varName, length )
```

<a id="sym-1879591"></a>

## StrVarName::StrVarName

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 32 · prototype

```
StrVarName::StrVarName(const StrPtr & name,int x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879592"></a>

## StrVarName::StrVarName

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 33 · prototype

```
StrVarName::StrVarName(const StrPtr & name,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879593"></a>

## StrDict::~StrDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 43 · prototype

```
StrDict::~StrDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879594"></a>

## StrDict::CopyVars

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 47 · prototype

```
void StrDict::CopyVars(StrDict & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879595"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 49 · prototype

```
void StrDict::SetVar(const char * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879596"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 50 · prototype

```
void StrDict::SetVar(const char * var,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879597"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 52 · prototype

```
void StrDict::SetVar(const char * var,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879598"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 53 · prototype

```
void StrDict::SetVar(const char * var,P4INT64 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879599"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 55 · prototype

```
void StrDict::SetVar(const char * var,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879600"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 56 · prototype

```
void StrDict::SetVar(const char * var,const StrPtr * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879601"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 57 · prototype

```
void StrDict::SetVar(const char * var,const StrPtr & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879602"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 58 · function

```
void StrDict::SetVar(const StrPtr & var,const StrPtr & value)
```

Передаёт управление VSetVar с аргументами  var, value . Сам вызов записан как отдельная инструкция.

AST · строки 58–59

```
59 Вызывает VSetVar( var, value )
```

<a id="sym-1879603"></a>

## StrDict::SetVarV

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 61 · prototype

```
void StrDict::SetVarV(const char * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879604"></a>

## StrDict::SetArgv

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 62 · prototype

```
void StrDict::SetArgv(int argc,char * const * argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879605"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 63 · prototype

```
void StrDict::SetVar(const StrPtr & var,int x,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879606"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 64 · prototype

```
void StrDict::SetVar(const char * var,int x,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879607"></a>

## StrDict::SetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 65 · prototype

```
void StrDict::SetVar(const char * var,int x,int y,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879608"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 67 · prototype

```
StrPtr * StrDict::GetVar(const char * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879609"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 68 · prototype

```
StrPtr * StrDict::GetVar(const char * var,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879610"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 69 · prototype

```
StrPtr * StrDict::GetVar(const StrPtr & var,int x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879611"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 70 · prototype

```
StrPtr * StrDict::GetVar(const StrPtr & var,int x,int y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879612"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 71 · function

```
StrPtr * StrDict::GetVar(const StrPtr & var)
```

Возвращает результат VGetVar с аргументами  var . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–72

```
72 Возвращает VGetVar( var )
```

<a id="sym-1879613"></a>

## StrDict::GetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 74 · function

```
int StrDict::GetVar(int x,StrRef & var,StrRef & val)
```

Возвращает результат VGetVarX с аргументами  x, var, val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–75

```
75 Возвращает VGetVarX( x, var, val )
```

<a id="sym-1879614"></a>

## StrDict::GetVarCCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 77 · prototype

```
int StrDict::GetVarCCompare(const char * var,StrBuf & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879615"></a>

## StrDict::GetVarCCompare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 78 · prototype

```
int StrDict::GetVarCCompare(const StrPtr & var,StrBuf & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879616"></a>

## StrDict::ReplaceVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 80 · prototype

```
void StrDict::ReplaceVar(const char * var,const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879617"></a>

## StrDict::ReplaceVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 81 · prototype

```
void StrDict::ReplaceVar(const StrPtr & var,const StrPtr & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879618"></a>

## StrDict::RemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 82 · prototype

```
void StrDict::RemoveVar(const char * var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879619"></a>

## StrDict::RemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 83 · function

```
void StrDict::RemoveVar(const StrPtr & var)
```

Передаёт управление VRemoveVar с аргументами  var . Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает VRemoveVar( var )
```

<a id="sym-1879620"></a>

## StrDict::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 85 · function

```
void StrDict::Clear()
```

Передаёт управление VClear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 85–86

```
86 Вызывает VClear()
```

<a id="sym-1879621"></a>

## StrDict::Save

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 88 · prototype

```
int StrDict::Save(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879622"></a>

## StrDict::Load

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 89 · prototype

```
int StrDict::Load(FILE * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879623"></a>

## StrDict::VGetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 95 · prototype

```
StrPtr * StrDict::VGetVar(const StrPtr & var)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879624"></a>

## StrDict::VSetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 96 · prototype

```
void StrDict::VSetVar(const StrPtr & var,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59](symbols-1880.md#sym-1879602)

<a id="sym-1879625"></a>

## StrDict::VRemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 97 · prototype

```
void StrDict::VRemoveVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-1880.md#sym-1879619)

<a id="sym-1879626"></a>

## StrDict::VGetVarX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 98 · prototype

```
int StrDict::VGetVarX(int x,StrRef & var,StrRef & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 75](symbols-1880.md#sym-1879613)

<a id="sym-1879627"></a>

## StrDict::VSetError

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 99 · prototype

```
void StrDict::VSetError(const StrPtr & var,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879628"></a>

## StrDict::VClear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strdict.h, строка 100 · prototype

```
void StrDict::VClear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 86](symbols-1880.md#sym-1879620)

<a id="sym-1879629"></a>

## StrOps::Caps

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 69 · prototype

```
void StrOps::Caps(StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879630"></a>

## StrOps::Dump

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 70 · prototype

```
void StrOps::Dump(const StrPtr & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879631"></a>

## StrOps::Sub

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 71 · prototype

```
void StrOps::Sub(StrPtr & string,char target,char replacement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879632"></a>

## StrOps::Expand

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 72 · prototype

```
void StrOps::Expand(StrBuf & o,const StrPtr & s,StrDict & d,StrDict * u=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879633"></a>

## StrOps::Expand2

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 74 · prototype

```
void StrOps::Expand2(StrBuf & o,const StrPtr & s,StrDict & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879634"></a>

## StrOps::AddIndex

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 75 · prototype

```
void StrOps::AddIndex(StrBuf & o,const StrPtr & s,const int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879635"></a>

## StrOps::RmUniquote

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 76 · prototype

```
void StrOps::RmUniquote(StrBuf & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879636"></a>

## StrOps::Indent

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 77 · prototype

```
void StrOps::Indent(StrBuf & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879637"></a>

## StrOps::Replace

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 78 · prototype

```
void StrOps::Replace(StrBuf & o,const StrPtr & i,const StrPtr & s,const StrPtr & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879638"></a>

## StrOps::ReplaceWild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 80 · prototype

```
void StrOps::ReplaceWild(StrBuf & o,const StrPtr & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879639"></a>

## StrOps::Lines

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 81 · prototype

```
int StrOps::Lines(StrBuf & o,char * vec[],int maxVec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879640"></a>

## StrOps::Lower

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 82 · prototype

```
void StrOps::Lower(StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879641"></a>

## StrOps::Upper

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 83 · prototype

```
void StrOps::Upper(StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879642"></a>

## StrOps::Words

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 84 · prototype

```
int StrOps::Words(StrBuf & tmp,const char * w,char * vec[],int maxVec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879643"></a>

## StrOps::Words

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 86 · prototype

```
int StrOps::Words(StrBuf & tmp,const char * w,char * vec[],int maxVec,char chr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879644"></a>

## StrOps::WordsQ

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 88 · prototype

```
int StrOps::WordsQ(StrBuf & tmp,StrRef buf,char * vec[],int maxVec,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879645"></a>

## StrOps::OtoX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 91 · prototype

```
void StrOps::OtoX(const StrPtr & octet,StrBuf & hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879646"></a>

## StrOps::XtoO

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 92 · prototype

```
void StrOps::XtoO(const StrPtr & hex,StrBuf & octet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879647"></a>

## StrOps::OtoX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 93 · prototype

```
void StrOps::OtoX(const unsigned char * octet,p4size_t len,StrBuf & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879648"></a>

## StrOps::XtoO

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 94 · prototype

```
void StrOps::XtoO(char * x,unsigned char * octet,int octLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879649"></a>

## StrOps::OtoX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 96 · function

```
char StrOps::OtoX(unsigned char o)
```

AST · строки 96–97

```
97 Возвращает o >= 10 ? o - 10 + 'A' : o + '0'
```

<a id="sym-1879650"></a>

## StrOps::XtoO

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 99 · function

```
unsigned char StrOps::XtoO(char h)
```

AST · строки 99–100

```
100 Возвращает h - ( h > '9' ? ( h >= 'a' ? 'a' - 10 : 'A' - 10 ) : '0' )
```

<a id="sym-1879651"></a>

## StrOps::OtoXlower

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 102 · prototype

```
void StrOps::OtoXlower(const StrPtr & octet,StrBuf & hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879652"></a>

## StrOps::OtoXlower

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 103 · prototype

```
void StrOps::OtoXlower(const unsigned char *,p4size_t len,StrBuf & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879653"></a>

## StrOps::OtoXlower

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 104 · prototype

```
char StrOps::OtoXlower(unsigned char o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879654"></a>

## StrOps::OtoBase64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 106 · prototype

```
void StrOps::OtoBase64(const unsigned char * octet,p4size_t len,StrBuf & base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879655"></a>

## StrOps::Base64toO

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 107 · prototype

```
void StrOps::Base64toO(const char * base,unsigned char * octet,int octLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879656"></a>

## StrOps::Base64Len

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 108 · prototype

```
int StrOps::Base64Len(p4size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879657"></a>

## StrOps::IsDigest

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 110 · prototype

```
int StrOps::IsDigest(const StrPtr & hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879658"></a>

## StrOps::IsSha1

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 111 · prototype

```
int StrOps::IsSha1(const StrPtr & hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879659"></a>

## StrOps::WildToStr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 113 · prototype

```
void StrOps::WildToStr(const StrPtr & i,StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879660"></a>

## StrOps::WildToStr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 114 · prototype

```
void StrOps::WildToStr(const StrPtr & i,StrBuf & o,const char * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879661"></a>

## StrOps::StrToWild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 115 · prototype

```
void StrOps::StrToWild(const StrPtr & i,StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879662"></a>

## StrOps::StrToWild

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 116 · prototype

```
void StrOps::StrToWild(const StrPtr & i,StrBuf & o,const char * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879663"></a>

## StrOps::WildCompat

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 117 · prototype

```
void StrOps::WildCompat(const StrPtr & i,StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879664"></a>

## StrOps::MaskNonPrintable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 118 · prototype

```
void StrOps::MaskNonPrintable(const StrPtr & i,StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879665"></a>

## StrOps::EncodeNonPrintable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 119 · prototype

```
void StrOps::EncodeNonPrintable(const StrPtr & i,StrBuf & o,int maskp=0,int cmdSafe=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879666"></a>

## StrOps::DecodeNonPrintable

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 121 · prototype

```
void StrOps::DecodeNonPrintable(const StrPtr & i,StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879667"></a>

## StrOps::HashStringToBucket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 123 · prototype

```
unsigned int StrOps::HashStringToBucket(const StrPtr & in,int buckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879668"></a>

## StrOps::ScrunchArgs

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 125 · prototype

```
void StrOps::ScrunchArgs(StrBuf & out,int argc,StrPtr * argv,int targetLength,int delim=' ',const char * unsafeChars=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879669"></a>

## StrOps::CommonPath

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 129 · prototype

```
void StrOps::CommonPath(StrBuf & o,int & mdir,const StrPtr & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879670"></a>

## StrOps::GetDepotFileExtension

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 130 · prototype

```
void StrOps::GetDepotFileExtension(const StrBuf & path,StrBuf & ext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879671"></a>

## StrOps::GetDepotName

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 131 · prototype

```
void StrOps::GetDepotName(const char * d,StrBuf & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879672"></a>

## StrOps::StripNewline

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 132 · prototype

```
void StrOps::StripNewline(StrBuf & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879673"></a>

## StrOps::LFtoCRLF

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 133 · prototype

```
void StrOps::LFtoCRLF(const StrBuf * in,StrBuf * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879674"></a>

## StrOps::StreamNameInPath

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 134 · prototype

```
int StrOps::StreamNameInPath(const char * df,int depth,StrBuf & n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879675"></a>

## StrOps::CheckStr

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 136 · prototype

```
void StrOps::CheckStr(const StrPtr * in,int flags,Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879676"></a>

## StrOps::CharCnt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 140 · prototype

```
int StrOps::CharCnt(const StrPtr & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879677"></a>

## StrOps::CharCopy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 141 · prototype

```
void StrOps::CharCopy(const StrPtr & s,StrBuf & t,int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879678"></a>

## StrOps::SafeLen

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 142 · prototype

```
int StrOps::SafeLen(const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879679"></a>

## StrOps::PackInt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 146 · prototype

```
void StrOps::PackInt(StrBuf & o,int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879680"></a>

## StrOps::PackIntA

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 147 · prototype

```
void StrOps::PackIntA(StrBuf & o,int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879681"></a>

## StrOps::PackInt64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 148 · prototype

```
void StrOps::PackInt64(StrBuf & o,P4INT64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879682"></a>

## StrOps::PackChar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 149 · prototype

```
void StrOps::PackChar(StrBuf & o,const char * c,int len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879683"></a>

## StrOps::PackOctet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 150 · prototype

```
void StrOps::PackOctet(StrBuf & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879684"></a>

## StrOps::PackString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 151 · prototype

```
void StrOps::PackString(StrBuf & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879685"></a>

## StrOps::PackStringA

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 152 · prototype

```
void StrOps::PackStringA(StrBuf & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879686"></a>

## StrOps::UnpackInt

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 154 · prototype

```
int StrOps::UnpackInt(StrRef & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879687"></a>

## StrOps::UnpackIntA

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 155 · prototype

```
int StrOps::UnpackIntA(StrRef & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879688"></a>

## StrOps::UnpackInt64

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 156 · prototype

```
P4INT64 StrOps::UnpackInt64(StrRef & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879689"></a>

## StrOps::UnpackChar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 157 · prototype

```
void StrOps::UnpackChar(StrRef & o,char * c,int length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879690"></a>

## StrOps::UnpackOctet

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 158 · prototype

```
void StrOps::UnpackOctet(StrRef & o,const StrPtr & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879691"></a>

## StrOps::UnpackString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 159 · prototype

```
void StrOps::UnpackString(StrRef & o,StrBuf & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879692"></a>

## StrOps::UnpackStringA

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 160 · prototype

```
void StrOps::UnpackStringA(StrRef & o,StrBuf & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879693"></a>

## StrOps::UnpackString

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 161 · prototype

```
void StrOps::UnpackString(StrRef & o,StrRef & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879694"></a>

## StrOps::UnpackStringA

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strops.h, строка 162 · prototype

```
void StrOps::UnpackStringA(StrRef & o,StrRef & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879695"></a>

## StrPtrDict::StrPtrDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 32 · prototype

```
StrPtrDict::StrPtrDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879696"></a>

## StrPtrDict::~StrPtrDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 33 · prototype

```
StrPtrDict::~StrPtrDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879697"></a>

## StrPtrDict::VGetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 37 · prototype

```
StrPtr * StrPtrDict::VGetVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879698"></a>

## StrPtrDict::VSetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 38 · prototype

```
void StrPtrDict::VSetVar(const StrPtr & var,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879699"></a>

## StrPtrDict::VRemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 39 · prototype

```
void StrPtrDict::VRemoveVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879700"></a>

## StrPtrDict::VGetVarX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 40 · prototype

```
int StrPtrDict::VGetVarX(int x,StrRef & var,StrRef & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879701"></a>

## StrPtrDict::VClear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 41 · function

```
void StrPtrDict::VClear()
```

Выполняет присваивание tabLength из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–41

```
41 Записывает в tabLength значение 0
```

<a id="sym-1879702"></a>

## StrBufDict::StrBufDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 54 · prototype

```
StrBufDict::StrBufDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879703"></a>

## StrBufDict::StrBufDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 55 · prototype

```
StrBufDict::StrBufDict(StrDict & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879704"></a>

## StrBufDict::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 56 · prototype

```
StrBufDict & StrBufDict::operator =(StrDict & dict)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879705"></a>

## StrBufDict::~StrBufDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 57 · prototype

```
StrBufDict::~StrBufDict()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879706"></a>

## StrBufDict::GetCount

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 59 · function

```
int StrBufDict::GetCount()
```

AST · строки 59–62

```
61 Возвращает tabLength
```

<a id="sym-1879707"></a>

## StrBufDict::VGetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 66 · prototype

```
StrPtr * StrBufDict::VGetVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879708"></a>

## StrBufDict::VSetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 67 · prototype

```
void StrBufDict::VSetVar(const StrPtr & var,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879709"></a>

## StrBufDict::VRemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 68 · prototype

```
void StrBufDict::VRemoveVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879710"></a>

## StrBufDict::VGetVarX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 69 · prototype

```
int StrBufDict::VGetVarX(int x,StrRef & var,StrRef & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879711"></a>

## StrBufDict::VClear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 70 · function

```
void StrBufDict::VClear()
```

Выполняет присваивание tabLength из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–70

```
70 Записывает в tabLength значение 0
```

<a id="sym-1879712"></a>

## StrBufDict::GetVarN

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 72 · prototype

```
StrPtr * StrBufDict::GetVarN(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879713"></a>

## StrBufDict::KeepOne

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 73 · prototype

```
StrBuf * StrBufDict::KeepOne(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879714"></a>

## BufferDict::BufferDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 88 · function

```
BufferDict::BufferDict()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-1879715"></a>

## BufferDict::~BufferDict

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 89 · function

```
BufferDict::~BufferDict()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-1879716"></a>

## BufferDict::operator =

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 90 · prototype

```
BufferDict & BufferDict::operator =(const BufferDict & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879717"></a>

## BufferDict::VGetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 94 · prototype

```
StrPtr * BufferDict::VGetVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879718"></a>

## BufferDict::VGetVarX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 95 · prototype

```
int BufferDict::VGetVarX(int x,StrRef & var,StrRef & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879719"></a>

## BufferDict::VSetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 96 · prototype

```
void BufferDict::VSetVar(const StrPtr & var,const StrPtr & val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879720"></a>

## BufferDict::VClear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 97 · function

```
void BufferDict::VClear()
```

AST · строки 97–97

```
97 Вызывает buf.Clear()
97 Записывает в count значение 0
```

<a id="sym-1879721"></a>

## BufferDict::VRemoveVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 98 · prototype

```
void BufferDict::VRemoveVar(const StrPtr & var)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879722"></a>

## BufferDict::GetBuffer

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strtable.h, строка 101 · function

```
StrPtr * BufferDict::GetBuffer()
```

Применяет унарный оператор & к buf и возвращает результат.

AST · строки 101–101

```
101 Возвращает &buf
```

<a id="sym-1879723"></a>

## StrXml::StrXml

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 18 · function

```
StrXml::StrXml()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1879724"></a>

## StrXml::~StrXml

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 19 · function

```
StrXml::~StrXml()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1879725"></a>

## StrXml::XMLHeader

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 21 · prototype

```
void StrXml::XMLHeader(const StrPtr * cmd,const StrPtr * args,const StrPtr * port,const StrPtr * user,const StrPtr * client,int bUnicode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879726"></a>

## StrXml::XMLOutputStat

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 23 · prototype

```
void StrXml::XMLOutputStat(StrDict * varList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879727"></a>

## StrXml::XMLOutputError

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 24 · prototype

```
void StrXml::XMLOutputError(char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879728"></a>

## StrXml::XMLOutputText

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 25 · prototype

```
void StrXml::XMLOutputText(char * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879729"></a>

## StrXml::XMLOutputInfo

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 26 · prototype

```
void StrXml::XMLOutputInfo(char * data,char level)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879730"></a>

## StrXml::XMLEnd

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 27 · prototype

```
void StrXml::XMLEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879731"></a>

## StrXml::XMLlist

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 31 · prototype

```
int StrXml::XMLlist(StrDict * varList,int i,char * remove=NULL,char * nextup=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879732"></a>

## StrXml::EscapeHTML

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/strxml.h, строка 32 · prototype

```
StrBuf & StrXml::EscapeHTML(const StrPtr & s,int isUnicode=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879733"></a>

## Thread::~Thread

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 90 · prototype

```
Thread::~Thread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879734"></a>

## Thread::Run

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 91 · prototype

```
void Thread::Run()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879735"></a>

## Process::~Process

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 99 · prototype

```
Process::~Process()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879736"></a>

## Process::Child

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 100 · prototype

```
void Process::Child()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879737"></a>

## Process::Cancel

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 101 · prototype

```
void Process::Cancel()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879738"></a>

## Threader::Threader

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 111 · function

```
Threader::Threader()
```

AST · строки 111–113

```
112 Записывает в cancelled значение 0
112 Записывает в restarted значение 0
112 Записывает в canDowngrade значение 1
113 Записывает в threadCount значение 0
113 Записывает в process значение 0
```

<a id="sym-1879739"></a>

## Threader::~Threader

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 115 · prototype

```
Threader::~Threader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879740"></a>

## Threader::Launch

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 116 · prototype

```
void Threader::Launch(Thread * t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879741"></a>

## Threader::Cancel

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 117 · prototype

```
void Threader::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879742"></a>

## Threader::Restart

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 118 · prototype

```
void Threader::Restart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879743"></a>

## Threader::NoDowngrade

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 119 · prototype

```
void Threader::NoDowngrade()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879744"></a>

## Threader::Quiesce

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 120 · prototype

```
void Threader::Quiesce()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879745"></a>

## Threader::Reap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 121 · prototype

```
void Threader::Reap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879746"></a>

## Threader::GetThreadCount

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 123 · prototype

```
int Threader::GetThreadCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879747"></a>

## Threader::IsDaemon

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 133 · function

```
int Threader::IsDaemon(ThreadMode tmb)
```

AST · строки 133–134

```
134 Возвращает tmb == TmbDaemon || tmb == TmbDaemonSafe
```

<a id="sym-1879748"></a>

## Threading::Threading

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 140 · prototype

```
Threading::Threading(ThreadMode tmb,Process * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879749"></a>

## Threading::~Threading

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 141 · function

```
Threading::~Threading()
```

AST · строки 141–141

```
141 Операция — delete threader
```

<a id="sym-1879750"></a>

## Threading::Launch

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 143 · function

```
void Threading::Launch(Thread * t)
```

Передаёт управление threader->Launch с аргументами  t . Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает threader->Launch( t )
```

<a id="sym-1879751"></a>

## Threading::Cancelled

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 144 · function

```
int Threading::Cancelled()
```

AST · строки 144–144

```
144 Возвращает threader->cancelled
```

<a id="sym-1879752"></a>

## Threading::Restarted

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 145 · function

```
int Threading::Restarted()
```

AST · строки 145–145

```
145 Возвращает threader->restarted
```

<a id="sym-1879753"></a>

## Threading::Quiesce

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 146 · function

```
void Threading::Quiesce()
```

Передаёт управление threader->Quiesce без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–146

```
146 Вызывает threader->Quiesce()
```

<a id="sym-1879754"></a>

## Threading::Reap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 147 · function

```
void Threading::Reap()
```

Передаёт управление threader->Reap без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 147–147

```
147 Вызывает threader->Reap()
```

<a id="sym-1879755"></a>

## Threading::Cancel

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 149 · function

```
void Threading::Cancel()
```

AST · строки 149–149

```
149 Если ( current )
149   Вызывает current->Cancel()
```

<a id="sym-1879756"></a>

## Threading::Restart

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 150 · function

```
void Threading::Restart()
```

AST · строки 150–150

```
150 Если ( current )
150   Вызывает current->Restart()
```

<a id="sym-1879757"></a>

## Threading::NoDowngrade

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 151 · function

```
void Threading::NoDowngrade()
```

AST · строки 151–151

```
151 Если ( current )
151   Вызывает current->NoDowngrade()
```

<a id="sym-1879758"></a>

## Threading::WasCancelled

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 152 · function

```
int Threading::WasCancelled()
```

AST · строки 152–152

```
152 Если ( current )
152   Возвращает current->cancelled
152 Иначе
152   Возвращает 0
```

<a id="sym-1879759"></a>

## Threading::WasRestarted

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 153 · function

```
int Threading::WasRestarted()
```

AST · строки 153–153

```
153 Если ( current )
153   Возвращает current->restarted
153 Иначе
153   Возвращает 0
```

<a id="sym-1879760"></a>

## Threading::GetThreadCount

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 155 · function

```
int Threading::GetThreadCount()
```

AST · строки 155–156

```
156 Возвращает current ? current->GetThreadCount() : -1
```

<a id="sym-1879761"></a>

## Threading::LaunchCurrentThread

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/threading.h, строка 157 · function

```
void Threading::LaunchCurrentThread(Thread * t)
```

AST · строки 157–157

```
157 Если ( current )
157   Вызывает current->Launch( t )
```

<a id="sym-1879762"></a>

## Ticket::Ticket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 25 · prototype

```
Ticket::Ticket(const StrPtr * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879763"></a>

## Ticket::~Ticket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 26 · prototype

```
Ticket::~Ticket()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879764"></a>

## Ticket::GetTicket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 28 · prototype

```
char * Ticket::GetTicket(StrPtr & port,StrPtr & user)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879765"></a>

## Ticket::ReplaceTicket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 30 · function

```
void Ticket::ReplaceTicket(const StrPtr & port,StrPtr & user,StrPtr & ticket,Error * e)
```

Передаёт управление UpdateTicket с аргументами  port, user, ticket, 0, e . Сам вызов записан как отдельная инструкция.

AST · строки 30–32

```
32 Вызывает UpdateTicket( port, user, ticket, 0, e )
```

<a id="sym-1879766"></a>

## Ticket::DeleteTicket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 34 · function

```
void Ticket::DeleteTicket(const StrPtr & port,StrPtr & user,Error * e)
```

Передаёт управление UpdateTicket с аргументами  port, user, user, 1, e . Сам вызов записан как отдельная инструкция.

AST · строки 34–36

```
36 Вызывает UpdateTicket( port, user, user, 1, e )
```

<a id="sym-1879767"></a>

## Ticket::List

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 38 · prototype

```
void Ticket::List(StrBuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879768"></a>

## Ticket::ListUser

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 40 · prototype

```
void Ticket::ListUser(const StrPtr &,StrBuf &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879769"></a>

## Ticket::Init

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 44 · prototype

```
int Ticket::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879770"></a>

## Ticket::ReadTicketFile

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 45 · prototype

```
void Ticket::ReadTicketFile(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879771"></a>

## Ticket::WriteTicketFile

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 46 · prototype

```
void Ticket::WriteTicketFile(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879772"></a>

## Ticket::UpdateTicket

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/ticket.h, строка 47 · prototype

```
void Ticket::UpdateTicket(const StrPtr & port,StrPtr & user,StrPtr & ticket,int remove,Error * e)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 32](symbols-1880.md#sym-1879765) · [строка 36](symbols-1880.md#sym-1879766)

<a id="sym-1879773"></a>

## CharSetValid::~CharSetValid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 13 · prototype

```
CharSetValid::~CharSetValid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879774"></a>

## CharSetValid::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 14 · prototype

```
void CharSetValid::Reset()
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879775"></a>

## CharSetValid::Valid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 15 · prototype

```
int CharSetValid::Valid(const char * buf,int len,const char ** retp=0)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879776"></a>

## CharSetUTF8Valid::CharSetUTF8Valid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 23 · prototype

```
CharSetUTF8Valid::CharSetUTF8Valid()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879777"></a>

## CharSetUTF8Valid::Reset

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 24 · prototype

```
void CharSetUTF8Valid::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879778"></a>

## CharSetUTF8Valid::Valid

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/validate.h, строка 25 · prototype

```
int CharSetUTF8Valid::Valid(const char * buf,int len,const char ** retp=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879779"></a>

## VarArray::VarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 44 · prototype

```
VarArray::VarArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879780"></a>

## VarArray::VarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 45 · prototype

```
VarArray::VarArray(int max)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879781"></a>

## VarArray::~VarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 46 · prototype

```
VarArray::~VarArray()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879782"></a>

## VarArray::Reserve

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 48 · prototype

```
bool VarArray::Reserve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879783"></a>

## VarArray::Clear

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 49 · function

```
void VarArray::Clear()
```

Выполняет присваивание numElems из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в numElems значение 0
```

<a id="sym-1879784"></a>

## VarArray::Count

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 50 · function

```
int VarArray::Count() const
```

AST · строки 50–50

```
50 Возвращает numElems
```

<a id="sym-1879785"></a>

## VarArray::ElemTab

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 51 · function

```
void ** VarArray::ElemTab()
```

AST · строки 51–51

```
51 Возвращает elems
```

<a id="sym-1879786"></a>

## VarArray::Get

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 52 · function

```
void * VarArray::Get(int i) const
```

AST · строки 52–52

```
52 Возвращает i<numElems ? elems[i]:0
```

<a id="sym-1879787"></a>

## VarArray::Edit

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 53 · function

```
void * VarArray::Edit(int i)
```

AST · строки 53–53

```
53 Возвращает i<numElems ? elems[i]:0
```

<a id="sym-1879788"></a>

## VarArray::Move

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 54 · function

```
void VarArray::Move(int i,int j)
```

AST · строки 54–54

```
54 Записывает в elems[j] значение elems[i]
```

<a id="sym-1879789"></a>

## VarArray::Remove

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 55 · prototype

```
void VarArray::Remove(int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879790"></a>

## VarArray::Put

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 56 · function

```
void * VarArray::Put(void * v)
```

AST · строки 56–56

```
56 Возвращает *New() = v
```

<a id="sym-1879791"></a>

## VarArray::SetCount

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 57 · function

```
void VarArray::SetCount(int i)
```

Выполняет присваивание numElems из i. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в numElems значение i
```

<a id="sym-1879792"></a>

## VarArray::WillGrow

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 58 · prototype

```
int VarArray::WillGrow(int interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879793"></a>

## VarArray::Replace

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 59 · prototype

```
void * VarArray::Replace(int i,void * newValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879794"></a>

## VarArray::Exchange

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 61 · function

```
void VarArray::Exchange(int i,int j)
```

AST · строки 61–66

```
63 Объявляет — void *t = elems[j];
64 Записывает в elems[j] значение elems[i]
65 Записывает в elems[i] значение t
```

<a id="sym-1879795"></a>

## VarArray::Swap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 68 · function

```
void VarArray::Swap(int i,int j)
```

Передаёт управление Exchange с аргументами  i, j . Сам вызов записан как отдельная инструкция.

AST · строки 68–69

```
69 Вызывает Exchange( i, j )
```

<a id="sym-1879796"></a>

## VarArray::Swap

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 71 · function

```
void VarArray::Swap(int i,int j,int count)
```

AST · строки 71–72

```
72 Цикл с условием — while( count-- > 0 )
72   Вызывает Exchange( i++, j++ )
```

<a id="sym-1879797"></a>

## VarArray::New

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 77 · prototype

```
void ** VarArray::New(const bool justAlloc=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879798"></a>

## VVarArray::VVarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 90 · function

```
VVarArray::VVarArray()
```

AST · строки 90–90

```
90 Инициализирует — : VarArray()
90 Пустое тело функции.
```

<a id="sym-1879799"></a>

## VVarArray::VVarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 91 · function

```
VVarArray::VVarArray(int max)
```

AST · строки 91–91

```
91 Инициализирует — : VarArray( max )
91 Пустое тело функции.
```

<a id="sym-1879800"></a>

## VVarArray::~VVarArray

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 92 · function

```
VVarArray::~VVarArray()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1879801"></a>

## VVarArray::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 93 · prototype

```
int VVarArray::Compare(const void *,const void *) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879802"></a>

## VVarArray::Destroy

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 94 · prototype

```
void VVarArray::Destroy(void *) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1879803"></a>

## VVarArray::Diff

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 96 · prototype

```
void VVarArray::Diff(Op op,VarArray & that)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879804"></a>

## VVarArray::Sort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 97 · function

```
void VVarArray::Sort()
```

AST · строки 97–97

```
97 Вызывает Sort( 0, Count() )
```

<a id="sym-1879805"></a>

## VVarArray::Uniq

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 98 · prototype

```
void VVarArray::Uniq()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879806"></a>

## VVarArray::Sort

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 101 · prototype

```
void VVarArray::Sort(int l,int u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879807"></a>

## VVarArray::Med3

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 102 · prototype

```
int VVarArray::Med3(int i,int j,int k) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879808"></a>

## VVarArray::Compare

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/vararray.h, строка 104 · function

```
int VVarArray::Compare(int i,int j) const
```

AST · строки 104–105

```
105 Возвращает Compare( Get( i ), Get( j ) )
```

<a id="sym-1879809"></a>

## Web822::Web822

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 33 · function

```
Web822::Web822(NetTransport * t)
```

AST · строки 33–33

```
33 Инициализирует — : transport( t )
33 Пустое тело функции.
```

<a id="sym-1879810"></a>

## Web822::~Web822

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 35 · function

```
Web822::~Web822()
```

Передаёт управление transport.Flush с аргументами  &e . Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает transport.Flush( &e )
```

<a id="sym-1879811"></a>

## Web822::VGetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 39 · function

```
StrPtr * Web822::VGetVar(const StrPtr & var)
```

Возвращает результат recvHeaders.GetVar с аргументами  var . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–40

```
40 Возвращает recvHeaders.GetVar( var )
```

<a id="sym-1879812"></a>

## Web822::VSetVar

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 42 · function

```
void Web822::VSetVar(const StrPtr & var,const StrPtr & val)
```

Передаёт управление sendHeaders.SetVar с аргументами  var, val . Сам вызов записан как отдельная инструкция.

AST · строки 42–43

```
43 Вызывает sendHeaders.SetVar( var, val )
```

<a id="sym-1879813"></a>

## Web822::VGetVarX

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 45 · function

```
int Web822::VGetVarX(int x,StrRef & var,StrRef & val)
```

Возвращает результат recvHeaders.VGetVarX с аргументами  x, var, val . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–46

```
46 Возвращает recvHeaders.VGetVarX( x, var, val )
```

<a id="sym-1879814"></a>

## Web822::SendResponse

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 50 · function

```
void Web822::SendResponse(char * s,int length)
```

Передаёт управление Send с аргументами  s, length . Сам вызов записан как отдельная инструкция.

AST · строки 50–51

```
51 Вызывает Send( s, length )
```

<a id="sym-1879815"></a>

## Web822::LoadHeader

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 55 · prototype

```
int Web822::LoadHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879816"></a>

## Web822::SendHeader

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 56 · prototype

```
void Web822::SendHeader(const StrPtr * respond=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879817"></a>

## Web822::GetRecvHeaders

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 57 · prototype

```
void Web822::GetRecvHeaders(StrBuf * headers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879818"></a>

## Web822::LoadBody

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 61 · prototype

```
int Web822::LoadBody()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879819"></a>

## Web822::GetBodyData

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 62 · prototype

```
char * Web822::GetBodyData()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879820"></a>

## Web822::GetBodyLgth

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 63 · prototype

```
int Web822::GetBodyLgth()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879821"></a>

## Web822::SendRecvHeaders

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 67 · prototype

```
void Web822::SendRecvHeaders()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879822"></a>

## Web822::SendSendHeaders

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 68 · prototype

```
void Web822::SendSendHeaders()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879823"></a>

## Web822::Send

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 72 · function

```
void Web822::Send(const char * s,int l)
```

Передаёт управление transport.Send с аргументами  s, l, &e . Сам вызов записан как отдельная инструкция.

AST · строки 72–73

```
73 Вызывает transport.Send( s, l, &e )
```

<a id="sym-1879824"></a>

## Web822::Receive

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 75 · function

```
int Web822::Receive(char * s,int l)
```

Возвращает результат transport.Receive с аргументами  s, l, &e . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–76

```
76 Возвращает transport.Receive( s, l, &e )
```

<a id="sym-1879825"></a>

## Web822::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 78 · function

```
Web822 & Web822::operator <<(const char * s)
```

Границы Ctags · строки 78–79

```
79 Операция — *this << StrRef( (char*)s )
79 Возвращает *this
```

<a id="sym-1879826"></a>

## Web822::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 81 · function

```
Web822 & Web822::operator <<(const StrPtr * s)
```

Границы Ctags · строки 81–82

```
82 Операция — *this << *s
82 Возвращает *this
```

<a id="sym-1879827"></a>

## Web822::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 84 · function

```
Web822 & Web822::operator <<(const StrPtr & s)
```

Границы Ctags · строки 84–85

```
85 Вызывает Send( s.Text(), s.Length() )
85 Возвращает *this
```

<a id="sym-1879828"></a>

## Web822::operator <<

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 87 · function

```
Web822 & Web822::operator <<(const int v)
```

Границы Ctags · строки 87–93

```
89 Объявляет — char buf[ 24 ];
90 Вызывает sprintf( buf, "%d", v )
91 Операция — *this << buf
92 Возвращает *this
```

<a id="sym-1879829"></a>

## Web822::GetAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 96 · prototype

```
StrPtr * Web822::GetAddress(int raf_flags)
```

Комментарий исходника

```
So we can tell if endpoints are both running on local machine
```

<a id="sym-1879830"></a>

## Web822::GetPeerAddress

Source/ThirdParty/Perforce/p4api-2021.2/Include/Win64/VS2015/p4/web822.h, строка 97 · prototype

```
StrPtr * Web822::GetPeerAddress(int raf_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879831"></a>

## google::protobuf::internal::GetTypeUrl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 36 · prototype

```
std::string google::protobuf::internal::GetTypeUrl(absl::string_view message_name,absl::string_view type_url_prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879832"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 40 · function

```
absl::string_view google::protobuf::internal::GetAnyMessageName()
```

Возвращает результат T::FullMessageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает T::FullMessageName()
```

<a id="sym-1879833"></a>

## google::protobuf::internal::InternalPackFromLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 49 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalPackFromLite(const MessageLite & message,absl::string_view type_url_prefix,absl::string_view type_name,URL_TYPE * dst_url,VALUE_TYPE * dst_value)
```

Комментарий исходника

```
Helper functions that only require 'lite' messages to work.
```

<a id="sym-1879834"></a>

## google::protobuf::internal::InternalUnpackToLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 54 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalUnpackToLite(absl::string_view type_name,absl::string_view type_url,const VALUE_TYPE & value,MessageLite * dst_message)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 97](symbols-1880.md#sym-1879840)

<a id="sym-1879835"></a>

## google::protobuf::internal::InternalIsLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 58 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalIsLite(absl::string_view type_name,absl::string_view type_url)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1880.md#sym-1879842)

<a id="sym-1879836"></a>

## google::protobuf::internal::InternalPackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 65 · function

```
bool google::protobuf::internal::InternalPackFrom(const T & message,URL_TYPE * dst_url,VALUE_TYPE * dst_value)
```

AST · строки 65–69

```
67 Возвращает InternalPackFromLite(message, kTypeGoogleApisComPrefix, GetAnyMessageName<T>(), dst_url, dst_value)
```

<a id="sym-1879837"></a>

## google::protobuf::internal::InternalPackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 70 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalPackFrom(const Message & message,URL_TYPE * dst_url,VALUE_TYPE * dst_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879838"></a>

## google::protobuf::internal::InternalPackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 81 · function

```
bool google::protobuf::internal::InternalPackFrom(const T & message,absl::string_view type_url_prefix,URL_TYPE * dst_url,VALUE_TYPE * dst_value)
```

AST · строки 81–85

```
83 Возвращает InternalPackFromLite(message, type_url_prefix, GetAnyMessageName<T>(), dst_url, dst_value)
```

<a id="sym-1879839"></a>

## google::protobuf::internal::InternalPackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 86 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalPackFrom(const Message & message,absl::string_view type_url_prefix,URL_TYPE * dst_url,VALUE_TYPE * dst_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879840"></a>

## google::protobuf::internal::InternalUnpackTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 95 · function

```
bool google::protobuf::internal::InternalUnpackTo(absl::string_view type_url,const VALUE_TYPE & value,T * message)
```

AST · строки 95–98

```
97 Возвращает InternalUnpackToLite(GetAnyMessageName<T>(), type_url, value, message)
```

<a id="sym-1879841"></a>

## google::protobuf::internal::InternalUnpackTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 99 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::InternalUnpackTo(absl::string_view type_url,const VALUE_TYPE & value,Message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879842"></a>

## google::protobuf::internal::InternalIs

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 107 · function

```
bool google::protobuf::internal::InternalIs(absl::string_view type_url)
```

AST · строки 107–109

```
108 Возвращает InternalIsLite(GetAnyMessageName<T>(), type_url)
```

<a id="sym-1879843"></a>

## google::protobuf::internal::ParseAnyTypeUrl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 121 · prototype

```
bool google::protobuf::internal::ParseAnyTypeUrl(absl::string_view type_url,std::string * full_type_name)
```

Комментарий исходника

```
Get the proto type name from Any::type_url value. For example, passing
"type.googleapis.com/rpc.QueryOrigin" will return "rpc.QueryOrigin" in
*full_type_name. Returns false if the type_url does not have a "/"
in the type url separating the full type name.

NOTE: this function is available publicly as a static method on the
generated message type: google::protobuf::Any::ParseAnyTypeUrl()
```

<a id="sym-1879844"></a>

## google::protobuf::internal::ParseAnyTypeUrl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 128 · prototype

```
bool google::protobuf::internal::ParseAnyTypeUrl(absl::string_view type_url,std::string * url_prefix,std::string * full_type_name)
```

Комментарий исходника

```
Get the proto type name and prefix from Any::type_url value. For example,
passing "type.googleapis.com/rpc.QueryOrigin" will return
"type.googleapis.com/" in *url_prefix and "rpc.QueryOrigin" in
*full_type_name. Returns false if the type_url does not have a "/" in the
type url separating the full type name.
```

<a id="sym-1879845"></a>

## google::protobuf::internal::GetAnyFieldDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.h, строка 133 · prototype

```
bool google::protobuf::internal::GetAnyFieldDescriptors(const Message & message,const FieldDescriptor ** type_url_field,const FieldDescriptor ** value_field)
```

Комментарий исходника

```
See if message is of type google.protobuf.Any, if so, return the descriptors
for "type_url" and "value" fields.
```

<a id="sym-1879846"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1879847"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 75 · function

```
google::protobuf::Any::Any()
```

AST · строки 75–75

```
75 Инициализирует — : Any(nullptr)
75 Пустое тело функции.
```

<a id="sym-1879848"></a>

## google::protobuf::Any::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 79 · function

```
void google::protobuf::Any::operator delete(Any * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Any))
```

<a id="sym-1879849"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Any::Any(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879850"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 88 · function

```
google::protobuf::Any::Any(const Any & from)
```

AST · строки 88–88

```
88 Инициализирует — : Any(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1879851"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 89 · function

```
google::protobuf::Any::Any(Any && from)
```

AST · строки 89–90

```
90 Инициализирует — : Any(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1879852"></a>

## google::protobuf::Any::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 91 · function

```
Any & google::protobuf::Any::operator =(const Any & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1879853"></a>

## google::protobuf::Any::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 95 · function

```
Any & google::protobuf::Any::operator =(Any && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1879854"></a>

## google::protobuf::Any::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Any::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1879855"></a>

## google::protobuf::Any::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Any::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1879856"></a>

## google::protobuf::Any::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Any::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1879857"></a>

## google::protobuf::Any::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Any::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1879858"></a>

## google::protobuf::Any::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Any::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1879859"></a>

## google::protobuf::Any::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 123 · function

```
const Any & google::protobuf::Any::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const Any*>( &_Any_default_instance_)
```

<a id="sym-1879860"></a>

## google::protobuf::Any::PackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 131 · function

```
bool google::protobuf::Any::PackFrom(const::google::protobuf::Message & message)
```

AST · строки 131–135

```
132 Вызывает ABSL_DCHECK_NE(&message, this)
133 Возвращает ::google::protobuf::internal::InternalPackFrom(message, mutable_type_url(), _internal_mutable_value())
```

<a id="sym-1879861"></a>

## google::protobuf::Any::PackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 136 · function

```
bool google::protobuf::Any::PackFrom(const::google::protobuf::Message & message,::absl::string_view type_url_prefix)
```

AST · строки 136–142

```
138 Вызывает ABSL_DCHECK_NE(&message, this)
139 Возвращает ::google::protobuf::internal::InternalPackFrom(message, type_url_prefix, mutable_type_url(), _internal_mutable_value())
```

<a id="sym-1879862"></a>

## google::protobuf::Any::UnpackTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 143 · function

```
bool google::protobuf::Any::UnpackTo(::google::protobuf::Message * PROTOBUF_NONNULL message) const
```

AST · строки 143–146

```
144 Возвращает ::google::protobuf::internal::InternalUnpackTo(_internal_type_url(), _internal_value(), message)
```

<a id="sym-1879863"></a>

## google::protobuf::Any::GetAnyFieldDescriptors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 147 · prototype

```
bool google::protobuf::Any::GetAnyFieldDescriptors(const::google::protobuf::Message & message,const::google::protobuf::FieldDescriptor * PROTOBUF_NULLABLE * PROTOBUF_NONNULL type_url_field,const::google::protobuf::FieldDescriptor * PROTOBUF_NULLABLE * PROTOBUF_NONNULL value_field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879864"></a>

## google::protobuf::Any::PackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 157 · function

```
bool google::protobuf::Any::PackFrom(const T & message)
```

AST · строки 157–160

```
158 Возвращает ::google::protobuf::internal::InternalPackFrom<T>( message, mutable_type_url(), _internal_mutable_value())
```

<a id="sym-1879865"></a>

## google::protobuf::Any::PackFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 165 · function

```
bool google::protobuf::Any::PackFrom(const T & message,::absl::string_view type_url_prefix)
```

AST · строки 165–170

```
167 Возвращает ::google::protobuf::internal::InternalPackFrom<T>( message, type_url_prefix, mutable_type_url(), _internal_mutable_value())
```

<a id="sym-1879866"></a>

## google::protobuf::Any::UnpackTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 175 · function

```
bool google::protobuf::Any::UnpackTo(T * PROTOBUF_NONNULL message) const
```

Границы Ctags · строки 175–178

```
176 Возвращает ::google::protobuf::internal::InternalUnpackTo<T>( _internal_type_url(), _internal_value(), message)
```

<a id="sym-1879867"></a>

## google::protobuf::Any::Is

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 181 · function

```
bool google::protobuf::Any::Is() const
```

AST · строки 181–183

```
182 Возвращает ::google::protobuf::internal::InternalIs<T>(_internal_type_url())
```

<a id="sym-1879868"></a>

## google::protobuf::Any::ParseAnyTypeUrl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 184 · prototype

```
bool google::protobuf::Any::ParseAnyTypeUrl(::absl::string_view type_url,std::string * PROTOBUF_NONNULL full_type_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879869"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 187 · function

```
void google::protobuf::swap(Any & a,Any & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 187–187

```
187 Вызывает a.Swap(&b)
```

<a id="sym-1879870"></a>

## google::protobuf::Any::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 188 · function

```
void google::protobuf::Any::Swap(Any * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 188–195

```
189 Если (other == this)
189   Завершает вызов без значения
190 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
191   Вызывает InternalSwap(other)
192 Иначе
193   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1879871"></a>

## google::protobuf::Any::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 196 · function

```
void google::protobuf::Any::UnsafeArenaSwap(Any * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 196–200

```
197 Если (other == this)
197   Завершает вызов без значения
198 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
199 Вызывает InternalSwap(other)
```

<a id="sym-1879872"></a>

## google::protobuf::Any::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 204 · function

```
Any * PROTOBUF_NONNULL google::protobuf::Any::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 204–206

```
205 Возвращает ::google::protobuf::Message::DefaultConstruct<Any>(arena)
```

<a id="sym-1879873"></a>

## google::protobuf::Any::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 208 · prototype

```
void google::protobuf::Any::CopyFrom(const Any & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1880.md#sym-1879852) · [строка 100](symbols-1880.md#sym-1879853)

<a id="sym-1879874"></a>

## google::protobuf::Any::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 210 · function

```
void google::protobuf::Any::MergeFrom(const Any & from)
```

Передаёт управление Any::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает Any::MergeImpl(*this, from)
```

<a id="sym-1879875"></a>

## google::protobuf::Any::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 213 · prototype

```
void google::protobuf::Any::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879876"></a>

## google::protobuf::Any::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 217 · function

```
bool google::protobuf::Any::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–219

```
218 Возвращает true
```

<a id="sym-1879877"></a>

## google::protobuf::Any::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 220 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Any::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879878"></a>

## google::protobuf::Any::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 223 · prototype

```
::size_t google::protobuf::Any::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879879"></a>

## google::protobuf::Any::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 224 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Any::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879880"></a>

## google::protobuf::Any::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 229 · function

```
::size_t google::protobuf::Any::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает ByteSizeLong(*this)
```

<a id="sym-1879881"></a>

## google::protobuf::Any::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 230 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Any::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–234

```
233 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1879882"></a>

## google::protobuf::Any::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 236 · prototype

```
::size_t google::protobuf::Any::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879880)

<a id="sym-1879883"></a>

## google::protobuf::Any::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 237 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Any::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879881)

<a id="sym-1879884"></a>

## google::protobuf::Any::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 241 · function

```
int google::protobuf::Any::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1879885"></a>

## google::protobuf::Any::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 244 · prototype

```
void google::protobuf::Any::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879886"></a>

## google::protobuf::Any::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 245 · prototype

```
void google::protobuf::Any::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1880.md#sym-1879848)

<a id="sym-1879887"></a>

## google::protobuf::Any::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 246 · prototype

```
void google::protobuf::Any::InternalSwap(Any * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1880.md#sym-1879853) · [строка 191](symbols-1880.md#sym-1879870) · [строка 199](symbols-1880.md#sym-1879871)

<a id="sym-1879888"></a>

## google::protobuf::Any::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 250 · function

```
::absl::string_view google::protobuf::Any::FullMessageName()
```

AST · строки 250–250

```
250 Возвращает "google.protobuf.Any"
```

<a id="sym-1879889"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 253 · prototype

```
google::protobuf::Any::Any(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879890"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 254 · prototype

```
google::protobuf::Any::Any(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Any & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879891"></a>

## google::protobuf::Any::Any

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 255 · function

```
google::protobuf::Any::Any(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Any && from)
```

Границы Ctags · строки 255–259

```
258 Записывает в *this значение ::std::move(from)
```

<a id="sym-1879892"></a>

## google::protobuf::Any::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 260 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Any::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879893"></a>

## google::protobuf::Any::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 261 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Any::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879894"></a>

## google::protobuf::Any::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 264 · prototype

```
auto google::protobuf::Any::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879895"></a>

## google::protobuf::Any::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 267 · prototype

```
auto google::protobuf::Any::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879896"></a>

## google::protobuf::Any::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 269 · prototype

```
::google::protobuf::Metadata google::protobuf::Any::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879897"></a>

## google::protobuf::Any::clear_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 278 · prototype

```
void google::protobuf::Any::clear_type_url()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879918)

Комментарий исходника

```
string type_url = 1;
```

<a id="sym-1879898"></a>

## google::protobuf::Any::type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 279 · prototype

```
const std::string & google::protobuf::Any::type_url() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879919)

<a id="sym-1879899"></a>

## google::protobuf::Any::set_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 281 · prototype

```
void google::protobuf::Any::set_type_url(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879900"></a>

## google::protobuf::Any::mutable_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 282 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::mutable_type_url()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879921)

<a id="sym-1879901"></a>

## google::protobuf::Any::release_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 283 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Any::release_type_url()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879925)

<a id="sym-1879902"></a>

## google::protobuf::Any::set_allocated_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 284 · prototype

```
void google::protobuf::Any::set_allocated_type_url(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1880.md#sym-1879926)

<a id="sym-1879903"></a>

## google::protobuf::Any::_internal_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 287 · prototype

```
const std::string & google::protobuf::Any::_internal_type_url() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879922)

<a id="sym-1879904"></a>

## google::protobuf::Any::_internal_set_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 288 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Any::_internal_set_type_url(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879905"></a>

## google::protobuf::Any::_internal_mutable_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 289 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::_internal_mutable_type_url()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879924)

<a id="sym-1879906"></a>

## google::protobuf::Any::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 293 · prototype

```
void google::protobuf::Any::clear_value()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879927)

Комментарий исходника

```
bytes value = 2;
```

<a id="sym-1879907"></a>

## google::protobuf::Any::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 294 · prototype

```
const std::string & google::protobuf::Any::value() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879928)

<a id="sym-1879908"></a>

## google::protobuf::Any::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 296 · prototype

```
void google::protobuf::Any::set_value(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879909"></a>

## google::protobuf::Any::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 297 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::mutable_value()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879930)

<a id="sym-1879910"></a>

## google::protobuf::Any::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 298 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Any::release_value()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879934)

<a id="sym-1879911"></a>

## google::protobuf::Any::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 299 · prototype

```
void google::protobuf::Any::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1880.md#sym-1879935)

<a id="sym-1879912"></a>

## google::protobuf::Any::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 302 · prototype

```
const std::string & google::protobuf::Any::_internal_value() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879931)

<a id="sym-1879913"></a>

## google::protobuf::Any::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 303 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Any::_internal_set_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879914"></a>

## google::protobuf::Any::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 304 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::_internal_mutable_value()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879933)

<a id="sym-1879915"></a>

## google::protobuf::Any::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 323 · prototype

```
google::protobuf::Any::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879916"></a>

## google::protobuf::Any::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 324 · prototype

```
google::protobuf::Any::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879917"></a>

## google::protobuf::Any::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 327 · prototype

```
google::protobuf::Any::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Any & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879918"></a>

## google::protobuf::Any::clear_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 360 · function

```
void google::protobuf::Any::clear_type_url()
```

AST · строки 360–364

```
361 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
362 Вызывает _impl_.type_url_.ClearToEmpty()
363 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1879919"></a>

## google::protobuf::Any::type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 365 · function

```
const std::string & google::protobuf::Any::type_url() const
```

Возвращает результат _internal_type_url без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 365–369

```
368 Возвращает _internal_type_url()
```

<a id="sym-1879920"></a>

## google::protobuf::Any::set_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 371 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Any::set_type_url(Arg_ && arg,Args_...args)
```

AST · строки 371–376

```
372 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
373 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
374 Вызывает _impl_.type_url_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1879921"></a>

## google::protobuf::Any::mutable_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 377 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::mutable_type_url()
```

AST · строки 377–382

```
379 Объявляет — std::string* _s = _internal_mutable_type_url();
381 Возвращает _s
```

<a id="sym-1879922"></a>

## google::protobuf::Any::_internal_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 383 · function

```
const std::string & google::protobuf::Any::_internal_type_url() const
```

Границы Ctags · строки 383–386

```
384 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
385 Возвращает _impl_.type_url_.Get()
```

<a id="sym-1879923"></a>

## google::protobuf::Any::_internal_set_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 387 · function

```
void google::protobuf::Any::_internal_set_type_url(const std::string & value)
```

AST · строки 387–391

```
388 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
389 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
390 Вызывает _impl_.type_url_.Set(value, GetArena())
```

<a id="sym-1879924"></a>

## google::protobuf::Any::_internal_mutable_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 392 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::_internal_mutable_type_url()
```

AST · строки 392–396

```
393 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
394 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
395 Возвращает _impl_.type_url_.Mutable( GetArena())
```

<a id="sym-1879925"></a>

## google::protobuf::Any::release_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 397 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Any::release_type_url()
```

AST · строки 397–409

```
398 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
400 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
401   Возвращает nullptr
403 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
404 Объявляет — auto* released = _impl_.type_url_.Release();
405 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
406   Вызывает _impl_.type_url_.Set("", GetArena())
408 Возвращает released
```

<a id="sym-1879926"></a>

## google::protobuf::Any::set_allocated_type_url

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 410 · function

```
void google::protobuf::Any::set_allocated_type_url(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 410–422

```
411 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
412 Если (value != nullptr)
413   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
414 Иначе
415   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
417 Вызывает _impl_.type_url_.SetAllocated(value, GetArena())
418 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.type_url_.IsDefault())
419   Вызывает _impl_.type_url_.Set("", GetArena())
```

<a id="sym-1879927"></a>

## google::protobuf::Any::clear_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 425 · function

```
void google::protobuf::Any::clear_value()
```

AST · строки 425–429

```
426 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
427 Вызывает _impl_.value_.ClearToEmpty()
428 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1879928"></a>

## google::protobuf::Any::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 430 · function

```
const std::string & google::protobuf::Any::value() const
```

Возвращает результат _internal_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 430–434

```
433 Возвращает _internal_value()
```

<a id="sym-1879929"></a>

## google::protobuf::Any::set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 436 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Any::set_value(Arg_ && arg,Args_...args)
```

AST · строки 436–441

```
437 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
438 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
439 Вызывает _impl_.value_.SetBytes(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1879930"></a>

## google::protobuf::Any::mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 442 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::mutable_value()
```

AST · строки 442–447

```
444 Объявляет — std::string* _s = _internal_mutable_value();
446 Возвращает _s
```

<a id="sym-1879931"></a>

## google::protobuf::Any::_internal_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 448 · function

```
const std::string & google::protobuf::Any::_internal_value() const
```

Границы Ctags · строки 448–451

```
449 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
450 Возвращает _impl_.value_.Get()
```

<a id="sym-1879932"></a>

## google::protobuf::Any::_internal_set_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 452 · function

```
void google::protobuf::Any::_internal_set_value(const std::string & value)
```

AST · строки 452–456

```
453 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
454 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
455 Вызывает _impl_.value_.Set(value, GetArena())
```

<a id="sym-1879933"></a>

## google::protobuf::Any::_internal_mutable_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 457 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Any::_internal_mutable_value()
```

AST · строки 457–461

```
458 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
459 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
460 Возвращает _impl_.value_.Mutable( GetArena())
```

<a id="sym-1879934"></a>

## google::protobuf::Any::release_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 462 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Any::release_value()
```

AST · строки 462–474

```
463 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
465 Если ((_impl_._has_bits_[0] & 0x00000002u) == 0)
466   Возвращает nullptr
468 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
469 Объявляет — auto* released = _impl_.value_.Release();
470 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
471   Вызывает _impl_.value_.Set("", GetArena())
473 Возвращает released
```

<a id="sym-1879935"></a>

## google::protobuf::Any::set_allocated_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/any.pb.h, строка 475 · function

```
void google::protobuf::Any::set_allocated_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 475–487

```
476 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
477 Если (value != nullptr)
478   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
479 Иначе
480   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
482 Вызывает _impl_.value_.SetAllocated(value, GetArena())
483 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.value_.IsDefault())
484   Вызывает _impl_.value_.Set("", GetArena())
```

<a id="sym-1879936"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 45 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1879937"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 85 · function

```
google::protobuf::Mixin::Mixin()
```

AST · строки 85–85

```
85 Инициализирует — : Mixin(nullptr)
85 Пустое тело функции.
```

<a id="sym-1879938"></a>

## google::protobuf::Mixin::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 89 · function

```
void google::protobuf::Mixin::operator delete(Mixin * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 89–92

```
90 Вызывает SharedDtor(*msg)
91 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Mixin))
```

<a id="sym-1879939"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 96 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Mixin::Mixin(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879940"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 98 · function

```
google::protobuf::Mixin::Mixin(const Mixin & from)
```

AST · строки 98–98

```
98 Инициализирует — : Mixin(nullptr, from)
98 Пустое тело функции.
```

<a id="sym-1879941"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 99 · function

```
google::protobuf::Mixin::Mixin(Mixin && from)
```

AST · строки 99–100

```
100 Инициализирует — : Mixin(nullptr, std::move(from))
100 Пустое тело функции.
```

<a id="sym-1879942"></a>

## google::protobuf::Mixin::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 101 · function

```
Mixin & google::protobuf::Mixin::operator =(const Mixin & from)
```

Границы Ctags · строки 101–104

```
102 Вызывает CopyFrom(from)
103 Возвращает *this
```

<a id="sym-1879943"></a>

## google::protobuf::Mixin::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 105 · function

```
Mixin & google::protobuf::Mixin::operator =(Mixin && from)
```

Границы Ctags · строки 105–113

```
106 Если (this == &from)
106   Возвращает *this
107 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
108   Вызывает InternalSwap(&from)
109 Иначе
110   Вызывает CopyFrom(from)
112 Возвращает *this
```

<a id="sym-1879944"></a>

## google::protobuf::Mixin::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 115 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Mixin::unknown_fields() const
```

Границы Ctags · строки 115–118

```
117 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1879945"></a>

## google::protobuf::Mixin::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 119 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Mixin::mutable_unknown_fields()
```

AST · строки 119–122

```
121 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1879946"></a>

## google::protobuf::Mixin::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 124 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Mixin::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает GetDescriptor()
```

<a id="sym-1879947"></a>

## google::protobuf::Mixin::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 127 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Mixin::GetDescriptor()
```

AST · строки 127–129

```
128 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1879948"></a>

## google::protobuf::Mixin::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 130 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Mixin::GetReflection()
```

AST · строки 130–132

```
131 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1879949"></a>

## google::protobuf::Mixin::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 133 · function

```
const Mixin & google::protobuf::Mixin::default_instance()
```

Границы Ctags · строки 133–136

```
134 Возвращает *reinterpret_cast<const Mixin*>( &_Mixin_default_instance_)
```

<a id="sym-1879950"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 138 · function

```
void google::protobuf::swap(Mixin & a,Mixin & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает a.Swap(&b)
```

<a id="sym-1879951"></a>

## google::protobuf::Mixin::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 139 · function

```
void google::protobuf::Mixin::Swap(Mixin * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 139–146

```
140 Если (other == this)
140   Завершает вызов без значения
141 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
142   Вызывает InternalSwap(other)
143 Иначе
144   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1879952"></a>

## google::protobuf::Mixin::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 147 · function

```
void google::protobuf::Mixin::UnsafeArenaSwap(Mixin * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 147–151

```
148 Если (other == this)
148   Завершает вызов без значения
149 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
150 Вызывает InternalSwap(other)
```

<a id="sym-1879953"></a>

## google::protobuf::Mixin::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 155 · function

```
Mixin * PROTOBUF_NONNULL google::protobuf::Mixin::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 155–157

```
156 Возвращает ::google::protobuf::Message::DefaultConstruct<Mixin>(arena)
```

<a id="sym-1879954"></a>

## google::protobuf::Mixin::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 159 · prototype

```
void google::protobuf::Mixin::CopyFrom(const Mixin & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 102](symbols-1880.md#sym-1879942) · [строка 110](symbols-1880.md#sym-1879943)

<a id="sym-1879955"></a>

## google::protobuf::Mixin::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 161 · function

```
void google::protobuf::Mixin::MergeFrom(const Mixin & from)
```

Передаёт управление Mixin::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 161–161

```
161 Вызывает Mixin::MergeImpl(*this, from)
```

<a id="sym-1879956"></a>

## google::protobuf::Mixin::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 164 · prototype

```
void google::protobuf::Mixin::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879957"></a>

## google::protobuf::Mixin::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 168 · function

```
bool google::protobuf::Mixin::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 168–170

```
169 Возвращает true
```

<a id="sym-1879958"></a>

## google::protobuf::Mixin::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 171 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Mixin::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879959"></a>

## google::protobuf::Mixin::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 174 · prototype

```
::size_t google::protobuf::Mixin::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879960"></a>

## google::protobuf::Mixin::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 175 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Mixin::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879961"></a>

## google::protobuf::Mixin::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 180 · function

```
::size_t google::protobuf::Mixin::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает ByteSizeLong(*this)
```

<a id="sym-1879962"></a>

## google::protobuf::Mixin::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 181 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Mixin::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–185

```
184 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1879963"></a>

## google::protobuf::Mixin::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 187 · prototype

```
::size_t google::protobuf::Mixin::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879961)

<a id="sym-1879964"></a>

## google::protobuf::Mixin::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 188 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Mixin::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1880.md#sym-1879962)

<a id="sym-1879965"></a>

## google::protobuf::Mixin::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 192 · function

```
int google::protobuf::Mixin::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1879966"></a>

## google::protobuf::Mixin::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 195 · prototype

```
void google::protobuf::Mixin::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879967"></a>

## google::protobuf::Mixin::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 196 · prototype

```
void google::protobuf::Mixin::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 90](symbols-1880.md#sym-1879938)

<a id="sym-1879968"></a>

## google::protobuf::Mixin::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 197 · prototype

```
void google::protobuf::Mixin::InternalSwap(Mixin * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 108](symbols-1880.md#sym-1879943) · [строка 142](symbols-1880.md#sym-1879951) · [строка 150](symbols-1880.md#sym-1879952)

<a id="sym-1879969"></a>

## google::protobuf::Mixin::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 201 · function

```
::absl::string_view google::protobuf::Mixin::FullMessageName()
```

AST · строки 201–201

```
201 Возвращает "google.protobuf.Mixin"
```

<a id="sym-1879970"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 204 · prototype

```
google::protobuf::Mixin::Mixin(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879971"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 205 · prototype

```
google::protobuf::Mixin::Mixin(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Mixin & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879972"></a>

## google::protobuf::Mixin::Mixin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 206 · function

```
google::protobuf::Mixin::Mixin(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Mixin && from)
```

Границы Ctags · строки 206–210

```
209 Записывает в *this значение ::std::move(from)
```

<a id="sym-1879973"></a>

## google::protobuf::Mixin::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 211 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Mixin::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879974"></a>

## google::protobuf::Mixin::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 212 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Mixin::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879975"></a>

## google::protobuf::Mixin::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 215 · prototype

```
auto google::protobuf::Mixin::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879976"></a>

## google::protobuf::Mixin::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 218 · prototype

```
auto google::protobuf::Mixin::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1879977"></a>

## google::protobuf::Mixin::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 220 · prototype

```
::google::protobuf::Metadata google::protobuf::Mixin::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1879978"></a>

## google::protobuf::Mixin::clear_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 229 · prototype

```
void google::protobuf::Mixin::clear_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880314)

Комментарий исходника

```
string name = 1;
```

<a id="sym-1879979"></a>

## google::protobuf::Mixin::name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 230 · prototype

```
const std::string & google::protobuf::Mixin::name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880315)

<a id="sym-1879980"></a>

## google::protobuf::Mixin::set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 232 · prototype

```
void google::protobuf::Mixin::set_name(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879981"></a>

## google::protobuf::Mixin::mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 233 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880317)

<a id="sym-1879982"></a>

## google::protobuf::Mixin::release_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 234 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Mixin::release_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880321)

<a id="sym-1879983"></a>

## google::protobuf::Mixin::set_allocated_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 235 · prototype

```
void google::protobuf::Mixin::set_allocated_name(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880322)

<a id="sym-1879984"></a>

## google::protobuf::Mixin::_internal_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 238 · prototype

```
const std::string & google::protobuf::Mixin::_internal_name() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880318)

<a id="sym-1879985"></a>

## google::protobuf::Mixin::_internal_set_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 239 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Mixin::_internal_set_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879986"></a>

## google::protobuf::Mixin::_internal_mutable_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 240 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::_internal_mutable_name()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880320)

<a id="sym-1879987"></a>

## google::protobuf::Mixin::clear_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 244 · prototype

```
void google::protobuf::Mixin::clear_root()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880323)

Комментарий исходника

```
string root = 2;
```

<a id="sym-1879988"></a>

## google::protobuf::Mixin::root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 245 · prototype

```
const std::string & google::protobuf::Mixin::root() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880324)

<a id="sym-1879989"></a>

## google::protobuf::Mixin::set_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 247 · prototype

```
void google::protobuf::Mixin::set_root(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879990"></a>

## google::protobuf::Mixin::mutable_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 248 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::mutable_root()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880326)

<a id="sym-1879991"></a>

## google::protobuf::Mixin::release_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 249 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Mixin::release_root()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880330)

<a id="sym-1879992"></a>

## google::protobuf::Mixin::set_allocated_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 250 · prototype

```
void google::protobuf::Mixin::set_allocated_root(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1881.md#sym-1880331)

<a id="sym-1879993"></a>

## google::protobuf::Mixin::_internal_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 253 · prototype

```
const std::string & google::protobuf::Mixin::_internal_root() const
```

[Разбор связанной реализации](symbols-1881.md#sym-1880327)

<a id="sym-1879994"></a>

## google::protobuf::Mixin::_internal_set_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 254 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Mixin::_internal_set_root(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879995"></a>

## google::protobuf::Mixin::_internal_mutable_root

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 255 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Mixin::_internal_mutable_root()
```

[Разбор связанной реализации](symbols-1881.md#sym-1880329)

<a id="sym-1879996"></a>

## google::protobuf::Mixin::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 274 · prototype

```
google::protobuf::Mixin::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879997"></a>

## google::protobuf::Mixin::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 275 · prototype

```
google::protobuf::Mixin::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879998"></a>

## google::protobuf::Mixin::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 278 · prototype

```
google::protobuf::Mixin::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Mixin & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1879999"></a>

## google::protobuf::Method::Method

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 298 · function

```
google::protobuf::Method::Method()
```

AST · строки 298–298

```
298 Инициализирует — : Method(nullptr)
298 Пустое тело функции.
```

<a id="sym-1880000"></a>

## google::protobuf::Method::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/api.pb.h, строка 302 · function

```
void google::protobuf::Method::operator delete(Method * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 302–305

```
303 Вызывает SharedDtor(*msg)
304 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Method))
```

