# Записи 1213001–1214000

[По модулям](README.md) · [Предыдущий том](symbols-1213.md) · [Следующий том](symbols-1215.md)

<a id="sym-1213001"></a>

## IPlatformHostCommunication::Shutdown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 43 · prototype

```
void IPlatformHostCommunication::Shutdown()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213002"></a>

## IPlatformHostCommunication::Available

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 50 · prototype

```
bool IPlatformHostCommunication::Available() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213003"></a>

## IPlatformHostCommunication::OpenConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 70 · prototype

```
IPlatformHostSocketPtr IPlatformHostCommunication::OpenConnection(uint32 ProtocolIndex,const FString & DebugName,uint32 Version=0,uint32 MinVersion=0)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213004"></a>

## IPlatformHostCommunication::CloseConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 76 · prototype

```
void IPlatformHostCommunication::CloseConnection(IPlatformHostSocketPtr Socket)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213005"></a>

## IPlatformHostCommunication::LaunchOnHost

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 84 · prototype

```
bool IPlatformHostCommunication::LaunchOnHost(const char * BinaryPath,const char * CmdLine=nullptr)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213006"></a>

## IPlatformHostCommunication::~IPlatformHostCommunication

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 89 · prototype

```
IPlatformHostCommunication::~IPlatformHostCommunication()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213007"></a>

## FGenericPlatformHostCommunication::Initialize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 100 · function

```
void FGenericPlatformHostCommunication::Initialize()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-1213008"></a>

## FGenericPlatformHostCommunication::Shutdown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 104 · function

```
void FGenericPlatformHostCommunication::Shutdown()
```

AST · строки 104–106

```
105 Пустое тело функции.
```

<a id="sym-1213009"></a>

## FGenericPlatformHostCommunication::Available

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 108 · function

```
bool FGenericPlatformHostCommunication::Available() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–111

```
110 Возвращает false
```

<a id="sym-1213010"></a>

## FGenericPlatformHostCommunication::OpenConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 113 · function

```
IPlatformHostSocketPtr FGenericPlatformHostCommunication::OpenConnection(uint32 ProtocolIndex,const FString & DebugName,uint32 Version=0,uint32 MinVersion=0)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 113–116

```
115 Возвращает nullptr
```

<a id="sym-1213011"></a>

## FGenericPlatformHostCommunication::CloseConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 118 · function

```
void FGenericPlatformHostCommunication::CloseConnection(IPlatformHostSocketPtr Socket)
```

AST · строки 118–120

```
119 Пустое тело функции.
```

<a id="sym-1213012"></a>

## FGenericPlatformHostCommunication::LaunchOnHost

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 122 · function

```
bool FGenericPlatformHostCommunication::LaunchOnHost(const char * BinaryPath,const char * CmdLine=nullptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-1213013"></a>

## FPlatformHostCommunicationAutoInit::FPlatformHostCommunicationAutoInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 135 · function

```
FPlatformHostCommunicationAutoInit::FPlatformHostCommunicationAutoInit()
```

Передаёт управление HostCommunication.Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает HostCommunication.Initialize()
```

<a id="sym-1213014"></a>

## FPlatformHostCommunicationAutoInit::~FPlatformHostCommunicationAutoInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 140 · function

```
FPlatformHostCommunicationAutoInit::~FPlatformHostCommunicationAutoInit()
```

Передаёт управление HostCommunication.Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает HostCommunication.Shutdown()
```

<a id="sym-1213015"></a>

## FPlatformHostCommunicationAutoInit::operator T&

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostCommunication.h, строка 145 · function

```
FPlatformHostCommunicationAutoInit::operator T&()
```

Границы Ctags · строки 145–148

```
147 Возвращает HostCommunication
```

<a id="sym-1213016"></a>

## IPlatformHostSocket::Send

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostSocket.h, строка 69 · prototype

```
EResultNet IPlatformHostSocket::Send(const void * Buffer,uint64 BytesToSend)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213017"></a>

## IPlatformHostSocket::Receive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostSocket.h, строка 78 · prototype

```
EResultNet IPlatformHostSocket::Receive(void * Buffer,uint64 BytesToReceive)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213018"></a>

## IPlatformHostSocket::Receive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostSocket.h, строка 89 · prototype

```
EResultNet IPlatformHostSocket::Receive(void * Buffer,uint64 BytesToReceive,uint64 & BytesReceived,EReceiveFlags ReadMode=EReceiveFlags::WaitAll)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213019"></a>

## IPlatformHostSocket::GetState

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostSocket.h, строка 94 · prototype

```
EConnectionState IPlatformHostSocket::GetState() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213020"></a>

## IPlatformHostSocket::~IPlatformHostSocket

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformHostSocket.h, строка 99 · prototype

```
IPlatformHostSocket::~IPlatformHostSocket()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213021"></a>

## FPtrInfo::FPtrInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 20 · function

```
FPtrInfo::FPtrInfo()
```

AST · строки 20–23

```
20 Инициализирует — : Size(0), Ptr(0)
23 Пустое тело функции.
```

<a id="sym-1213022"></a>

## FPtrInfo::FPtrInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 25 · function

```
FPtrInfo::FPtrInfo(void * NewPtr)
```

AST · строки 25–28

```
25 Инициализирует — : Size(0), Ptr((uint8*)NewPtr)
28 Пустое тело функции.
```

<a id="sym-1213023"></a>

## FGenericPlatformMallocCrash::FGenericPlatformMallocCrash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 56 · prototype

```
FGenericPlatformMallocCrash::FGenericPlatformMallocCrash(FMalloc * MainMalloc)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191087)

<a id="sym-1213024"></a>

## FGenericPlatformMallocCrash::~FGenericPlatformMallocCrash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 57 · prototype

```
FGenericPlatformMallocCrash::~FGenericPlatformMallocCrash()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191088)

<a id="sym-1213025"></a>

## FGenericPlatformMallocCrash::Get

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 60 · prototype

```
FGenericPlatformMallocCrash & FGenericPlatformMallocCrash::Get(FMalloc * MainMalloc=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191089)

Комментарий исходника

```
Creates a new instance.
```

<a id="sym-1213026"></a>

## FGenericPlatformMallocCrash::SetAsGMalloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 73 · prototype

```
void FGenericPlatformMallocCrash::SetAsGMalloc()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191090)

Комментарий исходника

```
Sets as GMalloc.
This method locks to the thread that crashed.
Any next calls to this method or GMalloc from other threads will dead-lock those threads,
but this is ok, because we are shutting down.
This also fixes a lot of potential issues of using dynamic allocation during crash dumping.

@warning
This is not super safe, may interfere with other allocations, ie. replacing vtable during running 
the code from the previous malloc will probably crash other threads.
```

<a id="sym-1213027"></a>

## FGenericPlatformMallocCrash::IsActive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 75 · prototype

```
bool FGenericPlatformMallocCrash::IsActive()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191091)

<a id="sym-1213028"></a>

## FGenericPlatformMallocCrash::Malloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 78 · prototype

```
void * FGenericPlatformMallocCrash::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191092)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1213029"></a>

## FGenericPlatformMallocCrash::Realloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 80 · prototype

```
void * FGenericPlatformMallocCrash::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191093)

<a id="sym-1213030"></a>

## FGenericPlatformMallocCrash::Free

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 82 · prototype

```
void FGenericPlatformMallocCrash::Free(void *)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191094)

<a id="sym-1213031"></a>

## FGenericPlatformMallocCrash::GetAllocationSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 84 · prototype

```
bool FGenericPlatformMallocCrash::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191100)

<a id="sym-1213032"></a>

## FGenericPlatformMallocCrash::IsInternallyThreadSafe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 86 · function

```
bool FGenericPlatformMallocCrash::IsInternallyThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–89

```
88 Возвращает true
```

<a id="sym-1213033"></a>

## FGenericPlatformMallocCrash::ValidateHeap

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 91 · function

```
bool FGenericPlatformMallocCrash::ValidateHeap()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–95

```
94 Возвращает true
```

<a id="sym-1213034"></a>

## FGenericPlatformMallocCrash::GetDescriptiveName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 97 · function

```
const TCHAR * FGenericPlatformMallocCrash::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами  "MallocCrash" . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает TEXT( "MallocCrash" )
```

<a id="sym-1213035"></a>

## FGenericPlatformMallocCrash::PrintPoolsUsage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 102 · prototype

```
void FGenericPlatformMallocCrash::PrintPoolsUsage()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191095)

<a id="sym-1213036"></a>

## FGenericPlatformMallocCrash::CheckThreadForAllocation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 106 · prototype

```
bool FGenericPlatformMallocCrash::CheckThreadForAllocation() const
```

Комментарий исходника

```
Whether it is safe to call crash malloc's methods.
```

<a id="sym-1213037"></a>

## FGenericPlatformMallocCrash::CheckThreadForFree

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 107 · prototype

```
bool FGenericPlatformMallocCrash::CheckThreadForFree() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191097)

<a id="sym-1213038"></a>

## FGenericPlatformMallocCrash::IsPtrInLargePool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 109 · prototype

```
bool FGenericPlatformMallocCrash::IsPtrInLargePool(void * Ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1213039"></a>

## FGenericPlatformMallocCrash::IsPtrInSmallPool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 110 · prototype

```
bool FGenericPlatformMallocCrash::IsPtrInSmallPool(void * Ptr) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191099)

<a id="sym-1213040"></a>

## FGenericPlatformMallocCrash::GetPoolDesc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 112 · prototype

```
const FPoolDesc & FGenericPlatformMallocCrash::GetPoolDesc(uint32 Index) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191079)

<a id="sym-1213041"></a>

## FGenericPlatformMallocCrash::CalculateSmallPoolTotalSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 113 · prototype

```
uint32 FGenericPlatformMallocCrash::CalculateSmallPoolTotalSize() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191101)

<a id="sym-1213042"></a>

## FGenericPlatformMallocCrash::CalculateBookkeepingPoolTotalSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 114 · prototype

```
uint32 FGenericPlatformMallocCrash::CalculateBookkeepingPoolTotalSize() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191102)

<a id="sym-1213043"></a>

## FGenericPlatformMallocCrash::InitializeSmallPools

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 116 · prototype

```
void FGenericPlatformMallocCrash::InitializeSmallPools()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191103)

<a id="sym-1213044"></a>

## FGenericPlatformMallocCrash::ChoosePoolForSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 119 · prototype

```
FMallocCrashPool * FGenericPlatformMallocCrash::ChoosePoolForSize(uint32 AllocationSize) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191104)

Комментарий исходника

```
Choose a pool to make a new allocation from of the given size - may use a larger pool than necessary if small pools are exhausted.
```

<a id="sym-1213045"></a>

## FGenericPlatformMallocCrash::FindPoolForAlloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 121 · prototype

```
FMallocCrashPool * FGenericPlatformMallocCrash::FindPoolForAlloc(void * Ptr) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191105)

Комментарий исходника

```
Find the pool that an allocation was made from if any.
```

<a id="sym-1213046"></a>

## FGenericPlatformMallocCrash::AllocateFromBookkeeping

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 122 · prototype

```
uint8 * FGenericPlatformMallocCrash::AllocateFromBookkeeping(uint32 AllocationSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191108)

<a id="sym-1213047"></a>

## FGenericPlatformMallocCrash::AllocateFromSmallPool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 123 · prototype

```
uint8 * FGenericPlatformMallocCrash::AllocateFromSmallPool(uint32 AllocationSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191107)

<a id="sym-1213048"></a>

## FGenericPlatformMallocCrash::GetAllocationSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 125 · prototype

```
uint64 FGenericPlatformMallocCrash::GetAllocationSize(void * Original)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191109)

<a id="sym-1213049"></a>

## FGenericPlatformMallocCrash::SafePageSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 130 · prototype

```
uint32 FGenericPlatformMallocCrash::SafePageSize()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191110)

Комментарий исходника

```
@return page size, if page size is not initialized, returns 64k.
```

<a id="sym-1213050"></a>

## FGenericPlatformMallocCrash::TSAN_ATOMIC

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 137 · prototype

```
FGenericPlatformMallocCrash::TSAN_ATOMIC(int32)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
The id of the thread that crashed.
```

<a id="sym-1213051"></a>

## FGenericStackBasedMallocCrash::FGenericStackBasedMallocCrash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 169 · prototype

```
FGenericStackBasedMallocCrash::FGenericStackBasedMallocCrash(FMalloc * MainMalloc)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191111)

<a id="sym-1213052"></a>

## FGenericStackBasedMallocCrash::~FGenericStackBasedMallocCrash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 170 · prototype

```
FGenericStackBasedMallocCrash::~FGenericStackBasedMallocCrash()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191112)

<a id="sym-1213053"></a>

## FGenericStackBasedMallocCrash::Get

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 173 · prototype

```
FGenericStackBasedMallocCrash & FGenericStackBasedMallocCrash::Get(FMalloc * MainMalloc=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191113)

Комментарий исходника

```
Creates a new instance.
```

<a id="sym-1213054"></a>

## FGenericStackBasedMallocCrash::SetAsGMalloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 175 · prototype

```
void FGenericStackBasedMallocCrash::SetAsGMalloc()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191114)

<a id="sym-1213055"></a>

## FGenericStackBasedMallocCrash::IsActive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 177 · prototype

```
bool FGenericStackBasedMallocCrash::IsActive()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191115)

<a id="sym-1213056"></a>

## FGenericStackBasedMallocCrash::Malloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 179 · prototype

```
void * FGenericStackBasedMallocCrash::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191116)

<a id="sym-1213057"></a>

## FGenericStackBasedMallocCrash::Realloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 181 · prototype

```
void * FGenericStackBasedMallocCrash::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191117)

<a id="sym-1213058"></a>

## FGenericStackBasedMallocCrash::Free

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 183 · prototype

```
void FGenericStackBasedMallocCrash::Free(void *)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191118)

<a id="sym-1213059"></a>

## FGenericStackBasedMallocCrash::GetDescriptiveName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMallocCrash.h, строка 185 · function

```
const TCHAR * FGenericStackBasedMallocCrash::GetDescriptiveName()
```

Возвращает результат TEXT с аргументами "FGenericStackBasedMallocCrash". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает TEXT("FGenericStackBasedMallocCrash")
```

<a id="sym-1213060"></a>

## FGenericPlatformMath::LoadHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 35 · function

```
float FGenericPlatformMath::LoadHalf(const uint16 * Ptr)
```

AST · строки 35–62

```
37 Объявляет — uint16 FP16 = *Ptr;
38 Объявляет — constexpr uint32 shifted_exp = 0x7c00 << 13;
39 Объявляет — union FP32T { uint32 u; float f; } FP32 = {}, magic = { 113 << 23 };
45 Записывает в FP32.u значение (FP16 & 0x7fff) << 13
46 Объявляет — uint32 exp = shifted_exp & FP32.u;
47 Обновляет FP32.u операцией += с uint32(127 - 15) << 23
50 Если (exp == shifted_exp)
52   Обновляет FP32.u операцией += с uint32(128 - 16) << 23
54 Иначе
54   Если (exp == 0)
56     Обновляет FP32.u операцией += с 1 << 23
57     Обновляет FP32.f операцией -= с magic.f
60 Обновляет FP32.u операцией |= с (FP16 & 0x8000) << 16
61 Возвращает FP32.f
```

<a id="sym-1213061"></a>

## FGenericPlatformMath::StoreHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 69 · function

```
void FGenericPlatformMath::StoreHalf(uint16 * Ptr,float Value)
```

AST · строки 69–124

```
71 Объявляет — union FP32T { uint32 u; float f; } FP32 = {};
76 Объявляет — uint16 FP16 = {};
78 Записывает в FP32.f значение Value
80 Объявляет — constexpr FP32T f32infty = { uint32(255 << 23) };
81 Объявляет — constexpr FP32T f16max = { uint32(127 + 16) << 23 };
82 Объявляет — constexpr FP32T denorm_magic = { (uint32(127 - 15) + uint32(23 - 10) + 1) << 23 };
83 Объявляет — constexpr uint32 sign_mask = 0x80000000u;
85 Объявляет — uint32 sign = FP32.u & sign_mask;
86 Обновляет FP32.u операцией ^= с sign
93 Если (FP32.u >= f16max.u)
95   Записывает в FP16 значение (FP32.u > f32infty.u) ? 0x7e00 : 0x7c00
97 Иначе
99   Если (FP32.u < uint32(113 << 23))
104     Обновляет FP32.f операцией += с denorm_magic.f
107     Записывает в FP16 значение uint16(FP32.u - denorm_magic.u)
109   Иначе
111     Объявляет — uint32 mant_odd = (FP32.u >> 13) & 1;
114     Обновляет FP32.u операцией += с (uint32(15 - 127) << 23) + 0xfff
116     Обновляет FP32.u операцией += с mant_odd
118     Записывает в FP16 значение uint16(FP32.u >> 13)
122 Обновляет FP16 операцией |= с sign >> 16
123 Записывает в *Ptr значение FP16
```

<a id="sym-1213062"></a>

## FGenericPlatformMath::VectorLoadHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 126 · function

```
void FGenericPlatformMath::VectorLoadHalf(float * RESTRICT Dst,const uint16 * RESTRICT Src)
```

AST · строки 126–132

```
128 Записывает в Dst[0] значение LoadHalf(&Src[0])
129 Записывает в Dst[1] значение LoadHalf(&Src[1])
130 Записывает в Dst[2] значение LoadHalf(&Src[2])
131 Записывает в Dst[3] значение LoadHalf(&Src[3])
```

<a id="sym-1213063"></a>

## FGenericPlatformMath::VectorStoreHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 134 · function

```
void FGenericPlatformMath::VectorStoreHalf(uint16 * RESTRICT Dst,const float * RESTRICT Src)
```

Границы Ctags · строки 134–140

```
136 Вызывает StoreHalf(&Dst[0], Src[0])
137 Вызывает StoreHalf(&Dst[1], Src[1])
138 Вызывает StoreHalf(&Dst[2], Src[2])
139 Вызывает StoreHalf(&Dst[3], Src[3])
```

<a id="sym-1213064"></a>

## FGenericPlatformMath::WideVectorLoadHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 142 · function

```
void FGenericPlatformMath::WideVectorLoadHalf(float * RESTRICT Dst,const uint16 * RESTRICT Src)
```

AST · строки 142–146

```
144 Вызывает VectorLoadHalf(Dst, Src)
145 Вызывает VectorLoadHalf(Dst + 4, Src + 4)
```

<a id="sym-1213065"></a>

## FGenericPlatformMath::WideVectorStoreHalf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 148 · function

```
void FGenericPlatformMath::WideVectorStoreHalf(uint16 * RESTRICT Dst,const float * RESTRICT Src)
```

Границы Ctags · строки 148–152

```
150 Вызывает VectorStoreHalf(Dst, Src)
151 Вызывает VectorStoreHalf(Dst + 4, Src + 4)
```

<a id="sym-1213066"></a>

## FGenericPlatformMath::AsUInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 159 · function

```
uint32 FGenericPlatformMath::AsUInt(float F)
```

AST · строки 159–165

```
161 Объявляет — uint32 U{};
162 Операция — static_assert(sizeof(F) == sizeof(U), "The float and uint sizes must be equal");
163 Вызывает ::memcpy(&U, &F, sizeof(F))
164 Возвращает U
```

<a id="sym-1213067"></a>

## FGenericPlatformMath::AsUInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 172 · function

```
uint64 FGenericPlatformMath::AsUInt(double D)
```

AST · строки 172–178

```
174 Объявляет — uint64 U{};
175 Операция — static_assert(sizeof(D) == sizeof(U), "The float and uint sizes must be equal");
176 Вызывает ::memcpy(&U, &D, sizeof(D))
177 Возвращает U
```

<a id="sym-1213068"></a>

## FGenericPlatformMath::AsFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 185 · function

```
float FGenericPlatformMath::AsFloat(uint32 U)
```

AST · строки 185–191

```
187 Объявляет — float F{};
188 Операция — static_assert(sizeof(F) == sizeof(U), "The float and uint32 sizes must be equal");
189 Вызывает ::memcpy(&F, &U, sizeof(U))
190 Возвращает F
```

<a id="sym-1213069"></a>

## FGenericPlatformMath::AsFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 198 · function

```
double FGenericPlatformMath::AsFloat(uint64 U)
```

AST · строки 198–204

```
200 Объявляет — double F{};
201 Операция — static_assert(sizeof(F) == sizeof(U), "The double and uint64 sizes must be equal");
202 Вызывает ::memcpy(&F, &U, sizeof(F))
203 Возвращает F
```

<a id="sym-1213070"></a>

## FGenericPlatformMath::TruncToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 212 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::TruncToInt32(float F)
```

AST · строки 212–215

```
214 Возвращает (int32)F
```

<a id="sym-1213071"></a>

## FGenericPlatformMath::TruncToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 216 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::TruncToInt32(double F)
```

AST · строки 216–219

```
218 Возвращает (int32)F
```

<a id="sym-1213072"></a>

## FGenericPlatformMath::TruncToInt64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 220 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::TruncToInt64(double F)
```

AST · строки 220–223

```
222 Возвращает (int64)F
```

<a id="sym-1213073"></a>

## FGenericPlatformMath::TruncToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 225 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::TruncToInt(float F)
```

Возвращает результат TruncToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает TruncToInt32(F)
```

<a id="sym-1213074"></a>

## FGenericPlatformMath::TruncToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 226 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::TruncToInt(double F)
```

Возвращает результат TruncToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TruncToInt64(F)
```

<a id="sym-1213075"></a>

## FGenericPlatformMath::TruncToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 233 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::TruncToFloat(float F)
```

Возвращает результат truncf с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает truncf(F)
```

<a id="sym-1213076"></a>

## FGenericPlatformMath::TruncToDouble

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 243 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::TruncToDouble(double F)
```

Возвращает результат trunc с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает trunc(F)
```

<a id="sym-1213077"></a>

## FGenericPlatformMath::TruncToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 248 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::TruncToFloat(double F)
```

Возвращает результат TruncToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает TruncToDouble(F)
```

<a id="sym-1213078"></a>

## FGenericPlatformMath::FloorToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 258 · function

```
int32 FGenericPlatformMath::FloorToInt32(float F)
```

AST · строки 258–263

```
260 Объявляет — int32 I = TruncToInt32(F);
261 Обновляет I операцией -= с ((float)I > F)
262 Возвращает I
```

<a id="sym-1213079"></a>

## FGenericPlatformMath::FloorToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 264 · function

```
int32 FGenericPlatformMath::FloorToInt32(double F)
```

AST · строки 264–269

```
266 Объявляет — int32 I = TruncToInt32(F);
267 Обновляет I операцией -= с ((double)I > F)
268 Возвращает I
```

<a id="sym-1213080"></a>

## FGenericPlatformMath::FloorToInt64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 270 · function

```
int64 FGenericPlatformMath::FloorToInt64(double F)
```

AST · строки 270–275

```
272 Объявляет — int64 I = TruncToInt64(F);
273 Обновляет I операцией -= с ((double)I > F)
274 Возвращает I
```

<a id="sym-1213081"></a>

## FGenericPlatformMath::FloorToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 277 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::FloorToInt(float F)
```

Возвращает результат FloorToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–277

```
277 Возвращает FloorToInt32(F)
```

<a id="sym-1213082"></a>

## FGenericPlatformMath::FloorToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 278 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::FloorToInt(double F)
```

Возвращает результат FloorToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает FloorToInt64(F)
```

<a id="sym-1213083"></a>

## FGenericPlatformMath::FloorToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 286 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::FloorToFloat(float F)
```

Возвращает результат floorf с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает floorf(F)
```

<a id="sym-1213084"></a>

## FGenericPlatformMath::FloorToDouble

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 296 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::FloorToDouble(double F)
```

Возвращает результат floor с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает floor(F)
```

<a id="sym-1213085"></a>

## FGenericPlatformMath::FloorToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 301 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::FloorToFloat(double F)
```

Возвращает результат FloorToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает FloorToDouble(F)
```

<a id="sym-1213086"></a>

## FGenericPlatformMath::RoundToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 311 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::RoundToInt32(float F)
```

Возвращает результат FloorToInt32 с аргументами F + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает FloorToInt32(F + 0.5f)
```

<a id="sym-1213087"></a>

## FGenericPlatformMath::RoundToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 315 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::RoundToInt32(double F)
```

Возвращает результат FloorToInt32 с аргументами F + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает FloorToInt32(F + 0.5)
```

<a id="sym-1213088"></a>

## FGenericPlatformMath::RoundToInt64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 319 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::RoundToInt64(double F)
```

Возвращает результат FloorToInt64 с аргументами F + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает FloorToInt64(F + 0.5)
```

<a id="sym-1213089"></a>

## FGenericPlatformMath::RoundToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 324 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::RoundToInt(float F)
```

Возвращает результат RoundToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–324

```
324 Возвращает RoundToInt32(F)
```

<a id="sym-1213090"></a>

## FGenericPlatformMath::RoundToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 325 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::RoundToInt(double F)
```

Возвращает результат RoundToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–325

```
325 Возвращает RoundToInt64(F)
```

<a id="sym-1213091"></a>

## FGenericPlatformMath::RoundToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 332 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::RoundToFloat(float F)
```

Возвращает результат FloorToFloat с аргументами F + 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает FloorToFloat(F + 0.5f)
```

<a id="sym-1213092"></a>

## FGenericPlatformMath::RoundToDouble

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 342 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::RoundToDouble(double F)
```

Возвращает результат FloorToDouble с аргументами F + 0.5. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает FloorToDouble(F + 0.5)
```

<a id="sym-1213093"></a>

## FGenericPlatformMath::RoundToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 347 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::RoundToFloat(double F)
```

Возвращает результат RoundToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает RoundToDouble(F)
```

<a id="sym-1213094"></a>

## FGenericPlatformMath::CeilToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 357 · function

```
int32 FGenericPlatformMath::CeilToInt32(float F)
```

AST · строки 357–362

```
359 Объявляет — int32 I = TruncToInt32(F);
360 Обновляет I операцией += с ((float)I < F)
361 Возвращает I
```

<a id="sym-1213095"></a>

## FGenericPlatformMath::CeilToInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 363 · function

```
int32 FGenericPlatformMath::CeilToInt32(double F)
```

AST · строки 363–368

```
365 Объявляет — int32 I = TruncToInt32(F);
366 Обновляет I операцией += с ((double)I < F)
367 Возвращает I
```

<a id="sym-1213096"></a>

## FGenericPlatformMath::CeilToInt64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 369 · function

```
int64 FGenericPlatformMath::CeilToInt64(double F)
```

AST · строки 369–374

```
371 Объявляет — int64 I = TruncToInt64(F);
372 Обновляет I операцией += с ((double)I < F)
373 Возвращает I
```

<a id="sym-1213097"></a>

## FGenericPlatformMath::CeilToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 376 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::CeilToInt(float F)
```

Возвращает результат CeilToInt32 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–376

```
376 Возвращает CeilToInt32(F)
```

<a id="sym-1213098"></a>

## FGenericPlatformMath::CeilToInt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 377 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformMath::CeilToInt(double F)
```

Возвращает результат CeilToInt64 с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–377

```
377 Возвращает CeilToInt64(F)
```

<a id="sym-1213099"></a>

## FGenericPlatformMath::CeilToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 384 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::CeilToFloat(float F)
```

Возвращает результат ceilf с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает ceilf(F)
```

<a id="sym-1213100"></a>

## FGenericPlatformMath::CeilToDouble

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 394 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::CeilToDouble(double F)
```

Возвращает результат ceil с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает ceil(F)
```

<a id="sym-1213101"></a>

## FGenericPlatformMath::CeilToFloat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 399 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::CeilToFloat(double F)
```

Возвращает результат CeilToDouble с аргументами F. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает CeilToDouble(F)
```

<a id="sym-1213102"></a>

## FGenericPlatformMath::RoundToNearestTiesToEven

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 410 · function

```
int64 FGenericPlatformMath::RoundToNearestTiesToEven(double F)
```

AST · строки 410–428

```
412 Ветка препроцессора — #if PLATFORM_HAS_FENV_H == 0
413   Вызывает ensureAlwaysMsgf(FLT_ROUNDS == 1, TEXT("Platform does not support FE_TONEAREST for double to int64."))
414   Объявляет — int64 result = llrint(F);
415   Ветка препроцессора — #else
416     Объявляет — int PreviousRoundingMode = fegetround();
417     Если (PreviousRoundingMode != FE_TONEAREST)
419       Вызывает fesetround(FE_TONEAREST)
421     Объявляет — int64 result = llrint(F);
422     Если (PreviousRoundingMode != FE_TONEAREST)
424       Вызывает fesetround(PreviousRoundingMode)
427 Возвращает result
```

<a id="sym-1213103"></a>

## FGenericPlatformMath::Fractional

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 435 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Fractional(float Value)
```

AST · строки 435–438

```
437 Возвращает Value - TruncToFloat(Value)
```

<a id="sym-1213104"></a>

## FGenericPlatformMath::Fractional

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 440 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Fractional(double Value)
```

AST · строки 440–443

```
442 Возвращает Value - TruncToDouble(Value)
```

<a id="sym-1213105"></a>

## FGenericPlatformMath::Frac

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 450 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Frac(float Value)
```

AST · строки 450–453

```
452 Возвращает Value - FloorToFloat(Value)
```

<a id="sym-1213106"></a>

## FGenericPlatformMath::Frac

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 456 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Frac(double Value)
```

AST · строки 456–459

```
458 Возвращает Value - FloorToDouble(Value)
```

<a id="sym-1213107"></a>

## FGenericPlatformMath::Modf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 467 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Modf(const float InValue,float * OutIntPart)
```

Возвращает результат modff с аргументами InValue, OutIntPart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает modff(InValue, OutIntPart)
```

<a id="sym-1213108"></a>

## FGenericPlatformMath::Modf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 478 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Modf(const double InValue,double * OutIntPart)
```

Возвращает результат modf с аргументами InValue, OutIntPart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 478–481

```
480 Возвращает modf(InValue, OutIntPart)
```

<a id="sym-1213109"></a>

## FGenericPlatformMath::Exp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 485 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Exp(volatile float Value)
```

Возвращает результат expf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–485

```
485 Возвращает expf(Value)
```

<a id="sym-1213110"></a>

## FGenericPlatformMath::Exp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 487 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Exp(float Value)
```

Возвращает результат expf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–487

```
487 Возвращает expf(Value)
```

<a id="sym-1213111"></a>

## FGenericPlatformMath::Exp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 489 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Exp(double Value)
```

Возвращает результат exp с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–489

```
489 Возвращает exp(Value)
```

<a id="sym-1213112"></a>

## FGenericPlatformMath::Exp2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 492 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Exp2(float Value)
```

Возвращает результат powf с аргументами 2.f, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–492

```
492 Возвращает powf(2.f, Value)
```

<a id="sym-1213113"></a>

## FGenericPlatformMath::Exp2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 493 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Exp2(double Value)
```

Возвращает результат pow с аргументами 2.0, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–493

```
493 Возвращает pow(2.0, Value)
```

<a id="sym-1213114"></a>

## FGenericPlatformMath::Loge

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 495 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Loge(float Value)
```

Возвращает результат logf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–495

```
495 Возвращает logf(Value)
```

<a id="sym-1213115"></a>

## FGenericPlatformMath::Loge

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 496 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Loge(double Value)
```

Возвращает результат log с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–496

```
496 Возвращает log(Value)
```

<a id="sym-1213116"></a>

## FGenericPlatformMath::LogX

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 498 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::LogX(float Base,float Value)
```

AST · строки 498–498

```
498 Возвращает Loge(Value) / Loge(Base)
```

<a id="sym-1213117"></a>

## FGenericPlatformMath::LogX

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 499 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::LogX(double Base,double Value)
```

AST · строки 499–499

```
499 Возвращает Loge(Value) / Loge(Base)
```

<a id="sym-1213118"></a>

## FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 500 · prototype

```
FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(LogX)
```

[Одноимённые определения макроса](macros.md#macro-1740)

<a id="sym-1213119"></a>

## FGenericPlatformMath::Log2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 503 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Log2(float Value)
```

AST · строки 503–503

```
503 Возвращает Loge(Value) * 1.4426950f
```

<a id="sym-1213120"></a>

## FGenericPlatformMath::Log2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 505 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Log2(double Value)
```

AST · строки 505–505

```
505 Возвращает Loge(Value) * 1.442695040888963387
```

<a id="sym-1213121"></a>

## FGenericPlatformMath::Fmod

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 517 · prototype

```
FORCENOINLINE float FGenericPlatformMath::Fmod(float X,float Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1213122"></a>

## FGenericPlatformMath::Fmod

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 518 · prototype

```
FORCENOINLINE double FGenericPlatformMath::Fmod(double X,double Y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1213123"></a>

## FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 519 · prototype

```
FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(Fmod)
```

[Одноимённые определения макроса](macros.md#macro-1740)

<a id="sym-1213124"></a>

## FGenericPlatformMath::Sin

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 521 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Sin(float Value)
```

Возвращает результат sinf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–521

```
521 Возвращает sinf(Value)
```

<a id="sym-1213125"></a>

## FGenericPlatformMath::Sin

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 522 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Sin(double Value)
```

Возвращает результат sin с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–522

```
522 Возвращает sin(Value)
```

<a id="sym-1213126"></a>

## FGenericPlatformMath::Asin

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 524 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Asin(float Value)
```

AST · строки 524–524

```
524 Возвращает asinf( (Value<-1.f) ? -1.f : ((Value<1.f) ? Value : 1.f) )
```

<a id="sym-1213127"></a>

## FGenericPlatformMath::Asin

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 525 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Asin(double Value)
```

AST · строки 525–525

```
525 Возвращает asin( (Value<-1.0) ? -1.0 : ((Value<1.0) ? Value : 1.0) )
```

<a id="sym-1213128"></a>

## FGenericPlatformMath::Sinh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 527 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Sinh(float Value)
```

Возвращает результат sinhf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–527

```
527 Возвращает sinhf(Value)
```

<a id="sym-1213129"></a>

## FGenericPlatformMath::Sinh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 528 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Sinh(double Value)
```

Возвращает результат sinh с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–528

```
528 Возвращает sinh(Value)
```

<a id="sym-1213130"></a>

## FGenericPlatformMath::Cos

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 530 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Cos(float Value)
```

Возвращает результат cosf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает cosf(Value)
```

<a id="sym-1213131"></a>

## FGenericPlatformMath::Cos

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 531 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Cos(double Value)
```

Возвращает результат cos с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–531

```
531 Возвращает cos(Value)
```

<a id="sym-1213132"></a>

## FGenericPlatformMath::Acos

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 533 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Acos(float Value)
```

AST · строки 533–533

```
533 Возвращает acosf( (Value<-1.f) ? -1.f : ((Value<1.f) ? Value : 1.f) )
```

<a id="sym-1213133"></a>

## FGenericPlatformMath::Acos

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 534 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Acos(double Value)
```

AST · строки 534–534

```
534 Возвращает acos( (Value<-1.0) ? -1.0 : ((Value<1.0) ? Value : 1.0) )
```

<a id="sym-1213134"></a>

## FGenericPlatformMath::Cosh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 536 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Cosh(float Value)
```

Возвращает результат coshf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает coshf(Value)
```

<a id="sym-1213135"></a>

## FGenericPlatformMath::Cosh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 537 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Cosh(double Value)
```

Возвращает результат cosh с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 537–537

```
537 Возвращает cosh(Value)
```

<a id="sym-1213136"></a>

## FGenericPlatformMath::Tan

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 539 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Tan(float Value)
```

Возвращает результат tanf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 539–539

```
539 Возвращает tanf(Value)
```

<a id="sym-1213137"></a>

## FGenericPlatformMath::Tan

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 540 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Tan(double Value)
```

Возвращает результат tan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–540

```
540 Возвращает tan(Value)
```

<a id="sym-1213138"></a>

## FGenericPlatformMath::Atan

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 542 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Atan(float Value)
```

Возвращает результат atanf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 542–542

```
542 Возвращает atanf(Value)
```

<a id="sym-1213139"></a>

## FGenericPlatformMath::Atan

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 543 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Atan(double Value)
```

Возвращает результат atan с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–543

```
543 Возвращает atan(Value)
```

<a id="sym-1213140"></a>

## FGenericPlatformMath::Tanh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 545 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Tanh(float Value)
```

Возвращает результат tanhf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 545–545

```
545 Возвращает tanhf(Value)
```

<a id="sym-1213141"></a>

## FGenericPlatformMath::Tanh

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 546 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Tanh(double Value)
```

Возвращает результат tanh с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–546

```
546 Возвращает tanh(Value)
```

<a id="sym-1213142"></a>

## FGenericPlatformMath::Atan2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 548 · prototype

```
float FGenericPlatformMath::Atan2(float Y,float X)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191133)

<a id="sym-1213143"></a>

## FGenericPlatformMath::Atan2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 549 · prototype

```
double FGenericPlatformMath::Atan2(double Y,double X)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191134)

<a id="sym-1213144"></a>

## FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 550 · prototype

```
FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(Atan2)
```

[Одноимённые определения макроса](macros.md#macro-1740)

<a id="sym-1213145"></a>

## FGenericPlatformMath::Sqrt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 552 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Sqrt(float Value)
```

Возвращает результат sqrtf с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 552–552

```
552 Возвращает sqrtf(Value)
```

<a id="sym-1213146"></a>

## FGenericPlatformMath::Sqrt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 553 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Sqrt(double Value)
```

Возвращает результат sqrt с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 553–553

```
553 Возвращает sqrt(Value)
```

<a id="sym-1213147"></a>

## FGenericPlatformMath::Pow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 555 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Pow(float A,float B)
```

Возвращает результат powf с аргументами A,B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–555

```
555 Возвращает powf(A,B)
```

<a id="sym-1213148"></a>

## FGenericPlatformMath::Pow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 556 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Pow(double A,double B)
```

Возвращает результат pow с аргументами A,B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–556

```
556 Возвращает pow(A,B)
```

<a id="sym-1213149"></a>

## FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 557 · prototype

```
FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(Pow)
```

[Одноимённые определения макроса](macros.md#macro-1740)

<a id="sym-1213150"></a>

## FGenericPlatformMath::InvSqrt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 560 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::InvSqrt(float F)
```

AST · строки 560–560

```
560 Возвращает 1.0f / sqrtf( F )
```

<a id="sym-1213151"></a>

## FGenericPlatformMath::InvSqrt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 561 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::InvSqrt(double F)
```

AST · строки 561–561

```
561 Возвращает 1.0 / sqrt( F )
```

<a id="sym-1213152"></a>

## FGenericPlatformMath::InvSqrtEst

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 564 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::InvSqrtEst(float F)
```

Возвращает результат InvSqrt с аргументами  F . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает InvSqrt( F )
```

<a id="sym-1213153"></a>

## FGenericPlatformMath::InvSqrtEst

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 565 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::InvSqrtEst(double F)
```

Возвращает результат InvSqrt с аргументами  F . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–565

```
565 Возвращает InvSqrt( F )
```

<a id="sym-1213154"></a>

## FGenericPlatformMath::CopySign

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 568 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::CopySign(float X,float Y)
```

Возвращает результат copysignf с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает copysignf(X, Y)
```

<a id="sym-1213155"></a>

## FGenericPlatformMath::CopySign

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 569 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::CopySign(double X,double Y)
```

Возвращает результат copysign с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–569

```
569 Возвращает copysign(X, Y)
```

<a id="sym-1213156"></a>

## FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 570 · prototype

```
FGenericPlatformMath::RESOLVE_FLOAT_AMBIGUITY_2_ARGS(CopySign)
```

[Одноимённые определения макроса](macros.md#macro-1740)

Комментарий исходника

```
Composes a floating-point value with the magnitude of X and the sign of Y.
```

<a id="sym-1213157"></a>

## FGenericPlatformMath::IsNaN

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 573 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsNaN(float A)
```

AST · строки 573–576

```
575 Возвращает (BitCast<uint32>(A) & 0x7FFFFFFFU) > 0x7F800000U
```

<a id="sym-1213158"></a>

## FGenericPlatformMath::IsNaN

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 577 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsNaN(double A)
```

AST · строки 577–580

```
579 Возвращает (BitCast<uint64>(A) & 0x7FFFFFFFFFFFFFFFULL) > 0x7FF0000000000000ULL
```

<a id="sym-1213159"></a>

## FGenericPlatformMath::IsFinite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 583 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsFinite(float A)
```

AST · строки 583–586

```
585 Возвращает (BitCast<uint32>(A) & 0x7F800000U) != 0x7F800000U
```

<a id="sym-1213160"></a>

## FGenericPlatformMath::IsFinite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 587 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsFinite(double A)
```

AST · строки 587–590

```
589 Возвращает (BitCast<uint64>(A) & 0x7FF0000000000000ULL) != 0x7FF0000000000000ULL
```

<a id="sym-1213161"></a>

## FGenericPlatformMath::IsNegativeOrNegativeZero

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 592 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsNegativeOrNegativeZero(float A)
```

AST · строки 592–595

```
594 Возвращает BitCast<uint32>(A) >= (uint32)0x80000000
```

<a id="sym-1213162"></a>

## FGenericPlatformMath::IsNegativeOrNegativeZero

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 597 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMath::IsNegativeOrNegativeZero(double A)
```

AST · строки 597–600

```
599 Возвращает BitCast<uint64>(A) >= (uint64)0x8000000000000000
```

<a id="sym-1213163"></a>

## FGenericPlatformMath::Rand

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 603 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::Rand()
```

Возвращает результат rand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–603

```
603 Возвращает rand()
```

<a id="sym-1213164"></a>

## FGenericPlatformMath::Rand32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 606 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMath::Rand32()
```

AST · строки 606–606

```
606 Возвращает ((rand() & 0x7fff) << 16) | ((rand() & 0x7fff) << 1) | (rand() & 0x1)
```

<a id="sym-1213165"></a>

## FGenericPlatformMath::RandInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 609 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformMath::RandInit(int32 Seed)
```

Передаёт управление srand с аргументами  Seed . Сам вызов записан как отдельная инструкция.

AST · строки 609–609

```
609 Вызывает srand( Seed )
```

<a id="sym-1213166"></a>

## FGenericPlatformMath::FRand

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 612 · function

```
float FGenericPlatformMath::FRand()
```

AST · строки 612–617

```
615 Объявляет — constexpr int32 RandMax = 0x00ffffff < RAND_MAX ? 0x00ffffff : RAND_MAX;
616 Возвращает (Rand() & RandMax) / (float)RandMax
```

<a id="sym-1213167"></a>

## FGenericPlatformMath::SRandInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 620 · prototype

```
void FGenericPlatformMath::SRandInit(int32 Seed)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191130)

Комментарий исходника

```
Seeds future calls to SRand()
```

<a id="sym-1213168"></a>

## FGenericPlatformMath::GetRandSeed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 623 · prototype

```
int32 FGenericPlatformMath::GetRandSeed()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191131)

Комментарий исходника

```
Returns the current seed for SRand().
```

<a id="sym-1213169"></a>

## FGenericPlatformMath::SRand

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 626 · prototype

```
float FGenericPlatformMath::SRand()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191132)

Комментарий исходника

```
Returns a seeded random float in the range [0,1), using the seed from SRandInit().
```

<a id="sym-1213170"></a>

## FGenericPlatformMath::FloorLog2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 635 · function

```
uint32 FGenericPlatformMath::FloorLog2(uint32 Value)
```

AST · строки 635–644

```
637 Объявляет — uint32 pos = 0;
638 Если (Value >= 1<<16)
638   Обновляет Value операцией >>= с 16
638   Обновляет pos операцией += с 16
639 Если (Value >= 1<< 8)
639   Обновляет Value операцией >>= с 8
639   Обновляет pos операцией += с 8
640 Если (Value >= 1<< 4)
640   Обновляет Value операцией >>= с 4
640   Обновляет pos операцией += с 4
641 Если (Value >= 1<< 2)
641   Обновляет Value операцией >>= с 2
641   Обновляет pos операцией += с 2
642 Если (Value >= 1<< 1)
642   Обновляет pos операцией += с 1
643 Возвращает pos
```

<a id="sym-1213171"></a>

## FGenericPlatformMath::FloorLog2NonZero

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 647 · function

```
UE_FORCEINLINE_HINT uint32 FGenericPlatformMath::FloorLog2NonZero(uint32 Value)
```

Возвращает результат FloorLog2 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает FloorLog2(Value)
```

<a id="sym-1213172"></a>

## FGenericPlatformMath::FloorLog2_64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 659 · function

```
uint64 FGenericPlatformMath::FloorLog2_64(uint64 Value)
```

AST · строки 659–669

```
661 Объявляет — uint64 pos = 0;
662 Если (Value >= 1ull<<32)
662   Обновляет Value операцией >>= с 32
662   Обновляет pos операцией += с 32
663 Если (Value >= 1ull<<16)
663   Обновляет Value операцией >>= с 16
663   Обновляет pos операцией += с 16
664 Если (Value >= 1ull<< 8)
664   Обновляет Value операцией >>= с 8
664   Обновляет pos операцией += с 8
665 Если (Value >= 1ull<< 4)
665   Обновляет Value операцией >>= с 4
665   Обновляет pos операцией += с 4
666 Если (Value >= 1ull<< 2)
666   Обновляет Value операцией >>= с 2
666   Обновляет pos операцией += с 2
667 Если (Value >= 1ull<< 1)
667   Обновляет pos операцией += с 1
668 Возвращает pos
```

<a id="sym-1213173"></a>

## FGenericPlatformMath::FloorLog2NonZero_64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 672 · function

```
UE_FORCEINLINE_HINT uint64 FGenericPlatformMath::FloorLog2NonZero_64(uint64 Value)
```

Возвращает результат FloorLog2_64 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает FloorLog2_64(Value)
```

<a id="sym-1213174"></a>

## FGenericPlatformMath::CountLeadingZeros8

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 684 · function

```
uint8 FGenericPlatformMath::CountLeadingZeros8(uint8 Value)
```

AST · строки 684–688

```
686 Если (Value == 0)
686   Возвращает 8
687 Возвращает uint8(7 - FloorLog2(uint32(Value)))
```

<a id="sym-1213175"></a>

## FGenericPlatformMath::CountLeadingZeros

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 697 · function

```
uint32 FGenericPlatformMath::CountLeadingZeros(uint32 Value)
```

AST · строки 697–701

```
699 Если (Value == 0)
699   Возвращает 32
700 Возвращает 31 - FloorLog2(Value)
```

<a id="sym-1213176"></a>

## FGenericPlatformMath::CountLeadingZeros64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 710 · function

```
uint64 FGenericPlatformMath::CountLeadingZeros64(uint64 Value)
```

AST · строки 710–714

```
712 Если (Value == 0)
712   Возвращает 64
713 Возвращает 63 - FloorLog2_64(Value)
```

<a id="sym-1213177"></a>

## FGenericPlatformMath::CountTrailingZeros

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 723 · function

```
uint32 FGenericPlatformMath::CountTrailingZeros(uint32 Value)
```

AST · строки 723–736

```
725 Если (Value == 0)
727   Возвращает 32
729 Объявляет — uint32 Result = 0;
730 Цикл с условием — while ((Value & 1) == 0)
732   Обновляет Value операцией >>= с 1
733   Операция — ++Result
735 Возвращает Result
```

<a id="sym-1213178"></a>

## FGenericPlatformMath::CountTrailingZerosConstExpr

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 739 · function

```
UE_FORCEINLINE_HINT uint32 FGenericPlatformMath::CountTrailingZerosConstExpr(uint32 Value)
```

Возвращает результат CountTrailingZeros с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 739–742

```
741 Возвращает CountTrailingZeros(Value)
```

<a id="sym-1213179"></a>

## FGenericPlatformMath::CountTrailingZeros64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 751 · function

```
uint64 FGenericPlatformMath::CountTrailingZeros64(uint64 Value)
```

AST · строки 751–764

```
753 Если (Value == 0)
755   Возвращает 64
757 Объявляет — uint64 Result = 0;
758 Цикл с условием — while ((Value & 1) == 0)
760   Обновляет Value операцией >>= с 1
761   Операция — ++Result
763 Возвращает Result
```

<a id="sym-1213180"></a>

## FGenericPlatformMath::CountTrailingZeros64ConstExpr

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 767 · function

```
UE_FORCEINLINE_HINT uint64 FGenericPlatformMath::CountTrailingZeros64ConstExpr(uint64 Value)
```

Возвращает результат CountTrailingZeros64 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–770

```
769 Возвращает CountTrailingZeros64(Value)
```

<a id="sym-1213181"></a>

## FGenericPlatformMath::CeilLogTwo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 776 · function

```
uint32 FGenericPlatformMath::CeilLogTwo(uint32 Arg)
```

AST · строки 776–781

```
779 Записывает в Arg значение Arg ? Arg : 1
780 Возвращает 32 - CountLeadingZeros(Arg - 1)
```

<a id="sym-1213182"></a>

## FGenericPlatformMath::CeilLogTwo64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 783 · function

```
uint64 FGenericPlatformMath::CeilLogTwo64(uint64 Arg)
```

AST · строки 783–788

```
786 Записывает в Arg значение Arg ? Arg : 1
787 Возвращает 64 - CountLeadingZeros64(Arg - 1)
```

<a id="sym-1213183"></a>

## FGenericPlatformMath::ConstExprCeilLogTwo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 794 · function

```
uint8 FGenericPlatformMath::ConstExprCeilLogTwo(SIZE_T Arg)
```

AST · строки 794–806

```
796 Если (Arg <= 1)
798   Возвращает 0
801 Если (Arg + 1 < Arg)
803   Возвращает sizeof(Arg) * 8
805 Возвращает 1 + ConstExprCeilLogTwo((Arg + 1) / 2)
```

<a id="sym-1213184"></a>

## FGenericPlatformMath::RoundUpToPowerOfTwo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 809 · function

```
UE_FORCEINLINE_HINT uint32 FGenericPlatformMath::RoundUpToPowerOfTwo(uint32 Arg)
```

AST · строки 809–812

```
811 Возвращает 1u << CeilLogTwo(Arg)
```

<a id="sym-1213185"></a>

## FGenericPlatformMath::RoundUpToPowerOfTwo64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 814 · function

```
UE_FORCEINLINE_HINT uint64 FGenericPlatformMath::RoundUpToPowerOfTwo64(uint64 V)
```

AST · строки 814–817

```
816 Возвращает uint64(1) << CeilLogTwo64(V)
```

<a id="sym-1213186"></a>

## FGenericPlatformMath::RoundDownToPowerOfTwo64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 819 · function

```
UE_FORCEINLINE_HINT uint64 FGenericPlatformMath::RoundDownToPowerOfTwo64(uint64 V)
```

AST · строки 819–822

```
821 Возвращает (V == 0) ? 0u : (uint64(1) << FloorLog2_64(V))
```

<a id="sym-1213187"></a>

## FGenericPlatformMath::MortonCode2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 825 · function

```
uint32 FGenericPlatformMath::MortonCode2(uint32 x)
```

AST · строки 825–833

```
827 Обновляет x операцией &= с 0x0000ffff
828 Записывает в x значение (x ^ (x << 8)) & 0x00ff00ff
829 Записывает в x значение (x ^ (x << 4)) & 0x0f0f0f0f
830 Записывает в x значение (x ^ (x << 2)) & 0x33333333
831 Записывает в x значение (x ^ (x << 1)) & 0x55555555
832 Возвращает x
```

<a id="sym-1213188"></a>

## FGenericPlatformMath::MortonCode2_64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 835 · function

```
uint64 FGenericPlatformMath::MortonCode2_64(uint64 x)
```

AST · строки 835–844

```
837 Обновляет x операцией &= с 0x00000000ffffffff
838 Записывает в x значение (x ^ (x << 16)) & 0x0000ffff0000ffff
839 Записывает в x значение (x ^ (x << 8)) & 0x00ff00ff00ff00ff
840 Записывает в x значение (x ^ (x << 4)) & 0x0f0f0f0f0f0f0f0f
841 Записывает в x значение (x ^ (x << 2)) & 0x3333333333333333
842 Записывает в x значение (x ^ (x << 1)) & 0x5555555555555555
843 Возвращает x
```

<a id="sym-1213189"></a>

## FGenericPlatformMath::ReverseMortonCode2

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 847 · function

```
uint32 FGenericPlatformMath::ReverseMortonCode2(uint32 x)
```

AST · строки 847–855

```
849 Обновляет x операцией &= с 0x55555555
850 Записывает в x значение (x ^ (x >> 1)) & 0x33333333
851 Записывает в x значение (x ^ (x >> 2)) & 0x0f0f0f0f
852 Записывает в x значение (x ^ (x >> 4)) & 0x00ff00ff
853 Записывает в x значение (x ^ (x >> 8)) & 0x0000ffff
854 Возвращает x
```

<a id="sym-1213190"></a>

## FGenericPlatformMath::ReverseMortonCode2_64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 857 · function

```
uint64 FGenericPlatformMath::ReverseMortonCode2_64(uint64 x)
```

AST · строки 857–866

```
859 Обновляет x операцией &= с 0x5555555555555555
860 Записывает в x значение (x ^ (x >> 1)) & 0x3333333333333333
861 Записывает в x значение (x ^ (x >> 2)) & 0x0f0f0f0f0f0f0f0f
862 Записывает в x значение (x ^ (x >> 4)) & 0x00ff00ff00ff00ff
863 Записывает в x значение (x ^ (x >> 8)) & 0x0000ffff0000ffff
864 Записывает в x значение (x ^ (x >> 16)) & 0x00000000ffffffff
865 Возвращает x
```

<a id="sym-1213191"></a>

## FGenericPlatformMath::MortonCode3

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 869 · function

```
uint32 FGenericPlatformMath::MortonCode3(uint32 x)
```

AST · строки 869–877

```
871 Обновляет x операцией &= с 0x000003ff
872 Записывает в x значение (x ^ (x << 16)) & 0xff0000ff
873 Записывает в x значение (x ^ (x << 8)) & 0x0300f00f
874 Записывает в x значение (x ^ (x << 4)) & 0x030c30c3
875 Записывает в x значение (x ^ (x << 2)) & 0x09249249
876 Возвращает x
```

<a id="sym-1213192"></a>

## FGenericPlatformMath::ReverseMortonCode3

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 880 · function

```
uint32 FGenericPlatformMath::ReverseMortonCode3(uint32 x)
```

AST · строки 880–888

```
882 Обновляет x операцией &= с 0x09249249
883 Записывает в x значение (x ^ (x >> 2)) & 0x030c30c3
884 Записывает в x значение (x ^ (x >> 4)) & 0x0300f00f
885 Записывает в x значение (x ^ (x >> 8)) & 0xff0000ff
886 Записывает в x значение (x ^ (x >> 16)) & 0x000003ff
887 Возвращает x
```

<a id="sym-1213193"></a>

## FGenericPlatformMath::FloatSelect

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 904 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::FloatSelect(float Comparand,float ValueGEZero,float ValueLTZero)
```

AST · строки 904–907

```
906 Возвращает Comparand >= 0.f ? ValueGEZero : ValueLTZero
```

<a id="sym-1213194"></a>

## FGenericPlatformMath::FloatSelect

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 923 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::FloatSelect(double Comparand,double ValueGEZero,double ValueLTZero)
```

AST · строки 923–926

```
925 Возвращает Comparand >= 0.0 ? ValueGEZero : ValueLTZero
```

<a id="sym-1213195"></a>

## FGenericPlatformMath::Abs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 930 · function

```
UE_FORCEINLINE_HINT T FGenericPlatformMath::Abs(const T A)
```

AST · строки 930–933

```
932 Возвращает (A < (T)0) ? (T)-A : A
```

<a id="sym-1213196"></a>

## FGenericPlatformMath::Sign

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 937 · function

```
UE_FORCEINLINE_HINT T FGenericPlatformMath::Sign(const T A)
```

AST · строки 937–940

```
939 Возвращает (A > (T)0) ? (T)1 : ((A < (T)0) ? (T)-1 : (T)0)
```

<a id="sym-1213197"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 944 · function

```
UE_FORCEINLINE_HINT T FGenericPlatformMath::Max(T A,T B)
```

AST · строки 944–950

```
949 Возвращает (B < A) ? A : B
```

<a id="sym-1213198"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 955 · function

```
T FGenericPlatformMath::Max(T A,OtherTypes...Others)
```

AST · строки 955–962

```
957 Если (sizeof...(OtherTypes) > 0)
959   Записывает в A значение FGenericPlatformMath::Max(A, FGenericPlatformMath::Max(Others...))
961 Возвращает A
```

<a id="sym-1213199"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 966 · function

```
UE_FORCEINLINE_HINT T FGenericPlatformMath::Min(T A,T B)
```

AST · строки 966–972

```
971 Возвращает (A < B) ? A : B
```

<a id="sym-1213200"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 977 · function

```
T FGenericPlatformMath::Min(T A,OtherTypes...Others)
```

AST · строки 977–984

```
979 Если (sizeof...(OtherTypes) > 0)
981   Записывает в A значение FGenericPlatformMath::Min(A, FGenericPlatformMath::Min(Others...))
983 Возвращает A
```

<a id="sym-1213201"></a>

## FGenericPlatformMath::MIX_FLOATS_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 987 · prototype

```
FGenericPlatformMath::MIX_FLOATS_2_ARGS(Max)
```

[Одноимённые определения макроса](macros.md#macro-1545)

Комментарий исходника

```
Allow mixing of float types to promote to highest precision type
```

<a id="sym-1213202"></a>

## FGenericPlatformMath::MIX_FLOATS_2_ARGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 988 · prototype

```
FGenericPlatformMath::MIX_FLOATS_2_ARGS(Min)
```

[Одноимённые определения макроса](macros.md#macro-1545)

<a id="sym-1213203"></a>

## FGenericPlatformMath::MIX_SIGNED_INTS_2_ARGS_CONSTEXPR

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 991 · prototype

```
FGenericPlatformMath::MIX_SIGNED_INTS_2_ARGS_CONSTEXPR(Max)
```

[Одноимённые определения макроса](macros.md#macro-1547)

Комментарий исходника

```
Allow mixing of signed integral types.
```

<a id="sym-1213204"></a>

## FGenericPlatformMath::MIX_SIGNED_INTS_2_ARGS_CONSTEXPR

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 992 · prototype

```
FGenericPlatformMath::MIX_SIGNED_INTS_2_ARGS_CONSTEXPR(Min)
```

[Одноимённые определения макроса](macros.md#macro-1547)

<a id="sym-1213205"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1000 · function

```
T FGenericPlatformMath::Min(const TArray<T> & Values)
```

AST · строки 1000–1017

```
1002 Если (Values.Num() == 0)
1004   Возвращает T()
1007 Объявляет — T CurMin = Values[0];
1008 Цикл — for (int32 v = 1; v < Values.Num(); ++v)
1010   Объявляет — const T Value = Values[v];
1011   Если (Value < CurMin)
1013     Записывает в CurMin значение Value
1016 Возвращает CurMin
```

<a id="sym-1213206"></a>

## FGenericPlatformMath::Min

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1026 · function

```
T FGenericPlatformMath::Min(const TArray<T> & Values,int32 * MinIndex)
```

AST · строки 1026–1054

```
1028 Если (Values.Num() == 0)
1030   Если (MinIndex)
1032     Записывает в *MinIndex значение INDEX_NONE
1034   Возвращает T()
1037 Объявляет — T CurMin = Values[0];
1038 Объявляет — int32 CurMinIndex = 0;
1039 Цикл — for (int32 v = 1; v < Values.Num(); ++v)
1041   Объявляет — const T Value = Values[v];
1042   Если (Value < CurMin)
1044     Записывает в CurMin значение Value
1045     Записывает в CurMinIndex значение v
1049 Если (MinIndex)
1051   Записывает в *MinIndex значение CurMinIndex
1053 Возвращает CurMin
```

<a id="sym-1213207"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1062 · function

```
T FGenericPlatformMath::Max(const TArray<T> & Values)
```

AST · строки 1062–1080

```
1064 Если (Values.Num() == 0)
1066   Возвращает T()
1069 Объявляет — T CurMax = Values[0];
1070 Цикл — for (int32 v = 1; v < Values.Num(); ++v)
1072   Объявляет — const T Value = Values[v];
1073   Если (CurMax < Value)
1075     Записывает в CurMax значение Value
1079 Возвращает CurMax
```

<a id="sym-1213208"></a>

## FGenericPlatformMath::Max

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1089 · function

```
T FGenericPlatformMath::Max(const TArray<T> & Values,int32 * MaxIndex)
```

AST · строки 1089–1117

```
1091 Если (Values.Num() == 0)
1093   Если (MaxIndex)
1095     Записывает в *MaxIndex значение INDEX_NONE
1097   Возвращает T()
1100 Объявляет — T CurMax = Values[0];
1101 Объявляет — int32 CurMaxIndex = 0;
1102 Цикл — for (int32 v = 1; v < Values.Num(); ++v)
1104   Объявляет — const T Value = Values[v];
1105   Если (CurMax < Value)
1107     Записывает в CurMax значение Value
1108     Записывает в CurMaxIndex значение v
1112 Если (MaxIndex)
1114   Записывает в *MaxIndex значение CurMaxIndex
1116 Возвращает CurMax
```

<a id="sym-1213209"></a>

## FGenericPlatformMath::GetMinMax

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1123 · function

```
void FGenericPlatformMath::GetMinMax(const T & A,const T & B,T & OutMin,T & OutMax)
```

AST · строки 1123–1135

```
1125 Если (A < B)
1127   Записывает в OutMin значение A
1128   Записывает в OutMax значение B
1130 Иначе
1132   Записывает в OutMin значение B
1133   Записывает в OutMax значение A
```

<a id="sym-1213210"></a>

## FGenericPlatformMath::GetMinMax

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1141 · function

```
void FGenericPlatformMath::GetMinMax(T & Min,T & Max)
```

AST · строки 1141–1147

```
1143 Если (Max < Min)
1145   Вызывает Swap(Min, Max)
```

<a id="sym-1213211"></a>

## FGenericPlatformMath::CountBits

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1149 · function

```
int32 FGenericPlatformMath::CountBits(uint32 Bits)
```

AST · строки 1149–1156

```
1152 Обновляет Bits операцией -= с (Bits >> 1) & 0x55555555u
1153 Записывает в Bits значение (Bits & 0x33333333u) + ((Bits >> 2) & 0x33333333u)
1154 Записывает в Bits значение (Bits + (Bits >> 4)) & 0x0f0f0f0fu
1155 Возвращает (Bits * 0x01010101u) >> 24
```

<a id="sym-1213212"></a>

## FGenericPlatformMath::CountBits64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1158 · function

```
int32 FGenericPlatformMath::CountBits64(uint64 Bits)
```

AST · строки 1158–1165

```
1161 Обновляет Bits операцией -= с (Bits >> 1) & 0x5555555555555555ull
1162 Записывает в Bits значение (Bits & 0x3333333333333333ull) + ((Bits >> 2) & 0x3333333333333333ull)
1163 Записывает в Bits значение (Bits + (Bits >> 4)) & 0x0f0f0f0f0f0f0f0full
1164 Возвращает (Bits * 0x0101010101010101) >> 56
```

<a id="sym-1213213"></a>

## FGenericPlatformMath::CountBits

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1169 · function

```
requires (sizeof (T)>4)UE_REWRITE int32 FGenericPlatformMath::CountBits(T Bits)
```

AST · строки 1169–1173

```
1171 Вызывает UE_STATIC_DEPRECATE(5.8, sizeof(T) > 4, "CountBits for 64-bit values has been deprecated, please use CountBits64 instead.")
1172 Возвращает CountBits64(Bits)
```

<a id="sym-1213214"></a>

## FGenericPlatformMath::AutoTest

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1177 · prototype

```
void FGenericPlatformMath::AutoTest()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191140)

Комментарий исходника

```
Test some of the tricky functions above *
```

<a id="sym-1213215"></a>

## FGenericPlatformMath::AddAndCheckForOverflow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1186 · function

```
bool FGenericPlatformMath::AddAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 1186–1225

```
1190 Операция — typedef typename std::make_unsigned_t<IntType> UnsignedType;
1191 Объявляет — const UnsignedType UnsignedA = static_cast<UnsignedType>(A);
1192 Объявляет — const UnsignedType UnsignedB = static_cast<UnsignedType>(B);
1193 Объявляет — const UnsignedType UnsignedSum = UnsignedA + UnsignedB;
1195 Если (std::is_signed_v<IntType>)
1201   Объявляет — constexpr UnsignedType UnsignedMSB = static_cast<UnsignedType>(std::numeric_limits<IntType>::min());
1202   Если ((UnsignedSum ^ UnsignedA) & (UnsignedSum ^ UnsignedB) & UnsignedMSB)
1204     Возвращает false
1206   Иначе
1208     Записывает в OutResult значение A + B
1209     Возвращает true
1212 Иначе
1215   Если (UnsignedSum >= UnsignedA)
1217     Записывает в OutResult значение UnsignedSum
1218     Возвращает true
1220   Иначе
1222     Возвращает false
```

<a id="sym-1213216"></a>

## FGenericPlatformMath::SubtractAndCheckForOverflow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1233 · function

```
bool FGenericPlatformMath::SubtractAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 1233–1266

```
1237 Операция — typedef typename std::make_unsigned_t<IntType> UnsignedType;
1238 Объявляет — const UnsignedType UnsignedA = static_cast<UnsignedType>(A);
1239 Объявляет — const UnsignedType UnsignedB = static_cast<UnsignedType>(B);
1240 Объявляет — const UnsignedType UnsignedDiff = UnsignedA - UnsignedB;
1242 Если (std::is_signed_v<IntType>)
1250   Объявляет — constexpr UnsignedType UnsignedMSB = static_cast<UnsignedType>(std::numeric_limits<IntType>::min());
1251   Если ((UnsignedA ^ UnsignedB) & (UnsignedDiff ^ UnsignedA) & UnsignedMSB)
1253     Возвращает false
1255   Иначе
1257     Записывает в OutResult значение A - B
1258     Возвращает true
1261 Иначе
1263   Записывает в OutResult значение UnsignedDiff
1264   Возвращает A >= B
```

<a id="sym-1213217"></a>

## FGenericPlatformMath::MultiplyAndCheckForOverflow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1274 · function

```
bool FGenericPlatformMath::MultiplyAndCheckForOverflow(IntType A,IntType B,IntType & OutResult)
```

AST · строки 1274–1337

```
1277 Если (B == 0)
1280   Записывает в OutResult значение 0
1281   Возвращает true
1284 Если (std::is_signed_v<IntType>)
1293   Операция — typedef typename std::make_unsigned_t<IntType> UnsignedType;
1294   Объявляет — UnsignedType UnsignedA = static_cast<UnsignedType>(A);
1295   Объявляет — UnsignedType UnsignedB = static_cast<UnsignedType>(B);
1296   Объявляет — bool bSignsDiffer = false;
1302   Если (A < 0)
1304     Записывает в UnsignedA значение UnsignedType(0) - UnsignedA
1305     Записывает в bSignsDiffer значение !bSignsDiffer
1308   Если (B < 0)
1310     Записывает в UnsignedB значение UnsignedType(0) - UnsignedB
1311     Записывает в bSignsDiffer значение !bSignsDiffer
1315   Объявляет — const UnsignedType ProductBound = UnsignedType(std::numeric_limits<IntType>::max()) + (bSignsDiffer ? 1 : 0);
1322   Если (UnsignedA <= ProductBound / UnsignedB)
1324     Записывает в OutResult значение A * B
1325     Возвращает true
1327   Иначе
1329     Возвращает false
1332 Иначе
1334   Записывает в OutResult значение A * B
1335   Возвращает OutResult / B == A
```

<a id="sym-1213218"></a>

## FGenericPlatformMath::FmodReportError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1342 · prototype

```
void FGenericPlatformMath::FmodReportError(float X,float Y)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191137)

Комментарий исходника

```
Error reporting for Fmod. Not inlined to avoid compilation issues and avoid all the checks and error reporting at all callsites.
```

<a id="sym-1213219"></a>

## FGenericPlatformMath::FmodReportError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1343 · prototype

```
void FGenericPlatformMath::FmodReportError(double X,double Y)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191138)

<a id="sym-1213220"></a>

## FGenericPlatformMath::Abs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1348 · function

```
UE_FORCEINLINE_HINT float FGenericPlatformMath::Abs(const float A)
```

Возвращает результат fabsf с аргументами  A . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1351

```
1350 Возвращает fabsf( A )
```

<a id="sym-1213221"></a>

## FGenericPlatformMath::Abs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMath.h, строка 1353 · function

```
UE_FORCEINLINE_HINT double FGenericPlatformMath::Abs(const double A)
```

Возвращает результат fabs с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1356

```
1355 Возвращает fabs(A)
```

<a id="sym-1213222"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 59 · function

```
const TCHAR * LexToString(EPlatformMemorySizeBucket Bucket)
```

AST с фрагментами · строки 59–69

```
61 Операция — #define PLATFORM_MEMORY_SIZE_BUCKET_LEXTOSTRING(Name) case EPlatformMemorySizeBucket::Name: return TEXT(#Name);
62 Выбор ветви — switch (Bucket)
64   Вызывает PLATFORM_MEMORY_SIZE_BUCKET_LIST(PLATFORM_MEMORY_SIZE_BUCKET_LEXTOSTRING)
66 Операция — #undef PLATFORM_MEMORY_SIZE_BUCKET_LEXTOSTRING
68 Возвращает TEXT("Unknown")
```

<a id="sym-1213223"></a>

## FGenericPlatformMemoryStats::GetMemoryPressureStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 161 · prototype

```
EMemoryPressureStatus FGenericPlatformMemoryStats::GetMemoryPressureStatus() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191161)

<a id="sym-1213224"></a>

## FGenericPlatformMemoryStats::FGenericPlatformMemoryStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 164 · prototype

```
FGenericPlatformMemoryStats::FGenericPlatformMemoryStats()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191160)

Комментарий исходника

```
Default constructor, clears all variables.
```

<a id="sym-1213225"></a>

## FGenericPlatformMemoryStats::FPlatformSpecificStat::FPlatformSpecificStat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 171 · function

```
FGenericPlatformMemoryStats::FPlatformSpecificStat::FPlatformSpecificStat(const TCHAR * InName,uint64 InValue)
```

AST · строки 171–174

```
172 Инициализирует — : Name(InName) , Value(InValue)
174 Пустое тело функции.
```

<a id="sym-1213226"></a>

## FGenericPlatformMemoryStats::GetPlatformSpecificStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 177 · prototype

```
TArray<FPlatformSpecificStat> FGenericPlatformMemoryStats::GetPlatformSpecificStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1213227"></a>

## FGenericPlatformMemoryStats::GetAvailablePhysical

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 179 · prototype

```
uint64 FGenericPlatformMemoryStats::GetAvailablePhysical(bool bExcludeExtraDevMemory) const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191186)

<a id="sym-1213228"></a>

## FGenericPlatformMemoryStats::SetEndFrameCsvStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 182 · function

```
void FGenericPlatformMemoryStats::SetEndFrameCsvStats() const
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-1213229"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::GetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 296 · function

```
const TCHAR * FGenericPlatformMemory::FSharedMemoryRegion::GetName() const
```

AST · строки 296–296

```
296 Возвращает Name
```

<a id="sym-1213230"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::GetAddress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 299 · function

```
void * FGenericPlatformMemory::FSharedMemoryRegion::GetAddress()
```

AST · строки 299–299

```
299 Возвращает Address
```

<a id="sym-1213231"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::GetAddress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 302 · function

```
const void * FGenericPlatformMemory::FSharedMemoryRegion::GetAddress() const
```

AST · строки 302–302

```
302 Возвращает Address
```

<a id="sym-1213232"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::GetSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 305 · function

```
SIZE_T FGenericPlatformMemory::FSharedMemoryRegion::GetSize() const
```

AST · строки 305–305

```
305 Возвращает Size
```

<a id="sym-1213233"></a>

## FGenericPlatformMemory::FSharedMemoryRegion::FSharedMemoryRegion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 308 · prototype

```
FGenericPlatformMemory::FSharedMemoryRegion::FSharedMemoryRegion(const FString & InName,uint32 InAccessMode,void * InAddress,SIZE_T InSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191178)

<a id="sym-1213234"></a>

## FGenericPlatformMemory::Init

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 333 · prototype

```
void FGenericPlatformMemory::Init()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191163)

Комментарий исходника

```
Initializes platform memory specific constants.
```

<a id="sym-1213235"></a>

## FGenericPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 335 · prototype

```
void FGenericPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191164)

<a id="sym-1213236"></a>

## FGenericPlatformMemory::SetupMemoryPools

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 338 · prototype

```
void FGenericPlatformMemory::SetupMemoryPools()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191162)

Комментарий исходника

```
Initializes the memory pools, should be called by the init function.
```

<a id="sym-1213237"></a>

## FGenericPlatformMemory::GetBackMemoryPoolSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 344 · function

```
uint32 FGenericPlatformMemory::GetBackMemoryPoolSize()
```

AST · строки 344–348

```
347 Возвращает 0
```

<a id="sym-1213238"></a>

## FGenericPlatformMemory::BaseAllocator

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 353 · prototype

```
FMalloc * FGenericPlatformMemory::BaseAllocator()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191166)

Комментарий исходника

```
@return the default allocator.
```

<a id="sym-1213239"></a>

## FGenericPlatformMemory::GetStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 358 · prototype

```
FPlatformMemoryStats FGenericPlatformMemory::GetStats()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191167)

Комментарий исходника

```
@return platform specific current memory statistics. Note: On some platforms, unused allocator cached memory is taken into account in AvailablePhysical.
```

<a id="sym-1213240"></a>

## FGenericPlatformMemory::GetStatsRaw

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 363 · prototype

```
FPlatformMemoryStats FGenericPlatformMemory::GetStatsRaw()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191168)

Комментарий исходника

```
@return platform specific raw stats.
```

<a id="sym-1213241"></a>

## FGenericPlatformMemory::GetMemoryUsedFast

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 368 · prototype

```
uint64 FGenericPlatformMemory::GetMemoryUsedFast()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191169)

Комментарий исходника

```
@return memory used for platforms that can do it quickly (without affecting stat unit much)
```

<a id="sym-1213242"></a>

## FGenericPlatformMemory::GetStatsForMallocProfiler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 373 · prototype

```
void FGenericPlatformMemory::GetStatsForMallocProfiler(FGenericMemoryStats & out_Stats)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191170)

Комментарий исходника

```
Writes all platform specific current memory statistics in the format usable by the malloc profiler.
```

<a id="sym-1213243"></a>

## FGenericPlatformMemory::GetConstants

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 378 · prototype

```
const FPlatformMemoryConstants & FGenericPlatformMemory::GetConstants()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191171)

Комментарий исходника

```
@return platform specific memory constants.
```

<a id="sym-1213244"></a>

## FGenericPlatformMemory::GetPhysicalGBRam

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 383 · prototype

```
uint32 FGenericPlatformMemory::GetPhysicalGBRam()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191172)

Комментарий исходника

```
@return approximate physical RAM in GB.
```

<a id="sym-1213245"></a>

## FGenericPlatformMemory::PageProtect

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 394 · prototype

```
bool FGenericPlatformMemory::PageProtect(void * const Ptr,const SIZE_T Size,const bool bCanRead,const bool bCanWrite)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191173)

Комментарий исходника

```
Changes the protection on a region of committed pages in the virtual address space.

@param Ptr Address to the starting page of the region of pages whose access protection attributes are to be changed.
@param Size The size of the region whose access protection attributes are to be changed, in bytes.
@param bCanRead Can the memory be read.
@param bCanWrite Can the memory be written to.
@return True if the specified pages' protection mode was changed.
```

<a id="sym-1213246"></a>

## FGenericPlatformMemory::BinnedAllocFromOS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 403 · prototype

```
void * FGenericPlatformMemory::BinnedAllocFromOS(SIZE_T Size)
```

Комментарий исходника

```
Allocates pages from the OS.

@param Size Size to allocate, not necessarily aligned

@return OS allocated pointer for use by binned allocator
```

<a id="sym-1213247"></a>

## FGenericPlatformMemory::BinnedFreeToOS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 411 · prototype

```
void FGenericPlatformMemory::BinnedFreeToOS(void * Ptr,SIZE_T Size)
```

Комментарий исходника

```
Returns pages allocated by BinnedAllocFromOS to the OS.

@param A pointer previously returned from BinnedAllocFromOS
@param Size size of the allocation previously passed to BinnedAllocFromOS
```

<a id="sym-1213248"></a>

## FGenericPlatformMemory::MiMallocInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 417 · function

```
void FGenericPlatformMemory::MiMallocInit()
```

AST · строки 417–419

```
418 Пустое тело функции.
```

<a id="sym-1213249"></a>

## FGenericPlatformMemory::NanoMallocInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 425 · function

```
void FGenericPlatformMemory::NanoMallocInit()
```

AST · строки 425–428

```
427 Завершает вызов без значения
```

<a id="sym-1213250"></a>

## FGenericPlatformMemory::PtrIsOSMalloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 438 · function

```
bool FGenericPlatformMemory::PtrIsOSMalloc(void * Ptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 438–441

```
440 Возвращает false
```

<a id="sym-1213251"></a>

## FGenericPlatformMemory::IsNanoMallocAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 451 · function

```
bool FGenericPlatformMemory::IsNanoMallocAvailable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 451–454

```
453 Возвращает false
```

<a id="sym-1213252"></a>

## FGenericPlatformMemory::PtrIsFromNanoMalloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 464 · function

```
bool FGenericPlatformMemory::PtrIsFromNanoMalloc(void * Ptr)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 464–467

```
466 Возвращает false
```

<a id="sym-1213253"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 477 · function

```
FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock()
```

AST · строки 477–481

```
478 Инициализирует — : Ptr(nullptr) , VMSizeDivVirtualSizeAlignment(0)
480 Пустое тело функции.
```

<a id="sym-1213254"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 483 · function

```
FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock(void * InPtr,uint32 InVMSizeDivVirtualSizeAlignment)
```

AST · строки 483–487

```
484 Инициализирует — : Ptr(InPtr) , VMSizeDivVirtualSizeAlignment(InVMSizeDivVirtualSizeAlignment)
486 Пустое тело функции.
```

<a id="sym-1213255"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 489 · prototype

```
FGenericPlatformMemory::FBasicVirtualMemoryBlock::FBasicVirtualMemoryBlock(const FBasicVirtualMemoryBlock & Other)
```

Явное объявление · строки 489–489

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213256"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 490 · prototype

```
FBasicVirtualMemoryBlock & FGenericPlatformMemory::FBasicVirtualMemoryBlock::operator =(const FBasicVirtualMemoryBlock & Other)
```

Явное объявление · строки 490–490

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1213257"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::GetActualSizeInPages

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 492 · function

```
UE_FORCEINLINE_HINT uint32 FGenericPlatformMemory::FBasicVirtualMemoryBlock::GetActualSizeInPages() const
```

AST · строки 492–495

```
494 Возвращает VMSizeDivVirtualSizeAlignment
```

<a id="sym-1213258"></a>

## FGenericPlatformMemory::FBasicVirtualMemoryBlock::GetVirtualPointer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 497 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::FBasicVirtualMemoryBlock::GetVirtualPointer() const
```

AST · строки 497–500

```
499 Возвращает Ptr
```

<a id="sym-1213259"></a>

## FGenericPlatformMemory::BinnedPlatformHasMemoryPoolForThisSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 549 · function

```
bool FGenericPlatformMemory::BinnedPlatformHasMemoryPoolForThisSize(SIZE_T Size)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 549–552

```
551 Возвращает false
```

<a id="sym-1213260"></a>

## FGenericPlatformMemory::DumpStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 555 · prototype

```
void FGenericPlatformMemory::DumpStats(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191174)

Комментарий исходника

```
Dumps basic platform memory statistics into the specified output device.
```

<a id="sym-1213261"></a>

## FGenericPlatformMemory::DumpPlatformAndAllocatorStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 558 · prototype

```
void FGenericPlatformMemory::DumpPlatformAndAllocatorStats(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191175)

Комментарий исходника

```
Dumps basic platform memory statistics and allocator specific statistics into the specified output device.
```

<a id="sym-1213262"></a>

## FGenericPlatformMemory::GetMemorySizeBucket

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 563 · prototype

```
EPlatformMemorySizeBucket FGenericPlatformMemory::GetMemorySizeBucket()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191176)

Комментарий исходника

```
Return which "high level", per platform, memory bucket we are in
```

<a id="sym-1213263"></a>

## FGenericPlatformMemory::Memmove

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 572 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::Memmove(void * Dest,const void * Src,SIZE_T Count)
```

AST · строки 572–587

```
574 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
580   Если (UNLIKELY(Count == 0))
582     Возвращает Dest
586 Возвращает memmove( Dest, Src, Count )
```

<a id="sym-1213264"></a>

## FGenericPlatformMemory::Memcmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 589 · function

```
UE_FORCEINLINE_HINT int32 FGenericPlatformMemory::Memcmp(const void * Buf1,const void * Buf2,SIZE_T Count)
```

AST · строки 589–604

```
591 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
597   Если (UNLIKELY(Count == 0))
599     Возвращает 0
603 Возвращает memcmp( Buf1, Buf2, Count )
```

<a id="sym-1213265"></a>

## FGenericPlatformMemory::Memset

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 606 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::Memset(void * Dest,uint8 Char,SIZE_T Count)
```

AST · строки 606–621

```
608 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
614   Если (UNLIKELY(Count == 0))
616     Возвращает Dest
620 Возвращает memset( Dest, Char, Count )
```

<a id="sym-1213266"></a>

## FGenericPlatformMemory::Memzero

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 623 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::Memzero(void * Dest,SIZE_T Count)
```

AST · строки 623–638

```
625 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
631   Если (UNLIKELY(Count == 0))
633     Возвращает Dest
637 Возвращает memset( Dest, 0, Count )
```

<a id="sym-1213267"></a>

## FGenericPlatformMemory::Memcpy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 640 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::Memcpy(void * Dest,const void * Src,SIZE_T Count)
```

AST · строки 640–655

```
642 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
648   Если (UNLIKELY(Count == 0))
650     Возвращает Dest
654 Возвращает memcpy( Dest, Src, Count )
```

<a id="sym-1213268"></a>

## FGenericPlatformMemory::BigBlockMemcpy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 658 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::BigBlockMemcpy(void * Dest,const void * Src,SIZE_T Count)
```

AST · строки 658–673

```
660 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
666   Если (UNLIKELY(Count == 0))
668     Возвращает Dest
672 Возвращает memcpy(Dest, Src, Count)
```

<a id="sym-1213269"></a>

## FGenericPlatformMemory::StreamingMemcpy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 676 · function

```
UE_FORCEINLINE_HINT void * FGenericPlatformMemory::StreamingMemcpy(void * Dest,const void * Src,SIZE_T Count)
```

AST · строки 676–691

```
678 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
684   Если (UNLIKELY(Count == 0))
686     Возвращает Dest
690 Возвращает memcpy( Dest, Src, Count )
```

<a id="sym-1213270"></a>

## FGenericPlatformMemory::ParallelMemcpy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 694 · function

```
void * FGenericPlatformMemory::ParallelMemcpy(void * Dest,const void * Src,SIZE_T Count,EMemcpyCachePolicy Policy=EMemcpyCachePolicy::StoreCached)
```

AST · строки 694–710

```
696 Ветка препроцессора — #if UE_PLATFORM_REQUIRES_NONNULL_MEMOP_ARGS
702   Если (UNLIKELY(Count == 0))
704     Возвращает Dest
708 Операция — (void)Policy
709 Возвращает memcpy( Dest, Src, Count )
```

<a id="sym-1213271"></a>

## FGenericPlatformMemory::Valswap

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 714 · function

```
void FGenericPlatformMemory::Valswap(T & A,T & B)
```

AST · строки 714–723

```
720 Объявляет — T Tmp = A;
721 Записывает в A значение B
722 Записывает в B значение Tmp
```

<a id="sym-1213272"></a>

## FGenericPlatformMemory::MemswapGreaterThan8

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 725 · prototype

```
void FGenericPlatformMemory::MemswapGreaterThan8(void * Ptr1,void * Ptr2,SIZE_T Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 778](symbols-1214.md#sym-1213273)

<a id="sym-1213273"></a>

## FGenericPlatformMemory::Memswap

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 728 · function

```
void FGenericPlatformMemory::Memswap(void * Ptr1,void * Ptr2,SIZE_T Size)
```

AST · строки 728–781

```
730 Выбор ветви — switch (Size)
732   Ветка 0
733     Выходит из ближайшего цикла или switch — break;
735   Ветка 1
736     Вызывает Valswap(*(uint8*)Ptr1, *(uint8*)Ptr2)
737     Выходит из ближайшего цикла или switch — break;
739   Ветка 2
740     Вызывает Valswap(*(uint16*)Ptr1, *(uint16*)Ptr2)
741     Выходит из ближайшего цикла или switch — break;
743   Ветка 3
744     Вызывает Valswap(*((uint16*&)Ptr1)++, *((uint16*&)Ptr2)++)
745     Вызывает Valswap(*(uint8*)Ptr1, *(uint8*)Ptr2)
746     Выходит из ближайшего цикла или switch — break;
748   Ветка 4
749     Вызывает Valswap(*(uint32*)Ptr1, *(uint32*)Ptr2)
750     Выходит из ближайшего цикла или switch — break;
752   Ветка 5
753     Вызывает Valswap(*((uint32*&)Ptr1)++, *((uint32*&)Ptr2)++)
754     Вызывает Valswap(*(uint8*)Ptr1, *(uint8*)Ptr2)
755     Выходит из ближайшего цикла или switch — break;
757   Ветка 6
758     Вызывает Valswap(*((uint32*&)Ptr1)++, *((uint32*&)Ptr2)++)
759     Вызывает Valswap(*(uint16*)Ptr1, *(uint16*)Ptr2)
760     Выходит из ближайшего цикла или switch — break;
762   Ветка 7
763     Вызывает Valswap(*((uint32*&)Ptr1)++, *((uint32*&)Ptr2)++)
764     Вызывает Valswap(*((uint16*&)Ptr1)++, *((uint16*&)Ptr2)++)
765     Вызывает Valswap(*(uint8*)Ptr1, *(uint8*)Ptr2)
766     Выходит из ближайшего цикла или switch — break;
768   Ветка 8
769     Вызывает Valswap(*(uint64*)Ptr1, *(uint64*)Ptr2)
770     Выходит из ближайшего цикла или switch — break;
772   Ветка 16
773     Вызывает Valswap(((uint64*)Ptr1)[0], ((uint64*)Ptr2)[0])
774     Вызывает Valswap(((uint64*)Ptr1)[1], ((uint64*)Ptr2)[1])
775     Выходит из ближайшего цикла или switch — break;
777   Ветка default
778     Вызывает MemswapGreaterThan8(Ptr1, Ptr2, Size)
779     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1213274"></a>

## FGenericPlatformMemory::ReadUnaligned

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 790 · function

```
T FGenericPlatformMemory::ReadUnaligned(const void * Ptr)
```

AST · строки 790–795

```
792 Объявляет — T AlignedT;
793 Вызывает memcpy((void*)&AlignedT, Ptr, sizeof(T))
794 Возвращает AlignedT
```

<a id="sym-1213275"></a>

## FGenericPlatformMemory::WriteUnaligned

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 804 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformMemory::WriteUnaligned(void * Ptr,const T & InValue)
```

AST · строки 804–807

```
806 Вызывает memcpy(Ptr, &InValue, sizeof(T))
```

<a id="sym-1213276"></a>

## FGenericPlatformMemory::MapNamedSharedMemoryRegion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 819 · prototype

```
FSharedMemoryRegion * FGenericPlatformMemory::MapNamedSharedMemoryRegion(const FString & Name,bool bCreate,uint32 AccessMode,SIZE_T Size)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191179)

Комментарий исходника

```
Maps a named shared memory region into process address space (creates or opens it)

@param Name unique name of the shared memory region (should not contain [back]slashes to remain cross-platform).
@param bCreate whether we're creating it or just opening existing (created by some other process).
@param AccessMode mode which we will be accessing it (use values from ESharedMemoryAccess)
@param Size size of the buffer (should be >0. Also, the real size is subject to platform limitations and may be increased to match page size)

@return pointer to FSharedMemoryRegion (or its descendants) if successful, NULL if not.
```

<a id="sym-1213277"></a>

## FGenericPlatformMemory::UnmapNamedSharedMemoryRegion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 828 · prototype

```
bool FGenericPlatformMemory::UnmapNamedSharedMemoryRegion(FSharedMemoryRegion * MemoryRegion)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191180)

Комментарий исходника

```
Unmaps a name shared memory region

@param MemoryRegion an object that encapsulates a shared memory region (will be destroyed even if function fails!)

@return true if successful
```

<a id="sym-1213278"></a>

## FGenericPlatformMemory::SupportsFastVRAMMemory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 836 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMemory::SupportsFastVRAMMemory()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 836–839

```
838 Возвращает false
```

<a id="sym-1213279"></a>

## FGenericPlatformMemory::IsExtraDevelopmentMemoryAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 845 · prototype

```
bool FGenericPlatformMemory::IsExtraDevelopmentMemoryAvailable()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191182)

Комментарий исходника

```
Returns true if debug memory has been assigned to the title for general use.
Only applies to platforms with fixed memory and no paging.
```

<a id="sym-1213280"></a>

## FGenericPlatformMemory::GetExtraDevelopmentMemorySize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 851 · prototype

```
uint64 FGenericPlatformMemory::GetExtraDevelopmentMemorySize()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191183)

Комментарий исходника

```
Returns >0 if debug memory has been assigned to the title for general use.
Only applies to platforms with fixed memory and no paging.
```

<a id="sym-1213281"></a>

## FGenericPlatformMemory::GetProgramSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 856 · function

```
uint64 FGenericPlatformMemory::GetProgramSize()
```

AST · строки 856–859

```
858 Возвращает ProgramSize
```

<a id="sym-1213282"></a>

## FGenericPlatformMemory::SetProgramSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 864 · function

```
void FGenericPlatformMemory::SetProgramSize(uint64 InProgramSize)
```

Выполняет присваивание ProgramSize из InProgramSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 864–867

```
866 Записывает в ProgramSize значение InProgramSize
```

<a id="sym-1213283"></a>

## FGenericPlatformMemory::GetLLMAllocFunctions

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 873 · prototype

```
bool FGenericPlatformMemory::GetLLMAllocFunctions(void * (* & OutAllocFunction)(size_t),void (* & OutFreeFunction)(void *,size_t),int32 & OutAlignment)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191184)

Комментарий исходника

```
This function sets AllocFunction and FreeFunction and returns true, or just returns false.
These functions are the platform dependant low low low level functions that LLM uses to allocate memory.
```

<a id="sym-1213284"></a>

## FGenericPlatformMemory::OnLowLevelMemory_Alloc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 879 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformMemory::OnLowLevelMemory_Alloc(void const * Pointer,uint64 Size,uint64 Tag)
```

AST · строки 879–879

```
879 Пустое тело функции.
```

<a id="sym-1213285"></a>

## FGenericPlatformMemory::OnLowLevelMemory_Free

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 880 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformMemory::OnLowLevelMemory_Free(void const * Pointer,uint64 Size,uint64 Tag)
```

AST · строки 880–880

```
880 Пустое тело функции.
```

<a id="sym-1213286"></a>

## FGenericPlatformMemory::RegisterCustomLLMTags

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 885 · function

```
void FGenericPlatformMemory::RegisterCustomLLMTags()
```

Границы Ctags · строки 885–885

```
885 Пустое тело функции.
```

<a id="sym-1213287"></a>

## FGenericPlatformMemory::UpdateCustomLLMTags

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 891 · function

```
void FGenericPlatformMemory::UpdateCustomLLMTags()
```

Границы Ctags · строки 891–891

```
891 Пустое тело функции.
```

<a id="sym-1213288"></a>

## FGenericPlatformMemory::TracksLLMAllocations

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 901 · function

```
bool FGenericPlatformMemory::TracksLLMAllocations()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 901–901

```
901 Возвращает false
```

<a id="sym-1213289"></a>

## FGenericPlatformMemory::HasForkPageProtectorEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 907 · function

```
bool FGenericPlatformMemory::HasForkPageProtectorEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 907–907

```
907 Возвращает false
```

<a id="sym-1213290"></a>

## FGenericPlatformMemory::GetForkedPageAllocationInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 913 · function

```
bool FGenericPlatformMemory::GetForkedPageAllocationInfo(TArray<FForkedPageAllocation> & OutPageAllocationInfos)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 913–916

```
915 Возвращает false
```

<a id="sym-1213291"></a>

## FGenericPlatformMemory::PrettyMemory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 924 · prototype

```
FString FGenericPlatformMemory::PrettyMemory(uint64 Memory)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191187)

Комментарий исходника

```
Returns a pretty-string for an amount of memory given in bytes.

@param Memory amount in bytes
@return Memory in a pretty formatted string
```

<a id="sym-1213292"></a>

## FGenericPlatformMemory::CanOverallocateVirtualMemory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 930 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformMemory::CanOverallocateVirtualMemory()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 930–933

```
932 Возвращает true
```

<a id="sym-1213293"></a>

## FGenericPlatformMemory::InternalUpdateStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMemory.h, строка 947 · prototype

```
void FGenericPlatformMemory::InternalUpdateStats(const FPlatformMemoryStats & MemoryStats)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191181)

Комментарий исходника

```
Updates platform specific stats. This method is called through FGenericStatsUpdater from the task graph thread.
```

<a id="sym-1213294"></a>

## LexTryParseString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 95 · prototype

```
bool LexTryParseString(EBuildConfiguration & OutConfiguration,const TCHAR * Configuration)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191201)

Комментарий исходника

```
Returns the string representation of the specified EBuildConfiguration value.

@param Configuration The string to get the EBuildConfiguration for.
@return An EBuildConfiguration value.
```

<a id="sym-1213295"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 103 · prototype

```
const TCHAR * LexToString(EBuildConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191202)

Комментарий исходника

```
Returns the string representation of the specified EBuildConfiguration value.

@param Configuration The value to get the string for.
@return The string representation.
```

<a id="sym-1213296"></a>

## EBuildConfigurations::ToText

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 113 · prototype

```
FText EBuildConfigurations::ToText(EBuildConfiguration Configuration)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191203)

Комментарий исходника

```
Returns the localized text representation of the specified EBuildConfiguration value.

@param Configuration The value to get the text for.
@return The localized Build configuration text
```

<a id="sym-1213297"></a>

## LexTryParseString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 147 · prototype

```
bool LexTryParseString(EBuildTargetType & OutType,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191204)

Комментарий исходника

```
Returns the string representation of the specified EBuildTarget value.

@param OutType The value to get the string for.
@param Text The text to parse.
@return The string representation.
```

<a id="sym-1213298"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 155 · prototype

```
const TCHAR * LexToString(EBuildTargetType Type)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191205)

Комментарий исходника

```
Returns the string representation of the specified EBuildTargetType value.

@param Target The string to get the EBuildTargetType for.
@return An EBuildTarget::Type value.
```

<a id="sym-1213299"></a>

## EBuildTargets::FromString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 175 · prototype

```
EBuildTargetType EBuildTargets::FromString(const FString & Target)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191206)

<a id="sym-1213300"></a>

## EBuildTargets::ToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 178 · prototype

```
const TCHAR * EBuildTargets::ToString(EBuildTargetType Target)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191207)

<a id="sym-1213301"></a>

## StaticEnum

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 262 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1213302"></a>

## StaticEnum

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 285 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1213303"></a>

## StaticEnum

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 308 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1213304"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 317 · prototype

```
const TCHAR * LexToString(EAppReturnType::Type Value)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191272)

Комментарий исходника

```
Returns the string representation of the specified EAppReturnType::Type value.

@param Value The value to get the string for.
@return The string representation.
```

<a id="sym-1213305"></a>

## FSHA256Signature::ToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 327 · prototype

```
FString FSHA256Signature::ToString() const
```

[Разбор связанной реализации](symbols-1192.md#sym-1191208)

Комментарий исходника

```
Generates a hex string of the signature
```

<a id="sym-1213306"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 354 · prototype

```
const TCHAR * LexToString(ENetworkConnectionStatus EnumVal)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191209)

<a id="sym-1213307"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 381 · prototype

```
ENUM_CLASS_FLAGS(EProcessDiagnosticFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1213308"></a>

## LexToString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 389 · prototype

```
const TCHAR * LexToString(ENetworkConnectionType Target)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191212)

Комментарий исходника

```
Returns the string representation of the specified ENetworkConnection value.

@param Target The value to get the string for.
@return The string representation.
```

<a id="sym-1213309"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 425 · prototype

```
ENUM_CLASS_FLAGS(EPageFaultFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1213310"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 467 · prototype

```
ENUM_CLASS_FLAGS(EInputOutputFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1213311"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 529 · prototype

```
ENUM_CLASS_FLAGS(EContextSwitchFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1213312"></a>

## FGenericPlatformMisc::PlatformPreInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 576 · prototype

```
void FGenericPlatformMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191347)

Комментарий исходника

```
Called during appInit() after cmd line setup
```

<a id="sym-1213313"></a>

## FGenericPlatformMisc::PlatformInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 577 · function

```
void FGenericPlatformMisc::PlatformInit()
```

AST · строки 577–577

```
577 Пустое тело функции.
```

<a id="sym-1213314"></a>

## FGenericPlatformMisc::AddNetworkListener

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 580 · prototype

```
FDelegateHandle FGenericPlatformMisc::AddNetworkListener(FOnNetworkConnectionChangedDelegate && InNewDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1213315"></a>

## FGenericPlatformMisc::RemoveNetworkListener

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 581 · prototype

```
bool FGenericPlatformMisc::RemoveNetworkListener(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191369)

<a id="sym-1213316"></a>

## FGenericPlatformMisc::PlatformHandleSplashScreen

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 586 · function

```
void FGenericPlatformMisc::PlatformHandleSplashScreen(bool ShowSplashScreen=false)
```

AST · строки 586–586

```
586 Пустое тело функции.
```

<a id="sym-1213317"></a>

## FGenericPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 591 · function

```
void FGenericPlatformMisc::PlatformTearDown()
```

AST · строки 591–591

```
591 Пустое тело функции.
```

<a id="sym-1213318"></a>

## FGenericPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 594 · function

```
void FGenericPlatformMisc::SetGracefulTerminationHandler()
```

AST · строки 594–594

```
594 Пустое тело функции.
```

<a id="sym-1213319"></a>

## FGenericPlatformMisc::SetCrashHandler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 600 · function

```
void FGenericPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

AST · строки 600–600

```
600 Пустое тело функции.
```

<a id="sym-1213320"></a>

## FGenericPlatformMisc::GetCrashHandlingType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 605 · function

```
ECrashHandlingType FGenericPlatformMisc::GetCrashHandlingType()
```

AST · строки 605–605

```
605 Возвращает ECrashHandlingType::Default
```

<a id="sym-1213321"></a>

## FGenericPlatformMisc::SetCrashHandlingType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 611 · function

```
ECrashHandlingType FGenericPlatformMisc::SetCrashHandlingType(ECrashHandlingType Type)
```

AST · строки 611–611

```
611 Возвращает ECrashHandlingType::Default
```

<a id="sym-1213322"></a>

## FGenericPlatformMisc::GetEnvironmentVariable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 619 · prototype

```
FString FGenericPlatformMisc::GetEnvironmentVariable(const TCHAR * VariableName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191213)

Комментарий исходника

```
Retrieve a environment variable from the system

@param VariableName The name of the variable (ie "Path")
@return Value of the variable, or an empty string if not set.
```

<a id="sym-1213323"></a>

## FGenericPlatformMisc::SetEnvironmentVar

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 627 · prototype

```
void FGenericPlatformMisc::SetEnvironmentVar(const TCHAR * VariableName,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191214)

Комментарий исходника

```
Sets an environment variable to the local process's environment

@param VariableName The name of the variable (ie "Path")
@param Value The string to set the variable to.
```

<a id="sym-1213324"></a>

## FGenericPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 633 · function

```
int32 FGenericPlatformMisc::GetMaxPathLength()
```

AST · строки 633–636

```
635 Возвращает 128
```

<a id="sym-1213325"></a>

## FGenericPlatformMisc::GetExternalAppMaxPathLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 644 · prototype

```
int32 FGenericPlatformMisc::GetExternalAppMaxPathLength()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191313)

Комментарий исходника

```
Returns the maximum length of a path which applies to all processes on the host platform.
Since some platforms such as Windows make the maximum path length a per-process configuration,
this function returns the least commmon limit that can be supported by all processes.
Default implementation returns GetMaxPathLength().
```

<a id="sym-1213326"></a>

## FGenericPlatformMisc::GetPathVarDelimiter

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 649 · prototype

```
const TCHAR * FGenericPlatformMisc::GetPathVarDelimiter()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191215)

Комментарий исходника

```
return the delimiter between paths in the PATH environment variable.
```

<a id="sym-1213327"></a>

## FGenericPlatformMisc::GetMacAddress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 657 · prototype

```
TArray<uint8> FGenericPlatformMisc::GetMacAddress()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191216)

Комментарий исходника

```
Retrieve the Mac address of the current adapter. This is generally platform-dependent code that other platforms must implement.

@return array of bytes representing the Mac address, or empty array if unable to determine.
```

<a id="sym-1213328"></a>

## FGenericPlatformMisc::GetMacAddressString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 665 · prototype

```
FString FGenericPlatformMisc::GetMacAddressString()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191217)

Комментарий исходника

```
Retrieve the Mac address of the current adapter as a string. This generally relies on GetMacAddress() being implemented for the platform, if possible.

@return String representing the Mac address, or empty string.
```

<a id="sym-1213329"></a>

## FGenericPlatformMisc::GetHashedMacAddressString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 673 · prototype

```
FString FGenericPlatformMisc::GetHashedMacAddressString()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191218)

Комментарий исходника

```
Retrieve the Mac address of the current adapter as a hashed string (privacy). This generally relies on GetMacAddress() being implemented for the platform, if possible.

@return String representing the hashed Mac address, or empty string.
```

<a id="sym-1213330"></a>

## FGenericPlatformMisc::GetDeviceId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 690 · prototype

```
FString FGenericPlatformMisc::GetDeviceId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191219)

Комментарий исходника

```
Returns a unique string for device identification. Differs from the deprecated GetUniqueDeviceId
in that there is no default implementation (which used unreliable Mac address determiniation).
This code is expected to use platform-specific methods to identify the device.

WARNING: Use of this method in your app may imply technical certification requirments for your platform!
For instance, consoles often require cert waivers to be in place before calling APIs that can track a device,
so be very careful that you are following your platform's protocols for accessing device IDs. See the platform-
specific implementations of this method for details on what APIs are used.

If you do not have permission to call this on one or more of your platforms, set GET_DEVICE_ID_UNAVAILABLE=1
in your build step to ensure that any calls that may be made to this API will simply return an empty string.

@return the unique string generated by this platform for this device, or an empty string if one is not available.
```

<a id="sym-1213331"></a>

## FGenericPlatformMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 697 · prototype

```
FString FGenericPlatformMisc::GetUniqueAdvertisingId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191220)

Комментарий исходника

```
Returns a unique string for advertising identification

@return the unique string generated by this platform for this device
```

<a id="sym-1213332"></a>

## FGenericPlatformMisc::SubmitErrorReport

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 701 · prototype

```
void FGenericPlatformMisc::SubmitErrorReport(const TCHAR * InErrorHist,EErrorReportMode::Type InMode)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191221)

Комментарий исходника

```
Submits a crash report to a central server (release builds only)
```

<a id="sym-1213333"></a>

## FGenericPlatformMisc::IsRemoteSession

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 704 · function

```
bool FGenericPlatformMisc::IsRemoteSession()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 704–707

```
706 Возвращает false
```

<a id="sym-1213334"></a>

## FGenericPlatformMisc::IsDebuggerPresent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 710 · function

```
bool FGenericPlatformMisc::IsDebuggerPresent()
```

AST · строки 710–717

```
712 Ветка препроцессора — #if UE_BUILD_SHIPPING
713   Возвращает false
714   Ветка препроцессора — #else
715     Возвращает true
```

<a id="sym-1213335"></a>

## FGenericPlatformMisc::GetProcessDiagnostics

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 720 · prototype

```
EProcessDiagnosticFlags FGenericPlatformMisc::GetProcessDiagnostics()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191222)

Комментарий исходника

```
Returns non-zero if a performance-sensitive diagnostic, like a memory sanitizer, is detected for this process
```

<a id="sym-1213336"></a>

## FGenericPlatformMisc::DebugBreak

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 724 · function

```
void FGenericPlatformMisc::DebugBreak()
```

AST · строки 724–730

```
726 Если (IsDebuggerPresent())
728   Записывает в *((int32*)3) значение 13
```

<a id="sym-1213337"></a>

## FGenericPlatformMisc::GetFeatureBits_X86

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 735 · prototype

```
uint32 FGenericPlatformMisc::GetFeatureBits_X86()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1192.md#sym-1191226) · [вариант 2](symbols-1192.md#sym-1191227)

Комментарий исходника

```
Query the CPUID and parse out various feature bits. This is safe to call multiple times and caches the result internally for rapid access.
Bits are all from the ECPUFeatureBits_X86 namespace.
```

<a id="sym-1213338"></a>

## FGenericPlatformMisc::CheckFeatureBit_X86

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 736 · function

```
bool FGenericPlatformMisc::CheckFeatureBit_X86(uint32 FeatureBit_X86)
```

AST · строки 736–736

```
736 Возвращает (GetFeatureBits_X86() & FeatureBit_X86) != 0
```

<a id="sym-1213339"></a>

## FGenericPlatformMisc::CheckAllFeatureBits_X86

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 737 · function

```
bool FGenericPlatformMisc::CheckAllFeatureBits_X86(uint32 FeatureBits_X86)
```

AST · строки 737–737

```
737 Возвращает (GetFeatureBits_X86() & FeatureBits_X86) == FeatureBits_X86
```

<a id="sym-1213340"></a>

## FGenericPlatformMisc::HasAVX2InstructionSupport

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 744 · prototype

```
bool FGenericPlatformMisc::HasAVX2InstructionSupport()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191228)

Комментарий исходника

```
Determines if AVX2 instruction set is supported on this platform

@return	Returns true if instruction-set is supported
```

<a id="sym-1213341"></a>

## FGenericPlatformMisc::GetCPUVendor

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 751 · prototype

```
FString FGenericPlatformMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191229)

Комментарий исходника

```
Uses cpuid instruction to get the vendor string

@return	CPU vendor name
```

<a id="sym-1213342"></a>

## FGenericPlatformMisc::GetCPUInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 767 · prototype

```
uint32 FGenericPlatformMisc::GetCPUInfo()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191234)

Комментарий исходника

```
On x86(-64) platforms, uses cpuid instruction to get the CPU signature

@return	CPU info bitfield

		Bits 0-3	Stepping ID
		Bits 4-7	Model
		Bits 8-11	Family
		Bits 12-13	Processor type (Intel) / Reserved (AMD)
		Bits 14-15	Reserved
		Bits 16-19	Extended model
		Bits 20-27	Extended family
		Bits 28-31	Reserved
```

<a id="sym-1213343"></a>

## FGenericPlatformMisc::HasNonoptionalCPUFeatures

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 771 · function

```
bool FGenericPlatformMisc::HasNonoptionalCPUFeatures()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 771–771

```
771 Возвращает false
```

<a id="sym-1213344"></a>

## FGenericPlatformMisc::NeedsNonoptionalCPUFeaturesCheck

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 774 · function

```
bool FGenericPlatformMisc::NeedsNonoptionalCPUFeaturesCheck()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 774–774

```
774 Возвращает false
```

<a id="sym-1213345"></a>

## FGenericPlatformMisc::GetHostArchitecture

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 777 · prototype

```
FString FGenericPlatformMisc::GetHostArchitecture()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191235)

Комментарий исходника

```
@return architecture of the host machine (x64, arm64 etc) *
```

<a id="sym-1213346"></a>

## FGenericPlatformMisc::GetCPUBrand

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 784 · prototype

```
FString FGenericPlatformMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191230)

Комментарий исходника

```
Uses cpuid instruction to get the CPU brand string

@return	CPU brand string
```

<a id="sym-1213347"></a>

## FGenericPlatformMisc::GetCPUModelID

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 785 · prototype

```
uint32 FGenericPlatformMisc::GetCPUModelID()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191231)

<a id="sym-1213348"></a>

## FGenericPlatformMisc::GetCPUMicrocodeRevision

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 786 · prototype

```
uint32 FGenericPlatformMisc::GetCPUMicrocodeRevision()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191232)

<a id="sym-1213349"></a>

## FGenericPlatformMisc::GetCPUChipset

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 793 · prototype

```
FString FGenericPlatformMisc::GetCPUChipset()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191233)

Комментарий исходника

```
Returns the CPU chipset if known

@return	CPU chipset string (or "Unknown")
```

<a id="sym-1213350"></a>

## FGenericPlatformMisc::GetPrimaryGPUBrand

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 798 · prototype

```
FString FGenericPlatformMisc::GetPrimaryGPUBrand()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191236)

Комментарий исходника

```
@return primary GPU brand string
```

<a id="sym-1213351"></a>

## FGenericPlatformMisc::GetDeviceMakeAndModel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 803 · prototype

```
FString FGenericPlatformMisc::GetDeviceMakeAndModel()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191237)

Комментарий исходника

```
@return	"DeviceMake|DeviceModel" if possible, and "CPUVendor|CPUBrand" otherwise, optionally returns "DeviceMake|DeviceModel|CPUChipset" if known
```

<a id="sym-1213352"></a>

## FGenericPlatformMisc::GetGPUDriverInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 805 · prototype

```
struct:FGPUDriverInfo FGenericPlatformMisc::GetGPUDriverInfo(const FString & DeviceDescription)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191238)

<a id="sym-1213353"></a>

## FGenericPlatformMisc::GetOSVersions

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 810 · prototype

```
void FGenericPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191239)

Комментарий исходника

```
Gets the OS Version and OS Subversion.
```

<a id="sym-1213354"></a>

## FGenericPlatformMisc::GetOSVersion

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 817 · prototype

```
FString FGenericPlatformMisc::GetOSVersion()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191240)

Комментарий исходника

```
Gets a string representing the numeric OS version (as opposed to a translated OS version that GetOSVersions returns).
The returned string should try to be brief and avoid newlines and symbols, but there's technically no restriction on the string it can return.
If the implementation does not support this, it should return an empty string.
```

<a id="sym-1213355"></a>

## FGenericPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 826 · prototype

```
bool FGenericPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & TotalNumberOfBytes,uint64 & NumberOfFreeBytes)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191241)

Комментарий исходника

```
Retrieves information about the total number of bytes and number of free bytes for the specified disk path. 

Note that on modern file systems the concept of "free space" is a bit more loosely defined than one might historically expect due 
to features like on-demand freeing of caches and automatic content deduplication. As a result, this function can be
very slow (10s of ms), and the free space value should not be used for exact measurements.
```

<a id="sym-1213356"></a>

## FGenericPlatformMisc::GetPageFaultStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 835 · function

```
bool FGenericPlatformMisc::GetPageFaultStats(FPageFaultStats & OutStats,EPageFaultFlags Flags=EPageFaultFlags::All)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 835–838

```
837 Возвращает false
```

<a id="sym-1213357"></a>

## FGenericPlatformMisc::GetBlockingIOStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 847 · function

```
bool FGenericPlatformMisc::GetBlockingIOStats(FProcessIOStats & OutStats,EInputOutputFlags Flags=EInputOutputFlags::All)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 847–850

```
849 Возвращает false
```

<a id="sym-1213358"></a>

## FGenericPlatformMisc::GetContextSwitchStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 859 · function

```
bool FGenericPlatformMisc::GetContextSwitchStats(FContextSwitchStats & OutStats,EContextSwitchFlags Flags=EContextSwitchFlags::All)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 859–862

```
861 Возвращает false
```

<a id="sym-1213359"></a>

## FGenericPlatformMisc::SupportsMessaging

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 864 · function

```
bool FGenericPlatformMisc::SupportsMessaging()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 864–867

```
866 Возвращает true
```

<a id="sym-1213360"></a>

## FGenericPlatformMisc::IsCacheStorageAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 874 · function

```
bool FGenericPlatformMisc::IsCacheStorageAvailable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 874–877

```
876 Возвращает true
```

<a id="sym-1213361"></a>

## FGenericPlatformMisc::SupportsLocalCaching

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 879 · function

```
bool FGenericPlatformMisc::SupportsLocalCaching()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 879–882

```
881 Возвращает true
```

<a id="sym-1213362"></a>

## FGenericPlatformMisc::AllowLocalCaching

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 884 · function

```
bool FGenericPlatformMisc::AllowLocalCaching()
```

AST · строки 884–891

```
886 Ветка препроцессора — #if PLATFORM_DESKTOP
887   Возвращает true
888   Ветка препроцессора — #else
889     Возвращает false
```

<a id="sym-1213363"></a>

## FGenericPlatformMisc::SupportsFullCrashDumps

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 894 · function

```
bool FGenericPlatformMisc::SupportsFullCrashDumps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 894–897

```
896 Возвращает true
```

<a id="sym-1213364"></a>

## FGenericPlatformMisc::MemoryBarrier

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 902 · prototype

```
FORCENOINLINE void FGenericPlatformMisc::MemoryBarrier()
```

Комментарий исходника

```
Enforces strict memory load/store ordering across the memory barrier call.
```

<a id="sym-1213365"></a>

## FGenericPlatformMisc::SetMemoryWarningHandler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 909 · function

```
void FGenericPlatformMisc::SetMemoryWarningHandler(void (* Handler)(const FGenericMemoryWarningContext & Context))
```

AST · строки 909–911

```
910 Пустое тело функции.
```

<a id="sym-1213366"></a>

## FGenericPlatformMisc::HasMemoryWarningHandler

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 916 · function

```
bool FGenericPlatformMisc::HasMemoryWarningHandler()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 916–919

```
918 Возвращает false
```

<a id="sym-1213367"></a>

## FGenericPlatformMisc::GetLastError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 921 · function

```
uint32 FGenericPlatformMisc::GetLastError()
```

AST · строки 921–924

```
923 Возвращает 0
```

<a id="sym-1213368"></a>

## FGenericPlatformMisc::SetLastError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 926 · function

```
void FGenericPlatformMisc::SetLastError(uint32 ErrorCode)
```

AST · строки 926–926

```
926 Пустое тело функции.
```

<a id="sym-1213369"></a>

## FGenericPlatformMisc::RaiseException

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 928 · prototype

```
void FGenericPlatformMisc::RaiseException(uint32 ExceptionCode)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191243)

<a id="sym-1213370"></a>

## FGenericPlatformMisc::BeginNamedEventFrame

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 934 · prototype

```
void FGenericPlatformMisc::BeginNamedEventFrame()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191249)

Комментарий исходника

```
Indicates the start of a frame for named events, both generic and platform-specific.
```

<a id="sym-1213371"></a>

## FGenericPlatformMisc::BeginNamedEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 936 · prototype

```
void FGenericPlatformMisc::BeginNamedEvent(const struct FColor & Color,const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191251)

Комментарий исходника

```
Add a named event that can be viewed in external tool, both generic and platform-specific.
```

<a id="sym-1213372"></a>

## FGenericPlatformMisc::BeginNamedEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 937 · prototype

```
void FGenericPlatformMisc::BeginNamedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191250)

<a id="sym-1213373"></a>

## FGenericPlatformMisc::EndNamedEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 939 · prototype

```
void FGenericPlatformMisc::EndNamedEvent()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191252)

Комментарий исходника

```
Close a named event that can be viewed in external tool, both generic and platform-specific.
```

<a id="sym-1213374"></a>

## FGenericPlatformMisc::CustomNamedStat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 941 · prototype

```
void FGenericPlatformMisc::CustomNamedStat(const TCHAR * Text,float Value,const TCHAR * Graph,const TCHAR * Unit)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191253)

Комментарий исходника

```
Set the value for a named custom stat that can be viewed in external tool, both generic and platform-specific.
```

<a id="sym-1213375"></a>

## FGenericPlatformMisc::CustomNamedStat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 942 · prototype

```
void FGenericPlatformMisc::CustomNamedStat(const ANSICHAR * Text,float Value,const ANSICHAR * Graph,const ANSICHAR * Unit)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191254)

<a id="sym-1213376"></a>

## FGenericPlatformMisc::StatNamedEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 969 · prototype

```
void FGenericPlatformMisc::StatNamedEvent(const CharType * Text)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191244)

Комментарий исходника

```
Stats logging for named event
```

<a id="sym-1213377"></a>

## FGenericPlatformMisc::TickStatNamedEvents

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 970 · prototype

```
void FGenericPlatformMisc::TickStatNamedEvents()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191247)

<a id="sym-1213378"></a>

## FGenericPlatformMisc::LogNameEventStatsInit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 971 · prototype

```
void FGenericPlatformMisc::LogNameEventStatsInit()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191248)

<a id="sym-1213379"></a>

## FGenericPlatformMisc::BeginEnterBackgroundEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 976 · function

```
void FGenericPlatformMisc::BeginEnterBackgroundEvent(const TCHAR * Text)
```

AST · строки 976–976

```
976 Пустое тело функции.
```

<a id="sym-1213380"></a>

## FGenericPlatformMisc::EndEnterBackgroundEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 977 · function

```
void FGenericPlatformMisc::EndEnterBackgroundEvent()
```

AST · строки 977–977

```
977 Пустое тело функции.
```

<a id="sym-1213381"></a>

## FGenericPlatformMisc::InitTaggedStorage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 983 · function

```
void FGenericPlatformMisc::InitTaggedStorage(uint32 NumTags)
```

AST · строки 983–985

```
984 Пустое тело функции.
```

<a id="sym-1213382"></a>

## FGenericPlatformMisc::ShutdownTaggedStorage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 990 · function

```
void FGenericPlatformMisc::ShutdownTaggedStorage()
```

AST · строки 990–992

```
991 Пустое тело функции.
```

<a id="sym-1213383"></a>

## FGenericPlatformMisc::TagBuffer

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 997 · function

```
void FGenericPlatformMisc::TagBuffer(const char * Label,uint32 Category,const void * Buffer,size_t BufferSize)
```

AST · строки 997–999

```
998 Пустое тело функции.
```

<a id="sym-1213384"></a>

## FGenericPlatformMisc::SetStoredValues

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1010 · prototype

```
bool FGenericPlatformMisc::SetStoredValues(const FString & InStoreId,const FString & InSectionName,const TMap<FString,FString> & InKeyValues)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191255)

Комментарий исходника

```
Set the value for the given section and key in the platform specific key->value store
 Note: The key->value store is user-specific, but may be used to share data between different applications for the same user

 @param	InStoreId			The name used to identify the store you want to use (eg, MyGame)
@param	InSectionName		The section that this key->value pair is placed within (can contain / separators, eg UserDetails/AccountInfo)
@param	InKeyValues			The mapping of key->value pairs to set
@return	bool				true if the value was set correctly, false if not
```

<a id="sym-1213385"></a>

## FGenericPlatformMisc::SetStoredValue

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1022 · prototype

```
bool FGenericPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191256)

Комментарий исходника

```
Set the value for the given section and key in the platform specific key->value store
 Note: The key->value store is user-specific, but may be used to share data between different applications for the same user

 @param	InStoreId			The name used to identify the store you want to use (eg, MyGame)
@param	InSectionName		The section that this key->value pair is placed within (can contain / separators, eg UserDetails/AccountInfo)
@param	InKeyName			The name of the key to set the value for
@param	InValue				The value to set
@return	bool				true if the value was set correctly, false if not
```

<a id="sym-1213386"></a>

## FGenericPlatformMisc::GetStoredValue

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1034 · prototype

```
bool FGenericPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191257)

Комментарий исходника

```
Get the value for the given section and key from the platform specific key->value store
 Note: The key->value store is user-specific, but may be used to share data between different applications for the same user

 @param	InStoreId			The name used to identify the store you want to use (eg, MyGame)
@param	InSectionName		The section that this key->value pair is placed within (can contain / separators, eg UserDetails/AccountInfo)
@param	InKeyName			The name of the key to get the value for
@param	OutValue			The value found
@return	bool				true if the entry was found (and OutValue contains the result), false if not
```

<a id="sym-1213387"></a>

## FGenericPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1045 · prototype

```
bool FGenericPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191258)

Комментарий исходника

```
Deletes value for the given section and key in the platform specific key->value store
 Note: The key->value store is user-specific, but may be used to share data between different applications for the same user

 @param	InStoreId			The name used to identify the store you want to use (eg, MyGame)
@param	InSectionName		The section that this key->value pair is placed within (can contain / separators, eg UserDetails/AccountInfo)
@param	InKeyName			The name of the key to set the value for
@return	bool				true if the value was deleted correctly, false if not found or couldn't delete
```

<a id="sym-1213388"></a>

## FGenericPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1055 · prototype

```
bool FGenericPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191259)

Комментарий исходника

```
Deletes the given section and its contained values in the platform specific key->value store
 Note: The key->value store is user-specific, but may be used to share data between different applications for the same user

 @param	InStoreId			The name used to identify the store you want to use (eg, MyGame)
@param	InSectionName		The section to delete.
@return	bool				true if the section was deleted, false if not found or couldn't delete
```

<a id="sym-1213389"></a>

## FGenericPlatformMisc::LowLevelOutputDebugString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1058 · prototype

```
void FGenericPlatformMisc::LowLevelOutputDebugString(const TCHAR * Message)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191260)

Комментарий исходника

```
Sends a message to a remote tool, and debugger consoles
```

<a id="sym-1213390"></a>

## FGenericPlatformMisc::LowLevelOutputDebugStringf

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1059 · prototype

```
void VARARGS FGenericPlatformMisc::LowLevelOutputDebugStringf(const TCHAR * Format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1213391"></a>

## FGenericPlatformMisc::IsLowLevelOutputDebugStringStructured

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1062 · prototype

```
bool FGenericPlatformMisc::IsLowLevelOutputDebugStringStructured()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191262)

Комментарий исходника

```
Whether LowLevelOutputDebugString[f] can receive structured output as lines of JSON.
```

<a id="sym-1213392"></a>

## FGenericPlatformMisc::SetUTF8Output

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1065 · prototype

```
void FGenericPlatformMisc::SetUTF8Output()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191263)

Комментарий исходника

```
Sets the default output to UTF8
```

<a id="sym-1213393"></a>

## FGenericPlatformMisc::LocalPrint

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1068 · prototype

```
void FGenericPlatformMisc::LocalPrint(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191264)

Комментарий исходника

```
Prints string to the default output
```

<a id="sym-1213394"></a>

## FGenericPlatformMisc::IsLocalPrintThreadSafe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1071 · function

```
bool FGenericPlatformMisc::IsLocalPrintThreadSafe()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1071–1071

```
1071 Возвращает false
```

<a id="sym-1213395"></a>

## FGenericPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1077 · prototype

```
bool FGenericPlatformMisc::HasSeparateChannelForDebugOutput()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191265)

Комментарий исходника

```
Whether the platform has a separate debug channel to stdout (eg. OutputDebugString on Windows). Used to suppress messages being output twice
if both go to the same place.
```

<a id="sym-1213396"></a>

## FGenericPlatformMisc::RequestExit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1086 · prototype

```
void FGenericPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191266)

Комментарий исходника

```
Requests application exit.

@param	Force	If true, perform immediate exit (dangerous because config code isn't flushed, etc).
			  If false, request clean main-loop exit from the platform specific code.
@param	CallSite a diagnostic message identifying the callsite.
```

<a id="sym-1213397"></a>

## FGenericPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1096 · prototype

```
void FGenericPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191269)

Комментарий исходника

```
Requests application exit with a specified return code. Name is different from RequestExit() so overloads of just one of functions are possible.

@param	Force 	   If true, perform immediate exit (dangerous because config code isn't flushed, etc).
				 If false, request clean main-loop exit from the platform specific code.
@param   ReturnCode This value will be returned from the program (on the platforms where it's possible). Limited to 0-255 to conform with POSIX.
@param	CallSite a diagnostic message identifying the callsite.
```

<a id="sym-1213398"></a>

## FGenericPlatformMisc::RestartApplication

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1102 · prototype

```
bool FGenericPlatformMisc::RestartApplication()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191268)

Комментарий исходника

```
Requests application to restart
```

<a id="sym-1213399"></a>

## FGenericPlatformMisc::RestartApplicationWithCmdLine

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1107 · prototype

```
bool FGenericPlatformMisc::RestartApplicationWithCmdLine(const char * CmdLine)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191267)

Комментарий исходника

```
Requests application to restart appending the passed in CmdLine to the restart
```

<a id="sym-1213400"></a>

## FGenericPlatformMisc::GetSystemErrorMessage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1116 · prototype

```
const TCHAR * FGenericPlatformMisc::GetSystemErrorMessage(TCHAR * OutBuffer,int32 BufferCount,int32 Error)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191270)

Комментарий исходника

```
Returns the last system error code in string form.  NOTE: Only one return value is valid at a time!

@param OutBuffer the buffer to be filled with the error message
@param BufferLength the size of the buffer in character count
@param Error the error code to convert to string form
```

<a id="sym-1213401"></a>

## FGenericPlatformMisc::CreateGuid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1119 · prototype

```
void FGenericPlatformMisc::CreateGuid(struct FGuid & Result)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191271)

Комментарий исходника

```
Create a new globally unique identifier. *
```

<a id="sym-1213402"></a>

## FGenericPlatformMisc::MessageBoxExt

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1128 · prototype

```
EAppReturnType::Type FGenericPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191273)

Комментарий исходника

```
Show a message box if possible, otherwise print a message and return the default
@param MsgType What sort of options are provided
@param Text Specific message
@param Caption String indicating the title of the message box
@return Very strange convention...not really EAppReturnType, see implementation
```

<a id="sym-1213403"></a>

## FGenericPlatformMisc::CommandLineCommands

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1134 · function

```
bool FGenericPlatformMisc::CommandLineCommands()
```

AST · строки 1134–1137

```
1136 Возвращает 1
```

<a id="sym-1213404"></a>

## FGenericPlatformMisc::Is64bitOperatingSystem

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1145 · function

```
bool FGenericPlatformMisc::Is64bitOperatingSystem()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1145–1148

```
1147 Возвращает true
```

<a id="sym-1213405"></a>

## FGenericPlatformMisc::IsValidAbsolutePathFormat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1155 · function

```
bool FGenericPlatformMisc::IsValidAbsolutePathFormat(const FString & Path)
```

AST · строки 1155–1158

```
1157 Возвращает 1
```

<a id="sym-1213406"></a>

## FGenericPlatformMisc::NormalizePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1164 · function

```
void FGenericPlatformMisc::NormalizePath(FString & InPath)
```

AST · строки 1164–1166

```
1165 Пустое тело функции.
```

<a id="sym-1213407"></a>

## FGenericPlatformMisc::NormalizePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1172 · function

```
void FGenericPlatformMisc::NormalizePath(FStringBuilderBase & InPath)
```

AST · строки 1172–1174

```
1173 Пустое тело функции.
```

<a id="sym-1213408"></a>

## FGenericPlatformMisc::GetDefaultPathSeparator

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1179 · prototype

```
const TCHAR * FGenericPlatformMisc::GetDefaultPathSeparator()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191323)

Комментарий исходника

```
@return platform specific path separator.
```

<a id="sym-1213409"></a>

## FGenericPlatformMisc::UseRenderThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1186 · prototype

```
bool FGenericPlatformMisc::UseRenderThread()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191309)

Комментарий исходника

```
Checks if platform wants to use a rendering thread on current device

@return true if allowed, false if shouldn't use a separate rendering thread
```

<a id="sym-1213410"></a>

## FGenericPlatformMisc::AllowAudioThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1193 · function

```
bool FGenericPlatformMisc::AllowAudioThread()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1193–1197

```
1196 Возвращает true
```

<a id="sym-1213411"></a>

## FGenericPlatformMisc::AllowThreadHeartBeat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1204 · prototype

```
bool FGenericPlatformMisc::AllowThreadHeartBeat()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191310)

Комментарий исходника

```
Checks if platform wants to allow the thread heartbeat hang detection

@return true if allows, false if shouldn't allow thread heartbeat hang detection
```

<a id="sym-1213412"></a>

## FGenericPlatformMisc::NumberOfCores

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1209 · prototype

```
int32 FGenericPlatformMisc::NumberOfCores()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191311)

Комментарий исходника

```
return the number of hardware CPU cores
```

<a id="sym-1213413"></a>

## FGenericPlatformMisc::GetProcessorGroupDesc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1214 · prototype

```
const FProcessorGroupDesc & FGenericPlatformMisc::GetProcessorGroupDesc()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191316)

Комментарий исходника

```
@return a description of all the groups in the current system and their affinities
```

<a id="sym-1213414"></a>

## FGenericPlatformMisc::NumberOfCoresIncludingHyperthreads

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1219 · prototype

```
int32 FGenericPlatformMisc::NumberOfCoresIncludingHyperthreads()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191312)

Комментарий исходника

```
return the number of logical CPU cores
```

<a id="sym-1213415"></a>

## FGenericPlatformMisc::NumberOfWorkerThreadsToSpawn

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1224 · prototype

```
int32 FGenericPlatformMisc::NumberOfWorkerThreadsToSpawn()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191317)

Комментарий исходника

```
Return the number of worker threads we should spawn, based on number of cores
```

<a id="sym-1213416"></a>

## FGenericPlatformMisc::NumberOfIOWorkerThreadsToSpawn

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1229 · prototype

```
int32 FGenericPlatformMisc::NumberOfIOWorkerThreadsToSpawn()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191318)

Комментарий исходника

```
Return the number of worker threads we should spawn to service IO, NOT based on number of cores
```

<a id="sym-1213417"></a>

## FGenericPlatformMisc::GetPlatformSpecificAsyncIOSystem

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1234 · function

```
struct:FAsyncIOSystemBase * FGenericPlatformMisc::GetPlatformSpecificAsyncIOSystem()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1234–1237

```
1236 Возвращает nullptr
```

<a id="sym-1213418"></a>

## FGenericPlatformMisc::GetPlatformFeaturesModuleName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1240 · function

```
const TCHAR * FGenericPlatformMisc::GetPlatformFeaturesModuleName()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1240–1244

```
1243 Возвращает nullptr
```

<a id="sym-1213419"></a>

## FGenericPlatformMisc::RootDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1247 · prototype

```
const TCHAR * FGenericPlatformMisc::RootDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191274)

Комментарий исходника

```
Get the application root directory.
```

<a id="sym-1213420"></a>

## FGenericPlatformMisc::GetAdditionalRootDirectories

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1250 · prototype

```
TArray<FString> FGenericPlatformMisc::GetAdditionalRootDirectories()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191275)

Комментарий исходника

```
get additional directories which can be considered as root directories
```

<a id="sym-1213421"></a>

## FGenericPlatformMisc::AddAdditionalRootDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1252 · prototype

```
void FGenericPlatformMisc::AddAdditionalRootDirectory(const FString & RootDir)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191277)

Комментарий исходника

```
add an additional root directory
```

<a id="sym-1213422"></a>

## FGenericPlatformMisc::EngineDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1255 · prototype

```
const TCHAR * FGenericPlatformMisc::EngineDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191279)

Комментарий исходника

```
Get the engine directory
```

<a id="sym-1213423"></a>

## FGenericPlatformMisc::LaunchDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1258 · prototype

```
const TCHAR * FGenericPlatformMisc::LaunchDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191281)

Комментарий исходника

```
Get the directory the application was launched from (useful for commandline utilities)
```

<a id="sym-1213424"></a>

## FGenericPlatformMisc::CacheLaunchDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1261 · prototype

```
void FGenericPlatformMisc::CacheLaunchDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191280)

Комментарий исходника

```
Function to store the current working directory for use with LaunchDir()
```

<a id="sym-1213425"></a>

## FGenericPlatformMisc::ProjectDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1266 · prototype

```
const TCHAR * FGenericPlatformMisc::ProjectDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191290)

Комментарий исходника

```
Return the project directory
```

<a id="sym-1213426"></a>

## FGenericPlatformMisc::GetEngineAndProjectAbsoluteDirsFromExecutable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1272 · prototype

```
bool FGenericPlatformMisc::GetEngineAndProjectAbsoluteDirsFromExecutable(FString & OutProjectDir,FString & OutEngineDir)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191291)

Комментарий исходника

```
Return the engine and project directory based from the executable.
 This function would return different results than EngineDir and Project dir if for example -basedir is set on cmd line and/or pak files are used
```

<a id="sym-1213427"></a>

## FGenericPlatformMisc::CloudDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1277 · prototype

```
FString FGenericPlatformMisc::CloudDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191292)

Комментарий исходника

```
Return the CloudDir.  CloudDir can be per-user.
```

<a id="sym-1213428"></a>

## FGenericPlatformMisc::HasProjectPersistentDownloadDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1284 · function

```
bool FGenericPlatformMisc::HasProjectPersistentDownloadDir()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1284–1287

```
1286 Возвращает true
```

<a id="sym-1213429"></a>

## FGenericPlatformMisc::CheckPersistentDownloadStorageSpaceAvailable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1292 · prototype

```
bool FGenericPlatformMisc::CheckPersistentDownloadStorageSpaceAvailable(uint64 BytesRequired,bool bAttemptToUseUI)
```

Комментарий исходника

```
Ensure that there enough space in the persistent download dir. Returns true if there is sufficient space.
 If there is insufficient space and bAttemptToUseUI is true, the function will return false and the user may be prompted to clear space
```

<a id="sym-1213430"></a>

## FGenericPlatformMisc::GamePersistentDownloadDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1300 · prototype

```
const TCHAR * FGenericPlatformMisc::GamePersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191293)

Комментарий исходника

```
Return the GamePersistentDownloadDir.
On some platforms, returns the writable directory for downloaded data that persists across play sessions.
This dir is always per-game.
```

<a id="sym-1213431"></a>

## FGenericPlatformMisc::GameTemporaryDownloadDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1305 · prototype

```
const TCHAR * FGenericPlatformMisc::GameTemporaryDownloadDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191294)

Комментарий исходника

```
Return the temporary directory
```

<a id="sym-1213432"></a>

## FGenericPlatformMisc::GeneratedConfigDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1307 · prototype

```
const TCHAR * FGenericPlatformMisc::GeneratedConfigDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191295)

<a id="sym-1213433"></a>

## FGenericPlatformMisc::GetUBTPlatform

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1309 · prototype

```
const TCHAR * FGenericPlatformMisc::GetUBTPlatform()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191296)

<a id="sym-1213434"></a>

## FGenericPlatformMisc::GetUBTTarget

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1311 · prototype

```
const TCHAR * FGenericPlatformMisc::GetUBTTarget()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191297)

<a id="sym-1213435"></a>

## FGenericPlatformMisc::GetUBTArchitecture

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1313 · prototype

```
const TCHAR * FGenericPlatformMisc::GetUBTArchitecture()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191298)

<a id="sym-1213436"></a>

## FGenericPlatformMisc::SetUBTTargetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1315 · prototype

```
void FGenericPlatformMisc::SetUBTTargetName(const TCHAR * InTargetName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191302)

<a id="sym-1213437"></a>

## FGenericPlatformMisc::GetUBTTargetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1316 · prototype

```
const TCHAR * FGenericPlatformMisc::GetUBTTargetName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191303)

<a id="sym-1213438"></a>

## FGenericPlatformMisc::GetNullRHIShaderFormat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1323 · prototype

```
const TCHAR * FGenericPlatformMisc::GetNullRHIShaderFormat()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191282)

Комментарий исходника

```
Determines the shader format for the platform

@return	Returns the shader format to be used by that platform
```

<a id="sym-1213439"></a>

## FGenericPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1330 · prototype

```
IPlatformChunkInstall * FGenericPlatformMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191283)

Комментарий исходника

```
Returns the platform specific chunk based install interface

@return	Returns the platform specific chunk based install implementation
```

<a id="sym-1213440"></a>

## FGenericPlatformMisc::GetPlatformCompression

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1337 · prototype

```
IPlatformCompression * FGenericPlatformMisc::GetPlatformCompression()
```

Комментарий исходника

```
Returns the platform specific compression interface

@return Returns the platform specific compression interface
```

<a id="sym-1213441"></a>

## FGenericPlatformMisc::GetPlatformHostCommunication

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1344 · prototype

```
IPlatformHostCommunication & FGenericPlatformMisc::GetPlatformHostCommunication()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191284)

Комментарий исходника

```
Returns the platform specific interface for communication with processes running on the host pc.

@return Returns the platform specific host communication interface.
```

<a id="sym-1213442"></a>

## FGenericPlatformMisc::IsPreferredInputDevice

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1355 · prototype

```
bool FGenericPlatformMisc::IsPreferredInputDevice(const TCHAR * DeviceName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191285)

Комментарий исходника

```
If bEnablePreferredInputAPIPreferences is enabled, then check if the given input device is
"Preferred" by the user. If a null device name is given, then this function will always treat 
that as a preferred API and return true.

@param DeviceName	The name of the input device API to check if it is preferred. This should come from
					an IInputDeviceModule::GetPreferredDeviceAPIString call.
@return True if the given input device API is preferred.
```

<a id="sym-1213443"></a>

## FGenericPlatformMisc::SetPreferredInputDevices

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1365 · prototype

```
void FGenericPlatformMisc::SetPreferredInputDevices(const TCHAR * DeviceName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191286)

Комментарий исходника

```
Sets the [GamepadAPIPreference]PreferredAPI config value in the GGameUserSettingsIni ini to the
given value. This will then be used to determine if an input API is preferred on the next boot.

NOTE: This will not take affect immediately. An engine reboot is required to determine which input APIs should be created.

@param DeviceName The full comma-separated list of preferred input APIs this application should use.
```

<a id="sym-1213444"></a>

## FGenericPlatformMisc::ResetPreferredInputDevicesToDefault

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1372 · prototype

```
void FGenericPlatformMisc::ResetPreferredInputDevicesToDefault()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191287)

Комментарий исходника

```
Resets the users [GamepadAPIPreference]PreferredAPI config value
and calls SetPreferredInputDevices with the project's default preferred
input API list if available.
```

<a id="sym-1213445"></a>

## FGenericPlatformMisc::GetCurrentPreferredInputDevices

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1377 · prototype

```
FString FGenericPlatformMisc::GetCurrentPreferredInputDevices()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191288)

Комментарий исходника

```
@return A comma-separated string value which represents a list of the preferred input APIs.
```

<a id="sym-1213446"></a>

## FGenericPlatformMisc::OsExecute

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1387 · function

```
bool FGenericPlatformMisc::OsExecute(const TCHAR * CommandType,const TCHAR * Command,const TCHAR * CommandLine=NULL)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1387–1390

```
1389 Возвращает false
```

<a id="sym-1213447"></a>

## FGenericPlatformMisc::IsPackagedForDistribution

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1395 · function

```
bool FGenericPlatformMisc::IsPackagedForDistribution()
```

AST · строки 1395–1402

```
1397 Ветка препроцессора — #if UE_BUILD_SHIPPING
1398   Возвращает true
1399   Ветка препроцессора — #else
1400     Возвращает false
```

<a id="sym-1213448"></a>

## FGenericPlatformMisc::GetSHA256Signature

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1414 · prototype

```
bool FGenericPlatformMisc::GetSHA256Signature(const void * Data,uint32 ByteSize,FSHA256Signature & OutSignature)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191324)

Комментарий исходника

```
Generates the SHA256 signature of the given data.


@param Data Pointer to the beginning of the data to hash
@param Bytesize Size of the data to has, in bytes.
@param OutSignature Output Structure to hold the computed signature.

@return whether the hash was computed successfully
```

<a id="sym-1213449"></a>

## FGenericPlatformMisc::GetDefaultLanguage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1424 · prototype

```
FString FGenericPlatformMisc::GetDefaultLanguage()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191325)

Комментарий исходника

```
Get the default language (for localization) used by this platform.
@note This is typically the same as GetDefaultLocale unless the platform distinguishes between the two.
@note This should be returned in IETF language tag form:
 - A two-letter ISO 639-1 language code (eg, "zh").
 - An optional four-letter ISO 15924 script code (eg, "Hans").
 - An optional two-letter ISO 3166-1 country code (eg, "CN").
```

<a id="sym-1213450"></a>

## FGenericPlatformMisc::GetDefaultLocale

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1433 · prototype

```
FString FGenericPlatformMisc::GetDefaultLocale()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191326)

Комментарий исходника

```
Get the default locale (for internationalization) used by this platform.
@note This should be returned in IETF language tag form:
 - A two-letter ISO 639-1 language code (eg, "zh").
 - An optional four-letter ISO 15924 script code (eg, "Hans").
 - An optional two-letter ISO 3166-1 country code (eg, "CN").
```

<a id="sym-1213451"></a>

## FGenericPlatformMisc::GetTimeZoneId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1439 · prototype

```
FString FGenericPlatformMisc::GetTimeZoneId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191327)

Комментарий исходника

```
Get the timezone identifier for this platform, or an empty string if the default timezone calculation will work.
@note This should return either an Olson timezone (eg, "America/Los_Angeles") or an offset from GMT/UTC (eg, "GMT-8:00").
```

<a id="sym-1213452"></a>

## FGenericPlatformMisc::Exec

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1449 · function

```
bool FGenericPlatformMisc::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1449–1452

```
1451 Возвращает false
```

<a id="sym-1213453"></a>

## FGenericPlatformMisc::GetFileManagerName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1455 · prototype

```
FText FGenericPlatformMisc::GetFileManagerName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191331)

Комментарий исходника

```
@return Get the name of the platform specific file manager (eg, Explorer on Windows, Finder on OS X)
```

<a id="sym-1213454"></a>

## FGenericPlatformMisc::SupportsMultithreadedFileHandles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1458 · function

```
bool FGenericPlatformMisc::SupportsMultithreadedFileHandles()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1458–1461

```
1460 Возвращает true
```

<a id="sym-1213455"></a>

## FGenericPlatformMisc::SetShouldPromptForRemoteDebugging

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1464 · function

```
void FGenericPlatformMisc::SetShouldPromptForRemoteDebugging(bool bInShouldPrompt)
```

Выполняет присваивание bShouldPromptForRemoteDebugging из bInShouldPrompt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1464–1467

```
1466 Записывает в bShouldPromptForRemoteDebugging значение bInShouldPrompt
```

<a id="sym-1213456"></a>

## FGenericPlatformMisc::SetShouldPromptForRemoteDebugOnEnsure

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1469 · function

```
void FGenericPlatformMisc::SetShouldPromptForRemoteDebugOnEnsure(bool bInShouldPrompt)
```

Выполняет присваивание bPromptForRemoteDebugOnEnsure из bInShouldPrompt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1469–1472

```
1471 Записывает в bPromptForRemoteDebugOnEnsure значение bInShouldPrompt
```

<a id="sym-1213457"></a>

## FGenericPlatformMisc::IsEnsureAllowed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1481 · prototype

```
bool FGenericPlatformMisc::IsEnsureAllowed()
```

[Разбор связанной реализации](symbols-1214.md#sym-1213458)

<a id="sym-1213458"></a>

## FGenericPlatformMisc::IsEnsureAllowed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1483 · function

```
bool FGenericPlatformMisc::IsEnsureAllowed()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1483–1483

```
1483 Возвращает true
```

<a id="sym-1213459"></a>

## FGenericPlatformMisc::UpdateHotfixableEnsureSettings

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1490 · prototype

```
void FGenericPlatformMisc::UpdateHotfixableEnsureSettings()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191329)

<a id="sym-1213460"></a>

## FGenericPlatformMisc::UpdateHotfixableEnsureSettings

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1492 · function

```
void FGenericPlatformMisc::UpdateHotfixableEnsureSettings()
```

AST · строки 1492–1492

```
1492 Пустое тело функции.
```

<a id="sym-1213461"></a>

## FGenericPlatformMisc::TickHotfixables

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1498 · prototype

```
void FGenericPlatformMisc::TickHotfixables()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191330)

Комментарий исходника

```
Ticks values that can be hotfixable in the config.
```

<a id="sym-1213462"></a>

## FGenericPlatformMisc::PromptForRemoteDebugging

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1500 · function

```
void FGenericPlatformMisc::PromptForRemoteDebugging(bool bIsEnsure)
```

AST · строки 1500–1502

```
1501 Пустое тело функции.
```

<a id="sym-1213463"></a>

## FGenericPlatformMisc::Prefetch

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1504 · function

```
void FGenericPlatformMisc::Prefetch(const void * Ptr)
```

AST · строки 1504–1520

```
1506 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
1507   Вызывает _mm_prefetch(static_cast<const char*>(Ptr), _MM_HINT_T0)
1508   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
1509     Ветка препроцессора — # if PLATFORM_COMPILER_MSVC
1510       Вызывает __prefetch(Ptr)
1511       Ветка препроцессора — # else
1512         Операция — __asm__ __volatile__("prfm pldl1keep, [%[ptr]]\n" ::[ptr] "r"(Ptr) : )
1514     Ветка препроцессора — #else
1518       Вызывает UE_FORCE_CRASH()
```

<a id="sym-1213464"></a>

## FGenericPlatformMisc::Prefetch

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1522 · function

```
void FGenericPlatformMisc::Prefetch(const void * Ptr,int32 Offset)
```

AST · строки 1522–1525

```
1524 Вызывает Prefetch(reinterpret_cast<const void*>(reinterpret_cast<UPTRINT>(Ptr) + Offset))
```

<a id="sym-1213465"></a>

## FGenericPlatformMisc::PrefetchBlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1527 · function

```
void FGenericPlatformMisc::PrefetchBlock(const void * Ptr,int32 NumBytes)
```

AST · строки 1527–1534

```
1530 Цикл — for (int32 Line = 0, NumLines = (NumBytes + PLATFORM_CACHE_LINE_SIZE - 1) / PLATFORM_CACHE_LINE_SIZE; Line < NumLines; ++Line)
1532   Вызывает Prefetch(Ptr, Line * PLATFORM_CACHE_LINE_SIZE)
```

<a id="sym-1213466"></a>

## FGenericPlatformMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1541 · prototype

```
const TCHAR * FGenericPlatformMisc::GetDefaultDeviceProfileName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191304)

Комментарий исходника

```
Gets the default profile name. Used if there is no device profile specified

@return the default profile name.
```

<a id="sym-1213467"></a>

## FGenericPlatformMisc::GetBatteryLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1548 · function

```
int FGenericPlatformMisc::GetBatteryLevel()
```

AST · строки 1548–1551

```
1550 Возвращает -1
```

<a id="sym-1213468"></a>

## FGenericPlatformMisc::SetBrightness

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1553 · function

```
void FGenericPlatformMisc::SetBrightness(float bBright)
```

AST · строки 1553–1553

```
1553 Пустое тело функции.
```

<a id="sym-1213469"></a>

## FGenericPlatformMisc::GetBrightness

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1554 · function

```
float FGenericPlatformMisc::GetBrightness()
```

AST · строки 1554–1554

```
1554 Возвращает 1.0f
```

<a id="sym-1213470"></a>

## FGenericPlatformMisc::SupportsBrightness

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1555 · function

```
bool FGenericPlatformMisc::SupportsBrightness()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1555–1555

```
1555 Возвращает false
```

<a id="sym-1213471"></a>

## FGenericPlatformMisc::IsInLowPowerMode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1557 · function

```
bool FGenericPlatformMisc::IsInLowPowerMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1557–1557

```
1557 Возвращает false
```

<a id="sym-1213472"></a>

## FGenericPlatformMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1565 · prototype

```
float FGenericPlatformMisc::GetDeviceTemperatureLevel()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191305)

Комментарий исходника

```
Returns the current device temperature level.
Level is a relative value that is platform dependent. Lower is cooler, higher is warmer.
Level of -1 means Unimplemented.
```

<a id="sym-1213473"></a>

## FGenericPlatformMisc::GetDeviceTemperature

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1575 · prototype

```
float FGenericPlatformMisc::GetDeviceTemperature()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191306)

Комментарий исходника

```
Returns the current device temperature in degrees Celcius.
Keep in mind that no specific temperature probe position can be assumed.  It will vary across platforms and devices.
Inspecting the platform implementation might yeild more information about this stat or more detailed platform specific stats.
-1.0 is returned for a platform that does not support this measure at all.
A platform that does support it, but is not currently providing data may return -1 or 0.  
Theoretically -1 and 0 could be real temperatures...
```

<a id="sym-1213474"></a>

## FGenericPlatformMisc::GetDeviceThermalState

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1583 · prototype

```
EDeviceThermalState FGenericPlatformMisc::GetDeviceThermalState()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191307)

Комментарий исходника

```
Returns the current device thermal state, which is a cross platform qualitative representation of the device's heat status.
Briefly EDeviceThermalState::None (0) is the ideal state, EDeviceThermalState::Severe+ (3) is where serious throttling will start.
See EDeviceThermalState and device specific implemetations for details.
-1.0 is returned for a platform that does not support this measure at all.
```

<a id="sym-1213475"></a>

## FGenericPlatformMisc::SetOverrideProjectDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1588 · prototype

```
void FGenericPlatformMisc::SetOverrideProjectDir(const FString & InOverrideDir)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191308)

Комментарий исходника

```
Allows a game/program/etc to control the game directory in a special place (for instance, monolithic programs that don't have .uprojects)
```

<a id="sym-1213476"></a>

## FGenericPlatformMisc::SetOverrideGameDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1591 · function

```
void FGenericPlatformMisc::SetOverrideGameDir(const FString & InOverrideDir)
```

Возвращает результат SetOverrideProjectDir с аргументами InOverrideDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1591–1591

```
1591 Возвращает SetOverrideProjectDir(InOverrideDir)
```

<a id="sym-1213477"></a>

## FGenericPlatformMisc::GetValidTargetPlatforms

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1597 · prototype

```
void FGenericPlatformMisc::GetValidTargetPlatforms(TArray<FString> & TargetPlatformNames)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191319)

Комментарий исходника

```
Return an ordered list of target platforms this runtime can support (ie Android_DXT, Android
would mean that it prefers Android_DXT, but can use Android as well)
```

<a id="sym-1213478"></a>

## FGenericPlatformMisc::GetPlatformUserForUserIndex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1605 · prototype

```
FPlatformUserId FGenericPlatformMisc::GetPlatformUserForUserIndex(int32 LocalUserIndex)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191320)

Комментарий исходника

```
Converts from a local user index to a FPlatformUserId

@param LocalUserIndex	A logical index where 0 should always be a valid user
@returns					A platform-allocated opaque user id, or PLATFORMUSERID_NONE
```

<a id="sym-1213479"></a>

## FGenericPlatformMisc::GetUserIndexForPlatformUser

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1613 · prototype

```
int32 FGenericPlatformMisc::GetUserIndexForPlatformUser(FPlatformUserId PlatformUser)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191321)

Комментарий исходника

```
Converts from a FPlatformUserId to local user index

@param LocalUserIndex	A platform-allocated opaque user id
@returns					A valid logical index, or INDEX_NONE
```

<a id="sym-1213480"></a>

## FGenericPlatformMisc::GetUseVirtualJoysticks

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1618 · function

```
bool FGenericPlatformMisc::GetUseVirtualJoysticks()
```

AST · строки 1618–1621

```
1620 Возвращает PLATFORM_HAS_TOUCH_MAIN_SCREEN
```

<a id="sym-1213481"></a>

## FGenericPlatformMisc::SupportsTouchInput

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1623 · function

```
bool FGenericPlatformMisc::SupportsTouchInput()
```

AST · строки 1623–1626

```
1625 Возвращает PLATFORM_HAS_TOUCH_MAIN_SCREEN
```

<a id="sym-1213482"></a>

## FGenericPlatformMisc::SupportsForceTouchInput

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1628 · function

```
bool FGenericPlatformMisc::SupportsForceTouchInput()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1628–1631

```
1630 Возвращает false
```

<a id="sym-1213483"></a>

## FGenericPlatformMisc::ShouldDisplayTouchInterfaceOnFakingTouchEvents

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1633 · function

```
bool FGenericPlatformMisc::ShouldDisplayTouchInterfaceOnFakingTouchEvents()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1633–1637

```
1636 Возвращает true
```

<a id="sym-1213484"></a>

## FGenericPlatformMisc::DesktopTouchScreen

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1639 · function

```
bool FGenericPlatformMisc::DesktopTouchScreen()
```

AST · строки 1639–1646

```
1641 Ветка препроцессора — #if PLATFORM_DESKTOP
1642   Возвращает true
1643   Ветка препроцессора — #else
1644     Возвращает false
```

<a id="sym-1213485"></a>

## FGenericPlatformMisc::FullscreenSameAsWindowedFullscreen

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1648 · function

```
bool FGenericPlatformMisc::FullscreenSameAsWindowedFullscreen()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1648–1654

```
1653 Возвращает false
```

<a id="sym-1213486"></a>

## FGenericPlatformMisc::GetVolumeButtonsHandledBySystem

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1659 · function

```
bool FGenericPlatformMisc::GetVolumeButtonsHandledBySystem()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1659–1662

```
1661 Возвращает true
```

<a id="sym-1213487"></a>

## FGenericPlatformMisc::SetVolumeButtonsHandledBySystem

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1667 · function

```
void FGenericPlatformMisc::SetVolumeButtonsHandledBySystem(bool enabled)
```

AST · строки 1667–1668

```
1668 Пустое тело функции.
```

<a id="sym-1213488"></a>

## FGenericPlatformMisc::GetSystemFontBytes

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1671 · prototype

```
TArray<uint8> FGenericPlatformMisc::GetSystemFontBytes()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191322)

Комментарий исходника

```
@return Memory representing a true type or open type font provided by the platform as a default font for unreal to consume; empty array if the default font failed to load.
```

<a id="sym-1213489"></a>

## FGenericPlatformMisc::HasActiveWiFiConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1676 · function

```
bool FGenericPlatformMisc::HasActiveWiFiConnection()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1676–1679

```
1678 Возвращает false
```

<a id="sym-1213490"></a>

## FGenericPlatformMisc::GetNetworkConnectionStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1684 · prototype

```
ENetworkConnectionStatus FGenericPlatformMisc::GetNetworkConnectionStatus()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191210)

Комментарий исходника

```
Returns the current status for the network connection
```

<a id="sym-1213491"></a>

## FGenericPlatformMisc::SetNetworkConnectionStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1689 · prototype

```
void FGenericPlatformMisc::SetNetworkConnectionStatus(ENetworkConnectionStatus NewNetworkConnectionStatus)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191211)

Комментарий исходника

```
Updates the current status for the network connection
```

<a id="sym-1213492"></a>

## FGenericPlatformMisc::NetworkConnectionTypeToStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1695 · function

```
ENetworkConnectionStatus FGenericPlatformMisc::NetworkConnectionTypeToStatus(ENetworkConnectionType ConnectionType)
```

AST · строки 1695–1711

```
1697 Выбор ветви — switch (ConnectionType)
1699   Ветка ENetworkConnectionType::None
1700   Ветка ENetworkConnectionType::AirplaneMode
1701     Возвращает ENetworkConnectionStatus::Disabled
1702   Ветка ENetworkConnectionType::Cell
1703   Ветка ENetworkConnectionType::WiFi
1704   Ветка ENetworkConnectionType::WiMAX
1705   Ветка ENetworkConnectionType::Bluetooth
1706   Ветка ENetworkConnectionType::Ethernet
1707   Ветка ENetworkConnectionType::Unknown
1708   Ветка default
1709     Возвращает ENetworkConnectionStatus::Connected
```

<a id="sym-1213493"></a>

## FGenericPlatformMisc::GetNetworkConnectionType

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1716 · function

```
ENetworkConnectionType FGenericPlatformMisc::GetNetworkConnectionType()
```

AST · строки 1716–1719

```
1718 Возвращает ENetworkConnectionType::Unknown
```

<a id="sym-1213494"></a>

## FGenericPlatformMisc::IsDataSavingNetworkConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1721 · function

```
bool FGenericPlatformMisc::IsDataSavingNetworkConnection()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1721–1724

```
1723 Возвращает false
```

<a id="sym-1213495"></a>

## FGenericPlatformMisc::EnsureNetworkIfNecessary

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1726 · function

```
void FGenericPlatformMisc::EnsureNetworkIfNecessary()
```

AST · строки 1726–1726

```
1726 Пустое тело функции.
```

<a id="sym-1213496"></a>

## FGenericPlatformMisc::HasVariableHardware

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1731 · function

```
bool FGenericPlatformMisc::HasVariableHardware()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1731–1735

```
1734 Возвращает true
```

<a id="sym-1213497"></a>

## FGenericPlatformMisc::HasPlatformFeature

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1740 · function

```
bool FGenericPlatformMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1740–1743

```
1742 Возвращает false
```

<a id="sym-1213498"></a>

## FGenericPlatformMisc::IsDeviceGamingHandheld

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1748 · prototype

```
bool FGenericPlatformMisc::IsDeviceGamingHandheld()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191332)

Комментарий исходника

```
Returns whether the device is considered a gaming handheld device. It's not a dynamic property, the status is cached at startup.
```

<a id="sym-1213499"></a>

## FGenericPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1753 · prototype

```
bool FGenericPlatformMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191333)

Комментарий исходника

```
Returns whether the platform is running on battery power or not.
```

<a id="sym-1213500"></a>

## FGenericPlatformMisc::GetDeviceOrientation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1760 · prototype

```
EDeviceScreenOrientation FGenericPlatformMisc::GetDeviceOrientation()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191334)

Комментарий исходника

```
Returns the current orientation of the device: will be either Portrait, LandscapeLeft, PortraitUpsideDown or LandscapeRight.

@return An EDeviceScreenOrientation value.
```

<a id="sym-1213501"></a>

## FGenericPlatformMisc::GetAllowedDeviceOrientation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1770 · prototype

```
EDeviceScreenOrientation FGenericPlatformMisc::GetAllowedDeviceOrientation()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191335)

Комментарий исходника

```
Returns the allowed orientation of the device. This is NOT the same as GetDeviceOrientation, which only returns Portrait, LandscapeLeft, 
PortraitUpsideDown or LandscapeRight. The allowed orientation limits what orientation your device can have. So if you set the allowed orientation 
to LandscapeLeft, GetDeviceOrientation will only ever return LandscapeLeft. But if you set the allowed orientation to LandscapeSensor, you are actually 
restricting the allowed orientations to LandscapeLeft OR LandscapeRight (depending on the sensor), so GetDeviceOrientation might return LandscapeLeft OR LandscapeRight.

@return An EDeviceScreenOrientation value.
```

<a id="sym-1213502"></a>

## FGenericPlatformMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1775 · prototype

```
void FGenericPlatformMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191336)

Комментарий исходника

```
Change the allowed orientation of the device.
```

<a id="sym-1213503"></a>

## FGenericPlatformMisc::GetDeviceVolume

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1783 · prototype

```
int32 FGenericPlatformMisc::GetDeviceVolume()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191337)

Комментарий исходника

```
Returns the device volume if the device is capable of returning that information.
 -1 : Unknown
  0 : Muted
100 : Full Volume
```

<a id="sym-1213504"></a>

## FGenericPlatformMisc::GetMachineId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1791 · prototype

```
FGuid FGenericPlatformMisc::GetMachineId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191338)

Комментарий исходника

```
Get (or create) the unique ID used to identify this computer.
This is sort of a misnomer, as there will actually be one per user account on the operating system.
This is NOT based on a machine fingerprint.
```

<a id="sym-1213505"></a>

## FGenericPlatformMisc::GetLoginId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1805 · prototype

```
FString FGenericPlatformMisc::GetLoginId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191340)

Комментарий исходника

```
Returns a unique string associated with the login account of the current machine.
Implemented using persistent storage like the registry on window (using HKCU), so
is susceptible to anything that could reset or revert that storage if the ID is created,
which is generally during install or first run of the app.

Note: This is NOT a user or machine fingerprint, as multiple logins on the same machine will
not share the same ID, and it is not based on the hardware of the user. It is completely random and
non-identifiable.

@return a string containing the LoginID, or empty if not available.
```

<a id="sym-1213506"></a>

## FGenericPlatformMisc::GetEpicAccountId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1814 · prototype

```
FString FGenericPlatformMisc::GetEpicAccountId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191341)

Комментарий исходника

```
Get the Epic account ID for the user who last used the Launcher.

Note: This function is for Epic internal use only.  Do not use.

@return an empty string if the account ID was not present or it failed to read it for any reason.
```

<a id="sym-1213507"></a>

## FGenericPlatformMisc::GetDeviceTag

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1823 · prototype

```
FString FGenericPlatformMisc::GetDeviceTag()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191339)

Комментарий исходника

```
Get Device Tag of the device running the session.

Note: Gets from DeviceTag command line argument 

@return empty string or the value from DeviceTag argument.
```

<a id="sym-1213508"></a>

## FGenericPlatformMisc::GetOperatingSystemId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1829 · prototype

```
FString FGenericPlatformMisc::GetOperatingSystemId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191348)

Комментарий исходника

```
Gets a globally unique ID the represents a particular operating system install.
@returns an opaque string representing the ID, or an empty string if the platform doesn't support one.
```

<a id="sym-1213509"></a>

## FGenericPlatformMisc::GetConvertibleLaptopMode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1836 · prototype

```
EConvertibleLaptopMode FGenericPlatformMisc::GetConvertibleLaptopMode()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191342)

Комментарий исходника

```
Gets the current mode of convertible laptops, i.e. Laptop or Tablet.

@return The laptop mode, or Unknown if not known, or NotSupported if not a convertible laptop.
```

<a id="sym-1213510"></a>

## FGenericPlatformMisc::GetEngineMode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1841 · prototype

```
const TCHAR * FGenericPlatformMisc::GetEngineMode()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191343)

Комментарий исходника

```
Get a string description of the mode the engine was running in.
```

<a id="sym-1213511"></a>

## FGenericPlatformMisc::GetPreferredLanguages

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1847 · prototype

```
TArray<FString> FGenericPlatformMisc::GetPreferredLanguages()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191344)

Комментарий исходника

```
Returns an array of the user's preferred languages in order of preference
@return An array of language IDs ordered from most preferred to least
```

<a id="sym-1213512"></a>

## FGenericPlatformMisc::GetLocalCurrencyCode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1853 · prototype

```
FString FGenericPlatformMisc::GetLocalCurrencyCode()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191345)

Комментарий исходника

```
Returns the currency code associated with the device's locale
@return the currency code associated with the device's locale
```

<a id="sym-1213513"></a>

## FGenericPlatformMisc::GetLocalCurrencySymbol

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1859 · prototype

```
FString FGenericPlatformMisc::GetLocalCurrencySymbol()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191346)

Комментарий исходника

```
Returns the currency symbol associated with the device's locale
@return the currency symbol associated with the device's locale
```

<a id="sym-1213514"></a>

## FGenericPlatformMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1864 · prototype

```
void FGenericPlatformMisc::RegisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191349)

Комментарий исходника

```
Requests permission to send remote notifications to the user's device.
```

<a id="sym-1213515"></a>

## FGenericPlatformMisc::IsRegisteredForRemoteNotifications

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1869 · prototype

```
bool FGenericPlatformMisc::IsRegisteredForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191350)

Комментарий исходника

```
Returns whether or not the device has been registered to receive remote notifications.
```

<a id="sym-1213516"></a>

## FGenericPlatformMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1874 · prototype

```
void FGenericPlatformMisc::UnregisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191351)

Комментарий исходника

```
Requests unregistering from receiving remote notifications on the user's device.
```

<a id="sym-1213517"></a>

## FGenericPlatformMisc::RegisterAudioFocusChangedEventListener

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1879 · prototype

```
FDelegateHandle FGenericPlatformMisc::RegisterAudioFocusChangedEventListener(const FOnAudioFocusChangedDelegate Callback)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191352)

Комментарий исходника

```
Register an audio focus change listener
```

<a id="sym-1213518"></a>

## FGenericPlatformMisc::UnregisterAudioFocusChangedEventListener

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1884 · prototype

```
void FGenericPlatformMisc::UnregisterAudioFocusChangedEventListener(const FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191353)

Комментарий исходника

```
Unregister an audio focus change listener
```

<a id="sym-1213519"></a>

## FGenericPlatformMisc::GetPendingActivationProtocol

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1889 · prototype

```
FString FGenericPlatformMisc::GetPendingActivationProtocol()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191354)

Комментарий исходника

```
Returns activation protocol that's waiting to be broadcast
```

<a id="sym-1213520"></a>

## FGenericPlatformMisc::ShouldDisablePluginAtRuntime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1896 · function

```
bool FGenericPlatformMisc::ShouldDisablePluginAtRuntime(const FString & PluginName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1896–1899

```
1898 Возвращает false
```

<a id="sym-1213521"></a>

## FGenericPlatformMisc::PrepareMobileHaptics

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1905 · function

```
void FGenericPlatformMisc::PrepareMobileHaptics(EMobileHapticsType Type)
```

AST · строки 1905–1907

```
1906 Пустое тело функции.
```

<a id="sym-1213522"></a>

## FGenericPlatformMisc::TriggerMobileHaptics

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1913 · function

```
void FGenericPlatformMisc::TriggerMobileHaptics()
```

AST · строки 1913–1915

```
1914 Пустое тело функции.
```

<a id="sym-1213523"></a>

## FGenericPlatformMisc::ReleaseMobileHaptics

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1920 · function

```
void FGenericPlatformMisc::ReleaseMobileHaptics()
```

AST · строки 1920–1922

```
1921 Пустое тело функции.
```

<a id="sym-1213524"></a>

## FGenericPlatformMisc::ShareURL

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1927 · function

```
void FGenericPlatformMisc::ShareURL(const FString & URL,const FText & Description,int32 LocationHintX,int32 LocationHintY)
```

AST · строки 1927–1929

```
1928 Пустое тело функции.
```

<a id="sym-1213525"></a>

## FGenericPlatformMisc::SupportsDeviceCheckToken

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1931 · function

```
bool FGenericPlatformMisc::SupportsDeviceCheckToken()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1931–1934

```
1933 Возвращает false
```

<a id="sym-1213526"></a>

## FGenericPlatformMisc::RequestDeviceCheckToken

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1936 · prototype

```
bool FGenericPlatformMisc::RequestDeviceCheckToken(TFunction<void (const TArray<uint8> &)> QuerySucceededFunc,TFunction<void (const FString &,const FString &)> QueryFailedFunc)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191355)

<a id="sym-1213527"></a>

## FGenericPlatformMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1942 · prototype

```
FString FGenericPlatformMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191356)

Комментарий исходника

```
Loads a text file relative to the package root on platforms that distribute apps in package formats.
For other platforms, the path is relative to the root directory.
```

<a id="sym-1213528"></a>

## FGenericPlatformMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1944 · prototype

```
bool FGenericPlatformMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191357)

<a id="sym-1213529"></a>

## FGenericPlatformMisc::TearDown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1949 · prototype

```
void FGenericPlatformMisc::TearDown()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191358)

Комментарий исходника

```
Frees any memory retained by FGenericPlatformMisc.
```

<a id="sym-1213530"></a>

## FGenericPlatformMisc::ParseChunkIdPakchunkIndexMapping

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1951 · prototype

```
void FGenericPlatformMisc::ParseChunkIdPakchunkIndexMapping(TArray<FString> ChunkIndexRedirects,TMap<int32,int32> & OutMapping)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191359)

<a id="sym-1213531"></a>

## FGenericPlatformMisc::PumpMessagesOutsideMainLoop

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1953 · function

```
void FGenericPlatformMisc::PumpMessagesOutsideMainLoop()
```

AST · строки 1953–1955

```
1954 Пустое тело функции.
```

<a id="sym-1213532"></a>

## FGenericPlatformMisc::PumpMessagesForSlowTask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1957 · function

```
void FGenericPlatformMisc::PumpMessagesForSlowTask()
```

AST · строки 1957–1959

```
1958 Пустое тело функции.
```

<a id="sym-1213533"></a>

## FGenericPlatformMisc::PumpEssentialAppMessages

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1964 · function

```
void FGenericPlatformMisc::PumpEssentialAppMessages()
```

AST · строки 1964–1966

```
1965 Пустое тело функции.
```

<a id="sym-1213534"></a>

## FGenericPlatformMisc::HidePlatformStartupScreen

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1968 · function

```
void FGenericPlatformMisc::HidePlatformStartupScreen()
```

AST · строки 1968–1971

```
1969 Пустое тело функции.
```

<a id="sym-1213535"></a>

## FGenericPlatformMisc::UseHDRByDefault

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1973 · function

```
bool FGenericPlatformMisc::UseHDRByDefault()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1973–1976

```
1975 Возвращает false
```

<a id="sym-1213536"></a>

## FGenericPlatformMisc::ChooseHDRDeviceAndColorGamut

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1978 · function

```
void FGenericPlatformMisc::ChooseHDRDeviceAndColorGamut(uint32 DeviceId,uint32 DisplayNitLevel,EDisplayOutputFormat & OutputDevice,EDisplayColorGamut & ColorGamut)
```

AST · строки 1978–1980

```
1979 Пустое тело функции.
```

<a id="sym-1213537"></a>

## FGenericPlatformMisc::GetChunkIDFromPakchunkIndex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1982 · function

```
int32 FGenericPlatformMisc::GetChunkIDFromPakchunkIndex(int32 PakchunkIndex)
```

AST · строки 1982–1985

```
1984 Возвращает PakchunkIndex
```

<a id="sym-1213538"></a>

## FGenericPlatformMisc::GetPakFilenamePrefix

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1987 · prototype

```
FStringView FGenericPlatformMisc::GetPakFilenamePrefix()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191360)

<a id="sym-1213539"></a>

## FGenericPlatformMisc::GetPakchunkIndexFromPakFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1989 · prototype

```
int32 FGenericPlatformMisc::GetPakchunkIndexFromPakFile(FStringView InFilename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191361)

<a id="sym-1213540"></a>

## FGenericPlatformMisc::Expand16BitIndicesTo32BitOnLoad

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1991 · function

```
bool FGenericPlatformMisc::Expand16BitIndicesTo32BitOnLoad()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1991–1994

```
1993 Возвращает false
```

<a id="sym-1213541"></a>

## FGenericPlatformMisc::GetNetworkFileCustomData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 1999 · function

```
void FGenericPlatformMisc::GetNetworkFileCustomData(TMap<FString,FString> & OutCustomPlatformData)
```

AST · строки 1999–2001

```
2000 Пустое тело функции.
```

<a id="sym-1213542"></a>

## FGenericPlatformMisc::SupportsBackbufferSampling

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2003 · function

```
bool FGenericPlatformMisc::SupportsBackbufferSampling()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2003–2006

```
2005 Возвращает true
```

<a id="sym-1213543"></a>

## FGenericPlatformMisc::GetMaxRefreshRate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2011 · function

```
int32 FGenericPlatformMisc::GetMaxRefreshRate()
```

AST · строки 2011–2014

```
2013 Возвращает 60
```

<a id="sym-1213544"></a>

## FGenericPlatformMisc::GetMaxSupportedRefreshRate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2019 · function

```
int32 FGenericPlatformMisc::GetMaxSupportedRefreshRate()
```

Возвращает результат GetMaxRefreshRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2019–2022

```
2021 Возвращает GetMaxRefreshRate()
```

<a id="sym-1213545"></a>

## FGenericPlatformMisc::GetMaxSyncInterval

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2027 · function

```
int32 FGenericPlatformMisc::GetMaxSyncInterval()
```

AST · строки 2027–2031

```
2030 Возвращает MAX_int32
```

<a id="sym-1213546"></a>

## FGenericPlatformMisc::GetConfigRulesVariable

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2036 · prototype

```
const FString * FGenericPlatformMisc::GetConfigRulesVariable(const FString & Key)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191372)

Комментарий исходника

```
Returns the value of config rule variable or null if not found.
```

<a id="sym-1213547"></a>

## FGenericPlatformMisc::GetConfigRulesVariableAsUtf8

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2041 · prototype

```
const FUtf8StringView FGenericPlatformMisc::GetConfigRulesVariableAsUtf8(const FUtf8StringView Key)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191371)

Комментарий исходника

```
Returns the utf8 view of the config rule variable or empty if not found.
```

<a id="sym-1213548"></a>

## FGenericPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2046 · prototype

```
const class TMap & FGenericPlatformMisc::GetConfigRuleVars()
```

Комментарий исходника

```
Returns the map containing all config rule variables.
```

<a id="sym-1213549"></a>

## FGenericPlatformMisc::IsPGOEnabled

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2051 · prototype

```
bool FGenericPlatformMisc::IsPGOEnabled()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191362)

Комментарий исходника

```
Returns true if PGO is currently enabled
```

<a id="sym-1213550"></a>

## FGenericPlatformMisc::IsPGICapableBinary

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2057 · prototype

```
bool FGenericPlatformMisc::IsPGICapableBinary()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191363)

Комментарий исходника

```
Returns true if this binary has been instrumented for collection of data needed for profile-guided optimization (PGO)
This value is not expected to change during the run-time
```

<a id="sym-1213551"></a>

## FGenericPlatformMisc::StartNewPGOCollection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2065 · function

```
bool FGenericPlatformMisc::StartNewPGOCollection(const FString & AbsoluteFileName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2065–2065

```
2065 Возвращает false
```

<a id="sym-1213552"></a>

## FGenericPlatformMisc::IsPGIActive

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2071 · prototype

```
bool FGenericPlatformMisc::IsPGIActive()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191364)

Комментарий исходника

```
Returns true if PGI (profile-guided instrumentation, needed for PGO) is currently ongoing.
Note that on some platforms can start and stop profile data collection.
```

<a id="sym-1213553"></a>

## FGenericPlatformMisc::VersionCheckPlatformName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2073 · prototype

```
const FString FGenericPlatformMisc::VersionCheckPlatformName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191276)

<a id="sym-1213554"></a>

## FGenericPlatformMisc::StopPGOCollectionAndCloseFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2082 · function

```
bool FGenericPlatformMisc::StopPGOCollectionAndCloseFile()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2082–2082

```
2082 Возвращает false
```

<a id="sym-1213555"></a>

## FGenericPlatformMisc::ShowConsoleWindow

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2084 · prototype

```
void FGenericPlatformMisc::ShowConsoleWindow()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191367)

<a id="sym-1213556"></a>

## FGenericPlatformMisc::GetMobilePropagateAlphaSetting

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2089 · prototype

```
int FGenericPlatformMisc::GetMobilePropagateAlphaSetting()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191365)

Комментарий исходника

```
For mobile devices, this function will return true if we wish to propagate the alpha to the backbuffer
```

<a id="sym-1213557"></a>

## FGenericPlatformMisc::IsRunningInCloud

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2094 · function

```
bool FGenericPlatformMisc::IsRunningInCloud()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2094–2097

```
2096 Возвращает false
```

<a id="sym-1213558"></a>

## FGenericPlatformMisc::WasLaunchedStreaming

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2102 · function

```
bool FGenericPlatformMisc::WasLaunchedStreaming()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2102–2105

```
2104 Возвращает false
```

<a id="sym-1213559"></a>

## FGenericPlatformMisc::DisableScreenTimeout

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2107 · function

```
void FGenericPlatformMisc::DisableScreenTimeout()
```

AST · строки 2107–2109

```
2108 Пустое тело функции.
```

<a id="sym-1213560"></a>

## FGenericPlatformMisc::EnableScreenTimeout

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2111 · function

```
void FGenericPlatformMisc::EnableScreenTimeout()
```

AST · строки 2111–2113

```
2112 Пустое тело функции.
```

<a id="sym-1213561"></a>

## FGenericPlatformMisc::SetupSyscallFilters

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2118 · function

```
bool FGenericPlatformMisc::SetupSyscallFilters()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2118–2121

```
2120 Возвращает false
```

<a id="sym-1213562"></a>

## FGenericPlatformMisc::GetVirtualKeyboardInputHeight

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2123 · function

```
const float FGenericPlatformMisc::GetVirtualKeyboardInputHeight()
```

AST · строки 2123–2126

```
2125 Возвращает 0.0f
```

<a id="sym-1213563"></a>

## FGenericPlatformMisc::SanitizeSystemWideMutexName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2132 · prototype

```
void FGenericPlatformMisc::SanitizeSystemWideMutexName(FString & InName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191366)

Комментарий исходника

```
Utility to sanitize names provided to FPlatformSystemWideMutex. 
Sanitization is done in-place and will not change the string length.
```

<a id="sym-1213564"></a>

## FGenericPlatformMisc::GetPlatformScreenWarnings

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2138 · function

```
bool FGenericPlatformMisc::GetPlatformScreenWarnings(TArray<FText> & PlatformScreenWarnings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2138–2141

```
2140 Возвращает false
```

<a id="sym-1213565"></a>

## FGenericPlatformMisc::GetConfiguredCoreLimits

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMisc.h, строка 2167 · prototype

```
void FGenericPlatformMisc::GetConfiguredCoreLimits(int32 PlatformNumPhysicalCores,int32 PlatformNumLogicalCores,bool & bOutFullyInitialized,int32 & OutPhysicalCoreLimit,int32 & OutLogicalCoreLimit,bool & bOutSetPhysicalCountToLogicalCount)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191314)

Комментарий исходника

```
Parse CoreLimit from CommandLine or from the SetCoreLimit value. The real number of physical cores and logical
cores must be provided so that CommandLine arguments can be translated.

@param bOutFullyInitialized True if commandline was available. If false, values are set to defaults.
@param OutPhysicalCoreLimit The maximum number of physical cores to report in NumberOfCores.
       Non-negative. 0 indicates unlimited.
@param OutLogicalCoreLimit The maximum number of logical cores to report in NumberOfCoresIncludingHyperthreads.
       Non-negative. 0 indicates unlimited.
@param bOutSetPhysicalCountToLogicalCount Whether NumberOfCores should be overridden to return
       NumberOfCoresIncludingHyperthreads.
```

<a id="sym-1213566"></a>

## UE::TGenericPlatformSharedMutex::TGenericPlatformSharedMutex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 20 · prototype

```
UE::TGenericPlatformSharedMutex::TGenericPlatformSharedMutex(const TGenericPlatformSharedMutex &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1213567"></a>

## UE::TGenericPlatformSharedMutex::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 21 · prototype

```
TGenericPlatformSharedMutex & UE::TGenericPlatformSharedMutex::operator =(const TGenericPlatformSharedMutex &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1213568"></a>

## UE::TGenericPlatformSharedMutex::TGenericPlatformSharedMutex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 23 · prototype

```
UE::TGenericPlatformSharedMutex::TGenericPlatformSharedMutex()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213569"></a>

## UE::TGenericPlatformSharedMutex::~TGenericPlatformSharedMutex

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 24 · prototype

```
UE::TGenericPlatformSharedMutex::~TGenericPlatformSharedMutex()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213570"></a>

## UE::TGenericPlatformSharedMutex::TryLock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 26 · function

```
UE_FORCEINLINE_HINT bool UE::TGenericPlatformSharedMutex::TryLock()
```

Возвращает результат Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Mutex.TryLock()
```

<a id="sym-1213571"></a>

## UE::TGenericPlatformSharedMutex::Lock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 31 · function

```
UE_FORCEINLINE_HINT void UE::TGenericPlatformSharedMutex::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Mutex.Lock()
```

<a id="sym-1213572"></a>

## UE::TGenericPlatformSharedMutex::Unlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 36 · function

```
UE_FORCEINLINE_HINT void UE::TGenericPlatformSharedMutex::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Mutex.Unlock()
```

<a id="sym-1213573"></a>

## UE::TGenericPlatformSharedMutex::TryLockShared

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 41 · function

```
UE_FORCEINLINE_HINT bool UE::TGenericPlatformSharedMutex::TryLockShared()
```

Возвращает результат Mutex.TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает Mutex.TryLock()
```

<a id="sym-1213574"></a>

## UE::TGenericPlatformSharedMutex::LockShared

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 46 · function

```
UE_FORCEINLINE_HINT void UE::TGenericPlatformSharedMutex::LockShared()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Mutex.Lock()
```

<a id="sym-1213575"></a>

## UE::TGenericPlatformSharedMutex::UnlockShared

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 51 · function

```
UE_FORCEINLINE_HINT void UE::TGenericPlatformSharedMutex::UnlockShared()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Mutex.Unlock()
```

<a id="sym-1213576"></a>

## UE::SanitizeSystemWideMutexName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 60 · prototype

```
void UE::SanitizeSystemWideMutexName(FString & InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1213577"></a>

## UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 66 · prototype

```
UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented(const FPlatformSystemWideMutexNotImplemented &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1213578"></a>

## UE::FPlatformSystemWideMutexNotImplemented::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 67 · prototype

```
FPlatformSystemWideMutexNotImplemented & UE::FPlatformSystemWideMutexNotImplemented::operator =(const FPlatformSystemWideMutexNotImplemented &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1213579"></a>

## UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 70 · prototype

```
UE::FPlatformSystemWideMutexNotImplemented::FPlatformSystemWideMutexNotImplemented(const FString & Name,FTimespan Timeout=FTimespan::Zero ())
```

[Разбор связанной реализации](symbols-1192.md#sym-1191470)

Комментарий исходника

```
Construct a named, system-wide mutex and attempt to get access/ownership of it.
```

<a id="sym-1213580"></a>

## UE::FPlatformSystemWideMutexNotImplemented::~FPlatformSystemWideMutexNotImplemented

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 73 · prototype

```
UE::FPlatformSystemWideMutexNotImplemented::~FPlatformSystemWideMutexNotImplemented()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213581"></a>

## UE::FPlatformSystemWideMutexNotImplemented::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 80 · function

```
bool UE::FPlatformSystemWideMutexNotImplemented::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–83

```
82 Возвращает false
```

<a id="sym-1213582"></a>

## UE::FPlatformSystemWideMutexNotImplemented::Release

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformMutex.h, строка 86 · function

```
void UE::FPlatformSystemWideMutexNotImplemented::Release()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1213583"></a>

## FGenericPlatformNamedPipe::FGenericPlatformNamedPipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 18 · prototype

```
FGenericPlatformNamedPipe::FGenericPlatformNamedPipe()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191373)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1213584"></a>

## FGenericPlatformNamedPipe::~FGenericPlatformNamedPipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 21 · prototype

```
FGenericPlatformNamedPipe::~FGenericPlatformNamedPipe()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191374)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1213585"></a>

## FGenericPlatformNamedPipe::FGenericPlatformNamedPipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 23 · prototype

```
FGenericPlatformNamedPipe::FGenericPlatformNamedPipe(const FGenericPlatformNamedPipe &)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1213586"></a>

## FGenericPlatformNamedPipe::operator =

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 24 · prototype

```
FGenericPlatformNamedPipe & FGenericPlatformNamedPipe::operator =(const FGenericPlatformNamedPipe &)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1213587"></a>

## FGenericPlatformNamedPipe::Create

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 29 · function

```
bool FGenericPlatformNamedPipe::Create(const FString & PipeName,bool bServer,bool bAsync)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1213588"></a>

## FGenericPlatformNamedPipe::GetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 32 · function

```
const FString & FGenericPlatformNamedPipe::GetName() const
```

Границы Ctags · строки 32–35

```
34 Возвращает *NamePtr
```

<a id="sym-1213589"></a>

## FGenericPlatformNamedPipe::Destroy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 38 · function

```
bool FGenericPlatformNamedPipe::Destroy()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1213590"></a>

## FGenericPlatformNamedPipe::OpenConnection

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 41 · function

```
bool FGenericPlatformNamedPipe::OpenConnection()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1213591"></a>

## FGenericPlatformNamedPipe::BlockForAsyncIO

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 44 · function

```
bool FGenericPlatformNamedPipe::BlockForAsyncIO()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-1213592"></a>

## FGenericPlatformNamedPipe::IsReadyForRW

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 47 · function

```
bool FGenericPlatformNamedPipe::IsReadyForRW() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1213593"></a>

## FGenericPlatformNamedPipe::UpdateAsyncStatus

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 50 · function

```
bool FGenericPlatformNamedPipe::UpdateAsyncStatus()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-1213594"></a>

## FGenericPlatformNamedPipe::WriteBytes

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 53 · function

```
bool FGenericPlatformNamedPipe::WriteBytes(int32 NumBytes,const void * Data)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1213595"></a>

## FGenericPlatformNamedPipe::WriteInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 56 · function

```
bool FGenericPlatformNamedPipe::WriteInt32(int32 In)
```

AST · строки 56–59

```
58 Возвращает WriteBytes(sizeof(int32), &In)
```

<a id="sym-1213596"></a>

## FGenericPlatformNamedPipe::ReadBytes

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 62 · function

```
bool FGenericPlatformNamedPipe::ReadBytes(int32 NumBytes,void * OutData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–62

```
62 Возвращает false
```

<a id="sym-1213597"></a>

## FGenericPlatformNamedPipe::ReadInt32

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 65 · function

```
bool FGenericPlatformNamedPipe::ReadInt32(int32 & Out)
```

AST · строки 65–68

```
67 Возвращает ReadBytes(sizeof(int32), &Out)
```

<a id="sym-1213598"></a>

## FGenericPlatformNamedPipe::IsCreated

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 71 · function

```
bool FGenericPlatformNamedPipe::IsCreated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1213599"></a>

## FGenericPlatformNamedPipe::HasFailed

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformNamedPipe.h, строка 74 · function

```
bool FGenericPlatformNamedPipe::HasFailed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1213600"></a>

## FGenericPlatformOutputDevices::SetupOutputDevices

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 23 · prototype

```
void FGenericPlatformOutputDevices::SetupOutputDevices()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191375)

Комментарий исходника

```
Add output devices which can vary depending on platform, configuration, command line parameters.
```

<a id="sym-1213601"></a>

## FGenericPlatformOutputDevices::GetAbsoluteLogFilename

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 31 · prototype

```
FString FGenericPlatformOutputDevices::GetAbsoluteLogFilename()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191378)

Комментарий исходника

```
Returns the absolute log filename generated from the project properties and/or command line parameters.
The returned value may change during the execution, may not exist yet or may be locked by another process.
It depends if the function is called before the log file was successfully opened or after. The log file is
open lazily.
```

<a id="sym-1213602"></a>

## FGenericPlatformOutputDevices::GetLog

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 32 · prototype

```
FOutputDevice * FGenericPlatformOutputDevices::GetLog()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191379)

<a id="sym-1213603"></a>

## FGenericPlatformOutputDevices::GetPerChannelFileOverrides

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 33 · prototype

```
void FGenericPlatformOutputDevices::GetPerChannelFileOverrides(TArray<FOutputDevice * > & OutputDevices)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191382)

<a id="sym-1213604"></a>

## FGenericPlatformOutputDevices::GetEventLog

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 34 · function

```
FOutputDevice * FGenericPlatformOutputDevices::GetEventLog()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 34–37

```
36 Возвращает nullptr
```

<a id="sym-1213605"></a>

## FGenericPlatformOutputDevices::GetError

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 39 · prototype

```
FOutputDeviceError * FGenericPlatformOutputDevices::GetError()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191383)

<a id="sym-1213606"></a>

## FGenericPlatformOutputDevices::GetFeedbackContext

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 40 · prototype

```
FFeedbackContext * FGenericPlatformOutputDevices::GetFeedbackContext()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191384)

<a id="sym-1213607"></a>

## FGenericPlatformOutputDevices::ResetCachedAbsoluteFilename

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 43 · prototype

```
void FGenericPlatformOutputDevices::ResetCachedAbsoluteFilename()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191376)

<a id="sym-1213608"></a>

## FGenericPlatformOutputDevices::OnLogFileOpened

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformOutputDevices.h, строка 49 · prototype

```
void FGenericPlatformOutputDevices::OnLogFileOpened(const TCHAR * Pathname)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191377)

<a id="sym-1213609"></a>

## TProcHandle::TProcHandle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 95 · function

```
UE_FORCEINLINE_HINT  TProcHandle::TProcHandle()
```

Границы Ctags · строки 95–97

```
97 Пустое тело функции.
```

<a id="sym-1213610"></a>

## TProcHandle::TProcHandle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 100 · function

```
UE_FORCEINLINE_HINT TProcHandle::TProcHandle(T Other)
```

Границы Ctags · строки 100–102

```
102 Пустое тело функции.
```

<a id="sym-1213611"></a>

## TProcHandle::Get

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 105 · function

```
UE_FORCEINLINE_HINT T TProcHandle::Get() const
```

AST · строки 105–108

```
107 Возвращает Handle
```

<a id="sym-1213612"></a>

## TProcHandle::Reset

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 110 · function

```
UE_FORCEINLINE_HINT void TProcHandle::Reset()
```

Выполняет присваивание Handle из InvalidHandleValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в Handle значение InvalidHandleValue
```

<a id="sym-1213613"></a>

## TProcHandle::IsValid

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 115 · function

```
UE_FORCEINLINE_HINT bool TProcHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда InvalidHandleValue.

AST · строки 115–118

```
117 Возвращает Handle != InvalidHandleValue
```

<a id="sym-1213614"></a>

## UE::HAL::FReadHandle::operator void*

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 180 · function

```
UE::HAL::FReadHandle::operator void*() const
```

Границы Ctags · строки 180–183

```
182 Возвращает Value
```

<a id="sym-1213615"></a>

## UE::HAL::FWriteHandle::operator void*

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 190 · function

```
UE::HAL::FWriteHandle::operator void*() const
```

Границы Ctags · строки 190–193

```
192 Возвращает Value
```

<a id="sym-1213616"></a>

## IProcessSentinel::DoesSentinelFileExist

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 227 · prototype

```
bool IProcessSentinel::DoesSentinelFileExist(const TCHAR * Name,FString * OptionalOutContents=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191387)

Комментарий исходника

```
Query for existence of a sentinel file (usually from another process than created it)
```

<a id="sym-1213617"></a>

## IProcessSentinel::CreateSentinelFile

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 233 · prototype

```
bool IProcessSentinel::CreateSentinelFile(const TCHAR * Name,const FString & Contents)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213618"></a>

## IProcessSentinel::MakeFilename

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 237 · prototype

```
FString IProcessSentinel::MakeFilename(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191388)

Комментарий исходника

```
Helper to create the path for the sentinel file. Defaults to ProcessIntermediate() dir
```

<a id="sym-1213619"></a>

## IProcessSentinel::DoesSentinelFileExistImpl

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 243 · prototype

```
bool IProcessSentinel::DoesSentinelFileExistImpl(const TCHAR * Name,FString * OptionalOutContents=nullptr)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213620"></a>

## FGenericPlatformProcess::FSemaphore::GetName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 257 · function

```
const TCHAR * FGenericPlatformProcess::FSemaphore::GetName() const
```

AST · строки 257–260

```
259 Возвращает Name
```

<a id="sym-1213621"></a>

## FGenericPlatformProcess::FSemaphore::Lock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 263 · prototype

```
void FGenericPlatformProcess::FSemaphore::Lock()
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213622"></a>

## FGenericPlatformProcess::FSemaphore::TryLock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 271 · prototype

```
bool FGenericPlatformProcess::FSemaphore::TryLock(uint64 NanosecondsToWait)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213623"></a>

## FGenericPlatformProcess::FSemaphore::Unlock

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 274 · prototype

```
void FGenericPlatformProcess::FSemaphore::Unlock()
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1213624"></a>

## FGenericPlatformProcess::FSemaphore::FSemaphore

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 281 · prototype

```
FGenericPlatformProcess::FSemaphore::FSemaphore(const FString & InName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191462)

Комментарий исходника

```
Creates and initializes a new instance with the specified name.

@param InName name of the semaphore (all processes should use the same)
```

<a id="sym-1213625"></a>

## FGenericPlatformProcess::FSemaphore::FSemaphore

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 288 · prototype

```
FGenericPlatformProcess::FSemaphore::FSemaphore(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191463)

Комментарий исходника

```
Creates and initializes a new instance with the specified name.

@param InName name of the semaphore (all processes should use the same)
```

<a id="sym-1213626"></a>

## FGenericPlatformProcess::FSemaphore::~FSemaphore

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 291 · prototype

```
FGenericPlatformProcess::FSemaphore::~FSemaphore()
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1213627"></a>

## FGenericPlatformProcess::GetDllHandle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 305 · prototype

```
void * FGenericPlatformProcess::GetDllHandle(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191389)

Комментарий исходника

```
Load a DLL. *
```

<a id="sym-1213628"></a>

## FGenericPlatformProcess::FreeDllHandle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 308 · prototype

```
void FGenericPlatformProcess::FreeDllHandle(void * DllHandle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191390)

Комментарий исходника

```
Free a DLL. *
```

<a id="sym-1213629"></a>

## FGenericPlatformProcess::GetDllExport

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 311 · prototype

```
void * FGenericPlatformProcess::GetDllExport(void * DllHandle,const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191391)

Комментарий исходника

```
Lookup the address of a DLL function. *
```

<a id="sym-1213630"></a>

## FGenericPlatformProcess::AddDllDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 314 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformProcess::AddDllDirectory(const TCHAR * Directory)
```

AST · строки 314–317

```
315 Пустое тело функции.
```

<a id="sym-1213631"></a>

## FGenericPlatformProcess::PushDllDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 320 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformProcess::PushDllDirectory(const TCHAR * Directory)
```

AST · строки 320–323

```
321 Пустое тело функции.
```

<a id="sym-1213632"></a>

## FGenericPlatformProcess::PopDllDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 326 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformProcess::PopDllDirectory(const TCHAR * Directory)
```

AST · строки 326–329

```
327 Пустое тело функции.
```

<a id="sym-1213633"></a>

## FGenericPlatformProcess::GetDllDirectories

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 332 · function

```
UE_FORCEINLINE_HINT void FGenericPlatformProcess::GetDllDirectories(TArray<FString> & OutDllDirectories)
```

AST · строки 332–335

```
333 Пустое тело функции.
```

<a id="sym-1213634"></a>

## FGenericPlatformProcess::GetCurrentProcessId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 342 · prototype

```
uint32 FGenericPlatformProcess::GetCurrentProcessId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191392)

Комментарий исходника

```
Retrieves the ProcessId of this process.

@return the ProcessId of this process.
```

<a id="sym-1213635"></a>

## FGenericPlatformProcess::GetCurrentCoreNumber

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 349 · prototype

```
uint32 FGenericPlatformProcess::GetCurrentCoreNumber()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191393)

Комментарий исходника

```
Retrieves the current hardware CPU core

@return the current hardware core.
```

<a id="sym-1213636"></a>

## FGenericPlatformProcess::GetPerFrameProcessorUsage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 356 · function

```
bool FGenericPlatformProcess::GetPerFrameProcessorUsage(uint32 ProcessId,float & ProcessUsageFraction,float & IdleUsageFraction)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 356–356

```
356 Возвращает false
```

<a id="sym-1213637"></a>

## FGenericPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 363 · prototype

```
void FGenericPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191394)

Комментарий исходника

```
Change the thread processor affinity

@param AffinityMask A bitfield indicating what processors the thread is allowed to run on.
```

<a id="sym-1213638"></a>

## FGenericPlatformProcess::SetThreadPriority

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 370 · prototype

```
void FGenericPlatformProcess::SetThreadPriority(EThreadPriority NewPriority)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191395)

Комментарий исходника

```
Change the thread processor priority

@param NewPriority an EThreadPriority indicating what priority the thread is to run at.
```

<a id="sym-1213639"></a>

## FGenericPlatformProcess::SetThreadName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 376 · function

```
void FGenericPlatformProcess::SetThreadName(const TCHAR * ThreadName)
```

AST · строки 376–376

```
376 Пустое тело функции.
```

<a id="sym-1213640"></a>

## FGenericPlatformProcess::GetStackSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 379 · prototype

```
uint32 FGenericPlatformProcess::GetStackSize()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191396)

Комментарий исходника

```
Get the active stack size for the currently running thread *
```

<a id="sym-1213641"></a>

## FGenericPlatformProcess::GetDefaultThreadStackSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 382 · function

```
uint32 FGenericPlatformProcess::GetDefaultThreadStackSize()
```

AST · строки 382–385

```
384 Возвращает 0
```

<a id="sym-1213642"></a>

## FGenericPlatformProcess::GetDefaultPoolThreadStackSize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 388 · function

```
uint32 FGenericPlatformProcess::GetDefaultPoolThreadStackSize()
```

AST · строки 388–391

```
390 Возвращает 128 * 1024
```

<a id="sym-1213643"></a>

## FGenericPlatformProcess::DumpThreadInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 394 · function

```
void FGenericPlatformProcess::DumpThreadInfo(const TCHAR * MarkerName)
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-1213644"></a>

## FGenericPlatformProcess::SetupGameThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 397 · function

```
void FGenericPlatformProcess::SetupGameThread()
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-1213645"></a>

## FGenericPlatformProcess::SetupRenderThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 400 · function

```
void FGenericPlatformProcess::SetupRenderThread()
```

AST · строки 400–400

```
400 Пустое тело функции.
```

<a id="sym-1213646"></a>

## FGenericPlatformProcess::SetupAudioThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 403 · function

```
void FGenericPlatformProcess::SetupAudioThread()
```

AST · строки 403–403

```
403 Пустое тело функции.
```

<a id="sym-1213647"></a>

## FGenericPlatformProcess::TeardownAudioThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 406 · function

```
void FGenericPlatformProcess::TeardownAudioThread()
```

AST · строки 406–406

```
406 Пустое тело функции.
```

<a id="sym-1213648"></a>

## FGenericPlatformProcess::ShouldSaveToUserDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 409 · prototype

```
bool FGenericPlatformProcess::ShouldSaveToUserDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191397)

Комментарий исходника

```
Content saved to the game or engine directories should be rerouted to user directories instead *
```

<a id="sym-1213649"></a>

## FGenericPlatformProcess::BaseDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 412 · prototype

```
const TCHAR * FGenericPlatformProcess::BaseDir()
```

Комментарий исходника

```
Get startup directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213650"></a>

## FGenericPlatformProcess::UserDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 415 · prototype

```
const TCHAR * FGenericPlatformProcess::UserDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191398)

Комментарий исходника

```
Get user directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213651"></a>

## FGenericPlatformProcess::UserSettingsDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 418 · prototype

```
const TCHAR * FGenericPlatformProcess::UserSettingsDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191399)

Комментарий исходника

```
Get the user settings directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213652"></a>

## FGenericPlatformProcess::UserTempDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 421 · prototype

```
const TCHAR * FGenericPlatformProcess::UserTempDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191400)

Комментарий исходника

```
Get the user temporary directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213653"></a>

## FGenericPlatformProcess::UserHomeDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 424 · prototype

```
const TCHAR * FGenericPlatformProcess::UserHomeDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191401)

Комментарий исходника

```
Get the user home directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213654"></a>

## FGenericPlatformProcess::ApplicationSettingsDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 439 · prototype

```
const TCHAR * FGenericPlatformProcess::ApplicationSettingsDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191402)

Комментарий исходника

```
Get application settings directory.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213655"></a>

## FGenericPlatformProcess::GetApplicationSettingsDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 448 · prototype

```
FString FGenericPlatformProcess::GetApplicationSettingsDir(const ApplicationSettingsContext & Settings)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191403)

Комментарий исходника

```
Get application settings directory for a given context.

@param Settings 	The context in which the application settings should be stored for.

@return 			A string to the appropriate directory.
```

<a id="sym-1213656"></a>

## FGenericPlatformProcess::ComputerName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 451 · prototype

```
const TCHAR * FGenericPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191404)

Комментарий исходника

```
Get computer name.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213657"></a>

## FGenericPlatformProcess::UserName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 454 · prototype

```
const TCHAR * FGenericPlatformProcess::UserName(bool bOnlyAlphaNumeric=true)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191405)

Комментарий исходника

```
Get user name.  NOTE: Only one return value is valid at a time! *
```

<a id="sym-1213658"></a>

## FGenericPlatformProcess::ShaderDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 455 · prototype

```
const TCHAR * FGenericPlatformProcess::ShaderDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191408)

<a id="sym-1213659"></a>

## FGenericPlatformProcess::SetShaderDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 456 · prototype

```
void FGenericPlatformProcess::SetShaderDir(const TCHAR * Where)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191409)

<a id="sym-1213660"></a>

## FGenericPlatformProcess::SetCurrentWorkingDirectoryToBaseDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 457 · prototype

```
void FGenericPlatformProcess::SetCurrentWorkingDirectoryToBaseDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191406)

<a id="sym-1213661"></a>

## FGenericPlatformProcess::GetCurrentWorkingDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 460 · prototype

```
FString FGenericPlatformProcess::GetCurrentWorkingDirectory()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191407)

Комментарий исходника

```
Get the current working directory (only really makes sense on desktop platforms)
```

<a id="sym-1213662"></a>

## FGenericPlatformProcess::SetProcessLimits

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 469 · function

```
bool FGenericPlatformProcess::SetProcessLimits(EProcessResource::Type Resource,uint64 Limit)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–472

```
471 Возвращает true
```

<a id="sym-1213663"></a>

## FGenericPlatformProcess::ShaderWorkingDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 479 · prototype

```
const FString FGenericPlatformProcess::ShaderWorkingDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191410)

Комментарий исходника

```
Get the shader working directory.

@return The path to the directory.
```

<a id="sym-1213664"></a>

## FGenericPlatformProcess::CleanShaderWorkingDir

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 482 · prototype

```
void FGenericPlatformProcess::CleanShaderWorkingDir()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191411)

Комментарий исходника

```
Clean the shader working directory.
```

<a id="sym-1213665"></a>

## FGenericPlatformProcess::ExecutablePath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 489 · prototype

```
const TCHAR * FGenericPlatformProcess::ExecutablePath()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191412)

Комментарий исходника

```
Return the path to the currently running executable

@return 	Path of the currently running executable
```

<a id="sym-1213666"></a>

## FGenericPlatformProcess::ExecutableName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 497 · prototype

```
const TCHAR * FGenericPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191413)

Комментарий исходника

```
Return the name of the currently running executable

@param	bRemoveExtension	true to remove the extension of the executable name, false to leave it intact
@return 	Name of the currently running executable
```

<a id="sym-1213667"></a>

## FGenericPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 510 · prototype

```
FString FGenericPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191414)

Комментарий исходника

```
Generates the path to the specified application or game.

The application must reside in the Engine's binaries directory. The returned path is relative to this
executable's directory.For example, calling this method with "UE4" and EBuildConfiguration::Debug
on Windows 64-bit will generate the path "../Win64/UnrealEditor-Win64-Debug.exe"

@param AppName The name of the application or game.
@param BuildConfiguration The build configuration of the game.
@return The generated application path.
```

<a id="sym-1213668"></a>

## FGenericPlatformProcess::GetArchitectureSuffix

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 519 · prototype

```
const TCHAR * FGenericPlatformProcess::GetArchitectureSuffix()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191415)

Комментарий исходника

```
Get the architecture suffix, if any

Relates to UnrealArchitectureConfig.RequiresArchitectureFilenames in UnrealBuildTool

@return The platform's architecture suffix, or null if it isn't required
```

<a id="sym-1213669"></a>

## FGenericPlatformProcess::GetModulePrefix

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 527 · prototype

```
const TCHAR * FGenericPlatformProcess::GetModulePrefix()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191416)

Комментарий исходника

```
Return the prefix of dynamic library (e.g. lib)

@return The prefix string.
@see GetModuleExtension, GetModulesDirectory
```

<a id="sym-1213670"></a>

## FGenericPlatformProcess::GetModuleExtension

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 535 · prototype

```
const TCHAR * FGenericPlatformProcess::GetModuleExtension()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191417)

Комментарий исходника

```
Return the extension of dynamic library

@return Extension of dynamic library.
@see GetModulePrefix, GetModulesDirectory
```

<a id="sym-1213671"></a>

## FGenericPlatformProcess::GetBinariesSubdirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 540 · prototype

```
const TCHAR * FGenericPlatformProcess::GetBinariesSubdirectory()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191418)

Комментарий исходника

```
Used only by platforms with DLLs, this gives the subdirectory from binaries to find the executables
```

<a id="sym-1213672"></a>

## FGenericPlatformProcess::GetModulesDirectory

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 548 · prototype

```
const FString FGenericPlatformProcess::GetModulesDirectory()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191419)

Комментарий исходника

```
Used only by platforms with DLLs, this gives the full path to the main directory containing modules

@return The path to the directory.
@see GetModulePrefix, GetModuleExtension
```

<a id="sym-1213673"></a>

## FGenericPlatformProcess::ModuleExists

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 555 · prototype

```
bool FGenericPlatformProcess::ModuleExists(const FString & Filename)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191420)

Комментарий исходника

```
Used only by platforms with DLLs, this confirms the existence of a given module.
This should be called with the proper extension for modules.
Returning true should ensure that GetDllHandle() will find the same file.
```

<a id="sym-1213674"></a>

## FGenericPlatformProcess::LaunchURL

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 563 · prototype

```
void FGenericPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191421)

Комментарий исходника

```
Launch a uniform resource locator (i.e. http://www.epicgames.com/unreal).
This is expected to return immediately as the URL is launched by another
task. The URL param must already be a valid URL. If you're looking for code 
to properly escape a URL fragment, use FGenericPlatformHttp::UrlEncode.
```

<a id="sym-1213675"></a>

## FGenericPlatformProcess::LaunchURLFiltered

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 575 · prototype

```
bool FGenericPlatformProcess::LaunchURLFiltered(const TCHAR * URL,const TCHAR * Parms,FString * Error,const UE::Core::FURLRequestFilter & Filter)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191422)

Комментарий исходника

```
Launch a uniform resource locator (i.e. http://www.epicgames.com/unreal).
This is expected to return immediately as the URL is launched by another
task. The URL param must already be a valid URL. The URL is passed through
the filter parameter for an added measure of security if the URL is from
and untrusted source. If you're looking for code to properly escape
a URL fragment, use FGenericPlatformHttp::UrlEncode.

@return true if URL passed the filter and was launched, false if it was rejected by the filter.
```

<a id="sym-1213676"></a>

## FGenericPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 580 · prototype

```
bool FGenericPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191423)

Комментарий исходника

```
Checks if the platform can launch a uniform resource locator (i.e. http://www.epicgames.com/unreal).
```

<a id="sym-1213677"></a>

## FGenericPlatformProcess::GetGameBundleId

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 587 · prototype

```
FString FGenericPlatformProcess::GetGameBundleId()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191424)

Комментарий исходника

```
Retrieves the platform-specific bundle identifier or package name of the game

@return The game's bundle identifier or package name.
```

<a id="sym-1213678"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 604 · prototype

```
FProcHandle FGenericPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191425)

Комментарий исходника

```
Creates a new process and its primary thread. The new process runs the
specified executable file in the security context of the calling process.
@param URL					executable name
@param Parms					command line arguments
@param bLaunchDetached		if true, the new process will have its own window
@param bLaunchHidden			if true, the new process will be minimized in the task bar
@param bLaunchReallyHidden	if true, the new process will not have a window or be in the task bar
@param OutProcessId			if non-NULL, this will be filled in with the ProcessId
@param PriorityModifier		-2 idle, -1 low, 0 normal, 1 high, 2 higher
@param OptionalWorkingDirectory		Directory to start in when running the program, or NULL to use the current working directory
@param PipeWriteChild		Optional HANDLE to pipe for redirecting output
@param PipeReadChild			Optional HANDLE to pipe for redirecting input
@return	The process handle for use in other process functions
```

<a id="sym-1213679"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 622 · prototype

```
FProcHandle FGenericPlatformProcess::CreateProc(const TCHAR * URL,const TCHAR * Parms,bool bLaunchDetached,bool bLaunchHidden,bool bLaunchReallyHidden,uint32 * OutProcessID,int32 PriorityModifier,const TCHAR * OptionalWorkingDirectory,void * PipeWriteChild,void * PipeReadChild,void * PipeStdErrChild)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191426)

Комментарий исходника

```
Creates a new process and its primary thread, with separate std pipes. The new process runs the
specified executable file in the security context of the calling process.
@param URL					executable name
@param Parms					command line arguments
@param bLaunchDetached		if true, the new process will have its own window
@param bLaunchHidden			if true, the new process will be minimized in the task bar
@param bLaunchReallyHidden	if true, the new process will not have a window or be in the task bar
@param OutProcessId			if non-NULL, this will be filled in with the ProcessId
@param PriorityModifier		-2 idle, -1 low, 0 normal, 1 high, 2 higher
@param OptionalWorkingDirectory		Directory to start in when running the program, or NULL to use the current working directory
@param PipeWriteChild		Optional HANDLE to pipe for redirecting stdout
@param PipeReadChild			Optional HANDLE to pipe for redirecting stdin
@param PipeStdErrChild		Optional HANDLE to pipe for redirecting stderr
@return	The process handle for use in other process functions
```

<a id="sym-1213680"></a>

## FGenericPlatformProcess::CreateProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 629 · prototype

```
TTuple<FProcHandle,UE::HAL::EProcessId> FGenericPlatformProcess::CreateProc(const UE::HAL::FProcessStartInfo & StartInfo)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191427)

Комментарий исходника

```
Creates a new process using StartInfo. The new process runs the specified executable file in the security context of the calling process.
@param StartInfo				The starting parameters 
@return	The process Handle and Id for use in other process functions
```

<a id="sym-1213681"></a>

## FGenericPlatformProcess::OpenProcess

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 637 · prototype

```
FProcHandle FGenericPlatformProcess::OpenProcess(uint32 ProcessID)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191428)

Комментарий исходника

```
Opens an existing process. 

@param ProcessID				The process id of the process for which we want to obtain a handle.
@return The process handle for use in other process functions
```

<a id="sym-1213682"></a>

## FGenericPlatformProcess::IsProcRunning

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 645 · prototype

```
bool FGenericPlatformProcess::IsProcRunning(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191429)

Комментарий исходника

```
Returns true if the specified process is running 

@param ProcessHandle handle returned from FPlatformProcess::CreateProc
@return true if the process is still running
```

<a id="sym-1213683"></a>

## FGenericPlatformProcess::WaitForProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 652 · prototype

```
void FGenericPlatformProcess::WaitForProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191430)

Комментарий исходника

```
Waits for a process to stop

@param ProcessHandle handle returned from FPlatformProcess::CreateProc
```

<a id="sym-1213684"></a>

## FGenericPlatformProcess::CloseProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 659 · prototype

```
void FGenericPlatformProcess::CloseProc(FProcHandle & ProcessHandle)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191431)

Комментарий исходника

```
Cleans up FProcHandle after we're done with it.

@param ProcessHandle handle returned from FPlatformProcess::CreateProc.
```

<a id="sym-1213685"></a>

## FGenericPlatformProcess::TerminateProc

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 666 · prototype

```
void FGenericPlatformProcess::TerminateProc(FProcHandle & ProcessHandle,bool KillTree=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191432)

Комментарий исходника

```
Terminates a process

@param ProcessHandle handle returned from FPlatformProcess::CreateProc
@param KillTree Whether the entire process tree should be terminated.
```

<a id="sym-1213686"></a>

## FGenericPlatformProcess::TerminateProcTreeWithPredicate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 674 · prototype

```
void FGenericPlatformProcess::TerminateProcTreeWithPredicate(FProcHandle & ProcessHandle,TFunctionRef<bool (uint32 ProcessId,const TCHAR * ApplicationName)> Predicate)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191433)

Комментарий исходника

```
Terminates a process tree

@param ProcessHandle handle returned from FPlatformProcess::CreateProc
@param Predicate that returns true if the process identified by ProcessId and ApplicationName
       should be terminated with its children, else that process and its children will be kept alive
```

<a id="sym-1213687"></a>

## FGenericPlatformProcess::WaitAndFork

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 693 · prototype

```
EWaitAndForkResult FGenericPlatformProcess::WaitAndFork()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191434)

Комментарий исходника

```
Waits for process signals and forks child processes.

WaitAndFork stalls the invoking process and forks child processes when signals are sent to it from an external source.
Forked child processes will provide a return value of EWaitAndForkResult::Child, while the parent process
will not return until IsEngineExitRequested() is true (EWaitAndForkResult::Parent) or there was an error (EWaitAndForkResult::Error)
The signal the parent process expects is platform-specific (i.e. SIGRTMIN+1 on Linux).
```

<a id="sym-1213688"></a>

## FGenericPlatformProcess::GetProcReturnCode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 696 · prototype

```
bool FGenericPlatformProcess::GetProcReturnCode(FProcHandle & ProcHandle,int32 * ReturnCode)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191435)

Комментарий исходника

```
Retrieves the termination status of the specified process. *
```

<a id="sym-1213689"></a>

## FGenericPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 699 · prototype

```
bool FGenericPlatformProcess::IsApplicationRunning(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191437)

Комментарий исходника

```
Returns true if the specified application is running
```

<a id="sym-1213690"></a>

## FGenericPlatformProcess::IsApplicationRunning

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 702 · prototype

```
bool FGenericPlatformProcess::IsApplicationRunning(const TCHAR * ProcName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191438)

Комментарий исходника

```
Returns true if the specified application is running
```

<a id="sym-1213691"></a>

## FGenericPlatformProcess::GetApplicationName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 705 · prototype

```
FString FGenericPlatformProcess::GetApplicationName(uint32 ProcessId)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191439)

Комментарий исходника

```
Returns the Name of process given by the PID.  Returns Empty string "" if PID not found.
```

<a id="sym-1213692"></a>

## FGenericPlatformProcess::GetApplicationMemoryUsage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 708 · prototype

```
bool FGenericPlatformProcess::GetApplicationMemoryUsage(uint32 ProcessId,SIZE_T * OutMemoryUsage)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191436)

Комментарий исходника

```
Outputs the virtual memory usage, of the process with the specified PID
```

<a id="sym-1213693"></a>

## FGenericPlatformProcess::ExecProcess

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 719 · prototype

```
bool FGenericPlatformProcess::ExecProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode,FString * OutStdOut,FString * OutStdErr,const TCHAR * OptionalWorkingDirectory=NULL,bool bShouldEndWithParentProcess=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191440)

Комментарий исходника

```
Executes a process, returning the return code, stdout, and stderr. This
call blocks until the process has returned.
@param OutReturnCode may be 0
@param OutStdOut may be 0
@param OutStdErr may be 0
@OptionalWorkingDirectory may be 0
@OptionalbShouldEndWithParentProcess false by default. True to make sure the process is killed with the parent processor (Not Supported on all Platforms)
```

<a id="sym-1213694"></a>

## FGenericPlatformProcess::ExecElevatedProcess

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 725 · prototype

```
bool FGenericPlatformProcess::ExecElevatedProcess(const TCHAR * URL,const TCHAR * Params,int32 * OutReturnCode)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191441)

Комментарий исходника

```
Executes a process as administrator, requesting elevation as necessary. This
call blocks until the process has returned.
```

<a id="sym-1213695"></a>

## FGenericPlatformProcess::LaunchFileInDefaultExternalApplication

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 737 · prototype

```
bool FGenericPlatformProcess::LaunchFileInDefaultExternalApplication(const TCHAR * FileName,const TCHAR * Parms=NULL,ELaunchVerb::Type Verb=ELaunchVerb::Open,bool bPromptToOpenOnFailure=true)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191442)

Комментарий исходника

```
Attempt to launch the provided file name in its default external application. Similar to FPlatformProcess::LaunchURL,
with the exception that if a default application isn't found for the file, the user will be prompted with
an "Open With..." dialog.

@param	FileName	Name of the file to attempt to launch in its default external application
@param	Parms		Optional parameters to the default application
@param	Verb		Optional verb to use when opening the file, if it applies for the platform.
@return true if the file is launched successfully, false otherwise.
```

<a id="sym-1213696"></a>

## FGenericPlatformProcess::ExploreFolder

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 744 · prototype

```
void FGenericPlatformProcess::ExploreFolder(const TCHAR * FilePath)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191443)

Комментарий исходника

```
Attempt to "explore" the folder specified by the provided file path

@param	FilePath	File path specifying a folder to explore
```

<a id="sym-1213697"></a>

## FGenericPlatformProcess::Sleep

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 749 · prototype

```
void FGenericPlatformProcess::Sleep(float Seconds)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191444)

Комментарий исходника

```
Sleep this thread for Seconds.  0.0 means release the current time slice to let other threads get some attention. Uses stats.
```

<a id="sym-1213698"></a>

## FGenericPlatformProcess::SleepNoStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 751 · prototype

```
void FGenericPlatformProcess::SleepNoStats(float Seconds)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191445)

Комментарий исходника

```
Sleep this thread for Seconds.  0.0 means release the current time slice to let other threads get some attention.
```

<a id="sym-1213699"></a>

## FGenericPlatformProcess::SleepInfinite

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 753 · prototype

```
void FGenericPlatformProcess::SleepInfinite()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191446)

Комментарий исходника

```
Sleep this thread infinitely.
```

<a id="sym-1213700"></a>

## FGenericPlatformProcess::YieldThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 755 · prototype

```
void FGenericPlatformProcess::YieldThread()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191447)

Комментарий исходника

```
Yield this thread so another may run for a while.
```

<a id="sym-1213701"></a>

## FGenericPlatformProcess::ConditionalSleep

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 765 · prototype

```
void FGenericPlatformProcess::ConditionalSleep(TFunctionRef<bool ()> Condition,float SleepTime=0.0f)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191448)

Комментарий исходника

```
Sleep thread until condition is satisfied.

@param	Condition	Condition to evaluate.
@param	SleepTime	Time to sleep
```

<a id="sym-1213702"></a>

## FGenericPlatformProcess::CreateSynchEvent

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 777 · prototype

```
class:FEvent * FGenericPlatformProcess::CreateSynchEvent(bool bIsManualReset=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191450)

Комментарий исходника

```
Message to others in the future, don't try to delete this function as it isn't exactly deprecated,
but it should only ever be called from TEventPool::GetEventFromPool()/FSafeRecyclableEvent::GetRawEvent()
```

<a id="sym-1213703"></a>

## FGenericPlatformProcess::GetSynchEventFromPool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 786 · prototype

```
class:FEvent * FGenericPlatformProcess::GetSynchEventFromPool(bool bIsManualReset=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191451)

Комментарий исходника

```
Gets an event from the pool or creates a new one if necessary.

@param bIsManualReset Whether the event requires manual reseting or not.
@return An event, or nullptr none could be created.
@see CreateSynchEvent, ReturnSynchEventToPool
```

<a id="sym-1213704"></a>

## FGenericPlatformProcess::FlushPoolSyncEvents

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 791 · prototype

```
void FGenericPlatformProcess::FlushPoolSyncEvents()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191452)

Комментарий исходника

```
Deletes all the recycled sync events contained by the pools
```

<a id="sym-1213705"></a>

## FGenericPlatformProcess::ReturnSynchEventToPool

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 799 · prototype

```
void FGenericPlatformProcess::ReturnSynchEventToPool(FEvent * Event)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191453)

Комментарий исходника

```
Returns an event to the pool.

@param Event The event to return.
@see CreateSynchEvent, GetSynchEventFromPool
```

<a id="sym-1213706"></a>

## FGenericPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 806 · prototype

```
class:FRunnableThread * FGenericPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191454)

Комментарий исходника

```
Creates the platform-specific runnable thread. This should only be called from FRunnableThread::Create.

@return The newly created thread
```

<a id="sym-1213707"></a>

## FGenericPlatformProcess::ClosePipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 815 · prototype

```
void FGenericPlatformProcess::ClosePipe(void * ReadPipe,void * WritePipe)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191455)

Комментарий исходника

```
Closes an anonymous pipe.

@param ReadPipe The handle to the read end of the pipe.
@param WritePipe The handle to the write end of the pipe.
@see CreatePipe, ReadPipe
```

<a id="sym-1213708"></a>

## FGenericPlatformProcess::CreatePipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 829 · prototype

```
bool FGenericPlatformProcess::CreatePipe(void * & ReadPipe,void * & WritePipe,bool bWritePipeLocal=false)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191456)

Комментарий исходника

```
Creates a writable anonymous pipe.

Anonymous pipes can be used to capture and/or redirect STDOUT and STDERROR of a process.
The pipe created by this method can be passed into CreateProc as Write

@param ReadPipe Will hold the handle to the read end of the pipe.
@param WritePipe Will hold the handle to the write end of the pipe.
@parm bWritePipeLocal indicates that the write pipe end will be used locally, instead of the read pipe
@return true on success, false otherwise.
@see ClosePipe, ReadPipe
```

<a id="sym-1213709"></a>

## FGenericPlatformProcess::ReadPipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 838 · prototype

```
FString FGenericPlatformProcess::ReadPipe(void * ReadPipe)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191457)

Комментарий исходника

```
Reads all pending data from an anonymous pipe, such as STDOUT or STDERROR of a process.

@param Pipe The handle to the pipe to read from.
@return A string containing the read data.
@see ClosePipe, CreatePipe
```

<a id="sym-1213710"></a>

## FGenericPlatformProcess::ReadPipeToArray

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 848 · prototype

```
bool FGenericPlatformProcess::ReadPipeToArray(void * ReadPipe,TArray<uint8> & Output)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191458)

Комментарий исходника

```
Reads all pending data from an anonymous pipe, such as STDOUT or STDERROR of a process.

@param Pipe The handle to the pipe to read from.
@param Output The data read.
@return true if successful (i.e. any data was read)
@see ClosePipe, CreatePipe
```

<a id="sym-1213711"></a>

## FGenericPlatformProcess::WritePipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 859 · prototype

```
bool FGenericPlatformProcess::WritePipe(void * WritePipe,const FString & Message,FString * OutWritten=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191459)

Комментарий исходника

```
Sends the message to process through pipe

@param WritePipe Pipe for writing.
@param Message The message to be written.
@param OutWritten Optional parameter to know how much of the string written.
@return True if all bytes written successfully.
@see CreatePipe, ClosePipe, ReadPipe
```

<a id="sym-1213712"></a>

## FGenericPlatformProcess::WritePipe

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 871 · prototype

```
bool FGenericPlatformProcess::WritePipe(void * WritePipe,const uint8 * Data,const int32 DataLength,int32 * OutDataLength=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191460)

Комментарий исходника

```
Sends data to process through pipe

@param WritePipe Pipe for writing.
@param Data The data to be written.
@param DataLength how many bytes to write.
@param OutDataLength Optional parameter to know how many bytes had been written.
@return True if all bytes written successfully.
@see CreatePipe, ClosePipe, ReadPipe
```

<a id="sym-1213713"></a>

## FGenericPlatformProcess::SupportsMultithreading

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 879 · prototype

```
bool FGenericPlatformProcess::SupportsMultithreading()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191461)

Комментарий исходника

```
Gets whether this platform can use multiple threads.

@return true if the platform can use multiple threads, false otherwise.
```

<a id="sym-1213714"></a>

## FGenericPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 889 · prototype

```
FSemaphore * FGenericPlatformProcess::NewInterprocessSynchObject(const FString & Name,bool bCreate,uint32 MaxLocks=1)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191464)

Комментарий исходника

```
Creates or opens an interprocess synchronization object.

@param Name name (so we can use it across processes).
@param bCreate If true, the function will try to create, otherwise will try to open existing.
@param MaxLocks Maximum amount of locks that the semaphore can have (pass 1 to make it act as mutex).
@return Pointer to heap allocated semaphore object. Caller is responsible for deletion.
```

<a id="sym-1213715"></a>

## FGenericPlatformProcess::NewInterprocessSynchObject

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 899 · prototype

```
FSemaphore * FGenericPlatformProcess::NewInterprocessSynchObject(const TCHAR * Name,bool bCreate,uint32 MaxLocks=1)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191465)

Комментарий исходника

```
Creates or opens an interprocess synchronization object.

@param Name name (so we can use it across processes).
@param bCreate If true, the function will try to create, otherwise will try to open existing.
@param MaxLocks Maximum amount of locks that the semaphore can have (pass 1 to make it act as mutex).
@return Pointer to heap allocated semaphore object. Caller is responsible for deletion.
```

<a id="sym-1213716"></a>

## FGenericPlatformProcess::DeleteInterprocessSynchObject

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 906 · prototype

```
bool FGenericPlatformProcess::DeleteInterprocessSynchObject(FSemaphore * Object)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191466)

Комментарий исходника

```
Deletes an interprocess synchronization object.

@param Object object to destroy.
```

<a id="sym-1213717"></a>

## FGenericPlatformProcess::Daemonize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 913 · prototype

```
bool FGenericPlatformProcess::Daemonize()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191467)

Комментарий исходника

```
Makes process run as a system service (daemon), i.e. detaches it from whatever user session it was initially run from.

@return true if successful, false otherwise.
```

<a id="sym-1213718"></a>

## FGenericPlatformProcess::IsFirstInstance

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 918 · prototype

```
bool FGenericPlatformProcess::IsFirstInstance()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191468)

Комментарий исходника

```
Checks if we're the first instance. An instance can become first if the previous first instance quits before it.
```

<a id="sym-1213719"></a>

## FGenericPlatformProcess::CeaseBeingFirstInstance

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 923 · prototype

```
void FGenericPlatformProcess::CeaseBeingFirstInstance()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191469)

Комментарий исходника

```
Stop reporting that we are the first instance
```

<a id="sym-1213720"></a>

## FGenericPlatformProcess::TearDown

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 928 · prototype

```
void FGenericPlatformProcess::TearDown()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191471)

Комментарий исходника

```
Tears down allocated process resources.
```

<a id="sym-1213721"></a>

## FGenericPlatformProcess::SkipWaitForStats

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 933 · function

```
bool FGenericPlatformProcess::SkipWaitForStats()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 933–933

```
933 Возвращает false
```

<a id="sym-1213722"></a>

## FGenericPlatformProcess::TryGetMemoryUsage

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 938 · function

```
bool FGenericPlatformProcess::TryGetMemoryUsage(FProcHandle & ProcessHandle,FPlatformProcessMemoryStats & OutStats)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 938–938

```
938 Возвращает false
```

<a id="sym-1213723"></a>

## FGenericPlatformProcess::GetDesiredThreadForUObjectReferenceCollector

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 943 · prototype

```
ENamedThreads::Type FGenericPlatformProcess::GetDesiredThreadForUObjectReferenceCollector()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191472)

Комментарий исходника

```
specifies the thread to use for UObject reference collection
```

<a id="sym-1213724"></a>

## FGenericPlatformProcess::ModifyThreadAssignmentForUObjectReferenceCollector

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 948 · prototype

```
void FGenericPlatformProcess::ModifyThreadAssignmentForUObjectReferenceCollector(int32 & NumThreads,int32 & NumBackgroundThreads,ENamedThreads::Type & NormalThreadName,ENamedThreads::Type & BackgroundThreadName)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191473)

Комментарий исходника

```
allows a platform to override the threading configuration for reference collection
```

<a id="sym-1213725"></a>

## FGenericPlatformProcess::CreateProcessSentinelObject

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 953 · prototype

```
TSharedPtr<IProcessSentinel> FGenericPlatformProcess::CreateProcessSentinelObject()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191481)

Комментарий исходника

```
Create a GenericProcessSentinel, or a subclass, object
```

<a id="sym-1213726"></a>

## FGenericPlatformProcess::CreateProcessSentinel

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 958 · prototype

```
TSharedPtr<IProcessSentinel> FGenericPlatformProcess::CreateProcessSentinel(const TCHAR * Name,const FString & Contents)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191482)

Комментарий исходника

```
Create a GenericProcessSentinel, or a subclass, object, and then uses it to create the actual sentinel file on disk
```

<a id="sym-1213727"></a>

## FGenericPlatformProcess::Yield

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 964 · function

```
void FGenericPlatformProcess::Yield()
```

AST · строки 964–978

```
966 Ветка препроцессора — #if PLATFORM_USE_SSE2_FOR_THREAD_YIELD
967   Вызывает _mm_pause()
968   Ветка препроцессора — #elif PLATFORM_CPU_ARM_FAMILY
969     Ветка препроцессора — # if defined(_MSC_VER)
970       Вызывает __isb(0)
971       Ветка препроцессора — # else
972         Операция — __asm__ __volatile__("isb")
974     Ветка препроцессора — #else
976       Вызывает unimplemented()
```

<a id="sym-1213728"></a>

## FGenericPlatformProcess::YieldCycles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 984 · function

```
void FGenericPlatformProcess::YieldCycles(uint64 Cycles)
```

AST с фрагментами · строки 984–1041

```
986 Ветка препроцессора — #if PLATFORM_CPU_X86_FAMILY
987   Объявляет — auto ReadCycleCounter = []() { #if defined(_MSC_VER) return __rdtsc(); #elif PLATFORM_APPLE return mach_absolute_time(); #elif __has_builtin(__builtin_readcyclecounter) return __builtin_readcyclecounter(); #else // the platform with other architectures must override this to not have this function be called unimplemented(); #endif };
1001   Объявляет — uint64 start = ReadCycleCounter();
1003   Записывает в Cycles значение start != 0 ? Cycles : 0
1005   Ветка препроцессора — #if PLATFORM_WINDOWS
1006     Если (FPlatformMisc::HasTimedPauseCPUFeature())
1008       Объявляет — uint64 PauseCycles = ReadCycleCounter() + Cycles;
1009       Ветка препроцессора — #if defined(_MSC_VER)
1010         Вызывает _tpause(0, PauseCycles)
1011         Ветка препроцессора — #elif __has_builtin(__builtin_ia32_tpause)
1012           Вызывает __builtin_ia32_tpause(0, (uint32)(PauseCycles >> 32), (uint32)PauseCycles)
1013           Ветка препроцессора — #else
1014             Операция — # error Unsupported architecture!
1017     Фрагмент с неоднозначным синтаксисом — else
1020   Тело цикла — do
1022     Вызывает Yield()
1020   Условие продолжения — ((ReadCycleCounter() - start) < Cycles)
1026   Ветка препроцессора — #else
1028     Цикл — for (uint64 i = 0; i < Cycles; i++)
1030       Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
1031         Ветка препроцессора — # if defined(_MSC_VER)
1032           Вызывает __yield()
1033           Ветка препроцессора — # else
1034             Вызывает __builtin_arm_yield()
1036         Ветка препроцессора — #else
1037           Операция — # error "Not implemented on this platform"
```

<a id="sym-1213729"></a>

## FGenericPlatformProcess::YieldCycles::__anona818da460102

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProcess.h, строка 988 · function

```
FGenericPlatformProcess::YieldCycles::__anona818da460102()
```

Лямбда AST · строки 988–999

```
987 Захват лямбды — []
989 Ветка препроцессора — #if defined(_MSC_VER)
990   Возвращает __rdtsc()
991   Ветка препроцессора — #elif PLATFORM_APPLE
992     Возвращает mach_absolute_time()
993     Ветка препроцессора — #elif __has_builtin(__builtin_readcyclecounter)
994       Возвращает __builtin_readcyclecounter()
995       Ветка препроцессора — #else
997         Вызывает unimplemented()
```

<a id="sym-1213730"></a>

## FGenericPlatformProperties::GetPhysicsFormat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 23 · function

```
UE_FORCEINLINE_HINT const char * FGenericPlatformProperties::GetPhysicsFormat()
```

AST · строки 23–26

```
25 Возвращает "Chaos"
```

<a id="sym-1213731"></a>

## FGenericPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 33 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::HasEditorOnlyData()
```

AST · строки 33–36

```
35 Возвращает WITH_EDITORONLY_DATA
```

<a id="sym-1213732"></a>

## FGenericPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 45 · prototype

```
const char * FGenericPlatformProperties::IniPlatformName()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191483)

Комментарий исходника

```
Gets the name of this platform when loading INI files. Defaults to PlatformName.

Note: MUST be implemented per platform.

@return Platform name.
```

<a id="sym-1213733"></a>

## FGenericPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 52 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsGameOnly()
```

AST · строки 52–55

```
54 Возвращает UE_GAME
```

<a id="sym-1213734"></a>

## FGenericPlatformProperties::IsServerOnly

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 62 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsServerOnly()
```

AST · строки 62–65

```
64 Возвращает UE_SERVER
```

<a id="sym-1213735"></a>

## FGenericPlatformProperties::IsClientOnly

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 72 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsClientOnly()
```

Возвращает результат применения оператора ! к WITH_SERVER_CODE.

AST · строки 72–75

```
74 Возвращает !WITH_SERVER_CODE
```

<a id="sym-1213736"></a>

## FGenericPlatformProperties::IsMonolithicBuild

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 80 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsMonolithicBuild()
```

AST · строки 80–83

```
82 Возвращает IS_MONOLITHIC
```

<a id="sym-1213737"></a>

## FGenericPlatformProperties::IsMergedModulesBuild

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 88 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsMergedModulesBuild()
```

AST · строки 88–91

```
90 Возвращает UE_MERGED_MODULES
```

<a id="sym-1213738"></a>

## FGenericPlatformProperties::IsProgram

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsProgram()
```

AST · строки 96–99

```
98 Возвращает IS_PROGRAM
```

<a id="sym-1213739"></a>

## FGenericPlatformProperties::IsLittleEndian

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 106 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1213740"></a>

## FGenericPlatformProperties::PlatformName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 118 · prototype

```
UE_FORCEINLINE_HINT const char * FGenericPlatformProperties::PlatformName()
```

Комментарий исходника

```
Gets the name of this platform

Note: MUST be implemented per platform.

@return Platform Name.
```

<a id="sym-1213741"></a>

## FGenericPlatformProperties::PlatformVariantName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 128 · function

```
UE_FORCEINLINE_HINT const char * FGenericPlatformProperties::PlatformVariantName()
```

AST · строки 128–131

```
130 Возвращает ""
```

<a id="sym-1213742"></a>

## FGenericPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 138 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::RequiresCookedData()
```

AST · строки 138–141

```
140 Возвращает !HasEditorOnlyData()
```

<a id="sym-1213743"></a>

## FGenericPlatformProperties::HasSecurePackageFormat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 148 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::HasSecurePackageFormat()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 148–151

```
150 Возвращает false
```

<a id="sym-1213744"></a>

## FGenericPlatformProperties::RequiresUserCredentials

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 158 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::RequiresUserCredentials()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 158–161

```
160 Возвращает false
```

<a id="sym-1213745"></a>

## FGenericPlatformProperties::SupportsBuildTarget

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 169 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsBuildTarget(EBuildTargetType TargetType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–172

```
171 Возвращает true
```

<a id="sym-1213746"></a>

## FGenericPlatformProperties::SupportsAutoSDK

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 177 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsAutoSDK()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1213747"></a>

## FGenericPlatformProperties::SupportsGrayscaleSRGB

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 187 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsGrayscaleSRGB()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 187–190

```
189 Возвращает true
```

<a id="sym-1213748"></a>

## FGenericPlatformProperties::SupportsMultipleGameInstances

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 197 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMultipleGameInstances()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 197–200

```
199 Возвращает false
```

<a id="sym-1213749"></a>

## FGenericPlatformProperties::SupportsWindowedMode

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 207 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsWindowedMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 207–210

```
209 Возвращает false
```

<a id="sym-1213750"></a>

## FGenericPlatformProperties::AllowsFramerateSmoothing

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 215 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::AllowsFramerateSmoothing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–218

```
217 Возвращает true
```

<a id="sym-1213751"></a>

## FGenericPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 223 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsAudioStreaming()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 223–226

```
225 Возвращает false
```

<a id="sym-1213752"></a>

## FGenericPlatformProperties::SupportsHighQualityLightmaps

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 228 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsHighQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–231

```
230 Возвращает true
```

<a id="sym-1213753"></a>

## FGenericPlatformProperties::SupportsLowQualityLightmaps

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 233 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsLowQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 233–236

```
235 Возвращает true
```

<a id="sym-1213754"></a>

## FGenericPlatformProperties::SupportsDistanceFieldShadows

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 238 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsDistanceFieldShadows()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 238–241

```
240 Возвращает true
```

<a id="sym-1213755"></a>

## FGenericPlatformProperties::SupportsDistanceFieldAO

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 243 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsDistanceFieldAO()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 243–246

```
245 Возвращает true
```

<a id="sym-1213756"></a>

## FGenericPlatformProperties::SupportsTextureStreaming

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 248 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsTextureStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-1213757"></a>

## FGenericPlatformProperties::SupportsMeshLODStreaming

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 253 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMeshLODStreaming()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 253–256

```
255 Возвращает false
```

<a id="sym-1213758"></a>

## FGenericPlatformProperties::SupportsMemoryMappedFiles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 258 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMemoryMappedFiles()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 258–261

```
260 Возвращает false
```

<a id="sym-1213759"></a>

## FGenericPlatformProperties::SupportsMemoryMappedAudio

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 263 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMemoryMappedAudio()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 263–266

```
265 Возвращает false
```

<a id="sym-1213760"></a>

## FGenericPlatformProperties::SupportsMemoryMappedAnimation

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 268 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMemoryMappedAnimation()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–271

```
270 Возвращает false
```

<a id="sym-1213761"></a>

## FGenericPlatformProperties::GetMemoryMappingAlignment

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 273 · function

```
UE_FORCEINLINE_HINT int64 FGenericPlatformProperties::GetMemoryMappingAlignment()
```

AST · строки 273–276

```
275 Возвращает 0
```

<a id="sym-1213762"></a>

## FGenericPlatformProperties::GetMaxSupportedVirtualMemoryAlignment

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 279 · function

```
UE_FORCEINLINE_HINT int FGenericPlatformProperties::GetMaxSupportedVirtualMemoryAlignment()
```

AST · строки 279–282

```
281 Возвращает 4096
```

<a id="sym-1213763"></a>

## FGenericPlatformProperties::SupportsRayTracing

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 284 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsRayTracing()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–287

```
286 Возвращает false
```

<a id="sym-1213764"></a>

## FGenericPlatformProperties::SupportsLumenGI

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 289 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsLumenGI()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-1213765"></a>

## FGenericPlatformProperties::SupportsHardwareLZDecompression

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 294 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsHardwareLZDecompression()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–297

```
296 Возвращает false
```

<a id="sym-1213766"></a>

## FGenericPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 302 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–305

```
304 Возвращает true
```

<a id="sym-1213767"></a>

## FGenericPlatformProperties::SupportsMinimize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 307 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsMinimize()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 307–310

```
309 Возвращает false
```

<a id="sym-1213768"></a>

## FGenericPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 313 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 313–316

```
315 Возвращает false
```

<a id="sym-1213769"></a>

## FGenericPlatformProperties::AllowsCallStackDumpDuringAssert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 319 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::AllowsCallStackDumpDuringAssert()
```

Возвращает результат IsProgram без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает IsProgram()
```

<a id="sym-1213770"></a>

## FGenericPlatformProperties::GetZlibReplacementFormat

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 326 · function

```
UE_FORCEINLINE_HINT const char * FGenericPlatformProperties::GetZlibReplacementFormat()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 326–329

```
328 Возвращает nullptr
```

<a id="sym-1213771"></a>

## FGenericPlatformProperties::RequiresOriginalReleaseVersionForPatch

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 332 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::RequiresOriginalReleaseVersionForPatch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 332–335

```
334 Возвращает false
```

<a id="sym-1213772"></a>

## FGenericPlatformProperties::HasNonTrivialPatchGeneration

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformProperties.h, строка 338 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformProperties::HasNonTrivialPatchGeneration()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 338–341

```
340 Возвращает false
```

<a id="sym-1213773"></a>

## FProgramCounterSymbolInfo::FProgramCounterSymbolInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 72 · prototype

```
FProgramCounterSymbolInfo::FProgramCounterSymbolInfo()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191484)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1213774"></a>

## FProgramCounterSymbolInfoEx::FProgramCounterSymbolInfoEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 99 · prototype

```
FProgramCounterSymbolInfoEx::FProgramCounterSymbolInfoEx(FString InModuleName="",FString InFunctionName="",FString InFilename="",uint32 InLineNumber=0,uint64 InSymbolDisplacement=0,uint64 InOffsetInModule=0,uint64 InProgramCounter=0)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191485)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1213775"></a>

## FGenericPlatformStackWalk::Init

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 127 · prototype

```
void FGenericPlatformStackWalk::Init()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191486)

Комментарий исходника

```
Initializes options related to stack walking from ini, i.e. how detailed the stack walking should be, performance settings etc.
```

<a id="sym-1213776"></a>

## FGenericPlatformStackWalk::InitStackWalking

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 132 · function

```
bool FGenericPlatformStackWalk::InitStackWalking()
```

AST · строки 132–135

```
134 Возвращает 1
```

<a id="sym-1213777"></a>

## FGenericPlatformStackWalk::InitStackWalkingForProcess

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 142 · function

```
bool FGenericPlatformStackWalk::InitStackWalkingForProcess(const FProcHandle & Process)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 142–145

```
144 Возвращает false
```

<a id="sym-1213778"></a>

## FGenericPlatformStackWalk::ProgramCounterToHumanReadableString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 166 · prototype

```
bool FGenericPlatformStackWalk::ProgramCounterToHumanReadableString(int32 CurrentCallDepth,uint64 ProgramCounter,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,FGenericCrashContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191488)

Комментарий исходника

```
Converts the passed in program counter address to a human readable string and appends it to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.
@warning: Please, do not override this method. Can't be modified or altered without notice.

This method is the same for all platforms to simplify parsing by the crash processor.

Example formatted line:

UE4Editor_Core!FOutputDeviceWindowsError::Serialize() (0xddf1bae5) + 620 bytes [\engine\source\runtime\core\private\windows\windowsplatformoutputdevices.cpp:110]
ModuleName!FunctionName (ProgramCounter) + offset bytes [StrippedFilepath:LineNumber]

@param	CurrentCallDepth		Depth of the call, if known (-1 if not - note that some platforms may not return meaningful information in the latter case)
@param	ProgramCounter			Address to look symbol information up for
@param	HumanReadableString		String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	Context					Pointer to crash context, if any
@return	true if the symbol was found, otherwise false
```

<a id="sym-1213779"></a>

## FGenericPlatformStackWalk::SymbolInfoToHumanReadableString

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 186 · prototype

```
bool FGenericPlatformStackWalk::SymbolInfoToHumanReadableString(const FProgramCounterSymbolInfo & SymbolInfo,ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191489)

Комментарий исходника

```
Converts the passed in symbol information to a human readable string and appends it to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.
@warning: Please, do not override this method. Can't be modified or altered without notice.

This method is the same for all platforms to simplify parsing by the crash processor.

Example formatted line:

UE4Editor_Core!FOutputDeviceWindowsError::Serialize() (0xddf1bae5) + 620 bytes [\engine\source\runtime\core\private\windows\windowsplatformoutputdevices.cpp:110]
ModuleName!FunctionName (ProgramCounter) + offset bytes [StrippedFilepath:LineNumber]

@param	SymbolInfo				Symbol information
@param	HumanReadableString		String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	Context					Pointer to crash context, if any
@return	true if the symbol was found, otherwise false
```

<a id="sym-1213780"></a>

## FGenericPlatformStackWalk::SymbolInfoToHumanReadableStringEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 189 · prototype

```
bool FGenericPlatformStackWalk::SymbolInfoToHumanReadableStringEx(const FProgramCounterSymbolInfoEx & SymbolInfo,FString & out_HumanReadableString)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191490)

Комментарий исходника

```
Same as above, but can be used with external applications.
```

<a id="sym-1213781"></a>

## FGenericPlatformStackWalk::ProgramCounterToSymbolInfo

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 198 · function

```
void FGenericPlatformStackWalk::ProgramCounterToSymbolInfo(uint64 ProgramCounter,FProgramCounterSymbolInfo & out_SymbolInfo)
```

Выполняет присваивание out_SymbolInfo.ProgramCounter из ProgramCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
```

<a id="sym-1213782"></a>

## FGenericPlatformStackWalk::ProgramCounterToSymbolInfoEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 204 · function

```
void FGenericPlatformStackWalk::ProgramCounterToSymbolInfoEx(uint64 ProgramCounter,FProgramCounterSymbolInfoEx & out_SymbolInfo)
```

Выполняет присваивание out_SymbolInfo.ProgramCounter из ProgramCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в out_SymbolInfo.ProgramCounter значение ProgramCounter
```

<a id="sym-1213783"></a>

## FGenericPlatformStackWalk::CaptureStackBackTrace

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 216 · prototype

```
uint32 FGenericPlatformStackWalk::CaptureStackBackTrace(uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191491)

Комментарий исходника

```
Capture a stack backtrace and optionally use the passed in exception pointers.

@param	BackTrace			[out] Pointer to array to take backtrace
@param	MaxDepth			Entries in BackTrace array
@param	Context				Optional thread context information
```

<a id="sym-1213784"></a>

## FGenericPlatformStackWalk::CaptureThreadStackBackTrace

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 226 · prototype

```
uint32 FGenericPlatformStackWalk::CaptureThreadStackBackTrace(uint64 ThreadId,uint64 * BackTrace,uint32 MaxDepth,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191492)

Комментарий исходника

```
Capture a stack backtrace for a specific thread.

@param	ThreadId			ID of the thread to trace
@param	BackTrace			[out] Pointer to array to take backtrace
@param	MaxDepth			Entries in BackTrace array
@param	Context				Optional thread context information
```

<a id="sym-1213785"></a>

## FGenericPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 237 · prototype

```
FORCENOINLINE void FGenericPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,void * Context=nullptr)
```

Комментарий исходника

```
Walks the stack and appends the human readable string to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.

@param	HumanReadableString	String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	IgnoreCount			Number of stack entries to ignore (some are guaranteed to be in the stack walking code)
@param	Context				Optional thread context information
```

<a id="sym-1213786"></a>

## FGenericPlatformStackWalk::StackWalkAndDump

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 248 · prototype

```
void FGenericPlatformStackWalk::StackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191494)

Комментарий исходника

```
Walks the stack and appends the human readable string to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.

@param	HumanReadableString	String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	ProgramCounter		Instruction address that should be at the top of the stack
@param	Context				Optional thread context information
```

<a id="sym-1213787"></a>

## FGenericPlatformStackWalk::GetStack

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 259 · prototype

```
TArray<FProgramCounterSymbolInfo> FGenericPlatformStackWalk::GetStack(int32 IgnoreCount,int32 MaxDepth=100,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191497)

Комментарий исходника

```
Walks the stack and updates the Stack array with the symbol information for each line in the stack.

@param	IgnoreCount			Number of stack entries to ignore (some are guaranteed to be in the stack walking code)
@param	MaxDepth			The maximum depth to trace, can't be more than 100, offset from IgnoreCount.
@param	Context				Optional thread context information

@return	The stack of symbols to return.
```

<a id="sym-1213788"></a>

## FGenericPlatformStackWalk::ThreadStackWalkAndDump

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 270 · function

```
void FGenericPlatformStackWalk::ThreadStackWalkAndDump(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 ThreadId)
```

AST · строки 270–272

```
271 Пустое тело функции.
```

<a id="sym-1213789"></a>

## FGenericPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 284 · prototype

```
void FGenericPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,int32 IgnoreCount,uint32 Flags,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191495)

Комментарий исходника

```
Walks the stack and appends the human readable string to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.

@param	HumanReadableString	String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	IgnoreCount			Number of stack entries to ignore (some are guaranteed to be in the stack walking code)
@param   Flags				Used to pass additional information (see StackWalkFlags)
@param	Context				Optional thread context information
```

<a id="sym-1213790"></a>

## FGenericPlatformStackWalk::StackWalkAndDumpEx

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 295 · prototype

```
void FGenericPlatformStackWalk::StackWalkAndDumpEx(ANSICHAR * HumanReadableString,SIZE_T HumanReadableStringSize,void * ProgramCounter,uint32 Flags,void * Context=nullptr)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191496)

Комментарий исходника

```
Walks the stack and appends the human readable string to the passed in one.
@warning: The code assumes that HumanReadableString is large enough to contain the information.

@param	HumanReadableString	String to concatenate information with
@param	HumanReadableStringSize size of string in characters
@param	ProgramCounter		Instruction address that should be at the top of the stack
@param   Flags				Used to pass additional information (see StackWalkFlags)
@param	Context				Optional thread context information
```

<a id="sym-1213791"></a>

## FGenericPlatformStackWalk::GetProcessModuleCount

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 300 · function

```
int32 FGenericPlatformStackWalk::GetProcessModuleCount()
```

AST · строки 300–303

```
302 Возвращает 0
```

<a id="sym-1213792"></a>

## FGenericPlatformStackWalk::GetProcessModuleSignatures

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 313 · function

```
int32 FGenericPlatformStackWalk::GetProcessModuleSignatures(FStackWalkModuleInfo * ModuleSignatures,const int32 ModuleSignaturesSize)
```

AST · строки 313–316

```
315 Возвращает 0
```

<a id="sym-1213793"></a>

## FGenericPlatformStackWalk::GetSymbolMetaData

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 324 · prototype

```
TMap<FName,FString> FGenericPlatformStackWalk::GetSymbolMetaData()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191498)

Комментарий исходника

```
Gets the meta-data associated with all symbols of this target.
This may include things that are needed to perform further offline processing of symbol information (eg, the source binary).

@return	A map containing the meta-data (if any).
```

<a id="sym-1213794"></a>

## FGenericPlatformStackWalk::CopyVirtualPathToLocal

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 327 · prototype

```
void FGenericPlatformStackWalk::CopyVirtualPathToLocal(char * Dest,int32 DestCapacity,const char * Source)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191499)

Комментарий исходника

```
Converts virtual path to local and write local path to Dest. If no virtual path if sound, Source will be written
```

<a id="sym-1213795"></a>

## FGenericPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStackWalk.h, строка 332 · prototype

```
bool FGenericPlatformStackWalk::WantsDetailedCallstacksInNonMonolithicBuilds()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191487)

Комментарий исходника

```
Returns true if non-monolithic builds should produce full callstacks in the log (and load all debug symbols)
```

<a id="sym-1213796"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 17 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * String1,const ANSICHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191503)

<a id="sym-1213797"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 18 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const WIDECHAR * String1,const WIDECHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191504)

<a id="sym-1213798"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 19 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF8CHAR * String1,const UTF8CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191505)

<a id="sym-1213799"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 20 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF16CHAR * String1,const UTF16CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191506)

<a id="sym-1213800"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 21 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF32CHAR * String1,const UTF32CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191507)

<a id="sym-1213801"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 23 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * String1,const WIDECHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191508)

<a id="sym-1213802"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 24 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * String1,const UTF8CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191509)

<a id="sym-1213803"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 25 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * String1,const UTF16CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191510)

<a id="sym-1213804"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 26 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const ANSICHAR * String1,const UTF32CHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191511)

<a id="sym-1213805"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 27 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const WIDECHAR * String1,const ANSICHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191512)

<a id="sym-1213806"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 28 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF8CHAR * String1,const ANSICHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191513)

<a id="sym-1213807"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 29 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF16CHAR * String1,const ANSICHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191514)

<a id="sym-1213808"></a>

## FGenericPlatformStricmp::Stricmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 30 · prototype

```
int32 FGenericPlatformStricmp::Stricmp(const UTF32CHAR * String1,const ANSICHAR * String2)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191515)

<a id="sym-1213809"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 32 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191516)

<a id="sym-1213810"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 33 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const WIDECHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191517)

<a id="sym-1213811"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 34 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF8CHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191518)

<a id="sym-1213812"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 35 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF16CHAR * String1,const UTF16CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191519)

<a id="sym-1213813"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 36 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF32CHAR * String1,const UTF32CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191520)

<a id="sym-1213814"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 38 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191521)

<a id="sym-1213815"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 39 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191522)

<a id="sym-1213816"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 40 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * String1,const UTF16CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191523)

<a id="sym-1213817"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 41 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const ANSICHAR * String1,const UTF32CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191524)

<a id="sym-1213818"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 42 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const WIDECHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191525)

<a id="sym-1213819"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 43 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF8CHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191526)

<a id="sym-1213820"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 44 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF16CHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191527)

<a id="sym-1213821"></a>

## FGenericPlatformStricmp::Strnicmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformStricmp.h, строка 45 · prototype

```
int32 FGenericPlatformStricmp::Strnicmp(const UTF32CHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191528)

<a id="sym-1213822"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 19 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const WIDECHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191585)

Комментарий исходника

```
The Dest parameter is just used for overload resolution
```

<a id="sym-1213823"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 20 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const WIDECHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191586)

<a id="sym-1213824"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 21 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const UCS2CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191587)

<a id="sym-1213825"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 22 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const UCS2CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191588)

<a id="sym-1213826"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 23 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const UTF32CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191589)

<a id="sym-1213827"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 24 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UTF8CHAR * Dest,const UTF32CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191590)

<a id="sym-1213828"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 25 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const ANSICHAR * Dest,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191591)

<a id="sym-1213829"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 26 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const ANSICHAR * Dest,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191592)

<a id="sym-1213830"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 27 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const WIDECHAR * Dest,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191593)

<a id="sym-1213831"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 28 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const WIDECHAR * Dest,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191594)

<a id="sym-1213832"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 29 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UCS2CHAR * Dest,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191595)

<a id="sym-1213833"></a>

## UE::Core::Private::GetConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 30 · prototype

```
int32 UE::Core::Private::GetConvertedLength(const UCS2CHAR * Dest,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191596)

<a id="sym-1213834"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 32 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const WIDECHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191597)

<a id="sym-1213835"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 33 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const WIDECHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191598)

<a id="sym-1213836"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 34 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UCS2CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191599)

<a id="sym-1213837"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 35 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UCS2CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191600)

<a id="sym-1213838"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 36 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UTF32CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191601)

<a id="sym-1213839"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 37 · prototype

```
UTF8CHAR * UE::Core::Private::Convert(UTF8CHAR * Dest,int32 DestLen,const UTF32CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191602)

<a id="sym-1213840"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 38 · prototype

```
ANSICHAR * UE::Core::Private::Convert(ANSICHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191603)

<a id="sym-1213841"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 39 · prototype

```
ANSICHAR * UE::Core::Private::Convert(ANSICHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191604)

<a id="sym-1213842"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 40 · prototype

```
WIDECHAR * UE::Core::Private::Convert(WIDECHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191605)

<a id="sym-1213843"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 41 · prototype

```
WIDECHAR * UE::Core::Private::Convert(WIDECHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191606)

<a id="sym-1213844"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 42 · prototype

```
UCS2CHAR * UE::Core::Private::Convert(UCS2CHAR * Dest,int32 DestLen,const UTF8CHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191607)

<a id="sym-1213845"></a>

## UE::Core::Private::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 43 · prototype

```
UCS2CHAR * UE::Core::Private::Convert(UCS2CHAR * Dest,int32 DestLen,const UTF8CHAR * Src,int32 SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191608)

<a id="sym-1213846"></a>

## FGenericPlatformString::CanConvertCodepoint

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 70 · function

```
bool FGenericPlatformString::CanConvertCodepoint(SourceEncoding Codepoint)
```

AST · строки 70–103

```
74 Операция — static_assert(TIsCharType<SourceEncoding>::Value, "Source encoding is not a char type");
75 Операция — static_assert(TIsCharType<DestEncoding >::Value, "Destination encoding is not a char type");
78 Операция — static_assert(TIsFixedWidthCharEncoding_V<SourceEncoding>, "Source encoding is not fixed-width");
80 Если (TIsCharEncodingSimplyConvertibleTo_V<SourceEncoding, DestEncoding>)
83   Возвращает true
85 Иначе
85   Если (!TIsFixedWidthCharEncoding_V<DestEncoding>)
88     Возвращает true
90   Иначе
90     Если (std::is_same_v<DestEncoding, ANSICHAR>)
92       Возвращает (uint32)Codepoint <= 0x7F
94     Иначе
98       Операция — static_assert(sizeof(SourceEncoding) == 4 && sizeof(DestEncoding) == 2, "Unimplemented conversion");
101       Возвращает (uint32)Codepoint <= 0xFFFF
```

<a id="sym-1213847"></a>

## FGenericPlatformString::GetEncodingTypeName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 112 · prototype

```
const TCHAR * FGenericPlatformString::GetEncodingTypeName()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1192.md#sym-1191534) · [вариант 2](symbols-1192.md#sym-1191535) · [вариант 3](symbols-1192.md#sym-1191536) · [вариант 4](symbols-1192.md#sym-1191537) · [вариант 5](symbols-1192.md#sym-1191538)

Комментарий исходника

```
Returns the string representing the name of the given encoding type.

@return The name of the CharType as a TCHAR string.
```

<a id="sym-1213848"></a>

## FGenericPlatformString::GetEncodingName

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 114 · function

```
const ANSICHAR * FGenericPlatformString::GetEncodingName()
```

AST · строки 114–117

```
116 Возвращает "UTF-16LE"
```

<a id="sym-1213849"></a>

## FGenericPlatformString::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 135 · function

```
DestEncoding * FGenericPlatformString::Convert(DestEncoding * Dest,int32 DestSize,const SourceEncoding * Src)
```

AST · строки 135–215

```
137 Если (TIsCharEncodingSimplyConvertibleTo_V<SourceEncoding, DestEncoding>)
139   Цикл — for (;;)
141     Если (DestSize == 0)
143       Возвращает nullptr
146     Если (!(*Dest++ = (DestEncoding)*Src++))
148       Возвращает Dest
151     Операция — --DestSize
154 Иначе
154   Если (TIsFixedWidthCharEncoding_V<SourceEncoding> && TIsFixedWidthCharEncoding_V<DestEncoding>)
156     Объявляет — DestEncoding* DestCopy = Dest;
157     Объявляет — const SourceEncoding* SrcCopy = Src;
158     Объявляет — int32 DestSizeCopy = DestSize;
160     Объявляет — bool bInvalidChars = false;
161     Цикл — for (;;)
163       Если (DestSize == 0)
165         Записывает в Dest значение nullptr
166         Выходит из ближайшего цикла или switch — break;
169       Объявляет — SourceEncoding SrcCh = *Src++;
170       Записывает в *Dest++ значение (DestEncoding)SrcCh
171       Если (!SrcCh)
173         Выходит из ближайшего цикла или switch — break;
175       Обновляет bInvalidChars операцией |= с !CanConvertCodepoint<DestEncoding>(SrcCh)
177       Операция — --DestSize
180     Если (bInvalidChars)
182       Цикл — for (;;)
184         Если (DestSizeCopy == 0)
186           Выходит из ближайшего цикла или switch — break;
189         Объявляет — SourceEncoding SrcCh = *SrcCopy++;
190         Если (!SrcCh)
192           Выходит из ближайшего цикла или switch — break;
194         Если (!CanConvertCodepoint<DestEncoding>(SrcCh))
196           Записывает в *DestCopy значение UNICODE_BOGUS_CHAR_CODEPOINT
198         Операция — ++DestCopy
200         Операция — --DestSizeCopy
204     Возвращает Dest
206   Иначе
208     Объявляет — DestEncoding* Result = UE::Core::Private::Convert(Dest, DestSize, Src);
209     Если (Result)
211       Записывает в *Result++ значение (DestEncoding)0
213     Возвращает Result
```

<a id="sym-1213850"></a>

## FGenericPlatformString::Convert

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 229 · function

```
DestEncoding * FGenericPlatformString::Convert(DestEncoding * Dest,int32 DestSize,const SourceEncoding * Src,int32 SrcSize)
```

AST · строки 229–279

```
231 Если (TIsCharEncodingCompatibleWith_V<SourceEncoding, DestEncoding>)
233   Если (DestSize < SrcSize)
235     Возвращает nullptr
238   Возвращает (DestEncoding*)Memcpy(Dest, Src, SrcSize * sizeof(SourceEncoding)) + SrcSize
240 Иначе
240   Если (TIsCharEncodingSimplyConvertibleTo_V<SourceEncoding, DestEncoding>)
242     Объявляет — const int32 Size = DestSize <= SrcSize ? DestSize : SrcSize;
243     Цикл — for (int I = 0; I < Size; ++I)
245       Объявляет — SourceEncoding SrcCh = Src[I];
246       Записывает в Dest[I] значение (DestEncoding)SrcCh
249     Возвращает DestSize < SrcSize ? nullptr : Dest + Size
251   Иначе
251     Если (TIsFixedWidthCharEncoding_V<SourceEncoding> && TIsFixedWidthCharEncoding_V<DestEncoding>)
253       Объявляет — const int32 Size = DestSize <= SrcSize ? DestSize : SrcSize;
254       Объявляет — bool bInvalidChars = false;
255       Цикл — for (int I = 0; I < Size; ++I)
257         Объявляет — SourceEncoding SrcCh = Src[I];
258         Записывает в Dest[I] значение (DestEncoding)SrcCh
259         Обновляет bInvalidChars операцией |= с !CanConvertCodepoint<DestEncoding>(SrcCh)
262       Если (bInvalidChars)
264         Цикл — for (int I = 0; I < Size; ++I)
266           Если (!CanConvertCodepoint<DestEncoding>(Src[I]))
268             Записывает в Dest[I] значение UNICODE_BOGUS_CHAR_CODEPOINT
273       Возвращает DestSize < SrcSize ? nullptr : Dest + Size
275     Иначе
277       Возвращает UE::Core::Private::Convert(Dest, DestSize, Src, SrcSize)
```

<a id="sym-1213851"></a>

## FGenericPlatformString::ConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 290 · function

```
int32 FGenericPlatformString::ConvertedLength(const SourceEncoding * Src)
```

AST · строки 290–306

```
292 Если (TIsCharEncodingSimplyConvertibleTo_V<SourceEncoding, DestEncoding> || (TIsFixedWidthCharEncoding_V<SourceEncoding> && TIsFixedWidthCharEncoding_V<DestEncoding>))
294   Объявляет — int32 Result = 0;
295   Цикл с условием — while (*Src)
297     Операция — ++Src
298     Операция — ++Result
300   Возвращает Result + 1
302 Иначе
304   Возвращает UE::Core::Private::GetConvertedLength((DestEncoding*)nullptr, Src) + 1
```

<a id="sym-1213852"></a>

## FGenericPlatformString::ConvertedLength

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 317 · function

```
int32 FGenericPlatformString::ConvertedLength(const SourceEncoding * Src,int32 SrcSize)
```

AST · строки 317–327

```
319 Если (TIsCharEncodingSimplyConvertibleTo_V<SourceEncoding, DestEncoding> || (TIsFixedWidthCharEncoding_V<SourceEncoding> && TIsFixedWidthCharEncoding_V<DestEncoding>))
321   Возвращает SrcSize
323 Иначе
325   Возвращает UE::Core::Private::GetConvertedLength((DestEncoding*)nullptr, Src, SrcSize)
```

<a id="sym-1213853"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 329 · prototype

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191612)

<a id="sym-1213854"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 330 · prototype

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191613)

<a id="sym-1213855"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 331 · prototype

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191614)

<a id="sym-1213856"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 332 · prototype

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191615)

<a id="sym-1213857"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 333 · prototype

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191616)

<a id="sym-1213858"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 334 · prototype

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191617)

<a id="sym-1213859"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 335 · prototype

```
int32 FGenericPlatformString::Strncmp(const ANSICHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191618)

<a id="sym-1213860"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 336 · prototype

```
int32 FGenericPlatformString::Strncmp(const WIDECHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191619)

<a id="sym-1213861"></a>

## FGenericPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 337 · prototype

```
int32 FGenericPlatformString::Strncmp(const UTF8CHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191620)

<a id="sym-1213862"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 359 · prototype

```
int32 FGenericPlatformString::FormatV(ANSICHAR * Dest,SIZE_T DestSize,const ANSICHAR * Format,va_list Args)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191610)

Комментарий исходника

```
Format to a destination buffer. Similar to vsnprintf.

Writes the formatted output to Dest, up to a maximum of DestSize-1 characters, excluding the null terminator.
Content of Dest is undefined when the return value is outside of the range [0, DestSize).
A return value is calculated even when DestSize is 0, in which case Dest may be null.
A null terminator is always written unless DestSize is 0.
Success is indicated by ReturnValue >= 0 && ReturnValue < DestSize.

%hs is always treated as UTF-8.
%ls is always treated as UTF-16.
%s is treated as UTF-8 for narrow format strings and UTF-16 for wide format strings.

@param Dest   Pointer to the destination buffer to write to.
@param DestSize   Maximum number of characters to write to Dest, including the null terminator.
@param Format   Format string with which to format the output.
@param Args   Arguments containing the data referenced by the format string.
@return Number of characters, excluding the null terminator, that would be
        written to Dest if DestSize was ignored, or -1 on error.
```

<a id="sym-1213863"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 360 · prototype

```
int32 FGenericPlatformString::FormatV(WIDECHAR * Dest,SIZE_T DestSize,const WIDECHAR * Format,va_list Args)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191611)

Комментарий исходника

```
Format to a destination buffer. Similar to vsnprintf.

Writes the formatted output to Dest, up to a maximum of DestSize-1 characters, excluding the null terminator.
Content of Dest is undefined when the return value is outside of the range [0, DestSize).
A return value is calculated even when DestSize is 0, in which case Dest may be null.
A null terminator is always written unless DestSize is 0.
Success is indicated by ReturnValue >= 0 && ReturnValue < DestSize.

%hs is always treated as UTF-8.
%ls is always treated as UTF-16.
%s is treated as UTF-8 for narrow format strings and UTF-16 for wide format strings.

@param Dest   Pointer to the destination buffer to write to.
@param DestSize   Maximum number of characters to write to Dest, including the null terminator.
@param Format   Format string with which to format the output.
@param Args   Arguments containing the data referenced by the format string.
@return Number of characters, excluding the null terminator, that would be
        written to Dest if DestSize was ignored, or -1 on error.
```

<a id="sym-1213864"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 361 · function

```
UE_REWRITE int32 FGenericPlatformString::FormatV(UTF8CHAR * Dest,SIZE_T DestSize,const ANSICHAR * Format,va_list Args)
```

AST · строки 361–364

```
363 Возвращает FormatV((ANSICHAR*)Dest, DestSize, Format, Args)
```

<a id="sym-1213865"></a>

## FGenericPlatformString::FormatV

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 365 · function

```
UE_REWRITE int32 FGenericPlatformString::FormatV(UTF8CHAR * Dest,SIZE_T DestSize,const UTF8CHAR * Format,va_list Args)
```

AST · строки 365–368

```
367 Возвращает FormatV((ANSICHAR*)Dest, DestSize, (const ANSICHAR*)Format, Args)
```

<a id="sym-1213866"></a>

## FGenericPlatformString::GetVarArgs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 370 · function

```
UE_REWRITE int32 FGenericPlatformString::GetVarArgs(ANSICHAR * Dest,SIZE_T DestSize,const ANSICHAR * & Fmt,va_list ArgPtr)
```

AST · строки 370–374

```
372 Объявляет — int32 Result = FormatV(Dest, DestSize, Fmt, ArgPtr);
373 Возвращает (Result >= 0 && Result < (int32)DestSize) ? Result : -1
```

<a id="sym-1213867"></a>

## FGenericPlatformString::GetVarArgs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 376 · function

```
UE_REWRITE int32 FGenericPlatformString::GetVarArgs(WIDECHAR * Dest,SIZE_T DestSize,const WIDECHAR * & Fmt,va_list ArgPtr)
```

AST · строки 376–380

```
378 Объявляет — int32 Result = FormatV(Dest, DestSize, Fmt, ArgPtr);
379 Возвращает (Result >= 0 && Result < (int32)DestSize) ? Result : -1
```

<a id="sym-1213868"></a>

## FGenericPlatformString::GetVarArgs

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 382 · function

```
UE_REWRITE int32 FGenericPlatformString::GetVarArgs(UTF8CHAR * Dest,SIZE_T DestSize,const UTF8CHAR * & Fmt,va_list ArgPtr)
```

AST · строки 382–386

```
384 Объявляет — int32 Result = FormatV((ANSICHAR*)Dest, DestSize, (const ANSICHAR*)Fmt, ArgPtr);
385 Возвращает (Result >= 0 && Result < (int32)DestSize) ? Result : -1
```

<a id="sym-1213869"></a>

## FGenericPlatformString::Memcpy

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 397 · prototype

```
void * FGenericPlatformString::Memcpy(void * Dest,const void * Src,SIZE_T Count)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191539)

Комментарий исходника

```
Forwarding function because we can't call FMemory::Memcpy directly due to #include ordering issues.

@param Dest  The destination buffer.
@param Src   The source buffer.
@param Count The number of bytes to copy.
@return      Dest
```

<a id="sym-1213870"></a>

## FGenericPlatformString::ReportZeroStrncpySize

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformString.h, строка 401 · prototype

```
void FGenericPlatformString::ReportZeroStrncpySize()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191540)

<a id="sym-1213871"></a>

## operator <<

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FGenericPlatformSymbolInfo & Info)
```

Границы Ctags · строки 32–35

```
34 Возвращает Ar << Info.Line << Info.Start << Info.Length << Info.PathIdx
```

<a id="sym-1213872"></a>

## operator <<

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FGenericPlatformSymbolData & Info)
```

Границы Ctags · строки 55–58

```
57 Возвращает Ar << Info.Start << Info.Length << Info.NameIdx << Info.SymbolInfo
```

<a id="sym-1213873"></a>

## operator <<

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 78 · function

```
FArchive & operator <<(FArchive & Ar,FGenericPlatformSymbolDatabase & Info)
```

Границы Ctags · строки 78–81

```
80 Возвращает Ar << Info.Signature << Info.Name << Info.Symbols << Info.StringTable
```

<a id="sym-1213874"></a>

## FGenericPlatformSymbolDatabaseKeyFuncs::GetSetKey

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 94 · function

```
UE_FORCEINLINE_HINT KeyInitType FGenericPlatformSymbolDatabaseKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 94–97

```
96 Возвращает Element.Signature
```

<a id="sym-1213875"></a>

## FGenericPlatformSymbolDatabaseKeyFuncs::Matches

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 102 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformSymbolDatabaseKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 102–105

```
104 Возвращает A == B
```

<a id="sym-1213876"></a>

## FGenericPlatformSymbolDatabaseKeyFuncs::GetKeyHash

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 108 · function

```
UE_FORCEINLINE_HINT uint32 FGenericPlatformSymbolDatabaseKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает GetTypeHash(Key)
```

<a id="sym-1213877"></a>

## FGenericPlatformSymbolication::LoadSymbolDatabaseForBinary

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 123 · prototype

```
bool FGenericPlatformSymbolication::LoadSymbolDatabaseForBinary(FString SourceFolder,FString BinaryPath,FString BinarySignature,TOptional<FString> Architecture,FGenericPlatformSymbolDatabase & OutDatabase)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191633)

Комментарий исходника

```
@param Architecture Specify the architecture in case of universal binary, currently unused
```

<a id="sym-1213878"></a>

## FGenericPlatformSymbolication::SaveSymbolDatabaseForBinary

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 124 · prototype

```
bool FGenericPlatformSymbolication::SaveSymbolDatabaseForBinary(FString TargetFolder,FString Name,FGenericPlatformSymbolDatabase & Database)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191634)

<a id="sym-1213879"></a>

## FGenericPlatformSymbolication::SymbolInfoForStrippedSymbol

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 126 · prototype

```
bool FGenericPlatformSymbolication::SymbolInfoForStrippedSymbol(FGenericPlatformSymbolDatabase const & Database,uint64 ProgramCounter,uint64 ModuleOffset,FString ModuleSignature,FProgramCounterSymbolInfo & Info)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191635)

<a id="sym-1213880"></a>

## FGenericPlatformSymbolication::SymbolInfoForAddress

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformSymbolication.h, строка 128 · function

```
bool FGenericPlatformSymbolication::SymbolInfoForAddress(uint64 ProgramCounter,FProgramCounterSymbolInfo & Info)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-1213881"></a>

## FGenericPlatformTLS::IsValidTlsSlot

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTLS.h, строка 20 · function

```
UE_FORCEINLINE_HINT bool FGenericPlatformTLS::IsValidTlsSlot(uint32 SlotIndex)
```

Результат определяет оператор != для левого операнда SlotIndex и правого операнда InvalidTlsSlot.

AST · строки 20–23

```
22 Возвращает SlotIndex != InvalidTlsSlot
```

<a id="sym-1213882"></a>

## FCPUTime::FCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 18 · function

```
FCPUTime::FCPUTime(float InCPUTimePct,float InCPUTimePctRelative)
```

AST · строки 18–21

```
19 Инициализирует — : CPUTimePct( InCPUTimePct ) , CPUTimePctRelative( InCPUTimePctRelative )
21 Пустое тело функции.
```

<a id="sym-1213883"></a>

## FCPUTime::operator +=

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 23 · function

```
FCPUTime & FCPUTime::operator +=(const FCPUTime & Other)
```

Границы Ctags · строки 23–28

```
25 Обновляет CPUTimePct операцией += с Other.CPUTimePct
26 Обновляет CPUTimePctRelative операцией += с Other.CPUTimePctRelative
27 Возвращает *this
```

<a id="sym-1213884"></a>

## FGenericPlatformTime::InitTiming

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 53 · prototype

```
double FGenericPlatformTime::InitTiming()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191637)

Комментарий исходника

```
Does per platform initialization of timing information and returns the current time. This function is
called before the execution of main as GStartTime is statically initialized by it. The function also
internally sets SecondsPerCycle, which is safe to do as static initialization order enforces complex
initialization after the initial 0 initialization of the value.

@return	current time
```

<a id="sym-1213885"></a>

## FGenericPlatformTime::Seconds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 55 · function

```
double FGenericPlatformTime::Seconds()
```

AST · строки 55–60

```
57 Объявляет — struct timeval tv;
58 Вызывает gettimeofday( &tv, NULL )
59 Возвращает ((double) tv.tv_sec) + (((double) tv.tv_usec) / 1000000.0)
```

<a id="sym-1213886"></a>

## FGenericPlatformTime::Cycles

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 62 · function

```
uint32 FGenericPlatformTime::Cycles()
```

AST · строки 62–67

```
64 Объявляет — struct timeval tv;
65 Вызывает gettimeofday( &tv, NULL )
66 Возвращает (uint32) ((((uint64)tv.tv_sec) * 1000000ULL) + (((uint64)tv.tv_usec)))
```

<a id="sym-1213887"></a>

## FGenericPlatformTime::Cycles64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 68 · function

```
uint64 FGenericPlatformTime::Cycles64()
```

AST · строки 68–73

```
70 Объявляет — struct timeval tv;
71 Вызывает gettimeofday( &tv, NULL )
72 Возвращает ((((uint64)tv.tv_sec) * 1000000ULL) + (((uint64)tv.tv_usec)))
```

<a id="sym-1213888"></a>

## FGenericPlatformTime::SystemTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 76 · prototype

```
void FGenericPlatformTime::SystemTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191638)

Комментарий исходника

```
Returns the system time.
```

<a id="sym-1213889"></a>

## FGenericPlatformTime::UtcTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 79 · prototype

```
void FGenericPlatformTime::UtcTime(int32 & Year,int32 & Month,int32 & DayOfWeek,int32 & Day,int32 & Hour,int32 & Min,int32 & Sec,int32 & MSec)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191639)

Комментарий исходника

```
Returns the UTC time.
```

<a id="sym-1213890"></a>

## FGenericPlatformTime::StrDate

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 89 · prototype

```
TCHAR * FGenericPlatformTime::StrDate(TCHAR * Dest,SIZE_T DestSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191640)

Комментарий исходника

```
Get the system date

@param Dest Destination buffer to copy to
@param DestSize Size of destination buffer in characters
@return Date string in the format "MM/DD/YY"
```

<a id="sym-1213891"></a>

## FGenericPlatformTime::StrTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 97 · prototype

```
TCHAR * FGenericPlatformTime::StrTime(TCHAR * Dest,SIZE_T DestSize)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191641)

Комментарий исходника

```
Get the system time

@param Dest Destination buffer to copy to
@param DestSize Size of destination buffer in characters
@return Time string in the format "HH::mm::ss"
```

<a id="sym-1213892"></a>

## FGenericPlatformTime::StrTimestamp

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 105 · prototype

```
const TCHAR * FGenericPlatformTime::StrTimestamp()
```

[Разбор связанной реализации](symbols-1192.md#sym-1191642)

Комментарий исходника

```
Returns a timestamp string built from the current date and time.
NOTE: Only one return value is valid at a time!

@return timestamp string in the format "MM/DD/YY HH::mm::ss"
```

<a id="sym-1213893"></a>

## FGenericPlatformTime::PrettyTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 113 · prototype

```
FString FGenericPlatformTime::PrettyTime(double Seconds)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191643)

Комментарий исходника

```
Returns a pretty-string for a time given in seconds. (I.e. "4:31 min", "2:16:30 hours", etc)

@param Seconds Time in seconds
@return Time in a pretty formatted string
```

<a id="sym-1213894"></a>

## FGenericPlatformTime::UpdateCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 116 · function

```
bool FGenericPlatformTime::UpdateCPUTime(float DeltaTime)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-1213895"></a>

## FGenericPlatformTime::UpdateThreadCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 122 · function

```
bool FGenericPlatformTime::UpdateThreadCPUTime(float=0.0)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 122–125

```
124 Возвращает false
```

<a id="sym-1213896"></a>

## FGenericPlatformTime::AutoUpdateGameThreadCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 128 · function

```
void FGenericPlatformTime::AutoUpdateGameThreadCPUTime(double UpdateInterval)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1213897"></a>

## FGenericPlatformTime::GetCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 135 · function

```
FCPUTime FGenericPlatformTime::GetCPUTime()
```

Возвращает результат FCPUTime с аргументами  0.0f, 0.0f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FCPUTime( 0.0f, 0.0f )
```

<a id="sym-1213898"></a>

## FGenericPlatformTime::GetThreadCPUTime

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 145 · function

```
FCPUTime FGenericPlatformTime::GetThreadCPUTime()
```

Возвращает результат FCPUTime с аргументами 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FCPUTime(0.0f, 0.0f)
```

<a id="sym-1213899"></a>

## FGenericPlatformTime::GetLastIntervalCPUTimeInSeconds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 153 · function

```
double FGenericPlatformTime::GetLastIntervalCPUTimeInSeconds()
```

AST · строки 153–156

```
155 Возвращает LastIntervalCPUTimeInSeconds
```

<a id="sym-1213900"></a>

## FGenericPlatformTime::GetLastIntervalThreadCPUTimeInSeconds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 163 · function

```
double FGenericPlatformTime::GetLastIntervalThreadCPUTimeInSeconds()
```

AST · строки 163–166

```
165 Возвращает 0.0
```

<a id="sym-1213901"></a>

## FGenericPlatformTime::GetSecondsPerCycle

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 177 · function

```
double FGenericPlatformTime::GetSecondsPerCycle()
```

AST · строки 177–180

```
179 Возвращает SecondsPerCycle
```

<a id="sym-1213902"></a>

## FGenericPlatformTime::ToMilliseconds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 183 · function

```
float FGenericPlatformTime::ToMilliseconds(const uint32 Cycles)
```

AST · строки 183–186

```
185 Возвращает (float)double( SecondsPerCycle * 1000.0 * Cycles )
```

<a id="sym-1213903"></a>

## FGenericPlatformTime::ToSeconds

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 189 · function

```
float FGenericPlatformTime::ToSeconds(const uint32 Cycles)
```

AST · строки 189–192

```
191 Возвращает (float)double( SecondsPerCycle * Cycles )
```

<a id="sym-1213904"></a>

## FGenericPlatformTime::GetSecondsPerCycle64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 196 · function

```
double FGenericPlatformTime::GetSecondsPerCycle64()
```

AST · строки 196–199

```
198 Возвращает SecondsPerCycle64
```

<a id="sym-1213905"></a>

## FGenericPlatformTime::ToMilliseconds64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 202 · function

```
double FGenericPlatformTime::ToMilliseconds64(const uint64 Cycles)
```

AST · строки 202–205

```
204 Возвращает ToSeconds64(Cycles) * 1000.0
```

<a id="sym-1213906"></a>

## FGenericPlatformTime::ToSeconds64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 208 · function

```
double FGenericPlatformTime::ToSeconds64(const uint64 Cycles)
```

AST · строки 208–211

```
210 Возвращает GetSecondsPerCycle64() * double(Cycles)
```

<a id="sym-1213907"></a>

## FGenericPlatformTime::SecondsToCycles64

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 214 · function

```
uint64 FGenericPlatformTime::SecondsToCycles64(double Seconds)
```

AST · строки 214–217

```
216 Возвращает static_cast<uint64>(Seconds / GetSecondsPerCycle64())
```

<a id="sym-1213908"></a>

## FGenericPlatformTime::GetSecondsTimeOffset

Source/Runtime/Core/Public/GenericPlatform/GenericPlatformTime.h, строка 220 · function

```
double FGenericPlatformTime::GetSecondsTimeOffset()
```

AST · строки 220–223

```
222 Возвращает 0.0
```

<a id="sym-1213909"></a>

## FGenericWidePlatformString::Strupr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 25 · function

```
CharType * FGenericWidePlatformString::Strupr(CharType * Dest,SIZE_T DestCount)
```

AST · строки 25–32

```
27 Цикл — for (CharType* Char = Dest; *Char && DestCount > 0; Char++, DestCount--)
29   Записывает в *Char значение TChar<CharType>::ToUpper(*Char)
31 Возвращает Dest
```

<a id="sym-1213910"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 39 · prototype

```
WIDECHAR * FGenericWidePlatformString::Strcpy(WIDECHAR * Dest,const WIDECHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191650)

Комментарий исходника

```
Unicode implementation
```

<a id="sym-1213911"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 43 · function

```
WIDECHAR * FGenericWidePlatformString::Strcpy(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

Возвращает результат Strcpy с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Strcpy(Dest, Src)
```

<a id="sym-1213912"></a>

## FGenericWidePlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 47 · prototype

```
WIDECHAR * FGenericWidePlatformString::Strncpy(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T MaxLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191651)

<a id="sym-1213913"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 48 · prototype

```
WIDECHAR * FGenericWidePlatformString::Strcat(WIDECHAR * Dest,const WIDECHAR * Src)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191652)

<a id="sym-1213914"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 51 · function

```
WIDECHAR * FGenericWidePlatformString::Strcat(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

AST · строки 51–55

```
53 Объявляет — SIZE_T DestLen = Strlen(Dest);
54 Возвращает Strncat(Dest, Src, DestLen + 1 <= DestCount ? DestCount - DestLen - 1 : 0)
```

<a id="sym-1213915"></a>

## FGenericWidePlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 61 · prototype

```
WIDECHAR * FGenericWidePlatformString::Strncat(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T SrcLen)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191653)

Комментарий исходника

```
Appends the first SrcLen characters of Src to Dest, plus a terminating null-character.
If the length of the string in Src is less than SrcLen, only the content up to the terminating
null-character is copied.
```

<a id="sym-1213916"></a>

## FGenericWidePlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 63 · function

```
int32 FGenericWidePlatformString::Strcmp(const WIDECHAR * String1,const WIDECHAR * String2)
```

AST · строки 63–75

```
66 Цикл — for (; *String1 || *String2; String1++, String2++)
68   Объявляет — WIDECHAR A = *String1, B = *String2;
69   Если (A != B)
71     Возвращает A - B
74 Возвращает 0
```

<a id="sym-1213917"></a>

## FGenericWidePlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 77 · function

```
int32 FGenericWidePlatformString::Strlen(const WIDECHAR * String)
```

AST · строки 77–88

```
79 Объявляет — int32 Length = -1;
81 Тело цикла — do
83   Операция — Length++
81 Условие продолжения — (*String++)
87 Возвращает Length
```

<a id="sym-1213918"></a>

## FGenericWidePlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 90 · function

```
int32 FGenericWidePlatformString::Strnlen(const WIDECHAR * String,SIZE_T StringSize)
```

AST · строки 90–101

```
92 Объявляет — int32 Length = -1;
94 Тело цикла — do
96   Операция — Length++
94 Условие продолжения — (StringSize-- > 0 && *String++)
100 Возвращает Length
```

<a id="sym-1213919"></a>

## FGenericWidePlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 104 · function

```
int32 FGenericWidePlatformString::Strlen(const wchar_t * String)
```

AST · строки 104–115

```
106 Объявляет — int32 Length = -1;
108 Тело цикла — do
110   Операция — Length++
108 Условие продолжения — (*String++)
114 Возвращает Length
```

<a id="sym-1213920"></a>

## FGenericWidePlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 117 · function

```
int32 FGenericWidePlatformString::Strnlen(const wchar_t * String,SIZE_T StringSize)
```

AST · строки 117–128

```
119 Объявляет — int32 Length = -1;
121 Тело цикла — do
123   Операция — Length++
121 Условие продолжения — (StringSize-- > 0 && *String++)
127 Возвращает Length
```

<a id="sym-1213921"></a>

## FGenericWidePlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 131 · function

```
const WIDECHAR * FGenericWidePlatformString::Strstr(const WIDECHAR * String,const WIDECHAR * Find)
```

AST · строки 131–155

```
133 Объявляет — WIDECHAR Char1, Char2;
134 Если ((Char1 = *Find++) != 0)
136   Объявляет — size_t Length = Strlen(Find);
138   Тело цикла — do
140     Тело цикла — do
142       Если ((Char2 = *String++) == 0)
144         Возвращает nullptr
140     Условие продолжения — (Char1 != Char2)
138   Условие продолжения — (Strncmp(String, Find, Length) != 0)
151   Операция — String--
154 Возвращает String
```

<a id="sym-1213922"></a>

## FGenericWidePlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 157 · function

```
const WIDECHAR * FGenericWidePlatformString::Strchr(const WIDECHAR * String,WIDECHAR C)
```

AST · строки 157–165

```
159 Цикл с условием — while (*String != C && *String != 0)
161   Операция — String++
164 Возвращает (*String == C) ? String : nullptr
```

<a id="sym-1213923"></a>

## FGenericWidePlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 167 · function

```
const WIDECHAR * FGenericWidePlatformString::Strrchr(const WIDECHAR * String,WIDECHAR C)
```

AST · строки 167–187

```
169 Объявляет — const WIDECHAR *Last = nullptr;
171 Цикл с условием — while (true)
173   Если (*String == C)
175     Записывает в Last значение String
178   Если (*String == 0)
180     Выходит из ближайшего цикла или switch — break;
183   Операция — String++
186 Возвращает Last
```

<a id="sym-1213924"></a>

## FGenericWidePlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 189 · prototype

```
int32 FGenericWidePlatformString::Strtoi(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191654)

<a id="sym-1213925"></a>

## FGenericWidePlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 190 · prototype

```
int64 FGenericWidePlatformString::Strtoi64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191655)

<a id="sym-1213926"></a>

## FGenericWidePlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 192 · prototype

```
uint64 FGenericWidePlatformString::Strtoui64(const WIDECHAR * Start,WIDECHAR ** End,int32 Base)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191656)

<a id="sym-1213927"></a>

## FGenericWidePlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 193 · prototype

```
float FGenericWidePlatformString::Atof(const WIDECHAR * String)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191658)

<a id="sym-1213928"></a>

## FGenericWidePlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 194 · prototype

```
double FGenericWidePlatformString::Atod(const WIDECHAR * String)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191659)

<a id="sym-1213929"></a>

## FGenericWidePlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 196 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Atoi(const WIDECHAR * String)
```

Возвращает результат Strtoi с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Strtoi( String, NULL, 10 )
```

<a id="sym-1213930"></a>

## FGenericWidePlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 201 · function

```
UE_FORCEINLINE_HINT int64 FGenericWidePlatformString::Atoi64(const WIDECHAR * String)
```

Возвращает результат Strtoi64 с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает Strtoi64( String, NULL, 10 )
```

<a id="sym-1213931"></a>

## FGenericWidePlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 208 · prototype

```
WIDECHAR * FGenericWidePlatformString::Strtok(WIDECHAR * StrToken,const WIDECHAR * Delim,WIDECHAR ** Context)
```

[Разбор связанной реализации](symbols-1192.md#sym-1191657)

<a id="sym-1213932"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 213 · function

```
ANSICHAR * FGenericWidePlatformString::Strcpy(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST с фрагментами · строки 213–219

```
216 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcpy( Dest, Src );
218 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213933"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 224 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FGenericWidePlatformString::Strcpy(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

Возвращает результат Strcpy с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Strcpy(Dest, Src)
```

<a id="sym-1213934"></a>

## FGenericWidePlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 229 · function

```
ANSICHAR * FGenericWidePlatformString::Strncpy(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T MaxLen)
```

AST · строки 229–244

```
231 Ветка препроцессора — #if DO_CHECK
232   Если (UNLIKELY(MaxLen == 0))
234     Вызывает ReportZeroStrncpySize()
239 Вызывает PRAGMA_DISABLE_DEPRECATION_WARNINGS ::strncpy(Dest, Src, MaxLen)
241 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Dest[MaxLen-1]=0;
243 Возвращает Dest
```

<a id="sym-1213935"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 246 · function

```
ANSICHAR * FGenericWidePlatformString::Strcat(ANSICHAR * Dest,const ANSICHAR * Src)
```

AST с фрагментами · строки 246–252

```
249 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strcat( Dest, Src );
251 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213936"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 256 · function

```
UE_FORCEINLINE_HINT ANSICHAR * FGenericWidePlatformString::Strcat(ANSICHAR * Dest,SIZE_T DestCount,const ANSICHAR * Src)
```

Возвращает результат Strcat с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Strcat(Dest, Src)
```

<a id="sym-1213937"></a>

## FGenericWidePlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 266 · function

```
ANSICHAR * FGenericWidePlatformString::Strncat(ANSICHAR * Dest,const ANSICHAR * Src,SIZE_T SrcLen)
```

AST с фрагментами · строки 266–272

```
269 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strncat(Dest, Src, SrcLen);
271 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213938"></a>

## FGenericWidePlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 274 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strcmp(const ANSICHAR * String1,const ANSICHAR * String2)
```

Возвращает результат strcmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает strcmp(String1, String2)
```

<a id="sym-1213939"></a>

## FGenericWidePlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 279 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strncmp(const ANSICHAR * String1,const ANSICHAR * String2,SIZE_T Count)
```

Возвращает результат strncmp с аргументами  String1, String2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает strncmp( String1, String2, Count )
```

<a id="sym-1213940"></a>

## FGenericWidePlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 284 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strlen(const ANSICHAR * String)
```

AST · строки 284–287

```
286 Возвращает (int32)strlen( String )
```

<a id="sym-1213941"></a>

## FGenericWidePlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 289 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strnlen(const ANSICHAR * String,SIZE_T StringSize)
```

AST · строки 289–292

```
291 Возвращает (int32)strnlen( String, StringSize )
```

<a id="sym-1213942"></a>

## FGenericWidePlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 294 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FGenericWidePlatformString::Strstr(const ANSICHAR * String,const ANSICHAR * Find)
```

Возвращает результат strstr с аргументами String, Find. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает strstr(String, Find)
```

<a id="sym-1213943"></a>

## FGenericWidePlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 299 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FGenericWidePlatformString::Strchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает strchr(String, C)
```

<a id="sym-1213944"></a>

## FGenericWidePlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 304 · function

```
UE_FORCEINLINE_HINT const ANSICHAR * FGenericWidePlatformString::Strrchr(const ANSICHAR * String,ANSICHAR C)
```

Возвращает результат strrchr с аргументами String, C. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает strrchr(String, C)
```

<a id="sym-1213945"></a>

## FGenericWidePlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 309 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Atoi(const ANSICHAR * String)
```

Возвращает результат atoi с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает atoi( String )
```

<a id="sym-1213946"></a>

## FGenericWidePlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 314 · function

```
UE_FORCEINLINE_HINT int64 FGenericWidePlatformString::Atoi64(const ANSICHAR * String)
```

Возвращает результат strtoll с аргументами  String, NULL, 10 . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает strtoll( String, NULL, 10 )
```

<a id="sym-1213947"></a>

## FGenericWidePlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 319 · function

```
UE_FORCEINLINE_HINT float FGenericWidePlatformString::Atof(const ANSICHAR * String)
```

AST · строки 319–322

```
321 Возвращает (float)atof( String )
```

<a id="sym-1213948"></a>

## FGenericWidePlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 324 · function

```
UE_FORCEINLINE_HINT double FGenericWidePlatformString::Atod(const ANSICHAR * String)
```

Возвращает результат atof с аргументами  String . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает atof( String )
```

<a id="sym-1213949"></a>

## FGenericWidePlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 329 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strtoi(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

AST · строки 329–332

```
331 Возвращает (int32)strtol( Start, End, Base )
```

<a id="sym-1213950"></a>

## FGenericWidePlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 334 · function

```
UE_FORCEINLINE_HINT int64 FGenericWidePlatformString::Strtoi64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат strtoll с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–337

```
336 Возвращает strtoll(Start, End, Base)
```

<a id="sym-1213951"></a>

## FGenericWidePlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 339 · function

```
UE_FORCEINLINE_HINT uint64 FGenericWidePlatformString::Strtoui64(const ANSICHAR * Start,ANSICHAR ** End,int32 Base)
```

Возвращает результат strtoull с аргументами Start, End, Base. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает strtoull(Start, End, Base)
```

<a id="sym-1213952"></a>

## FGenericWidePlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 344 · function

```
ANSICHAR * FGenericWidePlatformString::Strtok(ANSICHAR * StrToken,const ANSICHAR * Delim,ANSICHAR ** Context)
```

AST с фрагментами · строки 344–350

```
347 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return strtok(StrToken, Delim);
349 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213953"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 355 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strcpy(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 355–358

```
357 Возвращает (UTF8CHAR*)Strcpy((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1213954"></a>

## FGenericWidePlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 363 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strcpy(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

AST · строки 363–366

```
365 Возвращает (UTF8CHAR*)Strcpy((ANSICHAR*)Dest, DestCount, (const ANSICHAR*)Src)
```

<a id="sym-1213955"></a>

## FGenericWidePlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 368 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strncpy(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T MaxLen)
```

AST · строки 368–371

```
370 Возвращает (UTF8CHAR*)Strncpy((ANSICHAR*)Dest, (const ANSICHAR*)Src, MaxLen)
```

<a id="sym-1213956"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 373 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strcat(UTF8CHAR * Dest,const UTF8CHAR * Src)
```

AST · строки 373–376

```
375 Возвращает (UTF8CHAR*)Strcat((ANSICHAR*)Dest, (const ANSICHAR*)Src)
```

<a id="sym-1213957"></a>

## FGenericWidePlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 380 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strcat(UTF8CHAR * Dest,SIZE_T DestCount,const UTF8CHAR * Src)
```

Возвращает результат Strcat с аргументами Dest, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–383

```
382 Возвращает Strcat(Dest, Src)
```

<a id="sym-1213958"></a>

## FGenericWidePlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 390 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strncat(UTF8CHAR * Dest,const UTF8CHAR * Src,SIZE_T SrcLen)
```

AST · строки 390–393

```
392 Возвращает (UTF8CHAR*)Strncat((ANSICHAR*)Dest, (const ANSICHAR*)Src, SrcLen)
```

<a id="sym-1213959"></a>

## FGenericWidePlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 395 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strcmp(const UTF8CHAR * String1,const UTF8CHAR * String2)
```

AST · строки 395–398

```
397 Возвращает Strcmp((const ANSICHAR*)String1, (const ANSICHAR*)String2)
```

<a id="sym-1213960"></a>

## FGenericWidePlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 400 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strncmp(const UTF8CHAR * String1,const UTF8CHAR * String2,SIZE_T Count)
```

AST · строки 400–403

```
402 Возвращает Strncmp((const ANSICHAR*)String1, (const ANSICHAR*)String2, Count)
```

<a id="sym-1213961"></a>

## FGenericWidePlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 405 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strlen(const UTF8CHAR * String)
```

AST · строки 405–408

```
407 Возвращает Strlen((const ANSICHAR*)String)
```

<a id="sym-1213962"></a>

## FGenericWidePlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 410 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strnlen(const UTF8CHAR * String,SIZE_T StringSize)
```

AST · строки 410–413

```
412 Возвращает Strnlen((const ANSICHAR*)String, StringSize)
```

<a id="sym-1213963"></a>

## FGenericWidePlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 415 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FGenericWidePlatformString::Strstr(const UTF8CHAR * String,const UTF8CHAR * Find)
```

AST · строки 415–418

```
417 Возвращает (const UTF8CHAR*)Strstr((const ANSICHAR*)String, (const ANSICHAR*)Find)
```

<a id="sym-1213964"></a>

## FGenericWidePlatformString::Strchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 420 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FGenericWidePlatformString::Strchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 420–423

```
422 Возвращает (const UTF8CHAR*)Strchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1213965"></a>

## FGenericWidePlatformString::Strrchr

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 425 · function

```
UE_FORCEINLINE_HINT const UTF8CHAR * FGenericWidePlatformString::Strrchr(const UTF8CHAR * String,UTF8CHAR C)
```

AST · строки 425–428

```
427 Возвращает (const UTF8CHAR*)Strrchr((const ANSICHAR*)String, (ANSICHAR)C)
```

<a id="sym-1213966"></a>

## FGenericWidePlatformString::Atoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 430 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Atoi(const UTF8CHAR * String)
```

AST · строки 430–433

```
432 Возвращает Atoi((const ANSICHAR*)String)
```

<a id="sym-1213967"></a>

## FGenericWidePlatformString::Atoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 435 · function

```
UE_FORCEINLINE_HINT int64 FGenericWidePlatformString::Atoi64(const UTF8CHAR * String)
```

AST · строки 435–438

```
437 Возвращает Atoi64((const ANSICHAR*)String)
```

<a id="sym-1213968"></a>

## FGenericWidePlatformString::Atof

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 440 · function

```
UE_FORCEINLINE_HINT float FGenericWidePlatformString::Atof(const UTF8CHAR * String)
```

AST · строки 440–443

```
442 Возвращает Atof((const ANSICHAR*)String)
```

<a id="sym-1213969"></a>

## FGenericWidePlatformString::Atod

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 445 · function

```
UE_FORCEINLINE_HINT double FGenericWidePlatformString::Atod(const UTF8CHAR * String)
```

AST · строки 445–448

```
447 Возвращает Atod((const ANSICHAR*)String)
```

<a id="sym-1213970"></a>

## FGenericWidePlatformString::Strtoi

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 450 · function

```
UE_FORCEINLINE_HINT int32 FGenericWidePlatformString::Strtoi(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 450–453

```
452 Возвращает Strtoi((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1213971"></a>

## FGenericWidePlatformString::Strtoi64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 455 · function

```
UE_FORCEINLINE_HINT int64 FGenericWidePlatformString::Strtoi64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 455–458

```
457 Возвращает Strtoi64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1213972"></a>

## FGenericWidePlatformString::Strtoui64

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 460 · function

```
UE_FORCEINLINE_HINT uint64 FGenericWidePlatformString::Strtoui64(const UTF8CHAR * Start,UTF8CHAR ** End,int32 Base)
```

AST · строки 460–463

```
462 Возвращает Strtoui64((const ANSICHAR*)Start, (ANSICHAR**)End, Base)
```

<a id="sym-1213973"></a>

## FGenericWidePlatformString::Strtok

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 465 · function

```
UE_FORCEINLINE_HINT UTF8CHAR * FGenericWidePlatformString::Strtok(UTF8CHAR * StrToken,const UTF8CHAR * Delim,UTF8CHAR ** Context)
```

AST · строки 465–468

```
467 Возвращает (UTF8CHAR*)Strtok((ANSICHAR*)StrToken, (const ANSICHAR*)Delim, (ANSICHAR**)Context)
```

<a id="sym-1213974"></a>

## FGenericWidePlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 474 · function

```
int32 FGenericWidePlatformString::Strlen(const UCS2CHAR * String)
```

AST · строки 474–483

```
476 Объявляет — int32 Result = 0;
477 Цикл с условием — while (*String++)
479   Операция — ++Result
482 Возвращает Result
```

<a id="sym-1213975"></a>

## FGenericWidePlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/GenericWidePlatformString.h, строка 485 · function

```
int32 FGenericWidePlatformString::Strnlen(const UCS2CHAR * String,SIZE_T StringSize)
```

AST · строки 485–494

```
487 Объявляет — int32 Result = 0;
488 Цикл с условием — while (StringSize-- > 0 && *String++)
490   Операция — ++Result
493 Возвращает Result
```

<a id="sym-1213976"></a>

## TMemoryPool::TMemoryPool

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 59 · function

```
TMemoryPool::TMemoryPool(SIZE_T InBlockSize,SIZE_T InAlignedPoolStart,SIZE_T InNumBlocks,uint8 * InBitmask,FPlatformMemory::FPlatformVirtualMemoryBlock & InVMBlock)
```

AST · строки 59–79

```
60 Инициализирует — : BlockSize(InBlockSize) , AlignedPoolStart(InAlignedPoolStart) , AlignedPoolEnd(InAlignedPoolStart + InBlockSize * (SIZE_T)InNumBlocks) , NumBlocks(InNumBlocks) , Bitmask(InBitmask) , BitmaskSizeInBytes(BitmaskMemorySize(NumBlocks)) , NumFreeBlocks(InNumBlocks) , UsefulMemorySize(0) , VMBlock(InVMBlock)
70 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
71   Вызывает checkf((AlignedPoolStart % RequiredAlignment) == 0, TEXT("Non-aligned pool address passed to a TMemoryPool"))
74 Вызывает FMemory::Memset(Bitmask, 0xFF, BitmaskSizeInBytes)
78 Вызывает VMBlock.DecommitByPtr(reinterpret_cast<void *>(AlignedPoolStart), Align(NumBlocks * BlockSize, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()))
```

<a id="sym-1213977"></a>

## TMemoryPool::Allocate

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 82 · function

```
void * TMemoryPool::Allocate(SIZE_T Size)
```

AST · строки 82–113

```
84 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
85   Вызывает checkf(Size <= BlockSize, TEXT("Attempting to allocate %llu bytes from a memory pool of %llu byte blocks"), (uint64)Size, (uint64)BlockSize)
87   Вызывает checkf(NoConcurrentAccess.Increment() == 1, TEXT("TMemoryPool is being accessed on multiple threads. The class is not thread safe, add locking!."))
90 Объявляет — void* Address = nullptr;
91 Если (LIKELY(NumFreeBlocks > 0))
94   Записывает в Address значение FindFirstFreeAndMarkUsed()
95   Операция — --NumFreeBlocks
96   Обновляет UsefulMemorySize операцией += с Size
99   Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
100     Вызывает checkf(Address != nullptr, TEXT("NumFreeBlocks and bitmask of the free blocks are not in sync - bug in TMemoryPool"))
104   Вызывает VMBlock.CommitByPtr(Address, Align(Size, FPlatformMemory::FPlatformVirtualMemoryBlock::GetCommitAlignment()))
108 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
109   Вызывает checkf(NoConcurrentAccess.Decrement() == 0, TEXT("TMemoryPool is being accessed on multiple threads. The class is not thread safe, add locking!."))
112 Возвращает Address
```

<a id="sym-1213978"></a>

## TMemoryPool::Free

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 116 · function

```
void TMemoryPool::Free(void * Ptr,SIZE_T Size)
```

AST · строки 116–152

```
119 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
120   Вызывает checkf(WasAllocatedFromThisPool(Ptr, BlockSize), TEXT("Address passed to Free() of a pool of block size %llu was not allocated in it (address: %p, boundaries: %p - %p"), (uint64)BlockSize, Ptr, reinterpret_cast<void *>(AlignedPoolStart), reinterpret_cast<void *>(AlignedPoolEnd) )
127   Вызывает checkf((reinterpret_cast<SIZE_T>(Ptr) % RequiredAlignment == 0), TEXT("Address passed to Free() of a pool of block size %llu was not aligned to %llu bytes (address: %p)"), (uint64)BlockSize, (uint64)RequiredAlignment, Ptr )
133   Вызывает checkf(NoConcurrentAccess.Increment() == 1, TEXT("TMemoryPool is being accessed on multiple threads. The class is not thread safe, add locking!."))
138 Вызывает MarkFree(Ptr)
139 Операция — NumFreeBlocks++
140 Обновляет UsefulMemorySize операцией -= с Size
144 Вызывает VMBlock.DecommitByPtr(Ptr, BlockSize)
146 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
148   Вызывает checkf(NumFreeBlocks <= NumBlocks, TEXT("Too many frees!"))
150   Вызывает checkf(NoConcurrentAccess.Decrement() == 0, TEXT("TMemoryPool is being accessed on multiple threads. The class is not thread safe, add locking!."))
```

<a id="sym-1213979"></a>

## TMemoryPool::BitmaskMemorySize

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 154 · function

```
SIZE_T TMemoryPool::BitmaskMemorySize(SIZE_T NumBlocks)
```

AST · строки 154–157

```
156 Возвращает (NumBlocks / 8) + ((NumBlocks & 7) ? 1 : 0)
```

<a id="sym-1213980"></a>

## TMemoryPool::MarkFree

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 159 · function

```
void TMemoryPool::MarkFree(void * Ptr)
```

AST · строки 159–178

```
162 Объявляет — SIZE_T PtrOffset = reinterpret_cast<SIZE_T>(Ptr);
163 Объявляет — SIZE_T BitIndex = (PtrOffset - AlignedPoolStart) / BlockSize;
165 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
166   Вызывает checkf(BitIndex < NumBlocks, TEXT("Incorrect pointer %p passed to MarkFree()"), Ptr)
169 Объявляет — SIZE_T ByteIndex = BitIndex / 8;
170 Объявляет — uint8 Byte = Bitmask[ByteIndex];
172 Объявляет — int32 IndexInByte = static_cast<int32>(BitIndex & 0x7);
173 Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
174   Вызывает checkf((Byte & (1 << IndexInByte)) == 0, TEXT("MarkFree() - double freeing the pointer %p"), Ptr)
176 Обновляет Byte операцией |= с (1 << IndexInByte)
177 Записывает в Bitmask[ByteIndex] значение Byte
```

<a id="sym-1213981"></a>

## TMemoryPool::FindFirstFreeAndMarkUsed

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 180 · function

```
void * TMemoryPool::FindFirstFreeAndMarkUsed()
```

AST · строки 180–243

```
182 Объявляет — uint8* CurPtr = Bitmask;
184 Объявляет — SIZE_T BitmaskSizeInQWords = BitmaskSizeInBytes / 8;
185 Объявляет — SIZE_T IdxQword = 0;
186 Цикл с условием — while(IdxQword < BitmaskSizeInQWords)
188   Объявляет — uint64 Qword = *reinterpret_cast<uint64*>(CurPtr);
189   Если (UNLIKELY(Qword != 0))
193     Объявляет — SIZE_T IndexOfFirstFreeInQword = FMath::CountTrailingZeros64(Qword);
196     Обновляет Qword операцией &= с ~(1ULL << IndexOfFirstFreeInQword)
197     Записывает в *reinterpret_cast<uint64*>(CurPtr) значение Qword
200     Объявляет — SIZE_T IndexOfFirstBlock = static_cast<SIZE_T>(CurPtr - Bitmask) * 8 + IndexOfFirstFreeInQword;
201     Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
202       Вызывает checkf(IndexOfFirstBlock < NumBlocks, TEXT("Allocating outside of pool - TMemoryPool error."))
204     Возвращает reinterpret_cast<void *>(AlignedPoolStart + IndexOfFirstBlock * BlockSize)
207   Обновляет CurPtr операцией += с 8
208   Операция — ++IdxQword
212 Объявляет — SIZE_T MaxIndexInLastByte = (NumBlocks & 0x7) ? (NumBlocks & 0x7) : 8;
214 Объявляет — uint8* BitmaskEnd = Bitmask + BitmaskSizeInBytes;
215 Цикл с условием — while(CurPtr < BitmaskEnd)
217   Объявляет — uint8 Byte = *CurPtr;
218   Если (UNLIKELY(Byte != 0))
221     Объявляет — SIZE_T IndexOfFirstFreeInByte = FMath::CountTrailingZeros(static_cast<int32>(Byte));
224     Если (LIKELY(CurPtr < BitmaskEnd - 1 || IndexOfFirstFreeInByte < MaxIndexInLastByte))
227       Обновляет Byte операцией &= с ~(1 << IndexOfFirstFreeInByte)
228       Записывает в *CurPtr значение Byte
231       Объявляет — SIZE_T IndexOfFirstBlock = static_cast<SIZE_T>(CurPtr - Bitmask) * 8 + IndexOfFirstFreeInByte;
232       Ветка препроцессора — #if UE4_TMEMORY_POOL_DO_SANITY_CHECKS
233         Вызывает checkf(IndexOfFirstBlock < NumBlocks, TEXT("Allocating outside of pool - TMemoryPool error."))
235       Возвращает reinterpret_cast<void *>(AlignedPoolStart + IndexOfFirstBlock * BlockSize)
239   Операция — ++CurPtr
242 Возвращает nullptr
```

<a id="sym-1213982"></a>

## TMemoryPool::CalculateFreeBlocksInBitmap

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 246 · function

```
SIZE_T TMemoryPool::CalculateFreeBlocksInBitmap()
```

AST · строки 246–281

```
248 Объявляет — SIZE_T NumFree = 0;
250 Объявляет — uint8* CurPtr = Bitmask;
251 Объявляет — uint8* BitmaskEnd = Bitmask + BitmaskSizeInBytes;
252 Цикл с условием — while(CurPtr < BitmaskEnd - sizeof(uint64))
254   Обновляет NumFree операцией += с FMath::CountBits64(*reinterpret_cast<uint64*>(CurPtr))
255   Обновляет CurPtr операцией += с sizeof(uint64)
258 Цикл с условием — while(CurPtr < BitmaskEnd - 1)
260   Обновляет NumFree операцией += с FMath::CountBits(*CurPtr)
261   Операция — CurPtr ++
265 Если ((NumBlocks & 0x7) == 0)
267   Обновляет NumFree операцией += с FMath::CountBits(*CurPtr)
269 Иначе
271   Объявляет — uint8 LastByte = *CurPtr;
273   Объявляет — SIZE_T MaxIndexInLastByte = (NumBlocks & 0x7);
274   Цикл — for(SIZE_T Idx = 0; Idx < MaxIndexInLastByte; ++Idx)
276     Обновляет NumFree операцией += с (LastByte & (1 << Idx)) ? 1 : 0
280 Возвращает NumFree
```

<a id="sym-1213983"></a>

## TMemoryPool::CanAllocateFromThisPool

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 284 · function

```
bool TMemoryPool::CanAllocateFromThisPool(SIZE_T Size)
```

Результат определяет оператор >= для левого операнда BlockSize и правого операнда Size.

AST · строки 284–287

```
286 Возвращает BlockSize >= Size
```

<a id="sym-1213984"></a>

## TMemoryPool::WasAllocatedFromThisPool

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 290 · function

```
bool TMemoryPool::WasAllocatedFromThisPool(void * Ptr,SIZE_T Size)
```

AST · строки 290–294

```
293 Возвращает /*BlockSize >= Size &&*/ reinterpret_cast<SIZE_T>(Ptr) >= AlignedPoolStart && reinterpret_cast<SIZE_T>(Ptr) < AlignedPoolEnd
```

<a id="sym-1213985"></a>

## TMemoryPool::IsEmpty

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 296 · function

```
bool TMemoryPool::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumFreeBlocks и правого операнда NumBlocks.

AST · строки 296–299

```
298 Возвращает NumFreeBlocks == NumBlocks
```

<a id="sym-1213986"></a>

## TMemoryPool::GetAllocatableMemorySize

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 302 · function

```
uint64 TMemoryPool::GetAllocatableMemorySize() const
```

AST · строки 302–305

```
304 Возвращает NumFreeBlocks * BlockSize
```

<a id="sym-1213987"></a>

## TMemoryPool::GetOverheadSize

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 308 · function

```
uint64 TMemoryPool::GetOverheadSize() const
```

AST · строки 308–311

```
310 Возвращает (NumBlocks - NumFreeBlocks) * BlockSize - UsefulMemorySize
```

<a id="sym-1213988"></a>

## TMemoryPool::PrintDebugInfo

Source/Runtime/Core/Public/GenericPlatform/OSAllocationPool.h, строка 313 · function

```
void TMemoryPool::PrintDebugInfo()
```

AST · строки 313–316

```
315 Вызывает printf("BlockSize: %llu NumAllocated/TotalBlocks = %llu/%llu\n", (uint64)BlockSize, (uint64)(NumBlocks - NumFreeBlocks), (uint64)NumBlocks)
```

<a id="sym-1213989"></a>

## FStandardPlatformString::Strupr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 29 · function

```
CharType * FStandardPlatformString::Strupr(CharType * Dest,SIZE_T DestCount)
```

AST · строки 29–36

```
31 Цикл — for (CharType* Char = Dest; *Char && DestCount > 0; Char++, DestCount--)
33   Записывает в *Char значение TChar<CharType>::ToUpper(*Char)
35 Возвращает Dest
```

<a id="sym-1213990"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 43 · function

```
WIDECHAR * FStandardPlatformString::Strcpy(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST с фрагментами · строки 43–49

```
46 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return wcscpy(Dest, Src);
48 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213991"></a>

## FStandardPlatformString::Strcpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 54 · function

```
WIDECHAR * FStandardPlatformString::Strcpy(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

AST с фрагментами · строки 54–60

```
57 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return wcscpy(Dest, Src);
59 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213992"></a>

## FStandardPlatformString::Strncpy

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 62 · function

```
WIDECHAR * FStandardPlatformString::Strncpy(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T MaxLen)
```

AST · строки 62–77

```
64 Ветка препроцессора — #if DO_CHECK
65   Если (UNLIKELY(MaxLen == 0))
67     Вызывает ReportZeroStrncpySize()
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS wcsncpy(Dest, Src, MaxLen-1);
74 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Dest[MaxLen-1]=0;
76 Возвращает Dest
```

<a id="sym-1213993"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 79 · function

```
WIDECHAR * FStandardPlatformString::Strcat(WIDECHAR * Dest,const WIDECHAR * Src)
```

AST с фрагментами · строки 79–85

```
82 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (WIDECHAR*)
83 Вызывает wcscat( Dest, Src )
84 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213994"></a>

## FStandardPlatformString::Strcat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 89 · function

```
WIDECHAR * FStandardPlatformString::Strcat(WIDECHAR * Dest,SIZE_T DestCount,const WIDECHAR * Src)
```

AST с фрагментами · строки 89–95

```
92 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return (WIDECHAR*)
93 Вызывает wcscat(Dest, Src)
94 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1213995"></a>

## FStandardPlatformString::Strncat

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 97 · function

```
WIDECHAR * FStandardPlatformString::Strncat(WIDECHAR * Dest,const WIDECHAR * Src,SIZE_T SrcLen)
```

AST · строки 97–112

```
99 Если (!SrcLen || !*Src)
101   Возвращает Dest
103 Объявляет — WIDECHAR* NewDest = Dest + Strlen(Dest);
104 Объявляет — SIZE_T AppendedCount = 0;
105 Тело цикла — do
107   Записывает в *NewDest++ значение *Src++
108   Операция — ++AppendedCount
105 Условие продолжения — (AppendedCount < SrcLen && *Src)
110 Записывает в *NewDest значение 0
111 Возвращает Dest
```

<a id="sym-1213996"></a>

## FStandardPlatformString::Strcmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 114 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strcmp(const WIDECHAR * String1,const WIDECHAR * String2)
```

Возвращает результат wcscmp с аргументами String1, String2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает wcscmp(String1, String2)
```

<a id="sym-1213997"></a>

## FStandardPlatformString::Strncmp

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 119 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strncmp(const WIDECHAR * String1,const WIDECHAR * String2,SIZE_T Count)
```

Возвращает результат wcsncmp с аргументами  String1, String2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает wcsncmp( String1, String2, Count )
```

<a id="sym-1213998"></a>

## FStandardPlatformString::Strlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 124 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strlen(const WIDECHAR * String)
```

AST · строки 124–127

```
126 Возвращает (int32)wcslen( String )
```

<a id="sym-1213999"></a>

## FStandardPlatformString::Strnlen

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 129 · function

```
UE_FORCEINLINE_HINT int32 FStandardPlatformString::Strnlen(const WIDECHAR * String,SIZE_T StringSize)
```

AST · строки 129–132

```
131 Возвращает (int32)wcsnlen_s( String, StringSize )
```

<a id="sym-1214000"></a>

## FStandardPlatformString::Strstr

Source/Runtime/Core/Public/GenericPlatform/StandardPlatformString.h, строка 134 · function

```
UE_FORCEINLINE_HINT const WIDECHAR * FStandardPlatformString::Strstr(const WIDECHAR * String,const WIDECHAR * Find)
```

Возвращает результат wcsstr с аргументами  String, Find . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает wcsstr( String, Find )
```

