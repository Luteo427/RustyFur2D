# Записи 1216001–1217000

[По модулям](README.md) · [Предыдущий том](symbols-1216.md) · [Следующий том](symbols-1218.md)

<a id="sym-1216001"></a>

## FThreadManager::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 72 · prototype

```
FThreadManager::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FThreadEvent,const uint32,class FRunnableThread *,EThreadEventType)
```

[Одноимённые определения макроса](macros.md#macro-378)

Комментарий исходника

```
Used internally to broadcast about a real thread object events.
A thread-safe version, broadcast might be done from any thread.

@see EThreadEventType
@see AddThread
@see RemoveThread
```

<a id="sym-1216002"></a>

## FThreadManager::OnThreadEvent

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 73 · prototype

```
FThreadEvent & FThreadManager::OnThreadEvent()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193823)

<a id="sym-1216003"></a>

## FThreadManager::NumThreads

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 76 · function

```
int32 FThreadManager::NumThreads() const
```

Возвращает результат Threads.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает Threads.Num()
```

<a id="sym-1216004"></a>

## FThreadManager::Tick

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 79 · prototype

```
void FThreadManager::Tick()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193824)

Комментарий исходника

```
Ticks all fake threads and their runnable objects.
```

<a id="sym-1216005"></a>

## FThreadManager::GetThreadName

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 82 · function

```
const FString & FThreadManager::GetThreadName(uint32 ThreadId)
```

Границы Ctags с фрагментами · строки 82–97

```
84 Объявляет — static FString GameThreadName("GameThread");
85 Объявляет — static FString RenderThreadName("RenderThread");
86 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ThreadId == GGameThreadId)
89 Возвращает GameThreadName
91 Объявляет — else if (ThreadId == GRenderThreadId)
93 Возвращает RenderThreadName
95 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Get().GetThreadNameInternal(ThreadId);
```

<a id="sym-1216006"></a>

## FThreadManager::GetAllThreadStackBackTraces

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 110 · prototype

```
void FThreadManager::GetAllThreadStackBackTraces(TArray<FThreadStackBackTrace> & StackTraces)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193829)

<a id="sym-1216007"></a>

## FThreadManager::ForEachThreadStackBackTrace

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 124 · prototype

```
void FThreadManager::ForEachThreadStackBackTrace(TFunctionRef<bool (uint32 ThreadId,const TCHAR * ThreadName,const TConstArrayView<uint64> & StackTrace)> Func)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193831)

Комментарий исходника

```
Enumerates through all thread stack backtraces and calls the provided function for each one.
The callback must return true to continue enumerating, or return false to stop early.

This function is primarily intended to iterate over stack traces in a crashing context and
avoids allocation of additional memory. It does not, therefore, perform any safety checks to
ensure that the list of threads is not modified mid-iteration or that the callback does not
itself allocate memory.

Similarly, the thread name and stack trace array memory are only valid for the duration of the
callback's execution and must be copied elsewhere if they are to be used beyond its scope.
```

<a id="sym-1216008"></a>

## FThreadManager::ForEachThread

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 131 · prototype

```
void FThreadManager::ForEachThread(TFunction<void (uint32 ThreadId,FRunnableThread * Thread)> Func)
```

Комментарий исходника

```
Enumerate each thread.
```

<a id="sym-1216009"></a>

## FThreadManager::Get

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 138 · prototype

```
FThreadManager & FThreadManager::Get()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193833)

Комментарий исходника

```
Access to the singleton object.

@return Thread manager object.
```

<a id="sym-1216010"></a>

## FThreadManager::GetForkableThreads

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 145 · prototype

```
TArray<FRunnableThread * > FThreadManager::GetForkableThreads()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193834)

Комментарий исходника

```
Returns a list of registered forkable threads
```

<a id="sym-1216011"></a>

## FThreadManager::GetThreadNameInternal

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 148 · prototype

```
const FString & FThreadManager::GetThreadNameInternal(uint32 ThreadId)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193826)

Комментарий исходника

```
Returns internal name of a the thread given its TLS id
```

<a id="sym-1216012"></a>

## FThreadManager::HandleOnParentPreFork

Source/Runtime/Core/Public/HAL/ThreadManager.h, строка 151 · prototype

```
void FThreadManager::HandleOnParentPreFork()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193836)

Комментарий исходника

```
Notification that the parent is about to fork
```

<a id="sym-1216013"></a>

## FThreadSafeBool::FThreadSafeBool

Source/Runtime/Core/Public/HAL/ThreadSafeBool.h, строка 23 · function

```
FThreadSafeBool::FThreadSafeBool(bool bValue=false)
```

AST · строки 23–25

```
24 Инициализирует — : FThreadSafeCounter(bValue ? 1 : 0)
25 Пустое тело функции.
```

<a id="sym-1216014"></a>

## FThreadSafeBool::operator bool

Source/Runtime/Core/Public/HAL/ThreadSafeBool.h, строка 30 · function

```
UE_FORCEINLINE_HINT FThreadSafeBool::operator bool() const
```

Границы Ctags · строки 30–33

```
32 Возвращает GetValue() != 0
```

<a id="sym-1216015"></a>

## FThreadSafeBool::operator =

Source/Runtime/Core/Public/HAL/ThreadSafeBool.h, строка 38 · function

```
bool FThreadSafeBool::operator =(bool bNewValue)
```

AST · строки 38–42

```
40 Вызывает Set(bNewValue ? 1 : 0)
41 Возвращает bNewValue
```

<a id="sym-1216016"></a>

## FThreadSafeBool::AtomicSet

Source/Runtime/Core/Public/HAL/ThreadSafeBool.h, строка 50 · function

```
UE_FORCEINLINE_HINT bool FThreadSafeBool::AtomicSet(bool bNewValue)
```

AST · строки 50–53

```
52 Возвращает Set(bNewValue ? 1 : 0) != 0
```

<a id="sym-1216017"></a>

## FThreadSafeCounter::FThreadSafeCounter

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 23 · function

```
FThreadSafeCounter::FThreadSafeCounter(int32 Value=0)
```

AST · строки 23–30

```
25 Ветка препроцессора — #if USING_THREAD_SANITISER
26   Вызывает FPlatformAtomics::AtomicStore(&Counter, Value)
27   Ветка препроцессора — #else
28     Записывает в Counter значение Value
```

<a id="sym-1216018"></a>

## FThreadSafeCounter::FThreadSafeCounter

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 41 · function

```
FThreadSafeCounter::FThreadSafeCounter(const FThreadSafeCounter & Other)
```

AST · строки 41–44

```
42 Инициализирует — : FThreadSafeCounter(Other.GetValue())
43 Пустое тело функции.
```

<a id="sym-1216019"></a>

## FThreadSafeCounter::Increment

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 52 · function

```
int32 FThreadSafeCounter::Increment()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает FPlatformAtomics::InterlockedIncrement(&Counter)
```

<a id="sym-1216020"></a>

## FThreadSafeCounter::Add

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 64 · function

```
int32 FThreadSafeCounter::Add(int32 Amount)
```

Возвращает результат FPlatformAtomics::InterlockedAdd с аргументами &Counter, Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FPlatformAtomics::InterlockedAdd(&Counter, Amount)
```

<a id="sym-1216021"></a>

## FThreadSafeCounter::Decrement

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 75 · function

```
int32 FThreadSafeCounter::Decrement()
```

Возвращает результат FPlatformAtomics::InterlockedDecrement с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FPlatformAtomics::InterlockedDecrement(&Counter)
```

<a id="sym-1216022"></a>

## FThreadSafeCounter::Subtract

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 87 · function

```
int32 FThreadSafeCounter::Subtract(int32 Amount)
```

Возвращает результат FPlatformAtomics::InterlockedAdd с аргументами &Counter, -Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает FPlatformAtomics::InterlockedAdd(&Counter, -Amount)
```

<a id="sym-1216023"></a>

## FThreadSafeCounter::Set

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 99 · function

```
int32 FThreadSafeCounter::Set(int32 Value)
```

Возвращает результат FPlatformAtomics::InterlockedExchange с аргументами &Counter, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FPlatformAtomics::InterlockedExchange(&Counter, Value)
```

<a id="sym-1216024"></a>

## FThreadSafeCounter::Reset

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 110 · function

```
int32 FThreadSafeCounter::Reset()
```

Возвращает результат Set с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Set(0)
```

<a id="sym-1216025"></a>

## FThreadSafeCounter::GetValue

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 120 · function

```
int32 FThreadSafeCounter::GetValue() const
```

Возвращает результат FPlatformAtomics::AtomicRead с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает FPlatformAtomics::AtomicRead(&Counter)
```

<a id="sym-1216026"></a>

## FThreadSafeCounter::operator =

Source/Runtime/Core/Public/HAL/ThreadSafeCounter.h, строка 128 · prototype

```
void FThreadSafeCounter::operator =(const FThreadSafeCounter & Other)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216027"></a>

## FThreadSafeCounter64::FThreadSafeCounter64

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 23 · function

```
FThreadSafeCounter64::FThreadSafeCounter64()
```

Выполняет присваивание Counter из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в Counter значение 0
```

<a id="sym-1216028"></a>

## FThreadSafeCounter64::FThreadSafeCounter64

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 37 · function

```
FThreadSafeCounter64::FThreadSafeCounter64(const FThreadSafeCounter64 & Other)
```

AST · строки 37–40

```
39 Записывает в Counter значение Other.GetValue()
```

<a id="sym-1216029"></a>

## FThreadSafeCounter64::operator =

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 43 · function

```
FThreadSafeCounter64 & FThreadSafeCounter64::operator =(const FThreadSafeCounter64 & Other)
```

Границы Ctags · строки 43–48

```
45 Если (this == &Other)
45   Возвращает *this
46 Вызывает Set(Other.GetValue())
47 Возвращает *this
```

<a id="sym-1216030"></a>

## FThreadSafeCounter64::FThreadSafeCounter64

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 56 · function

```
FThreadSafeCounter64::FThreadSafeCounter64(int64 Value)
```

Выполняет присваивание Counter из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–59

```
58 Записывает в Counter значение Value
```

<a id="sym-1216031"></a>

## FThreadSafeCounter64::Increment

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 67 · function

```
int64 FThreadSafeCounter64::Increment()
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает FPlatformAtomics::InterlockedIncrement(&Counter)
```

<a id="sym-1216032"></a>

## FThreadSafeCounter64::Add

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 79 · function

```
int64 FThreadSafeCounter64::Add(int64 Amount)
```

Возвращает результат FPlatformAtomics::InterlockedAdd с аргументами &Counter, Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FPlatformAtomics::InterlockedAdd(&Counter, Amount)
```

<a id="sym-1216033"></a>

## FThreadSafeCounter64::Decrement

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 90 · function

```
int64 FThreadSafeCounter64::Decrement()
```

Возвращает результат FPlatformAtomics::InterlockedDecrement с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает FPlatformAtomics::InterlockedDecrement(&Counter)
```

<a id="sym-1216034"></a>

## FThreadSafeCounter64::Subtract

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 102 · function

```
int64 FThreadSafeCounter64::Subtract(int64 Amount)
```

Возвращает результат FPlatformAtomics::InterlockedAdd с аргументами &Counter, -Amount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FPlatformAtomics::InterlockedAdd(&Counter, -Amount)
```

<a id="sym-1216035"></a>

## FThreadSafeCounter64::Set

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 114 · function

```
int64 FThreadSafeCounter64::Set(int64 Value)
```

Возвращает результат FPlatformAtomics::InterlockedExchange с аргументами &Counter, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FPlatformAtomics::InterlockedExchange(&Counter, Value)
```

<a id="sym-1216036"></a>

## FThreadSafeCounter64::Reset

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 125 · function

```
int64 FThreadSafeCounter64::Reset()
```

Возвращает результат FPlatformAtomics::InterlockedExchange с аргументами &Counter, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FPlatformAtomics::InterlockedExchange(&Counter, 0)
```

<a id="sym-1216037"></a>

## FThreadSafeCounter64::GetValue

Source/Runtime/Core/Public/HAL/ThreadSafeCounter64.h, строка 135 · function

```
int64 FThreadSafeCounter64::GetValue() const
```

Возвращает результат FPlatformAtomics::AtomicRead с аргументами &Counter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FPlatformAtomics::AtomicRead(&Counter)
```

<a id="sym-1216038"></a>

## FThreadSingletonInitializer::Get

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 22 · prototype

```
FTlsAutoCleanup * FThreadSingletonInitializer::Get(TFunctionRef<FTlsAutoCleanup * ()> CreateInstance,uint32 & TlsSlot)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193885)

Комментарий исходника

```
@return an instance of a singleton for the current thread.
```

<a id="sym-1216039"></a>

## FThreadSingletonInitializer::TryGet

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 27 · prototype

```
FTlsAutoCleanup * FThreadSingletonInitializer::TryGet(uint32 & TlsSlot)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193886)

Комментарий исходника

```
@return an instance of the singleton if it exists on the current thread.
```

<a id="sym-1216040"></a>

## FThreadSingletonInitializer::Inject

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 32 · prototype

```
FTlsAutoCleanup * FThreadSingletonInitializer::Inject(FTlsAutoCleanup * Instance,uint32 & TlsSlot)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193887)

Комментарий исходника

```
@return sets the TLS store to the instance and returns the previous instance.
```

<a id="sym-1216041"></a>

## TThreadSingleton::GetTlsSlot

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 49 · function

```
uint32 & TThreadSingleton::GetTlsSlot()
```

Границы Ctags · строки 49–53

```
51 Объявляет — static uint32 TlsSlot = FPlatformTLS::InvalidTlsSlot;
52 Возвращает TlsSlot
```

<a id="sym-1216042"></a>

## TThreadSingleton::TThreadSingleton

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 71 · function

```
TThreadSingleton::TThreadSingleton()
```

AST · строки 71–73

```
72 Инициализирует — : ThreadId(FPlatformTLS::GetCurrentThreadId())
73 Пустое тело функции.
```

<a id="sym-1216043"></a>

## TThreadSingleton::~TThreadSingleton

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 75 · function

```
TThreadSingleton::~TThreadSingleton()
```

AST · строки 75–83

```
78 Вызывает check(GetTlsSlot() != FPlatformTLS::InvalidTlsSlot)
79 Если (((FTlsAutoCleanup*)FPlatformTLS::GetTlsValue(GetTlsSlot())) == static_cast<FTlsAutoCleanup*>(this))
81   Вызывает FPlatformTLS::SetTlsValue(GetTlsSlot(), nullptr)
```

<a id="sym-1216044"></a>

## TThreadSingleton::CreateInstance

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 88 · function

```
FTlsAutoCleanup * TThreadSingleton::CreateInstance()
```

AST · строки 88–91

```
90 Возвращает new T()
```

<a id="sym-1216045"></a>

## TThreadSingleton::Get

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 101 · function

```
T & TThreadSingleton::Get()
```

Границы Ctags · строки 101–104

```
103 Возвращает *(T*)FThreadSingletonInitializer::Get( [](){ return (FTlsAutoCleanup*)new T(); }, T::GetTlsSlot() )
```

<a id="sym-1216046"></a>

## TThreadSingleton::Get::__anon7ff8eae30102

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 103 · function

```
TThreadSingleton::Get::__anon7ff8eae30102()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — []
103 Возвращает (FTlsAutoCleanup*)new T()
```

<a id="sym-1216047"></a>

## TThreadSingleton::Get

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 110 · function

```
T & TThreadSingleton::Get(TFunctionRef<FTlsAutoCleanup * ()> CreateInstance)
```

Границы Ctags · строки 110–113

```
112 Возвращает *(T*)FThreadSingletonInitializer::Get(CreateInstance, T::GetTlsSlot())
```

<a id="sym-1216048"></a>

## TThreadSingleton::TryGet

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 118 · function

```
T * TThreadSingleton::TryGet()
```

AST · строки 118–121

```
120 Возвращает (T*)FThreadSingletonInitializer::TryGet( T::GetTlsSlot() )
```

<a id="sym-1216049"></a>

## TThreadSingleton::Inject

Source/Runtime/Core/Public/HAL/ThreadSingleton.h, строка 126 · function

```
T * TThreadSingleton::Inject(T * Instance)
```

AST · строки 126–129

```
128 Возвращает (T*)FThreadSingletonInitializer::Inject(Instance, T::GetTlsSlot())
```

<a id="sym-1216050"></a>

## FTlsAutoCleanup::~FTlsAutoCleanup

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 15 · prototype

```
FTlsAutoCleanup::~FTlsAutoCleanup()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216051"></a>

## FTlsAutoCleanup::Register

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 18 · prototype

```
void FTlsAutoCleanup::Register()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193888)

Комментарий исходника

```
Register this instance to be auto-cleanup.
```

<a id="sym-1216052"></a>

## TTlsAutoCleanupValue::TTlsAutoCleanupValue

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 29 · function

```
TTlsAutoCleanupValue::TTlsAutoCleanupValue(const T & InValue)
```

AST · строки 29–31

```
30 Инициализирует — : Value(InValue)
31 Пустое тело функции.
```

<a id="sym-1216053"></a>

## TTlsAutoCleanupValue::TTlsAutoCleanupValue

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 34 · function

```
TTlsAutoCleanupValue::TTlsAutoCleanupValue(T && InValue)
```

AST · строки 34–36

```
35 Инициализирует — : Value(MoveTemp(InValue))
36 Пустое тело функции.
```

<a id="sym-1216054"></a>

## TTlsAutoCleanupValue::Get

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 39 · function

```
T TTlsAutoCleanupValue::Get() const
```

AST · строки 39–42

```
41 Возвращает Value
```

<a id="sym-1216055"></a>

## TTlsAutoCleanupValue::Get

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 45 · function

```
T & TTlsAutoCleanupValue::Get()
```

Границы Ctags · строки 45–48

```
47 Возвращает Value
```

<a id="sym-1216056"></a>

## TTlsAutoCleanupValue::Set

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 51 · function

```
void TTlsAutoCleanupValue::Set(const T & InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в Value значение InValue
```

<a id="sym-1216057"></a>

## TTlsAutoCleanupValue::Set

Source/Runtime/Core/Public/HAL/TlsAutoCleanup.h, строка 57 · function

```
void TTlsAutoCleanupValue::Set(T && InValue)
```

AST · строки 57–60

```
59 Записывает в Value значение MoveTemp(InValue)
```

<a id="sym-1216058"></a>

## DoGamethreadHook

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 31 · prototype

```
void DoGamethreadHook(int32 Index)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193903)

<a id="sym-1216059"></a>

## DoGamethreadHook

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 33 · function

```
UE_FORCEINLINE_HINT void DoGamethreadHook(int32 Index)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1216060"></a>

## FScopedMallocTimer::FScopedMallocTimer

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 51 · function

```
FScopedMallocTimer::FScopedMallocTimer(int32 InIndex)
```

AST · строки 51–55

```
52 Инициализирует — : Index(InIndex) , Cycles(FPlatformTime::Cycles64())
54 Пустое тело функции.
```

<a id="sym-1216061"></a>

## FScopedMallocTimer::~FScopedMallocTimer

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 56 · function

```
FScopedMallocTimer::~FScopedMallocTimer()
```

AST с фрагментами · строки 56–67

```
58 Объявляет — uint64 Add = uint64(FPlatformTime::Cycles64() - Cycles);
59 Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GTotalCycles[Index], Add)
60 Объявляет — uint64 Was = FPlatformAtomics::InterlockedAdd((volatile int64*)&GTotalCount[Index], 1);
62 Объявляет — extern CORE_API bool GIsRunning;
63 Если (GIsRunning && Index == 1 && (Was & 0xffff) == 0)
65   Вызывает Spew()
```

<a id="sym-1216062"></a>

## FScopedMallocTimer::Miss

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 68 · function

```
UE_FORCEINLINE_HINT void FScopedMallocTimer::Miss(int32 InIndex)
```

AST · строки 68–71

```
70 Вызывает FPlatformAtomics::InterlockedAdd((volatile int64*)&GTotalMisses[InIndex], 1)
```

<a id="sym-1216063"></a>

## FScopedMallocTimer::Spew

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 72 · prototype

```
void FScopedMallocTimer::Spew()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193931)

<a id="sym-1216064"></a>

## FScopedMallocTimer::FScopedMallocTimer

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 77 · function

```
UE_FORCEINLINE_HINT FScopedMallocTimer::FScopedMallocTimer(int32 InIndex)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1216065"></a>

## FScopedMallocTimer::~FScopedMallocTimer

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 80 · prototype

```
UE_FORCEINLINE_HINT FScopedMallocTimer::~FScopedMallocTimer()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216066"></a>

## FScopedMallocTimer::Hit

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 81 · function

```
UE_FORCEINLINE_HINT void FScopedMallocTimer::Hit(int32 InIndex)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1216067"></a>

## FMemory::Memmove

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 108 · function

```
UE_FORCEINLINE_HINT void * FMemory::Memmove(void * Dest,const void * Src,SIZE_T Count)
```

Возвращает результат FPlatformMemory::Memmove с аргументами  Dest, Src, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает FPlatformMemory::Memmove( Dest, Src, Count )
```

<a id="sym-1216068"></a>

## FMemory::Memcmp

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 113 · function

```
UE_FORCEINLINE_HINT int32 FMemory::Memcmp(const void * Buf1,const void * Buf2,SIZE_T Count)
```

Возвращает результат FPlatformMemory::Memcmp с аргументами  Buf1, Buf2, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает FPlatformMemory::Memcmp( Buf1, Buf2, Count )
```

<a id="sym-1216069"></a>

## FMemory::Memset

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 118 · function

```
UE_FORCEINLINE_HINT void * FMemory::Memset(void * Dest,uint8 Char,SIZE_T Count)
```

Возвращает результат FPlatformMemory::Memset с аргументами  Dest, Char, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FPlatformMemory::Memset( Dest, Char, Count )
```

<a id="sym-1216070"></a>

## FMemory::Memset

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 124 · function

```
void FMemory::Memset(T & Src,uint8 ValueToSet)
```

AST · строки 124–128

```
126 Операция — static_assert( !std::is_pointer_v<T>, "For pointers use the three parameters function");
127 Вызывает Memset( &Src, ValueToSet, sizeof( T ) )
```

<a id="sym-1216071"></a>

## FMemory::Memzero

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 130 · function

```
UE_FORCEINLINE_HINT void * FMemory::Memzero(void * Dest,SIZE_T Count)
```

Возвращает результат FPlatformMemory::Memzero с аргументами  Dest, Count . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает FPlatformMemory::Memzero( Dest, Count )
```

<a id="sym-1216072"></a>

## FMemory::MemIsZero

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 136 · function

```
bool FMemory::MemIsZero(const void * Ptr,SIZE_T Count)
```

AST · строки 136–150

```
139 Объявляет — uint8* Start = (uint8*)Ptr;
140 Объявляет — uint8* End = Start + Count;
141 Цикл с условием — while (Start < End)
143   Если ((*Start++) != 0)
145     Возвращает false
149 Возвращает true
```

<a id="sym-1216073"></a>

## FMemory::Memzero

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 153 · function

```
void FMemory::Memzero(T & Src)
```

AST · строки 153–157

```
155 Операция — static_assert( !std::is_pointer_v<T>, "For pointers use the two parameters function");
156 Вызывает Memzero( &Src, sizeof( T ) )
```

<a id="sym-1216074"></a>

## FMemory::Memcpy

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 159 · function

```
UE_FORCEINLINE_HINT void * FMemory::Memcpy(void * Dest,const void * Src,SIZE_T Count)
```

Возвращает результат FPlatformMemory::Memcpy с аргументами Dest,Src,Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FPlatformMemory::Memcpy(Dest,Src,Count)
```

<a id="sym-1216075"></a>

## FMemory::Memcpy

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 165 · function

```
void FMemory::Memcpy(T & Dest,const T & Src)
```

AST · строки 165–169

```
167 Операция — static_assert( !std::is_pointer_v<T>, "For pointers use the three parameters function");
168 Вызывает Memcpy( &Dest, &Src, sizeof( T ) )
```

<a id="sym-1216076"></a>

## FMemory::BigBlockMemcpy

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 171 · function

```
UE_FORCEINLINE_HINT void * FMemory::BigBlockMemcpy(void * Dest,const void * Src,SIZE_T Count)
```

Возвращает результат FPlatformMemory::BigBlockMemcpy с аргументами Dest,Src,Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FPlatformMemory::BigBlockMemcpy(Dest,Src,Count)
```

<a id="sym-1216077"></a>

## FMemory::StreamingMemcpy

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 176 · function

```
UE_FORCEINLINE_HINT void * FMemory::StreamingMemcpy(void * Dest,const void * Src,SIZE_T Count)
```

Возвращает результат FPlatformMemory::StreamingMemcpy с аргументами Dest,Src,Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает FPlatformMemory::StreamingMemcpy(Dest,Src,Count)
```

<a id="sym-1216078"></a>

## FMemory::ParallelMemcpy

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 181 · function

```
UE_FORCEINLINE_HINT void * FMemory::ParallelMemcpy(void * Dest,const void * Src,SIZE_T Count,EMemcpyCachePolicy Policy=EMemcpyCachePolicy::StoreCached)
```

Возвращает результат FPlatformMemory::ParallelMemcpy с аргументами Dest, Src, Count, Policy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FPlatformMemory::ParallelMemcpy(Dest, Src, Count, Policy)
```

<a id="sym-1216079"></a>

## FMemory::Memswap

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 186 · function

```
UE_FORCEINLINE_HINT void FMemory::Memswap(void * Ptr1,void * Ptr2,SIZE_T Size)
```

Передаёт управление FPlatformMemory::Memswap с аргументами Ptr1,Ptr2,Size. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает FPlatformMemory::Memswap(Ptr1,Ptr2,Size)
```

<a id="sym-1216080"></a>

## FMemory::SystemMalloc

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 194 · function

```
UE_ALLOCATION_FUNCTION (1)void * FMemory::SystemMalloc(SIZE_T Size)
```

AST · строки 194–199

```
196 Объявляет — void* Ptr = ::malloc(Size);
197 Вызывает MemoryTrace_Alloc(uint64(Ptr), Size, 0, EMemoryTraceRootHeap::SystemMemory)
198 Возвращает Ptr
```

<a id="sym-1216081"></a>

## FMemory::SystemFree

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 201 · function

```
void FMemory::SystemFree(void * Ptr)
```

AST · строки 201–205

```
203 Вызывает MemoryTrace_Free(uint64(Ptr), EMemoryTraceRootHeap::SystemMemory)
204 Вызывает ::free(Ptr)
```

<a id="sym-1216082"></a>

## FMemory::Malloc

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 211 · prototype

```
FMemory::Malloc(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1343](symbols-1189.md#sym-1188627) · [строка 404](symbols-1189.md#sym-1188733) · [строка 571](symbols-1189.md#sym-1188927) · [строка 115](symbols-1189.md#sym-1188937)

<a id="sym-1216083"></a>

## FMemory::Realloc

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 212 · prototype

```
FMemory::Realloc(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 411](symbols-1189.md#sym-1188734) · [строка 7716](symbols-1193.md#sym-1192813) · [строка 78](symbols-1195.md#sym-1194990)

<a id="sym-1216084"></a>

## FMemory::Free

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 213 · prototype

```
FORCENOINLINE void FMemory::Free(void * Original)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 800](symbols-1187.md#sym-1186941) · [строка 358](symbols-1188.md#sym-1187017) · [строка 93](symbols-1189.md#sym-1188180) · [строка 141](symbols-1189.md#sym-1188411)

<a id="sym-1216085"></a>

## FMemory::GetAllocSize

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 214 · prototype

```
FORCENOINLINE SIZE_T FMemory::GetAllocSize(void * Original)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 276](symbols-1199.md#sym-1198060)

<a id="sym-1216086"></a>

## FMemory::MallocZeroed

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 216 · prototype

```
FMemory::MallocZeroed(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 417](symbols-1189.md#sym-1188735)

<a id="sym-1216087"></a>

## FMemory::QuantizeSize

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 224 · prototype

```
FORCENOINLINE SIZE_T FMemory::QuantizeSize(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

Комментарий исходника

```
For some allocators this will return the actual size that should be requested to eliminate
internal fragmentation. The return value will always be >= Count. This can be used to grow
and shrink containers to optimal sizes.
This call is always fast and threadsafe with no locking.
```

<a id="sym-1216088"></a>

## FMemory::Trim

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 229 · prototype

```
void FMemory::Trim(bool bTrimThreadCaches=true)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193939)

Комментарий исходника

```
Releases as much memory as possible. Must be called from the main thread.
```

<a id="sym-1216089"></a>

## FMemory::SetupTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 234 · prototype

```
void FMemory::SetupTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193940)

Комментарий исходника

```
Set up TLS caches on the current thread. These are the threads that we can trim.
```

<a id="sym-1216090"></a>

## FMemory::ClearAndDisableTLSCachesOnCurrentThread

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 239 · prototype

```
void FMemory::ClearAndDisableTLSCachesOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193941)

Комментарий исходника

```
Clears the TLS caches on the current thread and disables any future caching.
```

<a id="sym-1216091"></a>

## FMemory::MarkTLSCachesAsUsedOnCurrentThread

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 244 · prototype

```
void FMemory::MarkTLSCachesAsUsedOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193942)

Комментарий исходника

```
Mark TLS caches for the current thread as used. Thread has woken up to do some processing and needs its TLS caches back.
```

<a id="sym-1216092"></a>

## FMemory::MarkTLSCachesAsUnusedOnCurrentThread

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 249 · prototype

```
void FMemory::MarkTLSCachesAsUnusedOnCurrentThread()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193943)

Комментарий исходника

```
Mark TLS caches for current thread as unused. Typically before going to sleep. These are the threads that we can trim without waking them up.
```

<a id="sym-1216093"></a>

## FMemory::TestMemory

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 258 · prototype

```
void FMemory::TestMemory()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193944)

Комментарий исходника

```
A helper function that will perform a series of random heap allocations to test
the internal validity of the heap. Note, this function will "leak" memory, but another call
will clean up previously allocated blocks before returning. This will help to A/B testing
where you call it in a good state, do something to corrupt memory, then call this again
and hopefully freeing some pointers will trigger a crash.
```

<a id="sym-1216094"></a>

## FMemory::EnablePurgatoryTests

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 263 · prototype

```
void FMemory::EnablePurgatoryTests()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193924)

Комментарий исходника

```
Called once main is started and we have -purgatorymallocproxy.
This uses the purgatory malloc proxy to check if things are writing to stale pointers.
```

<a id="sym-1216095"></a>

## FMemory::EnablePoisonTests

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 267 · prototype

```
void FMemory::EnablePoisonTests()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193925)

Комментарий исходника

```
Called once main is started and we have -poisonmallocproxy.
```

<a id="sym-1216096"></a>

## FMemory::ExplicitInit

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 272 · prototype

```
void FMemory::ExplicitInit(FMalloc & Allocator)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193929)

Комментарий исходника

```
Set global allocator instead of creating it lazily on first allocation.
Must only be called once and only if lazy init is disabled via a macro.
```

<a id="sym-1216097"></a>

## FMemory::MallocExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 275 · prototype

```
void * FMemory::MallocExternal(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193933)

Комментарий исходника

```
These versions are called either at startup or in the event of a crash
```

<a id="sym-1216098"></a>

## FMemory::ReallocExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 276 · prototype

```
void * FMemory::ReallocExternal(void * Original,SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193934)

<a id="sym-1216099"></a>

## FMemory::FreeExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 277 · prototype

```
void FMemory::FreeExternal(void * Original)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193935)

<a id="sym-1216100"></a>

## FMemory::GetAllocSizeExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 278 · prototype

```
SIZE_T FMemory::GetAllocSizeExternal(void * Original)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193936)

<a id="sym-1216101"></a>

## FMemory::MallocZeroedExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 279 · prototype

```
void * FMemory::MallocZeroedExternal(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193937)

<a id="sym-1216102"></a>

## FMemory::QuantizeSizeExternal

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 280 · prototype

```
SIZE_T FMemory::QuantizeSizeExternal(SIZE_T Count,uint32 Alignment=DEFAULT_ALIGNMENT)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193938)

<a id="sym-1216103"></a>

## FMemory::GCreateMalloc

Source/Runtime/Core/Public/HAL/UnrealMemory.h, строка 283 · prototype

```
void FMemory::GCreateMalloc()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193930)

<a id="sym-1216104"></a>

## FVirtualAllocator::FreeVirtualByBlock

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 45 · function

```
void FVirtualAllocator::FreeVirtualByBlock(void * Ptr,FPerBlockSize & Block,size_t AlignedSize)
```

AST · строки 45–82

```
48 Если (!RecycledLinks)
50   Объявляет — void *Alloc;
52   Если (bBacksMalloc)
54     Записывает в Alloc значение AllocNewVM(MaximumAlignment)
55     Объявляет — uint32 Pages = MaximumAlignment / FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment();
56     Вызывает check(Pages && MaximumAlignment % FPlatformMemory::FPlatformVirtualMemoryBlock::GetVirtualSizeAlignment() == 0)
57     Объявляет — FPlatformMemory::FPlatformVirtualMemoryBlock VMBlock(Alloc, Pages);
58     Вызывает VMBlock.Commit()
60   Иначе
62     Записывает в Alloc значение FMemory::Malloc(MaximumAlignment)
64   Цикл — for (int32 Index = 0; (Index + 1) * sizeof(FFreeLink) <= MaximumAlignment; Index++)
66     Объявляет — FFreeLink* NewLink = new ((void*)(((uint8*)Alloc + Index * sizeof(FFreeLink)))) FFreeLink;
67     Записывает в NewLink->Next значение RecycledLinks
68     Записывает в RecycledLinks значение NewLink
70   Обновляет LinkSize операцией += с MaximumAlignment
71   Вызывает checkSlow(RecycledLinks)
74 Объявляет — FFreeLink* Link = RecycledLinks;
75 Записывает в RecycledLinks значение Link->Next
76 Вызывает check(!Link->Ptr && Ptr)
77 Записывает в Link->Ptr значение Ptr
78 Записывает в Link->Next значение Block.FirstFree
79 Записывает в Block.FirstFree значение Link
81 Обновляет Block.FreeBlocksSize операцией += с AlignedSize
```

<a id="sym-1216105"></a>

## FVirtualAllocator::AllocNewVM

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 87 · function

```
uint8 * FVirtualAllocator::AllocNewVM(size_t AlignedSize)
```

AST · строки 87–98

```
89 Объявляет — uint8* Result = NextAlloc;
90 Вызывает check(IsAligned(Result, MaximumAlignment) && IsAligned(AlignedSize, MaximumAlignment))
91 Записывает в NextAlloc значение Result + AlignedSize
92 Записывает в SpaceConsumed значение NextAlloc - LowAddress
93 Если (SpaceConsumed > SpaceConsumedPeak)
95   Записывает в SpaceConsumedPeak значение SpaceConsumed
97 Возвращает Result
```

<a id="sym-1216106"></a>

## FVirtualAllocator::FVirtualAllocator

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 102 · function

```
FVirtualAllocator::FVirtualAllocator(void * InLowAdress,void * InHighAddress,size_t InPageSize,size_t InMaximumAlignment,bool bInBacksMalloc)
```

AST · строки 102–116

```
103 Инициализирует — : LowAddress((uint8*)InLowAdress) , HighAddress((uint8*)InHighAddress) , PageSize(InPageSize) , MaximumAlignment(FMath::Max(InMaximumAlignment, InPageSize)) , NextAlloc((uint8*)InLowAdress) , RecycledLinks(nullptr) , LinkSize(0) , bBacksMalloc(bInBacksMalloc) , SpaceConsumed(0) , SpaceConsumedPeak(0)
114 Записывает в TotalSize значение HighAddress - LowAddress
115 Вызывает check(LowAddress && HighAddress && LowAddress < HighAddress && IsAligned(LowAddress, MaximumAlignment))
```

<a id="sym-1216107"></a>

## FVirtualAllocator::~FVirtualAllocator

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 118 · prototype

```
FVirtualAllocator::~FVirtualAllocator()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216108"></a>

## FVirtualAllocator::GetPagesForSizeAndAlignment

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 120 · function

```
uint32 FVirtualAllocator::GetPagesForSizeAndAlignment(size_t Size,size_t Alignment=1) const
```

AST · строки 120–137

```
122 Вызывает check(Alignment <= MaximumAlignment && Alignment > 0)
123 Объявляет — size_t SizeAndAlignment = FMath::Max(Align(Size, Alignment), PageSize);
124 Если (SizeAndAlignment * 2 >= TotalSize)
127   Объявляет — size_t Pages = SizeAndAlignment / PageSize;
128   Вызывает check(Pages == uint32(Pages))
129   Возвращает uint32(Pages)
131 Объявляет — size_t BlockIndex = FMath::CeilLogTwo64(FMath::Max(SizeAndAlignment, PageSize));
132 Объявляет — size_t AlignedSize = size_t(1) << BlockIndex;
133 Вызывает check(AlignedSize % PageSize == 0)
134 Объявляет — size_t Pages = AlignedSize / PageSize;
135 Вызывает check(Pages == uint32(Pages))
136 Возвращает uint32(Pages)
```

<a id="sym-1216109"></a>

## FVirtualAllocator::AllocateVirtualPages

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 139 · function

```
void * FVirtualAllocator::AllocateVirtualPages(uint32 NumPages,size_t AlignmentForCheck=1)
```

AST · строки 139–200

```
141 Вызывает check(AlignmentForCheck <= MaximumAlignment && AlignmentForCheck > 0 && NumPages)
144 Объявляет — size_t BlockIndex = FMath::CeilLogTwo64(NumPages * PageSize);
145 Объявляет — size_t AlignedSize = size_t(1) << BlockIndex;
146 Объявляет — bool bHackForHugeBlock = false;
147 Если (size_t(NumPages) * PageSize * 2 >= TotalSize)
150   Записывает в AlignedSize значение size_t(NumPages) * PageSize
151   Записывает в bHackForHugeBlock значение true
153 Объявляет — FPerBlockSize& Block = Blocks[BlockIndex];
155 Объявляет — UE::TUniqueLock Lock(Mutex);
158 Объявляет — uint8* Result;
159 Если (Block.FirstFree)
161   Вызывает check(!bHackForHugeBlock)
162   Записывает в Result значение (uint8*)Block.FirstFree->Ptr
163   Вызывает check(Result)
164   Записывает в Block.FirstFree->Ptr значение nullptr
166   Объявляет — FFreeLink* Next = RecycledLinks;
167   Записывает в RecycledLinks значение Block.FirstFree
168   Записывает в Block.FirstFree значение Block.FirstFree->Next
169   Вызывает check(!Block.FirstFree || Block.FirstFree->Ptr)
170   Записывает в RecycledLinks->Next значение Next
172   Вызывает check(IsAligned(Result, FMath::Min(AlignedSize, MaximumAlignment)))
173   Обновляет Block.FreeBlocksSize операцией -= с AlignedSize
175 Иначе
177   Объявляет — size_t AllocSize = FMath::Max(AlignedSize, MaximumAlignment);
178   Объявляет — uint8* LocalNextAlloc = AllocNewVM(AllocSize);
179   Вызывает check(IsAligned(LocalNextAlloc, MaximumAlignment))
181   Объявляет — uint8* NewNextAlloc = LocalNextAlloc + AllocSize;
183   Если (NewNextAlloc > HighAddress)
185     Вызывает FPlatformMemory::OnOutOfMemory(HighAddress - LowAddress, 0)
188   Обновляет Block.AllocBlocksSize операцией += с AllocSize
189   Записывает в Result значение LocalNextAlloc
190   Вызывает check(Result)
191   Обновляет LocalNextAlloc операцией += с AlignedSize
192   Цикл с условием — while (LocalNextAlloc < NewNextAlloc && !bHackForHugeBlock)
194     Вызывает FreeVirtualByBlock(LocalNextAlloc, Block, AlignedSize)
195     Обновляет LocalNextAlloc операцией += с AlignedSize
198 Вызывает check(IsAligned(Result, AlignmentForCheck))
199 Возвращает Result
```

<a id="sym-1216110"></a>

## FVirtualAllocator::FreeVirtual

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 202 · function

```
void FVirtualAllocator::FreeVirtual(void * Ptr,uint32 NumPages)
```

AST · строки 202–216

```
204 Если (size_t(NumPages) * PageSize * 2 >= TotalSize)
207   Вызывает check(!"Huge vm blocks may not be freed.")
208   Завершает вызов без значения
210 Объявляет — size_t BlockIndex = FMath::CeilLogTwo64(NumPages * PageSize);
211 Объявляет — size_t AlignedSize = size_t(1) << BlockIndex;
213 Объявляет — FPerBlockSize& Block = Blocks[BlockIndex];
214 Объявляет — UE::TUniqueLock Lock(Mutex);
215 Вызывает FreeVirtualByBlock(Ptr, Block, AlignedSize)
```

<a id="sym-1216111"></a>

## FVirtualAllocator::GetStats

Source/Runtime/Core/Public/HAL/VirtualAllocator.h, строка 236 · function

```
void FVirtualAllocator::GetStats(FVirtualAllocatorStats & OutStats)
```

AST · строки 236–251

```
238 Объявляет — UE::TUniqueLock Lock(Mutex);
239 Записывает в OutStats.PageSize значение PageSize
240 Записывает в OutStats.MaximumAlignment значение MaximumAlignment
241 Записывает в OutStats.VMSpaceTotal значение HighAddress - LowAddress
242 Записывает в OutStats.VMSpaceConsumed значение SpaceConsumed
243 Записывает в OutStats.VMSpaceConsumedPeak значение SpaceConsumedPeak
244 Записывает в OutStats.FreeListLinks значение LinkSize
246 Цикл — for (int32 Index = 0; Index < 64; Index++)
248   Записывает в OutStats.BlockStats[Index].AllocBlocksSize значение Blocks[Index].AllocBlocksSize
249   Записывает в OutStats.BlockStats[Index].FreeBlocksSize значение Blocks[Index].FreeBlocksSize
```

<a id="sym-1216112"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 26 · prototype

```
FBlake3Hash::FBlake3Hash()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216113"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 29 · prototype

```
FBlake3Hash::FBlake3Hash(const ByteArray & Hash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216137)

Комментарий исходника

```
Construct a hash from an array of 32 bytes.
```

<a id="sym-1216114"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 32 · prototype

```
FBlake3Hash::FBlake3Hash(FAnsiStringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216138)

Комментарий исходника

```
Construct a hash from a 64-character hex string.
```

<a id="sym-1216115"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 33 · prototype

```
FBlake3Hash::FBlake3Hash(FWideStringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216139)

<a id="sym-1216116"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 34 · prototype

```
FBlake3Hash::FBlake3Hash(FUtf8StringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216140)

<a id="sym-1216117"></a>

## FBlake3Hash::FromView

Source/Runtime/Core/Public/Hash/Blake3.h, строка 37 · prototype

```
FBlake3Hash FBlake3Hash::FromView(FMemoryView Hash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216141)

Комментарий исходника

```
Construct a hash from a view of 32 bytes.
```

<a id="sym-1216118"></a>

## FBlake3Hash::Reset

Source/Runtime/Core/Public/Hash/Blake3.h, строка 40 · function

```
void FBlake3Hash::Reset()
```

AST · строки 40–40

```
40 Записывает в *this значение FBlake3Hash()
```

<a id="sym-1216119"></a>

## FBlake3Hash::IsZero

Source/Runtime/Core/Public/Hash/Blake3.h, строка 43 · prototype

```
bool FBlake3Hash::IsZero() const
```

[Разбор связанной реализации](symbols-1217.md#sym-1216142)

Комментарий исходника

```
Returns whether this is a zero hash.
```

<a id="sym-1216120"></a>

## FBlake3Hash::GetBytes

Source/Runtime/Core/Public/Hash/Blake3.h, строка 46 · function

```
ByteArray & FBlake3Hash::GetBytes()
```

Границы Ctags · строки 46–46

```
46 Возвращает Hash
```

<a id="sym-1216121"></a>

## FBlake3Hash::GetBytes

Source/Runtime/Core/Public/Hash/Blake3.h, строка 47 · function

```
const ByteArray & FBlake3Hash::GetBytes() const
```

Границы Ctags · строки 47–47

```
47 Возвращает Hash
```

<a id="sym-1216122"></a>

## FBlake3Hash::operator ==

Source/Runtime/Core/Public/Hash/Blake3.h, строка 52 · function

```
bool FBlake3Hash::operator ==(const FBlake3Hash & B) const
```

AST · строки 52–55

```
54 Возвращает FMemory::Memcmp(GetBytes(), B.GetBytes(), sizeof(decltype(GetBytes()))) == 0
```

<a id="sym-1216123"></a>

## FBlake3Hash::operator !=

Source/Runtime/Core/Public/Hash/Blake3.h, строка 57 · function

```
bool FBlake3Hash::operator !=(const FBlake3Hash & B) const
```

AST · строки 57–60

```
59 Возвращает FMemory::Memcmp(GetBytes(), B.GetBytes(), sizeof(decltype(GetBytes()))) != 0
```

<a id="sym-1216124"></a>

## FBlake3Hash::operator <

Source/Runtime/Core/Public/Hash/Blake3.h, строка 62 · function

```
bool FBlake3Hash::operator <(const FBlake3Hash & B) const
```

AST · строки 62–65

```
64 Возвращает FMemory::Memcmp(GetBytes(), B.GetBytes(), sizeof(decltype(GetBytes()))) < 0
```

<a id="sym-1216125"></a>

## GetTypeHash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 69 · function

```
uint32 GetTypeHash(const FBlake3Hash & Value)
```

AST · строки 69–72

```
71 Возвращает *reinterpret_cast<const uint32*>(Value.GetBytes())
```

<a id="sym-1216126"></a>

## FBlake3::FBlake3

Source/Runtime/Core/Public/Hash/Blake3.h, строка 86 · function

```
FBlake3::FBlake3()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает Reset()
```

<a id="sym-1216127"></a>

## FBlake3::FBlake3

Source/Runtime/Core/Public/Hash/Blake3.h, строка 88 · prototype

```
FBlake3::FBlake3(const FBlake3 &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1216128"></a>

## FBlake3::operator =

Source/Runtime/Core/Public/Hash/Blake3.h, строка 89 · prototype

```
FBlake3 & FBlake3::operator =(const FBlake3 &)
```

Явное объявление · строки 89–89

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216129"></a>

## FBlake3::Reset

Source/Runtime/Core/Public/Hash/Blake3.h, строка 92 · prototype

```
void FBlake3::Reset()
```

[Разбор связанной реализации](symbols-1194.md#sym-1193955)

Комментарий исходника

```
Reset to the default state in which no input has been written.
```

<a id="sym-1216130"></a>

## FBlake3::Update

Source/Runtime/Core/Public/Hash/Blake3.h, строка 95 · prototype

```
void FBlake3::Update(FMemoryView View)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193956)

Комментарий исходника

```
Add the buffer as input to the hash. May be called any number of times.
```

<a id="sym-1216131"></a>

## FBlake3::Update

Source/Runtime/Core/Public/Hash/Blake3.h, строка 96 · prototype

```
void FBlake3::Update(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193957)

<a id="sym-1216132"></a>

## FBlake3::Update

Source/Runtime/Core/Public/Hash/Blake3.h, строка 97 · prototype

```
void FBlake3::Update(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193958)

<a id="sym-1216133"></a>

## FBlake3::Finalize

Source/Runtime/Core/Public/Hash/Blake3.h, строка 104 · prototype

```
FBlake3Hash FBlake3::Finalize() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193959)

Комментарий исходника

```
Finalize the hash of the input data.

May be called any number of times, and more input may be added after.
```

<a id="sym-1216134"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Public/Hash/Blake3.h, строка 107 · prototype

```
FBlake3Hash FBlake3::HashBuffer(FMemoryView View)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193960)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216135"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Public/Hash/Blake3.h, строка 108 · prototype

```
FBlake3Hash FBlake3::HashBuffer(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193961)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216136"></a>

## FBlake3::HashBuffer

Source/Runtime/Core/Public/Hash/Blake3.h, строка 109 · prototype

```
FBlake3Hash FBlake3::HashBuffer(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193962)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216137"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 117 · function

```
FBlake3Hash::FBlake3Hash(const ByteArray & InHash)
```

AST · строки 117–120

```
119 Вызывает FMemory::Memcpy(Hash, InHash, sizeof(ByteArray))
```

<a id="sym-1216138"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 122 · function

```
FBlake3Hash::FBlake3Hash(const FAnsiStringView HexHash)
```

AST · строки 122–126

```
124 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
125 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216139"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 128 · function

```
FBlake3Hash::FBlake3Hash(const FWideStringView HexHash)
```

AST · строки 128–132

```
130 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
131 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216140"></a>

## FBlake3Hash::FBlake3Hash

Source/Runtime/Core/Public/Hash/Blake3.h, строка 134 · function

```
FBlake3Hash::FBlake3Hash(const FUtf8StringView HexHash)
```

AST · строки 134–138

```
136 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
137 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216141"></a>

## FBlake3Hash::FromView

Source/Runtime/Core/Public/Hash/Blake3.h, строка 140 · function

```
FBlake3Hash FBlake3Hash::FromView(const FMemoryView InHash)
```

AST с фрагментами · строки 140–147

```
142 Вызывает checkf(InHash.GetSize() == sizeof(ByteArray), TEXT("FBlake3Hash cannot be constructed from a view of %" UINT64_FMT " bytes."), InHash.GetSize())
144 Объявляет — FBlake3Hash NewHash;
145 Вызывает FMemory::Memcpy(NewHash.Hash, InHash.GetData(), sizeof(ByteArray))
146 Возвращает NewHash
```

<a id="sym-1216142"></a>

## FBlake3Hash::IsZero

Source/Runtime/Core/Public/Hash/Blake3.h, строка 149 · function

```
bool FBlake3Hash::IsZero() const
```

AST · строки 149–161

```
151 Операция — using UInt32Array = uint32[8];
152 Операция — static_assert(sizeof(UInt32Array) == sizeof(ByteArray), "Invalid size for UInt32Array");
153 Перебор — for (uint32 Value : reinterpret_cast<const UInt32Array&>(Hash))
155   Если (Value != 0)
157     Возвращает false
160 Возвращает true
```

<a id="sym-1216143"></a>

## operator <<

Source/Runtime/Core/Public/Hash/Blake3.h, строка 164 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FBlake3Hash & Hash)
```

Границы Ctags · строки 164–168

```
166 Вызывает UE::String::BytesToHexLower(Hash.GetBytes(), Builder)
167 Возвращает Builder
```

<a id="sym-1216144"></a>

## LexFromString

Source/Runtime/Core/Public/Hash/Blake3.h, строка 171 · function

```
void LexFromString(FBlake3Hash & OutHash,const TCHAR * Buffer)
```

AST · строки 171–174

```
173 Записывает в OutHash значение FBlake3Hash(Buffer)
```

<a id="sym-1216145"></a>

## TryLexFromString

Source/Runtime/Core/Public/Hash/Blake3.h, строка 178 · function

```
bool TryLexFromString(FBlake3Hash & OutHash,TStringView<CharType> String)
```

AST · строки 178–186

```
180 Если (String.Len() == sizeof(FBlake3Hash) * 2)
182   Записывает в OutHash значение FBlake3Hash(String)
183   Возвращает true
185 Возвращает false
```

<a id="sym-1216146"></a>

## LexToString

Source/Runtime/Core/Public/Hash/Blake3.h, строка 189 · prototype

```
FString LexToString(const FBlake3Hash & Hash)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193964)

Комментарий исходника

```
Convert a hash to a 64-character hex string.
```

<a id="sym-1216147"></a>

## FBuzHash::Reset

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 16 · function

```
UE_FORCEINLINE_HINT void FBuzHash::Reset()
```

AST · строки 16–16

```
16 Записывает в *this значение FBuzHash()
```

<a id="sym-1216148"></a>

## FBuzHash::Get

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 19 · function

```
UE_FORCEINLINE_HINT uint32 FBuzHash::Get() const
```

AST · строки 19–19

```
19 Возвращает State
```

<a id="sym-1216149"></a>

## FBuzHash::GetWindowSize

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 22 · function

```
UE_FORCEINLINE_HINT uint64 FBuzHash::GetWindowSize() const
```

AST · строки 22–22

```
22 Возвращает Count
```

<a id="sym-1216150"></a>

## FBuzHash::Add

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 25 · function

```
void FBuzHash::Add(uint8 X)
```

AST · строки 25–29

```
27 Записывает в State значение Rol32(State, 1) ^ Table[X]
28 Операция — Count++
```

<a id="sym-1216151"></a>

## FBuzHash::Add

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 32 · function

```
UE_FORCEINLINE_HINT void FBuzHash::Add(FMemoryView View)
```

AST · строки 32–35

```
34 Вызывает Add((const uint8*)View.GetData(), View.GetSize())
```

<a id="sym-1216152"></a>

## FBuzHash::Add

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 38 · function

```
void FBuzHash::Add(const uint8 * Data,uint64 Size)
```

AST · строки 38–44

```
40 Цикл — for (uint64 Idx = 0; Idx < Size; ++Idx)
42   Вызывает Add(Data[Idx])
```

<a id="sym-1216153"></a>

## FBuzHash::Sub

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 47 · function

```
void FBuzHash::Sub(uint8 X)
```

AST · строки 47–51

```
49 Записывает в State значение State ^ Rol32(Table[X], uint32(Count - 1))
50 Операция — Count--
```

<a id="sym-1216154"></a>

## FBuzHash::Rol32

Source/Runtime/Core/Public/Hash/BuzHash.h, строка 59 · function

```
uint32 FBuzHash::Rol32(uint32 V,uint32 N)
```

AST · строки 59–63

```
61 Обновляет N операцией &= с 31
62 Возвращает ((V) << (N)) | ((V) >> (32 - N))
```

<a id="sym-1216155"></a>

## Uint128_64::Uint128_64

Source/Runtime/Core/Public/Hash/CityHash.h, строка 69 · function

```
Uint128_64::Uint128_64(uint64 InLo,uint64 InHi)
```

AST · строки 69–69

```
69 Инициализирует — : lo(InLo), hi(InHi)
69 Пустое тело функции.
```

<a id="sym-1216156"></a>

## CityHash64

Source/Runtime/Core/Public/Hash/CityHash.h, строка 76 · prototype

```
uint64 CityHash64(const char * buf,uint32 len)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193986)

Комментарий исходника

```
Hash function for a byte array.
NOTE: provided for compatibility, newer code should prefer XXHash.
```

<a id="sym-1216157"></a>

## CityHash64WithSeed

Source/Runtime/Core/Public/Hash/CityHash.h, строка 81 · prototype

```
uint64 CityHash64WithSeed(const char * buf,uint32 len,uint64 seed)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193987)

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 64-bit seed is also
hashed into the result.
NOTE: provided for compatibility, newer code should prefer XXHash.
```

<a id="sym-1216158"></a>

## CityHash64WithSeeds

Source/Runtime/Core/Public/Hash/CityHash.h, строка 86 · prototype

```
uint64 CityHash64WithSeeds(const char * buf,uint32 len,uint64 seed0,uint64 seed1)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193988)

Комментарий исходника

```
Hash function for a byte array.  For convenience, two seeds are also
hashed into the result.
NOTE: provided for compatibility, newer code should prefer XXHash.
```

<a id="sym-1216159"></a>

## CityHash32

Source/Runtime/Core/Public/Hash/CityHash.h, строка 91 · prototype

```
uint32 CityHash32(const char * buf,uint32 len)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193976)

Комментарий исходника

```
Hash function for a byte array.  Most useful in 32-bit binaries.
NOTE: provided for compatibility, newer code should prefer XXHash.
```

<a id="sym-1216160"></a>

## CityHash128to64

Source/Runtime/Core/Public/Hash/CityHash.h, строка 95 · function

```
uint64 CityHash128to64(const Uint128_64 & x)
```

AST · строки 95–104

```
97 Объявляет — const uint64 kMul = 0x9ddfea08eb382d69ULL;
98 Объявляет — uint64 a = (x.lo ^ x.hi) * kMul;
99 Обновляет a операцией ^= с (a >> 47)
100 Объявляет — uint64 b = (x.hi ^ a) * kMul;
101 Обновляет b операцией ^= с (b >> 47)
102 Обновляет b операцией *= с kMul
103 Возвращает b
```

<a id="sym-1216161"></a>

## AppendCityHash

Source/Runtime/Core/Public/Hash/CityHashHelpers.h, строка 8 · function

```
uint64 AppendCityHash(const T & Value,uint64 Seed)
```

AST · строки 8–11

```
10 Возвращает CityHash64WithSeed((const char*)&Value, sizeof(Value), Seed)
```

<a id="sym-1216162"></a>

## UE::HashStringFNV1a

Source/Runtime/Core/Public/Hash/Fnv.h, строка 19 · function

```
HashType UE::HashStringFNV1a(TStringView<CharType> String)
```

AST · строки 19–66

```
21 Операция — static_assert(std::is_same_v<HashType, uint32> || std::is_same_v<HashType, uint64>, "HashType must be an unsigned 32 or 64 bit integer.");
22 Операция — static_assert(sizeof(CharType) <= 4, "FNV1a only works with characters up to 32 bits.");
25 Объявляет — constexpr HashType Offset = []() -> HashType { if constexpr (sizeof(HashType) == 4) { return 0x811c9dc5; } else { return 0xcbf29ce484222325; } }();
36 Объявляет — constexpr HashType Prime = []() -> HashType { if constexpr (sizeof(HashType) == 4) { return 0x01000193; } else { return 0x100000001b3; } }();
48 Объявляет — HashType Fnv = Offset;
49 Перебор — for (CharType Char : String)
53   Объявляет — const uint32 Ch = static_cast<uint32>(Char);
55   Обновляет Fnv операцией ^= с (Ch >> 24) & 0xff
56   Обновляет Fnv операцией *= с Prime
57   Обновляет Fnv операцией ^= с (Ch >> 16) & 0xff
58   Обновляет Fnv операцией *= с Prime
59   Обновляет Fnv операцией ^= с (Ch >> 8) & 0xff
60   Обновляет Fnv операцией *= с Prime
61   Обновляет Fnv операцией ^= с (Ch) & 0xff
62   Обновляет Fnv операцией *= с Prime
65 Возвращает Fnv
```

<a id="sym-1216163"></a>

## UE::HashStringFNV1a::__anon4c3f51110102

Source/Runtime/Core/Public/Hash/Fnv.h, строка 26 · function

```
HashType UE::HashStringFNV1a::__anon4c3f51110102()
```

Лямбда AST · строки 26–35

```
25 Захват лямбды — []
27 Если (sizeof(HashType) == 4)
29   Возвращает 0x811c9dc5
31 Иначе
33   Возвращает 0xcbf29ce484222325
```

<a id="sym-1216164"></a>

## UE::HashStringFNV1a::__anon4c3f51110202

Source/Runtime/Core/Public/Hash/Fnv.h, строка 37 · function

```
HashType UE::HashStringFNV1a::__anon4c3f51110202()
```

Лямбда AST · строки 37–46

```
36 Захват лямбды — []
38 Если (sizeof(HashType) == 4)
40   Возвращает 0x01000193
42 Иначе
44   Возвращает 0x100000001b3
```

<a id="sym-1216165"></a>

## UE::HashStringFNV1a

Source/Runtime/Core/Public/Hash/Fnv.h, строка 70 · function

```
UE_CONSTEVAL HashType UE::HashStringFNV1a(const CharType (& StringLiteral)[Len])
```

AST · строки 70–73

```
72 Возвращает HashStringFNV1a<HashType>(MakeStringView(StringLiteral, Len - 1))
```

<a id="sym-1216166"></a>

## UE::HashStringFNV1a32

Source/Runtime/Core/Public/Hash/Fnv.h, строка 77 · function

```
uint32 UE::HashStringFNV1a32(TStringView<CharType> String)
```

AST · строки 77–80

```
79 Возвращает HashStringFNV1a<uint32>(String)
```

<a id="sym-1216167"></a>

## UE::HashStringFNV1a32

Source/Runtime/Core/Public/Hash/Fnv.h, строка 83 · function

```
UE_CONSTEVAL uint32 UE::HashStringFNV1a32(const CharType (& StringLiteral)[Len])
```

AST · строки 83–86

```
85 Возвращает HashStringFNV1a<uint32>(StringLiteral)
```

<a id="sym-1216168"></a>

## UE::HashStringFNV1a64

Source/Runtime/Core/Public/Hash/Fnv.h, строка 90 · function

```
uint64 UE::HashStringFNV1a64(TStringView<CharType> String)
```

AST · строки 90–93

```
92 Возвращает HashStringFNV1a<uint64>(String)
```

<a id="sym-1216169"></a>

## UE::HashStringFNV1a64

Source/Runtime/Core/Public/Hash/Fnv.h, строка 96 · function

```
UE_CONSTEVAL uint64 UE::HashStringFNV1a64(const CharType (& StringLiteral)[Len])
```

AST · строки 96–99

```
98 Возвращает HashStringFNV1a<uint64>(StringLiteral)
```

<a id="sym-1216170"></a>

## FShaderHash::FShaderHash

Source/Runtime/Core/Public/Hash/ShaderHash.h, строка 19 · function

```
FShaderHash::FShaderHash()
```

AST · строки 19–19

```
19 Инициализирует — : FHashType()
19 Пустое тело функции.
```

<a id="sym-1216171"></a>

## FShaderHash::FShaderHash

Source/Runtime/Core/Public/Hash/ShaderHash.h, строка 20 · function

```
FShaderHash::FShaderHash(const FHashType & Other)
```

AST · строки 20–23

```
22 Записывает в *this значение Other
```

<a id="sym-1216172"></a>

## FShaderHash::operator =

Source/Runtime/Core/Public/Hash/ShaderHash.h, строка 25 · function

```
FShaderHash & FShaderHash::operator =(const FHashType & Other)
```

Границы Ctags · строки 25–29

```
27 Записывает в reinterpret_cast<FHashType&>(*this) значение Other
28 Возвращает *this
```

<a id="sym-1216173"></a>

## ALIAS_TYPE_LAYOUT

Source/Runtime/Core/Public/Hash/ShaderHash.h, строка 32 · prototype

```
ALIAS_TYPE_LAYOUT(FShaderHash,FHashType)
```

[Одноимённые определения макроса](macros.md#macro-20)

<a id="sym-1216174"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 29 · prototype

```
FXxHash64 FXxHash64::HashBuffer(FMemoryView View)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193991)

<a id="sym-1216175"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 30 · prototype

```
FXxHash64 FXxHash64::HashBuffer(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193992)

<a id="sym-1216176"></a>

## FXxHash64::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 31 · prototype

```
FXxHash64 FXxHash64::HashBuffer(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193993)

<a id="sym-1216177"></a>

## FXxHash64::HashBufferChunked

Source/Runtime/Core/Public/Hash/xxhash.h, строка 39 · prototype

```
FXxHash64 FXxHash64::HashBufferChunked(FMemoryView View,uint64 ChunkSize)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193994)

Комментарий исходника

```
Hash the buffer in parallel in independent chunks, and hash those hashes.

Use a ChunkSize large enough to cover task overhead, e.g., 256+ KiB.
Hashing the same buffer with different chunk sizes produces a different output hash.
```

<a id="sym-1216178"></a>

## FXxHash64::HashBufferChunked

Source/Runtime/Core/Public/Hash/xxhash.h, строка 40 · prototype

```
FXxHash64 FXxHash64::HashBufferChunked(const void * Data,uint64 Size,uint64 ChunkSize)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193995)

Комментарий исходника

```
Hash the buffer in parallel in independent chunks, and hash those hashes.

Use a ChunkSize large enough to cover task overhead, e.g., 256+ KiB.
Hashing the same buffer with different chunk sizes produces a different output hash.
```

<a id="sym-1216179"></a>

## FXxHash64::FromByteArray

Source/Runtime/Core/Public/Hash/xxhash.h, строка 43 · function

```
FXxHash64 FXxHash64::FromByteArray(const uint8 (& Bytes)[sizeof (uint64)])
```

AST · строки 43–48

```
45 Объявляет — uint64 HashBigEndian;
46 Вызывает FMemory::Memcpy(&HashBigEndian, Bytes, sizeof(uint64))
47 Возвращает {NETWORK_ORDER64(HashBigEndian)}
```

<a id="sym-1216180"></a>

## FXxHash64::ToByteArray

Source/Runtime/Core/Public/Hash/xxhash.h, строка 51 · function

```
void FXxHash64::ToByteArray(uint8 (& Bytes)[sizeof (uint64)]) const
```

AST · строки 51–55

```
53 Объявляет — const uint64 HashBigEndian = NETWORK_ORDER64(Hash);
54 Вызывает FMemory::Memcpy(Bytes, &HashBigEndian, sizeof(uint64))
```

<a id="sym-1216181"></a>

## FXxHash64::operator ==

Source/Runtime/Core/Public/Hash/xxhash.h, строка 57 · function

```
bool FXxHash64::operator ==(const FXxHash64 & B) const
```

Результат определяет оператор == для левого операнда Hash и правого операнда B.Hash.

AST · строки 57–60

```
59 Возвращает Hash == B.Hash
```

<a id="sym-1216182"></a>

## FXxHash64::operator !=

Source/Runtime/Core/Public/Hash/xxhash.h, строка 62 · function

```
bool FXxHash64::operator !=(const FXxHash64 & B) const
```

Результат определяет оператор != для левого операнда Hash и правого операнда B.Hash.

AST · строки 62–65

```
64 Возвращает Hash != B.Hash
```

<a id="sym-1216183"></a>

## FXxHash64::operator <

Source/Runtime/Core/Public/Hash/xxhash.h, строка 67 · function

```
bool FXxHash64::operator <(const FXxHash64 & B) const
```

Результат определяет оператор < для левого операнда Hash и правого операнда B.Hash.

AST · строки 67–70

```
69 Возвращает Hash < B.Hash
```

<a id="sym-1216184"></a>

## FXxHash64::IsZero

Source/Runtime/Core/Public/Hash/xxhash.h, строка 72 · function

```
bool FXxHash64::IsZero() const
```

Результат определяет оператор == для левого операнда Hash и правого операнда 0.

AST · строки 72–75

```
74 Возвращает Hash == 0
```

<a id="sym-1216185"></a>

## FXxHash64::GetStringLen

Source/Runtime/Core/Public/Hash/xxhash.h, строка 77 · function

```
int32 FXxHash64::GetStringLen()
```

AST · строки 77–77

```
77 Возвращает sizeof(uint64) * 2
```

<a id="sym-1216186"></a>

## FXxHash64::ToString

Source/Runtime/Core/Public/Hash/xxhash.h, строка 80 · prototype

```
FString FXxHash64::ToString() const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193996)

Комментарий исходника

```
Convert the hash to a 16-character hex string.
```

<a id="sym-1216187"></a>

## FXxHash64::AppendString

Source/Runtime/Core/Public/Hash/xxhash.h, строка 83 · prototype

```
void FXxHash64::AppendString(FString & Out) const
```

[Разбор связанной реализации](symbols-1194.md#sym-1193998)

Комментарий исходника

```
Append the 16-character hex representation to the given string.
```

<a id="sym-1216188"></a>

## FXxHash64::FromString

Source/Runtime/Core/Public/Hash/xxhash.h, строка 86 · prototype

```
void FXxHash64::FromString(FStringView Src)
```

[Разбор связанной реализации](symbols-1194.md#sym-1193997)

Комментарий исходника

```
Parse the hash from a 16-character hex string.
```

<a id="sym-1216189"></a>

## GetTypeHash

Source/Runtime/Core/Public/Hash/xxhash.h, строка 88 · function

```
uint32 GetTypeHash(const FXxHash64 & InHash)
```

Возвращает результат uint32 с аргументами InHash.Hash. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает uint32(InHash.Hash)
```

<a id="sym-1216190"></a>

## operator <<

Source/Runtime/Core/Public/Hash/xxhash.h, строка 93 · function

```
FArchive & operator <<(FArchive & Ar,FXxHash64 & InHash)
```

Границы Ctags · строки 93–96

```
95 Возвращает Ar << InHash.Hash
```

<a id="sym-1216191"></a>

## operator <<

Source/Runtime/Core/Public/Hash/xxhash.h, строка 99 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FXxHash64 & InHash)
```

Границы Ctags · строки 99–105

```
101 Объявляет — uint8 Bytes[8];
102 Вызывает InHash.ToByteArray(Bytes)
103 Вызывает UE::String::BytesToHexLower(MakeArrayView(Bytes), Builder)
104 Возвращает Builder
```

<a id="sym-1216192"></a>

## operator <<

Source/Runtime/Core/Public/Hash/xxhash.h, строка 110 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FXxHash64 & InHash)
```

Возвращает результат InHash.WriteCompactBinary с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 110–110

```
110 Возвращает InHash.WriteCompactBinary(Writer)
```

<a id="sym-1216193"></a>

## LoadFromCompactBinary

Source/Runtime/Core/Public/Hash/xxhash.h, строка 111 · function

```
bool LoadFromCompactBinary(const FCbFieldView & Field,FXxHash64 & OutHash)
```

Возвращает результат OutHash.LoadFromCompactBinary с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает OutHash.LoadFromCompactBinary(Field)
```

<a id="sym-1216194"></a>

## FXxHash64::LoadFromCompactBinary

Source/Runtime/Core/Public/Hash/xxhash.h, строка 113 · prototype

```
bool FXxHash64::LoadFromCompactBinary(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194005)

<a id="sym-1216195"></a>

## FXxHash64::WriteCompactBinary

Source/Runtime/Core/Public/Hash/xxhash.h, строка 114 · prototype

```
FCbWriter & FXxHash64::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194006)

<a id="sym-1216196"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Hash/xxhash.h, строка 117 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FXxHash64)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1216197"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 135 · prototype

```
FXxHash128 FXxHash128::HashBuffer(FMemoryView View)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194001)

<a id="sym-1216198"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 136 · prototype

```
FXxHash128 FXxHash128::HashBuffer(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194002)

<a id="sym-1216199"></a>

## FXxHash128::HashBuffer

Source/Runtime/Core/Public/Hash/xxhash.h, строка 137 · prototype

```
FXxHash128 FXxHash128::HashBuffer(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194007)

<a id="sym-1216200"></a>

## FXxHash128::HashBufferChunked

Source/Runtime/Core/Public/Hash/xxhash.h, строка 145 · prototype

```
FXxHash128 FXxHash128::HashBufferChunked(FMemoryView View,uint64 ChunkSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194003)

Комментарий исходника

```
Hash the buffer in parallel in independent chunks, and hash those hashes.

Use a ChunkSize large enough to cover task overhead, e.g., 256+ KiB.
Hashing the same buffer with different chunk sizes produces a different output hash.
```

<a id="sym-1216201"></a>

## FXxHash128::HashBufferChunked

Source/Runtime/Core/Public/Hash/xxhash.h, строка 146 · prototype

```
FXxHash128 FXxHash128::HashBufferChunked(const void * Data,uint64 Size,uint64 ChunkSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194004)

Комментарий исходника

```
Hash the buffer in parallel in independent chunks, and hash those hashes.

Use a ChunkSize large enough to cover task overhead, e.g., 256+ KiB.
Hashing the same buffer with different chunk sizes produces a different output hash.
```

<a id="sym-1216202"></a>

## FXxHash128::FromByteArray

Source/Runtime/Core/Public/Hash/xxhash.h, строка 149 · function

```
FXxHash128 FXxHash128::FromByteArray(const uint8 (& Bytes)[sizeof (uint64[2])])
```

AST · строки 149–154

```
151 Объявляет — uint64 HashBigEndian[2];
152 Вызывает FMemory::Memcpy(&HashBigEndian, Bytes, sizeof(uint64[2]))
153 Возвращает {NETWORK_ORDER64(HashBigEndian[1]), NETWORK_ORDER64(HashBigEndian[0])}
```

<a id="sym-1216203"></a>

## FXxHash128::ToByteArray

Source/Runtime/Core/Public/Hash/xxhash.h, строка 157 · function

```
void FXxHash128::ToByteArray(uint8 (& Bytes)[sizeof (uint64[2])]) const
```

AST · строки 157–161

```
159 Объявляет — const uint64 HashBigEndian[2]{NETWORK_ORDER64(HashHigh), NETWORK_ORDER64(HashLow)};
160 Вызывает FMemory::Memcpy(Bytes, &HashBigEndian, sizeof(uint64[2]))
```

<a id="sym-1216204"></a>

## FXxHash128::operator ==

Source/Runtime/Core/Public/Hash/xxhash.h, строка 163 · function

```
bool FXxHash128::operator ==(const FXxHash128 & B) const
```

AST · строки 163–166

```
165 Возвращает HashLow == B.HashLow && HashHigh == B.HashHigh
```

<a id="sym-1216205"></a>

## FXxHash128::operator !=

Source/Runtime/Core/Public/Hash/xxhash.h, строка 168 · function

```
bool FXxHash128::operator !=(const FXxHash128 & B) const
```

AST · строки 168–171

```
170 Возвращает HashLow != B.HashLow || HashHigh != B.HashHigh
```

<a id="sym-1216206"></a>

## FXxHash128::operator <

Source/Runtime/Core/Public/Hash/xxhash.h, строка 173 · function

```
bool FXxHash128::operator <(const FXxHash128 & B) const
```

AST · строки 173–176

```
175 Возвращает HashHigh != B.HashHigh ? HashHigh < B.HashHigh : HashLow < B.HashLow
```

<a id="sym-1216207"></a>

## FXxHash128::IsZero

Source/Runtime/Core/Public/Hash/xxhash.h, строка 178 · function

```
bool FXxHash128::IsZero() const
```

AST · строки 178–181

```
180 Возвращает HashHigh == 0 && HashLow == 0
```

<a id="sym-1216208"></a>

## GetTypeHash

Source/Runtime/Core/Public/Hash/xxhash.h, строка 183 · function

```
uint32 GetTypeHash(const FXxHash128 & Hash)
```

Возвращает результат uint32 с аргументами Hash.HashLow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает uint32(Hash.HashLow)
```

<a id="sym-1216209"></a>

## operator <<

Source/Runtime/Core/Public/Hash/xxhash.h, строка 188 · function

```
FArchive & operator <<(FArchive & Ar,FXxHash128 & Hash)
```

Границы Ctags · строки 188–191

```
190 Возвращает Ar << Hash.HashLow << Hash.HashHigh
```

<a id="sym-1216210"></a>

## operator <<

Source/Runtime/Core/Public/Hash/xxhash.h, строка 194 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FXxHash128 & Hash)
```

Границы Ctags · строки 194–200

```
196 Объявляет — uint8 Bytes[16];
197 Вызывает Hash.ToByteArray(Bytes)
198 Вызывает UE::String::BytesToHexLower(MakeArrayView(Bytes), Builder)
199 Возвращает Builder
```

<a id="sym-1216211"></a>

## FXxHash64Builder::FXxHash64Builder

Source/Runtime/Core/Public/Hash/xxhash.h, строка 207 · function

```
FXxHash64Builder::FXxHash64Builder()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает Reset()
```

<a id="sym-1216212"></a>

## FXxHash64Builder::FXxHash64Builder

Source/Runtime/Core/Public/Hash/xxhash.h, строка 209 · prototype

```
FXxHash64Builder::FXxHash64Builder(const FXxHash64Builder &)
```

Явное объявление · строки 209–209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1216213"></a>

## FXxHash64Builder::operator =

Source/Runtime/Core/Public/Hash/xxhash.h, строка 210 · prototype

```
FXxHash64Builder & FXxHash64Builder::operator =(const FXxHash64Builder &)
```

Явное объявление · строки 210–210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216214"></a>

## FXxHash64Builder::Reset

Source/Runtime/Core/Public/Hash/xxhash.h, строка 212 · prototype

```
void FXxHash64Builder::Reset()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194008)

<a id="sym-1216215"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 214 · prototype

```
void FXxHash64Builder::Update(FMemoryView View)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194009)

<a id="sym-1216216"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 215 · prototype

```
void FXxHash64Builder::Update(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194010)

<a id="sym-1216217"></a>

## FXxHash64Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 216 · prototype

```
void FXxHash64Builder::Update(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194011)

<a id="sym-1216218"></a>

## FXxHash64Builder::Finalize

Source/Runtime/Core/Public/Hash/xxhash.h, строка 218 · prototype

```
FXxHash64 FXxHash64Builder::Finalize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194012)

<a id="sym-1216219"></a>

## FXxHash128Builder::FXxHash128Builder

Source/Runtime/Core/Public/Hash/xxhash.h, строка 228 · function

```
FXxHash128Builder::FXxHash128Builder()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 228–228

```
228 Вызывает Reset()
```

<a id="sym-1216220"></a>

## FXxHash128Builder::FXxHash128Builder

Source/Runtime/Core/Public/Hash/xxhash.h, строка 230 · prototype

```
FXxHash128Builder::FXxHash128Builder(const FXxHash128Builder &)
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1216221"></a>

## FXxHash128Builder::operator =

Source/Runtime/Core/Public/Hash/xxhash.h, строка 231 · prototype

```
FXxHash128Builder & FXxHash128Builder::operator =(const FXxHash128Builder &)
```

Явное объявление · строки 231–231

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216222"></a>

## FXxHash128Builder::Reset

Source/Runtime/Core/Public/Hash/xxhash.h, строка 233 · prototype

```
void FXxHash128Builder::Reset()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194013)

<a id="sym-1216223"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 235 · prototype

```
void FXxHash128Builder::Update(FMemoryView View)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194014)

<a id="sym-1216224"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 236 · prototype

```
void FXxHash128Builder::Update(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194015)

<a id="sym-1216225"></a>

## FXxHash128Builder::Update

Source/Runtime/Core/Public/Hash/xxhash.h, строка 237 · prototype

```
void FXxHash128Builder::Update(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194016)

<a id="sym-1216226"></a>

## FXxHash128Builder::Finalize

Source/Runtime/Core/Public/Hash/xxhash.h, строка 239 · prototype

```
FXxHash128 FXxHash128Builder::Finalize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194017)

<a id="sym-1216227"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 21 · prototype

```
FIoBuffer::FIoBuffer()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194028)

<a id="sym-1216228"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 22 · prototype

```
FIoBuffer::FIoBuffer(uint64 InSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194029)

<a id="sym-1216229"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 23 · prototype

```
FIoBuffer::FIoBuffer(const void * Data,uint64 InSize,const FIoBuffer & OuterBuffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194030)

<a id="sym-1216230"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 24 · prototype

```
FIoBuffer::FIoBuffer(FMemoryView Memory,const FIoBuffer & OuterBuffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194031)

<a id="sym-1216231"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 26 · prototype

```
FIoBuffer::FIoBuffer(EAssumeOwnershipTag,const void * Data,uint64 InSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216232"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 27 · prototype

```
FIoBuffer::FIoBuffer(EAssumeOwnershipTag,FMemoryView Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216233"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 28 · prototype

```
FIoBuffer::FIoBuffer(ECloneTag,const void * Data,uint64 InSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216234"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 29 · prototype

```
FIoBuffer::FIoBuffer(ECloneTag,FMemoryView Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216235"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 30 · prototype

```
FIoBuffer::FIoBuffer(EWrapTag,const void * Data,uint64 InSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216236"></a>

## FIoBuffer::FIoBuffer

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 31 · prototype

```
FIoBuffer::FIoBuffer(EWrapTag,FMemoryView Memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216237"></a>

## FIoBuffer::Data

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 36 · function

```
const uint8 * FIoBuffer::Data() const
```

Возвращает результат CorePtr->Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает CorePtr->Data()
```

<a id="sym-1216238"></a>

## FIoBuffer::Data

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 37 · function

```
uint8 * FIoBuffer::Data()
```

Возвращает результат CorePtr->Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает CorePtr->Data()
```

<a id="sym-1216239"></a>

## FIoBuffer::GetData

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 38 · function

```
const uint8 * FIoBuffer::GetData() const
```

Возвращает результат CorePtr->Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает CorePtr->Data()
```

<a id="sym-1216240"></a>

## FIoBuffer::GetData

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 39 · function

```
uint8 * FIoBuffer::GetData()
```

Возвращает результат CorePtr->Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает CorePtr->Data()
```

<a id="sym-1216241"></a>

## FIoBuffer::DataSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 40 · function

```
uint64 FIoBuffer::DataSize() const
```

Возвращает результат CorePtr->DataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает CorePtr->DataSize()
```

<a id="sym-1216242"></a>

## FIoBuffer::GetSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 41 · function

```
uint64 FIoBuffer::GetSize() const
```

Возвращает результат CorePtr->DataSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает CorePtr->DataSize()
```

<a id="sym-1216243"></a>

## FIoBuffer::GetView

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 43 · function

```
FMemoryView FIoBuffer::GetView() const
```

AST · строки 43–43

```
43 Возвращает MakeMemoryView(CorePtr->Data(), CorePtr->DataSize())
```

<a id="sym-1216244"></a>

## FIoBuffer::GetMutableView

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 44 · function

```
FMutableMemoryView FIoBuffer::GetMutableView()
```

AST · строки 44–44

```
44 Возвращает MakeMemoryView(CorePtr->Data(), CorePtr->DataSize())
```

<a id="sym-1216245"></a>

## FIoBuffer::SetSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 46 · function

```
void FIoBuffer::SetSize(uint64 InSize)
```

Возвращает результат CorePtr->SetSize с аргументами InSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает CorePtr->SetSize(InSize)
```

<a id="sym-1216246"></a>

## FIoBuffer::IsMemoryOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 48 · function

```
bool FIoBuffer::IsMemoryOwned() const
```

Возвращает результат CorePtr->IsMemoryOwned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает CorePtr->IsMemoryOwned()
```

<a id="sym-1216247"></a>

## FIoBuffer::EnsureOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 50 · function

```
void FIoBuffer::EnsureOwned() const
```

AST · строки 50–50

```
50 Если (!CorePtr->IsMemoryOwned())
50   Вызывает MakeOwned()
```

<a id="sym-1216248"></a>

## FIoBuffer::operator !=

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 52 · function

```
bool FIoBuffer::operator !=(const FIoBuffer & Rhs) const
```

AST · строки 52–52

```
52 Возвращает DataSize() != Rhs.DataSize() || FMemory::Memcmp(GetData(), Rhs.GetData(), DataSize()) != 0
```

<a id="sym-1216249"></a>

## FIoBuffer::MakeOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 54 · prototype

```
void FIoBuffer::MakeOwned() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194038)

<a id="sym-1216250"></a>

## FIoBuffer::Release

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 67 · prototype

```
TIoStatusOr<uint8 * > FIoBuffer::Release()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194039)

Комментарий исходника

```
Relinquishes control of the internal buffer to the caller and removes it from the FIoBuffer.
This allows the caller to assume ownership of the internal data and prevent it from being deleted along with 
the FIoBuffer.

NOTE: It is only valid to call this if the FIoBuffer currently owns the internal memory allocation, as the 
point of the call is to take ownership of it. If the FIoBuffer is only wrapping the allocation then it will
return a failed FIoStatus instead.

@return A status wrapper around the memory pointer. Even if the status is valid the pointer might still be null.
```

<a id="sym-1216251"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 76 · prototype

```
FIoBuffer::BufCore::BufCore()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194018)

<a id="sym-1216252"></a>

## FIoBuffer::BufCore::~BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 77 · prototype

```
FIoBuffer::BufCore::~BufCore()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194019)

<a id="sym-1216253"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 79 · prototype

```
FIoBuffer::BufCore::BufCore(uint64 InSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194022)

<a id="sym-1216254"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 80 · prototype

```
FIoBuffer::BufCore::BufCore(const uint8 * InData,uint64 InSize,bool InOwnsMemory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194020)

<a id="sym-1216255"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 81 · prototype

```
FIoBuffer::BufCore::BufCore(const uint8 * InData,uint64 InSize,const BufCore * InOuter)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194021)

<a id="sym-1216256"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 82 · prototype

```
FIoBuffer::BufCore::BufCore(ECloneTag,uint8 * InData,uint64 InSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194023)

<a id="sym-1216257"></a>

## FIoBuffer::BufCore::BufCore

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 84 · prototype

```
FIoBuffer::BufCore::BufCore(const BufCore & Rhs)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1216258"></a>

## FIoBuffer::BufCore::operator =

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 86 · prototype

```
BufCore & FIoBuffer::BufCore::operator =(const BufCore & Rhs)
```

Явное объявление · строки 86–86

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216259"></a>

## FIoBuffer::BufCore::Data

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 88 · function

```
uint8 * FIoBuffer::BufCore::Data()
```

AST · строки 88–88

```
88 Возвращает DataPtr
```

<a id="sym-1216260"></a>

## FIoBuffer::BufCore::DataSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 89 · function

```
uint64 FIoBuffer::BufCore::DataSize() const
```

AST · строки 89–89

```
89 Возвращает DataSizeLow | (uint64(DataSizeHigh) << 32)
```

<a id="sym-1216261"></a>

## FIoBuffer::BufCore::SetDataAndSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 93 · prototype

```
void FIoBuffer::BufCore::SetDataAndSize(const uint8 * InData,uint64 InSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194024)

<a id="sym-1216262"></a>

## FIoBuffer::BufCore::SetSize

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 94 · prototype

```
void FIoBuffer::BufCore::SetSize(uint64 InSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194025)

<a id="sym-1216263"></a>

## FIoBuffer::BufCore::MakeOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 96 · prototype

```
void FIoBuffer::BufCore::MakeOwned()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194026)

<a id="sym-1216264"></a>

## FIoBuffer::BufCore::ReleaseMemory

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 98 · prototype

```
TIoStatusOr<uint8 * > FIoBuffer::BufCore::ReleaseMemory()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194027)

<a id="sym-1216265"></a>

## FIoBuffer::BufCore::SetIsOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 100 · function

```
void FIoBuffer::BufCore::SetIsOwned(bool InOwnsMemory)
```

AST · строки 100–110

```
102 Если (InOwnsMemory)
104   Обновляет Flags операцией |= с OwnsMemory
106 Иначе
108   Обновляет Flags операцией &= с ~OwnsMemory
```

<a id="sym-1216266"></a>

## FIoBuffer::BufCore::AddRef

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 112 · function

```
uint32 FIoBuffer::BufCore::AddRef() const
```

AST · строки 112–115

```
114 Возвращает uint32(NumRefs.fetch_add(1, std::memory_order_seq_cst) + 1)
```

<a id="sym-1216267"></a>

## FIoBuffer::BufCore::Release

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 117 · function

```
uint32 FIoBuffer::BufCore::Release() const
```

AST · строки 117–129

```
119 Объявляет — const int32 Refs = NumRefs.fetch_sub(1, std::memory_order_seq_cst);
120 Ветка препроцессора — #if DO_CHECK
121   Вызывает check(Refs > 0)
123 Если (Refs == 1)
125   Операция — delete this
128 Возвращает uint32(Refs)
```

<a id="sym-1216268"></a>

## FIoBuffer::BufCore::GetRefCount

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 131 · function

```
uint32 FIoBuffer::BufCore::GetRefCount() const
```

AST · строки 131–134

```
133 Возвращает uint32(NumRefs.load(std::memory_order_relaxed))
```

<a id="sym-1216269"></a>

## FIoBuffer::BufCore::IsMemoryOwned

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 136 · function

```
bool FIoBuffer::BufCore::IsMemoryOwned() const
```

AST · строки 136–136

```
136 Возвращает Flags & OwnsMemory
```

<a id="sym-1216270"></a>

## FIoBuffer::BufCore::EnsureDataIsResident

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 161 · function

```
void FIoBuffer::BufCore::EnsureDataIsResident()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1216271"></a>

## FIoBuffer::BufCore::ClearFlags

Source/Runtime/Core/Public/IO/IoBuffer.h, строка 163 · function

```
void FIoBuffer::BufCore::ClearFlags()
```

Выполняет присваивание Flags из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 163–166

```
165 Записывает в Flags значение 0
```

<a id="sym-1216272"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(EIoDecodeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1216273"></a>

## FIoChunkEncoding::FHeader::IsValid

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 97 · prototype

```
bool FIoChunkEncoding::FHeader::IsValid() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194040)

<a id="sym-1216274"></a>

## FIoChunkEncoding::FHeader::GetBlockSize

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 98 · prototype

```
uint32 FIoChunkEncoding::FHeader::GetBlockSize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194041)

<a id="sym-1216275"></a>

## FIoChunkEncoding::FHeader::GetBlockCount

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 99 · prototype

```
uint32 FIoChunkEncoding::FHeader::GetBlockCount() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194042)

<a id="sym-1216276"></a>

## FIoChunkEncoding::FHeader::GetBlocks

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 100 · prototype

```
TConstArrayView<uint32> FIoChunkEncoding::FHeader::GetBlocks() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194043)

<a id="sym-1216277"></a>

## FIoChunkEncoding::FHeader::GetTotalHeaderSize

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 101 · prototype

```
uint64 FIoChunkEncoding::FHeader::GetTotalHeaderSize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194044)

<a id="sym-1216278"></a>

## FIoChunkEncoding::FHeader::Decode

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 103 · prototype

```
const FHeader * FIoChunkEncoding::FHeader::Decode(FMemoryView HeaderData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216279"></a>

## FIoChunkEncoding::Encode

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 108 · prototype

```
bool FIoChunkEncoding::Encode(const FIoChunkEncodingParams & Params,FMemoryView RawData,FIoBuffer & OutEncodedData)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194046)

<a id="sym-1216280"></a>

## FIoChunkEncoding::Encode

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 109 · prototype

```
bool FIoChunkEncoding::Encode(const FIoChunkEncodingParams & Params,FMemoryView RawData,FIoBuffer & OutHeader,FIoBuffer & OutEncodedBlocks)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194047)

<a id="sym-1216281"></a>

## FIoChunkEncoding::Decode

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 110 · prototype

```
bool FIoChunkEncoding::Decode(const FIoChunkDecodingParams & Params,FMemoryView EncodedBlocks,FMutableMemoryView OutRawData,EIoDecodeFlags Flags=EIoDecodeFlags::None)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194050)

<a id="sym-1216282"></a>

## FIoChunkEncoding::Decode

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 111 · prototype

```
bool FIoChunkEncoding::Decode(FMemoryView EncodedData,FName CompressionFormat,FMemoryView EncryptionKey,FMutableMemoryView OutRawData,uint64 Offset=0)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194049)

<a id="sym-1216283"></a>

## FIoChunkEncoding::DecodeBlock

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 124 · prototype

```
FIoChunkBlockDecodeResult FIoChunkEncoding::DecodeBlock(const FIoChunkBlockDecodingParams Params,FMutableMemoryView EncodedBlock,FMutableMemoryView OutDecodedBlock)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194051)

Комментарий исходника

```
Decode a single I/O store chunk block.

@param Params			Controls whether this function:
							- computes and verifys the block signature using the provided block hash
							- decrypts the block using the provided encryption key
							- decompress the source buffer to the destinatino buffer
@param EncodedBlock		Memory view of the encoded source buffer. Assumes the underlying size is aligned to AES block size.
@param OutDecodedBlock	Memory view of the destination buffer.

@note This function does not copy the bytes from the encoded block unless it is compressed.
```

<a id="sym-1216284"></a>

## FIoChunkEncoding::GetChunkRange

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 126 · prototype

```
TIoStatusOr<FIoOffsetAndLength> FIoChunkEncoding::GetChunkRange(uint64 TotalRawSize,uint32 RawBlockSize,TConstArrayView<uint32> EncodedBlockSize,uint64 RawOffset,uint64 RawSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194052)

<a id="sym-1216285"></a>

## FIoChunkEncoding::GetChunkRange

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 127 · prototype

```
TIoStatusOr<FIoOffsetAndLength> FIoChunkEncoding::GetChunkRange(const FIoChunkDecodingParams & Params,uint64 RawSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194053)

<a id="sym-1216286"></a>

## FIoChunkEncoding::GetTotalEncodedSize

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 128 · prototype

```
uint64 FIoChunkEncoding::GetTotalEncodedSize(TConstArrayView<uint32> EncodedBlockSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194054)

<a id="sym-1216287"></a>

## FIoChunkEncoding::HashBlock

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 129 · prototype

```
FIoBlockHash FIoChunkEncoding::HashBlock(FMemoryView Block)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194055)

<a id="sym-1216288"></a>

## FIoChunkBlockDecodeRequest::IsValid

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 140 · function

```
bool FIoChunkBlockDecodeRequest::IsValid() const
```

Возвращает результат OnDecoded.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает OnDecoded.IsSet()
```

<a id="sym-1216289"></a>

## IIoChunkBlockDecoder::~IIoChunkBlockDecoder

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 152 · prototype

```
IIoChunkBlockDecoder::~IIoChunkBlockDecoder()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216290"></a>

## IIoChunkBlockDecoder::Enqueue

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 153 · prototype

```
void IIoChunkBlockDecoder::Enqueue(FIoChunkBlockDecodeRequest && DecodeRequest)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216291"></a>

## FIoChunkBlockDecoder::Set

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 160 · prototype

```
void FIoChunkBlockDecoder::Set(IIoChunkBlockDecoder & Instance)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194056)

<a id="sym-1216292"></a>

## FIoChunkBlockDecoder::Get

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 161 · prototype

```
IIoChunkBlockDecoder & FIoChunkBlockDecoder::Get()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194057)

<a id="sym-1216293"></a>

## FIoChunkBlockDecoder::Release

Source/Runtime/Core/Public/IO/IoChunkEncoding.h, строка 162 · prototype

```
void FIoChunkBlockDecoder::Release()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194058)

<a id="sym-1216294"></a>

## LexToString

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 46 · prototype

```
FString LexToString(const EIoChunkType Type)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194059)

<a id="sym-1216295"></a>

## IsBulkDataType

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 48 · function

```
bool IsBulkDataType(const EIoChunkType Type)
```

AST · строки 48–58

```
50 Если (Type == EIoChunkType::BulkData || Type == EIoChunkType::OptionalBulkData || Type == EIoChunkType::MemoryMappedBulkData)
52   Возвращает true
54 Иначе
56   Возвращает false
```

<a id="sym-1216296"></a>

## GetTypeHash

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 68 · function

```
uint32 GetTypeHash(FIoChunkId InId)
```

AST · строки 68–76

```
70 Объявляет — uint32 Hash = 5381;
71 Цикл — for (int i = 0; i < sizeof Id; ++i)
73   Записывает в Hash значение Hash * 33 + InId.Id[i]
75 Возвращает Hash
```

<a id="sym-1216297"></a>

## operator <<

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 83 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FIoChunkId & ChunkId)
```

Границы Ctags · строки 83–87

```
85 Вызывает UE::String::BytesToHexLower(ChunkId.Id, Builder)
86 Возвращает Builder
```

<a id="sym-1216298"></a>

## FIoChunkId::ToString

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 89 · prototype

```
void FIoChunkId::ToString(FString & Output) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194061)

<a id="sym-1216299"></a>

## FIoChunkId::operator ==

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 92 · function

```
bool FIoChunkId::operator ==(const FIoChunkId & Rhs) const
```

AST · строки 92–95

```
94 Возвращает 0 == FMemory::Memcmp(Id, Rhs.Id, sizeof Id)
```

<a id="sym-1216300"></a>

## FIoChunkId::operator !=

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 97 · function

```
bool FIoChunkId::operator !=(const FIoChunkId & Rhs) const
```

AST · строки 97–100

```
99 Возвращает !(*this == Rhs)
```

<a id="sym-1216301"></a>

## FIoChunkId::operator <

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 102 · function

```
bool FIoChunkId::operator <(const FIoChunkId & Rhs) const
```

AST · строки 102–105

```
104 Возвращает FMemory::Memcmp(Id, Rhs.Id, sizeof Id) < 0
```

<a id="sym-1216302"></a>

## FIoChunkId::operator >

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 107 · function

```
bool FIoChunkId::operator >(const FIoChunkId & Rhs) const
```

AST · строки 107–110

```
109 Возвращает FMemory::Memcmp(Id, Rhs.Id, sizeof Id) > 0
```

<a id="sym-1216303"></a>

## FIoChunkId::Set

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 112 · function

```
void FIoChunkId::Set(const void * InIdPtr,SIZE_T InSize)
```

AST · строки 112–116

```
114 Вызывает check(InSize == sizeof Id)
115 Вызывает FMemory::Memcpy(Id, InIdPtr, sizeof Id)
```

<a id="sym-1216304"></a>

## FIoChunkId::Set

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 118 · function

```
void FIoChunkId::Set(FMemoryView InView)
```

AST · строки 118–122

```
120 Вызывает check(InView.GetSize() == sizeof Id)
121 Вызывает FMemory::Memcpy(Id, InView.GetData(), sizeof Id)
```

<a id="sym-1216305"></a>

## FIoChunkId::IsValid

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 124 · function

```
bool FIoChunkId::IsValid() const
```

AST · строки 124–127

```
126 Возвращает *this != InvalidChunkId
```

<a id="sym-1216306"></a>

## FIoChunkId::GetData

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 129 · function

```
const uint8 * FIoChunkId::GetData() const
```

AST · строки 129–129

```
129 Возвращает Id
```

<a id="sym-1216307"></a>

## FIoChunkId::GetSize

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 130 · function

```
uint32 FIoChunkId::GetSize() const
```

AST · строки 130–130

```
130 Возвращает sizeof Id
```

<a id="sym-1216308"></a>

## FIoChunkId::GetChunkType

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 132 · function

```
EIoChunkType FIoChunkId::GetChunkType() const
```

AST · строки 132–135

```
134 Возвращает static_cast<EIoChunkType>(Id[11])
```

<a id="sym-1216309"></a>

## FIoChunkId::FromHex

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 143 · prototype

```
FIoChunkId FIoChunkId::FromHex(FStringView Hex)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194062)

Комментарий исходника

```
Creates an I/O chunk ID from a 24 character long hexadecimal string.
@return The corresponding I/O chunk ID or an invalid ID if the input string is not in the correct format.
```

<a id="sym-1216310"></a>

## FIoChunkId::CreateEmptyId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 146 · function

```
FIoChunkId FIoChunkId::CreateEmptyId()
```

AST · строки 146–153

```
148 Объявляет — FIoChunkId ChunkId;
149 Объявляет — uint8 Data[12] = { 0 };
150 Вызывает ChunkId.Set(Data, sizeof Data)
152 Возвращает ChunkId
```

<a id="sym-1216311"></a>

## CreateIoChunkId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 160 · function

```
FIoChunkId CreateIoChunkId(uint64 ChunkId,uint16 ChunkIndex,EIoChunkType IoChunkType)
```

AST · строки 160–175

```
162 Вызывает checkSlow(IoChunkType != EIoChunkType::ExternalFile)
163 Вызывает checkfSlow(IsBulkDataType(IoChunkType) == false, TEXT("Bulkdata types should call CreateBulkDataIoChunkId instead"))
165 Объявляет — uint8 Data[12] = {0};
167 Записывает в *reinterpret_cast<uint64*>(&Data[0]) значение ChunkId
168 Записывает в *reinterpret_cast<uint16*>(&Data[8]) значение NETWORK_ORDER16(ChunkIndex)
169 Записывает в *reinterpret_cast<uint8*>(&Data[11]) значение static_cast<uint8>(IoChunkType)
171 Объявляет — FIoChunkId IoChunkId;
172 Вызывает IoChunkId.Set(Data, 12)
174 Возвращает IoChunkId
```

<a id="sym-1216312"></a>

## CreateBulkDataIoChunkId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 189 · function

```
FIoChunkId CreateBulkDataIoChunkId(uint64 ChunkId,uint16 ChunkIndex,uint8 ChunkGroup,EIoChunkType IoChunkType)
```

AST · строки 189–205

```
191 Вызывает checkSlow(IoChunkType != EIoChunkType::ExternalFile)
192 Вызывает checkfSlow(IsBulkDataType(IoChunkType), TEXT("CreateBulkDataIoChunkId is only intended for bulkdata types"))
194 Объявляет — uint8 Data[12] = { 0 };
196 Записывает в *reinterpret_cast<uint64*>(&Data[0]) значение ChunkId
197 Записывает в *reinterpret_cast<uint16*>(&Data[8]) значение NETWORK_ORDER16(ChunkIndex)
198 Записывает в *reinterpret_cast<uint8*>(&Data[10]) значение ChunkGroup
199 Записывает в *reinterpret_cast<uint8*>(&Data[11]) значение static_cast<uint8>(IoChunkType)
201 Объявляет — FIoChunkId IoChunkId;
202 Вызывает IoChunkId.Set(Data, 12)
204 Возвращает IoChunkId
```

<a id="sym-1216313"></a>

## CreatePackageDataChunkId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 208 · prototype

```
FIoChunkId CreatePackageDataChunkId(const FPackageId & PackageId)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194066)

Комментарий исходника

```
Returns a package data I/O chunk ID for the specified package ID.
```

<a id="sym-1216314"></a>

## CreateExternalFileChunkId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 211 · prototype

```
FIoChunkId CreateExternalFileChunkId(const FStringView Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194067)

Комментарий исходника

```
Returns a file data I/O chunk ID for the specified filename.
```

<a id="sym-1216315"></a>

## CreateContainerHeaderChunkId

Source/Runtime/Core/Public/IO/IoChunkId.h, строка 214 · prototype

```
FIoChunkId CreateContainerHeaderChunkId(const FIoContainerId & ContainerId)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194068)

Комментарий исходника

```
Returns a container header I/O chunk ID.
```

<a id="sym-1216316"></a>

## TFilePackageStoreEntryCArrayView::Num

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 25 · function

```
uint32 TFilePackageStoreEntryCArrayView::Num() const
```

AST · строки 25–25

```
25 Возвращает ArrayNum
```

<a id="sym-1216317"></a>

## TFilePackageStoreEntryCArrayView::Data

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 27 · function

```
const T * TFilePackageStoreEntryCArrayView::Data() const
```

AST · строки 27–27

```
27 Возвращает (T*)((char*)this + OffsetToDataFromThis)
```

<a id="sym-1216318"></a>

## TFilePackageStoreEntryCArrayView::Data

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 28 · function

```
T * TFilePackageStoreEntryCArrayView::Data()
```

AST · строки 28–28

```
28 Возвращает (T*)((char*)this + OffsetToDataFromThis)
```

<a id="sym-1216319"></a>

## TFilePackageStoreEntryCArrayView::begin

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 30 · function

```
const T * TFilePackageStoreEntryCArrayView::begin() const
```

Возвращает результат Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает Data()
```

<a id="sym-1216320"></a>

## TFilePackageStoreEntryCArrayView::begin

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 31 · function

```
T * TFilePackageStoreEntryCArrayView::begin()
```

Возвращает результат Data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает Data()
```

<a id="sym-1216321"></a>

## TFilePackageStoreEntryCArrayView::end

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 33 · function

```
const T * TFilePackageStoreEntryCArrayView::end() const
```

AST · строки 33–33

```
33 Возвращает Data() + ArrayNum
```

<a id="sym-1216322"></a>

## TFilePackageStoreEntryCArrayView::end

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 34 · function

```
T * TFilePackageStoreEntryCArrayView::end()
```

AST · строки 34–34

```
34 Возвращает Data() + ArrayNum
```

<a id="sym-1216323"></a>

## TFilePackageStoreEntryCArrayView::operator []

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 36 · function

```
const T & TFilePackageStoreEntryCArrayView::operator [](uint32 Index) const
```

Границы Ctags · строки 36–36

```
36 Возвращает Data()[Index]
```

<a id="sym-1216324"></a>

## TFilePackageStoreEntryCArrayView::operator []

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 37 · function

```
T & TFilePackageStoreEntryCArrayView::operator [](uint32 Index)
```

Границы Ctags · строки 37–37

```
37 Возвращает Data()[Index]
```

<a id="sym-1216325"></a>

## FIoContainerHeaderSoftPackageReferences::Empty

Source/Runtime/Core/Public/IO/IoContainerHeader.h, строка 73 · prototype

```
void FIoContainerHeaderSoftPackageReferences::Empty()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194071)

<a id="sym-1216326"></a>

## FIoContainerId::FIoContainerId

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 20 · prototype

```
FIoContainerId::FIoContainerId()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216327"></a>

## FIoContainerId::FIoContainerId

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 21 · prototype

```
FIoContainerId::FIoContainerId(const FIoContainerId & Other)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216328"></a>

## FIoContainerId::FIoContainerId

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 22 · prototype

```
FIoContainerId::FIoContainerId(FIoContainerId && Other)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216329"></a>

## FIoContainerId::operator =

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 23 · prototype

```
FIoContainerId & FIoContainerId::operator =(const FIoContainerId & Other)
```

Явное объявление · строки 23–23

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1216330"></a>

## FIoContainerId::FromName

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 25 · prototype

```
FIoContainerId FIoContainerId::FromName(const FName & Name)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194075)

<a id="sym-1216331"></a>

## FIoContainerId::Value

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 27 · function

```
uint64 FIoContainerId::Value() const
```

AST · строки 27–30

```
29 Возвращает Id
```

<a id="sym-1216332"></a>

## FIoContainerId::IsValid

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 32 · function

```
bool FIoContainerId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда InvalidId.

AST · строки 32–35

```
34 Возвращает Id != InvalidId
```

<a id="sym-1216333"></a>

## FIoContainerId::operator <

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 37 · function

```
bool FIoContainerId::operator <(FIoContainerId Other) const
```

Результат определяет оператор < для левого операнда Id и правого операнда Other.Id.

AST · строки 37–40

```
39 Возвращает Id < Other.Id
```

<a id="sym-1216334"></a>

## FIoContainerId::operator ==

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 42 · function

```
bool FIoContainerId::operator ==(FIoContainerId Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 42–45

```
44 Возвращает Id == Other.Id
```

<a id="sym-1216335"></a>

## FIoContainerId::operator !=

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 47 · function

```
bool FIoContainerId::operator !=(FIoContainerId Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 47–50

```
49 Возвращает Id != Other.Id
```

<a id="sym-1216336"></a>

## GetTypeHash

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 52 · function

```
uint32 GetTypeHash(const FIoContainerId & In)
```

Возвращает результат uint32 с аргументами In.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает uint32(In.Id)
```

<a id="sym-1216337"></a>

## FIoContainerId::FIoContainerId

Source/Runtime/Core/Public/IO/IoContainerId.h, строка 68 · function

```
FIoContainerId::FIoContainerId(const uint64 InId)
```

AST · строки 68–69

```
69 Инициализирует — : Id(InId)
69 Пустое тело функции.
```

<a id="sym-1216338"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 70 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIoDispatcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1216339"></a>

## FIoStoreEnvironment::FIoStoreEnvironment

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 78 · prototype

```
FIoStoreEnvironment::FIoStoreEnvironment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1216340"></a>

## FIoStoreEnvironment::~FIoStoreEnvironment

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 79 · prototype

```
FIoStoreEnvironment::~FIoStoreEnvironment()
```

Реализация для этой записи пока не установлена.

<a id="sym-1216341"></a>

## FIoStoreEnvironment::InitializeFileEnvironment

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 81 · prototype

```
void FIoStoreEnvironment::InitializeFileEnvironment(FStringView InPath,int32 InOrder=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216342"></a>

## FIoStoreEnvironment::GetPath

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 83 · function

```
const FString & FIoStoreEnvironment::GetPath() const
```

Границы Ctags · строки 83–83

```
83 Возвращает Path
```

<a id="sym-1216343"></a>

## FIoStoreEnvironment::GetOrder

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 84 · function

```
int32 FIoStoreEnvironment::GetOrder() const
```

AST · строки 84–84

```
84 Возвращает Order
```

<a id="sym-1216344"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 100 · prototype

```
ENUM_CLASS_FLAGS(EIoReadOptionsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1216345"></a>

## FIoReadOptions::FIoReadOptions

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 106 · prototype

```
FIoReadOptions::FIoReadOptions()
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216346"></a>

## FIoReadOptions::FIoReadOptions

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 108 · function

```
FIoReadOptions::FIoReadOptions(uint64 InOffset,uint64 InSize)
```

AST · строки 108–111

```
109 Инициализирует — : RequestedOffset(InOffset) , RequestedSize(InSize)
111 Пустое тело функции.
```

<a id="sym-1216347"></a>

## FIoReadOptions::FIoReadOptions

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 113 · function

```
FIoReadOptions::FIoReadOptions(uint64 InOffset,uint64 InSize,void * InTargetVa)
```

AST · строки 113–117

```
114 Инициализирует — : RequestedOffset(InOffset) , RequestedSize(InSize) , TargetVa(InTargetVa)
117 Пустое тело функции.
```

<a id="sym-1216348"></a>

## FIoReadOptions::FIoReadOptions

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 119 · function

```
FIoReadOptions::FIoReadOptions(uint64 InOffset,uint64 InSize,void * InTargetVa,EIoReadOptionsFlags InFlags)
```

AST · строки 119–124

```
120 Инициализирует — : RequestedOffset(InOffset) , RequestedSize(InSize) , TargetVa(InTargetVa) , Flags(InFlags)
124 Пустое тело функции.
```

<a id="sym-1216349"></a>

## FIoReadOptions::~FIoReadOptions

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 126 · prototype

```
FIoReadOptions::~FIoReadOptions()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216350"></a>

## FIoReadOptions::SetRange

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 129 · function

```
void FIoReadOptions::SetRange(uint64 Offset,uint64 Size)
```

AST · строки 129–133

```
131 Записывает в RequestedOffset значение Offset
132 Записывает в RequestedSize значение Size
```

<a id="sym-1216351"></a>

## FIoReadOptions::SetTargetVa

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 136 · function

```
void FIoReadOptions::SetTargetVa(void * InTargetVa)
```

Выполняет присваивание TargetVa из InTargetVa. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в TargetVa значение InTargetVa
```

<a id="sym-1216352"></a>

## FIoReadOptions::SetFlags

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 142 · function

```
void FIoReadOptions::SetFlags(EIoReadOptionsFlags InValue)
```

Выполняет присваивание Flags из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 142–145

```
144 Записывает в Flags значение InValue
```

<a id="sym-1216353"></a>

## FIoReadOptions::GetOffset

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 148 · function

```
uint64 FIoReadOptions::GetOffset() const
```

AST · строки 148–151

```
150 Возвращает RequestedOffset
```

<a id="sym-1216354"></a>

## FIoReadOptions::GetSize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 154 · function

```
uint64 FIoReadOptions::GetSize() const
```

AST · строки 154–157

```
156 Возвращает RequestedSize
```

<a id="sym-1216355"></a>

## FIoReadOptions::GetTargetVa

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 160 · function

```
void * FIoReadOptions::GetTargetVa() const
```

AST · строки 160–163

```
162 Возвращает TargetVa
```

<a id="sym-1216356"></a>

## FIoReadOptions::GetFlags

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 166 · function

```
EIoReadOptionsFlags FIoReadOptions::GetFlags() const
```

AST · строки 166–169

```
168 Возвращает Flags
```

<a id="sym-1216357"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 182 · prototype

```
FIoRequest::FIoRequest()
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216358"></a>

## FIoRequest::~FIoRequest

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 183 · prototype

```
FIoRequest::~FIoRequest()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194251)

<a id="sym-1216359"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 185 · prototype

```
FIoRequest::FIoRequest(const FIoRequest & Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194247)

<a id="sym-1216360"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 186 · prototype

```
FIoRequest::FIoRequest(FIoRequest && Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194248)

<a id="sym-1216361"></a>

## FIoRequest::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 187 · prototype

```
FIoRequest & FIoRequest::operator =(const FIoRequest & Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194249)

<a id="sym-1216362"></a>

## FIoRequest::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 188 · prototype

```
FIoRequest & FIoRequest::operator =(FIoRequest && Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194250)

<a id="sym-1216363"></a>

## FIoRequest::Status

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 189 · prototype

```
FIoStatus FIoRequest::Status() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194252)

<a id="sym-1216364"></a>

## FIoRequest::GetResult

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 190 · prototype

```
const FIoBuffer * FIoRequest::GetResult() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194253)

<a id="sym-1216365"></a>

## FIoRequest::GetResultOrDie

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 191 · prototype

```
const FIoBuffer & FIoRequest::GetResultOrDie() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194254)

<a id="sym-1216366"></a>

## FIoRequest::Cancel

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 192 · prototype

```
void FIoRequest::Cancel()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194255)

<a id="sym-1216367"></a>

## FIoRequest::UpdatePriority

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 193 · prototype

```
void FIoRequest::UpdatePriority(int32 NewPriority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194256)

<a id="sym-1216368"></a>

## FIoRequest::Release

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 194 · prototype

```
void FIoRequest::Release()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194257)

<a id="sym-1216369"></a>

## FIoRequest::FIoRequest

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 199 · prototype

```
FIoRequest::FIoRequest(FIoRequestImpl * InImpl)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194246)

<a id="sym-1216370"></a>

## ConvertToIoDispatcherPriority

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 210 · function

```
int32 ConvertToIoDispatcherPriority(EAsyncIOPriorityAndFlags AIOP)
```

AST · строки 210–222

```
212 Объявляет — int32 AIOPriorityToIoDispatcherPriorityMap[] = { IoDispatcherPriority_Min, IoDispatcherPriority_Low, IoDispatcherPriority_Medium - 1, IoDispatcherPriority_Medium, IoDispatcherPriority_High, IoDispatcherPriority_Max };
220 Операция — static_assert(AIOP_NUM == UE_ARRAY_COUNT(AIOPriorityToIoDispatcherPriorityMap), "IoDispatcher and AIO priorities mismatch");
221 Возвращает AIOPriorityToIoDispatcherPriorityMap[AIOP & AIOP_PRIORITY_MASK]
```

<a id="sym-1216371"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 232 · prototype

```
FIoBatch::FIoBatch()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194233)

<a id="sym-1216372"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 233 · prototype

```
FIoBatch::FIoBatch(FIoBatch && Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194234)

<a id="sym-1216373"></a>

## FIoBatch::~FIoBatch

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 234 · prototype

```
FIoBatch::~FIoBatch()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194235)

<a id="sym-1216374"></a>

## FIoBatch::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 235 · prototype

```
FIoBatch & FIoBatch::operator =(FIoBatch && Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194236)

<a id="sym-1216375"></a>

## FIoBatch::Read

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 236 · prototype

```
FIoRequest FIoBatch::Read(const FIoChunkId & Chunk,FIoReadOptions Options,int32 Priority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194238)

<a id="sym-1216376"></a>

## FIoBatch::ReadWithCallback

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 237 · prototype

```
FIoRequest FIoBatch::ReadWithCallback(const FIoChunkId & ChunkId,const FIoReadOptions & Options,int32 Priority,FIoReadCallback && Callback)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194239)

<a id="sym-1216377"></a>

## FIoBatch::Issue

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 239 · prototype

```
void FIoBatch::Issue()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194240)

<a id="sym-1216378"></a>

## FIoBatch::IssueWithCallback

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 240 · prototype

```
void FIoBatch::IssueWithCallback(TFunction<void ()> && Callback)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194241)

<a id="sym-1216379"></a>

## FIoBatch::IssueAndTriggerEvent

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 241 · prototype

```
void FIoBatch::IssueAndTriggerEvent(FEvent * Event)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194242)

<a id="sym-1216380"></a>

## FIoBatch::IssueAndDispatchSubsequents

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 242 · prototype

```
void FIoBatch::IssueAndDispatchSubsequents(FGraphEventRef Event)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194243)

<a id="sym-1216381"></a>

## FIoBatch::FIoBatch

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 245 · prototype

```
FIoBatch::FIoBatch(FIoDispatcherImpl & InDispatcher)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194232)

<a id="sym-1216382"></a>

## FIoBatch::ReadInternal

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 246 · prototype

```
FIoRequestImpl * FIoBatch::ReadInternal(const FIoChunkId & ChunkId,const FIoReadOptions & Options,int32 Priority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194237)

<a id="sym-1216383"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 281 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FIoSignatureErrorDelegate,const FIoSignatureError &)
```

Явное объявление · строки 281–281

```
Объявляет многоадресный делегат. Аргументы объявления — (FIoSignatureErrorDelegate,const FIoSignatureError &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1216384"></a>

## FIoDispatcher::FIoDispatcher

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 306 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FIoDispatcher::FIoDispatcher()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194214)

<a id="sym-1216385"></a>

## FIoDispatcher::~FIoDispatcher

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 307 · prototype

```
FIoDispatcher::~FIoDispatcher()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194215)

<a id="sym-1216386"></a>

## FIoDispatcher::FIoDispatcher

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 308 · prototype

```
FIoDispatcher::FIoDispatcher(const FIoDispatcher &)
```

Явное объявление · строки 308–308

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1216387"></a>

## FIoDispatcher::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 309 · prototype

```
FIoDispatcher & FIoDispatcher::operator =(const FIoDispatcher &)
```

Явное объявление · строки 309–309

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1216388"></a>

## FIoDispatcher::Mount

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 311 · prototype

```
void FIoDispatcher::Mount(TSharedRef<IIoDispatcherBackend> Backend,int32 Priority=0)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194216)

<a id="sym-1216389"></a>

## FIoDispatcher::NewBatch

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 313 · prototype

```
FIoBatch FIoDispatcher::NewBatch()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194217)

<a id="sym-1216390"></a>

## FIoDispatcher::OpenMapped

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 315 · prototype

```
TIoStatusOr<FIoMappedRegion> FIoDispatcher::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194218)

<a id="sym-1216391"></a>

## FIoDispatcher::DoesChunkExist

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 318 · prototype

```
bool FIoDispatcher::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194219)

Комментарий исходника

```
Polling methods
```

<a id="sym-1216392"></a>

## FIoDispatcher::GetSizeForChunk

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 319 · prototype

```
TIoStatusOr<uint64> FIoDispatcher::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194221)

<a id="sym-1216393"></a>

## FIoDispatcher::GetTotalLoaded

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 320 · prototype

```
int64 FIoDispatcher::GetTotalLoaded() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194225)

<a id="sym-1216394"></a>

## FIoDispatcher::OnSignatureError

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 323 · prototype

```
FIoSignatureErrorDelegate & FIoDispatcher::OnSignatureError()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194226)

Комментарий исходника

```
Events
```

<a id="sym-1216395"></a>

## FIoDispatcher::IsInitialized

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 325 · prototype

```
bool FIoDispatcher::IsInitialized()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194227)

<a id="sym-1216396"></a>

## FIoDispatcher::Initialize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 326 · prototype

```
FIoStatus FIoDispatcher::Initialize()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194228)

<a id="sym-1216397"></a>

## FIoDispatcher::InitializePostSettings

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 327 · prototype

```
void FIoDispatcher::InitializePostSettings()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194229)

<a id="sym-1216398"></a>

## FIoDispatcher::Shutdown

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 328 · prototype

```
void FIoDispatcher::Shutdown()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194230)

<a id="sym-1216399"></a>

## FIoDispatcher::Get

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 329 · prototype

```
FIoDispatcher & FIoDispatcher::Get()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194231)

<a id="sym-1216400"></a>

## FIoDispatcher::GetFilename

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 332 · prototype

```
FUtf8StringView FIoDispatcher::GetFilename(const FIoChunkId & ChunkId,FUtf8StringBuilderBase & OutFilename,FUtf8StringView & OutContainerName) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194224)

<a id="sym-1216401"></a>

## FIoDispatcher::DoesChunkExist

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 333 · prototype

```
bool FIoDispatcher::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194220)

<a id="sym-1216402"></a>

## FIoDispatcher::GetSizeForChunk

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 334 · prototype

```
TIoStatusOr<uint64> FIoDispatcher::GetSizeForChunk(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange,uint64 & OutAvailable) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194222)

<a id="sym-1216403"></a>

## FIoDispatcher::MountContainerMeta

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 335 · prototype

```
void FIoDispatcher::MountContainerMeta(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194223)

<a id="sym-1216404"></a>

## FIoDirectoryIndexHandle::FIoDirectoryIndexHandle

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 354 · prototype

```
FIoDirectoryIndexHandle::FIoDirectoryIndexHandle()
```

Явное объявление · строки 354–354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216405"></a>

## FIoDirectoryIndexHandle::IsValid

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 356 · function

```
bool FIoDirectoryIndexHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда InvalidHandle.

AST · строки 356–359

```
358 Возвращает Handle != InvalidHandle
```

<a id="sym-1216406"></a>

## FIoDirectoryIndexHandle::operator <

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 361 · function

```
bool FIoDirectoryIndexHandle::operator <(FIoDirectoryIndexHandle Other) const
```

Результат определяет оператор < для левого операнда Handle и правого операнда Other.Handle.

AST · строки 361–364

```
363 Возвращает Handle < Other.Handle
```

<a id="sym-1216407"></a>

## FIoDirectoryIndexHandle::operator ==

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 366 · function

```
bool FIoDirectoryIndexHandle::operator ==(FIoDirectoryIndexHandle Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 366–369

```
368 Возвращает Handle == Other.Handle
```

<a id="sym-1216408"></a>

## GetTypeHash

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 371 · function

```
uint32 GetTypeHash(FIoDirectoryIndexHandle InHandle)
```

AST · строки 371–374

```
373 Возвращает InHandle.Handle
```

<a id="sym-1216409"></a>

## FIoDirectoryIndexHandle::ToIndex

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 376 · function

```
uint32 FIoDirectoryIndexHandle::ToIndex() const
```

AST · строки 376–379

```
378 Возвращает Handle
```

<a id="sym-1216410"></a>

## FIoDirectoryIndexHandle::FromIndex

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 381 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexHandle::FromIndex(uint32 Index)
```

Возвращает результат FIoDirectoryIndexHandle с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает FIoDirectoryIndexHandle(Index)
```

<a id="sym-1216411"></a>

## FIoDirectoryIndexHandle::RootDirectory

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 386 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexHandle::RootDirectory()
```

Возвращает результат FIoDirectoryIndexHandle с аргументами RootHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–389

```
388 Возвращает FIoDirectoryIndexHandle(RootHandle)
```

<a id="sym-1216412"></a>

## FIoDirectoryIndexHandle::Invalid

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 391 · function

```
FIoDirectoryIndexHandle FIoDirectoryIndexHandle::Invalid()
```

Возвращает результат FIoDirectoryIndexHandle с аргументами InvalidHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает FIoDirectoryIndexHandle(InvalidHandle)
```

<a id="sym-1216413"></a>

## FIoDirectoryIndexHandle::FIoDirectoryIndexHandle

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 397 · function

```
FIoDirectoryIndexHandle::FIoDirectoryIndexHandle(uint32 InHandle)
```

AST · строки 397–398

```
398 Инициализирует — : Handle(InHandle)
398 Пустое тело функции.
```

<a id="sym-1216414"></a>

## FIoDirectoryIndexReader::FIoDirectoryIndexReader

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 413 · prototype

```
FIoDirectoryIndexReader::FIoDirectoryIndexReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194130)

<a id="sym-1216415"></a>

## FIoDirectoryIndexReader::~FIoDirectoryIndexReader

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 414 · prototype

```
FIoDirectoryIndexReader::~FIoDirectoryIndexReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194131)

<a id="sym-1216416"></a>

## FIoDirectoryIndexReader::Initialize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 415 · prototype

```
FIoStatus FIoDirectoryIndexReader::Initialize(TConstArrayView<uint8> InBuffer,FAES::FAESKey InDecryptionKey)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194132)

<a id="sym-1216417"></a>

## FIoDirectoryIndexReader::GetMountPoint

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 417 · prototype

```
const FString & FIoDirectoryIndexReader::GetMountPoint() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194133)

<a id="sym-1216418"></a>

## FIoDirectoryIndexReader::GetChildDirectory

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 418 · prototype

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetChildDirectory(FIoDirectoryIndexHandle Directory) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194134)

<a id="sym-1216419"></a>

## FIoDirectoryIndexReader::GetNextDirectory

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 419 · prototype

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetNextDirectory(FIoDirectoryIndexHandle Directory) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194135)

<a id="sym-1216420"></a>

## FIoDirectoryIndexReader::GetFile

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 420 · prototype

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetFile(FIoDirectoryIndexHandle Directory) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194136)

<a id="sym-1216421"></a>

## FIoDirectoryIndexReader::GetNextFile

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 421 · prototype

```
FIoDirectoryIndexHandle FIoDirectoryIndexReader::GetNextFile(FIoDirectoryIndexHandle File) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194137)

<a id="sym-1216422"></a>

## FIoDirectoryIndexReader::GetDirectoryName

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 422 · prototype

```
FStringView FIoDirectoryIndexReader::GetDirectoryName(FIoDirectoryIndexHandle Directory) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194138)

<a id="sym-1216423"></a>

## FIoDirectoryIndexReader::GetFileName

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 423 · prototype

```
FStringView FIoDirectoryIndexReader::GetFileName(FIoDirectoryIndexHandle File) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194139)

<a id="sym-1216424"></a>

## FIoDirectoryIndexReader::GetFileData

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 424 · prototype

```
uint32 FIoDirectoryIndexReader::GetFileData(FIoDirectoryIndexHandle File) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194140)

<a id="sym-1216425"></a>

## FIoDirectoryIndexReader::IterateDirectoryIndex

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 426 · prototype

```
bool FIoDirectoryIndexReader::IterateDirectoryIndex(FIoDirectoryIndexHandle Directory,FStringView Path,FDirectoryIndexVisitorFunction Visit) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194141)

<a id="sym-1216426"></a>

## FIoDirectoryIndexReader::UE_NONCOPYABLE

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 429 · prototype

```
FIoDirectoryIndexReader::UE_NONCOPYABLE(FIoDirectoryIndexReader)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1216427"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 445 · prototype

```
ENUM_CLASS_FLAGS(EIoContainerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1216428"></a>

## operator <<

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 447 · prototype

```
FStringBuilderBase & operator <<(FStringBuilderBase & Sb,EIoContainerFlags Flags)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194146)

<a id="sym-1216429"></a>

## LexToString

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 448 · prototype

```
FString LexToString(EIoContainerFlags Flags)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194147)

<a id="sym-1216430"></a>

## FIoContainerSettings::IsCompressed

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 460 · function

```
bool FIoContainerSettings::IsCompressed() const
```

AST · строки 460–463

```
462 Возвращает !!(ContainerFlags & EIoContainerFlags::Compressed)
```

<a id="sym-1216431"></a>

## FIoContainerSettings::IsEncrypted

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 465 · function

```
bool FIoContainerSettings::IsEncrypted() const
```

AST · строки 465–468

```
467 Возвращает !!(ContainerFlags & EIoContainerFlags::Encrypted)
```

<a id="sym-1216432"></a>

## FIoContainerSettings::IsSigned

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 470 · function

```
bool FIoContainerSettings::IsSigned() const
```

AST · строки 470–473

```
472 Возвращает !!(ContainerFlags & EIoContainerFlags::Signed)
```

<a id="sym-1216433"></a>

## FIoContainerSettings::IsIndexed

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 475 · function

```
bool FIoContainerSettings::IsIndexed() const
```

AST · строки 475–478

```
477 Возвращает !!(ContainerFlags & EIoContainerFlags::Indexed)
```

<a id="sym-1216434"></a>

## FIoContainerSettings::IsOnDemand

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 480 · function

```
bool FIoContainerSettings::IsOnDemand() const
```

AST · строки 480–483

```
482 Возвращает !!(ContainerFlags & EIoContainerFlags::OnDemand)
```

<a id="sym-1216435"></a>

## FIoStoreTocChunkInfo::FIoStoreTocChunkInfo

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 506 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FIoStoreTocChunkInfo::FIoStoreTocChunkInfo()
```

Явное объявление · строки 506–506

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216436"></a>

## FIoStoreTocChunkInfo::FIoStoreTocChunkInfo

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 507 · prototype

```
FIoStoreTocChunkInfo::FIoStoreTocChunkInfo(const FIoStoreTocChunkInfo &)
```

Явное объявление · строки 507–507

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216437"></a>

## FIoStoreTocChunkInfo::FIoStoreTocChunkInfo

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 508 · prototype

```
FIoStoreTocChunkInfo::FIoStoreTocChunkInfo(FIoStoreTocChunkInfo &&)
```

Явное объявление · строки 508–508

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216438"></a>

## FIoStoreTocChunkInfo::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 509 · prototype

```
FIoStoreTocChunkInfo & FIoStoreTocChunkInfo::operator =(FIoStoreTocChunkInfo &)
```

Явное объявление · строки 509–509

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1216439"></a>

## FIoStoreTocChunkInfo::operator =

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 510 · prototype

```
FIoStoreTocChunkInfo & FIoStoreTocChunkInfo::operator =(FIoStoreTocChunkInfo &&)
```

Явное объявление · строки 510–510

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1216440"></a>

## FIoStoreReader::FIoStoreReader

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 559 · prototype

```
FIoStoreReader::FIoStoreReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194357)

<a id="sym-1216441"></a>

## FIoStoreReader::~FIoStoreReader

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 560 · prototype

```
FIoStoreReader::~FIoStoreReader()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194358)

<a id="sym-1216442"></a>

## FIoStoreReader::Initialize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 562 · prototype

```
FIoStatus FIoStoreReader::Initialize(FStringView ContainerPath,const TMap<FGuid,FAES::FAESKey> & InDecryptionKeys)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194359)

<a id="sym-1216443"></a>

## FIoStoreReader::GetContainerId

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 563 · prototype

```
FIoContainerId FIoStoreReader::GetContainerId() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194360)

<a id="sym-1216444"></a>

## FIoStoreReader::GetVersion

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 564 · prototype

```
uint32 FIoStoreReader::GetVersion() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194361)

<a id="sym-1216445"></a>

## FIoStoreReader::GetContainerFlags

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 565 · prototype

```
EIoContainerFlags FIoStoreReader::GetContainerFlags() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194362)

<a id="sym-1216446"></a>

## FIoStoreReader::GetEncryptionKeyGuid

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 566 · prototype

```
FGuid FIoStoreReader::GetEncryptionKeyGuid() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194363)

<a id="sym-1216447"></a>

## FIoStoreReader::GetChunkCount

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 567 · prototype

```
int32 FIoStoreReader::GetChunkCount() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194364)

<a id="sym-1216448"></a>

## FIoStoreReader::GetContainerName

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 568 · prototype

```
FString FIoStoreReader::GetContainerName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194365)

<a id="sym-1216449"></a>

## FIoStoreReader::EnumerateChunks

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 570 · prototype

```
void FIoStoreReader::EnumerateChunks(TFunction<bool (FIoStoreTocChunkInfo &&)> && Callback) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194366)

<a id="sym-1216450"></a>

## FIoStoreReader::GetChunkInfo

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 571 · prototype

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReader::GetChunkInfo(const FIoChunkId & Chunk) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194367)

<a id="sym-1216451"></a>

## FIoStoreReader::GetChunkInfo

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 572 · prototype

```
TIoStatusOr<FIoStoreTocChunkInfo> FIoStoreReader::GetChunkInfo(const uint32 TocEntryIndex) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194368)

<a id="sym-1216452"></a>

## FIoStoreReader::Read

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 575 · prototype

```
TIoStatusOr<FIoBuffer> FIoStoreReader::Read(const FIoChunkId & Chunk,const FIoReadOptions & Options) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194369)

Комментарий исходника

```
Reads the chunk off the disk, decrypting/decompressing as necessary.
```

<a id="sym-1216453"></a>

## FIoStoreReader::ReadAsync

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 578 · prototype

```
UE::Tasks::TTask<TIoStatusOr<FIoBuffer>> FIoStoreReader::ReadAsync(const FIoChunkId & Chunk,const FIoReadOptions & Options) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194371)

Комментарий исходника

```
As Read(), except returns a task that will contain the result after a .Wait/.BusyWait.
```

<a id="sym-1216454"></a>

## FIoStoreReader::ReadCompressed

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 584 · prototype

```
TIoStatusOr<FIoStoreCompressedReadResult> FIoStoreReader::ReadCompressed(const FIoChunkId & Chunk,const FIoReadOptions & Options,bool bDecrypt=true) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194370)

Комментарий исходника

```
Reads and decrypts if necessary the compressed blocks, but does _not_ decompress them. The totality of the data is stored
in FIoStoreCompressedReadResult::FIoBuffer as a contiguous buffer, however each block is padded during encryption, so
either use FIoStoreCompressedBlockInfo::AlignedSize to advance through the buffer, or use FIoStoreCompressedBlockInfo::OffsetInBuffer
directly.
```

<a id="sym-1216455"></a>

## FIoStoreReader::GetDirectoryIndexReader

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 586 · prototype

```
const FIoDirectoryIndexReader & FIoStoreReader::GetDirectoryIndexReader() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194372)

<a id="sym-1216456"></a>

## FIoStoreReader::GetFilenamesByBlockIndex

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 588 · prototype

```
void FIoStoreReader::GetFilenamesByBlockIndex(const TArray<int32> & InBlockIndexList,TArray<FString> & OutFileList) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194398)

<a id="sym-1216457"></a>

## FIoStoreReader::GetFilenames

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 589 · prototype

```
void FIoStoreReader::GetFilenames(TArray<FString> & OutFileList) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194396)

<a id="sym-1216458"></a>

## FIoStoreReader::GetPartitionSize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 591 · prototype

```
uint64 FIoStoreReader::GetPartitionSize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194373)

<a id="sym-1216459"></a>

## FIoStoreReader::GetCompressionBlockSize

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 592 · prototype

```
uint32 FIoStoreReader::GetCompressionBlockSize() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194374)

<a id="sym-1216460"></a>

## FIoStoreReader::GetCompressionMethods

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 593 · prototype

```
const TArray<FName> & FIoStoreReader::GetCompressionMethods() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194375)

<a id="sym-1216461"></a>

## FIoStoreReader::EnumerateCompressedBlocks

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 594 · prototype

```
void FIoStoreReader::EnumerateCompressedBlocks(TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194376)

<a id="sym-1216462"></a>

## FIoStoreReader::EnumerateCompressedBlocksForChunk

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 595 · prototype

```
void FIoStoreReader::EnumerateCompressedBlocksForChunk(const FIoChunkId & Chunk,TFunction<bool (const FIoStoreTocCompressedBlockInfo &)> && Callback) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194377)

<a id="sym-1216463"></a>

## FIoStoreReader::GetContainerFilePaths

Source/Runtime/Core/Public/IO/IoDispatcher.h, строка 598 · prototype

```
void FIoStoreReader::GetContainerFilePaths(TArray<FString> & OutPaths)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194378)

Комментарий исходника

```
Returns the .ucas file path and all partition(s) ({containername}_s1.ucas, {containername}_s2.ucas)
```

<a id="sym-1216464"></a>

## FIoRequestImpl::TSAN_ATOMIC

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 34 · prototype

```
FIoRequestImpl::TSAN_ATOMIC(int32)
```

[Одноимённые определения макроса](macros.md#macro-1881)

Комментарий исходника

```
I/O dispatcher priority (EIoDispatcherPriority).
```

<a id="sym-1216465"></a>

## FIoRequestImpl::FIoRequestImpl

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 36 · function

```
FIoRequestImpl::FIoRequestImpl(class FIoRequestAllocator & InAllocator)
```

AST · строки 36–40

```
37 Инициализирует — : Allocator(InAllocator)
39 Вызывает CaptureInheritedContext()
```

<a id="sym-1216466"></a>

## FIoRequestImpl::IsCancelled

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 43 · function

```
bool FIoRequestImpl::IsCancelled() const
```

Результат определяет оператор == для левого операнда LastBackendError и правого операнда EIoErrorCode::Cancelled.

AST · строки 43–46

```
45 Возвращает LastBackendError == EIoErrorCode::Cancelled
```

<a id="sym-1216467"></a>

## FIoRequestImpl::IsFailed

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 49 · function

```
bool FIoRequestImpl::IsFailed() const
```

AST · строки 49–54

```
51 Возвращает LastBackendError != EIoErrorCode::Ok && LastBackendError != EIoErrorCode::Cancelled
```

<a id="sym-1216468"></a>

## FIoRequestImpl::SetFailed

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 57 · function

```
void FIoRequestImpl::SetFailed()
```

AST · строки 57–63

```
59 Если (!IsCancelled())
61   Записывает в LastBackendError значение EIoErrorCode::ReadError
```

<a id="sym-1216469"></a>

## FIoRequestImpl::SetLastBackendError

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 69 · function

```
void FIoRequestImpl::SetLastBackendError(EIoErrorCode InError)
```

AST · строки 69–75

```
71 Если (!IsCancelled())
73   Записывает в LastBackendError значение InError
```

<a id="sym-1216470"></a>

## FIoRequestImpl::HasBuffer

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 78 · function

```
bool FIoRequestImpl::HasBuffer() const
```

Возвращает результат Buffer.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Buffer.IsSet()
```

<a id="sym-1216471"></a>

## FIoRequestImpl::CreateBuffer

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 84 · prototype

```
void FIoRequestImpl::CreateBuffer(uint64 Size)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194244)

Комментарий исходника

```
Creates a new buffer for the request.
```

<a id="sym-1216472"></a>

## FIoRequestImpl::GetBuffer

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 87 · function

```
FIoBuffer & FIoRequestImpl::GetBuffer()
```

Возвращает результат Buffer.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–90

```
89 Возвращает Buffer.GetValue()
```

<a id="sym-1216473"></a>

## FIoRequestImpl::SetResult

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 93 · function

```
void FIoRequestImpl::SetResult(FIoBuffer InBuffer)
```

Передаёт управление Buffer.Emplace с аргументами InBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Buffer.Emplace(InBuffer)
```

<a id="sym-1216474"></a>

## FIoRequestImpl::GetStartTime

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 98 · function

```
uint64 FIoRequestImpl::GetStartTime() const
```

AST · строки 98–105

```
100 Ветка препроцессора — #if UE_IODISPATCHER_STATS_ENABLED
101   Возвращает StartTime
102   Ветка препроцессора — #else
103     Возвращает 0
```

<a id="sym-1216475"></a>

## FIoRequestImpl::AddRef

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 114 · function

```
void FIoRequestImpl::AddRef()
```

Передаёт управление RefCount.IncrementExchange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает RefCount.IncrementExchange()
```

<a id="sym-1216476"></a>

## FIoRequestImpl::ReleaseRef

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 119 · function

```
void FIoRequestImpl::ReleaseRef()
```

AST · строки 119–125

```
121 Если (RefCount.DecrementExchange() == 1)
123   Вызывает FreeRequest()
```

<a id="sym-1216477"></a>

## FIoRequestImpl::FreeRequest

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 127 · prototype

```
void FIoRequestImpl::FreeRequest()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194245)

<a id="sym-1216478"></a>

## UE::Private::FIoRequestListTraits::GetNext

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 149 · function

```
FIoRequestImpl * UE::Private::FIoRequestListTraits::GetNext(const FIoRequestImpl * Element)
```

AST · строки 149–152

```
151 Возвращает Element->NextRequest
```

<a id="sym-1216479"></a>

## UE::Private::FIoRequestListTraits::SetNext

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 154 · function

```
void UE::Private::FIoRequestListTraits::SetNext(FIoRequestImpl * Element,FIoRequestImpl * Next)
```

Выполняет присваивание Element->NextRequest из Next. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 154–157

```
156 Записывает в Element->NextRequest значение Next
```

<a id="sym-1216480"></a>

## DECLARE_DELEGATE

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 164 · prototype

```
DECLARE_DELEGATE(FWakeUpIoDispatcherThreadDelegate)
```

Явное объявление · строки 164–164

```
Объявляет одноадресный делегат. Аргументы объявления — (FWakeUpIoDispatcherThreadDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1216481"></a>

## IIoDispatcherBackend::Initialize

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 196 · prototype

```
void IIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216482"></a>

## IIoDispatcherBackend::Shutdown

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 199 · function

```
void IIoDispatcherBackend::Shutdown()
```

Границы Ctags · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1216483"></a>

## IIoDispatcherBackend::ResolveIoRequests

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 208 · prototype

```
void IIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216484"></a>

## IIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 214 · prototype

```
FIoRequestImpl * IIoDispatcherBackend::GetCompletedIoRequests()
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216485"></a>

## IIoDispatcherBackend::CancelIoRequest

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 217 · prototype

```
void IIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216486"></a>

## IIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 220 · prototype

```
void IIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216487"></a>

## IIoDispatcherBackend::DoesChunkExist

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 223 · prototype

```
bool IIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216488"></a>

## IIoDispatcherBackend::DoesChunkExist

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 226 · function

```
bool IIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange) const
```

Возвращает результат DoesChunkExist с аргументами ChunkId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает DoesChunkExist(ChunkId)
```

<a id="sym-1216489"></a>

## IIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 229 · prototype

```
TIoStatusOr<uint64> IIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216490"></a>

## IIoDispatcherBackend::GetSizeForChunk

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 232 · function

```
TIoStatusOr<uint64> IIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId,const FIoOffsetAndLength & ChunkRange,uint64 & OutAvailable) const
```

AST · строки 232–237

```
234 Объявляет — TIoStatusOr<uint64> ChunkSize = GetSizeForChunk(ChunkId);
235 Записывает в OutAvailable значение ChunkSize.IsOk() ? ChunkSize.ValueOrDie() : 0
236 Возвращает ChunkSize
```

<a id="sym-1216491"></a>

## IIoDispatcherBackend::OpenMapped

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 240 · prototype

```
TIoStatusOr<FIoMappedRegion> IIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216492"></a>

## IIoDispatcherBackend::GetName

Source/Runtime/Core/Public/IO/IoDispatcherBackend.h, строка 243 · prototype

```
const TCHAR * IIoDispatcherBackend::GetName() const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216493"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 33 · prototype

```
FIoHash::FIoHash()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216494"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 36 · prototype

```
FIoHash::FIoHash(const ByteArray & Hash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216511)

Комментарий исходника

```
Construct a hash from an array of 20 bytes.
```

<a id="sym-1216495"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 39 · prototype

```
FIoHash::FIoHash(const FBlake3Hash & Hash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216512)

Комментарий исходника

```
Construct a hash from a BLAKE3-256 hash.
```

<a id="sym-1216496"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 42 · prototype

```
FIoHash::FIoHash(FAnsiStringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216513)

Комментарий исходника

```
Construct a hash from a 40-character hex string.
```

<a id="sym-1216497"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 43 · prototype

```
FIoHash::FIoHash(FWideStringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216514)

<a id="sym-1216498"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 44 · prototype

```
FIoHash::FIoHash(FUtf8StringView HexHash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216515)

<a id="sym-1216499"></a>

## FIoHash::FromView

Source/Runtime/Core/Public/IO/IoHash.h, строка 47 · prototype

```
FIoHash FIoHash::FromView(FMemoryView Hash)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216516)

Комментарий исходника

```
Construct a hash from a view of 20 bytes.
```

<a id="sym-1216500"></a>

## FIoHash::Reset

Source/Runtime/Core/Public/IO/IoHash.h, строка 50 · function

```
void FIoHash::Reset()
```

AST · строки 50–50

```
50 Записывает в *this значение FIoHash()
```

<a id="sym-1216501"></a>

## FIoHash::IsZero

Source/Runtime/Core/Public/IO/IoHash.h, строка 53 · prototype

```
bool FIoHash::IsZero() const
```

[Разбор связанной реализации](symbols-1217.md#sym-1216517)

Комментарий исходника

```
Returns whether this is a zero hash.
```

<a id="sym-1216502"></a>

## FIoHash::GetBytes

Source/Runtime/Core/Public/IO/IoHash.h, строка 56 · function

```
ByteArray & FIoHash::GetBytes()
```

Границы Ctags · строки 56–56

```
56 Возвращает Hash
```

<a id="sym-1216503"></a>

## FIoHash::GetBytes

Source/Runtime/Core/Public/IO/IoHash.h, строка 57 · function

```
const ByteArray & FIoHash::GetBytes() const
```

Границы Ctags · строки 57–57

```
57 Возвращает Hash
```

<a id="sym-1216504"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 60 · prototype

```
FIoHash FIoHash::HashBuffer(FMemoryView View)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216518)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216505"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 61 · prototype

```
FIoHash FIoHash::HashBuffer(const void * Data,uint64 Size)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216519)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216506"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 62 · prototype

```
FIoHash FIoHash::HashBuffer(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194280)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216507"></a>

## operator ==

Source/Runtime/Core/Public/IO/IoHash.h, строка 70 · function

```
bool operator ==(const FIoHash & A,const FIoHash & B)
```

AST · строки 70–73

```
72 Возвращает FMemory::Memcmp(A.GetBytes(), B.GetBytes(), sizeof(decltype(A.GetBytes()))) == 0
```

<a id="sym-1216508"></a>

## operator !=

Source/Runtime/Core/Public/IO/IoHash.h, строка 75 · function

```
bool operator !=(const FIoHash & A,const FIoHash & B)
```

AST · строки 75–78

```
77 Возвращает FMemory::Memcmp(A.GetBytes(), B.GetBytes(), sizeof(decltype(A.GetBytes()))) != 0
```

<a id="sym-1216509"></a>

## operator <

Source/Runtime/Core/Public/IO/IoHash.h, строка 80 · function

```
bool operator <(const FIoHash & A,const FIoHash & B)
```

AST · строки 80–83

```
82 Возвращает FMemory::Memcmp(A.GetBytes(), B.GetBytes(), sizeof(decltype(A.GetBytes()))) < 0
```

<a id="sym-1216510"></a>

## GetTypeHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 85 · function

```
uint32 GetTypeHash(const FIoHash & Value)
```

AST · строки 85–88

```
87 Возвращает *reinterpret_cast<const uint32*>(Value.GetBytes())
```

<a id="sym-1216511"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 95 · function

```
FIoHash::FIoHash(const ByteArray & InHash)
```

AST · строки 95–98

```
97 Вызывает FMemory::Memcpy(Hash, InHash, sizeof(ByteArray))
```

<a id="sym-1216512"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 100 · function

```
FIoHash::FIoHash(const FBlake3Hash & InHash)
```

AST · строки 100–104

```
102 Операция — static_assert(sizeof(ByteArray) <= sizeof(decltype(InHash.GetBytes())), "Reading too many bytes from source.");
103 Вызывает FMemory::Memcpy(Hash, InHash.GetBytes(), sizeof(ByteArray))
```

<a id="sym-1216513"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 106 · function

```
FIoHash::FIoHash(const FAnsiStringView HexHash)
```

AST · строки 106–110

```
108 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
109 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216514"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 112 · function

```
FIoHash::FIoHash(const FWideStringView HexHash)
```

AST · строки 112–116

```
114 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
115 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216515"></a>

## FIoHash::FIoHash

Source/Runtime/Core/Public/IO/IoHash.h, строка 118 · function

```
FIoHash::FIoHash(const FUtf8StringView HexHash)
```

AST · строки 118–122

```
120 Вызывает check(HexHash.Len() == sizeof(ByteArray) * 2)
121 Вызывает UE::String::HexToBytes(HexHash, Hash)
```

<a id="sym-1216516"></a>

## FIoHash::FromView

Source/Runtime/Core/Public/IO/IoHash.h, строка 124 · function

```
FIoHash FIoHash::FromView(const FMemoryView InHash)
```

AST с фрагментами · строки 124–131

```
126 Вызывает checkf(InHash.GetSize() == sizeof(ByteArray), TEXT("FIoHash cannot be constructed from a view of %" UINT64_FMT " bytes."), InHash.GetSize())
128 Объявляет — FIoHash NewHash;
129 Вызывает FMemory::Memcpy(NewHash.Hash, InHash.GetData(), sizeof(ByteArray))
130 Возвращает NewHash
```

<a id="sym-1216517"></a>

## FIoHash::IsZero

Source/Runtime/Core/Public/IO/IoHash.h, строка 133 · function

```
bool FIoHash::IsZero() const
```

AST · строки 133–145

```
135 Операция — using UInt32Array = uint32[5];
136 Операция — static_assert(sizeof(UInt32Array) == sizeof(ByteArray), "Invalid size for UInt32Array");
137 Перебор — for (uint32 Value : reinterpret_cast<const UInt32Array&>(Hash))
139   Если (Value != 0)
141     Возвращает false
144 Возвращает true
```

<a id="sym-1216518"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 147 · function

```
FIoHash FIoHash::HashBuffer(FMemoryView View)
```

Возвращает результат FBlake3::HashBuffer с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FBlake3::HashBuffer(View)
```

<a id="sym-1216519"></a>

## FIoHash::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 152 · function

```
FIoHash FIoHash::HashBuffer(const void * Data,uint64 Size)
```

Возвращает результат FBlake3::HashBuffer с аргументами Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FBlake3::HashBuffer(Data, Size)
```

<a id="sym-1216520"></a>

## operator <<

Source/Runtime/Core/Public/IO/IoHash.h, строка 158 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FIoHash & Hash)
```

Границы Ctags · строки 158–162

```
160 Вызывает UE::String::BytesToHexLower(Hash.GetBytes(), Builder)
161 Возвращает Builder
```

<a id="sym-1216521"></a>

## LexFromString

Source/Runtime/Core/Public/IO/IoHash.h, строка 165 · function

```
void LexFromString(FIoHash & OutHash,const TCHAR * Buffer)
```

AST · строки 165–168

```
167 Записывает в OutHash значение FIoHash(Buffer)
```

<a id="sym-1216522"></a>

## TryLexFromString

Source/Runtime/Core/Public/IO/IoHash.h, строка 172 · function

```
bool TryLexFromString(FIoHash & OutHash,TStringView<CharType> String)
```

AST · строки 172–180

```
174 Если (String.Len() == sizeof(FIoHash) * 2)
176   Записывает в OutHash значение FIoHash(String)
177   Возвращает true
179 Возвращает false
```

<a id="sym-1216523"></a>

## LexToString

Source/Runtime/Core/Public/IO/IoHash.h, строка 183 · prototype

```
FString LexToString(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194282)

Комментарий исходника

```
Convert a hash to a 40-character hex string.
```

<a id="sym-1216524"></a>

## FIoHashBuilder::Finalize

Source/Runtime/Core/Public/IO/IoHash.h, строка 196 · function

```
FIoHash FIoHashBuilder::Finalize() const
```

Возвращает результат FBlake3::Finalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–196

```
196 Возвращает FBlake3::Finalize()
```

<a id="sym-1216525"></a>

## FIoHashBuilder::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 199 · function

```
FIoHash FIoHashBuilder::HashBuffer(FMemoryView View)
```

Возвращает результат FBlake3::HashBuffer с аргументами View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FBlake3::HashBuffer(View)
```

<a id="sym-1216526"></a>

## FIoHashBuilder::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 200 · function

```
FIoHash FIoHashBuilder::HashBuffer(const void * Data,uint64 Size)
```

Возвращает результат FBlake3::HashBuffer с аргументами Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает FBlake3::HashBuffer(Data, Size)
```

<a id="sym-1216527"></a>

## FIoHashBuilder::HashBuffer

Source/Runtime/Core/Public/IO/IoHash.h, строка 201 · prototype

```
FIoHash FIoHashBuilder::HashBuffer(const FCompositeBuffer & Buffer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194283)

Комментарий исходника

```
Calculate the hash of the buffer.
```

<a id="sym-1216528"></a>

## GetIoErrorText

Source/Runtime/Core/Public/IO/IoStatus.h, строка 56 · prototype

```
const TCHAR * GetIoErrorText(EIoErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194285)

Комментарий исходника

```
Get I/O error code description.
```

<a id="sym-1216529"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 66 · prototype

```
FIoStatus::FIoStatus()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194286)

<a id="sym-1216530"></a>

## FIoStatus::~FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 67 · prototype

```
FIoStatus::~FIoStatus()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194287)

<a id="sym-1216531"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 69 · prototype

```
FIoStatus::FIoStatus(EIoErrorCode ErrorCode,const FStringView & ErrorMessage)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194290)

<a id="sym-1216532"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 70 · prototype

```
FIoStatus::FIoStatus(EIoErrorCode ErrorCode,uint32 SystemErrorCode,const FStringView & ErrorMessage)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194291)

<a id="sym-1216533"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 71 · prototype

```
FIoStatus::FIoStatus(EIoErrorCode ErrorCode,uint32 SystemErrorCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194289)

<a id="sym-1216534"></a>

## FIoStatus::FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 72 · prototype

```
FIoStatus::FIoStatus(EIoErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194288)

<a id="sym-1216535"></a>

## FIoStatus::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 73 · prototype

```
FIoStatus & FIoStatus::operator =(const FIoStatus & Other)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194292)

<a id="sym-1216536"></a>

## FIoStatus::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 74 · prototype

```
FIoStatus & FIoStatus::operator =(const EIoErrorCode ErrorCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194293)

<a id="sym-1216537"></a>

## FIoStatus::operator ==

Source/Runtime/Core/Public/IO/IoStatus.h, строка 76 · prototype

```
bool FIoStatus::operator ==(const FIoStatus & Other) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194294)

<a id="sym-1216538"></a>

## FIoStatus::operator !=

Source/Runtime/Core/Public/IO/IoStatus.h, строка 77 · function

```
bool FIoStatus::operator !=(const FIoStatus & Other) const
```

AST · строки 77–77

```
77 Возвращает !operator==(Other)
```

<a id="sym-1216539"></a>

## FIoStatus::IsOk

Source/Runtime/Core/Public/IO/IoStatus.h, строка 79 · function

```
bool FIoStatus::IsOk() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда EIoErrorCode::Ok.

AST · строки 79–79

```
79 Возвращает ErrorCode == EIoErrorCode::Ok
```

<a id="sym-1216540"></a>

## FIoStatus::IsCompleted

Source/Runtime/Core/Public/IO/IoStatus.h, строка 80 · function

```
bool FIoStatus::IsCompleted() const
```

Результат определяет оператор != для левого операнда ErrorCode и правого операнда EIoErrorCode::Unknown.

AST · строки 80–80

```
80 Возвращает ErrorCode != EIoErrorCode::Unknown
```

<a id="sym-1216541"></a>

## FIoStatus::GetErrorCode

Source/Runtime/Core/Public/IO/IoStatus.h, строка 81 · function

```
EIoErrorCode FIoStatus::GetErrorCode() const
```

AST · строки 81–81

```
81 Возвращает ErrorCode
```

<a id="sym-1216542"></a>

## FIoStatus::GetSystemErrorCode

Source/Runtime/Core/Public/IO/IoStatus.h, строка 82 · function

```
uint32 FIoStatus::GetSystemErrorCode() const
```

AST · строки 82–82

```
82 Возвращает SystemErrorCode
```

<a id="sym-1216543"></a>

## FIoStatus::GetErrorMessage

Source/Runtime/Core/Public/IO/IoStatus.h, строка 83 · function

```
const TCHAR * FIoStatus::GetErrorMessage() const
```

AST · строки 83–83

```
83 Возвращает ErrorMessage.IsEmpty() ? nullptr : *ErrorMessage
```

<a id="sym-1216544"></a>

## FIoStatus::ToString

Source/Runtime/Core/Public/IO/IoStatus.h, строка 84 · prototype

```
FString FIoStatus::ToString() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194295)

<a id="sym-1216545"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 109 · function

```
TIoStatusOr::TIoStatusOr()
```

AST · строки 109–109

```
109 Инициализирует — : StatusValue(FIoStatus::Unknown)
109 Пустое тело функции.
```

<a id="sym-1216546"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 110 · prototype

```
TIoStatusOr::TIoStatusOr(const TIoStatusOr & Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216577)

<a id="sym-1216547"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 111 · prototype

```
TIoStatusOr::TIoStatusOr(TIoStatusOr && Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216578)

<a id="sym-1216548"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 113 · prototype

```
TIoStatusOr::TIoStatusOr(FIoStatus InStatus)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216579)

<a id="sym-1216549"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 114 · prototype

```
TIoStatusOr::TIoStatusOr(const T & InValue)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216580)

<a id="sym-1216550"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 115 · prototype

```
TIoStatusOr::TIoStatusOr(T && InValue)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216581)

<a id="sym-1216551"></a>

## TIoStatusOr::~TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 117 · prototype

```
TIoStatusOr::~TIoStatusOr()
```

[Разбор связанной реализации](symbols-1217.md#sym-1216583)

<a id="sym-1216552"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 120 · prototype

```
TIoStatusOr::TIoStatusOr(ArgTypes &&...Args)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216582)

<a id="sym-1216553"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 123 · prototype

```
TIoStatusOr::TIoStatusOr(const TIoStatusOr<U> & Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216591)

<a id="sym-1216554"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 125 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(const TIoStatusOr<T> & Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216586)

<a id="sym-1216555"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 126 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(TIoStatusOr<T> && Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216587)

<a id="sym-1216556"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 127 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(const FIoStatus & OtherStatus)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216588)

<a id="sym-1216557"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 128 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(const T & OtherValue)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216589)

<a id="sym-1216558"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 129 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(T && OtherValue)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216590)

<a id="sym-1216559"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 132 · prototype

```
TIoStatusOr<T> & TIoStatusOr::operator =(const TIoStatusOr<U> & Other)
```

[Разбор связанной реализации](symbols-1217.md#sym-1216592)

<a id="sym-1216560"></a>

## TIoStatusOr::Status

Source/Runtime/Core/Public/IO/IoStatus.h, строка 134 · prototype

```
const FIoStatus & TIoStatusOr::Status() const
```

[Разбор связанной реализации](symbols-1217.md#sym-1216585)

<a id="sym-1216561"></a>

## TIoStatusOr::IsOk

Source/Runtime/Core/Public/IO/IoStatus.h, строка 135 · prototype

```
bool TIoStatusOr::IsOk() const
```

[Разбор связанной реализации](symbols-1217.md#sym-1216584)

<a id="sym-1216562"></a>

## TIoStatusOr::ValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 137 · prototype

```
const T & TIoStatusOr::ValueOrDie() const
```

[Разбор связанной реализации](symbols-1217.md#sym-1216574)

<a id="sym-1216563"></a>

## TIoStatusOr::ValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 138 · prototype

```
T & TIoStatusOr::ValueOrDie()
```

[Разбор связанной реализации](symbols-1217.md#sym-1216575)

<a id="sym-1216564"></a>

## TIoStatusOr::ConsumeValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 139 · prototype

```
T TIoStatusOr::ConsumeValueOrDie()
```

[Разбор связанной реализации](symbols-1217.md#sym-1216576)

<a id="sym-1216565"></a>

## TIoStatusOr::Reset

Source/Runtime/Core/Public/IO/IoStatus.h, строка 141 · prototype

```
void TIoStatusOr::Reset()
```

[Разбор связанной реализации](symbols-1217.md#sym-1216573)

<a id="sym-1216566"></a>

## FIoStatusBuilder::FIoStatusBuilder

Source/Runtime/Core/Public/IO/IoStatus.h, строка 160 · prototype

```
FIoStatusBuilder::FIoStatusBuilder(EIoErrorCode StatusCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194298)

<a id="sym-1216567"></a>

## FIoStatusBuilder::FIoStatusBuilder

Source/Runtime/Core/Public/IO/IoStatus.h, строка 161 · prototype

```
FIoStatusBuilder::FIoStatusBuilder(EIoErrorCode StatusCode,uint32 SystemErrorCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194299)

<a id="sym-1216568"></a>

## FIoStatusBuilder::~FIoStatusBuilder

Source/Runtime/Core/Public/IO/IoStatus.h, строка 162 · prototype

```
FIoStatusBuilder::~FIoStatusBuilder()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194300)

<a id="sym-1216569"></a>

## FIoStatusBuilder::operator FIoStatus

Source/Runtime/Core/Public/IO/IoStatus.h, строка 164 · prototype

```
FIoStatusBuilder::operator FIoStatus()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194301)

<a id="sym-1216570"></a>

## FIoStatusBuilder::operator TIoStatusOr<T>

Source/Runtime/Core/Public/IO/IoStatus.h, строка 167 · function

```
FIoStatusBuilder::operator TIoStatusOr<T>()
```

Возвращает результат FIoStatus с аргументами StatusCode, SystemErrorCode, Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–170

```
169 Возвращает FIoStatus(StatusCode, SystemErrorCode, Message)
```

<a id="sym-1216571"></a>

## FIoStatusBuilder::operator <<

Source/Runtime/Core/Public/IO/IoStatus.h, строка 172 · prototype

```
FIoStatusBuilder & FIoStatusBuilder::operator <<(FStringView String)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194302)

<a id="sym-1216572"></a>

## StatusOrCrash

Source/Runtime/Core/Public/IO/IoStatus.h, строка 175 · prototype

```
void StatusOrCrash(const FIoStatus & Status)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194297)

<a id="sym-1216573"></a>

## TIoStatusOr::Reset

Source/Runtime/Core/Public/IO/IoStatus.h, строка 178 · function

```
void TIoStatusOr::Reset()
```

AST · строки 178–187

```
180 Объявляет — EIoErrorCode ErrorCode = StatusValue.GetErrorCode();
181 Записывает в StatusValue значение EIoErrorCode::Unknown
183 Если (ErrorCode == EIoErrorCode::Ok)
185   Вызывает ((T*)&Value)->~T()
```

<a id="sym-1216574"></a>

## TIoStatusOr::ValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 190 · function

```
const T & TIoStatusOr::ValueOrDie() const
```

Границы Ctags · строки 190–198

```
192 Если (!StatusValue.IsOk())
194   Вызывает StatusOrCrash(StatusValue)
197 Возвращает *Value.GetTypedPtr()
```

<a id="sym-1216575"></a>

## TIoStatusOr::ValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 201 · function

```
T & TIoStatusOr::ValueOrDie()
```

Границы Ctags · строки 201–209

```
203 Если (!StatusValue.IsOk())
205   Вызывает StatusOrCrash(StatusValue)
208 Возвращает *Value.GetTypedPtr()
```

<a id="sym-1216576"></a>

## TIoStatusOr::ConsumeValueOrDie

Source/Runtime/Core/Public/IO/IoStatus.h, строка 212 · function

```
T TIoStatusOr::ConsumeValueOrDie()
```

AST · строки 212–222

```
214 Если (!StatusValue.IsOk())
216   Вызывает StatusOrCrash(StatusValue)
219 Записывает в StatusValue значение FIoStatus::Unknown
221 Возвращает MoveTemp(*Value.GetTypedPtr())
```

<a id="sym-1216577"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 225 · function

```
TIoStatusOr::TIoStatusOr(const TIoStatusOr & Other)
```

AST · строки 225–232

```
227 Записывает в StatusValue значение Other.StatusValue
228 Если (StatusValue.IsOk())
230   Операция — new(&Value) T(*(const T*)&Other.Value)
```

<a id="sym-1216578"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 235 · function

```
TIoStatusOr::TIoStatusOr(TIoStatusOr && Other)
```

AST · строки 235–243

```
237 Записывает в StatusValue значение Other.StatusValue
238 Если (StatusValue.IsOk())
240   Операция — new(&Value) T(MoveTempIfPossible(*(T*)&Other.Value))
241   Записывает в Other.StatusValue значение EIoErrorCode::Unknown
```

<a id="sym-1216579"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 246 · function

```
TIoStatusOr::TIoStatusOr(FIoStatus InStatus)
```

AST · строки 246–250

```
248 Вызывает check(!InStatus.IsOk())
249 Записывает в StatusValue значение InStatus
```

<a id="sym-1216580"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 253 · function

```
TIoStatusOr::TIoStatusOr(const T & InValue)
```

AST · строки 253–257

```
255 Записывает в StatusValue значение FIoStatus::Ok
256 Операция — new(&Value) T(InValue)
```

<a id="sym-1216581"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 260 · function

```
TIoStatusOr::TIoStatusOr(T && InValue)
```

AST · строки 260–264

```
262 Записывает в StatusValue значение FIoStatus::Ok
263 Операция — new(&Value) T(MoveTempIfPossible(InValue))
```

<a id="sym-1216582"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 268 · function

```
TIoStatusOr::TIoStatusOr(ArgTypes &&...Args)
```

AST · строки 268–272

```
270 Записывает в StatusValue значение FIoStatus::Ok
271 Операция — new(&Value) T(Forward<ArgTypes>(Args)...)
```

<a id="sym-1216583"></a>

## TIoStatusOr::~TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 275 · function

```
TIoStatusOr::~TIoStatusOr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает Reset()
```

<a id="sym-1216584"></a>

## TIoStatusOr::IsOk

Source/Runtime/Core/Public/IO/IoStatus.h, строка 281 · function

```
bool TIoStatusOr::IsOk() const
```

Возвращает результат StatusValue.IsOk без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает StatusValue.IsOk()
```

<a id="sym-1216585"></a>

## TIoStatusOr::Status

Source/Runtime/Core/Public/IO/IoStatus.h, строка 287 · function

```
const FIoStatus & TIoStatusOr::Status() const
```

Границы Ctags · строки 287–290

```
289 Возвращает StatusValue
```

<a id="sym-1216586"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 294 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(const TIoStatusOr<T> & Other)
```

AST · строки 294–312

```
296 Если (&Other != this)
298   Вызывает Reset()
300   Если (Other.StatusValue.IsOk())
302     Операция — new(&Value) T(*(const T*)&Other.Value)
303     Записывает в StatusValue значение EIoErrorCode::Ok
305   Иначе
307     Записывает в StatusValue значение Other.StatusValue
311 Возвращает *this
```

<a id="sym-1216587"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 316 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(TIoStatusOr<T> && Other)
```

AST · строки 316–335

```
318 Если (&Other != this)
320   Вызывает Reset()
322   Если (Other.StatusValue.IsOk())
324     Операция — new(&Value) T(MoveTempIfPossible(*(T*)&Other.Value))
325     Записывает в Other.StatusValue значение EIoErrorCode::Unknown
326     Записывает в StatusValue значение EIoErrorCode::Ok
328   Иначе
330     Записывает в StatusValue значение Other.StatusValue
334 Возвращает *this
```

<a id="sym-1216588"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 339 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(const FIoStatus & OtherStatus)
```

AST · строки 339–347

```
341 Вызывает check(!OtherStatus.IsOk())
343 Вызывает Reset()
344 Записывает в StatusValue значение OtherStatus
346 Возвращает *this
```

<a id="sym-1216589"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 351 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(const T & OtherValue)
```

AST · строки 351–362

```
353 Если (&OtherValue != (T*)&Value)
355   Вызывает Reset()
357   Операция — new(&Value) T(OtherValue)
358   Записывает в StatusValue значение EIoErrorCode::Ok
361 Возвращает *this
```

<a id="sym-1216590"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 366 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(T && OtherValue)
```

AST · строки 366–377

```
368 Если (&OtherValue != (T*)&Value)
370   Вызывает Reset()
372   Операция — new(&Value) T(MoveTempIfPossible(OtherValue))
373   Записывает в StatusValue значение EIoErrorCode::Ok
376 Возвращает *this
```

<a id="sym-1216591"></a>

## TIoStatusOr::TIoStatusOr

Source/Runtime/Core/Public/IO/IoStatus.h, строка 381 · function

```
TIoStatusOr::TIoStatusOr(const TIoStatusOr<U> & Other)
```

AST · строки 381–388

```
382 Инициализирует — : StatusValue(Other.StatusValue)
384 Если (StatusValue.IsOk())
386   Операция — new(&Value) T(*(const U*)&Other.Value)
```

<a id="sym-1216592"></a>

## TIoStatusOr::operator =

Source/Runtime/Core/Public/IO/IoStatus.h, строка 392 · function

```
TIoStatusOr<T> & TIoStatusOr::operator =(const TIoStatusOr<U> & Other)
```

Границы Ctags · строки 392–407

```
394 Вызывает Reset()
396 Если (Other.StatusValue.IsOk())
398   Операция — new(&Value) T(*(const U*)&Other.Value)
399   Записывает в StatusValue значение EIoErrorCode::Ok
401 Иначе
403   Записывает в StatusValue значение Other.StatusValue
406 Возвращает *this
```

<a id="sym-1216593"></a>

## FPackageId::FPackageId

Source/Runtime/Core/Public/IO/PackageId.h, строка 23 · function

```
FPackageId::FPackageId(uint64 InId)
```

AST · строки 23–23

```
23 Инициализирует — : Id(InId)
23 Пустое тело функции.
```

<a id="sym-1216594"></a>

## FPackageId::FPackageId

Source/Runtime/Core/Public/IO/PackageId.h, строка 26 · prototype

```
FPackageId::FPackageId()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216595"></a>

## FPackageId::FromName

Source/Runtime/Core/Public/IO/PackageId.h, строка 28 · prototype

```
FPackageId FPackageId::FromName(const FName & Name)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194401)

<a id="sym-1216596"></a>

## FPackageId::FromValue

Source/Runtime/Core/Public/IO/PackageId.h, строка 30 · function

```
FPackageId FPackageId::FromValue(const uint64 Value)
```

Возвращает результат FPackageId с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FPackageId(Value)
```

<a id="sym-1216597"></a>

## FPackageId::IsValid

Source/Runtime/Core/Public/IO/PackageId.h, строка 35 · function

```
bool FPackageId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда InvalidId.

AST · строки 35–38

```
37 Возвращает Id != InvalidId
```

<a id="sym-1216598"></a>

## FPackageId::Value

Source/Runtime/Core/Public/IO/PackageId.h, строка 40 · function

```
uint64 FPackageId::Value() const
```

AST · строки 40–43

```
42 Возвращает Id
```

<a id="sym-1216599"></a>

## FPackageId::operator <

Source/Runtime/Core/Public/IO/PackageId.h, строка 45 · function

```
bool FPackageId::operator <(FPackageId Other) const
```

Результат определяет оператор < для левого операнда Id и правого операнда Other.Id.

AST · строки 45–48

```
47 Возвращает Id < Other.Id
```

<a id="sym-1216600"></a>

## FPackageId::operator ==

Source/Runtime/Core/Public/IO/PackageId.h, строка 50 · function

```
bool FPackageId::operator ==(FPackageId Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 50–53

```
52 Возвращает Id == Other.Id
```

<a id="sym-1216601"></a>

## FPackageId::operator !=

Source/Runtime/Core/Public/IO/PackageId.h, строка 55 · function

```
bool FPackageId::operator !=(FPackageId Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 55–58

```
57 Возвращает Id != Other.Id
```

<a id="sym-1216602"></a>

## GetTypeHash

Source/Runtime/Core/Public/IO/PackageId.h, строка 60 · function

```
uint32 GetTypeHash(const FPackageId & In)
```

Возвращает результат uint32 с аргументами In.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает uint32(In.Id)
```

<a id="sym-1216603"></a>

## FPackageId::GetName

Source/Runtime/Core/Public/IO/PackageId.h, строка 72 · prototype

```
FName FPackageId::GetName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194402)

<a id="sym-1216604"></a>

## LexToString

Source/Runtime/Core/Public/IO/PackageId.h, строка 76 · prototype

```
FString LexToString(const FPackageId & PackageId)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194406)

<a id="sym-1216605"></a>

## LexFromString

Source/Runtime/Core/Public/IO/PackageId.h, строка 77 · prototype

```
void LexFromString(FPackageId & Out,FStringView String)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194407)

<a id="sym-1216606"></a>

## LexFromString

Source/Runtime/Core/Public/IO/PackageId.h, строка 78 · prototype

```
void LexFromString(FPackageId & Out,const TCHAR * String)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194408)

<a id="sym-1216607"></a>

## operator <<

Source/Runtime/Core/Public/IO/PackageId.h, строка 81 · function

```
TStringBuilderBase<CharType> & operator <<(TStringBuilderBase<CharType> & Builder,const FPackageId & PackageId)
```

Границы Ctags · строки 81–88

```
83 Вызывает Builder.Appendf(CHARTEXT(CharType, "0x%llX"), PackageId.Value())
84 Ветка препроцессора — #if WITH_PACKAGEID_NAME_MAP
85   Операция — Builder << " (" << PackageId.GetName() << ")"
87 Возвращает Builder
```

<a id="sym-1216608"></a>

## FIOSCommandLineHelper::MergeCommandlineWithSaved

Source/Runtime/Core/Public/IOS/IOSCommandLineHelper.h, строка 23 · function

```
void FIOSCommandLineHelper::MergeCommandlineWithSaved(TCHAR CommandLine[16384])
```

AST · строки 23–54

```
28 Если (CommandLine[0] == '-' || CommandLine[0] == 0)
32   Объявляет — FString CombinedCommandLine = GSavedCommandLine + CommandLine;
33   Вызывает FCString::Strncpy(CommandLine, *CombinedCommandLine, CMD_LINE_MAX)
35 Иначе
38   Объявляет — TCHAR* Space = FCString::Strchr(CommandLine, ' ');
39   Если (Space == NULL)
42     Вызывает FCString::StrncatTruncateDest(CommandLine, CMD_LINE_MAX, *GSavedCommandLine)
44   Иначе
47     Объявляет — FString AfterSpace(Space);
49     Вызывает FCString::Strncpy(Space, *GSavedCommandLine, CMD_LINE_MAX - (Space - CommandLine))
51     Вызывает FCString::StrncatTruncateDest(CommandLine, CMD_LINE_MAX, *AfterSpace)
```

<a id="sym-1216609"></a>

## FIOSCommandLineHelper::TryReadCommandLineFile

Source/Runtime/Core/Public/IOS/IOSCommandLineHelper.h, строка 56 · function

```
bool FIOSCommandLineHelper::TryReadCommandLineFile(const FString & CommandLineFilePath)
```

AST с фрагментами · строки 56–84

```
58 Объявляет — bool bHasFile = false;
62 Объявляет — FILE* CommandLineFile = fopen(TCHAR_TO_UTF8(*CommandLineFilePath), "r");
63 Если (CommandLineFile)
65   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Checking for command line in %s... FOUND!") LINE_TERMINATOR, *CommandLineFilePath)
66   Объявляет — UTF8CHAR CommandLine[CMD_LINE_MAX];
67   Если (fgets((char*)CommandLine, CMD_LINE_MAX, CommandLineFile))
70     Объявляет — int32 CommandLineLength = FUtf8StringView{CommandLine}.TrimEnd().Len();
71     Записывает в CommandLine[CommandLineLength] значение '\0'
73     Вызывает FCommandLine::Append(StringCast<TCHAR>(CommandLine, CommandLineLength + 1).Get())
75   Вызывает fclose(CommandLineFile)
76   Записывает в bHasFile значение true
78 Иначе
80   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Checking for command line in %s... NOT FOUND!") LINE_TERMINATOR, *CommandLineFilePath)
83 Возвращает bHasFile
```

<a id="sym-1216610"></a>

## FIOSCommandLineHelper::InitCommandArgs

Source/Runtime/Core/Public/IOS/IOSCommandLineHelper.h, строка 86 · function

```
void FIOSCommandLineHelper::InitCommandArgs(FString AdditionalCommandArgs)
```

AST с фрагментами · строки 86–140

```
89 Вызывает FCommandLine::Set(TEXT(""))
92 Объявляет — FString BundleCommandLineFilePath = FString([[NSBundle mainBundle] bundlePath]) + TEXT("/uecommandline.txt");
95 Объявляет — FString DocumentsCommandLineFilePath = FString([NSSearchPathForDirectoriesInDomains(NSDocumentDirectory, NSUserDomainMask, YES) objectAtIndex:0]) + TEXT("/uecommandline.txt");
97 Ветка препроцессора — #if UE_BUILD_SHIPPING
98   Объявляет — bool bIsTestFlightOrInternal = [[[[NSBundle mainBundle] appStoreReceiptURL] lastPathComponent] isEqualToString: @"sandboxReceipt"];
99   Ветка препроцессора — #else
100     Объявляет — bool bIsTestFlightOrInternal = YES;
103 Ветка препроцессора — #if ENABLE_PGO_PROFILE
105   Записывает в bIsTestFlightOrInternal значение YES
108 Объявляет — bool bFoundDocumentsCommandLine = bIsTestFlightOrInternal && TryReadCommandLineFile(DocumentsCommandLineFilePath);
109 Если (!bFoundDocumentsCommandLine)
111   Вызывает TryReadCommandLineFile(BundleCommandLineFilePath)
114 Объявляет — FString ReplacementCL, AppendCL;
115 Объявляет — bool bHasReplacementCL = FPlatformMisc::GetStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("ReplacementCL"), ReplacementCL);
116 Объявляет — bool bHasAppendCL = FPlatformMisc::GetStoredValue(TEXT(""), TEXT("IOSCommandLine"), TEXT("AppendCL"), AppendCL);
118 Если (bHasReplacementCL)
120   Вызывает FCommandLine::Set(*ReplacementCL)
123 Если (bHasAppendCL)
125   Вызывает FCommandLine::Append(TEXT(" "))
126   Вызывает FCommandLine::Append(*AppendCL)
129 Если (!AdditionalCommandArgs.IsEmpty() && !FChar::IsWhitespace(AdditionalCommandArgs[0]))
131   Вызывает FCommandLine::Append(TEXT(" "))
132   Вызывает FCommandLine::Append(*AdditionalCommandArgs)
136 Вызывает FCommandLine::Append(TEXT(" "))
137 Вызывает FCommandLine::Append(*GSavedCommandLine)
139 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Combined iOS Commandline: %s") LINE_TERMINATOR, FCommandLine::Get())
```

<a id="sym-1216611"></a>

## FIOSErrorOutputDevice::FIOSErrorOutputDevice

Source/Runtime/Core/Public/IOS/IOSErrorOutputDevice.h, строка 12 · prototype

```
FIOSErrorOutputDevice::FIOSErrorOutputDevice()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194449)

Комментарий исходника

```
Constructor, initializing member variables
```

<a id="sym-1216612"></a>

## FIOSErrorOutputDevice::Serialize

Source/Runtime/Core/Public/IOS/IOSErrorOutputDevice.h, строка 20 · prototype

```
void FIOSErrorOutputDevice::Serialize(const TCHAR * Msg,ELogVerbosity::Type Verbosity,const class FName & Category)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194450)

Комментарий исходника

```
Serializes the passed in data unless the current event is suppressed.

@param	Data	Text to log
@param	Event	Event name used for suppression purposes
```

<a id="sym-1216613"></a>

## FIOSErrorOutputDevice::HandleError

Source/Runtime/Core/Public/IOS/IOSErrorOutputDevice.h, строка 26 · prototype

```
void FIOSErrorOutputDevice::HandleError()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194451)

Комментарий исходника

```
Error handling function that is being called from within the system wide global
error handler, e.g. using structured exception handling on the PC.
```

<a id="sym-1216614"></a>

## FIOSMallocZone::FIOSMallocZone

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 16 · prototype

```
FIOSMallocZone::FIOSMallocZone(uint64 const InitialSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194452)

<a id="sym-1216615"></a>

## FIOSMallocZone::~FIOSMallocZone

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 17 · prototype

```
FIOSMallocZone::~FIOSMallocZone()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194453)

<a id="sym-1216616"></a>

## FIOSMallocZone::Malloc

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 20 · prototype

```
void * FIOSMallocZone::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194454)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1216617"></a>

## FIOSMallocZone::Realloc

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 22 · prototype

```
void * FIOSMallocZone::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194455)

<a id="sym-1216618"></a>

## FIOSMallocZone::Free

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 24 · prototype

```
void FIOSMallocZone::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194456)

<a id="sym-1216619"></a>

## FIOSMallocZone::GetAllocationSize

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 26 · prototype

```
bool FIOSMallocZone::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194457)

<a id="sym-1216620"></a>

## FIOSMallocZone::IsInternallyThreadSafe

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 28 · prototype

```
bool FIOSMallocZone::IsInternallyThreadSafe() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194458)

<a id="sym-1216621"></a>

## FIOSMallocZone::ValidateHeap

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 30 · prototype

```
bool FIOSMallocZone::ValidateHeap()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194459)

<a id="sym-1216622"></a>

## FIOSMallocZone::GetDescriptiveName

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 32 · prototype

```
const TCHAR * FIOSMallocZone::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194460)

<a id="sym-1216623"></a>

## FIOSMallocCrashHandler::FIOSMallocCrashHandler

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 44 · prototype

```
FIOSMallocCrashHandler::FIOSMallocCrashHandler(uint64 const InitialSize)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194461)

<a id="sym-1216624"></a>

## FIOSMallocCrashHandler::~FIOSMallocCrashHandler

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 46 · prototype

```
FIOSMallocCrashHandler::~FIOSMallocCrashHandler()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194462)

<a id="sym-1216625"></a>

## FIOSMallocCrashHandler::Enable

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 48 · prototype

```
void FIOSMallocCrashHandler::Enable(FIOSCrashContext * Context,uint32 CrashedThreadId)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194463)

<a id="sym-1216626"></a>

## FIOSMallocCrashHandler::SetContext

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 50 · prototype

```
void FIOSMallocCrashHandler::SetContext(FIOSCrashContext * Context)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194464)

<a id="sym-1216627"></a>

## FIOSMallocCrashHandler::Malloc

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 53 · prototype

```
void * FIOSMallocCrashHandler::Malloc(SIZE_T Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194465)

Комментарий исходника

```
FMalloc interface.
```

<a id="sym-1216628"></a>

## FIOSMallocCrashHandler::Realloc

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 55 · prototype

```
void * FIOSMallocCrashHandler::Realloc(void * Ptr,SIZE_T NewSize,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194466)

<a id="sym-1216629"></a>

## FIOSMallocCrashHandler::Free

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 57 · prototype

```
void FIOSMallocCrashHandler::Free(void * Ptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194467)

<a id="sym-1216630"></a>

## FIOSMallocCrashHandler::GetAllocationSize

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 59 · prototype

```
bool FIOSMallocCrashHandler::GetAllocationSize(void * Original,SIZE_T & SizeOut)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194468)

<a id="sym-1216631"></a>

## FIOSMallocCrashHandler::GetDescriptiveName

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 61 · prototype

```
const TCHAR * FIOSMallocCrashHandler::GetDescriptiveName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194469)

<a id="sym-1216632"></a>

## FIOSMallocCrashHandler::IsOnCrashedThread

Source/Runtime/Core/Public/IOS/IOSMallocZone.h, строка 64 · prototype

```
bool FIOSMallocCrashHandler::IsOnCrashedThread(void)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194470)

<a id="sym-1216633"></a>

## FIOSPlatformAffinity::GetMainGameMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 10 · prototype

```
const uint64 FIOSPlatformAffinity::GetMainGameMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194671)

<a id="sym-1216634"></a>

## FIOSPlatformAffinity::GetRenderingThreadMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 11 · prototype

```
const uint64 FIOSPlatformAffinity::GetRenderingThreadMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194672)

<a id="sym-1216635"></a>

## FIOSPlatformAffinity::GetRTHeartBeatMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 12 · prototype

```
const uint64 FIOSPlatformAffinity::GetRTHeartBeatMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194673)

<a id="sym-1216636"></a>

## FIOSPlatformAffinity::GetPoolThreadMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 13 · prototype

```
const uint64 FIOSPlatformAffinity::GetPoolThreadMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194674)

<a id="sym-1216637"></a>

## FIOSPlatformAffinity::GetTaskGraphThreadMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 14 · prototype

```
const uint64 FIOSPlatformAffinity::GetTaskGraphThreadMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194675)

<a id="sym-1216638"></a>

## FIOSPlatformAffinity::GetNoAffinityMask

Source/Runtime/Core/Public/IOS/IOSPlatformAffinity.h, строка 15 · prototype

```
const uint64 FIOSPlatformAffinity::GetNoAffinityMask()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194676)

<a id="sym-1216639"></a>

## FIOSApplicationInfo::Init

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 28 · prototype

```
void FIOSApplicationInfo::Init()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194482)

<a id="sym-1216640"></a>

## FIOSApplicationInfo::~FIOSApplicationInfo

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 30 · prototype

```
FIOSApplicationInfo::~FIOSApplicationInfo()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194483)

<a id="sym-1216641"></a>

## FIOSApplicationInfo::RunGUID

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 32 · prototype

```
FGuid FIOSApplicationInfo::RunGUID()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194484)

<a id="sym-1216642"></a>

## FIOSApplicationInfo::TemporaryCrashReportFolder

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 34 · prototype

```
FString FIOSApplicationInfo::TemporaryCrashReportFolder()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194485)

<a id="sym-1216643"></a>

## FIOSApplicationInfo::TemporaryCrashReportName

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 35 · prototype

```
FString FIOSApplicationInfo::TemporaryCrashReportName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194486)

<a id="sym-1216644"></a>

## FIOSCrashContext::FIOSCrashContext

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 79 · prototype

```
FIOSCrashContext::FIOSCrashContext(ECrashContextType InType,const TCHAR * InErrorMessage)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194475)

Комментарий исходника

```
Constructor
```

<a id="sym-1216645"></a>

## FIOSCrashContext::CopyMinidump

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 82 · prototype

```
void FIOSCrashContext::CopyMinidump(char const * OutputPath,char const * InputPath) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194476)

Комментарий исходника

```
Copies the PLCrashReporter minidump
```

<a id="sym-1216646"></a>

## FIOSCrashContext::GenerateInfoInFolder

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 85 · prototype

```
void FIOSCrashContext::GenerateInfoInFolder(char const * const InfoFolder,bool bIsEnsure=false) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194478)

Комментарий исходника

```
Generates the ensure/crash info into the given folder
```

<a id="sym-1216647"></a>

## FIOSCrashContext::GenerateCrashInfo

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 88 · prototype

```
void FIOSCrashContext::GenerateCrashInfo() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194479)

Комментарий исходника

```
Generates information for crash reporter
```

<a id="sym-1216648"></a>

## FIOSCrashContext::GenerateEnsureInfo

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 91 · prototype

```
void FIOSCrashContext::GenerateEnsureInfo() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194480)

Комментарий исходника

```
Generates information for ensures sent via the CrashReporter
```

<a id="sym-1216649"></a>

## FIOSCrashContext::CreateCrashFolder

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 94 · prototype

```
FString FIOSCrashContext::CreateCrashFolder() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194643)

Комментарий исходника

```
Creates the crash folder
```

<a id="sym-1216650"></a>

## FIOSCrashContext::SetGenerateScreenshotFunc

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 96 · prototype

```
void FIOSCrashContext::SetGenerateScreenshotFunc(const TFunction<void (char const * const InfoFolder)> & InGenerateScreenshotFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1216651"></a>

## FIOSCrashContext::AddPlatformSpecificProperties

Source/Runtime/Core/Public/IOS/IOSPlatformCrashContext.h, строка 100 · prototype

```
void FIOSCrashContext::AddPlatformSpecificProperties() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194481)

Комментарий исходника

```
Serializes platform specific properties to the buffer.
```

<a id="sym-1216652"></a>

## FIOSPlatformFile::NormalizeFilename

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 18 · prototype

```
FString FIOSPlatformFile::NormalizeFilename(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194504)

<a id="sym-1216653"></a>

## FIOSPlatformFile::NormalizeDirectory

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 19 · prototype

```
FString FIOSPlatformFile::NormalizeDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194505)

<a id="sym-1216654"></a>

## FIOSPlatformFile::FIOSPlatformFile

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 22 · prototype

```
FIOSPlatformFile::FIOSPlatformFile()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194530)

<a id="sym-1216655"></a>

## FIOSPlatformFile::FileExists

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 26 · prototype

```
bool FIOSPlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194508)

<a id="sym-1216656"></a>

## FIOSPlatformFile::FileSize

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 27 · prototype

```
int64 FIOSPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194509)

<a id="sym-1216657"></a>

## FIOSPlatformFile::DeleteFile

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 28 · prototype

```
bool FIOSPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194510)

<a id="sym-1216658"></a>

## FIOSPlatformFile::IsReadOnly

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 29 · prototype

```
bool FIOSPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194511)

<a id="sym-1216659"></a>

## FIOSPlatformFile::MoveFile

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 30 · prototype

```
bool FIOSPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194512)

<a id="sym-1216660"></a>

## FIOSPlatformFile::SetReadOnly

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 31 · prototype

```
bool FIOSPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194513)

<a id="sym-1216661"></a>

## FIOSPlatformFile::GetTimeStamp

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 33 · prototype

```
FDateTime FIOSPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194514)

<a id="sym-1216662"></a>

## FIOSPlatformFile::SetTimeStamp

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 34 · prototype

```
void FIOSPlatformFile::SetTimeStamp(const TCHAR * Filename,const FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194515)

<a id="sym-1216663"></a>

## FIOSPlatformFile::GetAccessTimeStamp

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 35 · prototype

```
FDateTime FIOSPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194516)

<a id="sym-1216664"></a>

## FIOSPlatformFile::GetFilenameOnDisk

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 36 · prototype

```
FString FIOSPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194517)

<a id="sym-1216665"></a>

## FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 38 · prototype

```
FString FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194506)

<a id="sym-1216666"></a>

## FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 39 · prototype

```
FString FIOSPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194507)

<a id="sym-1216667"></a>

## FIOSPlatformFile::GetStatData

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 41 · prototype

```
FFileStatData FIOSPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194518)

<a id="sym-1216668"></a>

## FIOSPlatformFile::OpenRead

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 43 · prototype

```
IFileHandle * FIOSPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194519)

<a id="sym-1216669"></a>

## FIOSPlatformFile::OpenWrite

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 44 · prototype

```
IFileHandle * FIOSPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194520)

<a id="sym-1216670"></a>

## FIOSPlatformFile::DirectoryExists

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 46 · prototype

```
bool FIOSPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194521)

<a id="sym-1216671"></a>

## FIOSPlatformFile::CreateDirectory

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 47 · prototype

```
bool FIOSPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194522)

<a id="sym-1216672"></a>

## FIOSPlatformFile::DeleteDirectory

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 48 · prototype

```
bool FIOSPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194523)

<a id="sym-1216673"></a>

## FIOSPlatformFile::IterateDirectory

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 50 · prototype

```
bool FIOSPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194524)

<a id="sym-1216674"></a>

## FIOSPlatformFile::IterateDirectoryStat

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 51 · prototype

```
bool FIOSPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194526)

<a id="sym-1216675"></a>

## FIOSPlatformFile::DoesCreatePublicFiles

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 53 · prototype

```
bool FIOSPlatformFile::DoesCreatePublicFiles()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194528)

<a id="sym-1216676"></a>

## FIOSPlatformFile::SetCreatePublicFiles

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 54 · prototype

```
void FIOSPlatformFile::SetCreatePublicFiles(bool bCreatePublicFilesIn)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194529)

<a id="sym-1216677"></a>

## FIOSPlatformFile::GetSharedContainerPath

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 58 · prototype

```
FString FIOSPlatformFile::GetSharedContainerPath(const TCHAR * AppGroupID)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194534)

Комментарий исходника

```
If app has a Shared File Container via the AppGroups capability, return the
path or an empty string if it's not found
```

<a id="sym-1216678"></a>

## FIOSPlatformFile::ConvertToPlatformPath

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 61 · prototype

```
FString FIOSPlatformFile::ConvertToPlatformPath(const FString & Filename,bool bForWrite,bool bIsPublicWrite)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194532)

<a id="sym-1216679"></a>

## FIOSPlatformFile::OpenFileForMemMap

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 62 · prototype

```
int32 FIOSPlatformFile::OpenFileForMemMap(const FString & NormalizedFilename,EOpenMappedFlags OpenOptions,FString & OutFinalPath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194533)

<a id="sym-1216680"></a>

## FIOSPlatformFile::IterateDirectoryCommon

Source/Runtime/Core/Public/IOS/IOSPlatformFile.h, строка 65 · prototype

```
bool FIOSPlatformFile::IterateDirectoryCommon(const TCHAR * Directory,const TFunctionRef<bool (struct dirent *)> & Visitor)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194531)

<a id="sym-1216681"></a>

## FIOSPlatformMemory::OnOutOfMemory

Source/Runtime/Core/Public/IOS/IOSPlatformMemory.h, строка 18 · prototype

```
void FIOSPlatformMemory::OnOutOfMemory(uint64 Size,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194536)

Комментарий исходника

```
added this for now because Crashlytics doesn't properly break up different callstacks all ending in UE_LOG(LogXXX, Fatal, ...)
```

<a id="sym-1216682"></a>

## FIOSPlatformMisc::PlatformPreInit

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 27 · prototype

```
void FIOSPlatformMisc::PlatformPreInit()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194622)

<a id="sym-1216683"></a>

## FIOSPlatformMisc::PlatformInit

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 28 · prototype

```
void FIOSPlatformMisc::PlatformInit()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194539)

<a id="sym-1216684"></a>

## FIOSPlatformMisc::PlatformTearDown

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 29 · prototype

```
void FIOSPlatformMisc::PlatformTearDown()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194540)

<a id="sym-1216685"></a>

## FIOSPlatformMisc::PlatformHandleSplashScreen

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 30 · prototype

```
void FIOSPlatformMisc::PlatformHandleSplashScreen(bool ShowSplashScreen=false)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194542)

<a id="sym-1216686"></a>

## FIOSPlatformMisc::GetPlatformFeaturesModuleName

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 31 · prototype

```
const TCHAR * FIOSPlatformMisc::GetPlatformFeaturesModuleName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194541)

<a id="sym-1216687"></a>

## FIOSPlatformMisc::GetMaxPathLength

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 33 · function

```
int32 FIOSPlatformMisc::GetMaxPathLength()
```

AST · строки 33–36

```
35 Возвращает IOS_MAX_PATH
```

<a id="sym-1216688"></a>

## FIOSPlatformMisc::AllowThreadHeartBeat

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 38 · prototype

```
bool FIOSPlatformMisc::AllowThreadHeartBeat()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194544)

<a id="sym-1216689"></a>

## FIOSPlatformMisc::MessageBoxExt

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 40 · prototype

```
EAppReturnType::Type FIOSPlatformMisc::MessageBoxExt(EAppMsgType::Type MsgType,const TCHAR * Text,const TCHAR * Caption)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194546)

<a id="sym-1216690"></a>

## FIOSPlatformMisc::SetMemoryWarningHandler

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 41 · prototype

```
void FIOSPlatformMisc::SetMemoryWarningHandler(void (* Handler)(const FGenericMemoryWarningContext & Context))
```

Реализация для этой записи пока не установлена.

<a id="sym-1216691"></a>

## FIOSPlatformMisc::HasMemoryWarningHandler

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 42 · prototype

```
bool FIOSPlatformMisc::HasMemoryWarningHandler()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194569)

<a id="sym-1216692"></a>

## FIOSPlatformMisc::HasPlatformFeature

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 43 · prototype

```
bool FIOSPlatformMisc::HasPlatformFeature(const TCHAR * FeatureName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194562)

<a id="sym-1216693"></a>

## FIOSPlatformMisc::SetStoredValue

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 44 · prototype

```
bool FIOSPlatformMisc::SetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,const FString & InValue)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194624)

<a id="sym-1216694"></a>

## FIOSPlatformMisc::GetStoredValue

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 45 · prototype

```
bool FIOSPlatformMisc::GetStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName,FString & OutValue)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194625)

<a id="sym-1216695"></a>

## FIOSPlatformMisc::DeleteStoredValue

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 46 · prototype

```
bool FIOSPlatformMisc::DeleteStoredValue(const FString & InStoreId,const FString & InSectionName,const FString & InKeyName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194626)

<a id="sym-1216696"></a>

## FIOSPlatformMisc::DeleteStoredSection

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 47 · prototype

```
bool FIOSPlatformMisc::DeleteStoredSection(const FString & InStoreId,const FString & InSectionName)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194627)

<a id="sym-1216697"></a>

## FIOSPlatformMisc::GetValidTargetPlatforms

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 48 · prototype

```
void FIOSPlatformMisc::GetValidTargetPlatforms(class TArray<class FString> & TargetPlatformNames)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194605)

<a id="sym-1216698"></a>

## FIOSPlatformMisc::GamePersistentDownloadDir

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 49 · prototype

```
const TCHAR * FIOSPlatformMisc::GamePersistentDownloadDir()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194545)

<a id="sym-1216699"></a>

## FIOSPlatformMisc::HasSeparateChannelForDebugOutput

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 50 · prototype

```
bool FIOSPlatformMisc::HasSeparateChannelForDebugOutput()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194630)

<a id="sym-1216700"></a>

## FIOSPlatformMisc::RequestExit

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 52 · prototype

```
void FIOSPlatformMisc::RequestExit(bool Force,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194631)

<a id="sym-1216701"></a>

## FIOSPlatformMisc::RequestExitWithStatus

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 53 · prototype

```
void FIOSPlatformMisc::RequestExitWithStatus(bool Force,uint8 ReturnCode,const TCHAR * CallSite=nullptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194632)

<a id="sym-1216702"></a>

## FIOSPlatformMisc::GetAudioVolume

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 56 · prototype

```
int FIOSPlatformMisc::GetAudioVolume()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194547)

<a id="sym-1216703"></a>

## FIOSPlatformMisc::AreHeadphonesPluggedIn

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 58 · prototype

```
bool FIOSPlatformMisc::AreHeadphonesPluggedIn()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194549)

<a id="sym-1216704"></a>

## FIOSPlatformMisc::GetBatteryLevel

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 59 · prototype

```
int FIOSPlatformMisc::GetBatteryLevel()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194550)

<a id="sym-1216705"></a>

## FIOSPlatformMisc::IsRunningOnBattery

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 60 · prototype

```
bool FIOSPlatformMisc::IsRunningOnBattery()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194553)

<a id="sym-1216706"></a>

## FIOSPlatformMisc::GetDeviceTemperatureLevel

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 61 · prototype

```
float FIOSPlatformMisc::GetDeviceTemperatureLevel()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194554)

<a id="sym-1216707"></a>

## FIOSPlatformMisc::GetDeviceThermalState

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 62 · prototype

```
EDeviceThermalState FIOSPlatformMisc::GetDeviceThermalState()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194555)

<a id="sym-1216708"></a>

## FIOSPlatformMisc::GetDeviceOrientation

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 63 · prototype

```
EDeviceScreenOrientation FIOSPlatformMisc::GetDeviceOrientation()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194560)

<a id="sym-1216709"></a>

## FIOSPlatformMisc::SetAllowedDeviceOrientation

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 64 · prototype

```
void FIOSPlatformMisc::SetAllowedDeviceOrientation(EDeviceScreenOrientation NewAllowedDeviceOrientation)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194561)

<a id="sym-1216710"></a>

## FIOSPlatformMisc::GetDeviceVolume

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 65 · prototype

```
int32 FIOSPlatformMisc::GetDeviceVolume()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194548)

<a id="sym-1216711"></a>

## FIOSPlatformMisc::SetBrightness

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 66 · prototype

```
void FIOSPlatformMisc::SetBrightness(float Brightness)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194552)

<a id="sym-1216712"></a>

## FIOSPlatformMisc::GetBrightness

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 67 · prototype

```
float FIOSPlatformMisc::GetBrightness()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194551)

<a id="sym-1216713"></a>

## FIOSPlatformMisc::SupportsBrightness

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 68 · function

```
bool FIOSPlatformMisc::SupportsBrightness()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1216714"></a>

## FIOSPlatformMisc::IsInLowPowerMode

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 69 · prototype

```
bool FIOSPlatformMisc::IsInLowPowerMode()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194556)

<a id="sym-1216715"></a>

## FIOSPlatformMisc::IsDesignedForIpadOnVisionOS

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 73 · prototype

```
bool FIOSPlatformMisc::IsDesignedForIpadOnVisionOS()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194557)

Комментарий исходника

```
These two functions can be used to see if we're in designed for ipad mode explicltly
on vision os or mac. This check may not be valid in the future, but will do the trick for now
```

<a id="sym-1216716"></a>

## FIOSPlatformMisc::IsDesignedForIpadOnMacOS

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 74 · prototype

```
bool FIOSPlatformMisc::IsDesignedForIpadOnMacOS()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194558)

<a id="sym-1216717"></a>

## FIOSPlatformMisc::RegisterForRemoteNotifications

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 77 · prototype

```
void FIOSPlatformMisc::RegisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194590)

Комментарий исходника

```
Notifications
```

<a id="sym-1216718"></a>

## FIOSPlatformMisc::IsRegisteredForRemoteNotifications

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 78 · prototype

```
bool FIOSPlatformMisc::IsRegisteredForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194592)

<a id="sym-1216719"></a>

## FIOSPlatformMisc::UnregisterForRemoteNotifications

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 79 · prototype

```
void FIOSPlatformMisc::UnregisterForRemoteNotifications()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194594)

<a id="sym-1216720"></a>

## FIOSPlatformMisc::IsAllowedRemoteNotifications

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 82 · prototype

```
bool FIOSPlatformMisc::IsAllowedRemoteNotifications()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194593)

Комментарий исходника

```
Check if notifications are allowed if min iOS version is < 10
```

<a id="sym-1216721"></a>

## FIOSPlatformMisc::GetNotificationAuthorizationStatus

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 93 · prototype

```
EIOSAuthNotificationStatus FIOSPlatformMisc::GetNotificationAuthorizationStatus()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194595)

<a id="sym-1216722"></a>

## FIOSPlatformMisc::GetPendingActivationProtocol

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 95 · prototype

```
FString FIOSPlatformMisc::GetPendingActivationProtocol()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194596)

<a id="sym-1216723"></a>

## FIOSPlatformMisc::IsEntitlementEnabled

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 97 · prototype

```
bool FIOSPlatformMisc::IsEntitlementEnabled(const char * EntitlementToCheck)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194604)

<a id="sym-1216724"></a>

## FIOSPlatformMisc::GetPlatformChunkInstall

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 99 · prototype

```
class:IPlatformChunkInstall * FIOSPlatformMisc::GetPlatformChunkInstall()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194578)

<a id="sym-1216725"></a>

## FIOSPlatformMisc::SupportsForceTouchInput

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 101 · prototype

```
bool FIOSPlatformMisc::SupportsForceTouchInput()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194579)

<a id="sym-1216726"></a>

## FIOSPlatformMisc::PrepareMobileHaptics

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 103 · prototype

```
void FIOSPlatformMisc::PrepareMobileHaptics(EMobileHapticsType Type)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194580)

<a id="sym-1216727"></a>

## FIOSPlatformMisc::TriggerMobileHaptics

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 104 · prototype

```
void FIOSPlatformMisc::TriggerMobileHaptics()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194581)

<a id="sym-1216728"></a>

## FIOSPlatformMisc::ReleaseMobileHaptics

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 105 · prototype

```
void FIOSPlatformMisc::ReleaseMobileHaptics()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194582)

<a id="sym-1216729"></a>

## FIOSPlatformMisc::ShareURL

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 107 · prototype

```
void FIOSPlatformMisc::ShareURL(const FString & URL,const FText & Description,int32 LocationHintX,int32 LocationHintY)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194583)

<a id="sym-1216730"></a>

## FIOSPlatformMisc::LoadTextFileFromPlatformPackage

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 109 · prototype

```
FString FIOSPlatformMisc::LoadTextFileFromPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194584)

<a id="sym-1216731"></a>

## FIOSPlatformMisc::FileExistsInPlatformPackage

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 110 · prototype

```
bool FIOSPlatformMisc::FileExistsInPlatformPackage(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194585)

<a id="sym-1216732"></a>

## FIOSPlatformMisc::EnableVoiceChat

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 112 · prototype

```
void FIOSPlatformMisc::EnableVoiceChat(bool bEnable)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194586)

<a id="sym-1216733"></a>

## FIOSPlatformMisc::IsVoiceChatEnabled

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 113 · prototype

```
bool FIOSPlatformMisc::IsVoiceChatEnabled()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194587)

<a id="sym-1216734"></a>

## FIOSPlatformMisc::HasRecordPermission

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 114 · prototype

```
bool FIOSPlatformMisc::HasRecordPermission()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194588)

<a id="sym-1216735"></a>

## FIOSPlatformMisc::GetMicrophonePermissionStatus

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 128 · prototype

```
EIOSAuthMicrophonePermissionStatus FIOSPlatformMisc::GetMicrophonePermissionStatus()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194589)

<a id="sym-1216736"></a>

## FIOSPlatformMisc::GetDefaultStackSize

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 131 · prototype

```
int FIOSPlatformMisc::GetDefaultStackSize()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194567)

Комментарий исходника

```
Platform specific
```

<a id="sym-1216737"></a>

## FIOSPlatformMisc::HandleLowMemoryWarning

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 132 · prototype

```
void FIOSPlatformMisc::HandleLowMemoryWarning()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194570)

<a id="sym-1216738"></a>

## FIOSPlatformMisc::IsPackagedForDistribution

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 133 · prototype

```
bool FIOSPlatformMisc::IsPackagedForDistribution()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194571)

<a id="sym-1216739"></a>

## FIOSPlatformMisc::GetDeviceId

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 138 · prototype

```
FString FIOSPlatformMisc::GetDeviceId()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194572)

Комментарий исходника

```
Implemented using UIDevice::identifierForVendor,
so all the caveats that apply to that API call apply here.
```

<a id="sym-1216740"></a>

## FIOSPlatformMisc::GetOSVersion

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 139 · prototype

```
FString FIOSPlatformMisc::GetOSVersion()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194573)

<a id="sym-1216741"></a>

## FIOSPlatformMisc::GetUniqueAdvertisingId

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 140 · prototype

```
FString FIOSPlatformMisc::GetUniqueAdvertisingId()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194577)

<a id="sym-1216742"></a>

## FIOSPlatformMisc::GetDiskTotalAndFreeSpace

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 144 · prototype

```
bool FIOSPlatformMisc::GetDiskTotalAndFreeSpace(const FString & InPath,uint64 & OutTotalNumberOfBytes,uint64 & OutNumberOfFreeBytes,bool bInIncludeFreeable=true)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194574)

Комментарий исходника

```
bInIncludeFreeable determines whether to use the "Important" iOS free space value or the actual free space (Capacity).
The "Important" value is almost certainly what you want - but it's slow (upwards of 100ms).
```

<a id="sym-1216743"></a>

## FIOSPlatformMisc::RequestStoreReview

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 146 · prototype

```
void FIOSPlatformMisc::RequestStoreReview()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194575)

<a id="sym-1216744"></a>

## FIOSPlatformMisc::IsUpdateAvailable

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 148 · prototype

```
bool FIOSPlatformMisc::IsUpdateAvailable()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194576)

<a id="sym-1216745"></a>

## FIOSPlatformMisc::GetIOSDeviceType

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 220 · prototype

```
EIOSDevice FIOSPlatformMisc::GetIOSDeviceType()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194566)

<a id="sym-1216746"></a>

## FIOSPlatformMisc::GetDefaultDeviceProfileName

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 222 · prototype

```
const TCHAR * FIOSPlatformMisc::GetDefaultDeviceProfileName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194565)

<a id="sym-1216747"></a>

## FIOSPlatformMisc::GetCPUVendor

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 224 · prototype

```
FString FIOSPlatformMisc::GetCPUVendor()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194606)

<a id="sym-1216748"></a>

## FIOSPlatformMisc::GetCPUBrand

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 225 · prototype

```
FString FIOSPlatformMisc::GetCPUBrand()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194607)

<a id="sym-1216749"></a>

## FIOSPlatformMisc::GetOSVersions

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 226 · prototype

```
void FIOSPlatformMisc::GetOSVersions(FString & out_OSVersionLabel,FString & out_OSSubVersionLabel)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194608)

<a id="sym-1216750"></a>

## FIOSPlatformMisc::IOSVersionCompare

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 227 · prototype

```
int32 FIOSPlatformMisc::IOSVersionCompare(uint8 Major,uint8 Minor,uint8 Revision)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194609)

<a id="sym-1216751"></a>

## FIOSPlatformMisc::GetProjectVersion

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 228 · prototype

```
FString FIOSPlatformMisc::GetProjectVersion()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194610)

<a id="sym-1216752"></a>

## FIOSPlatformMisc::GetBuildNumber

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 229 · prototype

```
FString FIOSPlatformMisc::GetBuildNumber()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194611)

<a id="sym-1216753"></a>

## FIOSPlatformMisc::IsBackgroundAppRefreshAvailable

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 234 · prototype

```
bool FIOSPlatformMisc::IsBackgroundAppRefreshAvailable()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194612)

Комментарий исходника

```
@return true if the app is able to refresh in the background
```

<a id="sym-1216754"></a>

## FIOSPlatformMisc::OpenAppNotificationSettings

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 239 · prototype

```
void FIOSPlatformMisc::OpenAppNotificationSettings()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194613)

Комментарий исходника

```
Open the Settings app at the Notification page for this app.
```

<a id="sym-1216755"></a>

## FIOSPlatformMisc::OpenAppCustomSettings

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 244 · prototype

```
void FIOSPlatformMisc::OpenAppCustomSettings()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194614)

Комментарий исходника

```
Open the app's custom settings in the Settings App.
```

<a id="sym-1216756"></a>

## FIOSPlatformMisc::SetGracefulTerminationHandler

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 246 · prototype

```
void FIOSPlatformMisc::SetGracefulTerminationHandler()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194628)

<a id="sym-1216757"></a>

## FIOSPlatformMisc::SetCrashHandler

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 247 · prototype

```
void FIOSPlatformMisc::SetCrashHandler(void (* CrashHandler)(const FGenericCrashContext & Context))
```

[Разбор связанной реализации](symbols-1195.md#sym-1194629)

<a id="sym-1216758"></a>

## FIOSPlatformMisc::SupportsDeviceCheckToken

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 249 · function

```
bool FIOSPlatformMisc::SupportsDeviceCheckToken()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 249–252

```
251 Возвращает true
```

<a id="sym-1216759"></a>

## FIOSPlatformMisc::RequestDeviceCheckToken

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 254 · prototype

```
bool FIOSPlatformMisc::RequestDeviceCheckToken(TFunction<void (const TArray<uint8> &)> QuerySucceededFunc,TFunction<void (const FString &,const FString &)> QueryFailedFunc)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194615)

<a id="sym-1216760"></a>

## FIOSPlatformMisc::ChooseHDRDeviceAndColorGamut

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 257 · function

```
void FIOSPlatformMisc::ChooseHDRDeviceAndColorGamut(uint32 DeviceId,uint32 DisplayNitLevel,EDisplayOutputFormat & OutputDevice,EDisplayColorGamut & ColorGamut)
```

AST · строки 257–262

```
260 Записывает в OutputDevice значение EDisplayOutputFormat::HDR_LinearEXR
261 Записывает в ColorGamut значение EDisplayColorGamut::sRGB_D65
```

<a id="sym-1216761"></a>

## FIOSPlatformMisc::GetVirtualKeyboardInputHeight

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 264 · prototype

```
float FIOSPlatformMisc::GetVirtualKeyboardInputHeight()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194646)

<a id="sym-1216762"></a>

## FIOSPlatformMisc::GetMaxRefreshRate

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 266 · prototype

```
int32 FIOSPlatformMisc::GetMaxRefreshRate()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194633)

<a id="sym-1216763"></a>

## FIOSPlatformMisc::GPUAssert

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 269 · prototype

```
FORCENOINLINE CA_NO_RETURN void FIOSPlatformMisc::GPUAssert()
```

Комментарий исходника

```
added these for now because Crashlytics doesn't properly break up different callstacks all ending in UE_LOG(LogXXX, Fatal, ...)
```

<a id="sym-1216764"></a>

## FIOSPlatformMisc::MetalAssert

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 270 · prototype

```
FORCENOINLINE CA_NO_RETURN void FIOSPlatformMisc::MetalAssert()
```

Реализация для этой записи пока не установлена.

<a id="sym-1216765"></a>

## FIOSPlatformMisc::CPUHasHwCrcSupport

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 272 · prototype

```
bool FIOSPlatformMisc::CPUHasHwCrcSupport()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194638)

<a id="sym-1216766"></a>

## FIOSPlatformMisc::CPUHasHwAesSupport

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 273 · prototype

```
bool FIOSPlatformMisc::CPUHasHwAesSupport()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194639)

<a id="sym-1216767"></a>

## FIOSPlatformMisc::GetDiscardableCacheDir

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 275 · prototype

```
FString FIOSPlatformMisc::GetDiscardableCacheDir()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194640)

<a id="sym-1216768"></a>

## FIOSPlatformMisc::IsConsoleOpen

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 278 · prototype

```
bool FIOSPlatformMisc::IsConsoleOpen()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194641)

<a id="sym-1216769"></a>

## FIOSPlatformMisc::GetConfigRuleVars

Source/Runtime/Core/Public/IOS/IOSPlatformMisc.h, строка 281 · prototype

```
const class TMap & FIOSPlatformMisc::GetConfigRuleVars()
```

Реализация для этой записи пока не установлена.

<a id="sym-1216770"></a>

## FIOSPlatformOutputDevices::GetLog

Source/Runtime/Core/Public/IOS/IOSPlatformOutputDevices.h, строка 13 · prototype

```
FOutputDevice * FIOSPlatformOutputDevices::GetLog()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194647)

<a id="sym-1216771"></a>

## FIOSOutputDeviceFile::FIOSOutputDeviceFile

Source/Runtime/Core/Public/IOS/IOSPlatformOutputDevices.h, строка 22 · prototype

```
FIOSOutputDeviceFile::FIOSOutputDeviceFile(const TCHAR * InFilename=nullptr,bool bDisableBackup=false,bool bAppendIfExists=false)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194648)

<a id="sym-1216772"></a>

## FIOSOutputDeviceFile::Serialize

Source/Runtime/Core/Public/IOS/IOSPlatformOutputDevices.h, строка 24 · prototype

```
void FIOSOutputDeviceFile::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category,const double Time)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194649)

<a id="sym-1216773"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 18 · function

```
UE_FORCEINLINE_HINT  FProcHandle::FProcHandle()
```

Границы Ctags · строки 18–20

```
20 Пустое тело функции.
```

<a id="sym-1216774"></a>

## FProcHandle::FProcHandle

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 23 · function

```
UE_FORCEINLINE_HINT FProcHandle::FProcHandle(HandleType Other)
```

Границы Ctags · строки 23–25

```
25 Пустое тело функции.
```

<a id="sym-1216775"></a>

## FIOSPlatformProcess::ComputerName

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 33 · prototype

```
const TCHAR * FIOSPlatformProcess::ComputerName()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194657)

<a id="sym-1216776"></a>

## FIOSPlatformProcess::BaseDir

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 34 · prototype

```
const TCHAR * FIOSPlatformProcess::BaseDir()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194658)

<a id="sym-1216777"></a>

## FIOSPlatformProcess::CreateRunnableThread

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 35 · prototype

```
FRunnableThread * FIOSPlatformProcess::CreateRunnableThread()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194659)

<a id="sym-1216778"></a>

## FIOSPlatformProcess::LaunchURL

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 36 · prototype

```
void FIOSPlatformProcess::LaunchURL(const TCHAR * URL,const TCHAR * Parms,FString * Error)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194660)

<a id="sym-1216779"></a>

## FIOSPlatformProcess::LaunchSyncURL

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 37 · prototype

```
void FIOSPlatformProcess::LaunchSyncURL(const TCHAR * URL,const TCHAR * Parms,float Timeout,FString * Error)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194661)

<a id="sym-1216780"></a>

## FIOSPlatformProcess::CanLaunchURL

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 38 · prototype

```
bool FIOSPlatformProcess::CanLaunchURL(const TCHAR * URL)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194662)

<a id="sym-1216781"></a>

## FIOSPlatformProcess::GetGameBundleId

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 39 · prototype

```
FString FIOSPlatformProcess::GetGameBundleId()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194663)

<a id="sym-1216782"></a>

## FIOSPlatformProcess::SetupGameThread

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 40 · prototype

```
void FIOSPlatformProcess::SetupGameThread()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194665)

<a id="sym-1216783"></a>

## FIOSPlatformProcess::SetupRenderThread

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 41 · prototype

```
void FIOSPlatformProcess::SetupRenderThread()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194666)

<a id="sym-1216784"></a>

## FIOSPlatformProcess::SetThreadAffinityMask

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 42 · prototype

```
void FIOSPlatformProcess::SetThreadAffinityMask(uint64 AffinityMask)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194667)

<a id="sym-1216785"></a>

## FIOSPlatformProcess::ExecutablePath

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 43 · prototype

```
const TCHAR * FIOSPlatformProcess::ExecutablePath()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194668)

<a id="sym-1216786"></a>

## FIOSPlatformProcess::ExecutableName

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 44 · prototype

```
const TCHAR * FIOSPlatformProcess::ExecutableName(bool bRemoveExtension=true)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194669)

<a id="sym-1216787"></a>

## FIOSPlatformProcess::GenerateApplicationPath

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 45 · prototype

```
FString FIOSPlatformProcess::GenerateApplicationPath(const FString & AppName,EBuildConfiguration BuildConfiguration)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194670)

<a id="sym-1216788"></a>

## FIOSPlatformProcess::SetupThread

Source/Runtime/Core/Public/IOS/IOSPlatformProcess.h, строка 48 · prototype

```
void FIOSPlatformProcess::SetupThread(int Priority)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194664)

<a id="sym-1216789"></a>

## FIOSPlatformProperties::HasEditorOnlyData

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 21 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::HasEditorOnlyData()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-1216790"></a>

## FIOSPlatformProperties::PlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 26 · function

```
UE_FORCEINLINE_HINT const char * FIOSPlatformProperties::PlatformName()
```

AST · строки 26–29

```
28 Возвращает "IOS"
```

<a id="sym-1216791"></a>

## FIOSPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 31 · function

```
UE_FORCEINLINE_HINT const char * FIOSPlatformProperties::IniPlatformName()
```

AST · строки 31–34

```
33 Возвращает "IOS"
```

<a id="sym-1216792"></a>

## FIOSPlatformProperties::GetRuntimeSettingsClassName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 36 · function

```
UE_FORCEINLINE_HINT const TCHAR * FIOSPlatformProperties::GetRuntimeSettingsClassName()
```

Возвращает результат TEXT с аргументами "/Script/IOSRuntimeSettings.IOSRuntimeSettings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("/Script/IOSRuntimeSettings.IOSRuntimeSettings")
```

<a id="sym-1216793"></a>

## FIOSPlatformProperties::IsGameOnly

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 41 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::IsGameOnly()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–44

```
43 Возвращает true
```

<a id="sym-1216794"></a>

## FIOSPlatformProperties::RequiresCookedData

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 46 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::RequiresCookedData()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1216795"></a>

## FIOSPlatformProperties::SupportsBuildTarget

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 51 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsBuildTarget(EBuildTargetType TargetType)
```

AST · строки 51–54

```
53 Возвращает (TargetType == EBuildTargetType::Game)
```

<a id="sym-1216796"></a>

## FIOSPlatformProperties::SupportsLowQualityLightmaps

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 56 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsLowQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1216797"></a>

## FIOSPlatformProperties::SupportsHighQualityLightmaps

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 61 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsHighQualityLightmaps()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-1216798"></a>

## FIOSPlatformProperties::SupportsTextureStreaming

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 66 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsTextureStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-1216799"></a>

## FIOSPlatformProperties::SupportsMemoryMappedFiles

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 71 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsMemoryMappedFiles()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–74

```
73 Возвращает true
```

<a id="sym-1216800"></a>

## FIOSPlatformProperties::SupportsMemoryMappedAudio

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 76 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsMemoryMappedAudio()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–79

```
78 Возвращает true
```

<a id="sym-1216801"></a>

## FIOSPlatformProperties::SupportsMemoryMappedAnimation

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 81 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsMemoryMappedAnimation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-1216802"></a>

## FIOSPlatformProperties::GetMemoryMappingAlignment

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 86 · function

```
UE_FORCEINLINE_HINT int64 FIOSPlatformProperties::GetMemoryMappingAlignment()
```

AST · строки 86–89

```
88 Возвращает 16384
```

<a id="sym-1216803"></a>

## FIOSPlatformProperties::GetMaxSupportedVirtualMemoryAlignment

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 91 · function

```
UE_FORCEINLINE_HINT int FIOSPlatformProperties::GetMaxSupportedVirtualMemoryAlignment()
```

AST · строки 91–94

```
93 Возвращает 16384
```

<a id="sym-1216804"></a>

## FIOSPlatformProperties::HasFixedResolution

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 96 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::HasFixedResolution()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 96–99

```
98 Возвращает true
```

<a id="sym-1216805"></a>

## FIOSPlatformProperties::AllowsFramerateSmoothing

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 101 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::AllowsFramerateSmoothing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–104

```
103 Возвращает true
```

<a id="sym-1216806"></a>

## FIOSPlatformProperties::SupportsAudioStreaming

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 106 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsAudioStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–109

```
108 Возвращает true
```

<a id="sym-1216807"></a>

## FIOSPlatformProperties::SupportsMeshLODStreaming

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 111 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsMeshLODStreaming()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1216808"></a>

## FIOSPlatformProperties::SupportsQuit

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 116 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsQuit()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-1216809"></a>

## FIOSPlatformProperties::SupportsRayTracing

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 121 · function

```
UE_FORCEINLINE_HINT bool FIOSPlatformProperties::SupportsRayTracing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 121–124

```
123 Возвращает true
```

<a id="sym-1216810"></a>

## FTVOSPlatformProperties::PlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 130 · function

```
UE_FORCEINLINE_HINT const char * FTVOSPlatformProperties::PlatformName()
```

AST · строки 130–133

```
132 Возвращает "TVOS"
```

<a id="sym-1216811"></a>

## FTVOSPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 135 · function

```
UE_FORCEINLINE_HINT const char * FTVOSPlatformProperties::IniPlatformName()
```

AST · строки 135–138

```
137 Возвращает "TVOS"
```

<a id="sym-1216812"></a>

## FVisionOSPlatformProperties::PlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 143 · function

```
UE_FORCEINLINE_HINT const char * FVisionOSPlatformProperties::PlatformName()
```

AST · строки 143–146

```
145 Возвращает "IOS"
```

<a id="sym-1216813"></a>

## FVisionOSPlatformProperties::IniPlatformName

Source/Runtime/Core/Public/IOS/IOSPlatformProperties.h, строка 148 · function

```
UE_FORCEINLINE_HINT const char * FVisionOSPlatformProperties::IniPlatformName()
```

AST · строки 148–151

```
150 Возвращает "VisionOS"
```

<a id="sym-1216814"></a>

## FBreakIterator::CreateCharacterBoundaryIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 13 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCharacterBoundaryIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1195.md#sym-1194905) · [вариант 2](symbols-1196.md#sym-1195441)

Комментарий исходника

```
Create a new instance of a break iterator designed to locate character boundary points within a string
```

<a id="sym-1216815"></a>

## FBreakIterator::CreateWordBreakIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 18 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::CreateWordBreakIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195287) · [вариант 2](symbols-1196.md#sym-1195615)

Комментарий исходника

```
Create a new instance of a break iterator designed to locate word boundary points within a string
```

<a id="sym-1216816"></a>

## FBreakIterator::CreateLineBreakIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 24 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::CreateLineBreakIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195086) · [вариант 2](symbols-1196.md#sym-1195535)

Комментарий исходника

```
Create a new instance of a break iterator designed to locate appropriate soft-wrapping points within a string
Note that these aren't newlines as such, but rather places where the line could be soft-wrapped when displaying the text
```

<a id="sym-1216817"></a>

## FBreakIterator::CreateCamelCaseBreakIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 30 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::CreateCamelCaseBreakIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1195.md#sym-1194904) · [вариант 2](symbols-1196.md#sym-1195420)

Комментарий исходника

```
Create a new instance of a break iterator which is designed to locate appropriate soft-wrapping points within a string by searching for CamelCase boundaries
This may produce odd results when used with languages which don't have a concept of cases for characters, however should be fine for parsing variable or asset names
```

<a id="sym-1216818"></a>

## FBreakIterator::GetCharacterBoundaryIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 35 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::GetCharacterBoundaryIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1195.md#sym-1194906) · [вариант 2](symbols-1196.md#sym-1195442)

Комментарий исходника

```
Get a shared instance of a character boundary break iterator
```

<a id="sym-1216819"></a>

## FBreakIterator::GetWordBreakIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 40 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::GetWordBreakIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195288) · [вариант 2](symbols-1196.md#sym-1195616)

Комментарий исходника

```
Get a shared instance of a work break iterator
```

<a id="sym-1216820"></a>

## FBreakIterator::GetLineBreakIterator

Source/Runtime/Core/Public/Internationalization/BreakIterator.h, строка 45 · prototype

```
TSharedRef<IBreakIterator> FBreakIterator::GetLineBreakIterator()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1196.md#sym-1195087) · [вариант 2](symbols-1196.md#sym-1195536)

Комментарий исходника

```
Get a new instance of a line break iterator
```

<a id="sym-1216821"></a>

## FCulture::~FCulture

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 40 · prototype

```
FCulture::~FCulture()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194714)

<a id="sym-1216822"></a>

## FCulture::Create

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 42 · prototype

```
FCultureRef FCulture::Create(TUniquePtr<FCultureImplementation> && InImplementation)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194712)

<a id="sym-1216823"></a>

## FCulture::GetDisplayName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 44 · prototype

```
const FString & FCulture::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194715)

<a id="sym-1216824"></a>

## FCulture::GetEnglishName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 46 · prototype

```
const FString & FCulture::GetEnglishName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194716)

<a id="sym-1216825"></a>

## FCulture::GetKeyboardLayoutId

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 48 · prototype

```
int FCulture::GetKeyboardLayoutId() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194717)

<a id="sym-1216826"></a>

## FCulture::GetLCID

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 50 · prototype

```
int FCulture::GetLCID() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194718)

<a id="sym-1216827"></a>

## FCulture::GetPrioritizedParentCultureNames

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 52 · prototype

```
TArray<FString> FCulture::GetPrioritizedParentCultureNames() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194719)

<a id="sym-1216828"></a>

## FCulture::GetPrioritizedParentCultureNames

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 54 · prototype

```
TArray<FString> FCulture::GetPrioritizedParentCultureNames(const FString & LanguageCode,const FString & ScriptCode,const FString & RegionCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194720)

<a id="sym-1216829"></a>

## FCulture::CreateCultureName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 56 · prototype

```
FString FCulture::CreateCultureName(const FString & LanguageCode,const FString & ScriptCode,const FString & RegionCode)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194721)

<a id="sym-1216830"></a>

## FCulture::GetCanonicalName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 58 · prototype

```
FString FCulture::GetCanonicalName(const FString & Name)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194722)

<a id="sym-1216831"></a>

## FCulture::CultureNameToVerseIdentifier

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 63 · prototype

```
FString FCulture::CultureNameToVerseIdentifier(const FString & Name)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194723)

Комментарий исходника

```
Given a well-formed UE culture name (eg, "en-US"), convert it to its equivalent Verse identifier (eg, "en_US").
```

<a id="sym-1216832"></a>

## FCulture::CultureNameFromVerseIdentifier

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 69 · prototype

```
FString FCulture::CultureNameFromVerseIdentifier(const FString & VerseIdentifer)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194724)

Комментарий исходника

```
Given a well-formed Verse culture identifier (eg, "en_US"), convert it to its equivalent UE culture name (eg, "en-US").
@note GetCanonicalName will also perform this conversion, with additional validation.
```

<a id="sym-1216833"></a>

## FCulture::GetPreferredOnDiskIdentifierType

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 75 · prototype

```
ECultureIdentifierType FCulture::GetPreferredOnDiskIdentifierType()
```

[Разбор связанной реализации](symbols-1195.md#sym-1194725)

Комментарий исходника

```
Get the preferred on-disk identifier type (eg, "en-US" vs "en_US") to use when creating new localized content.
@note You should still assume both kinds of identifier may be used within a project.
```

<a id="sym-1216834"></a>

## FCulture::GetPreferredOnDiskIdentifier

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 81 · prototype

```
const FString & FCulture::GetPreferredOnDiskIdentifier() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194727)

Комментарий исходника

```
Get the preferred on-disk identifier of this culture (eg, "en-US" vs "en_US") to use when creating new localized content.
@note You should still assume both kinds of identifier may be used within a project.
```

<a id="sym-1216835"></a>

## FCulture::GetName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 86 · prototype

```
const FString & FCulture::GetName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194728)

Комментарий исходника

```
Get the name of this culture, eg, "en-US"
```

<a id="sym-1216836"></a>

## FCulture::GetVerseIdentifier

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 91 · prototype

```
const FString & FCulture::GetVerseIdentifier() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194729)

Комментарий исходника

```
Get the name of this culture as a Verse identifier (for a Verse path), eg, "en_US"
```

<a id="sym-1216837"></a>

## FCulture::GetNativeName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 93 · prototype

```
const FString & FCulture::GetNativeName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194730)

<a id="sym-1216838"></a>

## FCulture::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 95 · prototype

```
const FString & FCulture::GetUnrealLegacyThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194731)

<a id="sym-1216839"></a>

## FCulture::GetThreeLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 97 · prototype

```
const FString & FCulture::GetThreeLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194732)

<a id="sym-1216840"></a>

## FCulture::GetTwoLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 99 · prototype

```
const FString & FCulture::GetTwoLetterISOLanguageName() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194733)

<a id="sym-1216841"></a>

## FCulture::GetNativeLanguage

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 101 · prototype

```
const FString & FCulture::GetNativeLanguage() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194734)

<a id="sym-1216842"></a>

## FCulture::GetRegion

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 103 · prototype

```
const FString & FCulture::GetRegion() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194735)

<a id="sym-1216843"></a>

## FCulture::GetNativeRegion

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 105 · prototype

```
const FString & FCulture::GetNativeRegion() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194736)

<a id="sym-1216844"></a>

## FCulture::GetScript

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 107 · prototype

```
const FString & FCulture::GetScript() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194737)

<a id="sym-1216845"></a>

## FCulture::GetVariant

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 109 · prototype

```
const FString & FCulture::GetVariant() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194738)

<a id="sym-1216846"></a>

## FCulture::IsRightToLeft

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 111 · prototype

```
bool FCulture::IsRightToLeft() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194739)

<a id="sym-1216847"></a>

## FCulture::GetDecimalNumberFormattingRules

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 113 · prototype

```
const FDecimalNumberFormattingRules & FCulture::GetDecimalNumberFormattingRules() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194740)

<a id="sym-1216848"></a>

## FCulture::GetPercentFormattingRules

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 115 · prototype

```
const FDecimalNumberFormattingRules & FCulture::GetPercentFormattingRules() const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194741)

<a id="sym-1216849"></a>

## FCulture::GetCurrencyFormattingRules

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 117 · prototype

```
const FDecimalNumberFormattingRules & FCulture::GetCurrencyFormattingRules(const FString & InCurrencyCode) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194742)

<a id="sym-1216850"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 123 · prototype

```
ETextPluralForm FCulture::GetPluralForm(float Val,const ETextPluralType PluralType) const
```

Комментарий исходника

```
Get the correct plural form to use for the given number
@param PluralType The type of plural form to get (cardinal or ordinal)
```

<a id="sym-1216851"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 124 · prototype

```
ETextPluralForm FCulture::GetPluralForm(double Val,const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194744)

<a id="sym-1216852"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 125 · prototype

```
ETextPluralForm FCulture::GetPluralForm(int8 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216853"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 126 · prototype

```
ETextPluralForm FCulture::GetPluralForm(int16 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216854"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 127 · prototype

```
ETextPluralForm FCulture::GetPluralForm(int32 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216855"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 128 · prototype

```
ETextPluralForm FCulture::GetPluralForm(int64 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216856"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 129 · prototype

```
ETextPluralForm FCulture::GetPluralForm(uint8 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216857"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 130 · prototype

```
ETextPluralForm FCulture::GetPluralForm(uint16 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216858"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 131 · prototype

```
ETextPluralForm FCulture::GetPluralForm(uint32 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216859"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 132 · prototype

```
ETextPluralForm FCulture::GetPluralForm(uint64 Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216860"></a>

## FCulture::GetPluralForm

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 133 · prototype

```
ETextPluralForm FCulture::GetPluralForm(long Val,const ETextPluralType PluralType) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1216861"></a>

## FCulture::GetValidPluralForms

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 139 · prototype

```
const TArray<ETextPluralForm> & FCulture::GetValidPluralForms(const ETextPluralType PluralType) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194745)

Комментарий исходника

```
Get the plural forms supported by this culture
@param PluralType The type of plural form to get (cardinal or ordinal)
```

<a id="sym-1216862"></a>

## FCulture::RefreshCultureDisplayNames

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 141 · prototype

```
void FCulture::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames,const bool bFullRefresh=true)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194746)

<a id="sym-1216863"></a>

## FCulture::FCulture

Source/Runtime/Core/Public/Internationalization/Culture.h, строка 144 · prototype

```
FCulture::FCulture(TUniquePtr<FCultureImplementation> && InImplementation)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194713)

<a id="sym-1216864"></a>

## FCultureFilter::FCultureFilter

Source/Runtime/Core/Public/Internationalization/CultureFilter.h, строка 15 · prototype

```
FCultureFilter::FCultureFilter(const TSet<FString> * AvailableCultures=nullptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194747)

Комментарий исходника

```
Construct a culture filter based on the current build config and target, optionally filtering any loaded cultures against the set of available cultures
```

<a id="sym-1216865"></a>

## FCultureFilter::FCultureFilter

Source/Runtime/Core/Public/Internationalization/CultureFilter.h, строка 18 · prototype

```
FCultureFilter::FCultureFilter(const EBuildConfiguration BuildConfig,const ELocalizationLoadFlags TargetFlags,const TSet<FString> * AvailableCultures=nullptr)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194748)

Комментарий исходника

```
Construct a culture filter based on the given build config and target, optionally filtering any loaded cultures against the set of available cultures
```

<a id="sym-1216866"></a>

## FCultureFilter::IsCultureAllowed

Source/Runtime/Core/Public/Internationalization/CultureFilter.h, строка 21 · prototype

```
bool FCultureFilter::IsCultureAllowed(const FString & Culture) const
```

[Разбор связанной реализации](symbols-1195.md#sym-1194752)

Комментарий исходника

```
Does the given culture pass this filter?
```

<a id="sym-1216867"></a>

## FCultureFilter::Init

Source/Runtime/Core/Public/Internationalization/CultureFilter.h, строка 24 · prototype

```
void FCultureFilter::Init(const EBuildConfiguration BuildConfig,const ELocalizationLoadFlags TargetFlags,const TSet<FString> * AvailableCultures)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194749)

<a id="sym-1216868"></a>

## FDecimalNumberFormattingRules::FDecimalNumberFormattingRules

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 17 · function

```
FDecimalNumberFormattingRules::FDecimalNumberFormattingRules()
```

AST · строки 17–34

```
18 Инициализирует — : GroupingSeparatorCharacter(TEXT('\0')) , DecimalSeparatorCharacter(TEXT('\0')) , PrimaryGroupingSize(0) , SecondaryGroupingSize(0) , MinimumGroupingDigits(1)
24 Записывает в DigitCharacters[0] значение TEXT('0')
25 Записывает в DigitCharacters[1] значение TEXT('1')
26 Записывает в DigitCharacters[2] значение TEXT('2')
27 Записывает в DigitCharacters[3] значение TEXT('3')
28 Записывает в DigitCharacters[4] значение TEXT('4')
29 Записывает в DigitCharacters[5] значение TEXT('5')
30 Записывает в DigitCharacters[6] значение TEXT('6')
31 Записывает в DigitCharacters[7] значение TEXT('7')
32 Записывает в DigitCharacters[8] значение TEXT('8')
33 Записывает в DigitCharacters[9] значение TEXT('9')
```

<a id="sym-1216869"></a>

## FastDecimalFormat::Internal::IntegralToString

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 68 · prototype

```
void FastDecimalFormat::Internal::IntegralToString(const bool bIsNegative,const uint64 InVal,const FDecimalNumberFormattingRules & InFormattingRules,FNumberFormattingOptions InFormattingOptions,FString & OutString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194840)

<a id="sym-1216870"></a>

## FastDecimalFormat::Internal::FractionalToString

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 69 · prototype

```
void FastDecimalFormat::Internal::FractionalToString(const double InVal,const FDecimalNumberFormattingRules & InFormattingRules,FNumberFormattingOptions InFormattingOptions,FString & OutString)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194842)

<a id="sym-1216871"></a>

## FastDecimalFormat::Internal::FDecimalNumberIntegralLimits::FDecimalNumberIntegralLimits

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 73 · function

```
FastDecimalFormat::Internal::FDecimalNumberIntegralLimits::FDecimalNumberIntegralLimits(int64 InLowest,uint64 InMax,bool bInIsSigned)
```

AST · строки 73–75

```
74 Инициализирует — : NumericLimitLowest(InLowest), NumericLimitMax(InMax), bIsNumericSigned(bInIsSigned)
75 Пустое тело функции.
```

<a id="sym-1216872"></a>

## FastDecimalFormat::Internal::FDecimalNumberIntegralLimits::FromNumericLimits

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 82 · function

```
FDecimalNumberIntegralLimits FastDecimalFormat::Internal::FDecimalNumberIntegralLimits::FromNumericLimits()
```

AST · строки 82–85

```
84 Возвращает FDecimalNumberIntegralLimits(TNumericLimits<IntegralType>::Lowest(), TNumericLimits<IntegralType>::Max(), std::is_signed_v<IntegralType>)
```

<a id="sym-1216873"></a>

## FastDecimalFormat::Internal::FDecimalNumberFractionalLimits::FDecimalNumberFractionalLimits

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 90 · function

```
FastDecimalFormat::Internal::FDecimalNumberFractionalLimits::FDecimalNumberFractionalLimits(double InLowest,double InMax)
```

AST · строки 90–92

```
91 Инициализирует — : NumericLimitLowest(InLowest), NumericLimitMax(InMax)
92 Пустое тело функции.
```

<a id="sym-1216874"></a>

## FastDecimalFormat::Internal::FDecimalNumberFractionalLimits::FromNumericLimits

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 101 · function

```
FDecimalNumberFractionalLimits FastDecimalFormat::Internal::FDecimalNumberFractionalLimits::FromNumericLimits()
```

AST · строки 101–104

```
103 Возвращает FDecimalNumberFractionalLimits(TNumericLimits<FloatingType>::Lowest(), TNumericLimits<FloatingType>::Max())
```

<a id="sym-1216875"></a>

## FastDecimalFormat::Internal::StringToIntegral

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 107 · prototype

```
bool FastDecimalFormat::Internal::StringToIntegral(const TCHAR * InStr,const int32 InStrLen,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberIntegralLimits & Limits,bool & OutIsNegative,uint64 & OutVal,int32 * OutParsedLen)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194850)

<a id="sym-1216876"></a>

## FastDecimalFormat::Internal::StringToFractional

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 108 · prototype

```
bool FastDecimalFormat::Internal::StringToFractional(const TCHAR * InStr,const int32 InStrLen,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberParsingOptions & InParsingOptions,const FDecimalNumberFractionalLimits & Limits,double & OutVal,int32 * OutParsedLen)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194852)

<a id="sym-1216877"></a>

## FastDecimalFormat::NumberToString

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 113 · function

```
void FastDecimalFormat::NumberToString(const T InVal,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberFormattingOptions & InFormattingOptions,FString & OutString)
```

AST · строки 113–139

```
115 Если (std::is_same_v<T, int8> || std::is_same_v<T, int16> || std::is_same_v<T, int32> || std::is_same_v<T, int64>)
117   Ветка препроцессора — #ifdef _MSC_VER
118     Операция — #pragma warning (push)
119     Операция — #pragma warning (disable : 4146) // unary minus operator applied to unsigned type, result still unsigned
121   Объявляет — const bool bIsNegative = InVal < 0;
122   Вызывает Internal::IntegralToString(bIsNegative, (bIsNegative) ? -static_cast<uint64>(InVal) : static_cast<uint64>(InVal), InFormattingRules, InFormattingOptions, OutString)
123   Ветка препроцессора — #ifdef _MSC_VER
124     Операция — #pragma warning (pop)
127 Иначе
127   Если (std::is_same_v<T, uint8> || std::is_same_v<T, uint16> || std::is_same_v<T, uint32> || std::is_same_v<T, uint64>)
129     Вызывает Internal::IntegralToString(false, static_cast<uint64>(InVal), InFormattingRules, InFormattingOptions, OutString)
131   Иначе
131     Если (std::is_same_v<T, float> || std::is_same_v<T, double>)
133       Вызывает Internal::FractionalToString(static_cast<double>(InVal), InFormattingRules, InFormattingOptions, OutString)
135     Иначе
137       Операция — static_assert(sizeof(T) == 0, "Not supported");
```

<a id="sym-1216878"></a>

## FastDecimalFormat::NumberToString

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 142 · function

```
FString FastDecimalFormat::NumberToString(const T InVal,const FDecimalNumberFormattingRules & InFormattingRules,const FNumberFormattingOptions & InFormattingOptions)
```

AST · строки 142–147

```
144 Объявляет — FString Result;
145 Вызывает NumberToString(InVal, InFormattingRules, InFormattingOptions, Result)
146 Возвращает Result
```

<a id="sym-1216879"></a>

## FastDecimalFormat::FAST_DECIMAL_PARSE_INTEGER_IMPL

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 178 · prototype

```
int8 FastDecimalFormat::FAST_DECIMAL_PARSE_INTEGER_IMPL(int16)
```

[Одноимённые определения макроса](macros.md#macro-535)

<a id="sym-1216880"></a>

## FastDecimalFormat::Pow10

Source/Runtime/Core/Public/Internationalization/FastDecimalFormat.h, строка 202 · prototype

```
uint64 FastDecimalFormat::Pow10(const int32 InExponent)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194855)

Комментарий исходника

```
Return the value of 10^exp for the given exponent value.
@note The maximum exponent supported is 10^18.
```

<a id="sym-1216881"></a>

## FTextSourceSiteContext::FTextSourceSiteContext

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 14 · function

```
FTextSourceSiteContext::FTextSourceSiteContext()
```

AST · строки 14–18

```
15 Инициализирует — : IsEditorOnly(false) , IsOptional(false)
17 Пустое тело функции.
```

<a id="sym-1216882"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 30 · function

```
FArchive & operator <<(FArchive & Archive,FTextSourceSiteContext & This)
```

Границы Ctags · строки 30–30

```
30 Вызывает This.StreamArchive(Archive)
30 Возвращает Archive
```

<a id="sym-1216883"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 31 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FTextSourceSiteContext & This)
```

Передаёт управление This.StreamStructuredArchive с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает This.StreamStructuredArchive(Slot)
```

<a id="sym-1216884"></a>

## FTextSourceSiteContext::StreamArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 33 · prototype

```
void FTextSourceSiteContext::StreamArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194856)

<a id="sym-1216885"></a>

## FTextSourceSiteContext::StreamStructuredArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 34 · prototype

```
void FTextSourceSiteContext::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194857)

<a id="sym-1216886"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 42 · function

```
FArchive & operator <<(FArchive & Archive,FTextSourceData & This)
```

Границы Ctags · строки 42–42

```
42 Вызывает This.StreamArchive(Archive)
42 Возвращает Archive
```

<a id="sym-1216887"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 43 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FTextSourceData & This)
```

Передаёт управление This.StreamStructuredArchive с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает This.StreamStructuredArchive(Slot)
```

<a id="sym-1216888"></a>

## FTextSourceData::StreamArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 45 · prototype

```
void FTextSourceData::StreamArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194858)

<a id="sym-1216889"></a>

## FTextSourceData::StreamStructuredArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 46 · prototype

```
void FTextSourceData::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194859)

<a id="sym-1216890"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 56 · function

```
FArchive & operator <<(FArchive & Archive,FGatherableTextData & This)
```

Границы Ctags · строки 56–56

```
56 Вызывает This.StreamArchive(Archive)
56 Возвращает Archive
```

<a id="sym-1216891"></a>

## operator <<

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 57 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FGatherableTextData & This)
```

Передаёт управление This.StreamStructuredArchive с аргументами Slot. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает This.StreamStructuredArchive(Slot)
```

<a id="sym-1216892"></a>

## FGatherableTextData::StreamArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 59 · prototype

```
void FGatherableTextData::StreamArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194860)

<a id="sym-1216893"></a>

## FGatherableTextData::StreamStructuredArchive

Source/Runtime/Core/Public/Internationalization/GatherableTextData.h, строка 60 · prototype

```
void FGatherableTextData::StreamStructuredArchive(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1195.md#sym-1194861)

<a id="sym-1216894"></a>

## IBreakIterator::~IBreakIterator

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 11 · prototype

```
IBreakIterator::~IBreakIterator()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216895"></a>

## IBreakIterator::SetString

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 13 · function

```
void IBreakIterator::SetString(const FText & InText)
```

AST · строки 13–16

```
15 Вызывает SetString(CopyTemp(InText.ToString()))
```

<a id="sym-1216896"></a>

## IBreakIterator::SetString

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 17 · function

```
void IBreakIterator::SetString(const FString & InString)
```

AST · строки 17–20

```
19 Вызывает SetString(CopyTemp(InString))
```

<a id="sym-1216897"></a>

## IBreakIterator::SetString

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 21 · function

```
void IBreakIterator::SetString(const TCHAR * const InString,const int32 InStringLength)
```

AST · строки 21–24

```
23 Вызывает SetString(FString::ConstructFromPtrSize(InString, (!InString || *InString == TEXT('\0')) ? 0 : InStringLength))
```

<a id="sym-1216898"></a>

## IBreakIterator::SetString

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 25 · prototype

```
void IBreakIterator::SetString(FString && InString)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216899"></a>

## IBreakIterator::SetStringRef

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 27 · function

```
void IBreakIterator::SetStringRef(const FText & InText)
```

AST · строки 27–30

```
29 Вызывает SetStringRef(FStringView(InText.ToString()))
```

<a id="sym-1216900"></a>

## IBreakIterator::SetStringRef

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 31 · function

```
void IBreakIterator::SetStringRef(const FString & InString)
```

AST · строки 31–34

```
33 Вызывает SetStringRef(FStringView(InString))
```

<a id="sym-1216901"></a>

## IBreakIterator::SetStringRef

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 35 · function

```
void IBreakIterator::SetStringRef(const TCHAR * const InString,const int32 InStringLength)
```

AST · строки 35–38

```
37 Вызывает SetStringRef(FStringView(InString, InStringLength))
```

<a id="sym-1216902"></a>

## IBreakIterator::SetStringRef

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 39 · function

```
void IBreakIterator::SetStringRef(const FString * InString)
```

AST · строки 39–43

```
41 Вызывает check(InString)
42 Вызывает SetStringRef(FStringView(*InString))
```

<a id="sym-1216903"></a>

## IBreakIterator::SetStringRef

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 44 · prototype

```
void IBreakIterator::SetStringRef(FStringView InString)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216904"></a>

## IBreakIterator::ClearString

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 46 · function

```
void IBreakIterator::ClearString()
```

AST · строки 46–49

```
48 Вызывает SetStringRef(FStringView())
```

<a id="sym-1216905"></a>

## IBreakIterator::GetCurrentPosition

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 51 · prototype

```
int32 IBreakIterator::GetCurrentPosition() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216906"></a>

## IBreakIterator::ResetToBeginning

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 53 · prototype

```
int32 IBreakIterator::ResetToBeginning()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216907"></a>

## IBreakIterator::ResetToEnd

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 54 · prototype

```
int32 IBreakIterator::ResetToEnd()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216908"></a>

## IBreakIterator::MoveToPrevious

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 56 · prototype

```
int32 IBreakIterator::MoveToPrevious()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216909"></a>

## IBreakIterator::MoveToNext

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 57 · prototype

```
int32 IBreakIterator::MoveToNext()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216910"></a>

## IBreakIterator::MoveToCandidateBefore

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 58 · prototype

```
int32 IBreakIterator::MoveToCandidateBefore(const int32 InIndex)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216911"></a>

## IBreakIterator::MoveToCandidateAfter

Source/Runtime/Core/Public/Internationalization/IBreakIterator.h, строка 59 · prototype

```
int32 IBreakIterator::MoveToCandidateAfter(const int32 InIndex)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216912"></a>

## ICustomCulture::~ICustomCulture

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 15 · prototype

```
ICustomCulture::~ICustomCulture()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216913"></a>

## ICustomCulture::GetBaseCulture

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 17 · prototype

```
FCultureRef ICustomCulture::GetBaseCulture() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216914"></a>

## ICustomCulture::GetDisplayName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 18 · prototype

```
FString ICustomCulture::GetDisplayName() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216915"></a>

## ICustomCulture::GetEnglishName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 19 · prototype

```
FString ICustomCulture::GetEnglishName() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216916"></a>

## ICustomCulture::GetName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 20 · prototype

```
FString ICustomCulture::GetName() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216917"></a>

## ICustomCulture::GetNativeName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 21 · prototype

```
FString ICustomCulture::GetNativeName() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216918"></a>

## ICustomCulture::GetUnrealLegacyThreeLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 22 · prototype

```
FString ICustomCulture::GetUnrealLegacyThreeLetterISOLanguageName() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216919"></a>

## ICustomCulture::GetThreeLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 23 · prototype

```
FString ICustomCulture::GetThreeLetterISOLanguageName() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216920"></a>

## ICustomCulture::GetTwoLetterISOLanguageName

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 24 · prototype

```
FString ICustomCulture::GetTwoLetterISOLanguageName() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216921"></a>

## ICustomCulture::GetNativeLanguage

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 25 · prototype

```
FString ICustomCulture::GetNativeLanguage() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216922"></a>

## ICustomCulture::GetNativeRegion

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 26 · prototype

```
FString ICustomCulture::GetNativeRegion() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216923"></a>

## ICustomCulture::GetRegion

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 27 · prototype

```
FString ICustomCulture::GetRegion() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216924"></a>

## ICustomCulture::GetScript

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 28 · prototype

```
FString ICustomCulture::GetScript() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216925"></a>

## ICustomCulture::GetVariant

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 29 · prototype

```
FString ICustomCulture::GetVariant() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216926"></a>

## ICustomCulture::IsRightToLeft

Source/Runtime/Core/Public/Internationalization/ICustomCulture.h, строка 30 · prototype

```
bool ICustomCulture::IsRightToLeft() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216927"></a>

## ILocalizedTextSource::~ILocalizedTextSource

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 21 · prototype

```
ILocalizedTextSource::~ILocalizedTextSource()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216928"></a>

## ILocalizedTextSource::GetPriority

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 26 · function

```
int32 ILocalizedTextSource::GetPriority() const
```

AST · строки 26–29

```
28 Возвращает ELocalizedTextSourcePriority::Normal
```

<a id="sym-1216929"></a>

## ILocalizedTextSource::GetNativeCultureName

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 35 · prototype

```
bool ILocalizedTextSource::GetNativeCultureName(const ELocalizedTextSourceCategory InCategory,FString & OutNativeCultureName)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216930"></a>

## ILocalizedTextSource::GetLocalizedCultureNames

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 40 · prototype

```
void ILocalizedTextSource::GetLocalizedCultureNames(const ELocalizationLoadFlags InLoadFlags,TSet<FString> & OutLocalizedCultureNames)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216931"></a>

## ILocalizedTextSource::LoadLocalizedResources

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 45 · prototype

```
void ILocalizedTextSource::LoadLocalizedResources(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216932"></a>

## ILocalizedTextSource::QueryLocalizedResource

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 50 · function

```
EQueryLocalizedResourceResult ILocalizedTextSource::QueryLocalizedResource(const ELocalizationLoadFlags InLoadFlags,TArrayView<const FString> InPrioritizedCultures,const FTextId InTextId,FTextLocalizationResource & InOutNativeResource,FTextLocalizationResource & InOutLocalizedResource)
```

AST · строки 50–53

```
52 Возвращает EQueryLocalizedResourceResult::NotImplemented
```

<a id="sym-1216933"></a>

## ILocalizedTextSource::ShouldLoadNative

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 56 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadNative(const ELocalizationLoadFlags InLoadFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InLoadFlags, ELocalizationLoadFlags::Native. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Native)
```

<a id="sym-1216934"></a>

## ILocalizedTextSource::ShouldLoadEditor

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 62 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadEditor(const ELocalizationLoadFlags InLoadFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InLoadFlags, ELocalizationLoadFlags::Editor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Editor)
```

<a id="sym-1216935"></a>

## ILocalizedTextSource::ShouldLoadGame

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 68 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadGame(const ELocalizationLoadFlags InLoadFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InLoadFlags, ELocalizationLoadFlags::Game | ELocalizationLoadFlags::ForceLocalizedGame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Game | ELocalizationLoadFlags::ForceLocalizedGame)
```

<a id="sym-1216936"></a>

## ILocalizedTextSource::ShouldLoadEngine

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 74 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadEngine(const ELocalizationLoadFlags InLoadFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InLoadFlags, ELocalizationLoadFlags::Engine. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Engine)
```

<a id="sym-1216937"></a>

## ILocalizedTextSource::ShouldLoadAdditional

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 80 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadAdditional(const ELocalizationLoadFlags InLoadFlags)
```

Возвращает результат EnumHasAnyFlags с аргументами InLoadFlags, ELocalizationLoadFlags::Additional. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::Additional)
```

<a id="sym-1216938"></a>

## ILocalizedTextSource::ShouldLoadNativeGameData

Source/Runtime/Core/Public/Internationalization/ILocalizedTextSource.h, строка 86 · function

```
UE_FORCEINLINE_HINT bool ILocalizedTextSource::ShouldLoadNativeGameData(const ELocalizationLoadFlags InLoadFlags)
```

AST · строки 86–91

```
90 Возвращает GIsEditor && !EnumHasAnyFlags(InLoadFlags, ELocalizationLoadFlags::ForceLocalizedGame)
```

<a id="sym-1216939"></a>

## ITextData::~ITextData

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 17 · prototype

```
ITextData::~ITextData()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216940"></a>

## ITextData::GetSourceString

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 22 · prototype

```
const FString & ITextData::GetSourceString() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216941"></a>

## ITextData::GetDisplayString

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 28 · prototype

```
const FString & ITextData::GetDisplayString() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216942"></a>

## ITextData::GetLocalizedString

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 33 · prototype

```
FTextConstDisplayStringPtr ITextData::GetLocalizedString() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216943"></a>

## ITextData::GetGlobalHistoryRevision

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 38 · prototype

```
uint16 ITextData::GetGlobalHistoryRevision() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216944"></a>

## ITextData::GetLocalHistoryRevision

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 43 · prototype

```
uint16 ITextData::GetLocalHistoryRevision() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216945"></a>

## ITextData::GetTextHistory

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 48 · prototype

```
const FTextHistory & ITextData::GetTextHistory() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216946"></a>

## ITextData::GetMutableTextHistory

Source/Runtime/Core/Public/Internationalization/ITextData.h, строка 53 · prototype

```
FTextHistory & ITextData::GetMutableTextHistory()
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216947"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 27 · function

```
FTextFormatString::FTextFormatString()
```

AST · строки 27–32

```
28 Инициализирует — : StringPtr(TEXT("")) , StringLen(0) , InternalString()
31 Пустое тело функции.
```

<a id="sym-1216948"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 35 · function

```
FTextFormatString::FTextFormatString(FString InStr)
```

AST · строки 35–42

```
36 Инициализирует — : StringPtr(nullptr) , StringLen(0) , InternalString(MoveTemp(InStr))
40 Записывает в StringPtr значение *InternalString
41 Записывает в StringLen значение InternalString.Len()
```

<a id="sym-1216949"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 45 · function

```
FTextFormatString::FTextFormatString(const TCHAR * InStr)
```

AST · строки 45–52

```
46 Инициализирует — : StringPtr(nullptr) , StringLen(0) , InternalString(InStr)
50 Записывает в StringPtr значение *InternalString
51 Записывает в StringLen значение InternalString.Len()
```

<a id="sym-1216950"></a>

## FTextFormatString::MakeReference

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 55 · function

```
FTextFormatString FTextFormatString::MakeReference(const TCHAR * InStr)
```

AST · строки 55–58

```
57 Возвращает FTextFormatString(InStr, FCString::Strlen(InStr))
```

<a id="sym-1216951"></a>

## FTextFormatString::MakeReference

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 61 · function

```
FTextFormatString FTextFormatString::MakeReference(const TCHAR * InStr,const int32 InLen)
```

Возвращает результат FTextFormatString с аргументами InStr, InLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает FTextFormatString(InStr, InLen)
```

<a id="sym-1216952"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 66 · function

```
FTextFormatString::FTextFormatString(const FTextFormatString & Other)
```

AST · строки 66–75

```
67 Инициализирует — : StringPtr(Other.StringPtr) , StringLen(Other.StringLen) , InternalString(Other.InternalString)
71 Если (Other.StringPtr == *Other.InternalString)
73   Записывает в StringPtr значение *InternalString
```

<a id="sym-1216953"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 77 · function

```
FTextFormatString::FTextFormatString(FTextFormatString && Other)
```

AST · строки 77–82

```
78 Инициализирует — : StringPtr(Other.StringPtr) , StringLen(Other.StringLen) , InternalString(MoveTemp(Other.InternalString))
81 Пустое тело функции.
```

<a id="sym-1216954"></a>

## FTextFormatString::operator =

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 84 · function

```
FTextFormatString & FTextFormatString::operator =(const FTextFormatString & Other)
```

Границы Ctags · строки 84–98

```
86 Если (this != &Other)
88   Записывает в StringPtr значение Other.StringPtr
89   Записывает в StringLen значение Other.StringLen
90   Записывает в InternalString значение Other.InternalString
92   Если (Other.StringPtr == *Other.InternalString)
94     Записывает в StringPtr значение *InternalString
97 Возвращает *this
```

<a id="sym-1216955"></a>

## FTextFormatString::operator =

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 100 · function

```
FTextFormatString & FTextFormatString::operator =(FTextFormatString && Other)
```

Границы Ctags · строки 100–109

```
102 Если (this != &Other)
104   Записывает в StringPtr значение Other.StringPtr
105   Записывает в StringLen значение Other.StringLen
106   Записывает в InternalString значение MoveTemp(Other.InternalString)
108 Возвращает *this
```

<a id="sym-1216956"></a>

## GetTypeHash

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 111 · function

```
uint32 GetTypeHash(const FTextFormatString & InStr)
```

AST · строки 111–114

```
113 Возвращает FCrc::MemCrc32(InStr.StringPtr, sizeof(TCHAR) * InStr.StringLen)
```

<a id="sym-1216957"></a>

## FTextFormatString::FTextFormatString

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 127 · function

```
FTextFormatString::FTextFormatString(const TCHAR * InStr,const int32 InLen)
```

AST · строки 127–132

```
128 Инициализирует — : StringPtr(InStr) , StringLen(InLen) , InternalString()
131 Пустое тело функции.
```

<a id="sym-1216958"></a>

## operator ==

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 135 · function

```
bool operator ==(const FTextFormatString & LHS,const FTextFormatString & RHS)
```

AST · строки 135–139

```
137 Возвращает LHS.StringLen == RHS.StringLen && FCString::Strncmp(LHS.StringPtr, RHS.StringPtr, LHS.StringLen) == 0
```

<a id="sym-1216959"></a>

## operator !=

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 141 · function

```
bool operator !=(const FTextFormatString & LHS,const FTextFormatString & RHS)
```

AST · строки 141–145

```
143 Возвращает LHS.StringLen != RHS.StringLen || FCString::Strncmp(LHS.StringPtr, RHS.StringPtr, LHS.StringLen) != 0
```

<a id="sym-1216960"></a>

## operator <

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 147 · function

```
bool operator <(const FTextFormatString & LHS,const FTextFormatString & RHS)
```

AST · строки 147–158

```
149 Если (LHS.StringLen < RHS.StringLen)
151   Возвращает true
153 Если (LHS.StringLen > RHS.StringLen)
155   Возвращает false
157 Возвращает FCString::Strncmp(LHS.StringPtr, RHS.StringPtr, LHS.StringLen) < 0
```

<a id="sym-1216961"></a>

## ITextFormatArgumentModifier::~ITextFormatArgumentModifier

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 167 · prototype

```
ITextFormatArgumentModifier::~ITextFormatArgumentModifier()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216962"></a>

## ITextFormatArgumentModifier::Validate

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 170 · prototype

```
bool ITextFormatArgumentModifier::Validate(const FCultureRef & InCulture,TArray<FString> & OutValidationErrors) const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216963"></a>

## ITextFormatArgumentModifier::Evaluate

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 173 · prototype

```
void ITextFormatArgumentModifier::Evaluate(const FFormatArgumentValue & InValue,const FPrivateTextFormatArguments & InFormatArgs,FString & OutResult) const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216964"></a>

## ITextFormatArgumentModifier::GetFormatArgumentNames

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 176 · prototype

```
void ITextFormatArgumentModifier::GetFormatArgumentNames(TArray<FString> & OutArgumentNames) const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216965"></a>

## ITextFormatArgumentModifier::EstimateLength

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 179 · prototype

```
void ITextFormatArgumentModifier::EstimateLength(int32 & OutLength,bool & OutUsesFormatArgs) const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216966"></a>

## ITextFormatArgumentModifier::ParseKeyValueArgs

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 183 · prototype

```
bool ITextFormatArgumentModifier::ParseKeyValueArgs(const FTextFormatString & InArgsString,TSortedMap<FTextFormatString,FTextFormatString> & OutArgKeyValues,const TCHAR InValueSeparator=TEXT ('='),const TCHAR InArgSeparator=TEXT (','))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195944)

Комментарий исходника

```
Utility helper to parse out a list of key->value pair arguments. The keys are assumed to only contain valid identifier characters, and the values may be optionally quoted (parsed strings are sub-string references to within the source args string)
```

<a id="sym-1216967"></a>

## ITextFormatArgumentModifier::ParseValueArgs

Source/Runtime/Core/Public/Internationalization/ITextFormatArgumentModifier.h, строка 186 · prototype

```
bool ITextFormatArgumentModifier::ParseValueArgs(const FTextFormatString & InArgsString,TArray<FTextFormatString> & OutArgValues,const TCHAR InArgSeparator=TEXT (','))
```

[Разбор связанной реализации](symbols-1196.md#sym-1195948)

Комментарий исходника

```
Utility helper to parse out a list of value arguments. The values may be optionally quoted (parsed strings are sub-string references to within the source args string)
```

<a id="sym-1216968"></a>

## ITextGenerator::~ITextGenerator

Source/Runtime/Core/Public/Internationalization/ITextGenerator.h, строка 16 · prototype

```
ITextGenerator::~ITextGenerator()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1216969"></a>

## ITextGenerator::BuildLocalizedDisplayString

Source/Runtime/Core/Public/Internationalization/ITextGenerator.h, строка 21 · prototype

```
FString ITextGenerator::BuildLocalizedDisplayString() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216970"></a>

## ITextGenerator::BuildInvariantDisplayString

Source/Runtime/Core/Public/Internationalization/ITextGenerator.h, строка 26 · prototype

```
FString ITextGenerator::BuildInvariantDisplayString() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216971"></a>

## ITextGenerator::GetTypeID

Source/Runtime/Core/Public/Internationalization/ITextGenerator.h, строка 34 · prototype

```
FName ITextGenerator::GetTypeID() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216972"></a>

## ITextGenerator::Serialize

Source/Runtime/Core/Public/Internationalization/ITextGenerator.h, строка 39 · prototype

```
void ITextGenerator::Serialize(FStructuredArchive::FRecord Record)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1216973"></a>

## FInternationalization::Get

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 28 · prototype

```
FInternationalization & FInternationalization::Get()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195289)

<a id="sym-1216974"></a>

## FInternationalization::IsAvailable

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 31 · prototype

```
bool FInternationalization::IsAvailable()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195290)

Комментарий исходника

```
Checks to see that an internationalization instance exists, and has been initialized. Usually you would use Get(), however this may be used to work out whether TearDown() has been called when cleaning up on shutdown.
```

<a id="sym-1216975"></a>

## FInternationalization::TearDown

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 33 · prototype

```
void FInternationalization::TearDown()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195291)

<a id="sym-1216976"></a>

## FInternationalization::SetCurrentCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 51 · prototype

```
bool FInternationalization::SetCurrentCulture(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195292)

Комментарий исходника

```
Set the current culture by name.
@note This function is a sledgehammer, and will set both the language and locale, as well as clear out any asset group cultures that may be set.
@note SetCurrentCulture should be avoided in Core/Engine code as it may stomp over Editor/Game user-settings.
```

<a id="sym-1216977"></a>

## FInternationalization::GetCurrentCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 57 · function

```
FCultureRef FInternationalization::GetCurrentCulture() const
```

Возвращает результат CurrentLanguage.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает CurrentLanguage.ToSharedRef()
```

<a id="sym-1216978"></a>

## FInternationalization::SetCurrentLanguage

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 66 · prototype

```
bool FInternationalization::SetCurrentLanguage(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195293)

Комментарий исходника

```
Set *only* the current language (for localization) by name.
@note Unless you're doing something advanced, you likely want SetCurrentLanguageAndLocale or SetCurrentCulture instead.
```

<a id="sym-1216979"></a>

## FInternationalization::GetCurrentLanguage

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 71 · function

```
FCultureRef FInternationalization::GetCurrentLanguage() const
```

Возвращает результат CurrentLanguage.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает CurrentLanguage.ToSharedRef()
```

<a id="sym-1216980"></a>

## FInternationalization::SetCurrentLocale

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 80 · prototype

```
bool FInternationalization::SetCurrentLocale(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195294)

Комментарий исходника

```
Set *only* the current locale (for internationalization) by name.
@note Unless you're doing something advanced, you likely want SetCurrentLanguageAndLocale or SetCurrentCulture instead.
```

<a id="sym-1216981"></a>

## FInternationalization::GetCurrentLocale

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 85 · function

```
FCultureRef FInternationalization::GetCurrentLocale() const
```

Возвращает результат CurrentLocale.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает CurrentLocale.ToSharedRef()
```

<a id="sym-1216982"></a>

## FInternationalization::SetCurrentLanguageAndLocale

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 93 · prototype

```
bool FInternationalization::SetCurrentLanguageAndLocale(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195295)

Комментарий исходника

```
Set the current language (for localization) and locale (for internationalization) by name.
```

<a id="sym-1216983"></a>

## FInternationalization::SetCurrentAssetGroupCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 98 · prototype

```
bool FInternationalization::SetCurrentAssetGroupCulture(const FName & InAssetGroupName,const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195296)

Комментарий исходника

```
Set the given asset group category culture by name.
```

<a id="sym-1216984"></a>

## FInternationalization::GetCurrentAssetGroupCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 104 · prototype

```
FCultureRef FInternationalization::GetCurrentAssetGroupCulture(const FName & InAssetGroupName) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195298)

Комментарий исходника

```
Get the given asset group category culture.
@note Returns the current language if the group category doesn't have a culture override.
```

<a id="sym-1216985"></a>

## FInternationalization::ClearCurrentAssetGroupCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 109 · prototype

```
void FInternationalization::ClearCurrentAssetGroupCulture(const FName & InAssetGroupName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195299)

Комментарий исходника

```
Clear the given asset group category culture.
```

<a id="sym-1216986"></a>

## FInternationalization::GetCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 115 · prototype

```
FCulturePtr FInternationalization::GetCulture(const FString & InCultureName)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195304)

Комментарий исходника

```
Get the culture corresponding to the given name.
@return The culture for the given name, or null if it couldn't be found.
```

<a id="sym-1216987"></a>

## FInternationalization::GetDefaultCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 121 · function

```
FCultureRef FInternationalization::GetDefaultCulture() const
```

Возвращает результат DefaultLanguage.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает DefaultLanguage.ToSharedRef()
```

<a id="sym-1216988"></a>

## FInternationalization::GetDefaultLanguage

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 129 · function

```
FCultureRef FInternationalization::GetDefaultLanguage() const
```

Возвращает результат DefaultLanguage.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает DefaultLanguage.ToSharedRef()
```

<a id="sym-1216989"></a>

## FInternationalization::GetDefaultLocale

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 137 · function

```
FCultureRef FInternationalization::GetDefaultLocale() const
```

Возвращает результат DefaultLocale.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает DefaultLocale.ToSharedRef()
```

<a id="sym-1216990"></a>

## FInternationalization::GetInvariantCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 145 · function

```
FCultureRef FInternationalization::GetInvariantCulture() const
```

Возвращает результат InvariantCulture.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает InvariantCulture.ToSharedRef()
```

<a id="sym-1216991"></a>

## FInternationalization::GetCurrentCultures

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 153 · prototype

```
TArray<FCultureRef> FInternationalization::GetCurrentCultures(const bool bIncludeLanguage,const bool bIncludeLocale,const bool bIncludeAssetGroups) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195301)

Комментарий исходника

```
Get the current cultures in use, optionally including the current language, locale, and any asset groups.
```

<a id="sym-1216992"></a>

## FInternationalization::BackupCultureState

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 158 · prototype

```
void FInternationalization::BackupCultureState(FCultureStateSnapshot & OutSnapshot) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195302)

Комментарий исходника

```
Backup the current culture state to the given snapshot struct.
```

<a id="sym-1216993"></a>

## FInternationalization::RestoreCultureState

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 163 · prototype

```
void FInternationalization::RestoreCultureState(const FCultureStateSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195303)

Комментарий исходника

```
Restore a previous culture state from the given snapshot struct.
```

<a id="sym-1216994"></a>

## FInternationalization::IsInitialized

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 165 · function

```
bool FInternationalization::IsInitialized() const
```

AST · строки 165–165

```
165 Возвращает bIsInitialized
```

<a id="sym-1216995"></a>

## FInternationalization::LoadAllCultureData

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 168 · prototype

```
void FInternationalization::LoadAllCultureData()
```

[Разбор связанной реализации](symbols-1196.md#sym-1195311)

Комментарий исходника

```
Load and cache the data needed for every culture we know about (this is usually done per-culture as required)
```

<a id="sym-1216996"></a>

## FInternationalization::AddCustomCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 171 · prototype

```
void FInternationalization::AddCustomCulture(const TSharedRef<ICustomCulture> & InCustomCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195312)

Комментарий исходника

```
Add a new custom culture
```

<a id="sym-1216997"></a>

## FInternationalization::GetCustomCulture

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 174 · prototype

```
FCulturePtr FInternationalization::GetCustomCulture(const FString & InCultureName) const
```

[Разбор связанной реализации](symbols-1196.md#sym-1195313)

Комментарий исходника

```
Get a new custom culture from its name
```

<a id="sym-1216998"></a>

## FInternationalization::IsCultureRemapped

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 177 · prototype

```
bool FInternationalization::IsCultureRemapped(const FString & Name,FString * OutMappedCulture)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195315)

Комментарий исходника

```
Has the given culture been remapped in this build?
```

<a id="sym-1216999"></a>

## FInternationalization::IsCultureAllowed

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 180 · prototype

```
bool FInternationalization::IsCultureAllowed(const FString & Name)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195316)

Комментарий исходника

```
Is the given culture enabled or disabled in this build?
```

<a id="sym-1217000"></a>

## FInternationalization::RefreshCultureDisplayNames

Source/Runtime/Core/Public/Internationalization/Internationalization.h, строка 183 · prototype

```
void FInternationalization::RefreshCultureDisplayNames(const TArray<FString> & InPrioritizedDisplayCultureNames)
```

[Разбор связанной реализации](symbols-1196.md#sym-1195317)

Комментарий исходника

```
Refresh the display names of the cached cultures
```

