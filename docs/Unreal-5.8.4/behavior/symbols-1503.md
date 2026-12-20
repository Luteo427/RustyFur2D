# Записи 1502001–1503000

[По модулям](README.md) · [Предыдущий том](symbols-1502.md) · [Следующий том](symbols-1504.md)

<a id="sym-1502001"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::~FIOManagerBSDSocketSelectImpl

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 20 · prototype

```
UE::EventLoop::FIOManagerBSDSocketSelectImpl::~FIOManagerBSDSocketSelectImpl()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502002"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Init

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 21 · prototype

```
bool UE::EventLoop::FIOManagerBSDSocketSelectImpl::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502011)

<a id="sym-1502003"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Shutdown

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 22 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502012)

<a id="sym-1502004"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Notify

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 23 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Notify()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502013)

<a id="sym-1502005"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Poll

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 24 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Poll(FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502014)

<a id="sym-1502006"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollInternal

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 26 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollInternal(FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502015)

<a id="sym-1502007"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::GetIOAccess

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 28 · function

```
FIOAccessBSDSocket & UE::EventLoop::FIOManagerBSDSocketSelectImpl::GetIOAccess()
```

Границы Ctags · строки 28–31

```
30 Возвращает IOAccess
```

<a id="sym-1502008"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::RebuildSelectData

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 46 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::RebuildSelectData(FSelectData & SelectData) const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502016)

<a id="sym-1502009"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollSelectData

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 47 · prototype

```
int32 UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollSelectData(const FSelectData & SelectData,FSelectData & OutSignaledData,FTimespan WaitTime) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1502010"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::FIOManagerBSDSocketSelectImpl

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 61 · function

```
UE::EventLoop::FIOManagerBSDSocketSelectImpl::FIOManagerBSDSocketSelectImpl(IEventLoop & InEventLoop)
```

AST · строки 61–66

```
62 Инициализирует — : EventLoop(InEventLoop) , IOAccess(IORequestStorage) , bAsyncSignal(false)
65 Пустое тело функции.
```

<a id="sym-1502011"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Init

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 68 · function

```
bool UE::EventLoop::FIOManagerBSDSocketSelectImpl::Init()
```

AST · строки 68–72

```
70 Вызывает IORequestStorage.Init()
71 Возвращает true
```

<a id="sym-1502012"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Shutdown

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 74 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Shutdown()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1502013"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Notify

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 78 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Notify()
```

Выполняет присваивание bAsyncSignal из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в bAsyncSignal значение true
```

<a id="sym-1502014"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::Poll

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 83 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::Poll(FTimespan WaitTime)
```

AST · строки 83–116

```
85 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_Poll)
91 Объявляет — const FTimespan MaxIterationWaitTime = FTimespan::FromMilliseconds(10);
92 Объявляет — FTimespan AccumulatedWaitTime;
95 Если (bAsyncSignal)
97   Записывает в WaitTime значение FTimespan::Zero()
101 Цикл — for (int32 Index = 0; Index == 0 || AccumulatedWaitTime < WaitTime; ++Index)
103   Объявляет — FTimespan CurrentWaitTime = FMath::Min(WaitTime - AccumulatedWaitTime, MaxIterationWaitTime);
104   Вызывает PollInternal(CurrentWaitTime)
106   Если (bAsyncSignal)
108     Выходит из ближайшего цикла или switch — break;
111   Обновляет AccumulatedWaitTime операцией += с MaxIterationWaitTime
115 Записывает в bAsyncSignal значение false
```

<a id="sym-1502015"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollInternal

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 118 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollInternal(FTimespan WaitTime)
```

AST · строки 118–220

```
120 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_PollInternal)
123 Объявляет — FInternalHandleArryType AddedHandles;
124 Объявляет — FInternalHandleArryType RemovedHandles;
125 Объявляет — uint32 NumChanges = IORequestStorage.Update(&AddedHandles, &RemovedHandles);
128 Перебор — for (FInternalHandle RemovedHandle : RemovedHandles)
130   Объявляет — SOCKET RemovedSocket;
131   Если (SocketInternalHandleIndex.RemoveAndCopyValue(RemovedHandle, RemovedSocket))
133     Вызывает UE_LOGF(LogEventLoop, VeryVerbose, "[FIOManagerBSDSocketSelectImpl::PollInternal] Request removed: Socket: %p, Handle: %ls", reinterpret_cast<void*>(RemovedSocket), *RemovedHandle.ToString())
134     Вызывает SocketIndex.Remove(RemovedSocket)
138 Перебор — for (FInternalHandle AddedHandle : AddedHandles)
141   Если (FIORequestBSDSocket* NewRequest = IORequestStorage.Find(AddedHandle))
144     Если (SocketIndex.Num() >= FD_SETSIZE)
146       Вызывает UE_LOGF(LogEventLoop, Verbose, "[FIOManagerBSDSocketSelectImpl::PollInternal] Request failed: Socket: %p, Reason: %ls", reinterpret_cast<void*>(NewRequest->Socket), *LexToString(ESocketIoRequestStatus::NoResources))
147       Вызывает NewRequest->Callback(NewRequest->Socket, ESocketIoRequestStatus::NoResources, EIOFlags::None)
148       Вызывает IORequestStorage.Remove(AddedHandle)
149       Переходит к следующей итерации — continue;
153     Если (SocketIndex.Contains(NewRequest->Socket))
155       Вызывает UE_LOGF(LogEventLoop, Verbose, "[FIOManagerBSDSocketSelectImpl::PollInternal] Request failed: Socket: %p, Reason: %ls", reinterpret_cast<void*>(NewRequest->Socket), *LexToString(ESocketIoRequestStatus::Invalid))
156       Вызывает NewRequest->Callback(NewRequest->Socket, ESocketIoRequestStatus::Invalid, EIOFlags::None)
157       Вызывает IORequestStorage.Remove(AddedHandle)
158       Переходит к следующей итерации — continue;
161     Вызывает UE_LOGF(LogEventLoop, VeryVerbose, "[FIOManagerBSDSocketSelectImpl::PollInternal] Request added: Socket: %p, Handle: %ls, Flags: 0x%08X", reinterpret_cast<void*>(NewRequest->Socket), *AddedHandle.ToString(), uint32{EnumToUnderlyingType(NewRequest->Flags)})
163     Вызывает SocketInternalHandleIndex.Add(AddedHandle, NewRequest->Socket)
164     Вызывает SocketIndex.Add(NewRequest->Socket, AddedHandle)
169 Если (NumChanges > 0)
171   Вызывает RebuildSelectData(SelectData)
175 Если (IORequestStorage.IsEmpty())
177   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_PollInternal_IdleSleep)
178   Вызывает FPlatformProcess::SleepNoStats(WaitTime.GetTotalSeconds())
179   Завершает вызов без значения
183 Объявляет — FSelectData SignaledSelectData;
184 Объявляет — int32 SelectStatus = PollSelectData(SelectData, SignaledSelectData, WaitTime);
187 Если (SelectStatus > 0)
189   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_PollInternal_HandleIOState)
192   Перебор — for (TPair<FInternalHandle, FIORequestBSDSocket&>& IORequestEntry : IORequestStorage)
194     Объявляет — FIORequestBSDSocket& IORequest = IORequestEntry.Value;
195     Объявляет — EIOFlags SignaledFlags = EIOFlags::None;
197     Если (EnumHasAnyFlags(IORequest.Flags, EIOFlags::Read) && FD_ISSET(IORequest.Socket, &SignaledSelectData.SocketReadSet))
199       Обновляет SignaledFlags операцией |= с EIOFlags::Read
202     Если (EnumHasAnyFlags(IORequest.Flags, EIOFlags::Write) && (FD_ISSET(IORequest.Socket, &SignaledSelectData.SocketWriteSet) || FD_ISSET(IORequest.Socket, &SignaledSelectData.SocketExceptionSet)))
205       Обновляет SignaledFlags операцией |= с EIOFlags::Write
208     Если (SignaledFlags != EIOFlags::None)
211       Вызывает UE_LOGF(LogEventLoop, VeryVerbose, "[FIOManagerBSDSocketSelectImpl::PollInternal] Request signaled: Socket: %p, Handle: %ls, Flags: 0x%08X", reinterpret_cast<void*>(IORequest.Socket), *IORequestEntry.Key.ToString(), uint32{EnumToUnderlyingType(SignaledFlags)})
212       Вызывает IORequest.Callback(IORequest.Socket, ESocketIoRequestStatus::Ok, SignaledFlags)
216 Иначе
216   Если (SelectStatus < 0)
218     Вызывает UE_LOGF(LogEventLoop, Fatal, "[FIOManagerBSDSocketSelectImpl::PollInternal] Select error: %ls", *GetLastErrorString())
```

<a id="sym-1502016"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::RebuildSelectData

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 222 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelectImpl::RebuildSelectData(FSelectData & OutSelectData) const
```

AST · строки 222–255

```
224 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_RebuildSelectData)
225 Вызывает FD_ZERO(&OutSelectData.SocketReadSet)
226 Вызывает FD_ZERO(&OutSelectData.SocketWriteSet)
227 Вызывает FD_ZERO(&OutSelectData.SocketExceptionSet)
228 Записывает в OutSelectData.MaxFd значение INVALID_SOCKET
230 Перебор — for (const TPair<SOCKET, FInternalHandle>& IndexEntry : SocketIndex)
232   Если (const FIORequestBSDSocket* IORequest = IORequestStorage.Find(IndexEntry.Value))
234     Если (OutSelectData.MaxFd == INVALID_SOCKET)
236       Записывает в OutSelectData.MaxFd значение IORequest->Socket
238     Иначе
240       Записывает в OutSelectData.MaxFd значение FMath::Max(SelectData.MaxFd, IORequest->Socket)
243     Если (EnumHasAnyFlags(IORequest->Flags, EIOFlags::Read))
245       Вызывает FD_SET(IORequest->Socket, &OutSelectData.SocketReadSet)
248     Если (EnumHasAnyFlags(IORequest->Flags, EIOFlags::Write))
250       Вызывает FD_SET(IORequest->Socket, &OutSelectData.SocketWriteSet)
251       Вызывает FD_SET(IORequest->Socket, &OutSelectData.SocketExceptionSet)
```

<a id="sym-1502017"></a>

## UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollSelectData

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 257 · function

```
int32 UE::EventLoop::FIOManagerBSDSocketSelectImpl::PollSelectData(const FSelectData & InSelectData,FIOManagerBSDSocketSelectImpl::FSelectData & OutSignaledData,FTimespan WaitTime) const
```

AST · строки 257–273

```
259 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_FIOManagerBSDSocketSelectImpl_PollSelectData)
262 Записывает в OutSignaledData значение InSelectData
265 Объявляет — timeval Time;
266 Записывает в Time.tv_sec значение (int32)WaitTime.GetTotalSeconds()
267 Записывает в Time.tv_usec значение WaitTime.GetFractionMicro()
269 Объявляет — timeval* TimePointer = WaitTime.GetTicks() >= 0 ? &Time : nullptr;
272 Возвращает select(IntCastChecked<int>(OutSignaledData.MaxFd + 1), &OutSignaledData.SocketReadSet, &OutSignaledData.SocketWriteSet, &OutSignaledData.SocketExceptionSet, TimePointer)
```

<a id="sym-1502018"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::FIOManagerBSDSocketSelect

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 279 · function

```
UE::EventLoop::FIOManagerBSDSocketSelect::FIOManagerBSDSocketSelect(IEventLoop & EventLoop,FParams &&)
```

AST · строки 279–282

```
280 Инициализирует — : Impl(MakeShared<FIOManagerBSDSocketSelectImpl>(EventLoop))
281 Пустое тело функции.
```

<a id="sym-1502019"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Init

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 284 · function

```
bool UE::EventLoop::FIOManagerBSDSocketSelect::Init()
```

Возвращает результат Impl->Init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает Impl->Init()
```

<a id="sym-1502020"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Shutdown

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 289 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Shutdown()
```

Передаёт управление Impl->Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 289–292

```
291 Вызывает Impl->Shutdown()
```

<a id="sym-1502021"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Notify

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 294 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Notify()
```

Передаёт управление Impl->Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 294–297

```
296 Вызывает Impl->Notify()
```

<a id="sym-1502022"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Poll

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 299 · function

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Poll(FTimespan WaitTime)
```

Передаёт управление Impl->Poll с аргументами WaitTime. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает Impl->Poll(WaitTime)
```

<a id="sym-1502023"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::GetIOAccess

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.cpp, строка 304 · function

```
FIOManagerBSDSocketSelect::FIOAccess & UE::EventLoop::FIOManagerBSDSocketSelect::GetIOAccess()
```

Возвращает результат Impl->GetIOAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 304–307

```
306 Возвращает Impl->GetIOAccess()
```

<a id="sym-1502024"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Init

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 24 · function

```
bool UE::EventLoop::FEventLoopNotifierEventFd::Init()
```

AST · строки 24–28

```
26 Записывает в FileDescriptorRead значение eventfd(0, EFD_NONBLOCK)
27 Возвращает FileDescriptorRead != INVALID_SOCKET
```

<a id="sym-1502025"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Shutdown

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 30 · function

```
void UE::EventLoop::FEventLoopNotifierEventFd::Shutdown()
```

AST · строки 30–46

```
34 Ветка препроцессора — #if PLATFORM_WRITES_ARE_SLOW
35   Цикл с условием — while (bNotified)
37     Вызывает FPlatformProcess::Yield()
41 Если (FileDescriptorRead != INVALID_SOCKET)
43   Вызывает close(FileDescriptorRead)
44   Записывает в FileDescriptorRead значение INVALID_SOCKET
```

<a id="sym-1502026"></a>

## UE::EventLoop::EventLoopNotifierEventFd::NotifyImpl

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 51 · function

```
void UE::EventLoop::EventLoopNotifierEventFd::NotifyImpl(int32 Fd)
```

AST · строки 51–59

```
53 Объявляет — eventfd_t Value = 1;
54 Если (eventfd_write(Fd, Value) == SOCKET_RESULT_FAILED)
56   Объявляет — int Err = errno;
57   Вызывает UE_CLOGF(Err != EAGAIN, LogEventLoop, Warning, "Failed to notify by event_fd_write %d with error %d", Fd, Err)
```

<a id="sym-1502027"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Notify

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 63 · function

```
void UE::EventLoop::FEventLoopNotifierEventFd::Notify()
```

AST с фрагментами · строки 63–84

```
65 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEventLoopNotifierEventFd_Notify)
67 Ветка препроцессора — #if PLATFORM_WRITES_ARE_SLOW
68   Если (bHttpEventLoopNotifierUseThreadPool && GIOThreadPool)
71     Если (!bNotified.exchange(true))
73       Вызывает AsyncPool(*GIOThreadPool, [Fd = FileDescriptorRead, &bNotified = this->bNotified] { EventLoopNotifierEventFd::NotifyImpl(Fd); bNotified = false; })
79   Фрагмент с неоднозначным синтаксисом — else
82 Вызывает EventLoopNotifierEventFd::NotifyImpl(FileDescriptorRead)
```

<a id="sym-1502028"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Notify::__anonbacb48560102

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 73 · function

```
UE::EventLoop::FEventLoopNotifierEventFd::Notify::__anonbacb48560102
```

Лямбда AST · строки 73–76

```
73 Захват лямбды — [Fd = FileDescriptorRead, &bNotified = this->bNotified]
74 Вызывает EventLoopNotifierEventFd::NotifyImpl(Fd)
75 Записывает в bNotified значение false
```

<a id="sym-1502029"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Clear

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierEventFd.cpp, строка 86 · function

```
void UE::EventLoop::FEventLoopNotifierEventFd::Clear()
```

AST · строки 86–90

```
88 Объявляет — eventfd_t Value = 0;
89 Вызывает ensure(eventfd_read(FileDescriptorRead, &Value) != SOCKET_RESULT_FAILED)
```

<a id="sym-1502030"></a>

## UE::EventLoop::EventLoopNotifierSocket::SetSocketNonBlock

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierSocket.cpp, строка 15 · function

```
void UE::EventLoop::EventLoopNotifierSocket::SetSocketNonBlock(int32 FileDescriptor)
```

AST · строки 15–19

```
17 Объявляет — int32 Flags = fcntl(FileDescriptor, F_GETFL, 0);
18 Вызывает fcntl(FileDescriptor, F_SETFL, O_NONBLOCK | Flags )
```

<a id="sym-1502031"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Init

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierSocket.cpp, строка 23 · function

```
bool UE::EventLoop::FEventLoopNotifierSocket::Init()
```

AST · строки 23–107

```
28 Записывает в FileDescriptorListener значение socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)
29 Если (FileDescriptorListener == INVALID_SOCKET)
31   Возвращает false
33 Объявляет — sockaddr_in AddrIn;
34 Вызывает memset(&AddrIn, 0, sizeof(AddrIn))
35 Записывает в AddrIn.sin_family значение AF_INET
36 Записывает в AddrIn.sin_addr.s_addr значение htonl(INADDR_LOOPBACK)
37 Записывает в AddrIn.sin_port значение 0
39 Если (bind(FileDescriptorListener, reinterpret_cast<sockaddr*>(&AddrIn), sizeof(AddrIn)) == SOCKET_RESULT_FAILED)
41   Вызывает close(FileDescriptorListener)
42   Записывает в FileDescriptorListener значение INVALID_SOCKET
44   Возвращает false
47 Если (listen(FileDescriptorListener, /*backlog*/1) == SOCKET_RESULT_FAILED)
49   Вызывает close(FileDescriptorListener)
50   Записывает в FileDescriptorListener значение INVALID_SOCKET
52   Возвращает false
55 Вызывает EventLoopNotifierSocket::SetSocketNonBlock(FileDescriptorListener)
61 Объявляет — sockaddr Addr;
62 Вызывает memset(&Addr, 0, sizeof(Addr))
64 Объявляет — socklen_t AddrLen = sizeof(Addr);
65 Вызывает getsockname(FileDescriptorListener, &Addr, &AddrLen)
67 Записывает в FileDescriptorRead значение socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)
68 Если (FileDescriptorRead == INVALID_SOCKET)
70   Вызывает close(FileDescriptorListener)
71   Записывает в FileDescriptorListener значение INVALID_SOCKET
72   Возвращает false
74 Если (connect(FileDescriptorRead, &Addr, sizeof(Addr)) == SOCKET_RESULT_FAILED)
76   Вызывает close(FileDescriptorListener)
77   Записывает в FileDescriptorListener значение INVALID_SOCKET
79   Вызывает close(FileDescriptorRead)
80   Записывает в FileDescriptorRead значение INVALID_SOCKET
81   Возвращает false
84 Вызывает EventLoopNotifierSocket::SetSocketNonBlock(FileDescriptorRead)
90 Записывает в FileDescriptorWrite значение accept(FileDescriptorListener, NULL, NULL)
91 Если (FileDescriptorWrite == INVALID_SOCKET)
93   Вызывает close(FileDescriptorListener)
94   Записывает в FileDescriptorListener значение INVALID_SOCKET
96   Вызывает close(FileDescriptorRead)
97   Записывает в FileDescriptorRead значение INVALID_SOCKET
98   Возвращает false
101 Вызывает EventLoopNotifierSocket::SetSocketNonBlock(FileDescriptorWrite)
106 Возвращает true
```

<a id="sym-1502032"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Shutdown

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierSocket.cpp, строка 109 · function

```
void UE::EventLoop::FEventLoopNotifierSocket::Shutdown()
```

AST · строки 109–128

```
111 Если (FileDescriptorWrite != INVALID_SOCKET)
113   Вызывает close(FileDescriptorWrite)
114   Записывает в FileDescriptorWrite значение INVALID_SOCKET
117 Если (FileDescriptorRead != INVALID_SOCKET)
119   Вызывает close(FileDescriptorRead)
120   Записывает в FileDescriptorRead значение INVALID_SOCKET
123 Если (FileDescriptorListener != INVALID_SOCKET)
125   Вызывает close(FileDescriptorListener)
126   Записывает в FileDescriptorListener значение INVALID_SOCKET
```

<a id="sym-1502033"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Notify

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierSocket.cpp, строка 130 · function

```
void UE::EventLoop::FEventLoopNotifierSocket::Notify()
```

AST · строки 130–143

```
132 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FEventLoopNotifierSocket_Notify)
133 Если (FileDescriptorWrite != INVALID_SOCKET)
137   Если (write(FileDescriptorWrite, "1", 1) == SOCKET_RESULT_FAILED)
139     Объявляет — int Err = errno;
140     Вызывает UE_CLOGF(Err != EAGAIN, LogEventLoop, Warning, "Failed to notify by socket fd write %d with error %d", FileDescriptorWrite, Err)
```

<a id="sym-1502034"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Clear

Source/Runtime/Online/EventLoop/Private/EventLoop/BSDSocket/EventLoopNotifierSocket.cpp, строка 145 · function

```
void UE::EventLoop::FEventLoopNotifierSocket::Clear()
```

AST · строки 145–152

```
147 Если (FileDescriptorRead != INVALID_SOCKET)
149   Объявляет — char Buffer[1];
150   Вызывает ensure(read(FileDescriptorRead, &Buffer[0], 1) != SOCKET_RESULT_FAILED)
```

<a id="sym-1502035"></a>

## UE::EventLoop::DEFINE_LOG_CATEGORY

Source/Runtime/Online/EventLoop/Private/EventLoop/EventLoopLog.cpp, строка 7 · prototype

```
UE::EventLoop::DEFINE_LOG_CATEGORY(LogEventLoop)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1502036"></a>

## UE::EventLoop::DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/EventLoop/Private/EventLoop/EventLoopLog.h, строка 9 · prototype

```
UE::EventLoop::DECLARE_LOG_CATEGORY_EXTERN(LogEventLoop,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1502037"></a>

## IMPLEMENT_MODULE

Source/Runtime/Online/EventLoop/Private/EventLoop/EventLoopModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(UE::EventLoop::FEventLoopModule,EventLoop)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1502038"></a>

## UE::EventLoop::FEventLoopModule::StartupModule

Source/Runtime/Online/EventLoop/Private/EventLoop/EventLoopModule.cpp, строка 9 · function

```
void UE::EventLoop::FEventLoopModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1502039"></a>

## UE::EventLoop::FEventLoopModule::ShutdownModule

Source/Runtime/Online/EventLoop/Private/EventLoop/EventLoopModule.cpp, строка 13 · function

```
void UE::EventLoop::FEventLoopModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1502040"></a>

## UE::EventLoop::FIOAccessBSDSocket::FIOAccessBSDSocket

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOAccessBSDSocket.h, строка 61 · function

```
UE::EventLoop::FIOAccessBSDSocket::FIOAccessBSDSocket(FStorageType & InIORequestStorage)
```

AST · строки 61–64

```
62 Инициализирует — : IORequestStorage(InIORequestStorage)
63 Пустое тело функции.
```

<a id="sym-1502041"></a>

## UE::EventLoop::FIOAccessBSDSocket::CreateSocketIORequest

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOAccessBSDSocket.h, строка 66 · function

```
FIORequestHandle UE::EventLoop::FIOAccessBSDSocket::CreateSocketIORequest(FIORequestBSDSocket && Request)
```

AST · строки 66–74

```
68 Если (Request.Socket == INVALID_SOCKET || Request.Flags == EIOFlags::None || !Request.Callback)
70   Возвращает FIORequestHandle()
73 Возвращает IORequestStorage.Add({MoveTemp(Request)})
```

<a id="sym-1502042"></a>

## UE::EventLoop::FIOAccessBSDSocket::DestroyIORequest

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOAccessBSDSocket.h, строка 76 · function

```
void UE::EventLoop::FIOAccessBSDSocket::DestroyIORequest(FIORequestHandle & Handle,FSocketIORequestDestroyedCallback && OnDestroyComplete=FSocketIORequestDestroyedCallback ())
```

AST · строки 76–79

```
78 Вызывает IORequestStorage.Remove(Handle, MoveTemp(OnDestroyComplete))
```

<a id="sym-1502043"></a>

## LexToString

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOAccessBSDSocket.h, строка 87 · function

```
FString LexToString(UE::EventLoop::ESocketIoRequestStatus Status)
```

AST · строки 87–99

```
89 Выбор ветви — switch (Status)
91   Ветка UE::EventLoop::ESocketIoRequestStatus::Ok
91     Возвращает TEXT("Ok")
92   Ветка UE::EventLoop::ESocketIoRequestStatus::NoResources
92     Возвращает TEXT("NoResources")
93   Ветка UE::EventLoop::ESocketIoRequestStatus::Invalid
93     Возвращает TEXT("Invalid")
95   Ветка default
96     Вызывает checkNoEntry()
97     Возвращает TEXT("Unknown")
```

<a id="sym-1502044"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::FIOManagerBSDSocketSelect

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 30 · prototype

```
UE::EventLoop::FIOManagerBSDSocketSelect::FIOManagerBSDSocketSelect(IEventLoop & EventLoop,FParams && Params)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502018)

<a id="sym-1502045"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::~FIOManagerBSDSocketSelect

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 31 · prototype

```
UE::EventLoop::FIOManagerBSDSocketSelect::~FIOManagerBSDSocketSelect()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502046"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 32 · prototype

```
bool UE::EventLoop::FIOManagerBSDSocketSelect::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502019)

<a id="sym-1502047"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Shutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 33 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502020)

<a id="sym-1502048"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Notify

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 34 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Notify()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502021)

<a id="sym-1502049"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::Poll

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 35 · prototype

```
void UE::EventLoop::FIOManagerBSDSocketSelect::Poll(FTimespan WaitTime)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502022)

<a id="sym-1502050"></a>

## UE::EventLoop::FIOManagerBSDSocketSelect::GetIOAccess

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopIOManagerBSDSocketSelect.h, строка 37 · prototype

```
FIOAccess & UE::EventLoop::FIOManagerBSDSocketSelect::GetIOAccess()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502023)

<a id="sym-1502051"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierEventFd.h, строка 16 · prototype

```
bool UE::EventLoop::FEventLoopNotifierEventFd::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502024)

<a id="sym-1502052"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Shutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierEventFd.h, строка 17 · prototype

```
void UE::EventLoop::FEventLoopNotifierEventFd::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502025)

<a id="sym-1502053"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Notify

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierEventFd.h, строка 19 · prototype

```
void UE::EventLoop::FEventLoopNotifierEventFd::Notify()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502027)

<a id="sym-1502054"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::Clear

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierEventFd.h, строка 20 · prototype

```
void UE::EventLoop::FEventLoopNotifierEventFd::Clear()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502029)

<a id="sym-1502055"></a>

## UE::EventLoop::FEventLoopNotifierEventFd::GetFileDescriptorRead

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierEventFd.h, строка 22 · function

```
int32 UE::EventLoop::FEventLoopNotifierEventFd::GetFileDescriptorRead() const
```

AST · строки 22–22

```
22 Возвращает FileDescriptorRead
```

<a id="sym-1502056"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierSocket.h, строка 15 · prototype

```
bool UE::EventLoop::FEventLoopNotifierSocket::Init()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502031)

<a id="sym-1502057"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Shutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierSocket.h, строка 16 · prototype

```
void UE::EventLoop::FEventLoopNotifierSocket::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502032)

<a id="sym-1502058"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Notify

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierSocket.h, строка 18 · prototype

```
void UE::EventLoop::FEventLoopNotifierSocket::Notify()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502033)

<a id="sym-1502059"></a>

## UE::EventLoop::FEventLoopNotifierSocket::Clear

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierSocket.h, строка 19 · prototype

```
void UE::EventLoop::FEventLoopNotifierSocket::Clear()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502034)

<a id="sym-1502060"></a>

## UE::EventLoop::FEventLoopNotifierSocket::GetFileDescriptorRead

Source/Runtime/Online/EventLoop/Public/EventLoop/BSDSocket/EventLoopNotifierSocket.h, строка 21 · function

```
int32 UE::EventLoop::FEventLoopNotifierSocket::GetFileDescriptorRead() const
```

AST · строки 21–21

```
21 Возвращает FileDescriptorRead
```

<a id="sym-1502061"></a>

## UE::EventLoop::FEventLoopTraitsBase::GetCurrentThreadId

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 23 · function

```
uint32 UE::EventLoop::FEventLoopTraitsBase::GetCurrentThreadId()
```

Возвращает результат FPlatformTLS::GetCurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1502062"></a>

## UE::EventLoop::FEventLoopTraitsBase::GetCurrentTime

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 28 · function

```
FTimespan UE::EventLoop::FEventLoopTraitsBase::GetCurrentTime()
```

AST · строки 28–31

```
30 Возвращает FTimespan(FPlatformTime::Seconds() * ETimespan::TicksPerSecond)
```

<a id="sym-1502063"></a>

## UE::EventLoop::FEventLoopTraitsBase::IsEventLoopThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 33 · function

```
bool UE::EventLoop::FEventLoopTraitsBase::IsEventLoopThread(uint32 EventLoopThreadId)
```

AST · строки 33–36

```
35 Возвращает EventLoopThreadId == GetCurrentThreadId()
```

<a id="sym-1502064"></a>

## UE::EventLoop::FEventLoopTraitsBase::IsInitialized

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 38 · function

```
bool UE::EventLoop::FEventLoopTraitsBase::IsInitialized(uint32 EventLoopThreadId)
```

AST · строки 38–41

```
40 Возвращает (EventLoopThreadId != 0)
```

<a id="sym-1502065"></a>

## UE::EventLoop::FEventLoopTraitsBase::CheckInitialized

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 43 · function

```
void UE::EventLoop::FEventLoopTraitsBase::CheckInitialized(uint32 EventLoopThreadId)
```

AST · строки 43–46

```
45 Вызывает check(IsInitialized(EventLoopThreadId))
```

<a id="sym-1502066"></a>

## UE::EventLoop::FEventLoopTraitsBase::CheckNotInitialized

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 48 · function

```
void UE::EventLoop::FEventLoopTraitsBase::CheckNotInitialized(uint32 EventLoopThreadId)
```

AST · строки 48–51

```
50 Вызывает check(!IsInitialized(EventLoopThreadId))
```

<a id="sym-1502067"></a>

## UE::EventLoop::FEventLoopTraitsBase::CheckIsEventLoopThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 53 · function

```
void UE::EventLoop::FEventLoopTraitsBase::CheckIsEventLoopThread(uint32 EventLoopThreadId)
```

AST · строки 53–56

```
55 Вызывает check(IsEventLoopThread(EventLoopThreadId))
```

<a id="sym-1502068"></a>

## UE::EventLoop::FEventLoopTraitsBase::IsShutdownRequested

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 58 · function

```
bool UE::EventLoop::FEventLoopTraitsBase::IsShutdownRequested(bool bShutdownRequested)
```

AST · строки 58–61

```
60 Возвращает bShutdownRequested
```

<a id="sym-1502069"></a>

## UE::EventLoop::TEventLoop::TEventLoop

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 92 · function

```
UE::EventLoop::TEventLoop::TEventLoop(FParams && Params=FParams ())
```

AST · строки 92–104

```
93 Инициализирует — : IOManager(*this, MoveTemp(Params.IOManagerParams)) , TimerManager() , AsyncTasks() , LoopTime() , EventLoopThreadId(0) , bShutdownRequested(false) , bShutdownCompleted(false) , bNotifyOnInit(false)
103 Операция — static_assert(std::is_base_of_v<IIOManager, IOManagerType> == true);
```

<a id="sym-1502070"></a>

## UE::EventLoop::TEventLoop::~TEventLoop

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 106 · prototype

```
UE::EventLoop::TEventLoop::~TEventLoop()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502071"></a>

## UE::EventLoop::TEventLoop::GetIOAccess

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 108 · function

```
IOManagerType::FIOAccess & UE::EventLoop::TEventLoop::GetIOAccess()
```

Возвращает результат IOManager.GetIOAccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–111

```
110 Возвращает IOManager.GetIOAccess()
```

<a id="sym-1502072"></a>

## UE::EventLoop::TEventLoop::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 113 · function

```
bool UE::EventLoop::TEventLoop::Init()
```

AST с фрагментами · строки 113–137

```
115 Объявляет — bool bInitSuccessful = false;
118 Вызывает InitMutex.Lock()
119 Операция — ON_SCOPE_EXIT { InitMutex.Unlock(); }
124 Вызывает Traits::CheckNotInitialized(EventLoopThreadId)
125 Записывает в LoopTime значение Traits::GetCurrentTime()
126 Вызывает TimerManager.Init()
127 Записывает в bInitSuccessful значение IOManager.Init()
128 Записывает в EventLoopThreadId значение Traits::GetCurrentThreadId()
131 Если (bNotifyOnInit)
133   Вызывает IOManager.Notify()
136 Возвращает bInitSuccessful
```

<a id="sym-1502073"></a>

## UE::EventLoop::TEventLoop::RequestShutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 139 · function

```
void UE::EventLoop::TEventLoop::RequestShutdown(FOnShutdownComplete && OnShutdownComplete=FOnShutdownComplete ())
```

AST с фрагментами · строки 139–176

```
141 Объявляет — bool bRunLocally = false;
144 Вызывает ShutdownMutex.Lock()
145 Операция — ON_SCOPE_EXIT { ShutdownMutex.Unlock(); }
151 Объявляет — bool bExpectedValue = false;
152 Если (bShutdownRequested.CompareExchange(bExpectedValue, true))
156   Вызывает ShutdownRequests.Add(MoveTemp(OnShutdownComplete))
157   Вызывает TryNotify()
159 Иначе
159   Если (!bShutdownCompleted)
162     Вызывает ShutdownRequests.Add(MoveTemp(OnShutdownComplete))
164   Иначе
167     Записывает в bRunLocally значение true
172 Если (bRunLocally && OnShutdownComplete)
174   Вызывает OnShutdownComplete()
```

<a id="sym-1502074"></a>

## UE::EventLoop::TEventLoop::SetTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 178 · function

```
FTimerHandle UE::EventLoop::TEventLoop::SetTimer(FTimerCallback && Callback,FTimespan InRate,bool InbRepeat=false,TOptional<FTimespan> InFirstDelay=TOptional<FTimespan> ())
```

AST · строки 178–183

```
180 Объявляет — FTimerHandle OutHandle = TimerManager.SetTimer(MoveTemp(Callback), InRate, InbRepeat, InFirstDelay);
181 Вызывает TryNotify()
182 Возвращает OutHandle
```

<a id="sym-1502075"></a>

## UE::EventLoop::TEventLoop::ClearTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 185 · function

```
void UE::EventLoop::TEventLoop::ClearTimer(FTimerHandle & InHandle,FOnTimerCleared && OnTimerCleared=FOnTimerCleared ())
```

AST · строки 185–193

```
187 Объявляет — const bool bWasValid = InHandle.IsValid();
188 Вызывает TimerManager.ClearTimer(InHandle, MoveTemp(OnTimerCleared))
189 Если (bWasValid)
191   Вызывает TryNotify()
```

<a id="sym-1502076"></a>

## UE::EventLoop::TEventLoop::PostAsyncTask

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 195 · function

```
void UE::EventLoop::TEventLoop::PostAsyncTask(FAsyncTask && Task)
```

AST · строки 195–199

```
197 Вызывает AsyncTasks.Enqueue(MoveTemp(Task))
198 Вызывает TryNotify()
```

<a id="sym-1502077"></a>

## UE::EventLoop::TEventLoop::Run

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 201 · function

```
void UE::EventLoop::TEventLoop::Run()
```

AST · строки 201–216

```
203 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TEventLoop_Run)
204 Вызывает Traits::CheckInitialized(EventLoopThreadId)
206 Цикл с условием — while (true)
208   Объявляет — const FTimespan InfiniteWait(std::numeric_limits<int64>::max());
209   Объявляет — FTimespan WaitTime = InfiniteWait;
211   Если (!RunOnce(WaitTime))
213     Выходит из ближайшего цикла или switch — break;
215 Операция — ;
```

<a id="sym-1502078"></a>

## UE::EventLoop::TEventLoop::RunOnce

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 218 · function

```
bool UE::EventLoop::TEventLoop::RunOnce(FTimespan WaitTime)
```

AST с фрагментами · строки 218–286

```
220 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TEventLoop_RunOnce)
221 Вызывает Traits::CheckInitialized(EventLoopThreadId)
223 Если (bShutdownCompleted)
226   Возвращает false
231 Объявляет — FTimespan TimerExpirationTime;
232 Если (TimerManager.GetNextTimeout(TimerExpirationTime))
234   Записывает в WaitTime значение FMath::Min(WaitTime, TimerExpirationTime)
237 Вызывает IOManager.Poll(WaitTime)
240 Объявляет — FTimespan CurrentTime = Traits::GetCurrentTime();
241 Объявляет — FTimespan ElapsedTime = FMath::Max(CurrentTime - LoopTime, 0.0);
242 Записывает в LoopTime значение CurrentTime
243 Вызывает TimerManager.Tick(ElapsedTime)
249 Если (TimerManager.HasPendingRepeatTimer())
251   Вызывает TimerManager.Tick(FTimespan::Zero())
254 Вызывает RunAsyncTasks()
256 Если (Traits::IsShutdownRequested(bShutdownRequested))
258   Вызывает IOManager.Shutdown()
260   Объявляет — TArray<FOnShutdownComplete> LocalShutdownRequests;
262   Вызывает ShutdownMutex.Lock()
263   Операция — ON_SCOPE_EXIT { ShutdownMutex.Unlock(); }
268   Записывает в bShutdownCompleted значение true
269   Записывает в LocalShutdownRequests значение MoveTemp(ShutdownRequests)
273   Вызывает Algo::ForEach(LocalShutdownRequests, [](FOnShutdownComplete& OnShutdownComplete){ if (OnShutdownComplete) { OnShutdownComplete(); } })
281   Возвращает false
285 Возвращает true
```

<a id="sym-1502079"></a>

## UE::EventLoop::TEventLoop::RunOnce::__anone04292420102

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 273 · function

```
UE::EventLoop::TEventLoop::RunOnce::__anone04292420102(FOnShutdownComplete& OnShutdownComplete)
```

Лямбда AST · строки 273–278

```
273 Захват лямбды — []
274 Если (OnShutdownComplete)
276   Вызывает OnShutdownComplete()
```

<a id="sym-1502080"></a>

## UE::EventLoop::TEventLoop::GetLoopTime

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 288 · function

```
FTimespan UE::EventLoop::TEventLoop::GetLoopTime() const
```

AST · строки 288–292

```
290 Вызывает Traits::CheckIsEventLoopThread(EventLoopThreadId)
291 Возвращает LoopTime
```

<a id="sym-1502081"></a>

## UE::EventLoop::TEventLoop::RunAsyncTasks

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 295 · function

```
void UE::EventLoop::TEventLoop::RunAsyncTasks()
```

AST · строки 295–302

```
297 Объявляет — FAsyncTask AsyncTask;
298 Цикл с условием — while (AsyncTasks.Dequeue(AsyncTask))
300   Вызывает AsyncTask()
```

<a id="sym-1502082"></a>

## UE::EventLoop::TEventLoop::TryNotify

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoop.h, строка 304 · function

```
void UE::EventLoop::TEventLoop::TryNotify()
```

AST с фрагментами · строки 304–333

```
306 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_TEventLoop_TryNotify)
308 Если (Traits::IsInitialized(EventLoopThreadId))
311   Вызывает IOManager.Notify()
313 Иначе
315   Вызывает InitMutex.Lock()
316   Операция — ON_SCOPE_EXIT { InitMutex.Unlock(); }
321   Если (!Traits::IsInitialized(EventLoopThreadId))
325     Записывает в bNotifyOnInit значение true
327   Иначе
330     Вызывает IOManager.Notify()
```

<a id="sym-1502083"></a>

## UE::EventLoop::TResourceHandle::TResourceHandle

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 19 · function

```
UE::EventLoop::TResourceHandle::TResourceHandle()
```

AST · строки 19–22

```
20 Инициализирует — : ID(0)
21 Пустое тело функции.
```

<a id="sym-1502084"></a>

## UE::EventLoop::TResourceHandle::TResourceHandle

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 25 · function

```
UE::EventLoop::TResourceHandle::TResourceHandle(EGenerateNewHandleType)
```

AST · строки 25–28

```
26 Инициализирует — : ID(GenerateNewID())
27 Пустое тело функции.
```

<a id="sym-1502085"></a>

## UE::EventLoop::TResourceHandle::IsValid

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 31 · function

```
bool UE::EventLoop::TResourceHandle::IsValid() const
```

Результат определяет оператор > для левого операнда ID и правого операнда 0.

AST · строки 31–34

```
33 Возвращает ID > 0
```

<a id="sym-1502086"></a>

## UE::EventLoop::TResourceHandle::Invalidate

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 37 · function

```
void UE::EventLoop::TResourceHandle::Invalidate()
```

Выполняет присваивание ID из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ID значение 0
```

<a id="sym-1502087"></a>

## UE::EventLoop::TResourceHandle::operator ==

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 42 · function

```
bool UE::EventLoop::TResourceHandle::operator ==(const TResourceHandle & Other) const
```

Результат определяет оператор == для левого операнда ID и правого операнда Other.ID.

AST · строки 42–45

```
44 Возвращает ID == Other.ID
```

<a id="sym-1502088"></a>

## UE::EventLoop::TResourceHandle::operator !=

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 47 · function

```
bool UE::EventLoop::TResourceHandle::operator !=(const TResourceHandle & Other) const
```

Результат определяет оператор != для левого операнда ID и правого операнда Other.ID.

AST · строки 47–50

```
49 Возвращает ID != Other.ID
```

<a id="sym-1502089"></a>

## UE::EventLoop::GetTypeHash

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 52 · function

```
uint32 UE::EventLoop::GetTypeHash(const TResourceHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GetTypeHash(InHandle.ID)
```

<a id="sym-1502090"></a>

## UE::EventLoop::TResourceHandle::ToString

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 57 · function

```
FString UE::EventLoop::TResourceHandle::ToString() const
```

AST · строки 57–60

```
59 Возвращает IsValid() ? FString::Printf(TEXT("%s:%llu"), Traits::Name, ID) : FString::Printf(TEXT("%s:<invalid>"), Traits::Name)
```

<a id="sym-1502091"></a>

## UE::EventLoop::TResourceHandle::GetTypeName

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 62 · function

```
const TCHAR * UE::EventLoop::TResourceHandle::GetTypeName()
```

AST · строки 62–65

```
64 Возвращает Traits::Name
```

<a id="sym-1502092"></a>

## UE::EventLoop::TResourceHandle::GenerateNewID

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopHandle.h, строка 73 · function

```
uint64 UE::EventLoop::TResourceHandle::GenerateNewID()
```

AST · строки 73–86

```
76 Объявляет — uint64 Result = NextID++;
79 Если (Result == 0)
82   Записывает в Result значение ++NextID
85 Возвращает Result
```

<a id="sym-1502093"></a>

## UE::EventLoop::FIOManagerNull::FIOManagerNull

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 27 · function

```
UE::EventLoop::FIOManagerNull::FIOManagerNull(IEventLoop & EventLoop,FParams && Params)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1502094"></a>

## UE::EventLoop::FIOManagerNull::~FIOManagerNull

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 31 · prototype

```
UE::EventLoop::FIOManagerNull::~FIOManagerNull()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502095"></a>

## UE::EventLoop::FIOManagerNull::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 33 · function

```
bool UE::EventLoop::FIOManagerNull::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–36

```
35 Возвращает true
```

<a id="sym-1502096"></a>

## UE::EventLoop::FIOManagerNull::Shutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 38 · function

```
void UE::EventLoop::FIOManagerNull::Shutdown()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1502097"></a>

## UE::EventLoop::FIOManagerNull::Notify

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 42 · function

```
void UE::EventLoop::FIOManagerNull::Notify()
```

Передаёт управление Event.Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Event.Notify()
```

<a id="sym-1502098"></a>

## UE::EventLoop::FIOManagerNull::Poll

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 47 · function

```
void UE::EventLoop::FIOManagerNull::Poll(FTimespan WaitTime)
```

AST · строки 47–51

```
49 Вызывает Event.WaitFor(FMonotonicTimeSpan::FromSeconds(WaitTime.GetTotalSeconds()))
50 Вызывает Event.Reset()
```

<a id="sym-1502099"></a>

## UE::EventLoop::FIOManagerNull::GetIOAccess

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopIOManagerNull.h, строка 53 · function

```
FIOAccess & UE::EventLoop::FIOManagerNull::GetIOAccess()
```

Границы Ctags · строки 53–56

```
55 Возвращает IOAccess
```

<a id="sym-1502100"></a>

## UE::EventLoop::FManagedStorageTraitsBase::GetCurrentThreadId

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 26 · function

```
uint32 UE::EventLoop::FManagedStorageTraitsBase::GetCurrentThreadId()
```

Возвращает результат FPlatformTLS::GetCurrentThreadId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FPlatformTLS::GetCurrentThreadId()
```

<a id="sym-1502101"></a>

## UE::EventLoop::FManagedStorageTraitsBase::IsManagerThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 31 · function

```
bool UE::EventLoop::FManagedStorageTraitsBase::IsManagerThread(uint32 ManagerThreadId)
```

AST · строки 31–34

```
33 Возвращает ManagerThreadId == GetCurrentThreadId()
```

<a id="sym-1502102"></a>

## UE::EventLoop::FManagedStorageTraitsBase::CheckNotInitialized

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 36 · function

```
void UE::EventLoop::FManagedStorageTraitsBase::CheckNotInitialized(uint32 ManagerThreadId)
```

Передаёт управление check с аргументами ManagerThreadId == 0. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает check(ManagerThreadId == 0)
```

<a id="sym-1502103"></a>

## UE::EventLoop::FManagedStorageTraitsBase::CheckIsManagerThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 41 · function

```
void UE::EventLoop::FManagedStorageTraitsBase::CheckIsManagerThread(uint32 ManagerThreadId)
```

AST · строки 41–44

```
43 Вызывает check(IsManagerThread(ManagerThreadId))
```

<a id="sym-1502104"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::TManagedStorageInternalHandle

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 96 · function

```
UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::TManagedStorageInternalHandle()
```

AST · строки 96–100

```
97 Инициализирует — : ExternalHandle() , InternalIndex(INDEX_NONE)
99 Пустое тело функции.
```

<a id="sym-1502105"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::TManagedStorageInternalHandle

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 103 · function

```
UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::TManagedStorageInternalHandle(EGenerateNewHandleType,ExternalHandleType InExternalHandle,int32 InInternalIndex)
```

AST · строки 103–107

```
104 Инициализирует — : ExternalHandle(InExternalHandle) , InternalIndex(InInternalIndex)
106 Пустое тело функции.
```

<a id="sym-1502106"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::IsValid

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 110 · function

```
bool UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::IsValid() const
```

Возвращает результат ExternalHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает ExternalHandle.IsValid()
```

<a id="sym-1502107"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::Invalidate

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 116 · function

```
void UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::Invalidate()
```

Передаёт управление ExternalHandle.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает ExternalHandle.Invalidate()
```

<a id="sym-1502108"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::operator ==

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 121 · function

```
bool UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::operator ==(const TManagedStorageInternalHandle & Other) const
```

Результат определяет оператор == для левого операнда ExternalHandle и правого операнда Other.ExternalHandle.

AST · строки 121–124

```
123 Возвращает ExternalHandle == Other.ExternalHandle
```

<a id="sym-1502109"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::operator !=

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 126 · function

```
bool UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::operator !=(const TManagedStorageInternalHandle & Other) const
```

Результат определяет оператор != для левого операнда ExternalHandle и правого операнда Other.ExternalHandle.

AST · строки 126–129

```
128 Возвращает ExternalHandle != Other.ExternalHandle
```

<a id="sym-1502110"></a>

## UE::EventLoop::TManagedStorage::GetTypeHash

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 131 · function

```
uint32 UE::EventLoop::TManagedStorage::GetTypeHash(const TManagedStorageInternalHandle & InHandle)
```

Возвращает результат GetTypeHash с аргументами InHandle.ExternalHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает GetTypeHash(InHandle.ExternalHandle)
```

<a id="sym-1502111"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::ToString

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 136 · function

```
FString UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::ToString() const
```

AST · строки 136–139

```
138 Возвращает IsValid() ? FString::Printf(TEXT("Internal:[ext:%s, idx:%d]"), *ExternalHandle.ToString(), InternalIndex) : FString("<invalid>")
```

<a id="sym-1502112"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::GetExternalHandle

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 142 · function

```
ExternalHandleType UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::GetExternalHandle() const
```

AST · строки 142–145

```
144 Возвращает ExternalHandle
```

<a id="sym-1502113"></a>

## UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::GetInternalIndex

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 148 · function

```
int32 UE::EventLoop::TManagedStorage::TManagedStorageInternalHandle::GetInternalIndex() const
```

AST · строки 148–151

```
150 Возвращает InternalIndex
```

<a id="sym-1502114"></a>

## UE::EventLoop::TManagedStorage::TManagedStorage

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 198 · function

```
UE::EventLoop::TManagedStorage::TManagedStorage()
```

AST · строки 198–205

```
199 Инициализирует — : Storage() , StorageHandleIndex() , AddRequests() , RemoveRequests() , ManagerThreadId(0)
204 Пустое тело функции.
```

<a id="sym-1502115"></a>

## UE::EventLoop::TManagedStorage::~TManagedStorage

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 207 · prototype

```
UE::EventLoop::TManagedStorage::~TManagedStorage()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502116"></a>

## UE::EventLoop::TManagedStorage::IsManagerThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 212 · function

```
bool UE::EventLoop::TManagedStorage::IsManagerThread() const
```

Возвращает результат Traits::IsManagerThread с аргументами ManagerThreadId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает Traits::IsManagerThread(ManagerThreadId)
```

<a id="sym-1502117"></a>

## UE::EventLoop::TManagedStorage::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 222 · function

```
void UE::EventLoop::TManagedStorage::Init()
```

AST · строки 222–226

```
224 Вызывает Traits::CheckNotInitialized(ManagerThreadId)
225 Записывает в ManagerThreadId значение Traits::GetCurrentThreadId()
```

<a id="sym-1502118"></a>

## UE::EventLoop::TManagedStorage::Update

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 239 · function

```
uint32 UE::EventLoop::TManagedStorage::Update(FInternalHandleArryType * OutAddedHandles=nullptr,FInternalHandleArryType * OutRemovedHandles=nullptr)
```

AST · строки 239–288

```
241 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TManagedStorage_Update)
243 Вызывает Traits::CheckIsManagerThread(ManagerThreadId)
245 Объявляет — uint32 NumChanges = 0;
248 Если (OutAddedHandles)
250   Объявляет — FAddRequest AddRequest;
251   Цикл с условием — while (AddRequests.Dequeue(AddRequest))
253     Вызывает OutAddedHandles->Add(AddImpl(AddRequest.Handle, MoveTemp(AddRequest.Data)))
254     Операция — ++NumChanges
257 Иначе
259   Объявляет — FAddRequest AddRequest;
260   Цикл с условием — while (AddRequests.Dequeue(AddRequest))
262     Вызывает AddImpl(AddRequest.Handle, MoveTemp(AddRequest.Data))
263     Операция — ++NumChanges
268 Если (OutRemovedHandles)
270   Объявляет — FRemoveRequest RemoveRequest;
271   Цикл с условием — while (RemoveRequests.Dequeue(RemoveRequest))
273     Вызывает OutRemovedHandles->Add(RemoveImpl(RemoveRequest.Handle, RemoveRequest.OnComplete))
274     Операция — ++NumChanges
277 Иначе
279   Объявляет — FRemoveRequest RemoveRequest;
280   Цикл с условием — while (RemoveRequests.Dequeue(RemoveRequest))
282     Вызывает RemoveImpl(RemoveRequest.Handle, RemoveRequest.OnComplete)
283     Операция — ++NumChanges
287 Возвращает NumChanges
```

<a id="sym-1502119"></a>

## UE::EventLoop::TManagedStorage::Add

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 298 · function

```
FExternalHandle UE::EventLoop::TManagedStorage::Add(ElementType && Data)
```

AST · строки 298–304

```
301 Объявляет — FExternalHandle Handle(FExternalHandle::GenerateNewHandle);
302 Вызывает AddRequests.Enqueue(FAddRequest{Handle, MoveTemp(Data)})
303 Возвращает Handle
```

<a id="sym-1502120"></a>

## UE::EventLoop::TManagedStorage::Remove

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 314 · function

```
void UE::EventLoop::TManagedStorage::Remove(const FExternalHandle Handle,FManagedStorageOnRemoveComplete && OnRemoveComplete=FManagedStorageOnRemoveComplete ())
```

AST · строки 314–317

```
316 Вызывает RemoveRequests.Enqueue(FRemoveRequest{Handle, MoveTemp(OnRemoveComplete)})
```

<a id="sym-1502121"></a>

## UE::EventLoop::TManagedStorage::Remove

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 326 · function

```
void UE::EventLoop::TManagedStorage::Remove(const FInternalHandle Handle)
```

AST · строки 326–329

```
328 Вызывает RemoveImpl(Handle.GetExternalHandle(), nullptr)
```

<a id="sym-1502122"></a>

## UE::EventLoop::TManagedStorage::Num

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 338 · function

```
int32 UE::EventLoop::TManagedStorage::Num() const
```

AST · строки 338–342

```
340 Вызывает CheckThreadForStorageAccess()
341 Возвращает Storage.Num()
```

<a id="sym-1502123"></a>

## UE::EventLoop::TManagedStorage::IsEmpty

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 344 · function

```
bool UE::EventLoop::TManagedStorage::IsEmpty() const
```

AST · строки 344–348

```
346 Вызывает CheckThreadForStorageAccess()
347 Возвращает Storage.IsEmpty()
```

<a id="sym-1502124"></a>

## UE::EventLoop::TManagedStorage::Find

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 350 · function

```
ElementType * UE::EventLoop::TManagedStorage::Find(FExternalHandle Handle)
```

AST · строки 350–362

```
352 Вызывает CheckThreadForStorageAccess()
355 Если (int32* InternalIndex = StorageHandleIndex.Find(Handle))
357   Объявляет — FStorageEntry& Entry = Storage[*InternalIndex];
358   Возвращает &Entry.Data
361 Возвращает nullptr
```

<a id="sym-1502125"></a>

## UE::EventLoop::TManagedStorage::Find

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 364 · function

```
const ElementType * UE::EventLoop::TManagedStorage::Find(FExternalHandle Handle) const
```

AST · строки 364–367

```
366 Возвращает const_cast<TManagedStorage*>(this)->Find(Handle)
```

<a id="sym-1502126"></a>

## UE::EventLoop::TManagedStorage::Find

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 369 · function

```
ElementType * UE::EventLoop::TManagedStorage::Find(FInternalHandle Handle)
```

AST · строки 369–384

```
371 Вызывает CheckThreadForStorageAccess()
374 Объявляет — const int32 InternalIndex = Handle.GetInternalIndex();
375 Если (Storage.IsValidIndex(InternalIndex))
379   Объявляет — FStorageEntry& Entry = Storage[InternalIndex];
380   Возвращает Entry.InternalHandle == Handle ? &Entry.Data : nullptr
383 Возвращает nullptr
```

<a id="sym-1502127"></a>

## UE::EventLoop::TManagedStorage::Find

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 386 · function

```
const ElementType * UE::EventLoop::TManagedStorage::Find(FInternalHandle Handle) const
```

AST · строки 386–389

```
388 Возвращает const_cast<TManagedStorage*>(this)->Find(Handle)
```

<a id="sym-1502128"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::TBaseRangeForIterator

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 407 · function

```
UE::EventLoop::TManagedStorage::TBaseRangeForIterator::TBaseRangeForIterator(StorageIteratorType InStorageIterator)
```

AST · строки 407–414

```
408 Инициализирует — : StorageIterator(InStorageIterator)
410 Если (StorageIterator)
412   Вызывает ElementAccess.Emplace(ItElementType{StorageIterator->InternalHandle, StorageIterator->Data})
```

<a id="sym-1502129"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ++

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 416 · function

```
TBaseRangeForIterator & UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ++()
```

Границы Ctags · строки 416–424

```
418 Операция — ++StorageIterator
419 Если (StorageIterator)
421   Вызывает ElementAccess.Emplace(ItElementType{StorageIterator->InternalHandle, StorageIterator->Data})
423 Возвращает *this
```

<a id="sym-1502130"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ==

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 426 · function

```
bool UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ==(const TBaseRangeForIterator & Rhs) const
```

Результат определяет оператор == для левого операнда StorageIterator и правого операнда Rhs.StorageIterator.

AST · строки 426–426

```
426 Возвращает StorageIterator == Rhs.StorageIterator
```

<a id="sym-1502131"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator !=

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 427 · function

```
bool UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator !=(const TBaseRangeForIterator & Rhs) const
```

Результат определяет оператор != для левого операнда StorageIterator и правого операнда Rhs.StorageIterator.

AST · строки 427–427

```
427 Возвращает StorageIterator != Rhs.StorageIterator
```

<a id="sym-1502132"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator bool

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 430 · function

```
UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator bool() const
```

Границы Ctags · строки 430–433

```
432 Возвращает !!StorageIterator
```

<a id="sym-1502133"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator !

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 436 · function

```
bool UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator !() const
```

AST · строки 436–439

```
438 Возвращает !(bool)*this
```

<a id="sym-1502134"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator *

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 441 · function

```
ItElementType & UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator *() const
```

Границы Ctags · строки 441–441

```
441 Возвращает *ElementAccess
```

<a id="sym-1502135"></a>

## UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ->

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 442 · function

```
ItElementType * UE::EventLoop::TManagedStorage::TBaseRangeForIterator::operator ->() const
```

AST · строки 442–442

```
442 Возвращает &*ElementAccess
```

<a id="sym-1502136"></a>

## UE::EventLoop::TManagedStorage::begin

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 452 · function

```
TRangedForIterator UE::EventLoop::TManagedStorage::begin()
```

AST · строки 452–456

```
454 Вызывает CheckThreadForStorageAccess()
455 Возвращает TRangedForIterator(Storage.begin())
```

<a id="sym-1502137"></a>

## UE::EventLoop::TManagedStorage::begin

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 458 · function

```
TRangedForConstIterator UE::EventLoop::TManagedStorage::begin() const
```

AST · строки 458–462

```
460 Вызывает CheckThreadForStorageAccess()
461 Возвращает TRangedForConstIterator(Storage.begin())
```

<a id="sym-1502138"></a>

## UE::EventLoop::TManagedStorage::end

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 464 · function

```
TRangedForIterator UE::EventLoop::TManagedStorage::end()
```

AST · строки 464–468

```
466 Вызывает CheckThreadForStorageAccess()
467 Возвращает TRangedForIterator(Storage.end())
```

<a id="sym-1502139"></a>

## UE::EventLoop::TManagedStorage::end

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 470 · function

```
TRangedForConstIterator UE::EventLoop::TManagedStorage::end() const
```

AST · строки 470–474

```
472 Вызывает CheckThreadForStorageAccess()
473 Возвращает TRangedForConstIterator(Storage.end())
```

<a id="sym-1502140"></a>

## UE::EventLoop::TManagedStorage::CheckThreadForStorageAccess

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 477 · function

```
void UE::EventLoop::TManagedStorage::CheckThreadForStorageAccess() const
```

AST · строки 477–483

```
479 Если (Traits::bStorageAccessThreadChecksEnabled)
481   Вызывает Traits::CheckIsManagerThread(ManagerThreadId)
```

<a id="sym-1502141"></a>

## UE::EventLoop::TManagedStorage::AddImpl

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 485 · function

```
FInternalHandle UE::EventLoop::TManagedStorage::AddImpl(const FExternalHandle Handle,ElementType && Data)
```

AST · строки 485–492

```
487 Объявляет — FSparseArrayAllocationInfo Allocation = Storage.AddUninitialized();
488 Объявляет — FInternalHandle InternalHandle(FInternalHandle::GenerateNewHandle, Handle, Allocation.Index);
489 Операция — new(Allocation) FStorageEntry{ InternalHandle, MoveTemp(Data)}
490 Вызывает StorageHandleIndex.Add(Handle, Allocation.Index)
491 Возвращает InternalHandle
```

<a id="sym-1502142"></a>

## UE::EventLoop::TManagedStorage::RemoveImpl

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopManagedStorage.h, строка 494 · function

```
FInternalHandle UE::EventLoop::TManagedStorage::RemoveImpl(const FExternalHandle Handle,const FManagedStorageOnRemoveComplete & OnComplete)
```

AST · строки 494–510

```
496 Объявляет — int32 FoundIndex = INDEX_NONE;
497 Объявляет — FInternalHandle InternalHandle;
498 Если (StorageHandleIndex.RemoveAndCopyValue(Handle, FoundIndex) && Storage.IsValidIndex(FoundIndex))
500   Записывает в InternalHandle значение Storage[FoundIndex].InternalHandle
501   Вызывает Storage.RemoveAt(FoundIndex)
504 Если (OnComplete)
506   Вызывает OnComplete()
509 Возвращает InternalHandle
```

<a id="sym-1502143"></a>

## UE::EventLoop::FEventLoopModule::StartupModule

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopModule.h, строка 20 · prototype

```
void UE::EventLoop::FEventLoopModule::StartupModule()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502038)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
Overloaded to allow the default subsystem a chance to load
```

<a id="sym-1502144"></a>

## UE::EventLoop::FEventLoopModule::ShutdownModule

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopModule.h, строка 26 · prototype

```
void UE::EventLoop::FEventLoopModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502039)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
Overloaded to shut down all loaded online subsystems
```

<a id="sym-1502145"></a>

## UE::EventLoop::FEventLoopModule::SupportsDynamicReloading

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopModule.h, строка 33 · function

```
bool UE::EventLoop::FEventLoopModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–36

```
35 Возвращает false
```

<a id="sym-1502146"></a>

## UE::EventLoop::FTimerData::FTimerData

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 51 · function

```
UE::EventLoop::FTimerData::FTimerData(FTimerCallback && InCallback,TOptional<FTimespan> InFirstDelay,FTimespan InRate,bool bInRepeat)
```

AST · строки 51–57

```
52 Инициализирует — : Callback(MoveTemp(InCallback)) , FirstDelay(InFirstDelay) , Rate(InRate) , bRepeat(bInRepeat)
56 Пустое тело функции.
```

<a id="sym-1502147"></a>

## UE::EventLoop::FTimerData::FTimerData

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 76 · prototype

```
UE::EventLoop::FTimerData::FTimerData()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502148"></a>

## UE::EventLoop::FTimerData::FTimerData

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 79 · prototype

```
UE::EventLoop::FTimerData::FTimerData(FTimerData &&)
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502149"></a>

## UE::EventLoop::FTimerData::FTimerData

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 80 · prototype

```
UE::EventLoop::FTimerData::FTimerData(const FTimerData &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502150"></a>

## UE::EventLoop::FTimerData::operator =

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 81 · prototype

```
FTimerData & UE::EventLoop::FTimerData::operator =(FTimerData &&)
```

Явное объявление · строки 81–81

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1502151"></a>

## UE::EventLoop::FTimerData::operator =

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 82 · prototype

```
FTimerData & UE::EventLoop::FTimerData::operator =(const FTimerData &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502152"></a>

## UE::EventLoop::FTimerManagerTraitsBase::CheckIsManagerThread

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 87 · function

```
void UE::EventLoop::FTimerManagerTraitsBase::CheckIsManagerThread(bool bIsManagerThread)
```

Передаёт управление check с аргументами bIsManagerThread. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает check(bIsManagerThread)
```

<a id="sym-1502153"></a>

## UE::EventLoop::TTimerManager::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 146 · function

```
void UE::EventLoop::TTimerManager::Init()
```

Передаёт управление Storage.Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает Storage.Init()
```

<a id="sym-1502154"></a>

## UE::EventLoop::TTimerManager::Tick

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 158 · prototype

```
void UE::EventLoop::TTimerManager::Tick(FTimespan DeltaTime)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502162)

Комментарий исходника

```
Accumulate the timer managers elapsed time and fire timers which have elapsed.

NOT thread safe.

@param DeltaTime The amount of time which has elapsed since the last call to Tick.
```

<a id="sym-1502155"></a>

## UE::EventLoop::TTimerManager::GetNextTimeout

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 168 · function

```
bool UE::EventLoop::TTimerManager::GetNextTimeout(FTimespan & OutTimeout) const
```

AST · строки 168–179

```
170 Если (!ActiveTimerHeap.IsEmpty())
172   Объявляет — FInternalHandle TopHandle = ActiveTimerHeap.HeapTop();
173   Объявляет — const FTimerData* TimerData = Storage.Find(TopHandle);
174   Записывает в OutTimeout значение TimerData->Expiration - InternalTime
175   Возвращает true
178 Возвращает false
```

<a id="sym-1502156"></a>

## UE::EventLoop::TTimerManager::GetNumTimers

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 188 · function

```
uint32 UE::EventLoop::TTimerManager::GetNumTimers() const
```

Возвращает результат Storage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Storage.Num()
```

<a id="sym-1502157"></a>

## UE::EventLoop::TTimerManager::SetTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 205 · function

```
FTimerHandle UE::EventLoop::TTimerManager::SetTimer(FTimerCallback && Callback,FTimespan InRate,bool InbRepeat=false,TOptional<FTimespan> InFirstDelay=TOptional<FTimespan> ())
```

AST с фрагментами · строки 205–222

```
208 Объявляет — const bool bValidCallback = Callback.operator bool();
210 Объявляет — const bool bValidRate = InRate >= FTimespan::Zero();
212 Объявляет — const bool bFirstDelaySetValid = !InFirstDelay.IsSet() || InbRepeat;
214 Объявляет — const bool bFirstDelayValidTime = !InFirstDelay.IsSet() || (*InFirstDelay >= FTimespan::Zero());
216 Если (!(bValidCallback && bValidRate && bFirstDelaySetValid && bFirstDelayValidTime))
218   Возвращает FTimerHandle()
221 Возвращает Storage.Add(FTimerData(MoveTemp(Callback), InFirstDelay, InRate, InbRepeat))
```

<a id="sym-1502158"></a>

## UE::EventLoop::TTimerManager::ClearTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 234 · function

```
void UE::EventLoop::TTimerManager::ClearTimer(FTimerHandle & InHandle,FOnTimerCleared && OnTimerCleared=FOnTimerCleared ())
```

AST · строки 234–251

```
238 Если (Storage.IsManagerThread() && bIsTicking)
240   Если (FTimerData* TimerData = Storage.Find(InHandle))
242     Записывает в TimerData->Status значение ETimerStatus::PendingRemoval
247 Вызывает Storage.Remove(InHandle, MoveTemp(OnTimerCleared))
250 Вызывает InHandle.Invalidate()
```

<a id="sym-1502159"></a>

## UE::EventLoop::TTimerManager::HasPendingRepeatTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 260 · function

```
bool UE::EventLoop::TTimerManager::HasPendingRepeatTimer() const
```

AST · строки 260–263

```
262 Возвращает !PendingRepeatTimers.IsEmpty()
```

<a id="sym-1502160"></a>

## UE::EventLoop::TTimerManager::FTimerHeapOrder::FTimerHeapOrder

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 268 · function

```
UE::EventLoop::TTimerManager::FTimerHeapOrder::FTimerHeapOrder(const FStorageType & InStorage)
```

AST · строки 268–272

```
269 Инициализирует — : Storage(InStorage) , NumTimers(InStorage.Num())
271 Пустое тело функции.
```

<a id="sym-1502161"></a>

## UE::EventLoop::TTimerManager::FTimerHeapOrder::operator ()

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 274 · function

```
bool UE::EventLoop::TTimerManager::FTimerHeapOrder::operator ()(FInternalHandle LhsHandle,FInternalHandle RhsHandle) const
```

AST · строки 274–292

```
276 Объявляет — const FTimerData* LhsData = Storage.Find(LhsHandle);
277 Объявляет — const FTimerData* RhsData = Storage.Find(RhsHandle);
280 Если (LhsData == nullptr)
282   Возвращает true
286 Если (RhsData == nullptr)
288   Возвращает false
291 Возвращает LhsData->Expiration < RhsData->Expiration
```

<a id="sym-1502162"></a>

## UE::EventLoop::TTimerManager::Tick

Source/Runtime/Online/EventLoop/Public/EventLoop/EventLoopTimer.h, строка 311 · function

```
void UE::EventLoop::TTimerManager::Tick(FTimespan DeltaTime)
```

AST с фрагментами · строки 311–426

```
313 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TTimerManager_Tick)
315 Вызывает Traits::CheckIsManagerThread(Storage.IsManagerThread())
317 Записывает в bIsTicking значение true
318 Операция — ON_SCOPE_EXIT{ bIsTicking = false; }
321 Обновляет InternalTime операцией += с DeltaTime
324 Объявляет — FInternalHandleArryType AddedHandles;
325 Объявляет — FInternalHandleArryType RemovedHandles;
326 Вызывает Storage.Update(&AddedHandles, &RemovedHandles)
329 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TTimerManager_Tick_AddTimers)
334 Перебор — for (FInternalHandle InternalHandle : AddedHandles)
337   Если (FTimerData* TimerData = Storage.Find(InternalHandle))
339     Объявляет — const FTimespan EffectiveInitialRate = TimerData->FirstDelay ? *TimerData->FirstDelay : TimerData->Rate;
340     Записывает в TimerData->Expiration значение InternalTime + EffectiveInitialRate
341     Записывает в TimerData->Status значение ETimerStatus::Active
342     Вызывает ActiveTimerHeap.HeapPush(InternalHandle, FTimerHeapOrder(Storage))
348 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TTimerManager_Tick_RemoveTimers)
351 Перебор — for (FInternalHandle InternalHandle : RemovedHandles)
354   Объявляет — int32 InternalHandleIndex = ActiveTimerHeap.Find(InternalHandle);
355   Если (InternalHandleIndex != INDEX_NONE)
357     Вызывает ActiveTimerHeap.HeapRemoveAt(InternalHandleIndex, FTimerHeapOrder(Storage), EAllowShrinking::No)
363 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TTimerManager_Tick_RescheduleTimers)
366 Перебор — for (FInternalHandle InternalHandle : PendingRepeatTimers)
369   Если (FTimerData* TimerData = Storage.Find(InternalHandle))
371     Записывает в TimerData->Expiration значение InternalTime + TimerData->Rate
372     Записывает в TimerData->Status значение ETimerStatus::Active
373     Вызывает ActiveTimerHeap.HeapPush(InternalHandle, FTimerHeapOrder(Storage))
376 Вызывает PendingRepeatTimers.Empty()
380 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EventLoop_TTimerManager_Tick_RunTimers)
382 Цикл с условием — while (ActiveTimerHeap.Num() > 0)
384   Объявляет — FInternalHandle TopHandle = ActiveTimerHeap.HeapTop();
385   Объявляет — FTimerData* TimerData = Storage.Find(TopHandle);
388   Вызывает check(TimerData)
392   Если (TimerData->Status == ETimerStatus::PendingRemoval)
394     Объявляет — FInternalHandle TimerHandle;
395     Вызывает ActiveTimerHeap.HeapPop(TimerHandle, FTimerHeapOrder(Storage), EAllowShrinking::No)
396     Переходит к следующей итерации — continue;
399   Если (InternalTime >= TimerData->Expiration)
401     Объявляет — FInternalHandle TimerHandle;
402     Вызывает ActiveTimerHeap.HeapPop(TimerHandle, FTimerHeapOrder(Storage), EAllowShrinking::No)
405     Записывает в TimerData->Status значение ETimerStatus::Executing
406     Вызывает TimerData->Callback()
409     Если (TimerData->bRepeat)
411       Записывает в TimerData->Status значение ETimerStatus::PendingReschedule
412       Вызывает PendingRepeatTimers.Add(TimerHandle)
414     Иначе
417       Вызывает Storage.Remove(TopHandle)
420   Иначе
422     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1502163"></a>

## UE::EventLoop::IEventLoop::~IEventLoop

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 19 · prototype

```
UE::EventLoop::IEventLoop::~IEventLoop()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502164"></a>

## UE::EventLoop::IEventLoop::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 26 · prototype

```
bool UE::EventLoop::IEventLoop::Init()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502165"></a>

## UE::EventLoop::IEventLoop::RequestShutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 34 · prototype

```
void UE::EventLoop::IEventLoop::RequestShutdown(FOnShutdownComplete && OnShutdownComplete=FOnShutdownComplete ())
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502166"></a>

## UE::EventLoop::IEventLoop::SetTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 48 · prototype

```
FTimerHandle UE::EventLoop::IEventLoop::SetTimer(FTimerCallback && Callback,FTimespan InRate,bool InbRepeat=false,TOptional<FTimespan> InFirstDelay=TOptional<FTimespan> ())
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502167"></a>

## UE::EventLoop::IEventLoop::ClearTimer

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 59 · prototype

```
void UE::EventLoop::IEventLoop::ClearTimer(FTimerHandle & InHandle,FOnTimerCleared && OnTimerCleared=FOnTimerCleared ())
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502168"></a>

## UE::EventLoop::IEventLoop::PostAsyncTask

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 68 · prototype

```
void UE::EventLoop::IEventLoop::PostAsyncTask(FAsyncTask && Task)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502169"></a>

## UE::EventLoop::IEventLoop::Run

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 76 · prototype

```
void UE::EventLoop::IEventLoop::Run()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502170"></a>

## UE::EventLoop::IEventLoop::RunOnce

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 86 · prototype

```
bool UE::EventLoop::IEventLoop::RunOnce(FTimespan WaitTime)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502171"></a>

## UE::EventLoop::IEventLoop::GetLoopTime

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoop.h, строка 95 · prototype

```
FTimespan UE::EventLoop::IEventLoop::GetLoopTime() const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502172"></a>

## UE::EventLoop::ENUM_CLASS_FLAGS

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 25 · prototype

```
UE::EventLoop::ENUM_CLASS_FLAGS(EIOFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1502173"></a>

## UE::EventLoop::IIOManager::~IIOManager

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 44 · prototype

```
UE::EventLoop::IIOManager::~IIOManager()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502174"></a>

## UE::EventLoop::IIOManager::Init

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 52 · prototype

```
bool UE::EventLoop::IIOManager::Init()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502175"></a>

## UE::EventLoop::IIOManager::Shutdown

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 58 · prototype

```
void UE::EventLoop::IIOManager::Shutdown()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502176"></a>

## UE::EventLoop::IIOManager::Notify

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 66 · prototype

```
void UE::EventLoop::IIOManager::Notify()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502177"></a>

## UE::EventLoop::IIOManager::Poll

Source/Runtime/Online/EventLoop/Public/EventLoop/IEventLoopIOManager.h, строка 73 · prototype

```
void UE::EventLoop::IIOManager::Poll(FTimespan WaitTime)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502178"></a>

## closesocket

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/BSDSocketTypesPrivate.h, строка 53 · function

```
int32 closesocket(SOCKET Socket)
```

AST · строки 53–57

```
55 Вызывает shutdown(Socket, SHUT_RDWR)
56 Возвращает close(Socket)
```

<a id="sym-1502179"></a>

## UE::EventLoop::Handle

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopHandleTests.cpp, строка 22 · prototype

```
TResourceHandle<FTestHandleTraits> UE::EventLoop::Handle(TResourceHandle<FTestHandleTraits>::GenerateNewHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502180"></a>

## UE::EventLoop::Handle1

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopHandleTests.cpp, строка 38 · prototype

```
TResourceHandle<FCount1HandleTraits> UE::EventLoop::Handle1(TResourceHandle<FCount1HandleTraits>::GenerateNewHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502181"></a>

## UE::EventLoop::Handle2

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopHandleTests.cpp, строка 39 · prototype

```
TResourceHandle<FCount1HandleTraits> UE::EventLoop::Handle2(TResourceHandle<FCount1HandleTraits>::GenerateNewHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502182"></a>

## UE::EventLoop::Handle3

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopHandleTests.cpp, строка 40 · prototype

```
TResourceHandle<FCount2HandleTraits> UE::EventLoop::Handle3(TResourceHandle<FCount2HandleTraits>::GenerateNewHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502183"></a>

## UE::EventLoop::FBSDSocketFuncs::Open

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 18 · function

```
SOCKET UE::EventLoop::FBSDSocketFuncs::Open(int32 Family,int32 Type,int32 Protocol)
```

Возвращает результат socket с аргументами Family, Type, Protocol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает socket(Family, Type, Protocol)
```

<a id="sym-1502184"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 23 · function

```
void UE::EventLoop::FBSDSocketFuncs::Close(SOCKET Socket)
```

Передаёт управление closesocket с аргументами Socket. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает closesocket(Socket)
```

<a id="sym-1502185"></a>

## UE::EventLoop::FBSDSocketFuncs::SetSendBufferSize

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 28 · function

```
bool UE::EventLoop::FBSDSocketFuncs::SetSendBufferSize(SOCKET Socket,int32 Size)
```

AST · строки 28–38

```
30 Объявляет — SOCKLEN SizeSize = sizeof(int32);
31 Объявляет — bool bOk = setsockopt(Socket, SOL_SOCKET, SO_SNDBUF, (char*)&Size, sizeof(int32)) == 0;
34 Объявляет — int32 NewSize;
35 Вызывает getsockopt(Socket, SOL_SOCKET, SO_SNDBUF, (char*)&NewSize, &SizeSize)
37 Возвращает bOk && Size == NewSize
```

<a id="sym-1502186"></a>

## UE::EventLoop::FBSDSocketFuncs::SetRecvBufferSize

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 40 · function

```
bool UE::EventLoop::FBSDSocketFuncs::SetRecvBufferSize(SOCKET Socket,int32 Size)
```

AST · строки 40–50

```
42 Объявляет — SOCKLEN SizeSize = sizeof(int32);
43 Объявляет — bool bOk = setsockopt(Socket, SOL_SOCKET, SO_RCVBUF, (char*)&Size, sizeof(int32)) == 0;
46 Объявляет — int32 NewSize;
47 Вызывает getsockopt(Socket, SOL_SOCKET, SO_RCVBUF, (char*)&NewSize, &SizeSize)
49 Возвращает bOk && Size == NewSize
```

<a id="sym-1502187"></a>

## UE::EventLoop::FBSDSocketFuncs::SetNonBlocking

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 52 · function

```
bool UE::EventLoop::FBSDSocketFuncs::SetNonBlocking(SOCKET Socket,bool bIsNonBlocking)
```

AST · строки 52–64

```
54 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
55   Объявляет — u_long Value = bIsNonBlocking ? true : false;
56   Возвращает ioctlsocket(Socket, FIONBIO, &Value) == 0
57   Ветка препроцессора — #else
58     Объявляет — int Flags = fcntl(Socket, F_GETFL, 0);
60     Записывает в Flags значение bIsNonBlocking ? Flags | O_NONBLOCK : Flags ^ (Flags & O_NONBLOCK)
61     Объявляет — int err = fcntl(Socket, F_SETFL, Flags);
62     Возвращает (err == 0 ? true : false)
```

<a id="sym-1502188"></a>

## UE::EventLoop::FBSDSocketFuncs::SetReusePort

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 66 · function

```
bool UE::EventLoop::FBSDSocketFuncs::SetReusePort(SOCKET Socket,bool bIsReusePort)
```

AST · строки 66–72

```
68 Объявляет — int32 Resuse = bIsReusePort ? true : false;
69 Объявляет — bool bOk = setsockopt(Socket, SOL_SOCKET, SO_BROADCAST, (char*)&Resuse, sizeof(int32)) == 0;
70 Обновляет bOk операцией &= с setsockopt(Socket, SOL_SOCKET, SO_REUSEADDR, (char*)&Resuse, sizeof(int32)) == 0
71 Возвращает bOk
```

<a id="sym-1502189"></a>

## UE::EventLoop::FBSDSocketFuncs::BindLoopback

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 74 · function

```
bool UE::EventLoop::FBSDSocketFuncs::BindLoopback(SOCKET Socket)
```

AST · строки 74–82

```
76 Объявляет — sockaddr_in Addr;
77 Вызывает FMemory::Memzero(&Addr, sizeof(Addr))
78 Записывает в Addr.sin_addr.s_addr значение htonl(INADDR_LOOPBACK)
79 Записывает в Addr.sin_family значение AF_INET
81 Возвращает Bind(Socket, Addr)
```

<a id="sym-1502190"></a>

## UE::EventLoop::FBSDSocketFuncs::Bind

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 84 · function

```
bool UE::EventLoop::FBSDSocketFuncs::Bind(SOCKET Socket,const sockaddr_in & Addr)
```

AST · строки 84–87

```
86 Возвращает bind(Socket, (const sockaddr*)&Addr, sizeof(sockaddr_in)) == 0
```

<a id="sym-1502191"></a>

## UE::EventLoop::FBSDSocketFuncs::Listen

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 89 · function

```
bool UE::EventLoop::FBSDSocketFuncs::Listen(SOCKET Socket,int32 MaxBacklog)
```

AST · строки 89–92

```
91 Возвращает listen(Socket, MaxBacklog) == 0
```

<a id="sym-1502192"></a>

## UE::EventLoop::FBSDSocketFuncs::GetAddress

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 94 · function

```
bool UE::EventLoop::FBSDSocketFuncs::GetAddress(SOCKET Socket,sockaddr_in & OutAddr)
```

AST · строки 94–100

```
96 Объявляет — SOCKLEN Size = sizeof(sockaddr_in);
99 Возвращает getsockname(Socket, (sockaddr*)&OutAddr, &Size) == 0
```

<a id="sym-1502193"></a>

## UE::EventLoop::FBSDSocketFuncs::Connect

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 102 · function

```
bool UE::EventLoop::FBSDSocketFuncs::Connect(SOCKET Socket,const sockaddr_in & Addr)
```

AST · строки 102–113

```
104 Объявляет — SOCKLEN Size = sizeof(sockaddr_in);
105 Объявляет — int32 Return = connect(Socket, (const sockaddr*)&Addr, Size);
107 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
108 Вызывает check(SocketSubsystem)
109 Объявляет — ESocketErrors Error = SocketSubsystem->TranslateErrorCode(Return);
112 Возвращает ((Error == SE_NO_ERROR) || (Error == SE_EWOULDBLOCK) || (Error == SE_EINPROGRESS))
```

<a id="sym-1502194"></a>

## UE::EventLoop::FBSDSocketFuncs::Accept

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 115 · function

```
SOCKET UE::EventLoop::FBSDSocketFuncs::Accept(SOCKET Socket)
```

Возвращает результат accept с аргументами Socket, NULL, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает accept(Socket, NULL, NULL)
```

<a id="sym-1502195"></a>

## UE::EventLoop::FBSDSocketFuncs::Send

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 120 · function

```
bool UE::EventLoop::FBSDSocketFuncs::Send(SOCKET Socket,const uint8 * Data,int32 Count,int32 & BytesSent)
```

AST · строки 120–124

```
122 Записывает в BytesSent значение send(Socket,(const char*)Data,Count,0)
123 Возвращает BytesSent >= 0
```

<a id="sym-1502196"></a>

## UE::EventLoop::FBSDSocketFuncs::Recv

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 126 · function

```
bool UE::EventLoop::FBSDSocketFuncs::Recv(SOCKET Socket,uint8 * Data,int32 BufferSize,int32 & BytesRead)
```

AST · строки 126–154

```
128 Объявляет — int SocketType = 0;
129 Объявляет — SOCKLEN SocketTypeLength = sizeof(int32);
130 Если (getsockopt(Socket, SOL_SOCKET, SO_TYPE, (char*)&SocketType, &SocketTypeLength) == SOCKET_ERROR)
132   Возвращает false
135 Объявляет — bool bSuccess = false;
136 Объявляет — const bool bStreamSocket = (SocketType == SOCK_STREAM);
137 Записывает в BytesRead значение recv(Socket, (char*)Data, BufferSize, 0)
139 Если (BytesRead >= 0)
142   Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
144 Иначе
147   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
148   Вызывает check(SocketSubsystem)
149   Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(BytesRead) == SE_EWOULDBLOCK)
150   Записывает в BytesRead значение 0
153 Возвращает bSuccess
```

<a id="sym-1502197"></a>

## UE::EventLoop::FBSDSocketFuncs::SendTo

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 156 · function

```
bool UE::EventLoop::FBSDSocketFuncs::SendTo(SOCKET Socket,const uint8 * Data,int32 Count,int32 & BytesSent,const sockaddr_in & Addr)
```

AST · строки 156–162

```
158 Объявляет — SOCKLEN Size = sizeof(sockaddr_in);
160 Записывает в BytesSent значение sendto(Socket, (const char*)Data, Count, 0, (const sockaddr*)&(Addr), Size)
161 Возвращает BytesSent >= 0
```

<a id="sym-1502198"></a>

## UE::EventLoop::FBSDSocketFuncs::RecvFrom

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 164 · function

```
bool UE::EventLoop::FBSDSocketFuncs::RecvFrom(SOCKET Socket,uint8 * Data,int32 BufferSize,int32 & BytesRead,sockaddr_in & Addr)
```

AST · строки 164–195

```
166 Объявляет — int SocketType = 0;
167 Объявляет — SOCKLEN SocketTypeLength = sizeof(int32);
168 Если (getsockopt(Socket, SOL_SOCKET, SO_TYPE, (char*)&SocketType, &SocketTypeLength) == SOCKET_ERROR)
170   Возвращает false
173 Объявляет — bool bSuccess = false;
174 Объявляет — const bool bStreamSocket = (SocketType == SOCK_STREAM);
175 Объявляет — SOCKLEN Size = sizeof(sockaddr_in);
178 Записывает в BytesRead значение recvfrom(Socket, (char*)Data, BufferSize, 0, (sockaddr*)&Addr, &Size)
180 Если (BytesRead >= 0)
183   Записывает в bSuccess значение !bStreamSocket || (BytesRead > 0)
185 Иначе
187   Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
188   Вызывает check(SocketSubsystem)
190   Записывает в bSuccess значение bStreamSocket && (SocketSubsystem->TranslateErrorCode(BytesRead) == SE_EWOULDBLOCK)
191   Записывает в BytesRead значение 0
194 Возвращает bSuccess
```

<a id="sym-1502199"></a>

## UE::EventLoop::FMockEventLoop::FMockEventLoop

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 202 · prototype

```
UE::EventLoop::FMockEventLoop::FMockEventLoop()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502200"></a>

## UE::EventLoop::FMockEventLoop::~FMockEventLoop

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 203 · prototype

```
UE::EventLoop::FMockEventLoop::~FMockEventLoop()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502201"></a>

## UE::EventLoop::FMockEventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 204 · function

```
bool UE::EventLoop::FMockEventLoop::Init()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–204

```
204 Возвращает false
```

<a id="sym-1502202"></a>

## UE::EventLoop::FMockEventLoop::RequestShutdown

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 205 · function

```
void UE::EventLoop::FMockEventLoop::RequestShutdown(FOnShutdownComplete && OnShutdownComplete)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1502203"></a>

## UE::EventLoop::FMockEventLoop::SetTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 206 · function

```
FTimerHandle UE::EventLoop::FMockEventLoop::SetTimer(FTimerCallback && Callback,FTimespan InRate,bool InbRepeat,TOptional<FTimespan> InFirstDelay)
```

Возвращает результат FTimerHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–206

```
206 Возвращает FTimerHandle()
```

<a id="sym-1502204"></a>

## UE::EventLoop::FMockEventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 207 · function

```
void UE::EventLoop::FMockEventLoop::ClearTimer(FTimerHandle & InHandle,FOnTimerCleared && OnTimerCleared)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1502205"></a>

## UE::EventLoop::FMockEventLoop::PostAsyncTask

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 208 · function

```
void UE::EventLoop::FMockEventLoop::PostAsyncTask(FAsyncTask && Task)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-1502206"></a>

## UE::EventLoop::FMockEventLoop::Run

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 209 · function

```
void UE::EventLoop::FMockEventLoop::Run()
```

AST · строки 209–209

```
209 Пустое тело функции.
```

<a id="sym-1502207"></a>

## UE::EventLoop::FMockEventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 210 · function

```
bool UE::EventLoop::FMockEventLoop::RunOnce(FTimespan WaitTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 210–210

```
210 Возвращает false
```

<a id="sym-1502208"></a>

## UE::EventLoop::FMockEventLoop::GetLoopTime

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 211 · function

```
FTimespan UE::EventLoop::FMockEventLoop::GetLoopTime() const
```

Возвращает результат FTimespan без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает FTimespan()
```

<a id="sym-1502209"></a>

## UE::EventLoop::IOManager

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 217 · prototype

```
FIOManagerBSDSocketSelect UE::EventLoop::IOManager(MockEventLoop,FIOManagerBSDSocketSelect::FParams ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502210"></a>

## UE::EventLoop::check

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 222 · prototype

```
UE::EventLoop::check(SocketSubsystem)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502211"></a>

## UE::EventLoop::Notify

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 237 · prototype

```
IOManager. UE::EventLoop::Notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502212"></a>

## UE::EventLoop::AddDefaulted

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 248 · prototype

```
WriteBuffer. UE::EventLoop::AddDefaulted(WriteBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502213"></a>

## UE::EventLoop::AddDefaulted

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 253 · prototype

```
ReadBuffer. UE::EventLoop::AddDefaulted(ReadBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502214"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 262 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetSendBufferSize (ListenSocket,SocketSendBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502215"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 263 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetRecvBufferSize (ListenSocket,SocketReceiveBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502216"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 264 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (ListenSocket,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502217"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 265 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::BindLoopback (ListenSocket))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502218"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 269 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::GetAddress (ListenSocket,HostAddr))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502219"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 274 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetSendBufferSize (RemoteSocket1,SocketSendBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502220"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 275 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetRecvBufferSize (RemoteSocket1,SocketReceiveBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502221"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 276 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (RemoteSocket1,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502222"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 277 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::Connect (RemoteSocket1,HostAddr))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502223"></a>

## UE::EventLoop::__anone6383dec0102

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 302 · function

```
UE::EventLoop::__anone6383dec0102(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 302–307

```
302 Захват лямбды — [&]
303 Записывает в TriggeredSocket значение Socket
304 Записывает в TriggeredStatus значение Status
305 Записывает в TriggeredFlags значение SignaledFlags
306 Операция — ++CallbackTriggerCount
```

<a id="sym-1502224"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 313 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. No events triggered when no data has arrived at the socket.
```

<a id="sym-1502225"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 323 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502226"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 330 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
4. See that socket still has a read event.
```

<a id="sym-1502227"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 343 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502228"></a>

## UE::EventLoop::__anone6383dec0202

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 357 · function

```
UE::EventLoop::__anone6383dec0202(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 357–362

```
357 Захват лямбды — [&]
358 Записывает в TriggeredSocket значение Socket
359 Записывает в TriggeredStatus значение Status
360 Записывает в TriggeredFlags значение SignaledFlags
361 Операция — ++CallbackTriggerCount
```

<a id="sym-1502229"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 368 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. See that socket has a write event.
```

<a id="sym-1502230"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 380 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
3. See that socket no longer has a write event.
```

<a id="sym-1502231"></a>

## UE::EventLoop::__anone6383dec0302

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 411 · function

```
UE::EventLoop::__anone6383dec0302(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 411–416

```
411 Захват лямбды — [&]
412 Записывает в TriggeredSocket значение Socket
413 Записывает в TriggeredStatus значение Status
414 Записывает в TriggeredFlags значение SignaledFlags
415 Операция — ++CallbackTriggerCount
```

<a id="sym-1502232"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 422 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. No events triggered when no data has arrived at the socket.
```

<a id="sym-1502233"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 426 · prototype

```
UE::EventLoop::CHECK(EnumHasAnyFlags (TriggeredFlags,EIOFlags::Write))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502234"></a>

## UE::EventLoop::EnumHasAnyFlags

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 427 · prototype

```
CHECK (!) UE::EventLoop::EnumHasAnyFlags(TriggeredFlags,EIOFlags::Read)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502235"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 435 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
3. See that socket has a read event.
```

<a id="sym-1502236"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 439 · prototype

```
UE::EventLoop::CHECK(EnumHasAnyFlags (TriggeredFlags,EIOFlags::Write))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502237"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 440 · prototype

```
UE::EventLoop::CHECK(EnumHasAnyFlags (TriggeredFlags,EIOFlags::Read))
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502238"></a>

## UE::EventLoop::__anone6383dec0402

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 453 · function

```
UE::EventLoop::__anone6383dec0402(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 453–458

```
453 Захват лямбды — [&]
454 Записывает в TriggeredSocket значение Socket
455 Записывает в TriggeredStatus значение Status
456 Записывает в TriggeredFlags значение SignaledFlags
457 Операция — ++CallbackTriggerCount
```

<a id="sym-1502239"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 464 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. No events triggered when no data has arrived at the socket.
```

<a id="sym-1502240"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 473 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
3. See that socket has a read event.
```

<a id="sym-1502241"></a>

## UE::EventLoop::GetIOAccess

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 480 · prototype

```
IOManager. UE::EventLoop::GetIOAccess()
```

Комментарий исходника

```
4. Cancel the request.
```

<a id="sym-1502242"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 483 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
5. See that event is not triggered.
```

<a id="sym-1502243"></a>

## UE::EventLoop::__anone6383dec0502

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 497 · function

```
UE::EventLoop::__anone6383dec0502(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 497–502

```
497 Захват лямбды — [&]
498 Записывает в TriggeredSocket значение Socket
499 Записывает в TriggeredStatus значение Status
500 Записывает в TriggeredFlags значение SignaledFlags
501 Операция — ++CallbackTriggerCount
```

<a id="sym-1502244"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 508 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. See that socket has a write event.
```

<a id="sym-1502245"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 519 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
3. See that socket no longer has a write event.
```

<a id="sym-1502246"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 523 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(RemoteSocket1)
```

Комментарий исходника

```
4. Close the remote end of the connection.
```

<a id="sym-1502247"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 526 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
5. See that socket now has a write event.
```

<a id="sym-1502248"></a>

## UE::EventLoop::__anone6383dec0602

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 544 · function

```
UE::EventLoop::__anone6383dec0602(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 544–549

```
544 Захват лямбды — [&]
545 Записывает в TriggeredSocket значение Socket
546 Записывает в TriggeredStatus значение Status
547 Записывает в TriggeredFlags значение SignaledFlags
548 Операция — ++CallbackTriggerCount1
```

<a id="sym-1502249"></a>

## UE::EventLoop::__anone6383dec0702

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 557 · function

```
UE::EventLoop::__anone6383dec0702(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 557–562

```
557 Захват лямбды — [&]
558 Записывает в TriggeredSocket значение Socket
559 Записывает в TriggeredStatus значение Status
560 Записывает в TriggeredFlags значение SignaledFlags
561 Операция — ++CallbackTriggerCount2
```

<a id="sym-1502250"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 567 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502251"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 579 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetSendBufferSize (RemoteSocket2,SocketSendBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502252"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 580 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetRecvBufferSize (RemoteSocket2,SocketReceiveBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502253"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 581 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (RemoteSocket2,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502254"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 582 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::Connect (RemoteSocket2,HostAddr))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502255"></a>

## UE::EventLoop::__anone6383dec0802

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 604 · function

```
UE::EventLoop::__anone6383dec0802(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 604–609

```
604 Захват лямбды — [&]
605 Записывает в TriggeredSocket1 значение Socket
606 Записывает в TriggeredStatus1 значение Status
607 Записывает в TriggeredFlags1 значение SignaledFlags
608 Операция — ++CallbackTriggerCount1
```

<a id="sym-1502256"></a>

## UE::EventLoop::__anone6383dec0902

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 620 · function

```
UE::EventLoop::__anone6383dec0902(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 620–625

```
620 Захват лямбды — [&]
621 Записывает в TriggeredSocket2 значение Socket
622 Записывает в TriggeredStatus2 значение Status
623 Записывает в TriggeredFlags2 значение SignaledFlags
624 Операция — ++CallbackTriggerCount2
```

<a id="sym-1502257"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 630 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. No events triggered when no data has arrived at the socket.
```

<a id="sym-1502258"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 641 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502259"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 649 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
4. See that socket still has a read event.
```

<a id="sym-1502260"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 663 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502261"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 668 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(RemoteSocket2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502262"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 669 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(LocalSocket2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502263"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 678 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (LocalSocket2,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502264"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 679 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::BindLoopback (LocalSocket2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502265"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 682 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::GetAddress (LocalSocket2,HostAddr2))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502266"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 687 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetSendBufferSize (RemoteSocket2,SocketSendBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502267"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 688 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetRecvBufferSize (RemoteSocket2,SocketReceiveBufferSize))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502268"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 689 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (RemoteSocket2,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502269"></a>

## UE::EventLoop::__anone6383dec0a02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 700 · function

```
UE::EventLoop::__anone6383dec0a02(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 700–705

```
700 Захват лямбды — [&]
701 Записывает в TriggeredSocket1 значение Socket
702 Записывает в TriggeredStatus1 значение Status
703 Записывает в TriggeredFlags1 значение SignaledFlags
704 Операция — ++CallbackTriggerCount1
```

<a id="sym-1502270"></a>

## UE::EventLoop::__anone6383dec0b02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 716 · function

```
UE::EventLoop::__anone6383dec0b02(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 716–721

```
716 Захват лямбды — [&]
717 Записывает в TriggeredSocket2 значение Socket
718 Записывает в TriggeredStatus2 значение Status
719 Записывает в TriggeredFlags2 значение SignaledFlags
720 Операция — ++CallbackTriggerCount2
```

<a id="sym-1502271"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 726 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
1. No events triggered when no data has arrived at the socket.
```

<a id="sym-1502272"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 736 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
3. See that socket has a read event.
```

<a id="sym-1502273"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 749 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
5. See that both sockets have a read event.
```

<a id="sym-1502274"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 765 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Комментарий исходника

```
6. See that the UDP socket still has a read event.
```

<a id="sym-1502275"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 773 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(RemoteSocket2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502276"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 774 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(LocalSocket2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502277"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 777 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(ListenSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502278"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 778 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(RemoteSocket1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502279"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 779 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(LocalSocket1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502280"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 796 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (BaseSocket,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502281"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 797 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetReusePort (BaseSocket,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502282"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 798 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::BindLoopback (BaseSocket))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502283"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 802 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::GetAddress (BaseSocket,BaseAddr))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502284"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 809 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetNonBlocking (Socket,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502285"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 810 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::SetReusePort (Socket,true))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502286"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 811 · prototype

```
UE::EventLoop::REQUIRE(FBSDSocketFuncs::Bind (Socket,BaseAddr))
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502287"></a>

## UE::EventLoop::Add

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 812 · prototype

```
Sockets. UE::EventLoop::Add(Socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502288"></a>

## UE::EventLoop::__anone6383dec0c02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 817 · function

```
UE::EventLoop::__anone6383dec0c02(SOCKET Socket, ESocketIoRequestStatus Status, EIOFlags SignaledFlags)
```

Лямбда AST · строки 817–819

```
817 Захват лямбды — [&CallbackData]
818 Вызывает CallbackData.Add({Socket, Status, SignaledFlags})
```

<a id="sym-1502289"></a>

## UE::EventLoop::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 823 · prototype

```
IOManager. UE::EventLoop::Poll(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502290"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 840 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(Socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502291"></a>

## UE::EventLoop::FBSDSocketFuncs::Close

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 843 · prototype

```
UE::EventLoop::FBSDSocketFuncs::Close(BaseSocket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502292"></a>

## UE::EventLoop::Shutdown

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopIOManagerBSDSocketSelectTests.cpp, строка 846 · prototype

```
IOManager. UE::EventLoop::Shutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502293"></a>

## UE::EventLoop::GetRequiredModules

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopLLTModule.cpp, строка 13 · function

```
TArray<FString> UE::EventLoop::GetRequiredModules()
```

AST · строки 13–21

```
15 Объявляет — static TArray<FString> Modules({ FString("EventLoop"), FString("Sockets") });
20 Возвращает Modules
```

<a id="sym-1502294"></a>

## UE::EventLoop::InitializeEventLoopTests

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopLLTModule.cpp, строка 23 · function

```
void UE::EventLoop::InitializeEventLoopTests()
```

AST · строки 23–29

```
25 Перебор — for (const FString& ModuleName : GetRequiredModules())
27   Вызывает FModuleManager::LoadModulePtr<IModuleInterface>(*ModuleName)
```

<a id="sym-1502295"></a>

## UE::EventLoop::CleanupEventLoopTests

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopLLTModule.cpp, строка 31 · function

```
void UE::EventLoop::CleanupEventLoopTests()
```

AST · строки 31–40

```
33 Перебор — for (const FString& ModuleName : GetRequiredModules())
35   Если (IModuleInterface* Module = FModuleManager::Get().GetModule(*ModuleName))
37     Вызывает Module->ShutdownModule()
```

<a id="sym-1502296"></a>

## UE::EventLoop::EventLoopTestGlobalSetup::EventLoopTestGlobalSetup

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopLLTModule.cpp, строка 45 · function

```
UE::EventLoop::EventLoopTestGlobalSetup::EventLoopTestGlobalSetup()
```

AST · строки 45–49

```
47 Вызывает FTestDelegates::GetGlobalSetup().BindStatic(&InitializeEventLoopTests)
48 Вызывает FTestDelegates::GetGlobalTeardown().BindStatic(&CleanupEventLoopTests)
```

<a id="sym-1502297"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::GetCurrentThreadId

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 16 · function

```
uint32 UE::EventLoop::FMockEventLoopManagedStorageTraits::GetCurrentThreadId()
```

AST · строки 16–19

```
18 Возвращает CurrentThreadId
```

<a id="sym-1502298"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::IsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 21 · function

```
bool UE::EventLoop::FMockEventLoopManagedStorageTraits::IsManagerThread(uint32 ManagerThreadId)
```

AST · строки 21–24

```
23 Возвращает ManagerThreadId == GetCurrentThreadId()
```

<a id="sym-1502299"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::CheckNotInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 26 · function

```
void UE::EventLoop::FMockEventLoopManagedStorageTraits::CheckNotInitialized(uint32 ManagerThreadId)
```

AST · строки 26–29

```
28 Записывает в bCheckNotInitializedTriggered значение (ManagerThreadId != 0)
```

<a id="sym-1502300"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::CheckIsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 31 · function

```
void UE::EventLoop::FMockEventLoopManagedStorageTraits::CheckIsManagerThread(uint32 ManagerThreadId)
```

AST · строки 31–34

```
33 Записывает в bCheckIsManagerThreadTriggered значение !IsManagerThread(ManagerThreadId)
```

<a id="sym-1502301"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 40 · function

```
void UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions()
```

AST · строки 40–45

```
42 Записывает в CurrentThreadId значение 1
43 Записывает в bCheckNotInitializedTriggered значение false
44 Записывает в bCheckIsManagerThreadTriggered значение false
```

<a id="sym-1502302"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 60 · prototype

```
UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502303"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 73 · prototype

```
ManagedStorage. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502304"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 79 · prototype

```
ManagedStorage. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502305"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 80 · prototype

```
ManagedStorage. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502306"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 81 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckNotInitializedTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502307"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 86 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502308"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 87 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502309"></a>

## UE::EventLoop::Num

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 94 · prototype

```
ManagedStorage. UE::EventLoop::Num()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502310"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 95 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502311"></a>

## UE::EventLoop::IsEmpty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 101 · prototype

```
ManagedStorage. UE::EventLoop::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502312"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 102 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502313"></a>

## UE::EventLoop::begin

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 107 · prototype

```
ManagedStorage. UE::EventLoop::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502314"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 108 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502315"></a>

## UE::EventLoop::begin

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 113 · prototype

```
ConstManagedStorage. UE::EventLoop::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502316"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 114 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502317"></a>

## UE::EventLoop::end

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 119 · prototype

```
ManagedStorage. UE::EventLoop::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502318"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 120 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502319"></a>

## UE::EventLoop::end

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 125 · prototype

```
ConstManagedStorage. UE::EventLoop::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502320"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 126 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502321"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 131 · prototype

```
ManagedStorage. UE::EventLoop::Find(FMockStorageExternalHandle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502322"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 132 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502323"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 137 · prototype

```
ConstManagedStorage. UE::EventLoop::Find(FMockStorageExternalHandle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502324"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 138 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502325"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 143 · prototype

```
ManagedStorage. UE::EventLoop::Find(FMockStorageInternalHandle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502326"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 144 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502327"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 149 · prototype

```
ConstManagedStorage. UE::EventLoop::Find(FMockStorageInternalHandle ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502328"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 150 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502329"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 158 · prototype

```
ManagedStorage. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502330"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 162 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502331"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 169 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502332"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 170 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502333"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 190 · prototype

```
AddedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502334"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 202 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle1)
```

Комментарий исходника

```
Request to remove element.
```

<a id="sym-1502335"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 208 · prototype

```
RemovedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502336"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 221 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502337"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 223 · prototype

```
AddedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502338"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 224 · prototype

```
RemovedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502339"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 239 · prototype

```
ManagedStorage. UE::EventLoop::Remove(StaleHandle1)
```

Комментарий исходника

```
Try to remove an element using a stale handle.
```

<a id="sym-1502340"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 240 · prototype

```
RemovedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502341"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 246 · prototype

```
ManagedStorage. UE::EventLoop::Remove(InvalidHandle)
```

Комментарий исходника

```
Try to remove an element using an invalid handle.
```

<a id="sym-1502342"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 247 · prototype

```
RemovedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502343"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 253 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle2)
```

Комментарий исходника

```
Remove second element.
```

<a id="sym-1502344"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 254 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502345"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 296 · prototype

```
UE::EventLoop::CHECK(bHandle1Tested)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502346"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 297 · prototype

```
UE::EventLoop::CHECK(bHandle2Tested)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502347"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 311 · prototype

```
UE::EventLoop::REQUIRE(Element1)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502348"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 316 · prototype

```
UE::EventLoop::REQUIRE(Element2)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502349"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 320 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle1)
```

Комментарий исходника

```
Remove elements.
```

<a id="sym-1502350"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 321 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502351"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 322 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502352"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 371 · prototype

```
UE::EventLoop::CHECK(bHandle1Tested)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502353"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 372 · prototype

```
UE::EventLoop::CHECK(bHandle2Tested)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502354"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 375 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle1)
```

Комментарий исходника

```
Remove elements.
```

<a id="sym-1502355"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 376 · prototype

```
ManagedStorage. UE::EventLoop::Remove(Handle2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502356"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 377 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502357"></a>

## UE::EventLoop::Empty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 400 · prototype

```
AddedHandles. UE::EventLoop::Empty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502358"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 408 · prototype

```
ManagedStorage. UE::EventLoop::Remove(ExternalHandle2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502359"></a>

## UE::EventLoop::Update

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 409 · prototype

```
ManagedStorage. UE::EventLoop::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502360"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 417 · prototype

```
UE::EventLoop::REQUIRE(Element)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502361"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 422 · prototype

```
UE::EventLoop::REQUIRE(Element)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502362"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 440 · prototype

```
UE::EventLoop::REQUIRE(Element)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502363"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 445 · prototype

```
UE::EventLoop::REQUIRE(Element)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502364"></a>

## UE::EventLoop::Remove

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 461 · prototype

```
ManagedStorage. UE::EventLoop::Remove(ExternalHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502365"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 502 · prototype

```
UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502366"></a>

## UE::EventLoop::Num

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 507 · prototype

```
ManagedStorage. UE::EventLoop::Num()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502367"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 508 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502368"></a>

## UE::EventLoop::IsEmpty

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 513 · prototype

```
ManagedStorage. UE::EventLoop::IsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502369"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 514 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502370"></a>

## UE::EventLoop::begin

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 519 · prototype

```
ManagedStorage. UE::EventLoop::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502371"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 520 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502372"></a>

## UE::EventLoop::begin

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 525 · prototype

```
ConstManagedStorage. UE::EventLoop::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502373"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 526 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502374"></a>

## UE::EventLoop::end

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 531 · prototype

```
ManagedStorage. UE::EventLoop::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502375"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 532 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502376"></a>

## UE::EventLoop::end

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 537 · prototype

```
ConstManagedStorage. UE::EventLoop::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502377"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 538 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502378"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 543 · prototype

```
ManagedStorage. UE::EventLoop::Find(ExternalHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502379"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 544 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502380"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 549 · prototype

```
ConstManagedStorage. UE::EventLoop::Find(ExternalHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502381"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 550 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502382"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 555 · prototype

```
ManagedStorage. UE::EventLoop::Find(InternalHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502383"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 556 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502384"></a>

## UE::EventLoop::Find

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 561 · prototype

```
ConstManagedStorage. UE::EventLoop::Find(InternalHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502385"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 562 · prototype

```
UE::EventLoop::CHECK(FMockEventLoopManagedStorageTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502386"></a>

## UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 590 · prototype

```
UE::EventLoop::FMockEventLoopManagedStorageTraits::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502387"></a>

## UE::EventLoop::FManagedData::FManagedData

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 594 · prototype

```
UE::EventLoop::FManagedData::FManagedData(const FManagedData &)
```

Явное объявление · строки 594–594

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502388"></a>

## UE::EventLoop::FManagedData::operator =

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 595 · prototype

```
FManagedData & UE::EventLoop::FManagedData::operator =(const FManagedData &)
```

Явное объявление · строки 595–595

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502389"></a>

## UE::EventLoop::FManagedData::FManagedData

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 597 · function

```
UE::EventLoop::FManagedData::FManagedData()
```

AST · строки 597–600

```
598 Инициализирует — : IntValue(0)
599 Пустое тело функции.
```

<a id="sym-1502390"></a>

## UE::EventLoop::FManagedData::FManagedData

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 602 · function

```
UE::EventLoop::FManagedData::FManagedData(FManagedData && Other)
```

AST · строки 602–605

```
603 Инициализирует — : IntValue(MoveTemp(Other.IntValue))
604 Пустое тело функции.
```

<a id="sym-1502391"></a>

## UE::EventLoop::FManagedData::operator =

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 607 · function

```
FManagedData & UE::EventLoop::FManagedData::operator =(FManagedData && Other)
```

Границы Ctags · строки 607–611

```
609 Записывает в IntValue значение MoveTemp(Other.IntValue)
610 Возвращает *this
```

<a id="sym-1502392"></a>

## UE::EventLoop::REQUIRE

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopManagedStorageTests.cpp, строка 642 · prototype

```
UE::EventLoop::REQUIRE(FoundManagedData)
```

[Одноимённые определения макроса](macros.md#macro-1728)

Употребления имени в той же области · [строка 522](symbols-1503.md#sym-1502552)

<a id="sym-1502393"></a>

## UE::EventLoop::FEventLoopMockTraits::GetCurrentThreadId

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 17 · function

```
uint32 UE::EventLoop::FEventLoopMockTraits::GetCurrentThreadId()
```

AST · строки 17–20

```
19 Возвращает CurrentThreadId
```

<a id="sym-1502394"></a>

## UE::EventLoop::FEventLoopMockTraits::GetCurrentTime

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 22 · function

```
FTimespan UE::EventLoop::FEventLoopMockTraits::GetCurrentTime()
```

AST · строки 22–25

```
24 Возвращает CurrentTime
```

<a id="sym-1502395"></a>

## UE::EventLoop::FEventLoopMockTraits::IsEventLoopThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 27 · function

```
bool UE::EventLoop::FEventLoopMockTraits::IsEventLoopThread(uint32 EventLoopThreadId)
```

AST · строки 27–30

```
29 Возвращает EventLoopThreadId == GetCurrentThreadId()
```

<a id="sym-1502396"></a>

## UE::EventLoop::FEventLoopMockTraits::IsInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 32 · function

```
bool UE::EventLoop::FEventLoopMockTraits::IsInitialized(uint32 EventLoopThreadId)
```

AST · строки 32–35

```
34 Возвращает (EventLoopThreadId != 0)
```

<a id="sym-1502397"></a>

## UE::EventLoop::FEventLoopMockTraits::CheckInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 37 · function

```
void UE::EventLoop::FEventLoopMockTraits::CheckInitialized(uint32 EventLoopThreadId)
```

AST · строки 37–40

```
39 Записывает в bCheckInitializedTriggered значение (EventLoopThreadId == 0)
```

<a id="sym-1502398"></a>

## UE::EventLoop::FEventLoopMockTraits::CheckNotInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 42 · function

```
void UE::EventLoop::FEventLoopMockTraits::CheckNotInitialized(uint32 EventLoopThreadId)
```

AST · строки 42–45

```
44 Записывает в bCheckNotInitializedTriggered значение (EventLoopThreadId != 0)
```

<a id="sym-1502399"></a>

## UE::EventLoop::FEventLoopMockTraits::CheckIsEventLoopThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 47 · function

```
void UE::EventLoop::FEventLoopMockTraits::CheckIsEventLoopThread(uint32 EventLoopThreadId)
```

AST · строки 47–50

```
49 Записывает в bCheckIsEventLoopThreadTriggered значение !IsEventLoopThread(EventLoopThreadId)
```

<a id="sym-1502400"></a>

## UE::EventLoop::FEventLoopMockTraits::IsShutdownRequested

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 52 · function

```
bool UE::EventLoop::FEventLoopMockTraits::IsShutdownRequested(bool bInShutdownRequested)
```

AST · строки 52–55

```
54 Возвращает bShutdownRequested || bInShutdownRequested
```

<a id="sym-1502401"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::CheckIsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 59 · function

```
void UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::CheckIsManagerThread(bool bIsManagerThread)
```

AST · строки 59–62

```
61 Записывает в bCheckIsManagerThreadTriggered значение !bIsManagerThread
```

<a id="sym-1502402"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::GetCurrentThreadId

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 69 · function

```
uint32 UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::GetCurrentThreadId()
```

AST · строки 69–72

```
71 Возвращает CurrentThreadId
```

<a id="sym-1502403"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::IsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 74 · function

```
bool UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::IsManagerThread(uint32 ManagerThreadId)
```

AST · строки 74–77

```
76 Возвращает ManagerThreadId == GetCurrentThreadId()
```

<a id="sym-1502404"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::CheckNotInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 79 · function

```
void UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::CheckNotInitialized(uint32 ManagerThreadId)
```

AST · строки 79–82

```
81 Записывает в bCheckNotInitializedTriggered значение (ManagerThreadId != 0)
```

<a id="sym-1502405"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::CheckIsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 84 · function

```
void UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::CheckIsManagerThread(uint32 ManagerThreadId)
```

AST · строки 84–87

```
86 Записывает в bCheckIsManagerThreadTriggered значение !IsManagerThread(ManagerThreadId)
```

<a id="sym-1502406"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 93 · function

```
void UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::FStorageTraits::ResetTestConditions()
```

AST · строки 93–98

```
95 Записывает в CurrentThreadId значение 1
96 Записывает в bCheckNotInitializedTriggered значение false
97 Записывает в bCheckIsManagerThreadTriggered значение false
```

<a id="sym-1502407"></a>

## UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 105 · function

```
void UE::EventLoop::FEventLoopMockTraits::FTimerManagerTraits::ResetTestConditions()
```

AST · строки 105–109

```
107 Вызывает FStorageTraits::ResetTestConditions()
108 Записывает в bCheckIsManagerThreadTriggered значение false
```

<a id="sym-1502408"></a>

## UE::EventLoop::FEventLoopMockTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 114 · function

```
void UE::EventLoop::FEventLoopMockTraits::ResetTestConditions()
```

AST · строки 114–123

```
116 Вызывает FTimerManagerTraits::ResetTestConditions()
117 Записывает в CurrentThreadId значение 1
118 Записывает в CurrentTime значение FTimespan::Zero()
119 Записывает в bCheckInitializedTriggered значение false
120 Записывает в bCheckNotInitializedTriggered значение false
121 Записывает в bCheckIsEventLoopThreadTriggered значение false
122 Записывает в bShutdownRequested значение false
```

<a id="sym-1502409"></a>

## UE::EventLoop::FIOManagerMock::FIOManagerMock

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 159 · function

```
UE::EventLoop::FIOManagerMock::FIOManagerMock(IEventLoop &,FParams &&)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-1502410"></a>

## UE::EventLoop::FIOManagerMock::~FIOManagerMock

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 163 · prototype

```
UE::EventLoop::FIOManagerMock::~FIOManagerMock()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502411"></a>

## UE::EventLoop::FIOManagerMock::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 165 · function

```
bool UE::EventLoop::FIOManagerMock::Init()
```

AST · строки 165–169

```
167 Записывает в bHasInitialized значение true
168 Возвращает bInitReturnValue
```

<a id="sym-1502412"></a>

## UE::EventLoop::FIOManagerMock::Shutdown

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 171 · function

```
void UE::EventLoop::FIOManagerMock::Shutdown()
```

Выполняет присваивание bHasShutdown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–174

```
173 Записывает в bHasShutdown значение true
```

<a id="sym-1502413"></a>

## UE::EventLoop::FIOManagerMock::Notify

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 176 · function

```
void UE::EventLoop::FIOManagerMock::Notify()
```

Выполняет присваивание bHasNotified из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в bHasNotified значение true
```

<a id="sym-1502414"></a>

## UE::EventLoop::FIOManagerMock::Poll

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 181 · function

```
void UE::EventLoop::FIOManagerMock::Poll(FTimespan WaitTime)
```

AST · строки 181–185

```
183 Вызывает CHECK(bHasNotified == bExpectedNotify)
184 Вызывает CHECK(WaitTime == ExpectedWaitTime)
```

<a id="sym-1502415"></a>

## UE::EventLoop::FIOManagerMock::GetIOAccess

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 187 · function

```
FIOAccess & UE::EventLoop::FIOManagerMock::GetIOAccess()
```

Границы Ctags · строки 187–190

```
189 Возвращает IOAccess
```

<a id="sym-1502416"></a>

## UE::EventLoop::FIOManagerMock::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 192 · function

```
void UE::EventLoop::FIOManagerMock::ResetTestConditions()
```

AST · строки 192–200

```
194 Записывает в bHasInitialized значение false
195 Записывает в bInitReturnValue значение true
196 Записывает в bHasNotified значение false
197 Записывает в bExpectedNotify значение false
198 Записывает в bHasShutdown значение false
199 Записывает в ExpectedWaitTime значение FTimespan::Zero()
```

<a id="sym-1502417"></a>

## UE::EventLoop::FIOManagerMock::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 221 · prototype

```
UE::EventLoop::FIOManagerMock::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502418"></a>

## UE::EventLoop::FEventLoopMockTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 222 · prototype

```
UE::EventLoop::FEventLoopMockTraits::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502419"></a>

## UE::EventLoop::InfiniteWait

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 225 · prototype

```
const FTimespan UE::EventLoop::InfiniteWait(std::numeric_limits<int64>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502420"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 232 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502421"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 234 · prototype

```
UE::EventLoop::CHECK(FIOManagerMock::bHasInitialized)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502422"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 239 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502423"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 240 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502424"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 241 · prototype

```
UE::EventLoop::CHECK(FEventLoopMockTraits::bCheckNotInitializedTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502425"></a>

## UE::EventLoop::Run

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 249 · prototype

```
EventLoop. UE::EventLoop::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502426"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 250 · prototype

```
UE::EventLoop::CHECK(FEventLoopMockTraits::bCheckInitializedTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502427"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 257 · prototype

```
EventLoop. UE::EventLoop::RunOnce(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502428"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 258 · prototype

```
UE::EventLoop::CHECK(FEventLoopMockTraits::bCheckInitializedTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502429"></a>

## UE::EventLoop::RequestShutdown

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 263 · prototype

```
EventLoop. UE::EventLoop::RequestShutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502430"></a>

## UE::EventLoop::__anon2512aaf70102

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 279 · function

```
UE::EventLoop::__anon2512aaf70102()
```

Лямбда AST · строки 279–279

```
279 Захват лямбды — [&bTimerRan]
279 Записывает в bTimerRan значение true
```

<a id="sym-1502431"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 299 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502432"></a>

## UE::EventLoop::__anon2512aaf70202

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 305 · function

```
UE::EventLoop::__anon2512aaf70202()
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [&bTimerRan]
305 Записывает в bTimerRan значение true
```

<a id="sym-1502433"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 308 · prototype

```
EventLoop. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502434"></a>

## UE::EventLoop::__anon2512aaf70302

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 333 · function

```
UE::EventLoop::__anon2512aaf70302()
```

Лямбда AST · строки 333–333

```
333 Захват лямбды — [&bTaskTriggered]
333 Записывает в bTaskTriggered значение true
```

<a id="sym-1502435"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 345 · prototype

```
UE::EventLoop::CHECK(bTaskTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502436"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 357 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502437"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 363 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502438"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 367 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502439"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 371 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502440"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 377 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502441"></a>

## UE::EventLoop::GetLoopTime

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 379 · prototype

```
EventLoop. UE::EventLoop::GetLoopTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502442"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 380 · prototype

```
UE::EventLoop::CHECK(FEventLoopMockTraits::bCheckIsEventLoopThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502443"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 385 · prototype

```
EventLoop. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502444"></a>

## UE::EventLoop::Run

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 392 · prototype

```
EventLoop. UE::EventLoop::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502445"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 419 · prototype

```
UE::EventLoop::CHECK(FIOManagerMock::bHasShutdown)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502446"></a>

## UE::EventLoop::__anon2512aaf70402

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 428 · function

```
UE::EventLoop::__anon2512aaf70402()
```

Лямбда AST · строки 428–428

```
428 Захват лямбды — [&]
428 Записывает в bTimerRan значение true
```

<a id="sym-1502447"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 429 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502448"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 438 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502449"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 439 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502450"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 445 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502451"></a>

## UE::EventLoop::__anon2512aaf70502

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 454 · function

```
UE::EventLoop::__anon2512aaf70502()
```

Лямбда AST · строки 454–454

```
454 Захват лямбды — [&]
454 Записывает в bTimerRan значение true
```

<a id="sym-1502452"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 455 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502453"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 464 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502454"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 465 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502455"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 471 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502456"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 472 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502457"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 481 · prototype

```
EventLoop. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502458"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 482 · prototype

```
EventLoop. UE::EventLoop::RunOnce(FIOManagerMock::ExpectedWaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502459"></a>

## UE::EventLoop::__anon2512aaf70602

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 494 · function

```
UE::EventLoop::__anon2512aaf70602()
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — [&bTaskRan]
494 Записывает в bTaskRan значение true
```

<a id="sym-1502460"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 495 · prototype

```
EventLoop. UE::EventLoop::RunOnce(FIOManagerMock::ExpectedWaitTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502461"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 499 · prototype

```
UE::EventLoop::CHECK(bTaskRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502462"></a>

## UE::EventLoop::__anon2512aaf70702

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 510 · function

```
UE::EventLoop::__anon2512aaf70702()
```

Лямбда AST · строки 510–510

```
510 Захват лямбды — [&bShutdownCompleted]
510 Записывает в bShutdownCompleted значение true
```

<a id="sym-1502463"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 515 · prototype

```
UE::EventLoop::CHECK(bShutdownCompleted)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502464"></a>

## UE::EventLoop::__anon2512aaf70802

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 520 · function

```
UE::EventLoop::__anon2512aaf70802()
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [&bShutdownCompleted]
520 Записывает в bShutdownCompleted значение true
```

<a id="sym-1502465"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 521 · prototype

```
UE::EventLoop::CHECK(bShutdownCompleted)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502466"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 524 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502467"></a>

## UE::EventLoop::__anon2512aaf70902

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 555 · function

```
UE::EventLoop::__anon2512aaf70902()
```

Лямбда AST · строки 555–555

```
555 Захват лямбды — []
555 Пустое тело функции.
```

<a id="sym-1502468"></a>

## UE::EventLoop::__anon2512aaf70a02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 559 · function

```
UE::EventLoop::__anon2512aaf70a02()
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — []
559 Пустое тело функции.
```

<a id="sym-1502469"></a>

## UE::EventLoop::__anon2512aaf70b02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 563 · function

```
UE::EventLoop::__anon2512aaf70b02()
```

Лямбда AST · строки 563–563

```
563 Захват лямбды — []
563 Пустое тело функции.
```

<a id="sym-1502470"></a>

## UE::EventLoop::__anon2512aaf70c02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 574 · function

```
UE::EventLoop::__anon2512aaf70c02()
```

Лямбда AST · строки 574–574

```
574 Захват лямбды — [&bTimerRan]
574 Записывает в bTimerRan значение true
```

<a id="sym-1502471"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 575 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502472"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 583 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502473"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 590 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502474"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 591 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502475"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 597 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502476"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 598 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502477"></a>

## UE::EventLoop::__anon2512aaf70d02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 609 · function

```
UE::EventLoop::__anon2512aaf70d02()
```

Лямбда AST · строки 609–609

```
609 Захват лямбды — [&bFirstTimerRan]
609 Записывает в bFirstTimerRan значение true
```

<a id="sym-1502478"></a>

## UE::EventLoop::__anon2512aaf70e02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 610 · function

```
UE::EventLoop::__anon2512aaf70e02()
```

Лямбда AST · строки 610–610

```
610 Захват лямбды — [&bSecondTimerRan]
610 Записывает в bSecondTimerRan значение true
```

<a id="sym-1502479"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 611 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502480"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 620 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502481"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 621 · prototype

```
UE::EventLoop::CHECK(bFirstTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502482"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 628 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502483"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 629 · prototype

```
UE::EventLoop::CHECK(bSecondTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502484"></a>

## UE::EventLoop::__anon2512aaf70f02

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 640 · function

```
UE::EventLoop::__anon2512aaf70f02()
```

Лямбда AST · строки 640–640

```
640 Захват лямбды — [&bTimerRan]
640 Записывает в bTimerRan значение true
```

<a id="sym-1502485"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 642 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502486"></a>

## UE::EventLoop::__anon2512aaf71002

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 649 · function

```
UE::EventLoop::__anon2512aaf71002()
```

Лямбда AST · строки 649–649

```
649 Захват лямбды — [&bTimerCleared]
649 Записывает в bTimerCleared значение true
```

<a id="sym-1502487"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 651 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502488"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 652 · prototype

```
UE::EventLoop::CHECK(bTimerCleared)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502489"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 660 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502490"></a>

## UE::EventLoop::__anon2512aaf71102

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 673 · function

```
UE::EventLoop::__anon2512aaf71102()
```

Лямбда AST · строки 673–673

```
673 Захват лямбды — [&bFirstShutdownCompleted]
673 Записывает в bFirstShutdownCompleted значение true
```

<a id="sym-1502491"></a>

## UE::EventLoop::__anon2512aaf71202

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 674 · function

```
UE::EventLoop::__anon2512aaf71202()
```

Лямбда AST · строки 674–674

```
674 Захват лямбды — [&bSecondShutdownCompleted]
674 Записывает в bSecondShutdownCompleted значение true
```

<a id="sym-1502492"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 678 · prototype

```
UE::EventLoop::CHECK(bFirstShutdownCompleted)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502493"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 679 · prototype

```
UE::EventLoop::CHECK(bSecondShutdownCompleted)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502494"></a>

## UE::EventLoop::__anon2512aaf71302

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 691 · function

```
UE::EventLoop::__anon2512aaf71302()
```

Лямбда AST · строки 691–694

```
691 Захват лямбды — [&]
692 Записывает в bFirstTaskRan значение true
693 Вызывает EventLoop.PostAsyncTask([&bSecondTaskRan](){ bSecondTaskRan = true; })
```

<a id="sym-1502495"></a>

## UE::EventLoop::__anon2512aaf71302::__anon2512aaf71402

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 693 · function

```
UE::EventLoop::__anon2512aaf71302::__anon2512aaf71402()
```

Лямбда AST · строки 693–693

```
693 Захват лямбды — [&bSecondTaskRan]
693 Записывает в bSecondTaskRan значение true
```

<a id="sym-1502496"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 695 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502497"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 696 · prototype

```
UE::EventLoop::CHECK(bFirstTaskRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502498"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 697 · prototype

```
UE::EventLoop::CHECK(bSecondTaskRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502499"></a>

## UE::EventLoop::__anon2512aaf71502

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 708 · function

```
UE::EventLoop::__anon2512aaf71502()
```

Лямбда AST · строки 708–711

```
708 Захват лямбды — [&]
709 Записывает в bTimerRan значение true
710 Вызывает EventLoop.PostAsyncTask([&bTaskRan](){ bTaskRan = true; })
```

<a id="sym-1502500"></a>

## UE::EventLoop::__anon2512aaf71502::__anon2512aaf71602

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 710 · function

```
UE::EventLoop::__anon2512aaf71502::__anon2512aaf71602()
```

Лямбда AST · строки 710–710

```
710 Захват лямбды — [&bTaskRan]
710 Записывает в bTaskRan значение true
```

<a id="sym-1502501"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 712 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502502"></a>

## UE::EventLoop::RunOnce

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 720 · prototype

```
EventLoop. UE::EventLoop::RunOnce(InfiniteWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502503"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 721 · prototype

```
UE::EventLoop::CHECK(bTimerRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502504"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTests.cpp, строка 722 · prototype

```
UE::EventLoop::CHECK(bTaskRan)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502505"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::CheckIsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 16 · function

```
void UE::EventLoop::FEventLoopTimerManagerMockTraits::CheckIsManagerThread(bool bIsManagerThread)
```

AST · строки 16–19

```
18 Записывает в bCheckIsManagerThreadTriggered значение !bIsManagerThread
```

<a id="sym-1502506"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::GetCurrentThreadId

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 26 · function

```
uint32 UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::GetCurrentThreadId()
```

AST · строки 26–29

```
28 Возвращает CurrentThreadId
```

<a id="sym-1502507"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::IsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 31 · function

```
bool UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::IsManagerThread(uint32 ManagerThreadId)
```

AST · строки 31–34

```
33 Возвращает ManagerThreadId == GetCurrentThreadId()
```

<a id="sym-1502508"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::CheckNotInitialized

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 36 · function

```
void UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::CheckNotInitialized(uint32 ManagerThreadId)
```

AST · строки 36–39

```
38 Записывает в bCheckNotInitializedTriggered значение (ManagerThreadId != 0)
```

<a id="sym-1502509"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::CheckIsManagerThread

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 41 · function

```
void UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::CheckIsManagerThread(uint32 ManagerThreadId)
```

AST · строки 41–44

```
43 Записывает в bCheckIsManagerThreadTriggered значение !IsManagerThread(ManagerThreadId)
```

<a id="sym-1502510"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 50 · function

```
void UE::EventLoop::FEventLoopTimerManagerMockTraits::FStorageTraits::ResetTestConditions()
```

AST · строки 50–55

```
52 Записывает в CurrentThreadId значение 1
53 Записывает в bCheckNotInitializedTriggered значение false
54 Записывает в bCheckIsManagerThreadTriggered значение false
```

<a id="sym-1502511"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 62 · function

```
void UE::EventLoop::FEventLoopTimerManagerMockTraits::ResetTestConditions()
```

AST · строки 62–66

```
64 Вызывает FStorageTraits::ResetTestConditions()
65 Записывает в bCheckIsManagerThreadTriggered значение false
```

<a id="sym-1502512"></a>

## UE::EventLoop::FEventLoopTimerManagerMockTraits::ResetTestConditions

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 82 · prototype

```
UE::EventLoop::FEventLoopTimerManagerMockTraits::ResetTestConditions()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502513"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 87 · prototype

```
TimerManager. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502514"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 93 · prototype

```
TimerManager. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502515"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 94 · prototype

```
TimerManager. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502516"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 95 · prototype

```
UE::EventLoop::CHECK(FEventLoopTimerManagerMockTraits::FStorageTraits::bCheckNotInitializedTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502517"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 100 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502518"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 101 · prototype

```
UE::EventLoop::CHECK(FEventLoopTimerManagerMockTraits::bCheckIsManagerThreadTriggered)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502519"></a>

## UE::EventLoop::__anon4c419b380102

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 107 · function

```
UE::EventLoop::__anon4c419b380102()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — [&]
107 Операция — ++TimerRunCount1
```

<a id="sym-1502520"></a>

## UE::EventLoop::__anon4c419b380202

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 110 · function

```
UE::EventLoop::__anon4c419b380202()
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [&]
110 Операция — ++TimerRunCount2
```

<a id="sym-1502521"></a>

## UE::EventLoop::Init

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 112 · prototype

```
TimerManager. UE::EventLoop::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502522"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 116 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502523"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 179 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502524"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 205 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timers.
```

<a id="sym-1502525"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 221 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add and fire the timer.
```

<a id="sym-1502526"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 231 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502527"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 234 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502528"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 247 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502529"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 260 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502530"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 279 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502531"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 299 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add first timer.
```

<a id="sym-1502532"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 316 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502533"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 320 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502534"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 323 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502535"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 326 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502536"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 336 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502537"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 365 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle)
```

Комментарий исходника

```
Timer not fired after cleared.
```

<a id="sym-1502538"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 377 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add and fire the timer.
```

<a id="sym-1502539"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 382 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502540"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 386 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to see timer does not fire again at zero interval.
```

<a id="sym-1502541"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 400 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502542"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 422 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timer.
```

<a id="sym-1502543"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 442 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502544"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 456 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502545"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 466 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1502546"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 472 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502547"></a>

## UE::EventLoop::__anon4c419b380302

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 487 · function

```
UE::EventLoop::__anon4c419b380302()
```

Лямбда AST · строки 487–489

```
486 Захват лямбды — [&]
488 Записывает в Timer1Removed значение true
```

<a id="sym-1502548"></a>

## UE::EventLoop::__anon4c419b380402

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 492 · function

```
UE::EventLoop::__anon4c419b380402()
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [&]
493 Вызывает TimerManager.ClearTimer(Handle1, MoveTemp(Timer1RemovedCallback))
```

<a id="sym-1502549"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 500 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timers.
```

<a id="sym-1502550"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 510 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick again to see that timer has been removed.
```

<a id="sym-1502551"></a>

## UE::EventLoop::CHECK

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 511 · prototype

```
UE::EventLoop::CHECK(Timer1Removed)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1502552"></a>

## UE::EventLoop::__anon4c419b380502

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 520 · function

```
UE::EventLoop::__anon4c419b380502()
```

Лямбда AST · строки 520–523

```
519 Захват лямбды — [&]
521 Записывает в Handle2 значение TimerManager.SetTimer(MoveTemp(TimerFunc2), FTimespan::Zero())
522 Вызывает REQUIRE(Handle2.IsValid())
```

<a id="sym-1502553"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 533 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add and fire the timers.
```

<a id="sym-1502554"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 540 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to fire timer 2.
```

<a id="sym-1502555"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 558 · prototype

```
TimerManager. UE::EventLoop::Tick(FTimespan::Zero ())
```

Комментарий исходника

```
Tick to add the timers.
```

<a id="sym-1502556"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 572 · prototype

```
TimerManager. UE::EventLoop::Tick(NextTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502557"></a>

## UE::EventLoop::Tick

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 579 · prototype

```
TimerManager. UE::EventLoop::Tick(NextTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502558"></a>

## UE::EventLoop::ClearTimer

Source/Runtime/Online/EventLoopTests/Tests/EventLoop/EventLoopTimerTests.cpp, строка 601 · prototype

```
TimerManager. UE::EventLoop::ClearTimer(Handle1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502559"></a>

## GROUP_AFTER_GLOBAL

Source/Runtime/Online/EventLoopTests/Tests/TestGroupEvents.cpp, строка 6 · function

```
GROUP_AFTER_GLOBAL(Catch::DefaultGroup)
```

Передаёт управление CleanupLocalization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает CleanupLocalization()
```

<a id="sym-1502560"></a>

## IClientBandwidthGlobalDelegates::AddTextToDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 14 · function

```
void IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(FStringView CategoryName,FStringView TextToPrint,float Scale,FColor Color,bool bIsSubHeader)
```

Передаёт управление CBWD::OnAdditionToDebugTextDisplay.Broadcast с аргументами CategoryName, TextToPrint, Scale, Color, bIsSubHeader. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает CBWD::OnAdditionToDebugTextDisplay.Broadcast(CategoryName, TextToPrint, Scale, Color, bIsSubHeader)
```

<a id="sym-1502561"></a>

## IClientBandwidthGlobalDelegates::BindToTextAdditionForDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 19 · function

```
FDelegateHandle IClientBandwidthGlobalDelegates::BindToTextAdditionForDebugDisplay(TFunction<void (FStringView,FStringView,float,FColor,bool)> Callback)
```

Возвращает результат CBWD::OnAdditionToDebugTextDisplay.AddLambda с аргументами Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает CBWD::OnAdditionToDebugTextDisplay.AddLambda(Callback)
```

<a id="sym-1502562"></a>

## IClientBandwidthGlobalDelegates::ClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 24 · function

```
void IClientBandwidthGlobalDelegates::ClearDebugInfoForTick(FStringView CategoryName)
```

Передаёт управление CBWD::OnClearDebugInfoForTick.Broadcast с аргументами CategoryName. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает CBWD::OnClearDebugInfoForTick.Broadcast(CategoryName)
```

<a id="sym-1502563"></a>

## IClientBandwidthGlobalDelegates::BindToClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 29 · function

```
FDelegateHandle IClientBandwidthGlobalDelegates::BindToClearDebugInfoForTick(TFunction<void (FStringView)> Callback)
```

Возвращает результат CBWD::OnClearDebugInfoForTick.AddLambda с аргументами Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает CBWD::OnClearDebugInfoForTick.AddLambda(Callback)
```

<a id="sym-1502564"></a>

## IClientBandwidthGlobalDelegates::UnbindAllToClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 34 · function

```
void IClientBandwidthGlobalDelegates::UnbindAllToClearDebugInfoForTick(FDelegateHandle Handle)
```

Передаёт управление CBWD::OnClearDebugInfoForTick.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CBWD::OnClearDebugInfoForTick.Remove(Handle)
```

<a id="sym-1502565"></a>

## IClientBandwidthGlobalDelegates::UnbindAllToTextAdditionForDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegates.cpp, строка 39 · function

```
void IClientBandwidthGlobalDelegates::UnbindAllToTextAdditionForDebugDisplay(FDelegateHandle Handle)
```

Передаёт управление CBWD::OnAdditionToDebugTextDisplay.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает CBWD::OnAdditionToDebugTextDisplay.Remove(Handle)
```

<a id="sym-1502566"></a>

## FBandwidthDebugDelegatesModule::StartupModule

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegatesModule.cpp, строка 11 · function

```
void FBandwidthDebugDelegatesModule::StartupModule()
```

AST · строки 11–14

```
13 Записывает в ClientBandwidthDebugger значение FModuleManager::Get().LoadModule("ClientBandwidthDebugVisualizer")
```

<a id="sym-1502567"></a>

## FBandwidthDebugDelegatesModule::ShutdownModule

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Private/BandwidthDebugDelegatesModule.cpp, строка 16 · function

```
void FBandwidthDebugDelegatesModule::ShutdownModule()
```

AST · строки 16–20

```
18 Вызывает FModuleManager::Get().UnloadModule("ClientBandwidthDebugVisualizer", true)
19 Записывает в ClientBandwidthDebugger значение nullptr
```

<a id="sym-1502568"></a>

## UE::ClientBandwidthDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 13 · prototype

```
UE::ClientBandwidthDelegates::DECLARE_MULTICAST_DELEGATE_FiveParams(FOnAdditionToDebugTextDisplay,FStringView,FStringView,float,FColor,bool)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAdditionToDebugTextDisplay,FStringView,FStringView,float,FColor,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:85  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1502569"></a>

## UE::ClientBandwidthDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 15 · prototype

```
UE::ClientBandwidthDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnClearForTick,FStringView)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClearForTick,FStringView). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1502570"></a>

## IClientBandwidthGlobalDelegates::AddTextToDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 29 · prototype

```
UE_API void IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(FStringView CategoryName,FStringView TextToPrint,float Scale,FColor Color,bool bIsSubHeader=false)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502560)

<a id="sym-1502571"></a>

## IClientBandwidthGlobalDelegates::BindToTextAdditionForDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 31 · prototype

```
UE_API FDelegateHandle IClientBandwidthGlobalDelegates::BindToTextAdditionForDebugDisplay(TFunction<void (FStringView,FStringView,float,FColor,bool)> Callback)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502561)

<a id="sym-1502572"></a>

## IClientBandwidthGlobalDelegates::ClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 33 · prototype

```
UE_API void IClientBandwidthGlobalDelegates::ClearDebugInfoForTick(FStringView CategoryName)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502562)

<a id="sym-1502573"></a>

## IClientBandwidthGlobalDelegates::BindToClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 35 · prototype

```
UE_API FDelegateHandle IClientBandwidthGlobalDelegates::BindToClearDebugInfoForTick(TFunction<void (FStringView)> Callback)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502563)

<a id="sym-1502574"></a>

## IClientBandwidthGlobalDelegates::UnbindAllToClearDebugInfoForTick

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 37 · prototype

```
UE_API void IClientBandwidthGlobalDelegates::UnbindAllToClearDebugInfoForTick(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502564)

<a id="sym-1502575"></a>

## IClientBandwidthGlobalDelegates::UnbindAllToTextAdditionForDebugDisplay

Source/Runtime/Online/Experimental/BandwidthDebugDelegates/Public/BandwidthDebugDelegates.h, строка 39 · prototype

```
UE_API void IClientBandwidthGlobalDelegates::UnbindAllToTextAdditionForDebugDisplay(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502565)

<a id="sym-1502576"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogBandwidthMeasurementTool)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1502577"></a>

## BWMT::__anon198a29650102

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 65 · function

```
BWMT::__anon198a29650102()
```

Лямбда AST · строки 65–73

```
64 Захват лямбды — []
66 Объявляет — FBandwidthMeasurementTool& MeasurementTool = FBandwidthMeasurementTool::Get();
67 Вызывает MeasurementTool.RegisterForCompletedMeasurement([](uint64 MeasurementInBps) { UE_LOGF(LogBandwidthMeasurementTool, Log, "FBandwidthMeasurementTool has measured a bandwidth of %llu Bps.", MeasurementInBps); })
72 Вызывает MeasurementTool.BeginMeasurement()
```

<a id="sym-1502578"></a>

## BWMT::__anon198a29650102::__anon198a29650202

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 68 · function

```
BWMT::__anon198a29650102::__anon198a29650202(uint64 MeasurementInBps)
```

Лямбда AST · строки 68–70

```
67 Захват лямбды — []
69 Вызывает UE_LOGF(LogBandwidthMeasurementTool, Log, "FBandwidthMeasurementTool has measured a bandwidth of %llu Bps.", MeasurementInBps)
```

<a id="sym-1502579"></a>

## BWMT::__anon198a29650302

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 81 · function

```
BWMT::__anon198a29650302()
```

Лямбда AST · строки 81–84

```
80 Захват лямбды — []
82 Объявляет — FBandwidthMeasurementTool& MeasurementTool = FBandwidthMeasurementTool::Get();
83 Вызывает MeasurementTool.ClearHistory()
```

<a id="sym-1502580"></a>

## BWMT::__anon198a29650402

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 92 · function

```
BWMT::__anon198a29650402()
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — []
93 Объявляет — FBandwidthMeasurementTool& MeasurementTool = FBandwidthMeasurementTool::Get();
94 Вызывает MeasurementTool.Log(true)
```

<a id="sym-1502581"></a>

## FBandwidthMeasurementTool::Get

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 105 · function

```
FBandwidthMeasurementTool & FBandwidthMeasurementTool::Get()
```

Границы Ctags · строки 105–113

```
107 Если (!Instance)
109   Записывает в Instance значение MakeUnique<FBandwidthMeasurementTool>()
111 Вызывает check(Instance)
112 Возвращает *Instance.Get()
```

<a id="sym-1502582"></a>

## FBandwidthMeasurementTool::FBandwidthMeasurementTool

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 116 · function

```
FBandwidthMeasurementTool::FBandwidthMeasurementTool()
```

AST · строки 116–119

```
117 Пустое тело функции.
```

<a id="sym-1502583"></a>

## FBandwidthMeasurementTool::~FBandwidthMeasurementTool

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 121 · function

```
FBandwidthMeasurementTool::~FBandwidthMeasurementTool()
```

AST · строки 121–124

```
122 Пустое тело функции.
```

<a id="sym-1502584"></a>

## FBandwidthMeasurementTool::Initialize

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 126 · function

```
void FBandwidthMeasurementTool::Initialize()
```

AST · строки 126–142

```
128 Объявляет — FString MeasurementUrl;
129 Вызывает GConfig->GetString(TEXT("BandwidthMeasurementTool"), TEXT("MeasurementUrl"), MeasurementUrl, GEngineIni)
130 Вызывает BWMT::CVarBWMTMeasurementURL->Set(*MeasurementUrl, ECVF_SetByCode)
132 Если (!EnableChangedDelegate.IsValid())
134   Записывает в EnableChangedDelegate значение BWMT::CVarBWMTEnableMeasurementTool->OnChangedDelegate().AddLambda([this](IConsoleVariable* Var) { if (Var->GetBool()) { BeginMeasurement(); } })
```

<a id="sym-1502585"></a>

## FBandwidthMeasurementTool::Initialize::__anon198a29650502

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 135 · function

```
FBandwidthMeasurementTool::Initialize::__anon198a29650502(IConsoleVariable* Var)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [this]
136 Если (Var->GetBool())
138   Вызывает BeginMeasurement()
```

<a id="sym-1502586"></a>

## FBandwidthMeasurementTool::Shutdown

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 144 · function

```
void FBandwidthMeasurementTool::Shutdown()
```

AST · строки 144–149

```
146 Вызывает OnBandwidthMeasurementComplete.Clear()
148 Вызывает BWMT::CVarBWMTEnableMeasurementTool->OnChangedDelegate().Remove(EnableChangedDelegate)
```

<a id="sym-1502587"></a>

## FBandwidthMeasurementTool::IsBandwidthBeingMeasured

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 151 · function

```
bool FBandwidthMeasurementTool::IsBandwidthBeingMeasured() const
```

Возвращает результат MeasurementTimer.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает MeasurementTimer.IsValid()
```

<a id="sym-1502588"></a>

## FBandwidthMeasurementTool::RegisterForCompletedMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 156 · function

```
void FBandwidthMeasurementTool::RegisterForCompletedMeasurement(TFunction<void (uint64)> && FunctionPtr)
```

AST · строки 156–162

```
158 Если (FunctionPtr.IsSet())
160   Вызывает OnBandwidthMeasurementComplete.AddLambda(MoveTemp(FunctionPtr))
```

<a id="sym-1502589"></a>

## FBandwidthMeasurementTool::GetTimeNeededForMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 164 · function

```
float FBandwidthMeasurementTool::GetTimeNeededForMeasurement() const
```

AST · строки 164–167

```
166 Возвращает BWMT::GMaxTimeInSecondsToMeasure
```

<a id="sym-1502590"></a>

## FBandwidthMeasurementTool::BeginMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 169 · function

```
void FBandwidthMeasurementTool::BeginMeasurement()
```

AST · строки 169–208

```
171 Если (IsBandwidthBeingMeasured() || !BWMT::GEnableMeasurementTool)
174   Завершает вызов без значения
177 Вызывает CreateRequestTraffic()
180 Записывает в MeasurementTimer значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float InDeltaSeconds)->bool { UE::TScopeLock Lock(Mutex); bool bTimeToStop = bHasTheLastRequestFinishedEarly; if (!bTimeToStop && MeasurementStartTimestamp > 0.0) { const double ElapsedMeasurementTime = FPlatformTime::Seconds() - MeasurementStartTimestamp; bTimeToStop = ElapsedMeasurementTime >= GetTimeNeededForMeasurement(); } if (bTimeToStop) { StopMeasuring(); } return !bTimeToStop; }))
200 Записывает в WarmupTimer значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float InDeltaSeconds)->bool { UE::TScopeLock Lock(Mutex); bReadyToMeasureAfterWarmupPeriod = true; MeasurementStartTimestamp = FPlatformTime::Seconds(); return false; }), BWMT::GWarmupPeriodTimeInSeconds)
```

<a id="sym-1502591"></a>

## FBandwidthMeasurementTool::BeginMeasurement::__anon198a29650602

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 181 · function

```
bool FBandwidthMeasurementTool::BeginMeasurement::__anon198a29650602(float InDeltaSeconds)
```

Лямбда AST · строки 181–197

```
180 Захват лямбды — [this]
182 Объявляет — UE::TScopeLock Lock(Mutex);
184 Объявляет — bool bTimeToStop = bHasTheLastRequestFinishedEarly;
185 Если (!bTimeToStop && MeasurementStartTimestamp > 0.0)
187   Объявляет — const double ElapsedMeasurementTime = FPlatformTime::Seconds() - MeasurementStartTimestamp;
188   Записывает в bTimeToStop значение ElapsedMeasurementTime >= GetTimeNeededForMeasurement()
191 Если (bTimeToStop)
193   Вызывает StopMeasuring()
196 Возвращает !bTimeToStop
```

<a id="sym-1502592"></a>

## FBandwidthMeasurementTool::BeginMeasurement::__anon198a29650702

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 201 · function

```
bool FBandwidthMeasurementTool::BeginMeasurement::__anon198a29650702(float InDeltaSeconds)
```

Лямбда AST · строки 201–207

```
200 Захват лямбды — [this]
202 Объявляет — UE::TScopeLock Lock(Mutex);
204 Записывает в bReadyToMeasureAfterWarmupPeriod значение true
205 Записывает в MeasurementStartTimestamp значение FPlatformTime::Seconds()
206 Возвращает false
```

<a id="sym-1502593"></a>

## FBandwidthMeasurementTool::SafeIncrementForUInt64

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 210 · function

```
uint64 FBandwidthMeasurementTool::SafeIncrementForUInt64(const uint64 Base,const uint64 Increase) const
```

AST · строки 210–222

```
212 Если (Base <= TNumericLimits<uint64>::Max() - Increase)
215   Возвращает Base + Increase
217 Иначе
220   Возвращает TNumericLimits<uint64>::Max()
```

<a id="sym-1502594"></a>

## FBandwidthMeasurementTool::CreateRequestTraffic

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 224 · function

```
void FBandwidthMeasurementTool::CreateRequestTraffic()
```

AST · строки 224–295

```
226 Объявляет — UE::TScopeLock Lock(Mutex);
228 Записывает в TelemetryData.FinishRequestCount значение 0
229 Записывает в TelemetryData.CompleteRequestCount значение 0
230 Записывает в TelemetryData.PostWarmupCompleteRequestCount значение 0
233 Объявляет — int32 LastFailedRequest = 0;
234 Объявляет — constexpr int32 SpamPreventingRange = 0;
235 Цикл — for (int32 RequestCount = 0; RequestCount < BWMT::GMaxNumHttpRequests; RequestCount++)
237   Объявляет — TSharedRef<IHttpRequest, ESPMode::ThreadSafe> HttpRequest = FHttpModule::Get().CreateRequest();
238   Вызывает HttpRequest->SetVerb(TEXT("GET"))
239   Вызывает HttpRequest->SetURL(BWMT::GMeasurementURL)
240   Вызывает HttpRequest->SetTimeout(GetTimeNeededForMeasurement())
241   Вызывает HttpRequest->SetResponseBodyReceiveStreamDelegateV2(FHttpRequestStreamDelegateV2::CreateLambda([this](void* Ptr, int64& Length) { UE::TScopeLock Lock(Mutex); if (bReadyToMeasureAfterWarmupPeriod && IsBandwidthBeingMeasured()) { TotalBytesReceived = SafeIncrementForUInt64(TotalBytesReceived, Length); UE_LOGF(LogBandwidthMeasurementTool, Verbose, "Packet Data received! BytesReceived: %llu \t CurrentTotal: %llu", Length, TotalBytesReceived.load()); } }))
253   Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [this](FHttpRequestPtr Request, FHttpResponsePtr Response, bool bProcessedSuccessfully) { UE::TScopeLock Lock(Mutex); if (IsBandwidthBeingMeasured()) { TelemetryData.FinishRequestCount++; if (bProcessedSuccessfully) { TelemetryData.CompleteRequestCount++; if (bReadyToMeasureAfterWarmupPeriod) { TelemetryData.PostWarmupCompleteRequestCount++; } } if (TelemetryData.FinishRequestCount >= static_cast<uint64>(ActiveRequests.Num())) { bHasTheLastRequestFinishedEarly = true; } } })
279   Если (HttpRequest->ProcessRequest())
281     Вызывает ActiveRequests.Add(HttpRequest)
283   Иначе
285     Если (RequestCount >= LastFailedRequest + SpamPreventingRange)
288       Вызывает UE_LOGF(LogBandwidthMeasurementTool, Warning, "%ls - Request attempt %i Failed to process!", UE_SOURCE_LOCATION, RequestCount)
291       Записывает в LastFailedRequest значение RequestCount
```

<a id="sym-1502595"></a>

## FBandwidthMeasurementTool::CreateRequestTraffic::__anon198a29650802

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 242 · function

```
FBandwidthMeasurementTool::CreateRequestTraffic::__anon198a29650802(void* Ptr, int64& Length)
```

Лямбда AST · строки 242–251

```
241 Захват лямбды — [this]
243 Объявляет — UE::TScopeLock Lock(Mutex);
245 Если (bReadyToMeasureAfterWarmupPeriod && IsBandwidthBeingMeasured())
247   Записывает в TotalBytesReceived значение SafeIncrementForUInt64(TotalBytesReceived, Length)
249   Вызывает UE_LOGF(LogBandwidthMeasurementTool, Verbose, "Packet Data received! BytesReceived: %llu \t CurrentTotal: %llu", Length, TotalBytesReceived.load())
```

<a id="sym-1502596"></a>

## FBandwidthMeasurementTool::CreateRequestTraffic::__anon198a29650902

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 255 · function

```
FBandwidthMeasurementTool::CreateRequestTraffic::__anon198a29650902(FHttpRequestPtr Request, FHttpResponsePtr Response, bool bProcessedSuccessfully)
```

Лямбда AST · строки 255–277

```
254 Захват лямбды — [this]
256 Объявляет — UE::TScopeLock Lock(Mutex);
258 Если (IsBandwidthBeingMeasured())
260   Операция — TelemetryData.FinishRequestCount++
262   Если (bProcessedSuccessfully)
264     Операция — TelemetryData.CompleteRequestCount++
266     Если (bReadyToMeasureAfterWarmupPeriod)
268       Операция — TelemetryData.PostWarmupCompleteRequestCount++
272   Если (TelemetryData.FinishRequestCount >= static_cast<uint64>(ActiveRequests.Num()))
274     Записывает в bHasTheLastRequestFinishedEarly значение true
```

<a id="sym-1502597"></a>

## FBandwidthMeasurementTool::StopMeasuring

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 297 · function

```
void FBandwidthMeasurementTool::StopMeasuring()
```

AST · строки 297–326

```
299 Объявляет — UE::TScopeLock Lock(Mutex);
302 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(MeasurementTimer)
303 Вызывает MeasurementTimer.Reset()
304 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(WarmupTimer)
305 Вызывает WarmupTimer.Reset()
307 Перебор — for (TSharedRef<IHttpRequest, ESPMode::ThreadSafe>& HttpRequest : ActiveRequests)
309   Если (HttpRequest->GetStatus() == EHttpRequestStatus::Processing)
311     Вызывает HttpRequest->CancelRequest()
315 Вызывает CalculateAverageBandwidth()
317 Вызывает OnBandwidthMeasurementComplete.Broadcast(CurrentBandwidthMeasurementInBps)
318 Вызывает Log(false)
321 Вызывает ActiveRequests.Empty()
322 Записывает в MeasurementStartTimestamp значение 0.0
323 Записывает в bHasTheLastRequestFinishedEarly значение false
324 Записывает в bReadyToMeasureAfterWarmupPeriod значение false
325 Записывает в TotalBytesReceived значение 0
```

<a id="sym-1502598"></a>

## FBandwidthMeasurementTool::CalculateAverageBandwidth

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 328 · function

```
void FBandwidthMeasurementTool::CalculateAverageBandwidth()
```

AST · строки 328–358

```
331 Объявляет — double ActualMeasurementWindowInSeconds = (MeasurementStartTimestamp > 0.0) ? (FPlatformTime::Seconds() - MeasurementStartTimestamp) : 0.0;
334 Записывает в ActualMeasurementWindowInSeconds значение FMath::Max(ActualMeasurementWindowInSeconds, UE_DOUBLE_SMALL_NUMBER)
335 Объявляет — uint64 RawThroughputBps = static_cast<uint64>(static_cast<double>(TotalBytesReceived.load()) / ActualMeasurementWindowInSeconds);
337 Записывает в TelemetryData.RecentReportedBytesReceived значение TotalBytesReceived.load()
338 Записывает в TelemetryData.RecentMeasurementTime значение ActualMeasurementWindowInSeconds
339 Записывает в TelemetryData.RecentMeasurementInBps значение RawThroughputBps
341 Вызывает AugmentBandwidthMeasurement(RawThroughputBps)
342 Вызывает RecordBandwidthHistory(RawThroughputBps)
345 Объявляет — const uint64 Count = static_cast<uint64>(RequestMemoryThroughputHistory.Num());
346 Объявляет — uint64 AverageBps = 0;
347 Перебор — for (uint64 Measurement : RequestMemoryThroughputHistory)
350   Записывает в AverageBps значение SafeIncrementForUInt64(AverageBps, Measurement / Count)
353 Записывает в TelemetryData.RecentMeasurementCount значение Count
354 Записывает в TelemetryData.RecentAverageInBps значение AverageBps
355 Записывает в TelemetryData.RecentHistory значение RequestMemoryThroughputHistory
357 Записывает в CurrentBandwidthMeasurementInBps значение AverageBps
```

<a id="sym-1502599"></a>

## FBandwidthMeasurementTool::AugmentBandwidthMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 360 · function

```
void FBandwidthMeasurementTool::AugmentBandwidthMeasurement(uint64 & MeasurementToAlterInBytes) const
```

AST · строки 360–364

```
361 Пустое тело функции.
```

<a id="sym-1502600"></a>

## FBandwidthMeasurementTool::RecordBandwidthHistory

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 366 · function

```
void FBandwidthMeasurementTool::RecordBandwidthHistory(const uint64 CalculatedBytesPerSecond)
```

AST · строки 366–380

```
368 Если (CalculatedBytesPerSecond == 0)
370   Завершает вызов без значения
373 Если (RequestMemoryThroughputHistory.Num() >= BWMT::GMaxThroughputHistory)
376   Вызывает RequestMemoryThroughputHistory.RemoveAt(0)
379 Вызывает RequestMemoryThroughputHistory.Add(CalculatedBytesPerSecond)
```

<a id="sym-1502601"></a>

## FBandwidthMeasurementTool::ClearHistory

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 382 · function

```
void FBandwidthMeasurementTool::ClearHistory()
```

Передаёт управление RequestMemoryThroughputHistory.Empty с аргументами BWMT::GMaxThroughputHistory. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает RequestMemoryThroughputHistory.Empty(BWMT::GMaxThroughputHistory)
```

<a id="sym-1502602"></a>

## FBandwidthMeasurementTool::ComputeMeasurementQuality

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 387 · function

```
TOptional<FBandwidthMeasurementTool::FMeasurementQualityStats> FBandwidthMeasurementTool::ComputeMeasurementQuality() const
```

AST · строки 387–419

```
389 Объявляет — const TArray<uint64>& History = TelemetryData.RecentHistory;
390 Если (History.Num() < 2)
392   Возвращает {}
395 Объявляет — FMeasurementQualityStats Stats;
396 Записывает в Stats.MinBps значение TNumericLimits<uint64>::Max()
397 Записывает в Stats.MaxBps значение 0
398 Объявляет — double Sum = 0.0;
399 Перебор — for (uint64 Val : History)
401   Обновляет Sum операцией += с static_cast<double>(Val)
402   Записывает в Stats.MinBps значение FMath::Min(Stats.MinBps, Val)
403   Записывает в Stats.MaxBps значение FMath::Max(Stats.MaxBps, Val)
406 Объявляет — const double Mean = Sum / History.Num();
407 Если (Mean > 0.0)
409   Объявляет — double SumSqDiff = 0.0;
410   Перебор — for (uint64 Val : History)
412     Обновляет SumSqDiff операцией += с FMath::Square(static_cast<double>(Val) - Mean)
414   Объявляет — const double StdDev = FMath::Sqrt(SumSqDiff / (History.Num() - 1));
415   Записывает в Stats.VariancePercent значение static_cast<float>((StdDev / Mean) * 100.0)
418 Возвращает Stats
```

<a id="sym-1502603"></a>

## FBandwidthMeasurementTool::Log

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 421 · function

```
void FBandwidthMeasurementTool::Log(bool bPrint)
```

AST · строки 421–476

```
423 Объявляет — constexpr const FStringView CategoryName = TEXT("Bandwidth Measurement Tool");
424 Объявляет — constexpr const float CategoryScale = 2.0f;
425 Объявляет — constexpr const float EntryScale = 1.25;
426 Объявляет — const FColor CategoryColor = FColor::Emerald;
427 Объявляет — const FColor EntryColor = FColor::Cyan;
428 Объявляет — TArray<FString> LogText;
430 Объявляет — auto WriteLogEntry = [bPrint, &LogText, &CategoryName](FString& Message, float Scale, FColor Color, bool bIsSubHeader = false) { IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(CategoryName, Message, Scale, Color, bIsSubHeader); if (bPrint) { LogText.Add(Message); } };
440 Вызывает IClientBandwidthGlobalDelegates::ClearDebugInfoForTick(CategoryName)
442 Объявляет — FString PrintMsg = TEXT("FBandwidthMeasurementTool Telemetry Data:");
443 Вызывает WriteLogEntry(PrintMsg, CategoryScale, CategoryColor, true)
445 Записывает в PrintMsg значение FString::Printf(TEXT("Finished Requests: %llu\t\t Completed Requests: %llu\t\t Post-Warmup Completed: %llu"), TelemetryData.FinishRequestCount, TelemetryData.CompleteRequestCount, TelemetryData.PostWarmupCompleteRequestCount)
447 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
449 Записывает в PrintMsg значение FString::Printf(TEXT("Final Received Bytes: %llu\t\t Raw Bps: %llu"), TelemetryData.RecentReportedBytesReceived, TelemetryData.RecentMeasurementInBps)
451 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
453 Записывает в PrintMsg значение FString::Printf(TEXT("Measured Time: %f\t\t Measurement Count: %llu"), TelemetryData.RecentMeasurementTime, TelemetryData.RecentMeasurementCount)
455 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
457 Записывает в PrintMsg значение TEXT("FBandwidthMeasurementTool Historical Measurements:")
458 Вызывает WriteLogEntry(PrintMsg, CategoryScale, CategoryColor, true)
460 Перебор — for (const uint64& Measurement : TelemetryData.RecentHistory)
462   Записывает в PrintMsg значение FString::Printf(TEXT("Previous Bps: %llu"), Measurement)
463   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
466 Записывает в PrintMsg значение FString::Printf(TEXT("Historical Avg Bps: %llu"), TelemetryData.RecentAverageInBps)
467 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
469 Если (bPrint)
471   Перебор — for (FString& Text : LogText)
473     Вызывает UE_LOGF(LogBandwidthMeasurementTool, Log, "%ls", *Text)
```

<a id="sym-1502604"></a>

## FBandwidthMeasurementTool::Log::__anon198a29650a02

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementTool.cpp, строка 431 · function

```
FBandwidthMeasurementTool::Log::__anon198a29650a02(FString& Message, float Scale, FColor Color, bool bIsSubHeader = false)
```

Лямбда AST · строки 431–437

```
430 Захват лямбды — [bPrint, &LogText, &CategoryName]
432 Вызывает IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(CategoryName, Message, Scale, Color, bIsSubHeader)
433 Если (bPrint)
435   Вызывает LogText.Add(Message)
```

<a id="sym-1502605"></a>

## FBandwidthMeasurementToolModule::StartupModule

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementToolModule.cpp, строка 12 · function

```
void FBandwidthMeasurementToolModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает FBandwidthMeasurementTool::Get().Initialize()
```

<a id="sym-1502606"></a>

## FBandwidthMeasurementToolModule::ShutdownModule

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Private/BandwidthMeasurementToolModule.cpp, строка 17 · function

```
void FBandwidthMeasurementToolModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает FBandwidthMeasurementTool::Get().Shutdown()
```

<a id="sym-1502607"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 9 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogBandwidthMeasurementTool,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1502608"></a>

## UE::BandwidthMeasurement::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 16 · prototype

```
UE::BandwidthMeasurement::DECLARE_MULTICAST_DELEGATE_OneParam(FOnMeasurementComplete,uint64)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMeasurementComplete,uint64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1502609"></a>

## FBandwidthMeasurementTool::UE_NONCOPYABLE

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 22 · prototype

```
FBandwidthMeasurementTool::UE_NONCOPYABLE(FBandwidthMeasurementTool)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1502610"></a>

## FBandwidthMeasurementTool::FBandwidthMeasurementTool

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 24 · prototype

```
FBandwidthMeasurementTool::FBandwidthMeasurementTool()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502582)

<a id="sym-1502611"></a>

## FBandwidthMeasurementTool::~FBandwidthMeasurementTool

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 25 · prototype

```
FBandwidthMeasurementTool::~FBandwidthMeasurementTool()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502583)

<a id="sym-1502612"></a>

## FBandwidthMeasurementTool::Get

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 28 · prototype

```
UE_API FBandwidthMeasurementTool & FBandwidthMeasurementTool::Get()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502581)

Комментарий исходника

```
--- Singleton access ---
```

<a id="sym-1502613"></a>

## FBandwidthMeasurementTool::Initialize

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 31 · prototype

```
UE_API void FBandwidthMeasurementTool::Initialize()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502584)

Комментарий исходника

```
--- Lifecycle (called by module) ---
```

<a id="sym-1502614"></a>

## FBandwidthMeasurementTool::Shutdown

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 32 · prototype

```
void FBandwidthMeasurementTool::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502586)

<a id="sym-1502615"></a>

## FBandwidthMeasurementTool::RegisterForCompletedMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 37 · prototype

```
UE_API void FBandwidthMeasurementTool::RegisterForCompletedMeasurement(TFunction<void (uint64)> && FunctionPtr)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502588)

Комментарий исходника

```
Assign to call back function to report when measurement is complete
```

<a id="sym-1502616"></a>

## FBandwidthMeasurementTool::BeginMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 40 · prototype

```
UE_API void FBandwidthMeasurementTool::BeginMeasurement()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502590)

Комментарий исходника

```
Trigger measurement
```

<a id="sym-1502617"></a>

## FBandwidthMeasurementTool::IsBandwidthBeingMeasured

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 43 · prototype

```
UE_API bool FBandwidthMeasurementTool::IsBandwidthBeingMeasured() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502587)

Комментарий исходника

```
Report out measurement completion
```

<a id="sym-1502618"></a>

## FBandwidthMeasurementTool::GetTimeNeededForMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 46 · prototype

```
UE_API float FBandwidthMeasurementTool::GetTimeNeededForMeasurement() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502589)

Комментарий исходника

```
Get delay time needed for measurement
```

<a id="sym-1502619"></a>

## FBandwidthMeasurementTool::ClearHistory

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 49 · prototype

```
void FBandwidthMeasurementTool::ClearHistory()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502601)

Комментарий исходника

```
--- Exposed Utility Functions ---
```

<a id="sym-1502620"></a>

## FBandwidthMeasurementTool::Log

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 51 · prototype

```
void FBandwidthMeasurementTool::Log(bool bPrint)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502603)

<a id="sym-1502621"></a>

## FBandwidthMeasurementTool::CreateRequestTraffic

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 57 · prototype

```
void FBandwidthMeasurementTool::CreateRequestTraffic()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502594)

Комментарий исходника

```
Request Traffic from CDN
```

<a id="sym-1502622"></a>

## FBandwidthMeasurementTool::StopMeasuring

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 60 · prototype

```
void FBandwidthMeasurementTool::StopMeasuring()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502597)

Комментарий исходника

```
Tick-able Stop to call after time for measurement has passed
```

<a id="sym-1502623"></a>

## FBandwidthMeasurementTool::RecordBandwidthHistory

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 63 · prototype

```
void FBandwidthMeasurementTool::RecordBandwidthHistory(const uint64 CalculatedBytesPerSecond)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502600)

Комментарий исходника

```
Queue up bandwidth history
```

<a id="sym-1502624"></a>

## FBandwidthMeasurementTool::CalculateAverageBandwidth

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 66 · prototype

```
void FBandwidthMeasurementTool::CalculateAverageBandwidth()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502598)

Комментарий исходника

```
Calculate base average throughput
```

<a id="sym-1502625"></a>

## FBandwidthMeasurementTool::AugmentBandwidthMeasurement

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 69 · prototype

```
void FBandwidthMeasurementTool::AugmentBandwidthMeasurement(uint64 & MeasurementToAlterInBytes) const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502599)

Комментарий исходника

```
Apply any alterations to average throughput on case basis, maybe? Think platform needs
```

<a id="sym-1502626"></a>

## FBandwidthMeasurementTool::SafeIncrementForUInt64

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 72 · prototype

```
uint64 FBandwidthMeasurementTool::SafeIncrementForUInt64(const uint64 Base,const uint64 Increase) const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502593)

Комментарий исходника

```
Helper function to manage uint64 rollover
```

<a id="sym-1502627"></a>

## FBandwidthMeasurementTool::GetTelemetryData

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 128 · function

```
const FBandwidthSnapshotData & FBandwidthMeasurementTool::GetTelemetryData() const
```

Границы Ctags · строки 128–128

```
128 Возвращает TelemetryData
```

<a id="sym-1502628"></a>

## FBandwidthMeasurementTool::ComputeMeasurementQuality

Source/Runtime/Online/Experimental/BandwidthMeasurementTool/Public/BandwidthMeasurementTool.h, строка 139 · prototype

```
UE_API TOptional<FMeasurementQualityStats> FBandwidthMeasurementTool::ComputeMeasurementQuality() const
```

Комментарий исходника

```
Computes quality stats from recent measurement history. Returns empty if insufficient data.
```

<a id="sym-1502629"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 15 · prototype

```
DEFINE_LOG_CATEGORY(LogBandwidthDebugger)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1502630"></a>

## CBDV::__anonad13e1850102

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 26 · function

```
CBDV::__anonad13e1850102(const TArray<FString>& Args)
```

Лямбда AST · строки 26–36

```
25 Захват лямбды — []
27 Объявляет — UClientBandwidthDebugVisualizer& Visualizer = UClientBandwidthDebugVisualizer::Get();
28 Если (Args.IsEmpty())
30   Вызывает Visualizer.CycleToNextCategory(FString())
32 Иначе
34   Вызывает Visualizer.CycleToNextCategory(Args[0])
```

<a id="sym-1502631"></a>

## UClientBandwidthDebugVisualizer::Get

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 46 · function

```
UClientBandwidthDebugVisualizer & UClientBandwidthDebugVisualizer::Get()
```

Границы Ctags · строки 46–55

```
48 Если (!Instance)
50   Записывает в Instance значение TStrongObjectPtr<UClientBandwidthDebugVisualizer>(NewObject<UClientBandwidthDebugVisualizer>())
53 Вызывает check(Instance)
54 Возвращает *Instance.Get()
```

<a id="sym-1502632"></a>

## UClientBandwidthDebugVisualizer::Initialize

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 58 · function

```
void UClientBandwidthDebugVisualizer::Initialize()
```

AST · строки 58–113

```
60 Если (!WorldActorInitialization.IsValid())
62   Записывает в WorldActorInitialization значение FWorldDelegates::OnWorldInitializedActors.AddLambda([this](const FActorsInitializedParams& InitializationParams) { if (InitializationParams.World && !IsRunningCommandlet()) { if (InitializationParams.World->WorldType != EWorldType::Game && InitializationParams.World->WorldType != EWorldType::PIE) { return; } if (CurrentWorld.IsValid() && CurrentWorld.Get() != InitializationParams.World) { // We have a new world, but an old world reference CurrentWorld->RemoveOnActorSpawnedHandler(OnActorSpawnedHandle); } CurrentWorld = InitializationParams.World; OnActorSpawnedHandle = CurrentWorld->GetOnBeginPlayEvent().AddUObject(this, &UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection); } })
83 Если (!AddDebugTextHandle.IsValid())
85   Записывает в AddDebugTextHandle значение IClientBandwidthGlobalDelegates::BindToTextAdditionForDebugDisplay([this](FStringView CategoryName, FStringView TextToPrint, float Scale, FColor Color, bool bIsSubHeader) { AddDebugMessageToVisualizer(CategoryName, TextToPrint, Scale, Color, bIsSubHeader); })
91 Если (!ClearDebugTextHandle.IsValid())
93   Записывает в ClearDebugTextHandle значение IClientBandwidthGlobalDelegates::BindToClearDebugInfoForTick([this](FStringView CategoryName) { ClearCategory(CategoryName); })
99 Если (!ConsoleAutocomplete.IsValid())
101   Записывает в ConsoleAutocomplete значение UConsole::RegisterConsoleAutoCompleteEntries.AddLambda([](TArray<FAutoCompleteCommand>& AutoCompleteList) { const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>(); AutoCompleteList.AddDefaulted(); FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last(); AutoCompleteCommand.Command = TEXT("showdebug ClientBandwidth"); AutoCompleteCommand.Desc = TEXT("Toggles display of Client Bandwidth Debug Information."); AutoCompleteCommand.Color = ConsoleSettings->AutoCompleteCommandColor; })
```

<a id="sym-1502633"></a>

## UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850202

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 63 · function

```
UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850202(const FActorsInitializedParams& InitializationParams)
```

Лямбда AST · строки 63–80

```
62 Захват лямбды — [this]
64 Если (InitializationParams.World && !IsRunningCommandlet())
66   Если (InitializationParams.World->WorldType != EWorldType::Game && InitializationParams.World->WorldType != EWorldType::PIE)
68     Завершает вызов без значения
71   Если (CurrentWorld.IsValid() && CurrentWorld.Get() != InitializationParams.World)
74     Вызывает CurrentWorld->RemoveOnActorSpawnedHandler(OnActorSpawnedHandle)
77   Записывает в CurrentWorld значение InitializationParams.World
78   Записывает в OnActorSpawnedHandle значение CurrentWorld->GetOnBeginPlayEvent().AddUObject(this, &UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection)
```

<a id="sym-1502634"></a>

## UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850302

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 86 · function

```
UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850302(FStringView CategoryName, FStringView TextToPrint, float Scale, FColor Color, bool bIsSubHeader)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Вызывает AddDebugMessageToVisualizer(CategoryName, TextToPrint, Scale, Color, bIsSubHeader)
```

<a id="sym-1502635"></a>

## UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850402

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 94 · function

```
UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850402(FStringView CategoryName)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [this]
95 Вызывает ClearCategory(CategoryName)
```

<a id="sym-1502636"></a>

## UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850502

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 102 · function

```
UClientBandwidthDebugVisualizer::Initialize::__anonad13e1850502(TArray<FAutoCompleteCommand>& AutoCompleteList)
```

Лямбда AST · строки 102–111

```
101 Захват лямбды — []
103 Объявляет — const UConsoleSettings* ConsoleSettings = GetDefault<UConsoleSettings>();
105 Вызывает AutoCompleteList.AddDefaulted()
106 Объявляет — FAutoCompleteCommand& AutoCompleteCommand = AutoCompleteList.Last();
108 Записывает в AutoCompleteCommand.Command значение TEXT("showdebug ClientBandwidth")
109 Записывает в AutoCompleteCommand.Desc значение TEXT("Toggles display of Client Bandwidth Debug Information.")
110 Записывает в AutoCompleteCommand.Color значение ConsoleSettings->AutoCompleteCommandColor
```

<a id="sym-1502637"></a>

## UClientBandwidthDebugVisualizer::Shutdown

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 115 · function

```
void UClientBandwidthDebugVisualizer::Shutdown()
```

AST · строки 115–133

```
117 Вызывает IClientBandwidthGlobalDelegates::UnbindAllToTextAdditionForDebugDisplay(AddDebugTextHandle)
118 Вызывает IClientBandwidthGlobalDelegates::UnbindAllToClearDebugInfoForTick(ClearDebugTextHandle)
120 Если (CurrentWorld.IsValid())
123   Вызывает CurrentWorld->RemoveOnActorSpawnedHandler(OnActorSpawnedHandle)
126 Вызывает FWorldDelegates::OnWorldInitializedActors.Remove(WorldActorInitialization)
127 Вызывает UConsole::RegisterConsoleAutoCompleteEntries.Remove(ConsoleAutocomplete)
129 Если (Instance)
131   Вызывает Instance.Reset()
```

<a id="sym-1502638"></a>

## UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 135 · function

```
void UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection(bool bHasBegun)
```

AST · строки 135–160

```
137 Если (CurrentWorld.IsValid() && !IsRunningCommandlet())
140   Если (APlayerController* ClientPC = Cast<APlayerController>(CurrentWorld->GetFirstPlayerController()))
142     Если (ClientPlayerController.Get() != ClientPC)
144       Записывает в ClientPlayerController значение ClientPC
146     Иначе
146       Если (ClientPlayerController.Get() == ClientPC)
149         Завершает вызов без значения
152     Объявляет — AHUD* PlayerHUD = Cast<AHUD>(ClientPlayerController->GetHUD());
153     Если (PlayerHUD)
155       Вызывает PlayerHUD->OnShowDebugInfo.AddUObject(this, &UClientBandwidthDebugVisualizer::DisplayDebugInformation)
```

<a id="sym-1502639"></a>

## UClientBandwidthDebugVisualizer::ClearCategory

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 162 · function

```
void UClientBandwidthDebugVisualizer::ClearCategory(const FStringView & CategoryName)
```

AST · строки 162–169

```
164 Объявляет — TArray<UE::ClientBandwidthDebug::FDebugTextInformation>* DebugTextList = DebugPrintText.Find(FString(CategoryName));
165 Если (DebugTextList)
167   Вызывает DebugTextList->Empty()
```

<a id="sym-1502640"></a>

## UClientBandwidthDebugVisualizer::DisplayDebugInformation

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 171 · function

```
void UClientBandwidthDebugVisualizer::DisplayDebugInformation(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 171–248

```
173 Если (DisplayInfo.IsDisplayOn(CBDV::GDebugCategoryName))
175   Объявляет — constexpr float TextPadding = 5.0f;
176   Объявляет — UFont* Font = GEngine->GetMediumFont();
177   Объявляет — float StartXPos = Canvas->DisplayDebugManager.GetXPos();
178   Объявляет — float BoxMaxX = StartXPos;
179   Объявляет — float BoxMinY = YPos;
180   Объявляет — TArray<FCanvasTextItem> TextToDraw;
182   Объявляет — FString TitleText = FString(CurrentCategory);
183   Обновляет TitleText операцией += с TEXT(" Debug Information:")
185   Объявляет — const float ScaleDenominator = (static_cast<float>(Canvas->SizeY) * Canvas->GetDPIScale());
186   Объявляет — const float MeasuredTextScale = (ScaleDenominator > 0.0f) ? static_cast<float>(Canvas->SizeX) / ScaleDenominator : 1.0f;
187   Объявляет — float SafeScaling = FMath::Max(MeasuredTextScale, 1.0f);
190   Обновляет YPos операцией += с TextPadding
193   Объявляет — FCanvasTextItem TitleTextItem(FVector2D(StartXPos + TextPadding, YPos), FText::FromString(TitleText), Font, FColor::Yellow);
194   Записывает в TitleTextItem.Scale значение FVector2D(SafeScaling, SafeScaling)
195   Вызывает TextToDraw.Add(TitleTextItem)
197   Объявляет — float TitleTextWidth = 0.0f;
198   Объявляет — float TitleTextHeight = 0.0f;
199   Вызывает HUD->GetTextSize(TitleText, TitleTextWidth, TitleTextHeight, Font, SafeScaling)
201   Записывает в BoxMaxX значение (TitleTextWidth + StartXPos > BoxMaxX) ? TitleTextWidth + StartXPos : BoxMaxX
202   Обновляет YPos операцией += с TitleTextHeight
205   Объявляет — FString CurrentCategoryString = FString(CurrentCategory);
206   Объявляет — TArray<UE::ClientBandwidthDebug::FDebugTextInformation>* DebugTextList = DebugPrintText.Find(CurrentCategoryString);
207   Если (!DebugTextList)
209     Вызывает UE_LOGF(LogBandwidthDebugger, Error, "Bandwidth Debugger attempted to display with an invalid Current Category: %ls", *CurrentCategoryString)
210     Завершает вызов без значения
213   Перебор — for (UE::ClientBandwidthDebug::FDebugTextInformation& TextInfo : *DebugTextList)
215     Объявляет — float TextScaleToUse = (TextInfo.Scale != 0.0f) ? TextInfo.Scale : MeasuredTextScale;
216     Записывает в SafeScaling значение FMath::Max(TextScaleToUse, 1.0f)
218     Если (TextInfo.bIsSubHeader)
220       Обновляет YPos операцией += с YL
223     Объявляет — FCanvasTextItem TextItem(FVector2D(StartXPos + TextPadding, YPos), FText::FromString(TextInfo.Text), Font, TextInfo.TextColor);
224     Записывает в TextItem.Scale значение FVector2D(SafeScaling, SafeScaling)
225     Вызывает TextToDraw.Add(TextItem)
227     Объявляет — float TextWidth = 0.0f;
228     Объявляет — float TextHeight = 0.0f;
229     Вызывает HUD->GetTextSize(TextInfo.Text, TextWidth, TextHeight, Font, SafeScaling)
231     Записывает в BoxMaxX значение (TextWidth + StartXPos > BoxMaxX) ? TextWidth + StartXPos : BoxMaxX
232     Обновляет YPos операцией += с TextHeight
235   Обновляет BoxMaxX операцией += с TextPadding
236   Обновляет YPos операцией += с TextPadding
239   Вызывает Canvas->SetDrawColor(FColor(0,0,0,192))
240   Вызывает Canvas->DrawTile(Cast<UTexture>(Canvas->DefaultTexture.Get()), StartXPos, BoxMinY, BoxMaxX, YPos - BoxMinY, 0.0f, 0.0f, 1.0f, 1.0f, EBlendMode::BLEND_Translucent)
241   Вызывает Canvas->SetDrawColor(FColor::White)
243   Перебор — for (FCanvasTextItem& TextItem : TextToDraw)
245     Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1502641"></a>

## UClientBandwidthDebugVisualizer::AddDebugMessageToVisualizer

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 250 · function

```
void UClientBandwidthDebugVisualizer::AddDebugMessageToVisualizer(FStringView CategoryName,FStringView TextToPrint,float Scale,FColor Color,bool bIsSubHeader)
```

AST · строки 250–265

```
252 Объявляет — TArray<UE::ClientBandwidthDebug::FDebugTextInformation>& TextList = DebugPrintText.FindOrAdd(FString(CategoryName));
253 Объявляет — UE::ClientBandwidthDebug::FDebugTextInformation TextInfo;
254 Записывает в TextInfo.Text значение FString(TextToPrint)
255 Записывает в TextInfo.Scale значение Scale
256 Записывает в TextInfo.TextColor значение Color
257 Записывает в TextInfo.bIsSubHeader значение bIsSubHeader
258 Вызывает TextList.Add(TextInfo)
260 Если (CurrentCategory.IsEmpty())
263   Записывает в CurrentCategory значение *DebugPrintText.FindKey(TextList)
```

<a id="sym-1502642"></a>

## UClientBandwidthDebugVisualizer::CycleToNextCategory

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizer.cpp, строка 267 · function

```
void UClientBandwidthDebugVisualizer::CycleToNextCategory(const FString & JumpCategory)
```

AST · строки 267–290

```
269 Если ((!JumpCategory.IsEmpty() && DebugPrintText.Find(JumpCategory)))
271   Записывает в CurrentCategory значение JumpCategory
273 Иначе
275   Объявляет — TArray<FString> CategoryList;
276   Вызывает DebugPrintText.GetKeys(CategoryList)
277   Если (!CategoryList.IsEmpty())
279     Объявляет — int32 CurrentIndex = CategoryList.IndexOfByKey(CurrentCategory);
281     Если (CurrentIndex == INDEX_NONE)
283       Записывает в CurrentIndex значение 0
286     Объявляет — int32 NextIndex = (CurrentIndex + 1) % CategoryList.Num();
287     Записывает в CurrentCategory значение CategoryList[NextIndex]
```

<a id="sym-1502643"></a>

## FClientBandwidthDebugVisualizerModule::StartupModule

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizerModule.cpp, строка 12 · function

```
void FClientBandwidthDebugVisualizerModule::StartupModule()
```

AST · строки 12–15

```
14 Вызывает UClientBandwidthDebugVisualizer::Get().Initialize()
```

<a id="sym-1502644"></a>

## FClientBandwidthDebugVisualizerModule::ShutdownModule

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Private/ClientBandwidthDebugVisualizerModule.cpp, строка 17 · function

```
void FClientBandwidthDebugVisualizerModule::ShutdownModule()
```

AST · строки 17–20

```
19 Вызывает UClientBandwidthDebugVisualizer::Get().Shutdown()
```

<a id="sym-1502645"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 15 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogBandwidthDebugger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1502646"></a>

## UE::ClientBandwidthDebug::FDebugTextInformation::FDebugTextInformation

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 26 · function

```
UE::ClientBandwidthDebug::FDebugTextInformation::FDebugTextInformation()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1502647"></a>

## UE::ClientBandwidthDebug::FDebugTextInformation::FDebugTextInformation

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 28 · function

```
UE::ClientBandwidthDebug::FDebugTextInformation::FDebugTextInformation(const FDebugTextInformation & Copy)
```

AST · строки 28–34

```
29 Инициализирует — :Scale(Copy.Scale), TextColor(Copy.TextColor), bIsSubHeader(Copy.bIsSubHeader)
33 Вызывает Text.Append(*(const_cast<FDebugTextInformation*>(&Copy)->Text))
```

<a id="sym-1502648"></a>

## UE::ClientBandwidthDebug::FDebugTextInformation::operator ==

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 36 · function

```
bool UE::ClientBandwidthDebug::FDebugTextInformation::operator ==(const FDebugTextInformation & Compare) const
```

AST · строки 36–42

```
38 Возвращает Scale == Compare.Scale && TextColor == Compare.TextColor && bIsSubHeader == Compare.bIsSubHeader && Text == Compare.Text
```

<a id="sym-1502649"></a>

## UClientBandwidthDebugVisualizer::Get

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 58 · prototype

```
UE_API UClientBandwidthDebugVisualizer & UClientBandwidthDebugVisualizer::Get()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502631)

Комментарий исходника

```
--- Static Functions ---
```

<a id="sym-1502650"></a>

## UClientBandwidthDebugVisualizer::Initialize

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 61 · prototype

```
void UClientBandwidthDebugVisualizer::Initialize()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502632)

Комментарий исходника

```
--- Lifecycle (called by module) ---
```

<a id="sym-1502651"></a>

## UClientBandwidthDebugVisualizer::Shutdown

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 62 · prototype

```
void UClientBandwidthDebugVisualizer::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502637)

<a id="sym-1502652"></a>

## UClientBandwidthDebugVisualizer::DisplayDebugInformation

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 65 · prototype

```
UE_API void UClientBandwidthDebugVisualizer::DisplayDebugInformation(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502640)

Комментарий исходника

```
Displays Categorized Information to Debug HUD
```

<a id="sym-1502653"></a>

## UClientBandwidthDebugVisualizer::AddDebugMessageToVisualizer

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 68 · prototype

```
UE_API void UClientBandwidthDebugVisualizer::AddDebugMessageToVisualizer(FStringView CategoryName,FStringView TextToPrint,float Scale,FColor Color,bool bIsSubHeader)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502641)

Комментарий исходника

```
Adds the supplied message to the Debug Text that is displayed, if category name does not exist it will be added
```

<a id="sym-1502654"></a>

## UClientBandwidthDebugVisualizer::CycleToNextCategory

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 71 · prototype

```
UE_API void UClientBandwidthDebugVisualizer::CycleToNextCategory(const FString & JumpCategory)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502642)

Комментарий исходника

```
Cycles to the next category/page of text to display
```

<a id="sym-1502655"></a>

## UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 75 · prototype

```
void UClientBandwidthDebugVisualizer::ClientPlayerControllerCollection(bool bHasBegun)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502638)

Комментарий исходника

```
Function to set trackable player controller and HUD bindings
```

<a id="sym-1502656"></a>

## UClientBandwidthDebugVisualizer::ClearCategory

Source/Runtime/Online/Experimental/ClientBandwidthDebugVisualizer/Public/ClientBandwidthDebugVisualizer.h, строка 78 · prototype

```
void UClientBandwidthDebugVisualizer::ClearCategory(const FStringView & CategoryName)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502639)

Комментарий исходника

```
Clears Category for debug entries
```

<a id="sym-1502657"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogDownlinkBandwidthManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1502658"></a>

## DLBW::__anon8e1adb3f0102

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 100 · function

```
DLBW::__anon8e1adb3f0102()
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — []
101 Объявляет — FDownlinkBandwidthManager& DLBWManager = FDownlinkBandwidthManager::Get();
102 Вызывает DLBWManager.Log(true)
```

<a id="sym-1502659"></a>

## LexToString

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 108 · function

```
FString LexToString(UE::BandwidthManager::EBandwidthPriority Value)
```

AST · строки 108–121

```
110 Выбор ветви — switch (Value)
112   Ветка UE::BandwidthManager::EBandwidthPriority::HighPriority
113     Возвращает TEXT("High Priority")
114   Ветка UE::BandwidthManager::EBandwidthPriority::MediumPriority
115     Возвращает TEXT("Medium Priority")
116   Ветка UE::BandwidthManager::EBandwidthPriority::LowPriority
117     Возвращает TEXT("Low Priority")
118   Ветка default
119     Возвращает TEXT("When Available")
```

<a id="sym-1502660"></a>

## FDownlinkBandwidthManager::Get

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 129 · function

```
FDownlinkBandwidthManager & FDownlinkBandwidthManager::Get()
```

Границы Ctags · строки 129–137

```
131 Если (!Instance)
133   Записывает в Instance значение MakeUnique<FDownlinkBandwidthManager>()
135 Вызывает check(Instance)
136 Возвращает *Instance.Get()
```

<a id="sym-1502661"></a>

## FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 139 · function

```
bool FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck()
```

AST · строки 139–145

```
141 Объявляет — int32 PassPercentage = (DLBW::GAutomationOverrideRolloutPercentage != -1) ? DLBW::GAutomationOverrideRolloutPercentage : DLBW::GRolloutPercentage;
143 Объявляет — FDownlinkBandwidthManager& DLBWManager = FDownlinkBandwidthManager::Get();
144 Возвращает static_cast<float>(PassPercentage) >= DLBWManager.RolloutPercentage
```

<a id="sym-1502662"></a>

## FDownlinkBandwidthManager::HasValueEnforcementPassed

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 147 · function

```
bool FDownlinkBandwidthManager::HasValueEnforcementPassed()
```

AST · строки 147–151

```
149 Объявляет — FDownlinkBandwidthManager& DLBWManager = FDownlinkBandwidthManager::Get();
150 Возвращает (DLBW::GAutomationOverrideEnforceDistributionAllocation || DLBW::GEnforceDistributionAllocation) && HasLocalUserPassedRolloutCheck()
```

<a id="sym-1502663"></a>

## BroadcastCVarSubscription

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 153 · function

```
void BroadcastCVarSubscription()
```

AST · строки 153–157

```
155 Объявляет — FDownlinkBandwidthManager& DLBWManager = FDownlinkBandwidthManager::Get();
156 Вызывает DLBWManager.CVarSubscriptionDelegate.Broadcast()
```

<a id="sym-1502664"></a>

## FDownlinkBandwidthManager::FDownlinkBandwidthManager

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 160 · function

```
FDownlinkBandwidthManager::FDownlinkBandwidthManager()
```

AST · строки 160–163

```
161 Пустое тело функции.
```

<a id="sym-1502665"></a>

## FDownlinkBandwidthManager::~FDownlinkBandwidthManager

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 165 · function

```
FDownlinkBandwidthManager::~FDownlinkBandwidthManager()
```

Передаёт управление TrackedServices.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает TrackedServices.Empty()
```

<a id="sym-1502666"></a>

## FDownlinkBandwidthManager::BindToCVarSubscription

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 170 · function

```
FDelegateHandle FDownlinkBandwidthManager::BindToCVarSubscription(TFunction<void ()> CallBack)
```

Возвращает результат CVarSubscriptionDelegate.AddLambda с аргументами CallBack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает CVarSubscriptionDelegate.AddLambda(CallBack)
```

<a id="sym-1502667"></a>

## FDownlinkBandwidthManager::Initialize

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 175 · function

```
void FDownlinkBandwidthManager::Initialize()
```

AST · строки 175–232

```
178 Если (UClass* ConfigClass = UDownlinkBandwidthManagerConfig::StaticClass())
180   Если (UDownlinkBandwidthManagerConfig* Config = ConfigClass->GetDefaultObject<UDownlinkBandwidthManagerConfig>())
182     Вызывает Config->SetConsoleVariablesFromConfigurables()
186 Объявляет — std::random_device Device;
187 Объявляет — std::mt19937 Generator(Device());
188 Объявляет — std::uniform_real_distribution<float> Distribution(0.0f, 100.0f);
191 Записывает в RolloutPercentage значение Distribution(Generator)
194 Вызывает SetIncomingBandwidthCap(DLBW::GDefaultBandwidthToAllocate)
196 Объявляет — FBandwidthMeasurementTool& BandwidthTool = FBandwidthMeasurementTool::Get();
197 Вызывает BandwidthTool.RegisterForCompletedMeasurement([this](uint64 MeasurementInBps) { const int32 RestrictedCap = static_cast<int32>(static_cast<float>(MeasurementInBps) * FMath::Clamp(DLBW::GBandwidthPercentageToUse, 0.0f, 1.0f)); const uint64 MeasurementInKbps = RestrictedCap / UE::BandwidthManager::KilobitsToBytesConversionValue; SetIncomingBandwidthCap(static_cast<int32>(MeasurementInKbps)); // Track measurement outcome for telemetry so we can report whether bandwidth // estimation ran and produced a valid result, independent of the cap applied above. bTelemetryMeasurementCompleted = true; bTelemetryMeasurementSuccess = (MeasurementInBps > 0); })
211 Вызывает DLBW::CVarDLBWOverrideRolloutPercentage->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda( [](IConsoleVariable* ConsoleVariable) { BroadcastCVarSubscription(); }))
217 Вызывает DLBW::CVarDLBWDefaultBandwidthToAllocate->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda( [this](IConsoleVariable* ConsoleVariable) { int32 NewCap; ConsoleVariable->GetValue(NewCap); SetIncomingBandwidthCap(NewCap); }))
226 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda([this](float InDeltaSeconds)->bool { // let's us evaluate distribution on time cycle needs should anything change Tick(); return true; }), DLBW::CVarDLBWDistributionPolling.GetValueOnAnyThread())
```

<a id="sym-1502668"></a>

## FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0202

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 198 · function

```
FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0202(uint64 MeasurementInBps)
```

Лямбда AST · строки 198–209

```
197 Захват лямбды — [this]
199 Объявляет — const int32 RestrictedCap = static_cast<int32>(static_cast<float>(MeasurementInBps) * FMath::Clamp(DLBW::GBandwidthPercentageToUse, 0.0f, 1.0f));
202 Объявляет — const uint64 MeasurementInKbps = RestrictedCap / UE::BandwidthManager::KilobitsToBytesConversionValue;
203 Вызывает SetIncomingBandwidthCap(static_cast<int32>(MeasurementInKbps))
207 Записывает в bTelemetryMeasurementCompleted значение true
208 Записывает в bTelemetryMeasurementSuccess значение (MeasurementInBps > 0)
```

<a id="sym-1502669"></a>

## FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0302

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 213 · function

```
FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0302(IConsoleVariable* ConsoleVariable)
```

Лямбда AST · строки 213–215

```
212 Захват лямбды — []
214 Вызывает BroadcastCVarSubscription()
```

<a id="sym-1502670"></a>

## FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0402

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 219 · function

```
FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0402(IConsoleVariable* ConsoleVariable)
```

Лямбда AST · строки 219–223

```
218 Захват лямбды — [this]
220 Объявляет — int32 NewCap;
221 Вызывает ConsoleVariable->GetValue(NewCap)
222 Вызывает SetIncomingBandwidthCap(NewCap)
```

<a id="sym-1502671"></a>

## FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0502

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 227 · function

```
bool FDownlinkBandwidthManager::Initialize::__anon8e1adb3f0502(float InDeltaSeconds)
```

Лямбда AST · строки 227–231

```
226 Захват лямбды — [this]
229 Вызывает Tick()
230 Возвращает true
```

<a id="sym-1502672"></a>

## FDownlinkBandwidthManager::Shutdown

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 234 · function

```
void FDownlinkBandwidthManager::Shutdown()
```

AST · строки 234–238

```
236 Вызывает FTSTicker::GetCoreTicker().RemoveTicker(TickHandle)
237 Вызывает PriorityBucketMapping.Empty()
```

<a id="sym-1502673"></a>

## FDownlinkBandwidthManager::SetIncomingBandwidthCap

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 240 · function

```
void FDownlinkBandwidthManager::SetIncomingBandwidthCap(int32 InKbps)
```

AST · строки 240–251

```
242 Объявляет — UE::TScopeLock Lock(Mutex);
244 Если (CapKbps != InKbps)
246   Записывает в CapKbps значение InKbps
249   Вызывает GeneratePriorityBucketMap()
```

<a id="sym-1502674"></a>

## FDownlinkBandwidthManager::RegisterMonitoredService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 253 · function

```
UE::BandwidthManager::FServiceHandleID FDownlinkBandwidthManager::RegisterMonitoredService(const FString & ServiceName,UE::BandwidthManager::FManagedServiceConfigurableData & ServiceConfigData,bool StartActive,FOnBandwidthUpdate && Callback)
```

AST · строки 253–283

```
259 Объявляет — UE::TScopeLock Lock(Mutex);
261 Объявляет — FManagedService NewService(MoveTemp(Callback));
262 Записывает в NewService.DebugName значение ServiceName
263 Записывает в NewService.ConfigData значение ServiceConfigData
264 Записывает в NewService.bActiveConnection значение StartActive
266 Операция — NextServiceId++
267 Вызывает TrackedServices.Emplace(NextServiceId, NewService)
269 Вызывает TrackedServices.ValueSort([&](const FManagedService& ServiceA, const FManagedService& ServiceB) { uint8 ValueA = (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? ServiceA.ConfigData.IdleGameplayPriority : ServiceA.ConfigData.InGameplayPriority; uint8 ValueB = (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? ServiceB.ConfigData.IdleGameplayPriority : ServiceB.ConfigData.InGameplayPriority; // Sorts in ascending priority, so lower numerical (higher listed) services can be allotted to first return ValueA < ValueB; })
277 Если (StartActive)
279   Вызывает GeneratePriorityBucketMap()
282 Возвращает NextServiceId
```

<a id="sym-1502675"></a>

## FDownlinkBandwidthManager::RegisterMonitoredService::__anon8e1adb3f0602

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 270 · function

```
FDownlinkBandwidthManager::RegisterMonitoredService::__anon8e1adb3f0602(const FManagedService& ServiceA, const FManagedService& ServiceB)
```

Лямбда AST · строки 270–275

```
269 Захват лямбды — [&]
271 Объявляет — uint8 ValueA = (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? ServiceA.ConfigData.IdleGameplayPriority : ServiceA.ConfigData.InGameplayPriority;
272 Объявляет — uint8 ValueB = (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? ServiceB.ConfigData.IdleGameplayPriority : ServiceB.ConfigData.InGameplayPriority;
274 Возвращает ValueA < ValueB
```

<a id="sym-1502676"></a>

## FDownlinkBandwidthManager::UnregisterMonitoredService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 286 · function

```
void FDownlinkBandwidthManager::UnregisterMonitoredService(UE::BandwidthManager::FServiceHandleID & ServiceID)
```

AST · строки 286–301

```
288 Объявляет — UE::TScopeLock Lock(Mutex);
290 Если (ServiceID == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
292   Завершает вызов без значения
296 Если (TrackedServices.Remove(ServiceID) != 0)
298   Записывает в ServiceID значение UE_INVALID_BANDWIDTH_SERVICE_HANDLE
299   Вызывает GeneratePriorityBucketMap()
```

<a id="sym-1502677"></a>

## FDownlinkBandwidthManager::UnbindToCVarSubscription

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 303 · function

```
void FDownlinkBandwidthManager::UnbindToCVarSubscription(FDelegateHandle & Handle)
```

AST · строки 303–309

```
305 Если (Handle.IsValid())
307   Вызывает CVarSubscriptionDelegate.Remove(Handle)
```

<a id="sym-1502678"></a>

## FDownlinkBandwidthManager::SetActivationForService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 311 · function

```
void FDownlinkBandwidthManager::SetActivationForService(const UE::BandwidthManager::FServiceHandleID & ServiceID,bool ActiveState)
```

AST · строки 311–328

```
313 Объявляет — UE::TScopeLock Lock(Mutex);
315 Если (ServiceID == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
317   Завершает вызов без значения
320 Если (FManagedService* Service = TrackedServices.Find(ServiceID))
322   Если (Service->bActiveConnection != ActiveState)
324     Записывает в Service->bActiveConnection значение ActiveState
325     Вызывает GeneratePriorityBucketMap()
```

<a id="sym-1502679"></a>

## FDownlinkBandwidthManager::ChangeServicePriority

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 330 · function

```
void FDownlinkBandwidthManager::ChangeServicePriority(const UE::BandwidthManager::FServiceHandleID & ServiceID,UE::BandwidthManager::EBandwidthPriority NewPriority,UE::BandwidthManager::EBandwidthDistributionPriorityState PriorityState)
```

AST · строки 330–365

```
332 Объявляет — UE::TScopeLock Lock(Mutex);
334 Если (ServiceID == UE_INVALID_BANDWIDTH_SERVICE_HANDLE)
336   Завершает вызов без значения
339 Если (FManagedService* Service = TrackedServices.Find(ServiceID))
341   Объявляет — bool DidPriorityChange = false;
342   Выбор ветви — switch (PriorityState)
344     Ветка UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay
345       Записывает в DidPriorityChange значение Service->ConfigData.IdleGameplayPriority != NewPriority
346       Записывает в Service->ConfigData.IdleGameplayPriority значение NewPriority
347       Выходит из ближайшего цикла или switch — break;
348     Ветка UE::BandwidthManager::EBandwidthDistributionPriorityState::InGameplay
349       Записывает в DidPriorityChange значение Service->ConfigData.InGameplayPriority != NewPriority
350       Записывает в Service->ConfigData.InGameplayPriority значение NewPriority
351       Выходит из ближайшего цикла или switch — break;
352     Ветка default
353       Записывает в DidPriorityChange значение Service->ConfigData.InGameplayPriority != NewPriority || Service->ConfigData.IdleGameplayPriority != NewPriority
355       Записывает в Service->ConfigData.IdleGameplayPriority значение NewPriority
356       Записывает в Service->ConfigData.InGameplayPriority значение NewPriority
357       Выходит из ближайшего цикла или switch — break;
360   Если (DidPriorityChange)
362     Вызывает GeneratePriorityBucketMap()
```

<a id="sym-1502680"></a>

## FDownlinkBandwidthManager::GetCurrentMaxAvailableBandwidthInBytes

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 367 · function

```
int32 FDownlinkBandwidthManager::GetCurrentMaxAvailableBandwidthInBytes()
```

AST · строки 367–380

```
369 Объявляет — int32 AvailableBandwithKbps = FMath::Abs(CapKbps);
371 Если (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::InGameplay)
373   Объявляет — int32 ReducedBandwidth = CapKbps - ReservedGameplayBandwidthKbps;
374   Записывает в AvailableBandwithKbps значение (ReducedBandwidth <= 0) ? DLBW::GMinRequiredBandwidthDuringGameplay : ReducedBandwidth
378 Объявляет — constexpr int32 IntMax = TNumericLimits<int32>::Max();
379 Возвращает (AvailableBandwithKbps > IntMax / UE::BandwidthManager::KilobitsToBytesConversionValue) ? IntMax : AvailableBandwithKbps * UE::BandwidthManager::KilobitsToBytesConversionValue
```

<a id="sym-1502681"></a>

## FDownlinkBandwidthManager::SetDistributionGameplayState

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 382 · function

```
void FDownlinkBandwidthManager::SetDistributionGameplayState(UE::BandwidthManager::EBandwidthDistributionPriorityState State)
```

AST · строки 382–391

```
384 Объявляет — UE::TScopeLock Lock(Mutex);
386 Если (CurrentGameplayPriorityState != State)
388   Записывает в CurrentGameplayPriorityState значение State
389   Вызывает GeneratePriorityBucketMap()
```

<a id="sym-1502682"></a>

## FDownlinkBandwidthManager::Tick

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 393 · function

```
void FDownlinkBandwidthManager::Tick()
```

AST · строки 393–403

```
396 Вызывает DistributeBandwidth()
398 Ветка препроцессора — #if CSV_PROFILER_STATS
399   Вызывает UpdateCsvStats()
402 Вызывает Log(DLBW::GEnableLogPrinting)
```

<a id="sym-1502683"></a>

## FDownlinkBandwidthManager::UpdateCsvStats

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 406 · function

```
void FDownlinkBandwidthManager::UpdateCsvStats()
```

AST · строки 406–442

```
408 Если (!FCsvProfiler::Get()->IsCapturing())
410   Завершает вызов без значения
413 Объявляет — const FBandwidthAllocatorTelemetry Snapshot = GetTelemetrySnapshot();
415 Объявляет — const int32 DeltaDecisions = Snapshot.DecisionCount - CsvPreviousDecisionCount;
416 Объявляет — const int32 DeltaReallocations = Snapshot.ReallocationCount - CsvPreviousReallocationCount;
417 Объявляет — const int32 DeltaErrors = Snapshot.AllocatorErrors - CsvPreviousAllocatorErrors;
418 Записывает в CsvPreviousDecisionCount значение Snapshot.DecisionCount
419 Записывает в CsvPreviousReallocationCount значение Snapshot.ReallocationCount
420 Записывает в CsvPreviousAllocatorErrors значение Snapshot.AllocatorErrors
423 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, EffectiveBandwidthKbps, Snapshot.EffectiveBandwidthKbps, ECsvCustomStatOp::Set)
424 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, NumRegisteredSystems, Snapshot.NumRegisteredSystems, ECsvCustomStatOp::Set)
425 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, Enabled, Snapshot.bEnabled ? 1 : 0, ECsvCustomStatOp::Set)
426 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, Enforcing, Snapshot.bEnforcing ? 1 : 0, ECsvCustomStatOp::Set)
427 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, InGameplay, Snapshot.bInGameplay ? 1 : 0, ECsvCustomStatOp::Set)
428 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, BandwidthPercentage, Snapshot.BandwidthPercentage, ECsvCustomStatOp::Set)
429 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MinGameplayReserveKbps, Snapshot.MinGameplayReserveKbps, ECsvCustomStatOp::Set)
432 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, DecisionsPerTick, DeltaDecisions, ECsvCustomStatOp::Set)
433 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, ReallocationsPerTick, DeltaReallocations, ECsvCustomStatOp::Set)
434 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, ErrorsPerTick, DeltaErrors, ECsvCustomStatOp::Set)
437 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MeasuredBandwidthKbps, Snapshot.MeasuredBandwidthKbps, ECsvCustomStatOp::Set)
438 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MeasurementAverageKbps, Snapshot.MeasurementAverageKbps, ECsvCustomStatOp::Set)
439 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MeasurementMinKbps, Snapshot.MeasurementMinKbps, ECsvCustomStatOp::Set)
440 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MeasurementMaxKbps, Snapshot.MeasurementMaxKbps, ECsvCustomStatOp::Set)
441 Вызывает CSV_CUSTOM_STAT(BandwidthAllocator, MeasurementVariancePct, Snapshot.MeasurementVariancePercent, ECsvCustomStatOp::Set)
```

<a id="sym-1502684"></a>

## FDownlinkBandwidthManager::GeneratePriorityBucketMap

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 445 · function

```
void FDownlinkBandwidthManager::GeneratePriorityBucketMap()
```

AST · строки 445–526

```
447 Объявляет — UE::TScopeLock Lock(Mutex);
449 Объявляет — int32 BandwidthBudgetBytes = GetCurrentMaxAvailableBandwidthInBytes();
450 Если (BandwidthBudgetBytes <= 0)
452   Операция — TelemetryAllocatorErrors++
453   Вызывает UE_LOGF(LogDownlinkBandwidthManager, Warning, "%ls - BandwidthBudgetPerFrame was set to less than 0. Value: %i, CapKbps: %i", UE_SOURCE_LOCATION, BandwidthBudgetBytes, CapKbps)
455   Завершает вызов без значения
459 Если (PriorityBucketMapping.Num() != 0)
461   Вызывает PriorityBucketMapping.Reset()
465 Перебор — for (TPair<UE::BandwidthManager::FServiceHandleID, FManagedService>& ServicePair : TrackedServices)
467   Объявляет — const FManagedService& ServiceRef = ServicePair.Value;
468   Если (!ServiceRef.bActiveConnection)
471     Переходит к следующей итерации — continue;
474   Объявляет — UE::BandwidthManager::FPriorityBucket& PriorityBucket = PriorityBucketMapping.FindOrAdd(GetPriorityValueForService(ServiceRef));
475   Операция — PriorityBucket.NumberOfServicesAtPriority++
479 Объявляет — const int32 InitialBandwidthToBudget = BandwidthBudgetBytes;
480 Объявляет — uint8 WeightBiasExponent = FMath::Max<uint8>(1, static_cast<uint8>(DLBW::CVarDLBWPriorityWeightExponent.GetValueOnAnyThread()));
481 Объявляет — const int32 BucketCount = PriorityBucketMapping.Num();
482 Объявляет — int32 BucketNumber = 0;
483 Объявляет — double OverallReduction = 0.0;
484 Перебор — for (TPair<UE::BandwidthManager::EBandwidthPriority, UE::BandwidthManager::FPriorityBucket>& PriorityPair : PriorityBucketMapping)
486   Если (BandwidthBudgetBytes <= 0)
489     Выходит из ближайшего цикла или switch — break;
492   Объявляет — UE::BandwidthManager::FPriorityBucket& BucketRef = PriorityPair.Value;
505   Если (++BucketNumber == BucketCount)
508     Записывает в BucketRef.BandwidthAllocationForPriority значение BandwidthBudgetBytes
510   Иначе
512     Объявляет — double WeightedPercentage = FMath::InterpEaseOut<double>(0.0, 1.0 - OverallReduction, 1.0f / (float)BucketCount, WeightBiasExponent);
513     Обновляет OverallReduction операцией += с WeightedPercentage
516     Объявляет — int32 WeightedBandwidth = static_cast<int32>(static_cast<double>(InitialBandwidthToBudget) * WeightedPercentage);
517     Обновляет BandwidthBudgetBytes операцией -= с FMath::Min<int32>(WeightedBandwidth, BandwidthBudgetBytes)
519     Записывает в BucketRef.BandwidthAllocationForPriority значение WeightedBandwidth
525 Вызывает DistributeBandwidth()
```

<a id="sym-1502685"></a>

## FDownlinkBandwidthManager::DistributeBandwidth

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 528 · function

```
void FDownlinkBandwidthManager::DistributeBandwidth()
```

AST · строки 528–608

```
530 Объявляет — UE::TScopeLock Lock(Mutex);
532 Операция — TelemetryDecisionCount++
534 Объявляет — int32 BandwidthBudgetBytes = GetCurrentMaxAvailableBandwidthInBytes();
535 Если (BandwidthBudgetBytes <= 0)
537   Вызывает UE_LOGF(LogDownlinkBandwidthManager, Warning, "%ls - BandwidthBudgetPerFrame was set to less than 0. Value: %i, CapKbps: %i", UE_SOURCE_LOCATION, BandwidthBudgetBytes, CapKbps)
539   Завершает вызов без значения
543 Перебор — for (TPair<UE::BandwidthManager::FServiceHandleID, FManagedService>& ServicePair : TrackedServices)
545   Если (BandwidthBudgetBytes <= 0)
548     Выходит из ближайшего цикла или switch — break;
551   Объявляет — FManagedService& ServiceRef = ServicePair.Value;
552   Если (!ServiceRef.bActiveConnection)
555     Если (ServiceRef.OnBandwidthUpdate.IsSet() && ServiceRef.AllotedBandwidthKbps > 0)
557       Записывает в ServiceRef.AllotedBandwidthKbps значение 0
558       Вызывает ServiceRef.OnBandwidthUpdate(MoveTemp(ServiceRef.AllotedBandwidthKbps))
560     Переходит к следующей итерации — continue;
563   Если (UE::BandwidthManager::FPriorityBucket* PriorityBucket = PriorityBucketMapping.Find(GetPriorityValueForService(ServiceRef)))
566     Объявляет — int32 CurrentServiceAbsoluteBandwidth = PriorityBucket->BandwidthAllocationForPriority / PriorityBucket->NumberOfServicesAtPriority;
569     Объявляет — int32 BandwidthToUse = FMath::Min(BandwidthBudgetBytes,CurrentServiceAbsoluteBandwidth) / UE::BandwidthManager::KilobitsToBytesConversionValue;
570     Если (ServiceRef.ConfigData.ComparisonValue.IsValid())
573       Объявляет — int32 ComparisonBandwidth = FMath::Max(0, *ServiceRef.ConfigData.ComparisonValue.Get());
574       Записывает в ServiceRef.AllotedBandwidthKbps значение FMath::Min(BandwidthToUse, ComparisonBandwidth)
576     Иначе
578       Записывает в ServiceRef.AllotedBandwidthKbps значение BandwidthToUse
582     Обновляет BandwidthBudgetBytes операцией -= с ServiceRef.AllotedBandwidthKbps * UE::BandwidthManager::KilobitsToBytesConversionValue
584     Если (DLBW::GEnforceDistributionAllocation && ServiceRef.OnBandwidthUpdate.IsSet() && ServiceRef.AllotedBandwidthKbps > 0)
586       Вызывает ServiceRef.OnBandwidthUpdate(MoveTemp(ServiceRef.AllotedBandwidthKbps))
592 Перебор — for (const TPair<UE::BandwidthManager::FServiceHandleID, FManagedService>& ServicePair : TrackedServices)
594   Объявляет — const int32* PreviousAllocation = PreviousAllocations.Find(ServicePair.Key);
595   Если (PreviousAllocation && *PreviousAllocation != ServicePair.Value.AllotedBandwidthKbps)
597     Операция — TelemetryReallocationCount++
598     Выходит из ближайшего цикла или switch — break;
603 Вызывает PreviousAllocations.Reset()
604 Перебор — for (const TPair<UE::BandwidthManager::FServiceHandleID, FManagedService>& ServicePair : TrackedServices)
606   Вызывает PreviousAllocations.Add(ServicePair.Key, ServicePair.Value.AllotedBandwidthKbps)
```

<a id="sym-1502686"></a>

## FDownlinkBandwidthManager::GetPriorityValueForService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 610 · function

```
UE::BandwidthManager::EBandwidthPriority FDownlinkBandwidthManager::GetPriorityValueForService(const FManagedService & MonitoredService) const
```

AST · строки 610–613

```
612 Возвращает (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? MonitoredService.ConfigData.IdleGameplayPriority : MonitoredService.ConfigData.InGameplayPriority
```

<a id="sym-1502687"></a>

## FDownlinkBandwidthManager::Log

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 615 · function

```
void FDownlinkBandwidthManager::Log(bool bPrint)
```

AST · строки 615–715

```
617 Объявляет — constexpr const FStringView CategoryName = TEXT("Downlink Bandwidth Manager");
618 Объявляет — constexpr const float CategoryScale = 2.0f;
619 Объявляет — constexpr const float EntryScale = 1.25;
620 Объявляет — const FColor CategoryColor = FColor::Emerald;
621 Объявляет — const FColor EntryColor = FColor::Cyan;
622 Объявляет — TArray<FString> LogText;
624 Объявляет — auto WriteLogEntry = [bPrint, &LogText, &CategoryName](const FString& Message, float Scale, FColor Color, bool bIsSubHeader = false) { IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(CategoryName, Message, Scale, Color, bIsSubHeader); if (bPrint) { LogText.Add(Message); } };
634 Вызывает IClientBandwidthGlobalDelegates::ClearDebugInfoForTick(CategoryName)
636 Объявляет — FString PrintMsg = TEXT("FDownlinkBandwidthManager Internal Data:");
637 Вызывает WriteLogEntry(PrintMsg, CategoryScale, CategoryColor, true)
639 Записывает в PrintMsg значение FString::Printf(TEXT("Default Bandwidth Cap in Kbps: %i"), static_cast<int>(DLBW::GDefaultBandwidthToAllocate))
640 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
642 Записывает в PrintMsg значение FString::Printf(TEXT("Minimum Bandwidth Cap during gameplay in Kbps: %i"), static_cast<int>(DLBW::GMinRequiredBandwidthDuringGameplay))
643 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
645 Записывает в PrintMsg значение FString::Printf(TEXT("Current Bandwidth Cap in Kbps: %i"), static_cast<int>(CapKbps))
646 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
648 Записывает в PrintMsg значение FString::Printf(TEXT("Current Gameplay Priority State: %ls"), (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::IdleGameplay) ? TEXT("Outside Normal Gameplay") : TEXT("In Active Gameplay"))
650 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
652 Записывает в PrintMsg значение FString::Printf(TEXT("Tick Polling in seconds: %0.3f"), DLBW::CVarDLBWDistributionPolling.GetValueOnAnyThread())
653 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
655 Записывает в PrintMsg значение TEXT("FDownlinkBandwidthManager Prioritization:")
656 Вызывает WriteLogEntry(PrintMsg, CategoryScale, CategoryColor, true)
658 Записывает в PrintMsg значение FString::Printf(TEXT("Priority Weight Exponent: %i"), static_cast<int>(DLBW::CVarDLBWPriorityWeightExponent.GetValueOnAnyThread()))
659 Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
661 Перебор — for (TPair<UE::BandwidthManager::EBandwidthPriority, UE::BandwidthManager::FPriorityBucket>& BucketData : PriorityBucketMapping)
663   Записывает в PrintMsg значение FString::Printf(TEXT("Bucket Priority Value: %ls"), *LexToString(BucketData.Key))
664   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
666   Записывает в PrintMsg значение FString::Printf(TEXT("Bucket Service Count: %u"), static_cast<unsigned int>(BucketData.Value.NumberOfServicesAtPriority))
667   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
669   Записывает в PrintMsg значение FString::Printf(TEXT("Bandwidth for this Bucket: %i"), static_cast<int>(BucketData.Value.BandwidthAllocationForPriority))
670   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
673 Записывает в PrintMsg значение TEXT("FDownlinkBandwidthManager Tracked Services:")
674 Вызывает WriteLogEntry(PrintMsg, CategoryScale, CategoryColor, true)
676 Перебор — for (const TPair<UE::BandwidthManager::FServiceHandleID, FManagedService>& ServiceData : TrackedServices)
678   Записывает в PrintMsg значение FString::Printf(TEXT("Tracked Service ID: %i, Name: %ls"), static_cast<int>(ServiceData.Key), *ServiceData.Value.DebugName)
679   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
681   Записывает в PrintMsg значение FString::Printf(TEXT("Service Gameplay Priority Value: %ls"), *LexToString(ServiceData.Value.ConfigData.InGameplayPriority))
682   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
684   Записывает в PrintMsg значение FString::Printf(TEXT("Service Idle Priority Value: %ls"), *LexToString(ServiceData.Value.ConfigData.IdleGameplayPriority))
685   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
687   Записывает в PrintMsg значение FString::Printf(TEXT("Is Service Currently Active: %ls"), (ServiceData.Value.bActiveConnection) ? TEXT("True") : TEXT("False"))
688   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
690   Записывает в PrintMsg значение TEXT("Service Comparison Value: Null")
691   Если (ServiceData.Value.ConfigData.ComparisonValue.IsValid())
693     Записывает в PrintMsg значение FString::Printf(TEXT("Service Comparison Value: %i"), static_cast<int>(*ServiceData.Value.ConfigData.ComparisonValue.Get()))
695   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
697   Записывает в PrintMsg значение FString::Printf(TEXT("Service Allotted Bandwidth in Kbps: %i"), static_cast<int>(ServiceData.Value.AllotedBandwidthKbps))
698   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
700   Записывает в PrintMsg значение FString::Printf(TEXT("Service Bound Callback: %ls"), (ServiceData.Value.OnBandwidthUpdate.IsSet()) ? TEXT("Set") : TEXT("Unset"))
701   Вызывает WriteLogEntry(PrintMsg, EntryScale, EntryColor)
704 Если (bPrint)
706   Вызывает UE_LOGF(LogDownlinkBandwidthManager, Log, "FDownlinkBandwidthManager Logging Breakdown:")
708   Перебор — for (const FString& Text : LogText)
710     Вызывает UE_LOGF(LogDownlinkBandwidthManager, Log, "%ls", *Text)
713   Вызывает UE_LOGF(LogDownlinkBandwidthManager, Log, "FDownlinkBandwidthManager Logging Complete.")
```

<a id="sym-1502688"></a>

## FDownlinkBandwidthManager::Log::__anon8e1adb3f0702

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 625 · function

```
FDownlinkBandwidthManager::Log::__anon8e1adb3f0702(const FString& Message, float Scale, FColor Color, bool bIsSubHeader = false)
```

Лямбда AST · строки 625–631

```
624 Захват лямбды — [bPrint, &LogText, &CategoryName]
626 Вызывает IClientBandwidthGlobalDelegates::AddTextToDebugDisplay(CategoryName, Message, Scale, Color, bIsSubHeader)
627 Если (bPrint)
629   Вызывает LogText.Add(Message)
```

<a id="sym-1502689"></a>

## FDownlinkBandwidthManager::GetNumRegisteredServices

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 717 · function

```
int32 FDownlinkBandwidthManager::GetNumRegisteredServices() const
```

AST · строки 717–721

```
719 Объявляет — UE::TScopeLock Lock(Mutex);
720 Возвращает TrackedServices.Num()
```

<a id="sym-1502690"></a>

## FDownlinkBandwidthManager::GetTelemetrySnapshot

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 723 · function

```
FBandwidthAllocatorTelemetry FDownlinkBandwidthManager::GetTelemetrySnapshot() const
```

AST · строки 723–783

```
725 Объявляет — FBandwidthAllocatorTelemetry Telemetry;
727 Объявляет — bool bMeasurementCompleted = false;
731 Объявляет — UE::TScopeLock Lock(Mutex);
733 Записывает в Telemetry.bEnabled значение TrackedServices.Num() > 0
734 Записывает в Telemetry.EffectiveBandwidthKbps значение CapKbps
735 Записывает в Telemetry.NumRegisteredSystems значение TrackedServices.Num()
736 Записывает в Telemetry.DecisionCount значение TelemetryDecisionCount
737 Записывает в Telemetry.ReallocationCount значение TelemetryReallocationCount
738 Записывает в Telemetry.AllocatorErrors значение TelemetryAllocatorErrors
739 Записывает в Telemetry.bMeasurementSuccess значение bTelemetryMeasurementSuccess
740 Записывает в Telemetry.bInGameplay значение (CurrentGameplayPriorityState == UE::BandwidthManager::EBandwidthDistributionPriorityState::InGameplay)
741 Записывает в bMeasurementCompleted значение bTelemetryMeasurementCompleted
746 Объявляет — static IConsoleVariable* UseDLBWManagerCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("iax.UseDLBWManager"));
747 Записывает в Telemetry.bEnforcing значение UseDLBWManagerCVar ? UseDLBWManagerCVar->GetBool() : false
749 Записывает в Telemetry.BandwidthPercentage значение DLBW::GBandwidthPercentageToUse
750 Записывает в Telemetry.MinGameplayReserveKbps значение DLBW::GMinRequiredBandwidthDuringGameplay
753 Объявляет — const FBandwidthMeasurementTool& BWTool = FBandwidthMeasurementTool::Get();
754 Объявляет — const FBandwidthMeasurementTool::FBandwidthSnapshotData& MeasurementData = BWTool.GetTelemetryData();
756 Если (bMeasurementCompleted)
758   Записывает в Telemetry.MeasurementResult значение Telemetry.bMeasurementSuccess ? TEXT("Success") : TEXT("Failed")
759   Записывает в Telemetry.MeasuredBandwidthKbps значение static_cast<int32>(MeasurementData.RecentMeasurementInBps / UE::BandwidthManager::KilobitsToBytesConversionValue)
760   Записывает в Telemetry.MeasurementDurationSec значение static_cast<float>(MeasurementData.RecentMeasurementTime)
761   Записывает в Telemetry.MeasurementRequestCount значение static_cast<int32>(MeasurementData.FinishRequestCount)
762   Записывает в Telemetry.MeasurementCompletedCount значение static_cast<int32>(MeasurementData.CompleteRequestCount)
763   Записывает в Telemetry.MeasurementHistoryCount значение static_cast<int32>(MeasurementData.RecentMeasurementCount)
764   Записывает в Telemetry.MeasurementAverageKbps значение static_cast<int32>(MeasurementData.RecentAverageInBps / UE::BandwidthManager::KilobitsToBytesConversionValue)
767   Если (const TOptional<FBandwidthMeasurementTool::FMeasurementQualityStats> QualityStats = BWTool.ComputeMeasurementQuality())
769     Записывает в Telemetry.MeasurementVariancePercent значение QualityStats->VariancePercent
770     Записывает в Telemetry.MeasurementMinKbps значение static_cast<int32>(QualityStats->MinBps / UE::BandwidthManager::KilobitsToBytesConversionValue)
771     Записывает в Telemetry.MeasurementMaxKbps значение static_cast<int32>(QualityStats->MaxBps / UE::BandwidthManager::KilobitsToBytesConversionValue)
774 Иначе
776   Записывает в Telemetry.MeasurementResult значение TEXT("NotAttempted")
780 Записывает в Telemetry.MeasurementWarmupSec значение BWTool.GetTimeNeededForMeasurement()
782 Возвращает Telemetry
```

<a id="sym-1502691"></a>

## FDownlinkBandwidthManager::ResetTelemetryCounters

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManager.cpp, строка 785 · function

```
void FDownlinkBandwidthManager::ResetTelemetryCounters()
```

AST · строки 785–793

```
787 Объявляет — UE::TScopeLock Lock(Mutex);
789 Записывает в TelemetryDecisionCount значение 0
790 Записывает в TelemetryReallocationCount значение 0
791 Записывает в TelemetryAllocatorErrors значение 0
```

<a id="sym-1502692"></a>

## UDownlinkBandwidthManagerConfig::PostReloadConfig

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManagerConfig.cpp, строка 7 · function

```
void UDownlinkBandwidthManagerConfig::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

Передаёт управление SetConsoleVariablesFromConfigurables без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает SetConsoleVariablesFromConfigurables()
```

<a id="sym-1502693"></a>

## UDownlinkBandwidthManagerConfig::SetConsoleVariablesFromConfigurables

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManagerConfig.cpp, строка 12 · function

```
void UDownlinkBandwidthManagerConfig::SetConsoleVariablesFromConfigurables()
```

AST · строки 12–25

```
14 Записывает в RolloutPercentage значение FMath::Clamp(RolloutPercentage, 0, 100)
16 Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("net.DLBW.RolloutChance")))
18   Вызывает ConsoleVariable->Set(RolloutPercentage, ECVF_SetByCode)
21 Если (IConsoleVariable* ConsoleVariable = IConsoleManager::Get().FindConsoleVariable(TEXT("net.DLBW.Enforcement")))
23   Вызывает ConsoleVariable->Set(EnforceDistributionAllocation, ECVF_SetByCode)
```

<a id="sym-1502694"></a>

## FDownlinkBandwidthManagerModule::StartupModule

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManagerModule.cpp, строка 14 · function

```
void FDownlinkBandwidthManagerModule::StartupModule()
```

AST · строки 14–17

```
16 Вызывает FDownlinkBandwidthManager::Get().Initialize()
```

<a id="sym-1502695"></a>

## FDownlinkBandwidthManagerModule::ShutdownModule

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Private/DownlinkBandwidthManagerModule.cpp, строка 19 · function

```
void FDownlinkBandwidthManagerModule::ShutdownModule()
```

AST · строки 19–22

```
21 Вызывает FDownlinkBandwidthManager::Get().Shutdown()
```

<a id="sym-1502696"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 11 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogDownlinkBandwidthManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1502697"></a>

## UE::BandwidthManager::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 39 · prototype

```
UE::BandwidthManager::DECLARE_MULTICAST_DELEGATE(FOnCVarSetSubscription)
```

Явное объявление · строки 39–39

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCVarSetSubscription). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1502698"></a>

## UE::BandwidthManager::FManagedServiceConfigurableData::FManagedServiceConfigurableData

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 43 · function

```
UE::BandwidthManager::FManagedServiceConfigurableData::FManagedServiceConfigurableData()
```

AST · строки 43–47

```
44 Инициализирует — : ComparisonValue(nullptr), InGameplayPriority(EBandwidthPriority::WhenAvailable), IdleGameplayPriority(EBandwidthPriority::WhenAvailable)
46 Пустое тело функции.
```

<a id="sym-1502699"></a>

## UE::BandwidthManager::FManagedServiceConfigurableData::FManagedServiceConfigurableData

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 49 · function

```
UE::BandwidthManager::FManagedServiceConfigurableData::FManagedServiceConfigurableData(const FManagedServiceConfigurableData & Copyable)
```

AST · строки 49–53

```
50 Инициализирует — : ComparisonValue(Copyable.ComparisonValue), InGameplayPriority(Copyable.InGameplayPriority), IdleGameplayPriority(Copyable.IdleGameplayPriority)
52 Пустое тело функции.
```

<a id="sym-1502700"></a>

## UE::BandwidthManager::FPriorityBucket::FPriorityBucket

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 66 · function

```
UE::BandwidthManager::FPriorityBucket::FPriorityBucket()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1502701"></a>

## FManagedService::FManagedService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 78 · function

```
FManagedService::FManagedService(FOnBandwidthUpdate && CallBack)
```

AST · строки 78–83

```
79 Инициализирует — : bActiveConnection(false), ConfigData(), AllotedBandwidthKbps(0), OnBandwidthUpdate(MoveTemp(CallBack))
82 Пустое тело функции.
```

<a id="sym-1502702"></a>

## FManagedService::FManagedService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 85 · function

```
FManagedService::FManagedService(const FManagedService & Copyable)
```

AST · строки 85–90

```
86 Инициализирует — : DebugName(Copyable.DebugName), bActiveConnection(Copyable.bActiveConnection), ConfigData(Copyable.ConfigData), AllotedBandwidthKbps(Copyable.AllotedBandwidthKbps), OnBandwidthUpdate(MoveTemp(Copyable.OnBandwidthUpdate))
90 Пустое тело функции.
```

<a id="sym-1502703"></a>

## FDownlinkBandwidthManager::UE_NONCOPYABLE

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 132 · prototype

```
FDownlinkBandwidthManager::UE_NONCOPYABLE(FDownlinkBandwidthManager)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1502704"></a>

## FDownlinkBandwidthManager::FDownlinkBandwidthManager

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 134 · prototype

```
FDownlinkBandwidthManager::FDownlinkBandwidthManager()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502664)

<a id="sym-1502705"></a>

## FDownlinkBandwidthManager::~FDownlinkBandwidthManager

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 135 · prototype

```
FDownlinkBandwidthManager::~FDownlinkBandwidthManager()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502665)

<a id="sym-1502706"></a>

## FDownlinkBandwidthManager::Get

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 137 · prototype

```
UE_API FDownlinkBandwidthManager & FDownlinkBandwidthManager::Get()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502660)

Комментарий исходника

```
--- Singleton access ---
```

<a id="sym-1502707"></a>

## FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 140 · prototype

```
UE_API bool FDownlinkBandwidthManager::HasLocalUserPassedRolloutCheck()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502661)

Комментарий исходника

```
Check to see if the probability check for roll out has passed/failed
```

<a id="sym-1502708"></a>

## FDownlinkBandwidthManager::HasValueEnforcementPassed

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 143 · prototype

```
UE_API bool FDownlinkBandwidthManager::HasValueEnforcementPassed()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502662)

Комментарий исходника

```
Check to see if the probability check for roll out has passed/failed and Enforcement is enabled
```

<a id="sym-1502709"></a>

## FDownlinkBandwidthManager::Initialize

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 146 · prototype

```
void FDownlinkBandwidthManager::Initialize()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502667)

Комментарий исходника

```
--- Lifecycle (called by module) ---
```

<a id="sym-1502710"></a>

## FDownlinkBandwidthManager::Shutdown

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 147 · prototype

```
void FDownlinkBandwidthManager::Shutdown()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502672)

<a id="sym-1502711"></a>

## FDownlinkBandwidthManager::RegisterMonitoredService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 150 · prototype

```
UE_API UE::BandwidthManager::FServiceHandleID FDownlinkBandwidthManager::RegisterMonitoredService(const FString & ServiceName,UE::BandwidthManager::FManagedServiceConfigurableData & ServiceConfigData,bool StartActive=false,FOnBandwidthUpdate && Callback=nullptr)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502674)

Комментарий исходника

```
Service Initialization and registration with Distribution Manager, FOnBandwidthUpdate will report back in Kbps
```

<a id="sym-1502712"></a>

## FDownlinkBandwidthManager::UnregisterMonitoredService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 157 · prototype

```
UE_API void FDownlinkBandwidthManager::UnregisterMonitoredService(UE::BandwidthManager::FServiceHandleID & ServiceID)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502676)

Комментарий исходника

```
Removes service from manager considerations and invalidates ServiceID after
```

<a id="sym-1502713"></a>

## FDownlinkBandwidthManager::SetActivationForService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 160 · prototype

```
UE_API void FDownlinkBandwidthManager::SetActivationForService(const UE::BandwidthManager::FServiceHandleID & ServiceID,bool ActiveState)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502678)

Комментарий исходника

```
Determines if service should be considered for distribution
```

<a id="sym-1502714"></a>

## FDownlinkBandwidthManager::ChangeServicePriority

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 163 · prototype

```
UE_API void FDownlinkBandwidthManager::ChangeServicePriority(const UE::BandwidthManager::FServiceHandleID & ServiceID,UE::BandwidthManager::EBandwidthPriority NewPriority,UE::BandwidthManager::EBandwidthDistributionPriorityState PriorityState)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502679)

Комментарий исходника

```
Changes the associated Services Priority according to the priority state
```

<a id="sym-1502715"></a>

## FDownlinkBandwidthManager::SetDistributionGameplayState

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 166 · prototype

```
UE_API void FDownlinkBandwidthManager::SetDistributionGameplayState(UE::BandwidthManager::EBandwidthDistributionPriorityState State)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502681)

Комментарий исходника

```
Ways for the game to communicate back or check to see what priority distribution pattern the manager is in
```

<a id="sym-1502716"></a>

## FDownlinkBandwidthManager::SetIncomingBandwidthCap

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 169 · prototype

```
UE_API void FDownlinkBandwidthManager::SetIncomingBandwidthCap(int32 InKbps)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502673)

Комментарий исходника

```
Sets the bandwidth Cap for the Manager to distribute across all services
```

<a id="sym-1502717"></a>

## FDownlinkBandwidthManager::SetGameplayBandwidthCap

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 172 · function

```
void FDownlinkBandwidthManager::SetGameplayBandwidthCap(int32 InKbps)
```

Выполняет присваивание ReservedGameplayBandwidthKbps из InKbps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в ReservedGameplayBandwidthKbps значение InKbps
```

<a id="sym-1502718"></a>

## FDownlinkBandwidthManager::GetNumRegisteredServices

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 175 · prototype

```
UE_API int32 FDownlinkBandwidthManager::GetNumRegisteredServices() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502689)

Комментарий исходника

```
Returns the number of registered services (for telemetry A/B population flags)
```

<a id="sym-1502719"></a>

## FDownlinkBandwidthManager::GetTelemetrySnapshot

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 178 · prototype

```
UE_API FBandwidthAllocatorTelemetry FDownlinkBandwidthManager::GetTelemetrySnapshot() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502690)

Комментарий исходника

```
Returns a snapshot of telemetry state for analytics reporting
```

<a id="sym-1502720"></a>

## FDownlinkBandwidthManager::ResetTelemetryCounters

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 181 · prototype

```
UE_API void FDownlinkBandwidthManager::ResetTelemetryCounters()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502691)

Комментарий исходника

```
Resets accumulated telemetry counters (called after analytics flush)
```

<a id="sym-1502721"></a>

## FDownlinkBandwidthManager::Log

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 184 · prototype

```
void FDownlinkBandwidthManager::Log(bool bPrint)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502687)

Комментарий исходника

```
Allows for logging output of FDownlinkBandwidthManager, enabled via CVarDLBWEnableBandwidthLogging
```

<a id="sym-1502722"></a>

## FDownlinkBandwidthManager::BindToCVarSubscription

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 187 · prototype

```
UE_API FDelegateHandle FDownlinkBandwidthManager::BindToCVarSubscription(TFunction<void ()> CallBack)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502666)

Комментарий исходника

```
Binds for Subscription when CVar values get set/changed
```

<a id="sym-1502723"></a>

## FDownlinkBandwidthManager::UnbindToCVarSubscription

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 190 · prototype

```
UE_API void FDownlinkBandwidthManager::UnbindToCVarSubscription(FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502677)

Комментарий исходника

```
Removes Delegate Callback for CVarSubscriptionDelegate
```

<a id="sym-1502724"></a>

## FDownlinkBandwidthManager::Tick

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 193 · prototype

```
void FDownlinkBandwidthManager::Tick()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502682)

Комментарий исходника

```
Called once per frame/tick to apply an updated allotment based on active services
```

<a id="sym-1502725"></a>

## FDownlinkBandwidthManager::UpdateCsvStats

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 197 · prototype

```
void FDownlinkBandwidthManager::UpdateCsvStats()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502683)

Комментарий исходника

```
Emits allocator state, per-tick deltas, and measurement data to the CSV profiler
```

<a id="sym-1502726"></a>

## FDownlinkBandwidthManager::DistributeBandwidth

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 201 · prototype

```
void FDownlinkBandwidthManager::DistributeBandwidth()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502685)

Комментарий исходника

```
Source of Bandwidth Assignment
```

<a id="sym-1502727"></a>

## FDownlinkBandwidthManager::GeneratePriorityBucketMap

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 204 · prototype

```
void FDownlinkBandwidthManager::GeneratePriorityBucketMap()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502684)

Комментарий исходника

```
Called when services are altered to maintain PriorityBucketMapping
```

<a id="sym-1502728"></a>

## FDownlinkBandwidthManager::GetPriorityValueForService

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 207 · prototype

```
UE::BandwidthManager::EBandwidthPriority FDownlinkBandwidthManager::GetPriorityValueForService(const FManagedService & MonitoredService) const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502686)

Комментарий исходника

```
Helper function to get priority based on CurrentGameplayPriority
```

<a id="sym-1502729"></a>

## FDownlinkBandwidthManager::GetCurrentMaxAvailableBandwidthInBytes

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManager.h, строка 210 · prototype

```
int32 FDownlinkBandwidthManager::GetCurrentMaxAvailableBandwidthInBytes()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502680)

Комментарий исходника

```
Helper function to get the current available bandwidth to distribute based on gameplay state
```

<a id="sym-1502730"></a>

## UDownlinkBandwidthManagerConfig::UDownlinkBandwidthManagerConfig

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManagerConfig.h, строка 15 · function

```
UDownlinkBandwidthManagerConfig::UDownlinkBandwidthManagerConfig()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1502731"></a>

## UDownlinkBandwidthManagerConfig::PostReloadConfig

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManagerConfig.h, строка 17 · prototype

```
UE_API void UDownlinkBandwidthManagerConfig::PostReloadConfig(class FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502692)

<a id="sym-1502732"></a>

## UDownlinkBandwidthManagerConfig::SetConsoleVariablesFromConfigurables

Source/Runtime/Online/Experimental/DownlinkBandwidthManager/Public/DownlinkBandwidthManagerConfig.h, строка 19 · prototype

```
void UDownlinkBandwidthManagerConfig::SetConsoleVariablesFromConfigurables()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502693)

<a id="sym-1502733"></a>

## IWinHttpConnection::~IWinHttpConnection

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 17 · prototype

```
IWinHttpConnection::~IWinHttpConnection()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502734"></a>

## IWinHttpConnection::IsValid

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 26 · prototype

```
bool IWinHttpConnection::IsValid() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502735"></a>

## IWinHttpConnection::GetRequestUrl

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 35 · prototype

```
const FString & IWinHttpConnection::GetRequestUrl() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502736"></a>

## IWinHttpConnection::GetHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 44 · prototype

```
void * IWinHttpConnection::GetHandle()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502737"></a>

## IWinHttpConnection::StartRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 53 · prototype

```
bool IWinHttpConnection::StartRequest()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502738"></a>

## IWinHttpConnection::CancelRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 62 · prototype

```
bool IWinHttpConnection::CancelRequest()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502739"></a>

## IWinHttpConnection::IsComplete

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 71 · prototype

```
bool IWinHttpConnection::IsComplete() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502740"></a>

## IWinHttpConnection::PumpMessages

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 78 · prototype

```
void IWinHttpConnection::PumpMessages()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502741"></a>

## IWinHttpConnection::PumpStates

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnection.h, строка 85 · prototype

```
void IWinHttpConnection::PumpStates()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502742"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 24 · prototype

```
DECLARE_DELEGATE_TwoParams(FWinHttpConnectionHttpOnDataTransferred,int32,int32)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionHttpOnDataTransferred,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1502743"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FWinHttpConnectionHttpOnHeaderReceived,const FString &,const FString &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionHttpOnHeaderReceived,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1502744"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FWinHttpConnectionHttpOnRequestComplete,EHttpRequestStatus::Type)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpConnectionHttpOnRequestComplete,EHttpRequestStatus::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1502745"></a>

## FWinHttpConnectionHttp::CreateHttpConnection

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 32 · prototype

```
TSharedPtr<FWinHttpConnectionHttp,ESPMode::ThreadSafe> FWinHttpConnectionHttp::CreateHttpConnection(FWinHttpSession & Session,const FString & Verb,const FString & Url,const TMap<FString,FString> & Headers,const TSharedPtr<FRequestPayload,ESPMode::ThreadSafe> & Payload)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504081)

<a id="sym-1502746"></a>

## FWinHttpConnectionHttp::~FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 39 · prototype

```
FWinHttpConnectionHttp::~FWinHttpConnectionHttp()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504082)

<a id="sym-1502747"></a>

## FWinHttpConnectionHttp::FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 40 · prototype

```
FWinHttpConnectionHttp::FWinHttpConnectionHttp(const FWinHttpConnectionHttp & Other)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502748"></a>

## FWinHttpConnectionHttp::FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 41 · prototype

```
FWinHttpConnectionHttp::FWinHttpConnectionHttp(FWinHttpConnectionHttp && Other)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502749"></a>

## FWinHttpConnectionHttp::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 42 · prototype

```
FWinHttpConnectionHttp & FWinHttpConnectionHttp::operator =(const FWinHttpConnectionHttp & Other)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502750"></a>

## FWinHttpConnectionHttp::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 43 · prototype

```
FWinHttpConnectionHttp & FWinHttpConnectionHttp::operator =(FWinHttpConnectionHttp && Other)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502751"></a>

## FWinHttpConnectionHttp::IsValid

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 46 · prototype

```
bool FWinHttpConnectionHttp::IsValid() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504083)

Комментарий исходника

```
~ Begin IWinHttpConnection Interface
```

<a id="sym-1502752"></a>

## FWinHttpConnectionHttp::GetRequestUrl

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 47 · prototype

```
const FString & FWinHttpConnectionHttp::GetRequestUrl() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504084)

<a id="sym-1502753"></a>

## FWinHttpConnectionHttp::GetHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 48 · prototype

```
void * FWinHttpConnectionHttp::GetHandle()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504085)

<a id="sym-1502754"></a>

## FWinHttpConnectionHttp::StartRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 49 · prototype

```
bool FWinHttpConnectionHttp::StartRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504086)

<a id="sym-1502755"></a>

## FWinHttpConnectionHttp::CancelRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 50 · prototype

```
bool FWinHttpConnectionHttp::CancelRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504087)

<a id="sym-1502756"></a>

## FWinHttpConnectionHttp::IsComplete

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 51 · prototype

```
bool FWinHttpConnectionHttp::IsComplete() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504088)

<a id="sym-1502757"></a>

## FWinHttpConnectionHttp::PumpMessages

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 52 · prototype

```
void FWinHttpConnectionHttp::PumpMessages()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504089)

<a id="sym-1502758"></a>

## FWinHttpConnectionHttp::PumpStates

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 53 · prototype

```
void FWinHttpConnectionHttp::PumpStates()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504090)

<a id="sym-1502759"></a>

## FWinHttpConnectionHttp::GetResponseCode

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 57 · function

```
EHttpResponseCodes::Type FWinHttpConnectionHttp::GetResponseCode() const
```

AST · строки 57–57

```
57 Возвращает ResponseCode
```

<a id="sym-1502760"></a>

## FWinHttpConnectionHttp::GetLastChunk

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 62 · function

```
TArray<uint8> & FWinHttpConnectionHttp::GetLastChunk()
```

Границы Ctags · строки 62–62

```
62 Возвращает GameThreadChunk
```

<a id="sym-1502761"></a>

## FWinHttpConnectionHttp::GetResponseContentLength

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 64 · function

```
uint64 FWinHttpConnectionHttp::GetResponseContentLength() const
```

AST · строки 64–64

```
64 Возвращает ResponseContentLength
```

<a id="sym-1502762"></a>

## FWinHttpConnectionHttp::GetHeadersReceived

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 66 · function

```
const TMap<FString,FString> & FWinHttpConnectionHttp::GetHeadersReceived() const
```

Границы Ctags · строки 66–66

```
66 Возвращает HeadersReceived
```

<a id="sym-1502763"></a>

## FWinHttpConnectionHttp::SetDataTransferredHandler

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 75 · prototype

```
void FWinHttpConnectionHttp::SetDataTransferredHandler(FWinHttpConnectionHttpOnDataTransferred && Handler)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504091)

Комментарий исходника

```
Bind a handler that is called each tick we receive or send data

@param Handler The Handler to call when we receive or send data
```

<a id="sym-1502764"></a>

## FWinHttpConnectionHttp::SetHeaderReceivedHandler

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 81 · prototype

```
void FWinHttpConnectionHttp::SetHeaderReceivedHandler(FWinHttpConnectionHttpOnHeaderReceived && Handler)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504092)

Комментарий исходника

```
Bind a handler that is called each tick we receive a new header

@param Handler The Handler to call when we receive a new header
```

<a id="sym-1502765"></a>

## FWinHttpConnectionHttp::SetRequestCompletedHandler

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 87 · prototype

```
void FWinHttpConnectionHttp::SetRequestCompletedHandler(FWinHttpConnectionHttpOnRequestComplete && Handler)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504093)

Комментарий исходника

```
Bind a handler that is called when the request completes

@param Handler The Handler to call when the request completes
```

<a id="sym-1502766"></a>

## FWinHttpConnectionHttp::FWinHttpConnectionHttp

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 90 · prototype

```
FWinHttpConnectionHttp::FWinHttpConnectionHttp(FWinHttpSession & Session,const FString & Url,const FString & Verb,const bool bIsSecure,const FString & Domain,const TOptional<uint16> Port,const FString & PathAndQuery,const TMap<FString,FString> & Headers,const TSharedPtr<FRequestPayload,ESPMode::ThreadSafe> & Payload)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504094)

<a id="sym-1502767"></a>

## FWinHttpConnectionHttp::SetHeaders

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 110 · prototype

```
bool FWinHttpConnectionHttp::SetHeaders(const TMap<FString,FString> & Headers)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504095)

Комментарий исходника

```
Add to our request's headers. These new headers will be added to the existing headers set, and will
replace any values that already exist with the same header name.

@param Headers Key/Value Map of headers to add to our request
@return True if we could set the headers, false otherwise
```

<a id="sym-1502768"></a>

## FWinHttpConnectionHttp::SetHeader

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 120 · prototype

```
bool FWinHttpConnectionHttp::SetHeader(const FString & Key,const FString & Value)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504096)

Комментарий исходника

```
Add to our request's headers. Theis new header will be added to the existing headers set, and will
replace any values that already exist with the same header name.

@param Key Key of header to add to our request
@param Value Value of header to set on our request
@return True if we could set the header, false otherwise
```

<a id="sym-1502769"></a>

## FWinHttpConnectionHttp::SetPayload

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 127 · prototype

```
bool FWinHttpConnectionHttp::SetPayload(const TSharedRef<FRequestPayload,ESPMode::ThreadSafe> & NewPayload)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504097)

Комментарий исходника

```
Set the payload object of our request. This may only be called before StartRequest is called.

@param NewPayload the Payload object to set (it should not be modified during the request!)
@return True if we were able to set the payload, false otherwise
```

<a id="sym-1502770"></a>

## FWinHttpConnectionHttp::SendRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 136 · prototype

```
bool FWinHttpConnectionHttp::SendRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504098)

Комментарий исходника

```
Reset our data sent and fire off a send request again

@return True if we could start the request, or false otherwise
```

<a id="sym-1502771"></a>

## FWinHttpConnectionHttp::IncrementSentByteCounts

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 142 · prototype

```
void FWinHttpConnectionHttp::IncrementSentByteCounts(const uint64 AmountSent)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504099)

Комментарий исходника

```
Increment our bytes-sent counters

@param AmountSent The amount of bytes to increment our counters by
```

<a id="sym-1502772"></a>

## FWinHttpConnectionHttp::IncrementReceivedByteCounts

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 148 · prototype

```
void FWinHttpConnectionHttp::IncrementReceivedByteCounts(const uint64 AmountReceived)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504100)

Комментарий исходника

```
Increment our bytes-received counters

@param AmountReceived The amount of bytes to increment our counters by
```

<a id="sym-1502773"></a>

## FWinHttpConnectionHttp::HasRequestBodyToSend

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 154 · prototype

```
bool FWinHttpConnectionHttp::HasRequestBodyToSend() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504101)

Комментарий исходника

```
Check if we have more data to send

@return True if we have data to send, or false otherwise
```

<a id="sym-1502774"></a>

## FWinHttpConnectionHttp::SendAdditionalRequestBody

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 160 · prototype

```
bool FWinHttpConnectionHttp::SendAdditionalRequestBody()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504102)

Комментарий исходника

```
Gives WinHttp the next check of data.

@param True if we asked WinHttp to send the data, or false if we could not send the next chunk
```

<a id="sym-1502775"></a>

## FWinHttpConnectionHttp::RequestResponse

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 169 · prototype

```
bool FWinHttpConnectionHttp::RequestResponse()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504103)

Комментарий исходника

```
Tell WinHttp that we are ready for the response of our request

@return True if the action completed successfully, false otherwise
```

<a id="sym-1502776"></a>

## FWinHttpConnectionHttp::ProcessResponseHeaders

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 175 · prototype

```
bool FWinHttpConnectionHttp::ProcessResponseHeaders()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504104)

Комментарий исходника

```
Read our HTTP response headers and store the results

@return True if the action completed successfully, false otherwise
```

<a id="sym-1502777"></a>

## FWinHttpConnectionHttp::RequestNextResponseBodyChunkSize

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 181 · prototype

```
bool FWinHttpConnectionHttp::RequestNextResponseBodyChunkSize()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504105)

Комментарий исходника

```
Ask WinHttp to asynchronously tell us how large the next chunk will be. If it's 0, we're done.

@return True if the action completed successfully, false otherwise
```

<a id="sym-1502778"></a>

## FWinHttpConnectionHttp::RequestNextResponseBodyChunkData

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 187 · prototype

```
bool FWinHttpConnectionHttp::RequestNextResponseBodyChunkData()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504106)

Комментарий исходника

```
Ask WinHttp to asynchronously write the next chunk directly into our response object

@return True if the action completed successfully, false otherwise
```

<a id="sym-1502779"></a>

## FWinHttpConnectionHttp::FinishRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 192 · prototype

```
bool FWinHttpConnectionHttp::FinishRequest(const EHttpRequestStatus::Type FinalState)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504107)

Комментарий исходника

```
Set our request as finished and set state to the specified state. This also releases the WinHttp handles.
```

<a id="sym-1502780"></a>

## FWinHttpConnectionHttp::HandleConnectedToServer

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 197 · prototype

```
void FWinHttpConnectionHttp::HandleConnectedToServer(const wchar_t * ServerIP)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504108)

Комментарий исходника

```
Handles storing the server's IP Address if needed
```

<a id="sym-1502781"></a>

## FWinHttpConnectionHttp::HandleSendingRequest

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 199 · prototype

```
void FWinHttpConnectionHttp::HandleSendingRequest()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504109)

Комментарий исходника

```
Handles validating request now that we have server information (certificates, etc)
```

<a id="sym-1502782"></a>

## FWinHttpConnectionHttp::HandleWriteComplete

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 201 · prototype

```
void FWinHttpConnectionHttp::HandleWriteComplete(const uint64 NumBytesSent)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504110)

Комментарий исходника

```
Handles SOMETHING not sure yet
```

<a id="sym-1502783"></a>

## FWinHttpConnectionHttp::HandleSendRequestComplete

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 203 · prototype

```
void FWinHttpConnectionHttp::HandleSendRequestComplete()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504111)

Комментарий исходника

```
Handles completing the request so we may read the headers and body of the response
```

<a id="sym-1502784"></a>

## FWinHttpConnectionHttp::HandleHeadersAvailable

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 205 · prototype

```
void FWinHttpConnectionHttp::HandleHeadersAvailable()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504112)

Комментарий исходника

```
Handles reading the response headers
```

<a id="sym-1502785"></a>

## FWinHttpConnectionHttp::HandleDataAvailable

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 207 · prototype

```
void FWinHttpConnectionHttp::HandleDataAvailable(const uint64 NumBytesAvailable)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504113)

Комментарий исходника

```
Handles writing the http response body to our response body
```

<a id="sym-1502786"></a>

## FWinHttpConnectionHttp::HandleReadComplete

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 209 · prototype

```
void FWinHttpConnectionHttp::HandleReadComplete(const uint64 NumBytesRead)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504114)

Комментарий исходника

```
Handles querying the next chunk of our http response body
```

<a id="sym-1502787"></a>

## FWinHttpConnectionHttp::HandleRequestError

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 211 · prototype

```
void FWinHttpConnectionHttp::HandleRequestError(const uint32 ErrorApiId,const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504116)

Комментарий исходника

```
Handles shutting down the request when there was an error
```

<a id="sym-1502788"></a>

## FWinHttpConnectionHttp::HandleHandleClosing

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 213 · prototype

```
void FWinHttpConnectionHttp::HandleHandleClosing()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504117)

Комментарий исходника

```
Handles our request object closing, ending this request
```

<a id="sym-1502789"></a>

## FWinHttpConnectionHttp::HandleHttpStatusCallback

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 224 · prototype

```
void FWinHttpConnectionHttp::HandleHttpStatusCallback(HINTERNET ResourceHandle,EWinHttpCallbackStatus Status,void * StatusInformation,uint32 StatusInformationLength)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504118)

Комментарий исходника

```
Handle receiving HTTP status callbacks from WinHttp

@param ResourceHandle The handle of the resource which generated this Status
@param InternetStatus The event that is being triggered
@param StatusInformation Pointer to optional data for this event, if there is any
@param StatusInformationLength The length of data available to read in StatusInformation or 0 if not used
```

<a id="sym-1502790"></a>

## FWinHttpConnectionHttp::ReleasePayloadData

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpConnectionHttp.h, строка 230 · prototype

```
void FWinHttpConnectionHttp::ReleasePayloadData()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504119)

Комментарий исходника

```
Reset both PayloadBuffer and Payload when we don't need them anymore, releasing the memory
```

<a id="sym-1502791"></a>

## FWinHttpErrorHelper::LogWinHttpOpenFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 17 · prototype

```
void FWinHttpErrorHelper::LogWinHttpOpenFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504120)

Комментарий исходника

```
Log that an WinHttpOpen call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502792"></a>

## FWinHttpErrorHelper::LogWinHttpCloseHandleFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 24 · prototype

```
void FWinHttpErrorHelper::LogWinHttpCloseHandleFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504121)

Комментарий исходника

```
Log that an WinHttpCloseHandle call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502793"></a>

## FWinHttpErrorHelper::LogWinHttpSetTimeoutsFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 31 · prototype

```
void FWinHttpErrorHelper::LogWinHttpSetTimeoutsFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504122)

Комментарий исходника

```
Log that an WinHttpSetTimeouts call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502794"></a>

## FWinHttpErrorHelper::LogWinHttpConnectFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 38 · prototype

```
void FWinHttpErrorHelper::LogWinHttpConnectFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504123)

Комментарий исходника

```
Log that an WinHttpConnect call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502795"></a>

## FWinHttpErrorHelper::LogWinHttpOpenRequestFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 45 · prototype

```
void FWinHttpErrorHelper::LogWinHttpOpenRequestFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504124)

Комментарий исходника

```
Log that an WinHttpOpenRequest call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502796"></a>

## FWinHttpErrorHelper::LogWinHttpSetOptionFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 52 · prototype

```
void FWinHttpErrorHelper::LogWinHttpSetOptionFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504125)

Комментарий исходника

```
Log that an WinHttpSetOption call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502797"></a>

## FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 59 · prototype

```
void FWinHttpErrorHelper::LogWinHttpAddRequestHeadersFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504126)

Комментарий исходника

```
Log that an WinHttpAddRequestHeaders call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502798"></a>

## FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 66 · prototype

```
void FWinHttpErrorHelper::LogWinHttpSetStatusCallbackFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504127)

Комментарий исходника

```
Log that an WinHttpSetStatusCallback call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502799"></a>

## FWinHttpErrorHelper::LogWinHttpSendRequestFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 73 · prototype

```
void FWinHttpErrorHelper::LogWinHttpSendRequestFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504128)

Комментарий исходника

```
Log that an WinHttpSendRequest call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502800"></a>

## FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 80 · prototype

```
void FWinHttpErrorHelper::LogWinHttpReceiveResponseFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504129)

Комментарий исходника

```
Log that an WinHttpReceiveResponse call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502801"></a>

## FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 87 · prototype

```
void FWinHttpErrorHelper::LogWinHttpQueryHeadersFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504130)

Комментарий исходника

```
Log that an WinHttpQueryHeaders call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502802"></a>

## FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 94 · prototype

```
void FWinHttpErrorHelper::LogWinHttpQueryDataAvailableFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504131)

Комментарий исходника

```
Log that an WinHttpQueryDataAvailable call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502803"></a>

## FWinHttpErrorHelper::LogWinHttpReadDataFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 101 · prototype

```
void FWinHttpErrorHelper::LogWinHttpReadDataFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504132)

Комментарий исходника

```
Log that an WinHttpReadData call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502804"></a>

## FWinHttpErrorHelper::LogWinHttpWriteDataFailure

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 108 · prototype

```
void FWinHttpErrorHelper::LogWinHttpWriteDataFailure(const uint32 ErrorCode)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504133)

Комментарий исходника

```
Log that an WinHttpWriteData call failed with the specified ErrorCode

@param ErrorCode The error that occured
```

<a id="sym-1502805"></a>

## FWinHttpErrorHelper::FWinHttpErrorHelper

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpErrorHelper.h, строка 112 · prototype

```
FWinHttpErrorHelper::FWinHttpErrorHelper()
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502806"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 17 · prototype

```
FWinHttpHandle::FWinHttpHandle()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502807"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 22 · prototype

```
FWinHttpHandle::FWinHttpHandle(HINTERNET NewHandle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504134)

Комментарий исходника

```
Wrap a new HINTERNET Handle
```

<a id="sym-1502808"></a>

## FWinHttpHandle::~FWinHttpHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 27 · prototype

```
FWinHttpHandle::~FWinHttpHandle()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504135)

Комментарий исходника

```
Destroy any currently held object
```

<a id="sym-1502809"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 30 · prototype

```
FWinHttpHandle::FWinHttpHandle(const FWinHttpHandle & Other)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502810"></a>

## FWinHttpHandle::FWinHttpHandle

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 31 · prototype

```
FWinHttpHandle::FWinHttpHandle(FWinHttpHandle && Other)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504136)

<a id="sym-1502811"></a>

## FWinHttpHandle::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 32 · prototype

```
FWinHttpHandle & FWinHttpHandle::operator =(const FWinHttpHandle & Other)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502812"></a>

## FWinHttpHandle::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 33 · prototype

```
FWinHttpHandle & FWinHttpHandle::operator =(FWinHttpHandle && Other)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504137)

<a id="sym-1502813"></a>

## FWinHttpHandle::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 41 · prototype

```
FWinHttpHandle & FWinHttpHandle::operator =(HINTERNET NewHandle)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504138)

Комментарий исходника

```
Wrap a new handle (destroying any previously held object)

@param NewHandle The new handle to wrap (must not be wrapped by anything else)
@return A reference to this object that now wraps NewHandle
```

<a id="sym-1502814"></a>

## FWinHttpHandle::Reset

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 46 · prototype

```
void FWinHttpHandle::Reset()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504139)

Комментарий исходника

```
Destroy our current handle and reset our state to holding nothing
```

<a id="sym-1502815"></a>

## FWinHttpHandle::operator bool

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 53 · prototype

```
FWinHttpHandle::operator bool() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504140)

Комментарий исходника

```
Do we contain a valid handle?

@return True if we have a valid handle, false otherwise
```

<a id="sym-1502816"></a>

## FWinHttpHandle::IsValid

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 60 · prototype

```
bool FWinHttpHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504141)

Комментарий исходника

```
Do we contain a valid handle?

@return True if we have a valid handle, false otherwise
```

<a id="sym-1502817"></a>

## FWinHttpHandle::Get

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpHandle.h, строка 67 · prototype

```
HINTERNET FWinHttpHandle::Get() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504142)

Комментарий исходника

```
Get the underlying handle for use

@return The HINTERNET handle we're wrapping
```

<a id="sym-1502818"></a>

## FWinHttpSession::FWinHttpSession

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 20 · prototype

```
FWinHttpSession::FWinHttpSession(const uint32 SecurityProtocolFlags,const bool bForceSecureConnections)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504143)

Комментарий исходника

```
Construct a new WinHttp session with the specified security protocols flags
```

<a id="sym-1502819"></a>

## FWinHttpSession::FWinHttpSession

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 25 · prototype

```
FWinHttpSession::FWinHttpSession(const FWinHttpSession & Other)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1502820"></a>

## FWinHttpSession::FWinHttpSession

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 26 · prototype

```
FWinHttpSession::FWinHttpSession(FWinHttpSession && Other)
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502821"></a>

## FWinHttpSession::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 27 · prototype

```
FWinHttpSession & FWinHttpSession::operator =(const FWinHttpSession & Other)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1502822"></a>

## FWinHttpSession::operator =

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 28 · prototype

```
FWinHttpSession & FWinHttpSession::operator =(FWinHttpSession && Other)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1502823"></a>

## FWinHttpSession::IsValid

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 33 · prototype

```
bool FWinHttpSession::IsValid() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504144)

Комментарий исходника

```
Did this session initialize successfully?
```

<a id="sym-1502824"></a>

## FWinHttpSession::Get

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 40 · prototype

```
HINTERNET FWinHttpSession::Get() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504145)

Комментарий исходника

```
Get the underlying session handle

@return the HINTERNET for this session
```

<a id="sym-1502825"></a>

## FWinHttpSession::AreOnlySecureConnectionsAllowed

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpSession.h, строка 47 · prototype

```
bool FWinHttpSession::AreOnlySecureConnectionsAllowed() const
```

[Разбор связанной реализации](symbols-1505.md#sym-1504146)

Комментарий исходника

```
Are we only allowed to make secure connection requests (HTTPS, etc)

@return True if the platform does not allow for insecure messages
```

<a id="sym-1502826"></a>

## LexToString

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpTypes.h, строка 49 · prototype

```
const TCHAR * LexToString(const EWinHttpCallbackStatus Status)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504147)

<a id="sym-1502827"></a>

## IsValidStatus

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpTypes.h, строка 50 · prototype

```
bool IsValidStatus(const EWinHttpCallbackStatus Status)
```

[Разбор связанной реализации](symbols-1505.md#sym-1504148)

<a id="sym-1502828"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Online/HTTP/Internal/WinHttp/Support/WinHttpTypes.h, строка 52 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWinHttp,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1502829"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 12 · prototype

```
DECLARE_DELEGATE_OneParam(FWinHttpQuerySessionComplete,FWinHttpSession *)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (FWinHttpQuerySessionComplete,FWinHttpSession *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1502830"></a>

## FWinHttpHttpManager::GetManager

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 19 · prototype

```
FWinHttpHttpManager * FWinHttpHttpManager::GetManager()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504150)

<a id="sym-1502831"></a>

## FWinHttpHttpManager::FWinHttpHttpManager

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 21 · prototype

```
FWinHttpHttpManager::FWinHttpHttpManager()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504151)

<a id="sym-1502832"></a>

## FWinHttpHttpManager::~FWinHttpHttpManager

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 22 · prototype

```
FWinHttpHttpManager::~FWinHttpHttpManager()
```

[Разбор связанной реализации](symbols-1505.md#sym-1504152)

<a id="sym-1502833"></a>

## FWinHttpHttpManager::QuerySessionForUrl

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 30 · prototype

```
void FWinHttpHttpManager::QuerySessionForUrl(const FString & Url,FWinHttpQuerySessionComplete && Delegate)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502834"></a>

## FWinHttpHttpManager::ValidateRequestCertificates

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 40 · prototype

```
bool FWinHttpHttpManager::ValidateRequestCertificates(IWinHttpConnection & Connection)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502835"></a>

## FWinHttpHttpManager::ReleaseRequestResources

Source/Runtime/Online/HTTP/Internal/WinHttp/WinHttpHttpManager.h, строка 49 · prototype

```
void FWinHttpHttpManager::ReleaseRequestResources(IWinHttpConnection & Connection)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1502836"></a>

## FAndroidPlatformHttp::Init

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 7 · function

```
void FAndroidPlatformHttp::Init()
```

Передаёт управление FCurlHttpManager::InitCurl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает FCurlHttpManager::InitCurl()
```

<a id="sym-1502837"></a>

## FAndroidPlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 12 · function

```
class:FHttpManager * FAndroidPlatformHttp::CreatePlatformHttpManager()
```

AST · строки 12–15

```
14 Возвращает new FCurlHttpManager()
```

<a id="sym-1502838"></a>

## FAndroidPlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 17 · function

```
void FAndroidPlatformHttp::Shutdown()
```

Передаёт управление FCurlHttpManager::ShutdownCurl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает FCurlHttpManager::ShutdownCurl()
```

<a id="sym-1502839"></a>

## FAndroidPlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 22 · function

```
IHttpRequest * FAndroidPlatformHttp::ConstructRequest()
```

AST · строки 22–25

```
24 Возвращает new FCurlHttpRequest()
```

<a id="sym-1502840"></a>

## FAndroidPlatformHttp::GetOperatingSystemProxyAddress

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 27 · function

```
TOptional<FString> FAndroidPlatformHttp::GetOperatingSystemProxyAddress()
```

AST · строки 27–45

```
29 Объявляет — FString ProxyAddress;
31 Ветка препроцессора — #if USE_ANDROID_JNI
32   Объявляет — extern int32 AndroidThunkCpp_GetMetaDataInt(const FString& Key);
33   Объявляет — extern FString AndroidThunkCpp_GetMetaDataString(const FString& Key);
35   Объявляет — FString ProxyHost = AndroidThunkCpp_GetMetaDataString(TEXT("unreal.http.proxy.proxyHost"));
36   Объявляет — int32 ProxyPort = AndroidThunkCpp_GetMetaDataInt(TEXT("unreal.http.proxy.proxyPort"));
38   Если (ProxyPort != -1 && !ProxyHost.IsEmpty())
40     Записывает в ProxyAddress значение FString::Printf(TEXT("%s:%d"), *ProxyHost, ProxyPort)
44 Возвращает ProxyAddress
```

<a id="sym-1502841"></a>

## FAndroidPlatformHttp::IsOperatingSystemProxyInformationSupported

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 47 · function

```
bool FAndroidPlatformHttp::IsOperatingSystemProxyInformationSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–50

```
49 Возвращает true
```

<a id="sym-1502842"></a>

## FAndroidPlatformHttp::GetConfiguredProxyAddress

Source/Runtime/Online/HTTP/Private/Android/AndroidPlatformHttp.cpp, строка 52 · function

```
FString FAndroidPlatformHttp::GetConfiguredProxyAddress()
```

AST · строки 52–63

```
54 Если (TOptional<FString> ConfigProxy = GetProxyAddressFromConfig())
56   Возвращает ConfigProxy.GetValue()
58 Если (TOptional<FString> OsProxy = FAndroidPlatformHttp::GetOperatingSystemProxyAddress())
60   Возвращает OsProxy.GetValue()
62 Возвращает FString()
```

<a id="sym-1502843"></a>

## FAppleEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 7 · function

```
bool FAppleEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 7–16

```
9 Объявляет — FHttpResponsePtr Response = Request->GetResponse();
10 Объявляет — auto AppleResponse = StaticCastSharedPtr<FAppleHttpResponse>(Response);
11 Вызывает AppleResponse->SetNewAppleHttpEventDelegate(FNewAppleHttpEventDelegate::CreateLambda([IOAccess = EventLoop->GetIOAccess()]() mutable { IOAccess.Notify(); }))
15 Возвращает FEventLoopHttpThread::StartThreadedRequest(Request)
```

<a id="sym-1502844"></a>

## FAppleEventLoopHttpThread::StartThreadedRequest::__anon9fccbd5d0102

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 12 · function

```
FAppleEventLoopHttpThread::StartThreadedRequest::__anon9fccbd5d0102()
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [IOAccess = EventLoop->GetIOAccess()]
13 Вызывает IOAccess.Notify()
```

<a id="sym-1502845"></a>

## FAppleEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 18 · function

```
void FAppleEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1502846"></a>

## FAppleEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 22 · function

```
void FAppleEventLoopHttpThread::CreateEventLoop()
```

AST · строки 22–32

```
24 Объявляет — UE::EventLoop::TEventLoop<FAppleHTTPIOManager>::FParams EventLoopParams;
25 Записывает в EventLoopParams.IOManagerParams.ProcessRequests значение [this]() { TArray<FHttpRequestCommon*> RequestsToCancel; TArray<FHttpRequestCommon*> RequestsToComplete; Process(RequestsToCancel, RequestsToComplete); }
31 Вызывает EventLoop.Emplace(MoveTemp(EventLoopParams))
```

<a id="sym-1502847"></a>

## FAppleEventLoopHttpThread::CreateEventLoop::__anon9fccbd5d0202

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 26 · function

```
FAppleEventLoopHttpThread::CreateEventLoop::__anon9fccbd5d0202()
```

Лямбда AST · строки 26–30

```
25 Захват лямбды — [this]
27 Объявляет — TArray<FHttpRequestCommon*> RequestsToCancel;
28 Объявляет — TArray<FHttpRequestCommon*> RequestsToComplete;
29 Вызывает Process(RequestsToCancel, RequestsToComplete)
```

<a id="sym-1502848"></a>

## FAppleEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 34 · function

```
void FAppleEventLoopHttpThread::DestroyEventLoop()
```

Передаёт управление EventLoop.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает EventLoop.Reset()
```

<a id="sym-1502849"></a>

## FAppleEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 39 · function

```
void FAppleEventLoopHttpThread::UpdateEventLoopConfigs()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1502850"></a>

## FAppleEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 43 · function

```
UE::EventLoop::IEventLoop * FAppleEventLoopHttpThread::GetEventLoop()
```

AST · строки 43–46

```
45 Возвращает EventLoop.IsSet() ? &*EventLoop : nullptr
```

<a id="sym-1502851"></a>

## FAppleEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.cpp, строка 48 · function

```
UE::EventLoop::IEventLoop & FAppleEventLoopHttpThread::GetEventLoopChecked()
```

Границы Ctags · строки 48–51

```
50 Возвращает *EventLoop
```

<a id="sym-1502852"></a>

## FAppleHTTPIOAccess::FAppleHTTPIOAccess

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 18 · function

```
FAppleHTTPIOAccess::FAppleHTTPIOAccess(TSharedRef<UE::FManualResetEvent> Event)
```

AST · строки 18–21

```
19 Инициализирует — :SharedEvent(MoveTemp(Event))
20 Пустое тело функции.
```

<a id="sym-1502853"></a>

## FAppleHTTPIOAccess::Notify

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 23 · function

```
void FAppleHTTPIOAccess::Notify()
```

AST · строки 23–27

```
25 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAppleHTTPIOAccess_Notify)
26 Вызывает SharedEvent->Notify()
```

<a id="sym-1502854"></a>

## FAppleHTTPIOManager::FAppleHTTPIOManager

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 43 · function

```
FAppleHTTPIOManager::FAppleHTTPIOManager(UE::EventLoop::IEventLoop & EventLoop,FParams && Params)
```

AST · строки 43–48

```
44 Инициализирует — : Event(MakeShared<UE::FManualResetEvent>()) , IOAccess(Event) , Params(MoveTemp(Params))
47 Пустое тело функции.
```

<a id="sym-1502855"></a>

## FAppleHTTPIOManager::~FAppleHTTPIOManager

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 50 · prototype

```
FAppleHTTPIOManager::~FAppleHTTPIOManager()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1502856"></a>

## FAppleHTTPIOManager::Init

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 52 · function

```
bool FAppleHTTPIOManager::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–55

```
54 Возвращает true
```

<a id="sym-1502857"></a>

## FAppleHTTPIOManager::Shutdown

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 57 · function

```
void FAppleHTTPIOManager::Shutdown()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1502858"></a>

## FAppleHTTPIOManager::Notify

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 61 · function

```
void FAppleHTTPIOManager::Notify()
```

Передаёт управление Event->Notify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Event->Notify()
```

<a id="sym-1502859"></a>

## FAppleHTTPIOManager::Poll

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 66 · function

```
void FAppleHTTPIOManager::Poll(FTimespan WaitTime)
```

AST · строки 66–73

```
68 Если (Event->WaitFor(UE::FMonotonicTimeSpan::FromSeconds(WaitTime.GetTotalSeconds())))
70   Вызывает Event->Reset()
71   Вызывает Params.ProcessRequests()
```

<a id="sym-1502860"></a>

## FAppleHTTPIOManager::GetIOAccess

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 75 · function

```
FIOAccess & FAppleHTTPIOManager::GetIOAccess()
```

Границы Ctags · строки 75–78

```
77 Возвращает IOAccess
```

<a id="sym-1502861"></a>

## FAppleEventLoopHttpThread::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 91 · prototype

```
bool FAppleEventLoopHttpThread::StartThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502843)

Комментарий исходника

```
~ Begin FHttpThread Interface
```

<a id="sym-1502862"></a>

## FAppleEventLoopHttpThread::CompleteThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 92 · prototype

```
void FAppleEventLoopHttpThread::CompleteThreadedRequest(FHttpRequestCommon * Request)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502845)

<a id="sym-1502863"></a>

## FAppleEventLoopHttpThread::CreateEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 95 · prototype

```
void FAppleEventLoopHttpThread::CreateEventLoop()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502846)

<a id="sym-1502864"></a>

## FAppleEventLoopHttpThread::DestroyEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 96 · prototype

```
void FAppleEventLoopHttpThread::DestroyEventLoop()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502848)

<a id="sym-1502865"></a>

## FAppleEventLoopHttpThread::UpdateEventLoopConfigs

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 97 · prototype

```
void FAppleEventLoopHttpThread::UpdateEventLoopConfigs()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502849)

<a id="sym-1502866"></a>

## FAppleEventLoopHttpThread::GetEventLoop

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 99 · prototype

```
UE::EventLoop::IEventLoop * FAppleEventLoopHttpThread::GetEventLoop()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502850)

<a id="sym-1502867"></a>

## FAppleEventLoopHttpThread::GetEventLoopChecked

Source/Runtime/Online/HTTP/Private/Apple/AppleEventLoopHttpThread.h, строка 100 · prototype

```
UE::EventLoop::IEventLoop & FAppleEventLoopHttpThread::GetEventLoopChecked()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502851)

<a id="sym-1502868"></a>

## ConvertedKey

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 130 · prototype

```
FString ConvertedKey(Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502869"></a>

## Emplace

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 131 · prototype

```
ResponseHeaders. Emplace(MoveTemp (ConvertedKey),MoveTemp (ConvertedValue))
```

Реализация для этой записи пока не установлена.

<a id="sym-1502870"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 175 · prototype

```
completionHandler(NSURLSessionResponseCancel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502871"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 191 · prototype

```
completionHandler(NSURLSessionResponseAllow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502872"></a>

## ExecuteIfBound

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 217 · prototype

```
NewAppleHttpEventDelegate. ExecuteIfBound()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502873"></a>

## MAP_TO_RESULTSTRING

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 274 · prototype

```
kSecTrustResultInvalid MAP_TO_RESULTSTRING(kSecTrustResultProceed)
```

[Одноимённые определения макроса](macros.md#macro-1538)

<a id="sym-1502874"></a>

## ExecuteIfBound

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 291 · prototype

```
NewAppleHttpEventDelegate. ExecuteIfBound()
```

Реализация для этой записи пока не установлена.

<a id="sym-1502875"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 299 · prototype

```
completionHandler(nil)
```

Комментарий исходника

```
All FAppleHttpRequest use NSURLRequestReloadIgnoringLocalCacheData
NSURLRequestReloadIgnoringLocalCacheData disables loading of data from cache, but responses can still be stored in cache
Passing nil to this handler disables caching the responses
```

<a id="sym-1502876"></a>

## FAppleHttpRequest::FAppleHttpRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 440 · function

```
@end FAppleHttpRequest::FAppleHttpRequest(NSURLSession * InSession,NSURLSession * InBackgroundSession)
```

AST с фрагментами · строки 440–461

```
441 Инициализирует — : Session([InSession retain]) , BackgroundSession([InBackgroundSession retain]) , Task(nil) , ContentBytesLength(0) , LastReportedBytesWritten(0) , LastReportedBytesRead(0)
448 Записывает в bUsePlatformActivityTimeout значение false
450 Обновляет Request операцией = [[NSMutableURLRequest alloc] init]; // Disable cache to mimic WinInet behavior с Request.cachePolicy = NSURLRequestReloadIgnoringLocalCacheData
456 Объявляет — const TMap<FString, FString>& DefaultHeaders = FHttpModule::Get().GetDefaultHeaders();
457 Цикл — for (TMap<FString, FString>::TConstIterator It(DefaultHeaders); It; ++It)
459   Вызывает SetHeader(It.Key(), It.Value())
```

<a id="sym-1502877"></a>

## FAppleHttpRequest::~FAppleHttpRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 463 · function

```
FAppleHttpRequest::~FAppleHttpRequest()
```

AST с фрагментами · строки 463–468

```
465 Вызывает PostProcess()
466 Фрагмент с неоднозначным синтаксисом — [Request release]; [Session release]
467 Операция — ;
```

<a id="sym-1502878"></a>

## FAppleHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 470 · function

```
void FAppleHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

AST с фрагментами · строки 470–476

```
472 Операция — SCOPED_AUTORELEASE_POOL
473 Фрагмент с неоднозначным синтаксисом — [Request setValue: HeaderValue.GetNSString()
473 Операция — forHTTPHeaderField: HeaderName.GetNSString()];
475 Вызывает FHttpRequestCommon::SetHeader(HeaderName, HeaderValue)
```

<a id="sym-1502879"></a>

## FAppleHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 478 · function

```
void FAppleHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

AST с фрагментами · строки 478–494

```
480 Если (!HeaderName.IsEmpty() && !AdditionalHeaderValue.IsEmpty())
482   Объявляет — NSDictionary* Headers = [Request allHTTPHeaderFields]; NSString* PreviousHeaderValuePtr = [Headers objectForKey: HeaderName.GetNSString()]; FString PreviousValue(PreviousHeaderValuePtr);
485   Объявляет — FString NewValue;
486   Если (!PreviousValue.IsEmpty())
488     Записывает в NewValue значение PreviousValue + TEXT(", ")
490   Обновляет NewValue операцией += с AdditionalHeaderValue
492   Вызывает SetHeader(HeaderName, NewValue)
```

<a id="sym-1502880"></a>

## FAppleHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 496 · function

```
TArray<FString> FAppleHttpRequest::GetAllHeaders() const
```

AST с фрагментами · строки 496–509

```
498 Операция — SCOPED_AUTORELEASE_POOL
499 Объявляет — NSDictionary* Headers = Request.allHTTPHeaderFields;
500 Объявляет — TArray<FString> Result;
501 Вызывает Result.Reserve(Headers.count)
502 Фрагмент с неоднозначным синтаксисом — for (NSString* Key in Headers.allKeys)
504 Объявляет — FString ConvertedValue(Headers[Key]);
505 Объявляет — FString ConvertedKey(Key);
506 Вызывает Result.Add( FString::Printf( TEXT("%s: %s"), *ConvertedKey, *ConvertedValue ) )
508 Возвращает Result
```

<a id="sym-1502881"></a>

## FAppleHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 511 · function

```
const TArray<uint8> & FAppleHttpRequest::GetContent() const
```

Границы Ctags · строки 511–525

```
513 Вызывает StorageForGetContent.Empty()
514 Если (StreamedContentSource.IsType<FNoStreamSource>())
516   Операция — SCOPED_AUTORELEASE_POOL
517   Объявляет — NSData* Body = Request.HTTPBody;
518   Вызывает StorageForGetContent.Append((const uint8*)Body.bytes, Body.length)
520 Иначе
522   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::GetContent() called on a request that is set up for streaming a file. Return value is an empty buffer")
524 Возвращает StorageForGetContent
```

<a id="sym-1502882"></a>

## FAppleHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 527 · function

```
void FAppleHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

AST с фрагментами · строки 527–538

```
529 Если (CompletionStatus == EHttpRequestStatus::Processing)
531   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContent() - attempted to set content on a request that is inflight")
532   Завершает вызов без значения
535 Вызывает StreamedContentSource.Emplace<FNoStreamSource>()
536 Обновляет Request.HTTPBody операцией = [NSData dataWithBytes:ContentPayload.GetData() length: с ContentPayload.Num()
537 Записывает в ContentBytesLength значение ContentPayload.Num()
```

<a id="sym-1502883"></a>

## FAppleHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 540 · function

```
void FAppleHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

AST с фрагментами · строки 540–558

```
542 Если (CompletionStatus == EHttpRequestStatus::Processing)
544   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContent() - attempted to set content on a request that is inflight")
545   Завершает вызов без значения
548 Вызывает UE_LOGF(LogHttp, Verbose, "FAppleHttpRequest::SetContent(). Payload size %d", ContentPayload.Num())
550 Вызывает StreamedContentSource.Emplace<FNoStreamSource>()
553 Обновляет Request.HTTPBody операцией = [NSData dataWithBytes:ContentPayload.GetData() length: с ContentPayload.Num()
554 Записывает в ContentBytesLength значение ContentPayload.Num()
557 Вызывает ContentPayload.Empty()
```

<a id="sym-1502884"></a>

## FAppleHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 560 · function

```
FString FAppleHttpRequest::GetContentType() const
```

AST · строки 560–564

```
562 Объявляет — FString ContentType = GetHeader(TEXT("Content-Type"));
563 Возвращает ContentType
```

<a id="sym-1502885"></a>

## FAppleHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 566 · function

```
uint64 FAppleHttpRequest::GetContentLength() const
```

AST · строки 566–569

```
568 Возвращает ContentBytesLength
```

<a id="sym-1502886"></a>

## FAppleHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 571 · function

```
void FAppleHttpRequest::SetContentAsString(const FString & ContentString)
```

AST с фрагментами · строки 571–586

```
573 Если (CompletionStatus == EHttpRequestStatus::Processing)
575   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContentAsString() - attempted to set content on a request that is inflight")
576   Завершает вызов без значения
579 Вызывает UE_LOGF(LogHttp, Verbose, "FAppleHttpRequest::SetContentAsString() - %ls", *ContentString)
580 Объявляет — FTCHARToUTF8 Converter(*ContentString);
582 Вызывает StreamedContentSource.Emplace<FNoStreamSource>()
584 Обновляет Request.HTTPBody операцией = [NSData dataWithBytes:(ANSICHAR*)Converter.Get() length: с Converter.Length()
585 Записывает в ContentBytesLength значение Converter.Length()
```

<a id="sym-1502887"></a>

## FAppleHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 588 · function

```
bool FAppleHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

AST · строки 588–619

```
590 Операция — SCOPED_AUTORELEASE_POOL
592 Объявляет — FString PlatformFilename = IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*Filename);
594 Вызывает UE_LOGF(LogHttp, Verbose, "FAppleHttpRequest::SetContentAsStreamedFile() - %ls", *PlatformFilename)
596 Если (CompletionStatus == EHttpRequestStatus::Processing)
598   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContentAsStreamedFile() - attempted to set content on a request that is inflight")
599   Возвращает false
602 Записывает в Request.HTTPBody значение nil
604 Если (IPlatformFile::GetPlatformPhysical().FileExists(*PlatformFilename))
606   Объявляет — FFileStatData FileStatData = IPlatformFile::GetPlatformPhysical().GetStatData(*PlatformFilename);
607   Вызывает UE_LOGF(LogHttp, VeryVerbose, "FAppleHttpRequest::SetContentAsStreamedFile succeeded in getting the file size - %lld", FileStatData.FileSize)
608   Вызывает StreamedContentSource.Emplace<FString>(PlatformFilename)
609   Записывает в ContentBytesLength значение FileStatData.FileSize
610   Возвращает true
612 Иначе
614   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContentAsStreamedFile failed to get file size errno: %d: %ls", errno, UTF8_TO_TCHAR(strerror(errno)))
615   Вызывает StreamedContentSource.Emplace<FInvalidStreamSource>()
616   Записывает в ContentBytesLength значение 0
617   Возвращает false
```

<a id="sym-1502888"></a>

## FAppleHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 621 · function

```
bool FAppleHttpRequest::SetContentFromStream(TSharedRef<FArchive> Stream)
```

AST · строки 621–637

```
623 Операция — SCOPED_AUTORELEASE_POOL
624 Вызывает UE_LOGF(LogHttp, Verbose, "FAppleHttpRequest::SetContentFromStream() - %p", &Stream.Get())
626 Если (CompletionStatus == EHttpRequestStatus::Processing)
628   Вызывает UE_LOGF(LogHttp, Warning, "FAppleHttpRequest::SetContentFromStream() - attempted to set content on a request that is inflight")
629   Возвращает false
632 Записывает в Request.HTTPBody значение nil
633 Записывает в ContentBytesLength значение Stream->TotalSize()
634 Вызывает StreamedContentSource.Emplace<TSharedRef<FArchive>>(MoveTemp(Stream))
636 Возвращает true
```

<a id="sym-1502889"></a>

## FAppleHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 639 · function

```
FString FAppleHttpRequest::GetVerb() const
```

AST · строки 639–643

```
641 Объявляет — FString ConvertedVerb(Request.HTTPMethod);
642 Возвращает ConvertedVerb
```

<a id="sym-1502890"></a>

## FAppleHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 645 · function

```
void FAppleHttpRequest::SetVerb(const FString & Verb)
```

AST · строки 645–650

```
647 Операция — SCOPED_AUTORELEASE_POOL
648 Вызывает UE_LOGF(LogHttp, Verbose, "FAppleHttpRequest::SetVerb() - %ls", *Verb)
649 Записывает в Request.HTTPMethod значение Verb.GetNSString()
```

<a id="sym-1502891"></a>

## FAppleHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 652 · function

```
bool FAppleHttpRequest::ProcessRequest()
```

AST с фрагментами · строки 652–692

```
654 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAppleHttpRequest_ProcessRequest)
656 Операция — SCOPED_AUTORELEASE_POOL
658 Если (!PreProcess())
660   Возвращает false
663 Записывает в StartProcessTime значение FPlatformTime::Seconds()
665 Вызывает SetStatus(EHttpRequestStatus::Processing)
666 Вызывает SetFailureReason(EHttpFailureReason::None)
668 Вызывает InitResponse()
671 Если (GetOption(HttpRequestOptions::RequestMode) == LexToString(EHttpRequestMode::ImmediateRequest) && FApplePlatformHttp::IsBackgroundRequestFeatureEnabled() && BackgroundSession != nil)
675   Вызывает FHttpModule::Get().GetHttpManager().AddRequest(SharedThis(this))
679   Обновляет Task операцией = [BackgroundSession uploadTaskWithStreamedRequest:Request]; с UE_LOGF(LogHttp, VeryVerbose, "Starting immediate request %p with task %p", this, Task)
683   Объявляет — FApplePlatformHttp::Add([Task retain], SharedThis(this));
685   Фрагмент с неоднозначным синтаксисом — [Task resume]
685   Операция — ;
687 Иначе
689   Вызывает FHttpModule::Get().GetHttpManager().AddThreadedRequest(SharedThis(this))
691 Возвращает true
```

<a id="sym-1502892"></a>

## FAppleHttpRequest::FAppleHttpStreamFactory::operator ()

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 696 · function

```
NSInputStream * FAppleHttpRequest::FAppleHttpStreamFactory::operator ()(FNoStreamSource)
```

AST · строки 696–699

```
698 Возвращает nil
```

<a id="sym-1502893"></a>

## FAppleHttpRequest::FAppleHttpStreamFactory::operator ()

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 701 · function

```
NSInputStream * FAppleHttpRequest::FAppleHttpStreamFactory::operator ()(FInvalidStreamSource)
```

AST · строки 701–704

```
703 Возвращает nil
```

<a id="sym-1502894"></a>

## FAppleHttpRequest::FAppleHttpStreamFactory::operator ()

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 706 · function

```
NSInputStream * FAppleHttpRequest::FAppleHttpStreamFactory::operator ()(const FString & Filename)
```

AST с фрагментами · строки 706–709

```
708 Возвращает [NSInputStream inputStreamWithFileAtPath: Filename.GetNSString()]
```

<a id="sym-1502895"></a>

## FAppleHttpRequest::FAppleHttpStreamFactory::operator ()

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 711 · function

```
NSInputStream * FAppleHttpRequest::FAppleHttpStreamFactory::operator ()(const TSharedRef<FArchive> & Archive)
```

AST с фрагментами · строки 711–714

```
713 Возвращает [FNSInputStreamFromArchive inputStreamWithArchive: Archive]
```

<a id="sym-1502896"></a>

## FAppleHttpRequest::SetupRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 717 · function

```
bool FAppleHttpRequest::SetupRequest()
```

AST с фрагментами · строки 717–764

```
719 Операция — SCOPED_AUTORELEASE_POOL
721 Вызывает Request.URL = [NSURL URLWithString: URL.GetNSString()
724 Если (GetContentLength() > 0)
726   Вызывает UE_LOGF(LogHttp, VeryVerbose, "Setting content length: %lld", GetContentLength())
727   Вызывает SetHeader(TEXT("Content-Length"), FString::Printf(TEXT("%llu"), GetContentLength()))
730 Вызывает PostProcess()
732 Записывает в LastReportedBytesWritten значение 0
733 Записывает в LastReportedBytesRead значение 0
734 Записывает в ElapsedTime значение 0.0f
736 Объявляет — float HttpConnectionTimeout = FHttpModule::Get().GetHttpConnectionTimeout();
737 Вызывает check(HttpConnectionTimeout > 0.0f)
738 Записывает в Request.timeoutInterval значение HttpConnectionTimeout
740 Вызывает UE_CLOG( HttpConnectionTimeout < GetActivityTimeoutOrDefault(), LogHttp, Warning, TEXT( "HttpConnectionTimeout can't be less than HttpActivityTimeout, otherwise requests may complete " "unexpectedly with ConnectionError after %.2f(HttpConnectionTimeout) seconds without activity, " "instead of intended %.2f(HttpActivityTimeout) seconds" ), HttpConnectionTimeout, GetActivityTimeoutOrDefault())
751 Если (NSInputStream *HttpBodyStream = Visit(FAppleHttpStreamFactory{}, StreamedContentSource))
753   Записывает в Request.HTTPBodyStream значение HttpBodyStream
755 Иначе
755   Если (!StreamedContentSource.IsType<FNoStreamSource>())
757     Вызывает UE_LOGF(LogHttp, Warning, "Could not create native stream from stream source")
758     Вызывает SetStatus(EHttpRequestStatus::Failed)
759     Вызывает SetFailureReason(EHttpFailureReason::Other)
760     Возвращает false
763 Возвращает true
```

<a id="sym-1502897"></a>

## FAppleHttpRequest::CreateResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 766 · function

```
FHttpResponsePtr FAppleHttpRequest::CreateResponse()
```

AST · строки 766–769

```
768 Возвращает MakeShared<FAppleHttpResponse>(*this)
```

<a id="sym-1502898"></a>

## FAppleHttpRequest::MockResponseData

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 771 · function

```
void FAppleHttpRequest::MockResponseData()
```

AST с фрагментами · строки 771–775

```
773 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
774 Фрагмент с неоднозначным синтаксисом — [Response->ResponseDelegate SetRequestStatus: EHttpRequestStatus::Succeeded]
774 Операция — ;
```

<a id="sym-1502899"></a>

## FAppleHttpRequest::FinishRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 777 · function

```
void FAppleHttpRequest::FinishRequest()
```

AST · строки 777–818

```
779 Вызывает PostProcess()
781 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
782 Объявляет — bool bSucceeded = (Response && Response->GetStatusFromDelegate() == EHttpRequestStatus::Succeeded);
784 Если (!bSucceeded)
786   Если (FailureReason == EHttpFailureReason::None)
788     Объявляет — EHttpFailureReason Reason = EHttpFailureReason::Other;
789     Если (Response)
791       Записывает в Reason значение Response->GetFailureReasonFromDelegate()
792       Если (Reason == EHttpFailureReason::Cancelled)
794         Если (bTimedOut)
796           Записывает в Reason значение EHttpFailureReason::TimedOut
798         Иначе
798           Если (bActivityTimedOut)
800             Записывает в Reason значение EHttpFailureReason::ConnectionError
804     Иначе
804       Если (bCanceled)
806         Записывает в Reason значение EHttpFailureReason::Cancelled
808     Вызывает SetFailureReason(Reason)
811   Если (GetFailureReason() == EHttpFailureReason::ConnectionError)
813     Записывает в ResponseCommon значение nullptr
817 Вызывает OnFinishRequest(bSucceeded)
```

<a id="sym-1502900"></a>

## FAppleHttpRequest::CleanupRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 820 · function

```
void FAppleHttpRequest::CleanupRequest()
```

AST с фрагментами · строки 820–837

```
822 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
823 Если (Response != nullptr)
825   Вызывает Response->CleanSharedObjects()
828 Если (Task != nil)
830   Если (CompletionStatus == EHttpRequestStatus::Processing)
832     Фрагмент с неоднозначным синтаксисом — [Task cancel]
832     Операция — ;
834   Фрагмент с неоднозначным синтаксисом — [Task release]
834   Операция — ;
835   Записывает в Task значение nil
```

<a id="sym-1502901"></a>

## FAppleHttpRequest::AbortRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 839 · function

```
void FAppleHttpRequest::AbortRequest()
```

AST с фрагментами · строки 839–850

```
841 Если (Task != nil)
843   Фрагмент с неоднозначным синтаксисом — [Task cancel]
843   Операция — ;
845 Иначе
848   Вызывает FinishRequestNotInHttpManager()
```

<a id="sym-1502902"></a>

## FAppleHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 852 · function

```
void FAppleHttpRequest::Tick(float DeltaSeconds)
```

AST · строки 852–858

```
854 Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnGameThread)
856   Вызывает CheckProgressDelegate()
```

<a id="sym-1502903"></a>

## FAppleHttpRequest::IsInitializedWithValidStream

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 860 · function

```
bool FAppleHttpRequest::IsInitializedWithValidStream() const
```

AST · строки 860–863

```
862 Возвращает bInitializedWithValidStream
```

<a id="sym-1502904"></a>

## FAppleHttpRequest::HandleResponseHeadersReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 865 · function

```
void FAppleHttpRequest::HandleResponseHeadersReceived(TMap<FString,FString> && ResponseHeaders)
```

AST · строки 865–882

```
867 Объявляет — FHttpResponsePtr HttpResponse = GetResponse();
868 Объявляет — TSharedPtr<FAppleHttpResponse> AppHttpResponse = StaticCastSharedPtr<FAppleHttpResponse>(HttpResponse);
869 Вызывает AppHttpResponse->SetHeaders(MoveTemp(ResponseHeaders))
871 Если (GetDelegateThreadPolicy() == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
873   Вызывает BroadcastResponseHeadersReceived()
875 Иначе
875   Если (OnHeaderReceived().IsBound())
877     Вызывает FHttpModule::Get().GetHttpManager().AddGameThreadTask([this, StrongThis = AsShared()]() { BroadcastResponseHeadersReceived(); })
```

<a id="sym-1502905"></a>

## FAppleHttpRequest::HandleResponseHeadersReceived::__anon7ea9c3e90102

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 878 · function

```
FAppleHttpRequest::HandleResponseHeadersReceived::__anon7ea9c3e90102()
```

Лямбда AST · строки 878–880

```
877 Захват лямбды — [this, StrongThis = AsShared()]
879 Вызывает BroadcastResponseHeadersReceived()
```

<a id="sym-1502906"></a>

## FAppleHttpRequest::HandleResponseBodyDataReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 884 · function

```
bool FAppleHttpRequest::HandleResponseBodyDataReceived(uint8 * Ptr,uint64 Size)
```

AST · строки 884–897

```
886 Если (bInitializedWithValidStream)
888   Возвращает PassReceivedDataToStream(Ptr, Size)
890 Иначе
892   Объявляет — FHttpResponsePtr HttpResponse = GetResponse();
893   Объявляет — TSharedPtr<FAppleHttpResponse> AppleHttpResponse = StaticCastSharedPtr<FAppleHttpResponse>(HttpResponse);
894   Вызывает AppleHttpResponse->AppendToPayload(reinterpret_cast<uint8*>(Ptr), Size)
895   Возвращает true
```

<a id="sym-1502907"></a>

## FAppleHttpRequest::CheckProgressDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 899 · function

```
void FAppleHttpRequest::CheckProgressDelegate()
```

AST · строки 899–913

```
901 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
902 Если (Response.IsValid() && (CompletionStatus == EHttpRequestStatus::Processing || Response->GetStatusFromDelegate() == EHttpRequestStatus::Failed))
904   Объявляет — const uint64 BytesWritten = Response->GetNumBytesWritten();
905   Объявляет — const uint64 BytesRead = Response->GetNumBytesReceived();
906   Если (BytesWritten != LastReportedBytesWritten || BytesRead != LastReportedBytesRead)
908     Вызывает OnRequestProgress64().ExecuteIfBound(SharedThis(this), BytesWritten, BytesRead)
909     Записывает в LastReportedBytesWritten значение BytesWritten
910     Записывает в LastReportedBytesRead значение BytesRead
```

<a id="sym-1502908"></a>

## FAppleHttpRequest::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 915 · function

```
bool FAppleHttpRequest::StartThreadedRequest()
```

AST с фрагментами · строки 915–946

```
917 Если (bCanceled)
919   Вызывает UE_LOGF(LogHttp, Verbose, "StartThreadedRequest ignored because request has been canceled. %ls url=%ls", *GetVerb(), *GetURL())
920   Возвращает false
923 Если (Task != nil)
925   Вызывает UE_LOGF(LogHttp, Verbose, "StartThreadedRequest ignored because task was already in progress. %ls url=%ls", *GetVerb(), *GetURL())
926   Возвращает false
929 Операция — Task
931 Если (Task == nil)
933   Вызывает UE_LOGF(LogHttp, Warning, "StartThreadedRequest failed. Could not initialize NSURLSessionTask.")
934   Вызывает SetStatus(EHttpRequestStatus::Failed)
935   Вызывает SetFailureReason(EHttpFailureReason::ConnectionError)
936   Возвращает false
940 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
941 Записывает в Task.delegate значение Response->ResponseDelegate
943 Фрагмент с неоднозначным синтаксисом — [[Task retain] resume]
943 Операция — ;
945 Возвращает FHttpRequestCommon::StartThreadedRequest()
```

<a id="sym-1502909"></a>

## FAppleHttpRequest::IsThreadedRequestComplete

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 948 · function

```
bool FAppleHttpRequest::IsThreadedRequestComplete()
```

AST · строки 948–952

```
950 Объявляет — TSharedPtr<FAppleHttpResponse> Response = StaticCastSharedPtr<FAppleHttpResponse>(ResponseCommon);
951 Возвращает (Response.IsValid() && Response->IsReady())
```

<a id="sym-1502910"></a>

## FAppleHttpRequest::TickThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 954 · function

```
void FAppleHttpRequest::TickThreadedRequest(float DeltaSeconds)
```

AST · строки 954–962

```
956 Обновляет ElapsedTime операцией += с DeltaSeconds
958 Если (DelegateThreadPolicy == EHttpRequestDelegateThreadPolicy::CompleteOnHttpThread)
960   Вызывает CheckProgressDelegate()
```

<a id="sym-1502911"></a>

## FAppleHttpResponse::FAppleHttpResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 968 · function

```
FAppleHttpResponse::FAppleHttpResponse(FAppleHttpRequest & InRequest)
```

AST с фрагментами · строки 968–973

```
969 Инициализирует — : FHttpResponseCommon(InRequest)
971 Обновляет ResponseDelegate операцией = [[FAppleHttpResponseDelegate alloc] initWithRequest: InRequest]; с UE_LOGF(LogHttp, VeryVerbose, "FAppleHttpResponse::FAppleHttpResponse(). Request: %p ResponseDelegate: %p", &InRequest, ResponseDelegate)
```

<a id="sym-1502912"></a>

## FAppleHttpResponse::~FAppleHttpResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 975 · function

```
FAppleHttpResponse::~FAppleHttpResponse()
```

AST с фрагментами · строки 975–979

```
977 Фрагмент с неоднозначным синтаксисом — [ResponseDelegate release]
977 Операция — ;
978 Записывает в ResponseDelegate значение nil
```

<a id="sym-1502913"></a>

## FAppleHttpResponse::SetNewAppleHttpEventDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 981 · function

```
void FAppleHttpResponse::SetNewAppleHttpEventDelegate(FNewAppleHttpEventDelegate && Delegate)
```

AST · строки 981–984

```
983 Записывает в ResponseDelegate->NewAppleHttpEventDelegate значение MoveTemp(Delegate)
```

<a id="sym-1502914"></a>

## FAppleHttpResponse::SetHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 986 · function

```
void FAppleHttpResponse::SetHeaders(TMap<FString,FString> && InHeaders)
```

AST · строки 986–989

```
988 Записывает в Headers значение MoveTemp(InHeaders)
```

<a id="sym-1502915"></a>

## FAppleHttpResponse::GetResponseDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 991 · function

```
FAppleHttpResponseDelegate * FAppleHttpResponse::GetResponseDelegate() const
```

AST · строки 991–994

```
993 Возвращает ResponseDelegate
```

<a id="sym-1502916"></a>

## FAppleHttpResponse::CleanSharedObjects

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 996 · function

```
void FAppleHttpResponse::CleanSharedObjects()
```

AST с фрагментами · строки 996–999

```
998 Фрагмент с неоднозначным синтаксисом — [ResponseDelegate CleanSharedObjects]
998 Операция — ;
```

<a id="sym-1502917"></a>

## FAppleHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1001 · function

```
TArray<FString> FAppleHttpResponse::GetAllHeaders() const
```

Текст тела в диапазоне Ctags · строки 1001–1016

```
1003 Строка реализации — TArray<FString> Result;
1004 Строка реализации — SCOPED_AUTORELEASE_POOL;
1005 Условие в исходнике — if (NSDictionary* Headers = [ResponseDelegate GetResponseHeaders])
1007 Строка реализации — Result.Reserve([Headers count]);
1008 Цикл — for (NSString* Key in [Headers allKeys])
1010 Строка реализации — FString ConvertedValue([Headers objectForKey:Key]);
1011 Строка реализации — FString ConvertedKey(Key);
1012 Строка реализации — Result.Add( FString::Printf( TEXT("%s: %s"), *ConvertedKey, *ConvertedValue ) );
1015 Возвращает — return Result;
```

<a id="sym-1502918"></a>

## FAppleHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1018 · function

```
FString FAppleHttpResponse::GetContentType() const
```

AST · строки 1018–1021

```
1020 Возвращает GetHeader( TEXT( "Content-Type" ) )
```

<a id="sym-1502919"></a>

## FAppleHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1023 · function

```
uint64 FAppleHttpResponse::GetContentLength() const
```

AST · строки 1023–1026

```
1025 Возвращает ResponseDelegate.Response.expectedContentLength
```

<a id="sym-1502920"></a>

## FAppleHttpResponse::IsReady

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1028 · function

```
bool FAppleHttpResponse::IsReady() const
```

Возвращает результат EHttpRequestStatus::IsFinished с аргументами ResponseDelegate.RequestStatus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает EHttpRequestStatus::IsFinished(ResponseDelegate.RequestStatus)
```

<a id="sym-1502921"></a>

## FAppleHttpResponse::GetStatusFromDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1033 · function

```
EHttpRequestStatus::Type FAppleHttpResponse::GetStatusFromDelegate() const
```

AST · строки 1033–1036

```
1035 Возвращает ResponseDelegate.RequestStatus
```

<a id="sym-1502922"></a>

## FAppleHttpResponse::GetFailureReasonFromDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1038 · function

```
EHttpFailureReason FAppleHttpResponse::GetFailureReasonFromDelegate() const
```

AST · строки 1038–1041

```
1040 Возвращает ResponseDelegate.FailureReason
```

<a id="sym-1502923"></a>

## FAppleHttpResponse::GetNumBytesReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1043 · function

```
const uint64 FAppleHttpResponse::GetNumBytesReceived() const
```

AST · строки 1043–1046

```
1045 Возвращает ResponseDelegate.BytesReceived
```

<a id="sym-1502924"></a>

## FAppleHttpResponse::GetNumBytesWritten

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.cpp, строка 1048 · function

```
const uint64 FAppleHttpResponse::GetNumBytesWritten() const
```

AST · строки 1048–1051

```
1050 Возвращает ResponseDelegate.BytesWritten
```

<a id="sym-1502925"></a>

## DECLARE_DELEGATE

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 16 · prototype

```
DECLARE_DELEGATE(FNewAppleHttpEventDelegate)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewAppleHttpEventDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1502926"></a>

## FAppleHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 30 · prototype

```
TArray<FString> FAppleHttpRequest::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502880)

Комментарий исходника

```
~ Begin IHttpBase Interface
```

<a id="sym-1502927"></a>

## FAppleHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 31 · prototype

```
FString FAppleHttpRequest::GetContentType() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502884)

<a id="sym-1502928"></a>

## FAppleHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 32 · prototype

```
uint64 FAppleHttpRequest::GetContentLength() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502885)

<a id="sym-1502929"></a>

## FAppleHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 33 · prototype

```
const TArray<uint8> & FAppleHttpRequest::GetContent() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502881)

<a id="sym-1502930"></a>

## FAppleHttpRequest::GetVerb

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 37 · prototype

```
FString FAppleHttpRequest::GetVerb() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502889)

Комментарий исходника

```
~ Begin IHttpRequest Interface
```

<a id="sym-1502931"></a>

## FAppleHttpRequest::SetVerb

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 38 · prototype

```
void FAppleHttpRequest::SetVerb(const FString & Verb)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502890)

<a id="sym-1502932"></a>

## FAppleHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 39 · prototype

```
void FAppleHttpRequest::SetContent(const TArray<uint8> & ContentPayload)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502882)

<a id="sym-1502933"></a>

## FAppleHttpRequest::SetContent

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 40 · prototype

```
void FAppleHttpRequest::SetContent(TArray<uint8> && ContentPayload)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502883)

<a id="sym-1502934"></a>

## FAppleHttpRequest::SetContentAsString

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 41 · prototype

```
void FAppleHttpRequest::SetContentAsString(const FString & ContentString)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502886)

<a id="sym-1502935"></a>

## FAppleHttpRequest::SetContentAsStreamedFile

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 42 · prototype

```
bool FAppleHttpRequest::SetContentAsStreamedFile(const FString & Filename)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502887)

<a id="sym-1502936"></a>

## FAppleHttpRequest::SetContentFromStream

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 43 · prototype

```
bool FAppleHttpRequest::SetContentFromStream(TSharedRef<FArchive> Stream)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502888)

<a id="sym-1502937"></a>

## FAppleHttpRequest::SetHeader

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 44 · prototype

```
void FAppleHttpRequest::SetHeader(const FString & HeaderName,const FString & HeaderValue)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502878)

<a id="sym-1502938"></a>

## FAppleHttpRequest::AppendToHeader

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 45 · prototype

```
void FAppleHttpRequest::AppendToHeader(const FString & HeaderName,const FString & AdditionalHeaderValue)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502879)

<a id="sym-1502939"></a>

## FAppleHttpRequest::ProcessRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 46 · prototype

```
bool FAppleHttpRequest::ProcessRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502891)

<a id="sym-1502940"></a>

## FAppleHttpRequest::Tick

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 47 · prototype

```
void FAppleHttpRequest::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502902)

<a id="sym-1502941"></a>

## FAppleHttpRequest::StartThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 51 · prototype

```
bool FAppleHttpRequest::StartThreadedRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502908)

Комментарий исходника

```
~ Begin IHttpRequestThreaded Interface
```

<a id="sym-1502942"></a>

## FAppleHttpRequest::FinishRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 52 · prototype

```
void FAppleHttpRequest::FinishRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502899)

<a id="sym-1502943"></a>

## FAppleHttpRequest::IsThreadedRequestComplete

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 53 · prototype

```
bool FAppleHttpRequest::IsThreadedRequestComplete()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502909)

<a id="sym-1502944"></a>

## FAppleHttpRequest::TickThreadedRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 54 · prototype

```
void FAppleHttpRequest::TickThreadedRequest(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502910)

<a id="sym-1502945"></a>

## FAppleHttpRequest::FAppleHttpRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 63 · prototype

```
FAppleHttpRequest::FAppleHttpRequest(NSURLSession * InSession,NSURLSession * InBackgroundSession)
```

Комментарий исходника

```
Constructor

@param InSession - NSURLSession session used to create NSURLSessionTask to retrieve the response
@param InBackgroundSession - NSURLSession session used to create NSURLSessionTask to retrieve the response in the background
```

<a id="sym-1502946"></a>

## FAppleHttpRequest::~FAppleHttpRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 68 · prototype

```
FAppleHttpRequest::~FAppleHttpRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502877)

Комментарий исходника

```
Destructor. Clean up any connection/request handles
```

<a id="sym-1502947"></a>

## FAppleHttpRequest::IsInitializedWithValidStream

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 81 · prototype

```
bool FAppleHttpRequest::IsInitializedWithValidStream() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502903)

<a id="sym-1502948"></a>

## FAppleHttpRequest::HandleResponseHeadersReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 83 · prototype

```
void FAppleHttpRequest::HandleResponseHeadersReceived(TMap<FString,FString> && ResponseHeaders)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502904)

<a id="sym-1502949"></a>

## FAppleHttpRequest::HandleResponseBodyDataReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 84 · prototype

```
bool FAppleHttpRequest::HandleResponseBodyDataReceived(uint8 * Ptr,uint64 Size)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502906)

<a id="sym-1502950"></a>

## FAppleHttpRequest::CheckProgressDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 90 · prototype

```
void FAppleHttpRequest::CheckProgressDelegate()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502907)

Комментарий исходника

```
Trigger the request progress delegate if progress has changed
```

<a id="sym-1502951"></a>

## FAppleHttpRequest::SetupRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 97 · prototype

```
bool FAppleHttpRequest::SetupRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502896)

Комментарий исходника

```
Create the session connection and initiate the web request

@return true if the request was started
```

<a id="sym-1502952"></a>

## FAppleHttpRequest::CreateResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 99 · prototype

```
FHttpResponsePtr FAppleHttpRequest::CreateResponse()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502897)

<a id="sym-1502953"></a>

## FAppleHttpRequest::MockResponseData

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 100 · prototype

```
void FAppleHttpRequest::MockResponseData()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502898)

<a id="sym-1502954"></a>

## FAppleHttpRequest::AbortRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 102 · prototype

```
void FAppleHttpRequest::AbortRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502901)

<a id="sym-1502955"></a>

## FAppleHttpRequest::CleanupRequest

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 107 · prototype

```
void FAppleHttpRequest::CleanupRequest()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502900)

Комментарий исходника

```
Close session/request handles and unregister callbacks
```

<a id="sym-1502956"></a>

## FAppleHttpResponse::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 153 · prototype

```
TArray<FString> FAppleHttpResponse::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502917)

Комментарий исходника

```
~ Begin IHttpBase Interface
```

<a id="sym-1502957"></a>

## FAppleHttpResponse::GetContentType

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 154 · prototype

```
FString FAppleHttpResponse::GetContentType() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502918)

<a id="sym-1502958"></a>

## FAppleHttpResponse::GetContentLength

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 155 · prototype

```
uint64 FAppleHttpResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502919)

<a id="sym-1502959"></a>

## FAppleHttpResponse::IsReady

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 161 · prototype

```
bool FAppleHttpResponse::IsReady() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502920)

Комментарий исходника

```
Check whether a response is ready or not.
```

<a id="sym-1502960"></a>

## FAppleHttpResponse::GetNumBytesReceived

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 166 · prototype

```
const uint64 FAppleHttpResponse::GetNumBytesReceived() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502923)

Комментарий исходника

```
Get the number of bytes received so far
```

<a id="sym-1502961"></a>

## FAppleHttpResponse::GetNumBytesWritten

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 171 · prototype

```
const uint64 FAppleHttpResponse::GetNumBytesWritten() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502924)

Комментарий исходника

```
Get the number of bytes sent so far
```

<a id="sym-1502962"></a>

## FAppleHttpResponse::CleanSharedObjects

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 176 · prototype

```
void FAppleHttpResponse::CleanSharedObjects()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502916)

Комментарий исходника

```
Cleans internal shared objects between request and response
```

<a id="sym-1502963"></a>

## FAppleHttpResponse::SetNewAppleHttpEventDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 182 · prototype

```
void FAppleHttpResponse::SetNewAppleHttpEventDelegate(FNewAppleHttpEventDelegate && Delegate)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502913)

Комментарий исходника

```
Sets delegate invoked when  URLSession:dataTask:didReceiveData or URLSession:task:didCompleteWithError: are triggered
Should be set right before task is started
```

<a id="sym-1502964"></a>

## FAppleHttpResponse::SetHeaders

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 184 · prototype

```
void FAppleHttpResponse::SetHeaders(TMap<FString,FString> && InHeaders)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502914)

<a id="sym-1502965"></a>

## FAppleHttpResponse::GetResponseDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 186 · prototype

```
FAppleHttpResponseDelegate * FAppleHttpResponse::GetResponseDelegate() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502915)

<a id="sym-1502966"></a>

## FAppleHttpResponse::FAppleHttpResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 195 · prototype

```
FAppleHttpResponse::FAppleHttpResponse(FAppleHttpRequest & InRequest)
```

[Разбор связанной реализации](symbols-1503.md#sym-1502911)

Комментарий исходника

```
Constructor

@param InRequest - original request that created this response
```

<a id="sym-1502967"></a>

## FAppleHttpResponse::~FAppleHttpResponse

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 200 · prototype

```
FAppleHttpResponse::~FAppleHttpResponse()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502912)

Комментарий исходника

```
Destructor
```

<a id="sym-1502968"></a>

## FAppleHttpResponse::GetStatusFromDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 209 · prototype

```
EHttpRequestStatus::Type FAppleHttpResponse::GetStatusFromDelegate() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502921)

Комментарий исходника

```
Get status from the internal delegate
```

<a id="sym-1502969"></a>

## FAppleHttpResponse::GetFailureReasonFromDelegate

Source/Runtime/Online/HTTP/Private/Apple/AppleHttp.h, строка 214 · prototype

```
EHttpFailureReason FAppleHttpResponse::GetFailureReasonFromDelegate() const
```

[Разбор связанной реализации](symbols-1503.md#sym-1502922)

Комментарий исходника

```
Get reason of failure from the internal delegate
```

<a id="sym-1502970"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/AppleHttpBackgroundSession.cpp, строка 41 · prototype

```
completionHandler(NSURLSessionResponseAllow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502971"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/AppleHttpBackgroundSession.cpp, строка 77 · prototype

```
completionHandler(nil)
```

Комментарий исходника

```
All FAppleHttpRequest use NSURLRequestReloadIgnoringLocalCacheData
NSURLRequestReloadIgnoringLocalCacheData disables loading of data from cache, but responses can still be stored in cache
Passing nil to this handler disables caching the responses
```

<a id="sym-1502972"></a>

## FAppleHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Private/Apple/AppleHttpManager.cpp, строка 12 · function

```
FHttpThreadBase * FAppleHttpManager::CreateHttpThread()
```

AST · строки 12–22

```
14 Если (bUseEventLoop)
16   Вызывает UE_LOGF(LogHttp, Log, "CreateHttpThread using FAppleEventLoopHttpThread")
17   Возвращает new FAppleEventLoopHttpThread()
20 Вызывает UE_LOGF(LogHttp, Log, "CreateHttpThread using FLegacyHttpThread")
21 Возвращает new FLegacyHttpThread()
```

<a id="sym-1502973"></a>

## FAppleHttpManager::CreateHttpThread

Source/Runtime/Online/HTTP/Private/Apple/AppleHttpManager.h, строка 13 · prototype

```
FHttpThreadBase * FAppleHttpManager::CreateHttpThread()
```

[Разбор связанной реализации](symbols-1503.md#sym-1502972)

<a id="sym-1502974"></a>

## AppleGetCertificateSummary

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 24 · function

```
FString AppleGetCertificateSummary(SecCertificateRef Cert)
```

AST · строки 24–28

```
26 Объявляет — TCFRef<CFStringRef> Summary = SecCertificateCopySubjectSummary(Cert);
27 Возвращает FString(Summary)
```

<a id="sym-1502975"></a>

## ValidateCertificatePublicKeyPinningApple

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 30 · function

```
bool ValidateCertificatePublicKeyPinningApple(NSURLAuthenticationChallenge * challenge)
```

AST с фрагментами · строки 30–185

```
34 Объявляет — static const unsigned char rsa2048Asn1Header[] = { 0x30, 0x82, 0x01, 0x22, 0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00, 0x03, 0x82, 0x01, 0x0f, 0x00 };
40 Объявляет — static const unsigned char rsa4096Asn1Header[] = { 0x30, 0x82, 0x02, 0x22, 0x30, 0x0d, 0x06, 0x09, 0x2a, 0x86, 0x48, 0x86, 0xf7, 0x0d, 0x01, 0x01, 0x01, 0x05, 0x00, 0x03, 0x82, 0x02, 0x0f, 0x00 };
46 Объявляет — static const unsigned char ecdsaSecp256r1Asn1Header[] = { 0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00 };
53 Объявляет — static const unsigned char ecdsaSecp384r1Asn1Header[] = { 0x30, 0x76, 0x30, 0x10, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02, 0x01, 0x06, 0x05, 0x2b, 0x81, 0x04, 0x00, 0x22, 0x03, 0x62, 0x00 };
60 Объявляет — SecTrustRef RemoteTrust = challenge.protectionSpace.serverTrust;
61 Объявляет — FString RemoteHost = FString(UTF8_TO_TCHAR([challenge.protectionSpace.host UTF8String]));
62 Если ((RemoteTrust == NULL) || (RemoteHost.IsEmpty()))
64   Вызывает UE_LOGF(LogHttp, Error, "failed certificate pinning validation: could not parse parameters during certificate pinning evaluation")
65   Возвращает false
68 Если (!SecTrustEvaluateWithError(RemoteTrust, nil))
70   Вызывает UE_LOGF(LogHttp, Error, "failed certificate pinning validation: default certificate trust evaluation failed for domain '%ls'", *RemoteHost)
71   Возвращает false
75 Объявляет — TArray<TArray<uint8, TFixedAllocator<ISslCertificateManager::PUBLIC_KEY_DIGEST_SIZE>>> CertDigests;
77 Объявляет — TCFRef<CFArrayRef> Certificates = SecTrustCopyCertificateChain(RemoteTrust);
78 Если (Certificates == nil)
80   Вызывает UE_LOGF(LogHttp, Error, "No certificate could be copied in the certificate chain used to evaluate trust.")
81   Возвращает false
84 Объявляет — CFIndex CertificateCount = CFArrayGetCount(Certificates);
85 Цикл — for (int i = 0; i < CertificateCount; ++i)
87   Объявляет — SecCertificateRef Cert = (SecCertificateRef)CFArrayGetValueAtIndex(Certificates, i);
89   Объявляет — TCFRef<CFStringRef> Summary = SecCertificateCopySubjectSummary(Cert);
90   Вызывает UE_LOGF(LogHttp, VeryVerbose, "inspecting certificate. Summary: %ls ", *AppleGetCertificateSummary(Cert))
92   Объявляет — TCFRef<SecKeyRef> CertPubKey = SecCertificateCopyKey(Cert);
94   Объявляет — TCFRef<CFDataRef> CertPubKeyData = SecKeyCopyExternalRepresentation(CertPubKey, NULL);
95   Если (!CertPubKeyData)
97     Вызывает UE_LOGF(LogHttp, Warning, "could not extract public key from certificate %i for domain '%ls'; skipping!", i, *RemoteHost)
98     Переходит к следующей итерации — continue;
102   Объявляет — TCFRef<CFDictionaryRef> CertPubKeyAttr = SecKeyCopyAttributes(CertPubKey);
103   Объявляет — NSString *CertPubKeyType = static_cast<NSString *>(CFDictionaryGetValue(CertPubKeyAttr, kSecAttrKeyType));
104   Объявляет — NSNumber *CertPubKeySize = static_cast<NSNumber *>(CFDictionaryGetValue(CertPubKeyAttr, kSecAttrKeySizeInBits));
105   Объявляет — char *CertPubKeyASN1Header;
106   Объявляет — uint8_t CertPubKeyASN1HeaderSize = 0;
107   Если ([CertPubKeyType isEqualToString: (NSString *)kSecAttrKeyTypeRSA])
109     Выбор ветви — switch ([CertPubKeySize integerValue]) { case 2048: UE_LOGF(LogHttp, VeryVerbose, "found 2048 bit RSA pubkey"); CertPubKeyASN1Header = (char *)rsa2048Asn1Header; CertPubKeyASN1HeaderSize = sizeof(rsa2048Asn1Header); break; case 4096: UE_LOGF(LogHttp, VeryVerbose, "found 4096 bit RSA pubkey"); CertPubKeyASN1Header = (char *)rsa4096Asn1Header; CertPubKeyASN1HeaderSize = sizeof(rsa4096Asn1Header); break; default: UE_LOGF(LogHttp, Log, "unsupported RSA key length %i for certificate %i for domain '%ls'; skipping!", [CertPubKeySize integerValue], i, *RemoteHost); continue; } } else if ([CertPubKeyType isEqualToString: (NSString *)kSecAttrKeyTypeECSECPrimeRandom])
128       Фрагмент с неоднозначным синтаксисом — switch ([CertPubKeySize integerValue]) { case 256: UE_LOGF(LogHttp, VeryVerbose, "found 256 bit ECDSA pubkey"); CertPubKeyASN1Header = (char *)ecdsaSecp256r1Asn1Header; CertPubKeyASN1HeaderSize = sizeof(ecdsaSecp256r1Asn1Header); break; case 384: UE_LOGF(LogHttp, VeryVerbose, "found 384 bit ECDSA pubkey"); CertPubKeyASN1Header = (char *)ecdsaSecp384r1Asn1Header; CertPubKeyASN1HeaderSize = sizeof(ecdsaSecp384r1Asn1Header); break; default: UE_LOGF(LogHttp, Log, "unsupported ECDSA key length %i for certificate %i for domain '%ls'; skipping!", [CertPubKeySize integerValue], i, *RemoteHost); continue; } } else { UE_LOGF(LogHttp, Log, "unsupported key type (not RSA or ECDSA) for certificate %i for domain '%ls'; skipping!", i, *RemoteHost)
146       Операция — ;
147       Переходит к следующей итерации — continue;
150     Вызывает UE_LOGF(LogHttp, VeryVerbose, "constructed key header: [%d] %ls", CertPubKeyASN1HeaderSize, *FString::FromHexBlob((const uint8*)CertPubKeyASN1Header, CertPubKeyASN1HeaderSize))
151     Вызывает UE_LOGF(LogHttp, VeryVerbose, "current pubkey: [%d] %ls", [(NSData*)CertPubKeyData length], *FString::FromHexBlob((const uint8*)[(NSData*)CertPubKeyData bytes], [(NSData*)CertPubKeyData length])); // smash 'em together to get a proper key with an ASN.1 header
		NSMutableData *ReconstructedPubKey = [NSMutableData data];
		[ReconstructedPubKey appendBytes:CertPubKeyASN1Header length:CertPubKeyASN1HeaderSize];
		[ReconstructedPubKey appendData:CertPubKeyData];
		UE_LOGF(LogHttp, VeryVerbose, "reconstructed key: [%d] %ls", [ReconstructedPubKey length], *FString::FromHexBlob((const uint8*)[ReconstructedPubKey bytes], [ReconstructedPubKey length]));
		
		TArray<uint8, TFixedAllocator<ISslCertificateManager::PUBLIC_KEY_DIGEST_SIZE>> CertCalcDigest;
		CertCalcDigest.AddUninitialized(CC_SHA256_DIGEST_LENGTH);
		if (!CC_SHA256([ReconstructedPubKey bytes], (CC_LONG)[ReconstructedPubKey length], CertCalcDigest.GetData()))
		{
			UE_LOGF(LogHttp, Warning, "could not calculate SHA256 digest of public key %d for domain '%ls'; skipping!", i, *RemoteHost);
		}
		else
		{
			CertDigests.Add(CertCalcDigest);
			UE_LOGF(LogHttp, Verbose, "added SHA256 digest to list for evaluation: domain: '%ls' Base64 digest: %ls", *RemoteHost, *FBase64::Encode(CertCalcDigest.GetData(), CertCalcDigest.Num()))
169     Вызывает UE_LOGF(LogHttp, VeryVerbose, "Certificate digest binary content: [%d] '%ls'", CertCalcDigest.Num(), *FString::FromHexBlob(CertCalcDigest.GetData(), CertCalcDigest.Num()))
174 Если (CertDigests.IsEmpty() || !FSslModule::Get().GetCertificateManager().VerifySslCertificates(CertDigests, RemoteHost))
177   Вызывает UE_LOGF(LogHttp, Error, "failed certificate pinning validation: no SPKI hashes in request matched pinned hashes for domain '%ls' (was provided %d certificates in request)", *RemoteHost, CertDigests.Num())
178   Возвращает false
180 Иначе
182   Вызывает UE_LOGF(LogHttp, Verbose, "certificate public key pinning either succeeded or is disabled; continuing with auth")
183   Возвращает true
```

<a id="sym-1502976"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 199 · prototype

```
completionHandler(NSURLSessionAuthChallengeCancelAuthenticationChallenge,nil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502977"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 207 · prototype

```
completionHandler(NSURLSessionAuthChallengePerformDefaultHandling,nil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502978"></a>

## completionHandler

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 217 · prototype

```
completionHandler(NSURLSessionAuthChallengeCancelAuthenticationChallenge,nil)
```

Реализация для этой записи пока не установлена.

<a id="sym-1502979"></a>

## FApplePlatformHttp::Init

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 235 · function

```
void FApplePlatformHttp::Init()
```

AST · строки 235–244

```
237 Ветка препроцессора — #if WITH_SSL
240   Вызывает FSslModule::Get()
```

<a id="sym-1502980"></a>

## FApplePlatformHttp::Shutdown

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 246 · function

```
void FApplePlatformHttp::Shutdown()
```

Передаёт управление ShutdownWithNSUrlSession без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 246–249

```
248 Вызывает ShutdownWithNSUrlSession()
```

<a id="sym-1502981"></a>

## FApplePlatformHttp::InitWithNSUrlSession

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 251 · function

```
void FApplePlatformHttp::InitWithNSUrlSession()
```

Текст тела в диапазоне Ctags · строки 251–289

```
253 Строка реализации — NSURLSessionConfiguration* Config = [NSURLSessionConfiguration defaultSessionConfiguration];
256 Строка реализации — Config.requestCachePolicy = NSURLRequestReloadIgnoringLocalCacheData;
258 Директива препроцессора — #if WITH_SSL
261 Строка реализации — FSslModule::Get();
263 Строка реализации — FApplePlatformHttpSessionDelegate* Delegate = [[FApplePlatformHttpSessionDelegate alloc] init];
265 Строка реализации — Session = [NSURLSession sessionWithConfiguration: Config delegate: Delegate delegateQueue: nil];
266 Директива препроцессора — #else
267 Строка реализации — Session = [NSURLSession sessionWithConfiguration: Config];
268 Директива препроцессора — #endif
270 Строка реализации — [Session retain];
272 Директива препроцессора — #if PLATFORM_IOS // won't work on Mac, tvOS and visionOS
273 Условие в исходнике — if (IsBackgroundRequestFeatureEnabled()) // can be disabled by cvar
275 Строка реализации — Config = [NSURLSessionConfiguration backgroundSessionConfigurationWithIdentifier:@"com.unrealengine.backgroundhttpsession"];
278 Строка реализации — Config.requestCachePolicy = NSURLRequestReloadIgnoringLocalCacheData;
280 Строка реализации — Config.discretionary = NO;
281 Строка реализации — Config.sessionSendsLaunchEvents = YES;
283 Строка реализации — FApplePlatformHttpBackgroundSessionDelegate* Delegate = [[FApplePlatformHttpBackgroundSessionDelegate alloc] init];
284 Строка реализации — BackgroundSession = [NSURLSession sessionWithConfiguration:Config delegate:Delegate delegateQueue:nil];
286 Строка реализации — [BackgroundSession retain];
288 Директива препроцессора — #endif // PLATFORM_IOS
```

<a id="sym-1502982"></a>

## FApplePlatformHttp::ShutdownWithNSUrlSession

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 291 · function

```
void FApplePlatformHttp::ShutdownWithNSUrlSession()
```

AST с фрагментами · строки 291–300

```
293 Фрагмент с неоднозначным синтаксисом — [Session invalidateAndCancel]
293 Операция — ;
294 Фрагмент с неоднозначным синтаксисом — [Session release]
294 Операция — ;
295 Записывает в Session значение nil
297 Фрагмент с неоднозначным синтаксисом — [BackgroundSession invalidateAndCancel]; [BackgroundSession release]
298 Операция — ;
299 Записывает в BackgroundSession значение nil
```

<a id="sym-1502983"></a>

## FApplePlatformHttp::CreatePlatformHttpManager

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 302 · function

```
FHttpManager * FApplePlatformHttp::CreatePlatformHttpManager()
```

AST · строки 302–305

```
304 Возвращает new FAppleHttpManager()
```

<a id="sym-1502984"></a>

## FApplePlatformHttp::ConstructRequest

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 307 · function

```
IHttpRequest * FApplePlatformHttp::ConstructRequest()
```

AST · строки 307–319

```
309 Если (Session == nil)
311   Вызывает InitWithNSUrlSession()
316 Объявляет — FAppleHttpRequest* Request = new FAppleHttpRequest(Session, BackgroundSession);
318 Возвращает Request
```

<a id="sym-1502985"></a>

## FApplePlatformHttp::IsBackgroundRequestFeatureEnabled

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 321 · function

```
bool FApplePlatformHttp::IsBackgroundRequestFeatureEnabled()
```

Возвращает результат CVarEnableBackgroundRequests.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–324

```
323 Возвращает CVarEnableBackgroundRequests.GetValueOnAnyThread()
```

<a id="sym-1502986"></a>

## FApplePlatformHttp::Add

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 326 · function

```
TSharedPtr<FAppleHttpRequest> & FApplePlatformHttp::Add(NSURLSessionTask * Task,const TSharedPtr<FAppleHttpRequest> & Request)
```

Границы Ctags · строки 326–331

```
328 Объявляет — FRWScopeLock ScopeLock(TaskRequestMapLock, FRWScopeLockType::SLT_Write);
330 Возвращает TaskRequestMap.Add(Task, CopyTemp(Request))
```

<a id="sym-1502987"></a>

## FApplePlatformHttp::Find

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 333 · function

```
bool FApplePlatformHttp::Find(NSURLSessionTask * Task,TSharedPtr<FAppleHttpRequest> & Request)
```

AST · строки 333–344

```
335 Объявляет — FRWScopeLock ScopeLock(TaskRequestMapLock, FRWScopeLockType::SLT_ReadOnly);
337 Если (TSharedPtr<FAppleHttpRequest>* Found = TaskRequestMap.Find(Task))
339   Записывает в Request значение *Found
340   Возвращает true
343 Возвращает false
```

<a id="sym-1502988"></a>

## FApplePlatformHttp::RemoveAndCopyValue

Source/Runtime/Online/HTTP/Private/Apple/ApplePlatformHttp.cpp, строка 346 · function

```
bool FApplePlatformHttp::RemoveAndCopyValue(NSURLSessionTask * Task,TSharedPtr<FAppleHttpRequest> & Request)
```

AST · строки 346–351

```
348 Объявляет — FRWScopeLock ScopeLock(TaskRequestMapLock, FRWScopeLockType::SLT_Write);
350 Возвращает TaskRequestMap.RemoveAndCopyValue(Task, Request)
```

<a id="sym-1502989"></a>

## SslCertVerify

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 54 · function

```
int SslCertVerify(int PreverifyOk,X509_STORE_CTX * Context)
```

AST · строки 54–76

```
56 Если (PreverifyOk == 1)
58   Объявляет — SSL* Handle = static_cast<SSL*>(X509_STORE_CTX_get_ex_data(Context, SSL_get_ex_data_X509_STORE_CTX_idx()));
59   Вызывает check(Handle)
61   Объявляет — SSL_CTX* SslContext = SSL_get_SSL_CTX(Handle);
62   Вызывает check(SslContext)
64   Объявляет — FCurlHttpRequest* Request = static_cast<FCurlHttpRequest*>(SSL_CTX_get_app_data(SslContext));
65   Вызывает check(Request)
67   Объявляет — const FString Domain = FPlatformHttp::GetUrlDomain(Request->GetURL());
69   Если (!FSslModule::Get().GetCertificateManager().VerifySslCertificates(Context, Domain))
71     Записывает в PreverifyOk значение 0
75 Возвращает PreverifyOk
```

<a id="sym-1502990"></a>

## sslctx_function

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 78 · function

```
CURLcode sslctx_function(CURL * curl,void * sslctx,void * parm)
```

AST · строки 78–93

```
80 Объявляет — SSL_CTX* Context = static_cast<SSL_CTX*>(sslctx);
81 Объявляет — const ISslCertificateManager& CertificateManager = FSslModule::Get().GetCertificateManager();
83 Вызывает CertificateManager.AddCertificatesToSslContext(Context)
84 Если (FCurlHttpManager::CurlRequestOptions.bVerifyPeer)
86   Объявляет — FCurlHttpRequest* Request = static_cast<FCurlHttpRequest*>(parm);
87   Вызывает SSL_CTX_set_verify(Context, SSL_CTX_get_verify_mode(Context), SslCertVerify)
88   Вызывает SSL_CTX_set_app_data(Context, Request)
92 Возвращает CURLE_OK
```

<a id="sym-1502991"></a>

## FCurlHttpRequest::FCurlHttpRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 96 · function

```
FCurlHttpRequest::FCurlHttpRequest()
```

AST · строки 96–128

```
97 Инициализирует — : EasyHandle(nullptr) , HeaderList(nullptr) , Verb(TEXT("GET")) , bCurlRequestCompleted(false) , bRedirected(false) , CurlAddToMultiResult(CURLM_OK) , CurlCompletionResult(CURLE_OK) , bAnyHttpActivity(false) , BytesSent(0) , TotalBytesSent(0) , TotalBytesRead(0) , LastReportedBytesRead(0) , LastReportedBytesSent(0) , LeastRecentlyCachedInfoMessageIndex(0)
112 Вызывает InfoMessageCache.AddDefaulted(NumberOfInfoMessagesToCache)
114 Если (!CVarHttpCurlDeferEasyHandleLifetime.GetValueOnAnyThread())
116   Вызывает checkf(FCurlHttpManager::IsInit(), TEXT("Curl request was created while the library is shutdown"))
117   Вызывает InitEasyHandle()
121 Объявляет — const TMap<FString, FString>& DefaultHeaders = FHttpModule::Get().GetDefaultHeaders();
122 Цикл — for (TMap<FString, FString>::TConstIterator It(DefaultHeaders); It; ++It)
124   Вызывает SetHeader(It.Key(), It.Value())
127 Записывает в bUsePlatformActivityTimeout значение false
```

<a id="sym-1502992"></a>

## FCurlHttpRequest::~FCurlHttpRequest

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 130 · function

```
FCurlHttpRequest::~FCurlHttpRequest()
```

AST · строки 130–136

```
132 Если (!CVarHttpCurlDeferEasyHandleLifetime.GetValueOnAnyThread())
134   Вызывает DestroyEasyHandle()
```

<a id="sym-1502993"></a>

## FCurlHttpRequest::InitEasyHandle

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 138 · function

```
bool FCurlHttpRequest::InitEasyHandle()
```

AST · строки 138–245

```
140 Вызывает check(!EasyHandle)
142 Записывает в EasyHandle значение curl_easy_init()
143 Если (!EasyHandle)
145   Вызывает UE_LOGF(LogHttp, Error, "%p: Failed to initialize curl easy handle", this)
146   Возвращает false
150 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_DEBUGDATA, this)
151 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_DEBUGFUNCTION, StaticDebugCallback)
152 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_VERBOSE, 1L)
154 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_BUFFERSIZE, FCurlHttpManager::CurlRequestOptions.BufferSize)
156 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_USE_SSL, CURLUSESSL_ALL)
163 Если (CVarHttpCurlAllowHTTP2.GetValueOnAnyThread())
165   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_2TLS)
167 Иначе
169   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_HTTP_VERSION, CURL_HTTP_VERSION_1_1)
173 Если (FCurlHttpManager::CurlRequestOptions.bVerifyPeer)
175   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SSL_VERIFYPEER, 1L)
177 Иначе
179   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SSL_VERIFYPEER, 0L)
183 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_FOLLOWLOCATION, 1L)
186 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_NOSIGNAL, 1L)
189 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_PRIVATE, this)
191 Объявляет — const FString& ProxyAddress = FHttpModule::Get().GetProxyAddress();
192 Если (!ProxyAddress.IsEmpty())
195   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_PROXY, TCHAR_TO_ANSI(*ProxyAddress))
198 Объявляет — const FString& HttpNoProxy = FHttpModule::Get().GetHttpNoProxy();
199 Если (!HttpNoProxy.IsEmpty())
201   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_NOPROXY, TCHAR_TO_ANSI(*HttpNoProxy))
204 Если (!CVarHttpReuseConnectionEnabled.GetValueOnAnyThread())
206   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_FORBID_REUSE, 1L)
209 Ветка препроцессора — #if PLATFORM_LINUX && !WITH_SSL
210   Объявляет — static const char* const CertBundlePath = []() -> const char* { static const char * KnownBundlePaths[] = { "/etc/pki/tls/certs/ca-bundle.crt", "/etc/ssl/certs/ca-certificates.crt", "/etc/ssl/ca-bundle.pem" }; for (const char* BundlePath : KnownBundlePaths) { FString FileName(BundlePath); UE_LOGF(LogHttp, Log, " Libcurl: checking if '%ls' exists", *FileName); if (FPaths::FileExists(FileName)) { return BundlePath; } } return nullptr; }();
233   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CAINFO, CertBundlePath)
236 Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SSLCERTTYPE, "PEM")
237 Ветка препроцессора — #if WITH_SSL
239   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_CAINFO, nullptr)
240   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SSL_CTX_FUNCTION, *sslctx_function)
241   Вызывает curl_easy_setopt(EasyHandle, CURLOPT_SSL_CTX_DATA, this)
244 Возвращает true
```

<a id="sym-1502994"></a>

## FCurlHttpRequest::InitEasyHandle::__anon004e5d910102

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 210 · function

```
const char * FCurlHttpRequest::InitEasyHandle::__anon004e5d910102()
```

Лямбда AST · строки 210–230

```
210 Захват лямбды — []
211 Объявляет — static const char * KnownBundlePaths[] = { "/etc/pki/tls/certs/ca-bundle.crt", "/etc/ssl/certs/ca-certificates.crt", "/etc/ssl/ca-bundle.pem" };
218 Перебор — for (const char* BundlePath : KnownBundlePaths)
220   Объявляет — FString FileName(BundlePath);
221   Вызывает UE_LOGF(LogHttp, Log, " Libcurl: checking if '%ls' exists", *FileName)
223   Если (FPaths::FileExists(FileName))
225     Возвращает BundlePath
229 Возвращает nullptr
```

<a id="sym-1502995"></a>

## FCurlHttpRequest::DestroyEasyHandle

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 247 · function

```
void FCurlHttpRequest::DestroyEasyHandle()
```

AST · строки 247–272

```
249 Если (FCurlHttpManager::IsInit())
251   Если (EasyHandle)
254     Вызывает curl_easy_cleanup(EasyHandle)
255     Записывает в EasyHandle значение nullptr
259   Если (HeaderList)
261     Вызывает curl_slist_free_all(HeaderList)
262     Записывает в HeaderList значение nullptr
265 Иначе
270   Вызывает UE_LOGF(LogHttp, Warning, "Curl library has already been shut down. Curl handles will be leaked. Flush all HTTP requests before shutting down the HTTP module to avoid this.")
```

<a id="sym-1502996"></a>

## FCurlHttpRequest::CombineHeaderKeyValue

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 274 · function

```
FString FCurlHttpRequest::CombineHeaderKeyValue(const FString & HeaderKey,const FString & HeaderValue)
```

AST · строки 274–284

```
276 Объявляет — FString Combined;
277 Объявляет — const TCHAR Separator[] = TEXT(": ");
278 Объявляет — constexpr const int32 SeparatorLength = UE_ARRAY_COUNT(Separator) - 1;
279 Вызывает Combined.Reserve(HeaderKey.Len() + SeparatorLength + HeaderValue.Len())
280 Вызывает Combined.Append(HeaderKey)
281 Вызывает Combined.AppendChars(Separator, SeparatorLength)
282 Вызывает Combined.Append(HeaderValue)
283 Возвращает Combined
```

<a id="sym-1502997"></a>

## FCurlHttpRequest::GetAllHeaders

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 286 · function

```
TArray<FString> FCurlHttpRequest::GetAllHeaders() const
```

AST · строки 286–295

```
288 Объявляет — TArray<FString> Result;
289 Вызывает Result.Reserve(RequestHeaders.Num())
290 Перебор — for (const TPair<FString, FString>& It : RequestHeaders)
292   Вызывает Result.Emplace(CombineHeaderKeyValue(It.Key, It.Value))
294 Возвращает Result
```

<a id="sym-1502998"></a>

## FCurlHttpRequest::GetContentType

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 297 · function

```
FString FCurlHttpRequest::GetContentType() const
```

AST · строки 297–300

```
299 Возвращает GetHeader(TEXT( "Content-Type" ))
```

<a id="sym-1502999"></a>

## FCurlHttpRequest::GetContentLength

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 302 · function

```
uint64 FCurlHttpRequest::GetContentLength() const
```

AST · строки 302–305

```
304 Возвращает RequestPayload.IsValid() ? RequestPayload->GetContentLength() : 0
```

<a id="sym-1503000"></a>

## FCurlHttpRequest::GetContent

Source/Runtime/Online/HTTP/Private/Curl/CurlHttp.cpp, строка 307 · function

```
const TArray<uint8> & FCurlHttpRequest::GetContent() const
```

Границы Ctags · строки 307–311

```
309 Объявляет — static const TArray<uint8> EmptyContent;
310 Возвращает RequestPayload.IsValid() ? RequestPayload->GetContent() : EmptyContent
```

