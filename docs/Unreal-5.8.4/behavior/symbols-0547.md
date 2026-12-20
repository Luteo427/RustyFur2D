# Записи 546001–547000

[По модулям](README.md) · [Предыдущий том](symbols-0546.md) · [Следующий том](symbols-0548.md)

<a id="sym-546001"></a>

## UE::Online::FOnlineAsyncOpQueue::IWrappedOp::Start

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 46 · prototype

```
void UE::Online::FOnlineAsyncOpQueue::IWrappedOp::Start()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546002"></a>

## UE::Online::FOnlineAsyncOpQueue::IWrappedOp::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 47 · prototype

```
void UE::Online::FOnlineAsyncOpQueue::IWrappedOp::Cancel(const FOnlineError & Reason)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546003"></a>

## UE::Online::FOnlineAsyncOpQueue::IWrappedOp::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 48 · prototype

```
bool UE::Online::FOnlineAsyncOpQueue::IWrappedOp::IsComplete() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546004"></a>

## UE::Online::FOnlineAsyncOpQueue::IWrappedOp::OnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 49 · prototype

```
TOnlineEvent<void (void)> UE::Online::FOnlineAsyncOpQueue::IWrappedOp::OnComplete()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546005"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::~TWrappedOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 56 · prototype

```
UE::Online::FOnlineAsyncOpQueue::TWrappedOp::~TWrappedOp()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546006"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::TWrappedOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 58 · function

```
UE::Online::FOnlineAsyncOpQueue::TWrappedOp::TWrappedOp(TOnlineAsyncOp<OpType> & InOp,double InDelayInSeconds)
```

AST · строки 58–63

```
59 Инициализирует — : Op(InOp.AsShared()) , DelayInSeconds(InDelayInSeconds) , EnqueueCycles(InDelayInSeconds > 0.0 ? FPlatformTime::Cycles64() : 0)
62 Пустое тело функции.
```

<a id="sym-546007"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 65 · function

```
void UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start()
```

AST · строки 65–100

```
67 Записывает в OnCompleteHandle значение Op->OnComplete().Add([this, WeakThis = TWeakPtr<TWrappedOp<OpType>>(this->AsShared())](const TOnlineAsyncOp<OpType>&, const TOnlineResult<OpType>&) { TSharedPtr<TWrappedOp<OpType>> PinnedThis = WeakThis.Pin(); if (PinnedThis.IsValid()) { OnCompleteEvent.Broadcast(); } })
75 Если (DelayInSeconds > 0.0)
77   Объявляет — const double ElapsedTime = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - EnqueueCycles);
78   Если (DelayInSeconds > ElapsedTime)
80     Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("StartDelayedOnlineAsyncOp"), DelayInSeconds - ElapsedTime, [WeakOp = Op.ToWeakPtr()](float) { TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOp = WeakOp.Pin(); if (PinnedOp.IsValid()) { PinnedOp->Start(); } return false; })
91   Иначе
93     Вызывает Op->Start()
96 Иначе
98   Вызывает Op->Start()
```

<a id="sym-546008"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start::__anonb8097ee20102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 68 · function

```
UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start::__anonb8097ee20102(const TOnlineAsyncOp<OpType>&, const TOnlineResult<OpType>&)
```

Лямбда AST · строки 68–74

```
67 Захват лямбды — [this, WeakThis = TWeakPtr<TWrappedOp<OpType>>(this->AsShared())]
69 Объявляет — TSharedPtr<TWrappedOp<OpType>> PinnedThis = WeakThis.Pin();
70 Если (PinnedThis.IsValid())
72   Вызывает OnCompleteEvent.Broadcast()
```

<a id="sym-546009"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start::__anonb8097ee20202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 82 · function

```
UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Start::__anonb8097ee20202(float)
```

Лямбда AST · строки 82–89

```
81 Захват лямбды — [WeakOp = Op.ToWeakPtr()]
83 Объявляет — TSharedPtr<TOnlineAsyncOp<OpType>> PinnedOp = WeakOp.Pin();
84 Если (PinnedOp.IsValid())
86   Вызывает PinnedOp->Start()
88 Возвращает false
```

<a id="sym-546010"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 102 · function

```
void UE::Online::FOnlineAsyncOpQueue::TWrappedOp::Cancel(const FOnlineError & Reason)
```

AST · строки 102–110

```
104 Вызывает Op->Cancel(Reason)
106 Если (TickerHandle.IsValid())
108   Вызывает FTSTicker::RemoveTicker(TickerHandle)
```

<a id="sym-546011"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::IsComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 112 · function

```
bool UE::Online::FOnlineAsyncOpQueue::TWrappedOp::IsComplete() const
```

Возвращает результат Op->IsComplete без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает Op->IsComplete()
```

<a id="sym-546012"></a>

## UE::Online::FOnlineAsyncOpQueue::TWrappedOp::OnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 117 · function

```
TOnlineEvent<void (void)> UE::Online::FOnlineAsyncOpQueue::TWrappedOp::OnComplete()
```

AST · строки 117–120

```
119 Возвращает OnCompleteEvent
```

<a id="sym-546013"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::TryStartOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 137 · function

```
void UE::Online::FOnlineAsyncOpQueueParallel::TryStartOperations()
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-546014"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::IsIdle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 141 · function

```
bool UE::Online::FOnlineAsyncOpQueueParallel::IsIdle() const
```

AST · строки 141–144

```
143 Возвращает QueuedOperations.IsEmpty() && InFlightOperations.IsEmpty()
```

<a id="sym-546015"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::Enqueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 148 · function

```
void UE::Online::FOnlineAsyncOpQueueParallel::Enqueue(TSharedRef<IWrappedOp> & Operation)
```

Передаёт управление QueuedOperations.Enqueue с аргументами Operation. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает QueuedOperations.Enqueue(Operation)
```

<a id="sym-546016"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 153 · function

```
void UE::Online::FOnlineAsyncOpQueueParallel::Tick(float DeltaSeconds)
```

AST · строки 153–172

```
155 Цикл с условием — while (InFlightOperations.Num() < MaxConcurrentOperations)
157   Объявляет — TOptional<TSharedRef<IWrappedOp>> Operation = QueuedOperations.Dequeue();
158   Если (!Operation.IsSet())
160     Выходит из ближайшего цикла или switch — break;
163   Вызывает InFlightOperations.Emplace(Operation.GetValue(), Operation.GetValue()->OnComplete().Add([this, WeakOp = TWeakPtr<IWrappedOp>(Operation.GetValue())]() { InFlightOperations.RemoveAll([WeakOp](const TPair<TSharedRef<IWrappedOp>, FOnlineEventDelegateHandle>& InFlightOperation) { return InFlightOperation.Key == WeakOp; }); }))
170   Вызывает Operation.GetValue()->Start()
```

<a id="sym-546017"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::Tick::__anonb8097ee20302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 164 · function

```
UE::Online::FOnlineAsyncOpQueueParallel::Tick::__anonb8097ee20302()
```

Лямбда AST · строки 164–169

```
163 Захват лямбды — [this, WeakOp = TWeakPtr<IWrappedOp>(Operation.GetValue())]
165 Вызывает InFlightOperations.RemoveAll([WeakOp](const TPair<TSharedRef<IWrappedOp>, FOnlineEventDelegateHandle>& InFlightOperation) { return InFlightOperation.Key == WeakOp; })
```

<a id="sym-546018"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::Tick::__anonb8097ee20302::__anonb8097ee20402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 166 · function

```
UE::Online::FOnlineAsyncOpQueueParallel::Tick::__anonb8097ee20302::__anonb8097ee20402(const TPair<TSharedRef<IWrappedOp>, FOnlineEventDelegateHandle>& InFlightOperation)
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [WeakOp]
167 Возвращает InFlightOperation.Key == WeakOp
```

<a id="sym-546019"></a>

## UE::Online::FOnlineAsyncOpQueueParallel::SetMaxConcurrentOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 174 · function

```
void UE::Online::FOnlineAsyncOpQueueParallel::SetMaxConcurrentOperations(int InMaxConcurrentOperations)
```

AST · строки 174–174

```
174 Вызывает check(InMaxConcurrentOperations > 0)
174 Записывает в MaxConcurrentOperations значение InMaxConcurrentOperations
```

<a id="sym-546020"></a>

## UE::Online::FOnlineAsyncOpQueueSerial::FOnlineAsyncOpQueueSerial

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 184 · function

```
UE::Online::FOnlineAsyncOpQueueSerial::FOnlineAsyncOpQueueSerial(FOnlineAsyncOpQueueParallel & InParentQueue)
```

AST · строки 184–187

```
185 Инициализирует — : ParentQueue(InParentQueue)
186 Пустое тело функции.
```

<a id="sym-546021"></a>

## UE::Online::FOnlineAsyncOpQueueSerial::~FOnlineAsyncOpQueueSerial

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 189 · function

```
UE::Online::FOnlineAsyncOpQueueSerial::~FOnlineAsyncOpQueueSerial()
```

AST · строки 189–196

```
191 Если (InFlightOperation.IsValid())
193   Вызывает ContinuationDelegateHandle.Unbind()
194   Вызывает InFlightOperation.Reset()
```

<a id="sym-546022"></a>

## UE::Online::FOnlineAsyncOpQueueSerial::TryStartOperations

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 198 · function

```
void UE::Online::FOnlineAsyncOpQueueSerial::TryStartOperations()
```

AST · строки 198–215

```
200 Если (!InFlightOperation.IsValid() || InFlightOperation->IsComplete())
202   Если (TOptional<TSharedRef<IWrappedOp>> Operation = QueuedOperations.Dequeue())
204     Записывает в InFlightOperation значение Operation.GetValue()
206     Вызывает ParentQueue.Enqueue(Operation.GetValue())
208     Записывает в ContinuationDelegateHandle значение InFlightOperation->OnComplete().Add([this]() { InFlightOperation.Reset(); TryStartOperations(); })
```

<a id="sym-546023"></a>

## UE::Online::FOnlineAsyncOpQueueSerial::TryStartOperations::__anonb8097ee20502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 209 · function

```
UE::Online::FOnlineAsyncOpQueueSerial::TryStartOperations::__anonb8097ee20502()
```

Лямбда AST · строки 209–212

```
208 Захват лямбды — [this]
210 Вызывает InFlightOperation.Reset()
211 Вызывает TryStartOperations()
```

<a id="sym-546024"></a>

## UE::Online::FOnlineAsyncOpQueueSerial::IsIdle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineAsyncOpQueue.h, строка 217 · function

```
bool UE::Online::FOnlineAsyncOpQueueSerial::IsIdle() const
```

AST · строки 217–220

```
219 Возвращает QueuedOperations.IsEmpty() && !InFlightOperation.IsValid()
```

<a id="sym-546025"></a>

## UE::Online::TOnlineComponent::TOnlineComponent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 19 · prototype

```
UE::Online::TOnlineComponent::TOnlineComponent(const TOnlineComponent &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546026"></a>

## UE::Online::TOnlineComponent::TOnlineComponent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 20 · prototype

```
UE::Online::TOnlineComponent::TOnlineComponent(TOnlineComponent &&)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546027"></a>

## UE::Online::TOnlineComponent::TOnlineComponent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 24 · function

```
UE::Online::TOnlineComponent::TOnlineComponent(const FString & ComponentName,FOnlineServicesCommon & InServices)
```

AST · строки 24–30

```
25 Инициализирует — : Services(InServices) , WeakThis(TSharedPtr<ComponentType>(InServices.AsShared(), static_cast<ComponentType*>(this))) , InterfaceName(ComponentName) , SerialQueue(InServices.GetParallelQueue())
29 Пустое тело функции.
```

<a id="sym-546028"></a>

## UE::Online::TOnlineComponent::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 32 · function

```
void UE::Online::TOnlineComponent::Initialize()
```

AST · строки 32–37

```
34 Вызывает Services.RegisterExecHandler(InterfaceName, MakeUnique<TOnlineComponentExecHandler<TOnlineComponent<ComponentType>>>(this))
35 Вызывает RegisterCommands()
36 Вызывает UpdateConfig()
```

<a id="sym-546029"></a>

## UE::Online::TOnlineComponent::PostInitialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 38 · function

```
void UE::Online::TOnlineComponent::PostInitialize()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-546030"></a>

## UE::Online::TOnlineComponent::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 39 · function

```
void UE::Online::TOnlineComponent::UpdateConfig()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-546031"></a>

## UE::Online::TOnlineComponent::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 40 · function

```
void UE::Online::TOnlineComponent::Tick(float DeltaSeconds)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-546032"></a>

## UE::Online::TOnlineComponent::PreShutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 41 · function

```
void UE::Online::TOnlineComponent::PreShutdown()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-546033"></a>

## UE::Online::TOnlineComponent::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 42 · function

```
void UE::Online::TOnlineComponent::Shutdown()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-546034"></a>

## UE::Online::TOnlineComponent::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 45 · function

```
bool UE::Online::TOnlineComponent::LoadConfig(StructType & Struct,const FString & OperationName=FString ()) const
```

AST · строки 45–48

```
47 Возвращает GetServices().LoadConfig(Struct, GetConfigName(), OperationName)
```

<a id="sym-546035"></a>

## UE::Online::TOnlineComponent::GetConfigName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 50 · function

```
const FString & UE::Online::TOnlineComponent::GetConfigName() const
```

Границы Ctags · строки 50–50

```
50 Возвращает InterfaceName
```

<a id="sym-546036"></a>

## UE::Online::TOnlineComponent::GetOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 53 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::TOnlineComponent::GetOp(typename OpType::Params && Params)
```

AST · строки 53–58

```
55 Объявляет — TOnlineAsyncOpRef<OpType> Op = Services.template GetOp<OpType>(MoveTemp(Params), GetConfigSectionHierarchy(OpType::Name));
56 Вызывает Op->SetInterfaceName(InterfaceName)
57 Возвращает Op
```

<a id="sym-546037"></a>

## UE::Online::TOnlineComponent::GetJoinableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 61 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::TOnlineComponent::GetJoinableOp(typename OpType::Params && Params)
```

AST · строки 61–66

```
63 Объявляет — TOnlineAsyncOpRef<OpType> Op = Services.template GetJoinableOp<OpType, ParamsFuncsType>(MoveTemp(Params), GetConfigSectionHierarchy(OpType::Name));
64 Вызывает Op->SetInterfaceName(InterfaceName)
65 Возвращает Op
```

<a id="sym-546038"></a>

## UE::Online::TOnlineComponent::GetMergeableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 69 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::TOnlineComponent::GetMergeableOp(typename OpType::Params && Params)
```

AST · строки 69–74

```
71 Объявляет — TOnlineAsyncOpRef<OpType> Op = Services.template GetMergeableOp<OpType, ParamsFuncsType>(MoveTemp(Params), GetConfigSectionHierarchy(OpType::Name));
72 Вызывает Op->SetInterfaceName(InterfaceName)
73 Возвращает Op
```

<a id="sym-546039"></a>

## UE::Online::TOnlineComponent::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 77 · function

```
ServicesType & UE::Online::TOnlineComponent::GetServices()
```

Границы Ctags · строки 77–80

```
79 Возвращает static_cast<ServicesType&>(Services)
```

<a id="sym-546040"></a>

## UE::Online::TOnlineComponent::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 83 · function

```
const ServicesType & UE::Online::TOnlineComponent::GetServices() const
```

Границы Ctags · строки 83–86

```
85 Возвращает static_cast<const ServicesType&>(Services)
```

<a id="sym-546041"></a>

## UE::Online::TOnlineComponent::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 89 · function

```
FOnlineAsyncOpQueue & UE::Online::TOnlineComponent::GetSerialQueue()
```

Границы Ctags · строки 89–92

```
91 Возвращает SerialQueue
```

<a id="sym-546042"></a>

## UE::Online::TOnlineComponent::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 95 · function

```
FOnlineAsyncOpQueue & UE::Online::TOnlineComponent::GetSerialQueue(const FAccountId & AccountId)
```

Границы Ctags · строки 95–104

```
97 Объявляет — TUniquePtr<FOnlineAsyncOpQueueSerial>* Queue = PerUserSerialQueue.Find(AccountId);
98 Если (Queue == nullptr)
100   Записывает в Queue значение &PerUserSerialQueue.Emplace(AccountId, MakeUnique<FOnlineAsyncOpQueueSerial>(GetServices().GetParallelQueue()))
103 Возвращает **Queue
```

<a id="sym-546043"></a>

## UE::Online::TOnlineComponent::GetConfigSectionHeiarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 107 · function

```
TArray<FString> UE::Online::TOnlineComponent::GetConfigSectionHeiarchy(const FString & OperationName=FString ())
```

Возвращает результат GetConfigSectionHierarchy с аргументами OperationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает GetConfigSectionHierarchy(OperationName)
```

<a id="sym-546044"></a>

## UE::Online::TOnlineComponent::GetConfigSectionHeirarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 113 · function

```
TArray<FString> UE::Online::TOnlineComponent::GetConfigSectionHeirarchy(const FString & OperationName=FString ())
```

Возвращает результат GetConfigSectionHierarchy с аргументами OperationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetConfigSectionHierarchy(OperationName)
```

<a id="sym-546045"></a>

## UE::Online::TOnlineComponent::GetConfigSectionHierarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 118 · function

```
TArray<FString> UE::Online::TOnlineComponent::GetConfigSectionHierarchy(const FString & OperationName=FString ())
```

AST · строки 118–133

```
120 Объявляет — TArray<FString> SectionHierarchy;
121 Объявляет — FString SectionName = TEXT("OnlineServices");
122 Вызывает SectionHierarchy.Add(SectionName)
123 Обновляет SectionName операцией += с TEXT(".") + GetServices().GetServiceConfigName()
124 Вызывает SectionHierarchy.Add(SectionName)
125 Обновляет SectionName операцией += с TEXT(".") + GetConfigName()
126 Вызывает SectionHierarchy.Add(SectionName)
127 Если (!OperationName.IsEmpty())
129   Обновляет SectionName операцией += с TEXT(".") + OperationName
130   Вызывает SectionHierarchy.Add(SectionName)
132 Возвращает SectionHierarchy
```

<a id="sym-546046"></a>

## UE::Online::TOnlineComponent::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 135 · function

```
void UE::Online::TOnlineComponent::RegisterCommands()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-546047"></a>

## UE::Online::TOnlineComponent::RegisterCommand

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 139 · function

```
void UE::Online::TOnlineComponent::RegisterCommand(T MemberFunction)
```

AST · строки 139–145

```
141 Операция — using InterfaceType = typename Private::TOnlineInterfaceOperationMemberFunctionPtrTraits<T>::InterfaceType;
142 Операция — static_assert(std::is_base_of_v<ComponentType, InterfaceType> || std::is_same_v<ComponentType, InterfaceType>);
144 Вызывает RegisterCommand(static_cast<InterfaceType*>(this), MemberFunction)
```

<a id="sym-546048"></a>

## UE::Online::TOnlineComponent::RegisterCommand

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 149 · function

```
void UE::Online::TOnlineComponent::RegisterCommand(InterfaceType * Interface,T MemberFunction)
```

AST · строки 149–155

```
151 Объявляет — TOnlineInterfaceOperationExecHandler<InterfaceType, T>* Handler = new TOnlineInterfaceOperationExecHandler<InterfaceType, T>(Interface, MemberFunction);
153 Объявляет — const TCHAR* Name = Private::TOnlineInterfaceOperationMemberFunctionPtrTraits<T>::OpType::Name;
154 Вызывает ExecCommands.Emplace(Name, Handler)
```

<a id="sym-546049"></a>

## UE::Online::TOnlineComponent::RegisterExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 158 · function

```
void UE::Online::TOnlineComponent::RegisterExecHandler(const FString & Name,TUniquePtr<IOnlineExecHandler> && Handler)
```

AST · строки 158–161

```
160 Вызывает ExecCommands.Emplace(Name, MoveTemp(Handler))
```

<a id="sym-546050"></a>

## UE::Online::TOnlineComponent::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 163 · function

```
bool UE::Online::TOnlineComponent::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 163–179

```
165 Объявляет — FString Command;
166 Если (FParse::Token(Cmd, Command, false))
168   Если (TUniquePtr<IOnlineExecHandler>* ExecHandler = ExecCommands.Find(Command))
170     Возвращает (*ExecHandler)->Exec(World, Cmd, Ar)
172   Иначе
172     Если (Command == TEXT("HELP"))
174       Возвращает Help(World, Cmd, Ar)
178 Возвращает false
```

<a id="sym-546051"></a>

## UE::Online::TOnlineComponent::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 181 · function

```
bool UE::Online::TOnlineComponent::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 181–189

```
183 Перебор — for (const TPair<FString, TUniquePtr<IOnlineExecHandler>>& Command : ExecCommands)
185   Вызывает Command.Value->Help(World, Cmd, Ar)
188 Возвращает false
```

<a id="sym-546052"></a>

## UE::Online::TOnlineComponent::AsShared

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 192 · function

```
TSharedRef<ComponentType> UE::Online::TOnlineComponent::AsShared()
```

AST · строки 192–197

```
194 Объявляет — TSharedPtr<ComponentType> SharedThis(WeakThis.Pin());
195 Вызывает check(SharedThis.Get() == this)
196 Возвращает MoveTemp(SharedThis).ToSharedRef()
```

<a id="sym-546053"></a>

## UE::Online::TOnlineComponent::AsShared

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 199 · function

```
TSharedRef<ComponentType const> UE::Online::TOnlineComponent::AsShared() const
```

AST · строки 199–204

```
201 Объявляет — TSharedPtr<ComponentType const> SharedThis(WeakThis.Pin());
202 Вызывает check(SharedThis.Get() == this)
203 Возвращает MoveTemp(SharedThis).ToSharedRef()
```

<a id="sym-546054"></a>

## UE::Online::TOnlineComponent::AsWeak

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 206 · function

```
TWeakPtr<ComponentType> UE::Online::TOnlineComponent::AsWeak()
```

AST · строки 206–209

```
208 Возвращает WeakThis
```

<a id="sym-546055"></a>

## UE::Online::TOnlineComponent::AsWeak

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 211 · function

```
TWeakPtr<ComponentType const> UE::Online::TOnlineComponent::AsWeak() const
```

AST · строки 211–214

```
213 Возвращает WeakThis
```

<a id="sym-546056"></a>

## UE::Online::TOnlineComponent::SharedThis

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 218 · function

```
TSharedRef<OtherType> UE::Online::TOnlineComponent::SharedThis(OtherType * ThisPtr)
```

AST · строки 218–221

```
220 Возвращает StaticCastSharedRef<OtherType>(ThisPtr->AsShared())
```

<a id="sym-546057"></a>

## UE::Online::TOnlineComponent::SharedThis

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponent.h, строка 224 · function

```
TSharedRef<OtherType const> UE::Online::TOnlineComponent::SharedThis(const OtherType * ThisPtr)
```

AST · строки 224–227

```
226 Возвращает StaticCastSharedRef<OtherType const>(ThisPtr->AsShared())
```

<a id="sym-546058"></a>

## UE::Online::FOnlineComponentRegistry::Register

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 21 · function

```
void UE::Online::FOnlineComponentRegistry::Register(ParamTypes &&...Params)
```

AST · строки 21–29

```
23 Если (Get<ComponentType>() == nullptr)
25   Объявляет — TUniquePtr<IComponentWrapper> Component = MakeUnique<TComponentWrapper<ComponentType>>(Forward<ParamTypes>(Params)...);
27   Вызывает Components.Add(MoveTemp(Component))
```

<a id="sym-546059"></a>

## UE::Online::FOnlineComponentRegistry::Unregister

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 35 · function

```
void UE::Online::FOnlineComponentRegistry::Unregister()
```

AST · строки 35–41

```
37 Вызывает Components.RemoveAll([](const TUniquePtr<IComponentWrapper>& WrappedComponent) { return WrappedComponent->IsA(TOnlineTypeInfo<ComponentType>::GetTypeName()); })
```

<a id="sym-546060"></a>

## UE::Online::FOnlineComponentRegistry::Unregister::__anon9361e3ec0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 38 · function

```
UE::Online::FOnlineComponentRegistry::Unregister::__anon9361e3ec0102(const TUniquePtr<IComponentWrapper>& WrappedComponent)
```

Лямбда AST · строки 38–40

```
37 Захват лямбды — []
39 Возвращает WrappedComponent->IsA(TOnlineTypeInfo<ComponentType>::GetTypeName())
```

<a id="sym-546061"></a>

## UE::Online::FOnlineComponentRegistry::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 48 · function

```
ComponentType * UE::Online::FOnlineComponentRegistry::Get() const
```

AST · строки 48–58

```
50 Объявляет — const FOnlineTypeName TypeName = TOnlineTypeInfo<ComponentType>::GetTypeName();
51 Объявляет — const TUniquePtr<IComponentWrapper>* WrappedComponent = Components.FindByPredicate([&TypeName](const TUniquePtr<IComponentWrapper>& WrappedComponent) { return WrappedComponent->IsA(TypeName); });
52 Если (WrappedComponent)
54   Объявляет — typename Meta::TBaseClass<ComponentType>::Type* BasePtr = static_cast<typename Meta::TBaseClass<ComponentType>::Type*>((*WrappedComponent)->GetBase());
55   Возвращает static_cast<ComponentType*>(BasePtr)
57 Возвращает nullptr
```

<a id="sym-546062"></a>

## UE::Online::FOnlineComponentRegistry::Get::__anon9361e3ec0202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 51 · function

```
UE::Online::FOnlineComponentRegistry::Get::__anon9361e3ec0202(const TUniquePtr<IComponentWrapper>& WrappedComponent)
```

Лямбда AST · строки 51–51

```
51 Захват лямбды — [&TypeName]
51 Возвращает WrappedComponent->IsA(TypeName)
```

<a id="sym-546063"></a>

## UE::Online::FOnlineComponentRegistry::AssignBaseSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 61 · function

```
void UE::Online::FOnlineComponentRegistry::AssignBaseSharedPtr(const FOnlineTypeName & TypeName,void * OutBaseInterfaceSP)
```

AST · строки 61–68

```
63 Объявляет — const TUniquePtr<IComponentWrapper>* WrappedComponent = Components.FindByPredicate([&TypeName](const TUniquePtr<IComponentWrapper>& WrappedComponent) { return WrappedComponent->IsA(TypeName); });
64 Если (WrappedComponent)
66   Вызывает (*WrappedComponent)->AssignBaseSharedPtr(OutBaseInterfaceSP)
```

<a id="sym-546064"></a>

## UE::Online::FOnlineComponentRegistry::AssignBaseSharedPtr::__anon9361e3ec0302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 63 · function

```
UE::Online::FOnlineComponentRegistry::AssignBaseSharedPtr::__anon9361e3ec0302(const TUniquePtr<IComponentWrapper>& WrappedComponent)
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [&TypeName]
63 Возвращает WrappedComponent->IsA(TypeName)
```

<a id="sym-546065"></a>

## UE::Online::FOnlineComponentRegistry::Visit

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 74 · function

```
void UE::Online::FOnlineComponentRegistry::Visit(CallableType && Callable,ParamTypes &&...Params)
```

AST · строки 74–80

```
76 Перебор — for (TUniquePtr<IComponentWrapper>& Component : Components)
78   Вызывает Invoke(Callable, *Component, Forward<ParamTypes>(Params)...)
```

<a id="sym-546066"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::~IComponentWrapper

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 86 · prototype

```
UE::Online::FOnlineComponentRegistry::IComponentWrapper::~IComponentWrapper()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546067"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::GetBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 87 · prototype

```
void * UE::Online::FOnlineComponentRegistry::IComponentWrapper::GetBase()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546068"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::AssignBaseSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 88 · prototype

```
void UE::Online::FOnlineComponentRegistry::IComponentWrapper::AssignBaseSharedPtr(void * OutSP)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546069"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::IsA

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 89 · prototype

```
bool UE::Online::FOnlineComponentRegistry::IComponentWrapper::IsA(FOnlineTypeName TypeName) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546070"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 90 · prototype

```
FOnlineTypeName UE::Online::FOnlineComponentRegistry::IComponentWrapper::GetTypeName() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546071"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 91 · prototype

```
IOnlineComponent * UE::Online::FOnlineComponentRegistry::IComponentWrapper::Get()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546072"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 92 · prototype

```
const IOnlineComponent * UE::Online::FOnlineComponentRegistry::IComponentWrapper::Get() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546073"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator *

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 93 · function

```
IOnlineComponent & UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator *()
```

Границы Ctags · строки 93–93

```
93 Возвращает *Get()
```

<a id="sym-546074"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator *

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 94 · function

```
const IOnlineComponent & UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator *() const
```

Границы Ctags · строки 94–94

```
94 Возвращает *Get()
```

<a id="sym-546075"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator ->

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 95 · function

```
IOnlineComponent * UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator ->()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает Get()
```

<a id="sym-546076"></a>

## UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator ->

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 96 · function

```
const IOnlineComponent * UE::Online::FOnlineComponentRegistry::IComponentWrapper::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает Get()
```

<a id="sym-546077"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::TComponentWrapper

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 104 · function

```
UE::Online::FOnlineComponentRegistry::TComponentWrapper::TComponentWrapper(TArgs &&...Args)
```

AST · строки 104–107

```
105 Инициализирует — : Object(Forward<TArgs>(Args)...)
106 Пустое тело функции.
```

<a id="sym-546078"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::~TComponentWrapper

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 109 · prototype

```
UE::Online::FOnlineComponentRegistry::TComponentWrapper::~TComponentWrapper()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546079"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::GetBase

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 111 · function

```
void * UE::Online::FOnlineComponentRegistry::TComponentWrapper::GetBase()
```

AST · строки 111–114

```
113 Возвращает static_cast<void*>(static_cast<Meta::TBaseClass_T<T>*>(&Object))
```

<a id="sym-546080"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::AssignBaseSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 116 · function

```
void UE::Online::FOnlineComponentRegistry::TComponentWrapper::AssignBaseSharedPtr(void * OutSP)
```

AST · строки 116–121

```
119 Объявляет — TSharedPtr<Meta::TBaseClass_T<T>>& SP = *static_cast<TSharedPtr<Meta::TBaseClass_T<T>>*>(OutSP);
120 Записывает в SP значение Object.AsShared()
```

<a id="sym-546081"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::IsA

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 123 · function

```
bool UE::Online::FOnlineComponentRegistry::TComponentWrapper::IsA(FOnlineTypeName TypeName) const
```

AST · строки 123–126

```
125 Возвращает TOnlineTypeInfo<T>::IsA(TypeName)
```

<a id="sym-546082"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 128 · function

```
FOnlineTypeName UE::Online::FOnlineComponentRegistry::TComponentWrapper::GetTypeName() const
```

AST · строки 128–131

```
130 Возвращает TOnlineTypeInfo<T>::GetTypeName()
```

<a id="sym-546083"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 133 · function

```
IOnlineComponent * UE::Online::FOnlineComponentRegistry::TComponentWrapper::Get()
```

Применяет унарный оператор & к Object и возвращает результат.

AST · строки 133–136

```
135 Возвращает &Object
```

<a id="sym-546084"></a>

## UE::Online::FOnlineComponentRegistry::TComponentWrapper::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineComponentRegistry.h, строка 138 · function

```
const IOnlineComponent * UE::Online::FOnlineComponentRegistry::TComponentWrapper::Get() const
```

Применяет унарный оператор & к Object и возвращает результат.

AST · строки 138–141

```
140 Возвращает &Object
```

<a id="sym-546085"></a>

## UE::Online::Private::ParseValueFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 20 · function

```
T UE::Online::Private::ParseValueFromString(const FString & StringValue)
```

AST · строки 20–72

```
22 Если (std::is_same_v<T, FText>)
24   Объявляет — FText TextValue;
25   Вызывает FTextStringHelper::ReadFromBuffer(*StringValue, TextValue)
26   Возвращает TextValue
28 Иначе
28   Если (std::is_same_v<T, FName>)
30     Возвращает FName(*StringValue)
32   Иначе
32     Если (std::is_same_v<T, bool>)
34       Возвращает FCString::ToBool(*StringValue)
36     Иначе
36       Если (std::is_same_v<T, int32>)
38         Возвращает FCString::Strtoi(*StringValue, nullptr, 10)
40       Иначе
40         Если (std::is_same_v<T, uint32>)
42           Возвращает (uint32)FCString::Strtoui64(*StringValue, nullptr, 10)
44         Иначе
44           Если (std::is_same_v<T, int64>)
46             Возвращает FCString::Strtoi64(*StringValue, nullptr, 10)
48           Иначе
48             Если (std::is_same_v<T, uint64>)
50               Возвращает FCString::Strtoui64(*StringValue, nullptr, 10)
52             Иначе
52               Если (std::is_same_v<T, float>)
54                 Возвращает FCString::Atof(*StringValue)
56               Иначе
56                 Если (std::is_same_v<T, double>)
58                   Возвращает FCString::Atod(*StringValue)
60                 Иначе
60                   Если (std::is_enum_v<T> || std::is_same_v<T, FSchemaVariant>)
63                     Объявляет — T OutValue;
64                     Объявляет — using ::LexFromString;
65                     Вызывает LexFromString(OutValue, *StringValue)
66                     Возвращает OutValue
68                   Иначе
70                     Операция — static_assert(MissingCase<T>, "ParseValueFromString missing implementation for type T");
```

<a id="sym-546086"></a>

## UE::Online::IOnlineConfigStruct::~IOnlineConfigStruct

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 82 · prototype

```
UE::Online::IOnlineConfigStruct::~IOnlineConfigStruct()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546087"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 84 · prototype

```
bool UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,FString & Value)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546088"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 85 · prototype

```
int32 UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,TArray<FString> & Value)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546089"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 86 · prototype

```
bool UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546090"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 87 · prototype

```
int32 UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546091"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 90 · function

```
bool UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,T & Value)
```

AST · строки 90–117

```
92 Если (TModels_V<Meta::COnlineMetadataAvailable, T>)
94   Объявляет — IOnlineConfigStructPtr ConfigStructPtr;
95   Если (GetValue(Key, ConfigStructPtr))
97     Объявляет — T Result;
98     Вызывает Meta::VisitFields(Result, [&ConfigStructPtr](const TCHAR* FieldName, auto& Field) { ConfigStructPtr->GetValue(FieldName, Field); })
103     Записывает в Value значение MoveTemp(Result)
104     Возвращает true
107 Иначе
109   Объявляет — FString StringValue;
110   Если (GetValue(Key, StringValue))
112     Записывает в Value значение Private::ParseValueFromString<T>(StringValue)
113     Возвращает true
116 Возвращает false
```

<a id="sym-546092"></a>

## UE::Online::IOnlineConfigStruct::GetValue::__anon73b08fd60102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 100 · function

```
UE::Online::IOnlineConfigStruct::GetValue::__anon73b08fd60102(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — [&ConfigStructPtr]
101 Вызывает ConfigStructPtr->GetValue(FieldName, Field)
```

<a id="sym-546093"></a>

## UE::Online::IOnlineConfigStruct::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 120 · function

```
int32 UE::Online::IOnlineConfigStruct::GetValue(const TCHAR * Key,TArray<T> & Value)
```

AST · строки 120–155

```
122 Вызывает Value.Empty()
124 Если (TModels_V<Meta::COnlineMetadataAvailable, T>)
126   Объявляет — TArray<IOnlineConfigStructPtr> ConfigStructPtrArray;
127   Если (GetValue(Key, ConfigStructPtrArray) > 0)
129     Вызывает Value.Reserve(ConfigStructPtrArray.Num())
130     Перебор — for (const IOnlineConfigStructPtr& ConfigStructPtr : ConfigStructPtrArray)
132       Объявляет — T& Struct = Value.Emplace_GetRef();
133       Вызывает Meta::VisitFields(Struct, [&ConfigStructPtr](const TCHAR* FieldName, auto& Field) { ConfigStructPtr->GetValue(FieldName, Field); })
141 Иначе
143   Объявляет — TArray<FString> StringArray;
144   Если (GetValue(Key, StringArray) > 0)
146     Вызывает Value.Reserve(StringArray.Num())
147     Перебор — for (const FString& StringValue : StringArray)
149       Вызывает Value.Emplace(Private::ParseValueFromString<T>(StringValue))
154 Возвращает Value.Num()
```

<a id="sym-546094"></a>

## UE::Online::IOnlineConfigStruct::GetValue::__anon73b08fd60202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 135 · function

```
UE::Online::IOnlineConfigStruct::GetValue::__anon73b08fd60202(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&ConfigStructPtr]
136 Вызывает ConfigStructPtr->GetValue(FieldName, Field)
```

<a id="sym-546095"></a>

## UE::Online::IOnlineConfigProvider::~IOnlineConfigProvider

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 181 · prototype

```
UE::Online::IOnlineConfigProvider::~IOnlineConfigProvider()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546096"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 192 · prototype

```
bool UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,FString & Value)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546097"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 203 · prototype

```
int32 UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546098"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 205 · prototype

```
bool UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546099"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 207 · prototype

```
int32 UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546100"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 210 · function

```
bool UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,T & Value)
```

AST · строки 210–237

```
212 Если (TModels_V<Meta::COnlineMetadataAvailable, T>)
214   Объявляет — IOnlineConfigStructPtr ConfigStructPtr;
215   Если (GetValue(Section, Key, ConfigStructPtr))
217     Объявляет — T Result;
218     Вызывает Meta::VisitFields(Result, [&ConfigStructPtr](const TCHAR* FieldName, auto& Field) { ConfigStructPtr->GetValue(FieldName, Field); })
223     Записывает в Value значение MoveTemp(Result)
224     Возвращает true
227 Иначе
229   Объявляет — FString StringValue;
230   Если (GetValue(Section, Key, StringValue))
232     Записывает в Value значение Private::ParseValueFromString<T>(StringValue)
233     Возвращает true
236 Возвращает false
```

<a id="sym-546101"></a>

## UE::Online::IOnlineConfigProvider::GetValue::__anon73b08fd60302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 220 · function

```
UE::Online::IOnlineConfigProvider::GetValue::__anon73b08fd60302(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 220–222

```
219 Захват лямбды — [&ConfigStructPtr]
221 Вызывает ConfigStructPtr->GetValue(FieldName, Field)
```

<a id="sym-546102"></a>

## UE::Online::IOnlineConfigProvider::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 240 · function

```
int32 UE::Online::IOnlineConfigProvider::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<T> & Value)
```

AST · строки 240–274

```
242 Объявляет — int32 NumInitialElements = Value.Num();
243 Если (TModels_V<Meta::COnlineMetadataAvailable, T>)
245   Объявляет — TArray<IOnlineConfigStructPtr> ConfigStructPtrArray;
246   Если (GetValue(Section, Key, ConfigStructPtrArray) > 0)
248     Вызывает Value.Reserve(ConfigStructPtrArray.Num() + NumInitialElements)
249     Перебор — for (const IOnlineConfigStructPtr& ConfigStructPtr : ConfigStructPtrArray)
251       Объявляет — T& Struct = Value.Emplace_GetRef();
252       Вызывает Meta::VisitFields(Struct, [&ConfigStructPtr](const TCHAR* FieldName, auto& Field) { ConfigStructPtr->GetValue(FieldName, Field); })
260 Иначе
262   Объявляет — TArray<FString> StringArray;
263   Если (GetValue(Section, Key, StringArray) > 0)
265     Вызывает Value.Reserve(StringArray.Num() + NumInitialElements)
266     Перебор — for (const FString& StringValue : StringArray)
268       Вызывает Value.Emplace(Private::ParseValueFromString<T>(StringValue))
273 Возвращает Value.Num() - NumInitialElements
```

<a id="sym-546103"></a>

## UE::Online::IOnlineConfigProvider::GetValue::__anon73b08fd60402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 254 · function

```
UE::Online::IOnlineConfigProvider::GetValue::__anon73b08fd60402(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 254–256

```
253 Захват лямбды — [&ConfigStructPtr]
255 Вызывает ConfigStructPtr->GetValue(FieldName, Field)
```

<a id="sym-546104"></a>

## UE::Online::FOnlineConfigStructGConfig::~FOnlineConfigStructGConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 280 · prototype

```
UE::Online::FOnlineConfigStructGConfig::~FOnlineConfigStructGConfig()
```

Явное объявление · строки 280–280

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546105"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 282 · prototype

```
UE_API bool UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,FString & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545300)

<a id="sym-546106"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 283 · prototype

```
UE_API int32 UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545301)

<a id="sym-546107"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 284 · prototype

```
UE_API bool UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545302)

<a id="sym-546108"></a>

## UE::Online::FOnlineConfigStructGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 285 · prototype

```
UE_API int32 UE::Online::FOnlineConfigStructGConfig::GetValue(const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545303)

<a id="sym-546109"></a>

## UE::Online::FOnlineConfigStructGConfig::FPrivateToken::FPrivateToken

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 288 · prototype

```
UE::Online::FOnlineConfigStructGConfig::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 288–288

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546110"></a>

## UE::Online::FOnlineConfigStructGConfig::FOnlineConfigStructGConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 291 · function

```
UE::Online::FOnlineConfigStructGConfig::FOnlineConfigStructGConfig(FPrivateToken)
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-546111"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateStruct

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 298 · prototype

```
UE_API IOnlineConfigStructPtr UE::Online::FOnlineConfigStructGConfig::CreateStruct(const FString & InConfigValue)
```

[Разбор связанной реализации](symbols-0546.md#sym-545296)

<a id="sym-546112"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateStructArray

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 299 · prototype

```
UE_API TArray<IOnlineConfigStructPtr> UE::Online::FOnlineConfigStructGConfig::CreateStructArray(const FString & InConfigValue)
```

[Разбор связанной реализации](symbols-0546.md#sym-545297)

<a id="sym-546113"></a>

## UE::Online::FOnlineConfigStructGConfig::ParseStruct

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 300 · prototype

```
UE_API const TCHAR * UE::Online::FOnlineConfigStructGConfig::ParseStruct(const TCHAR * InStr,IOnlineConfigStructPtr & OutPtr)
```

[Разбор связанной реализации](symbols-0546.md#sym-545298)

<a id="sym-546114"></a>

## UE::Online::FOnlineConfigStructGConfig::CreateValueArray

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 301 · prototype

```
UE_API TArray<FString> UE::Online::FOnlineConfigStructGConfig::CreateValueArray(const FString & InConfigValue)
```

[Разбор связанной реализации](symbols-0546.md#sym-545299)

<a id="sym-546115"></a>

## UE::Online::FOnlineConfigProviderGConfig::FOnlineConfigProviderGConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 312 · function

```
UE::Online::FOnlineConfigProviderGConfig::FOnlineConfigProviderGConfig(const FString & InConfigFile)
```

AST · строки 312–315

```
313 Инициализирует — : ConfigFile(InConfigFile)
314 Пустое тело функции.
```

<a id="sym-546116"></a>

## UE::Online::FOnlineConfigProviderGConfig::~FOnlineConfigProviderGConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 316 · prototype

```
UE::Online::FOnlineConfigProviderGConfig::~FOnlineConfigProviderGConfig()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546117"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 318 · prototype

```
UE_API bool UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,FString & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545304)

<a id="sym-546118"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 319 · prototype

```
UE_API int32 UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<FString> & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545305)

<a id="sym-546119"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 320 · prototype

```
UE_API bool UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,IOnlineConfigStructPtr & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545306)

<a id="sym-546120"></a>

## UE::Online::FOnlineConfigProviderGConfig::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 321 · prototype

```
UE_API int32 UE::Online::FOnlineConfigProviderGConfig::GetValue(const TCHAR * Section,const TCHAR * Key,TArray<IOnlineConfigStructPtr> & Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545307)

<a id="sym-546121"></a>

## UE::Online::Private::LoadConfigStructMemberValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 330 · function

```
bool UE::Online::Private::LoadConfigStructMemberValue(IOnlineConfigStruct & ConfigStruct,const TCHAR * Key,T & Value)
```

AST · строки 330–341

```
332 Если (std::is_same_v<decltype(ConfigStruct.GetValue(Key, Value)), bool>)
334   Возвращает ConfigStruct.GetValue(Key, Value)
336 Иначе
338   Операция — static_assert(std::is_same_v<decltype(ConfigStruct.GetValue(Key, Value)), int32>, "IOnlineConfigStruct::GetValue must return bool or int32");
339   Возвращает ConfigStruct.GetValue(Key, Value) > 0
```

<a id="sym-546122"></a>

## UE::Online::Private::LoadConfigValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 344 · function

```
bool UE::Online::Private::LoadConfigValue(IOnlineConfigProvider & Provider,const TCHAR * Section,const TCHAR * Key,T & Value)
```

AST · строки 344–355

```
346 Если (std::is_same_v<decltype(Provider.GetValue(Section, Key, Value)), bool>)
348   Возвращает Provider.GetValue(Section, Key, Value)
350 Иначе
352   Операция — static_assert(std::is_same_v<decltype(Provider.GetValue(Section, Key, Value)), int32>, "IOnlineConfigProvider::GetValue must return bool or int32");
353   Возвращает Provider.GetValue(Section, Key, Value) > 0
```

<a id="sym-546123"></a>

## UE::Online::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 370 · function

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::LoadConfig(IOnlineConfigProvider & Provider,const FString & Section,T & Value)
```

AST · строки 370–380

```
373 Объявляет — bool bLoadedValue = false;
374 Вызывает Meta::VisitFields(Value, [&Provider, &Section, &bLoadedValue](const TCHAR* FieldName, auto& Field) { bLoadedValue |= Private::LoadConfigValue(Provider, *Section, FieldName, Field); })
379 Возвращает bLoadedValue
```

<a id="sym-546124"></a>

## UE::Online::LoadConfig::__anon73b08fd60502

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 376 · function

```
UE::Online::LoadConfig::__anon73b08fd60502(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 376–378

```
375 Захват лямбды — [&Provider, &Section, &bLoadedValue]
377 Обновляет bLoadedValue операцией |= с Private::LoadConfigValue(Provider, *Section, FieldName, Field)
```

<a id="sym-546125"></a>

## UE::Online::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 393 · function

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::LoadConfig(IOnlineConfigProvider & Provider,const TArray<FString> & SectionHierarchy,T & Value)
```

AST · строки 393–407

```
396 Объявляет — bool bLoadedValue = false;
397 Перебор — for (const FString& Section : SectionHierarchy)
399   Объявляет — bool bLoadedInCurrentSection = LoadConfig(Provider, Section, Value);
400   Если (bLoadedInCurrentSection && Section.Contains(" "))
402     Вызывает UE_LOGF(LogOnlineServices, Warning, "Space in online config section has been deprecated, use : instead in [%ls]", *Section)
404   Обновляет bLoadedValue операцией |= с bLoadedInCurrentSection
406 Возвращает bLoadedValue
```

<a id="sym-546126"></a>

## UE::Online::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 421 · function

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::LoadConfig(IOnlineConfigProvider & Provider,const FString & Section,const TCHAR * Key,T & OutValue)
```

AST · строки 421–440

```
424 Объявляет — bool bLoadedValue = false;
425 Объявляет — IOnlineConfigStructPtr ConfigStructPtr;
426 Если (Provider.GetValue(*Section, Key, ConfigStructPtr))
428   Объявляет — T Value;
429   Вызывает Meta::VisitFields(Value, [&ConfigStructPtr, &bLoadedValue](const TCHAR* FieldName, auto& Field) { bLoadedValue |= Private::LoadConfigStructMemberValue(*ConfigStructPtr, FieldName, Field); })
434   Если (bLoadedValue)
436     Записывает в OutValue значение MoveTemp(Value)
439 Возвращает bLoadedValue
```

<a id="sym-546127"></a>

## UE::Online::LoadConfig::__anon73b08fd60602

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 431 · function

```
UE::Online::LoadConfig::__anon73b08fd60602(const TCHAR* FieldName, auto& Field)
```

Лямбда AST · строки 431–433

```
430 Захват лямбды — [&ConfigStructPtr, &bLoadedValue]
432 Обновляет bLoadedValue операцией |= с Private::LoadConfigStructMemberValue(*ConfigStructPtr, FieldName, Field)
```

<a id="sym-546128"></a>

## UE::Online::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineConfig.h, строка 454 · function

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::LoadConfig(IOnlineConfigProvider & Provider,const TArray<FString> & SectionHierarchy,const TCHAR * Key,T & Value)
```

AST · строки 454–463

```
457 Объявляет — bool bLoadedValue = false;
458 Перебор — for (const FString& Section : SectionHierarchy)
460   Обновляет bLoadedValue операцией |= с LoadConfig(Provider, Section, Key, Value)
462 Возвращает bLoadedValue
```

<a id="sym-546129"></a>

## UE::Online::IOnlineExecHandler::~IOnlineExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 69 · prototype

```
UE::Online::IOnlineExecHandler::~IOnlineExecHandler()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546130"></a>

## UE::Online::IOnlineExecHandler::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 70 · prototype

```
bool UE::Online::IOnlineExecHandler::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546131"></a>

## UE::Online::IOnlineExecHandler::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 71 · prototype

```
bool UE::Online::IOnlineExecHandler::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546132"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 112 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FString & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546159)

Комментарий исходника

```
Forward declarations for dependent type resolution
```

<a id="sym-546133"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 113 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FName & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546160)

<a id="sym-546134"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 114 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint8 & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546162)

<a id="sym-546135"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 115 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,int32 & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546163)

<a id="sym-546136"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 116 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint32 & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546164)

<a id="sym-546137"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 117 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,int64 & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546165)

<a id="sym-546138"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 118 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint64 & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546166)

<a id="sym-546139"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 119 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,bool & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546167)

<a id="sym-546140"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 120 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FDateTime & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546168)

<a id="sym-546141"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 121 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TArray<T> & Array,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546172)

<a id="sym-546142"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 122 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TMap<T,U> & Map,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546173)

<a id="sym-546143"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 123 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSet<T> & Set,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546174)

<a id="sym-546144"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 124 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSharedPtr<T> & Ptr,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546175)

<a id="sym-546145"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 125 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSharedRef<T> & Ref,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546176)

<a id="sym-546146"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 126 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TOptional<T> & Optional,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546177)

<a id="sym-546147"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 127 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TVariant<Ts...> & Variant,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546180)

<a id="sym-546148"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 128 · prototype

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TOnlineId<IdType> & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546181)

<a id="sym-546149"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 129 · prototype

```
std::enable_if_t<!TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,T & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546183)

<a id="sym-546150"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 130 · prototype

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,T & Value,IOnlineServices * Services=nullptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546184)

<a id="sym-546151"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 141 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 141–144

```
143 Возвращает false
```

<a id="sym-546152"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 153 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 153–157

```
155 Вызывает Variant.template Set<int64>(FCString::Atoi64(*VariantValue))
156 Возвращает true
```

<a id="sym-546153"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 166 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 166–170

```
168 Вызывает Variant.template Set<int32>(FCString::Atoi(*VariantValue))
169 Возвращает true
```

<a id="sym-546154"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 180 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 180–184

```
182 Вызывает Variant.template Set<double>(FCString::Atod(*VariantValue))
183 Возвращает true
```

<a id="sym-546155"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 193 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 193–197

```
195 Вызывает Variant.template Set<float>(FCString::Atof(*VariantValue))
196 Возвращает true
```

<a id="sym-546156"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 206 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 206–210

```
208 Вызывает Variant.template Set<bool>(FCString::ToBool(*VariantValue))
209 Возвращает true
```

<a id="sym-546157"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 220 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 220–224

```
222 Вызывает Variant.template Set<FString>(VariantValue)
223 Возвращает true
```

<a id="sym-546158"></a>

## UE::Online::Private::TOnlineVariantVisitInfo::Assign

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 233 · function

```
bool UE::Online::Private::TOnlineVariantVisitInfo::Assign(FString & VariantValue,VariantObject & Variant,IOnlineServices * Services)
```

AST · строки 233–243

```
235 Объявляет — FAccountId AccountId;
236 Объявляет — const TCHAR* ValueTCHAR = *VariantValue;
237 Если (ParseOnlineExecParams<TOnlineId<OnlineIdHandleTags::FAccount>>(ValueTCHAR, AccountId, Services))
239   Вызывает Variant.template Set<FAccountId>(AccountId)
240   Возвращает true
242 Возвращает false
```

<a id="sym-546159"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 264 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FString & Value,IOnlineServices * Services)
```

AST · строки 264–272

```
266 Если (!FParse::Token(Cmd, Value, true))
268   Возвращает false
271 Возвращает true
```

<a id="sym-546160"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 274 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FName & Value,IOnlineServices * Services)
```

AST · строки 274–284

```
276 Объявляет — FString StringValue;
277 Если (!ParseOnlineExecParams(Cmd, StringValue))
279   Возвращает false
282 Записывает в Value значение FName(StringValue)
283 Возвращает true
```

<a id="sym-546161"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 286 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FUtf8String & Value,IOnlineServices * Services=nullptr)
```

AST · строки 286–296

```
288 Объявляет — FString StringValue;
289 Если (!ParseOnlineExecParams(Cmd, StringValue))
291   Возвращает false
294 Записывает в Value значение StringCast<UTF8CHAR>(*StringValue, StringValue.Len())
295 Возвращает true
```

<a id="sym-546162"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 298 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint8 & Value,IOnlineServices * Services)
```

AST · строки 298–311

```
300 Объявляет — FString Token;
301 Если (FParse::Token(Cmd, Token, true))
303   Записывает в Value значение static_cast<uint8>(FCString::Strtoui64(*Token, nullptr, 10))
305 Иначе
307   Возвращает false
310 Возвращает true
```

<a id="sym-546163"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 313 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,int32 & Value,IOnlineServices * Services)
```

AST · строки 313–326

```
315 Объявляет — FString Token;
316 Если (FParse::Token(Cmd, Token, true))
318   Записывает в Value значение FCString::Strtoi(*Token, nullptr, 10)
320 Иначе
322   Возвращает false
325 Возвращает true
```

<a id="sym-546164"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 328 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint32 & Value,IOnlineServices * Services)
```

AST · строки 328–341

```
330 Объявляет — FString Token;
331 Если (FParse::Token(Cmd, Token, true))
333   Записывает в Value значение static_cast<uint32>(FCString::Strtoui64(*Token, nullptr, 10))
335 Иначе
337   Возвращает false
340 Возвращает true
```

<a id="sym-546165"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 343 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,int64 & Value,IOnlineServices * Services)
```

AST · строки 343–356

```
345 Объявляет — FString Token;
346 Если (FParse::Token(Cmd, Token, true))
348   Записывает в Value значение FCString::Strtoi64(*Token, nullptr, 10)
350 Иначе
352   Возвращает false
355 Возвращает true
```

<a id="sym-546166"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 358 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,uint64 & Value,IOnlineServices * Services)
```

AST · строки 358–371

```
360 Объявляет — FString Token;
361 Если (FParse::Token(Cmd, Token, true))
363   Записывает в Value значение FCString::Strtoui64(*Token, nullptr, 10)
365 Иначе
367   Возвращает false
370 Возвращает true
```

<a id="sym-546167"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 373 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,bool & Value,IOnlineServices * Services)
```

AST · строки 373–386

```
375 Объявляет — FString Token;
376 Если (FParse::Token(Cmd, Token, true))
378   Записывает в Value значение FCString::ToBool(*Token)
380 Иначе
382   Возвращает false
385 Возвращает true
```

<a id="sym-546168"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 388 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FDateTime & Value,IOnlineServices * Services)
```

AST · строки 388–399

```
390 Объявляет — FString Token;
391 Если (FParse::Token(Cmd, Token, true))
393   Возвращает FDateTime::Parse(Token, Value)
395 Иначе
397   Возвращает false
```

<a id="sym-546169"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 401 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,FPlatformUserId & Value,IOnlineServices * Services)
```

AST · строки 401–414

```
403 Объявляет — FString Token;
404 Если (FParse::Token(Cmd, Token, true))
406   Записывает в Value значение FPlatformMisc::GetPlatformUserForUserIndex(FCString::Strtoi(Cmd, nullptr, 10))
408 Иначе
410   Возвращает false
413 Возвращает true
```

<a id="sym-546170"></a>

## UE::Online::Private::PeekNextChar

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 416 · function

```
TCHAR UE::Online::Private::PeekNextChar(const TCHAR * Cmd)
```

AST · строки 416–423

```
418 Цикл с условием — while (FChar::IsWhitespace(*Cmd))
420   Операция — Cmd++
422 Возвращает *Cmd
```

<a id="sym-546171"></a>

## UE::Online::Private::ParseTokenExt

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 427 · function

```
bool UE::Online::Private::ParseTokenExt(const TCHAR * & Str,FString & Arg,bool UseEscape,bool bCommaSeparated=false,bool bIncludeDelimiters=false)
```

AST · строки 427–582

```
429 Вызывает Arg.Empty()
432 Цикл с условием — while (FChar::IsWhitespace(*Str) || (bCommaSeparated && *Str == TEXT(',')))
434   Операция — Str++
438 Объявляет — bool bHasEnteredObject = false;
440 Если (*Str == TEXT('{') || *Str == TEXT('['))
442   Записывает в bHasEnteredObject значение true
443   Объявляет — TCHAR Incrementor = (*Str == TEXT('{')) ? TEXT('{') : TEXT('[');
444   Объявляет — TCHAR Decrementor = (*Str == TEXT('{')) ? TEXT('}') : TEXT(']');
445   Объявляет — bool bInQuote = false;
446   Объявляет — int Layer = 1;
447   Если (bIncludeDelimiters)
449     Обновляет Arg операцией += с *Str
451   Операция — Str++
453   Цикл с условием — while (1)
455     Объявляет — TCHAR Character = *Str;
456     Если (Character == 0)
458       Выходит из ближайшего цикла или switch — break;
460     Операция — Str++
463     Если (Character == TEXT('\\') && UseEscape && bInQuote)
465       Обновляет Arg операцией += с Character
467       Записывает в Character значение *Str
468       Если (!Character)
470         Выходит из ближайшего цикла или switch — break;
472       Операция — Str++
474     Иначе
474       Если (Character == TEXT('"'))
476         Записывает в bInQuote значение !bInQuote
478       Иначе
478         Если (!bInQuote)
480           Если (Character == Decrementor)
482             Операция — Layer--
484           Иначе
484             Если (Character == Incrementor)
486               Операция — Layer++
488           Если (Layer == 0)
490             Если (bIncludeDelimiters)
492               Обновляет Arg операцией += с Character
494             Выходит из ближайшего цикла или switch — break;
497     Обновляет Arg операцией += с Character
500 Иначе
502   Если (*Str == TEXT('"'))
505     Если (bIncludeDelimiters)
507       Обновляет Arg операцией += с *Str
509     Операция — Str++
510     Цикл с условием — while (*Str && *Str != TCHAR('"'))
512       Объявляет — TCHAR c = *Str++;
513       Если (c == TEXT('\\') && UseEscape)
516         Записывает в c значение *Str++
517         Если (!c)
519           Выходит из ближайшего цикла или switch — break;
523       Обновляет Arg операцией += с c
526     Если (*Str == TEXT('"'))
528       Если (bIncludeDelimiters)
530         Обновляет Arg операцией += с *Str
532       Операция — Str++
535   Иначе
539     Объявляет — bool bInQuote = false;
541     Цикл с условием — while (1)
543       Объявляет — TCHAR Character = *Str;
544       Если ((Character == 0) || (FChar::IsWhitespace(Character) && !bInQuote))
546         Выходит из ближайшего цикла или switch — break;
548       Операция — Str++
551       Если (Character == TEXT('\\') && UseEscape && bInQuote)
553         Обновляет Arg операцией += с Character
555         Записывает в Character значение *Str
556         Если (!Character)
558           Выходит из ближайшего цикла или switch — break;
560         Операция — Str++
562       Иначе
562         Если (Character == TEXT('"'))
564           Записывает в bInQuote значение !bInQuote
567       Если (bCommaSeparated)
569         Если (!bInQuote && Character == TEXT(','))
571           Выходит из ближайшего цикла или switch — break;
576       Обновляет Arg операцией += с Character
581 Возвращает Arg.Len() > 0 || bHasEnteredObject
```

<a id="sym-546172"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 585 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TArray<T> & Array,IOnlineServices * Services)
```

AST · строки 585–609

```
587 Объявляет — FString Token;
588 Если (ParseTokenExt(Cmd, Token, true))
590   Объявляет — FString NextToken;
591   Объявляет — const TCHAR* TokenTCHAR = *Token;
592   Цикл с условием — while (ParseTokenExt(TokenTCHAR, NextToken, true, true, true))
594     Объявляет — T Value;
595     Объявляет — FString Trimmed = NextToken.TrimStartAndEnd();
596     Объявляет — const TCHAR* ArrayTokenTCHAR = *Trimmed;
597     Если (ParseOnlineExecParams(ArrayTokenTCHAR, Value, Services))
599       Вызывает Array.Emplace(MoveTempIfPossible(Value))
603 Иначе
605   Возвращает false
607 Возвращает true
```

<a id="sym-546173"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 612 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TMap<T,U> & Map,IOnlineServices * Services)
```

AST · строки 612–664

```
614 Объявляет — FString Token;
615 Если (ParseTokenExt(Cmd, Token, true))
617   Объявляет — TArray<FString> TokenArray;
618   Вызывает Token.ParseIntoArray(TokenArray, TEXT(","))
619   Вызывает Map.Reserve(TokenArray.Num())
620   Перебор — for (const FString& ArrayToken : TokenArray)
622     Объявляет — TArray<FString> TokenValuePair;
623     Вызывает ArrayToken.ParseIntoArray(TokenValuePair, TEXT("="))
625     Если (TokenValuePair.Num() == 2)
627       Объявляет — T Key;
628       Объявляет — U Value;
630       Объявляет — FString TrimmedKey = TokenValuePair[0].TrimStartAndEnd();
631       Объявляет — const TCHAR* ArrayTokenKeyTCHAR = *TrimmedKey;
632       Если (ParseOnlineExecParams(ArrayTokenKeyTCHAR, Key, Services))
634         Объявляет — FString TrimmedValue = TokenValuePair[1].TrimStartAndEnd();
635         Объявляет — const TCHAR* ArrayTokenValueTCHAR = *TrimmedValue;
636         Если (ParseOnlineExecParams(ArrayTokenValueTCHAR, Value, Services))
638           Вызывает Map.Emplace(MoveTempIfPossible(Key), MoveTempIfPossible(Value))
640         Иначе
642           Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to parse exec param value for map: %ls", *TrimmedValue)
643           Возвращает false
646       Иначе
648         Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to parse exec param key for map: %ls", *TrimmedKey)
649         Возвращает false
652     Иначе
654       Вызывает UE_LOGF(LogOnlineServices, Warning, "Received map key/value with invalid number of [=]: %ls", *ArrayToken)
655       Возвращает false
659 Иначе
661   Возвращает false
663 Возвращает true
```

<a id="sym-546174"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 667 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSet<T> & Set,IOnlineServices * Services)
```

AST · строки 667–691

```
669 Объявляет — FString Token;
670 Если (FParse::Token(Cmd, Token, true))
672   Объявляет — TArray<FString> TokenArray;
673   Вызывает Token.ParseIntoArray(TokenArray, TEXT(","))
674   Вызывает Set.Reserve(TokenArray.Num())
675   Перебор — for (const FString& ArrayToken : TokenArray)
677     Объявляет — T Key;
679     Объявляет — const TCHAR* ArrayTokenKeyTCHAR = *ArrayToken;
680     Если (ParseOnlineExecParams(ArrayTokenKeyTCHAR, Key))
682       Вызывает Set.Emplace(MoveTemp(Key))
686 Иначе
688   Возвращает false
690 Возвращает true
```

<a id="sym-546175"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 694 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSharedPtr<T> & Ptr,IOnlineServices * Services)
```

AST · строки 694–714

```
696 Если (Ptr.IsValid())
698   Возвращает ParseOnlineExecParams(Cmd, *Ptr, Services)
700 Иначе
702   Объявляет — T* RawPtr = new T();
703   Объявляет — bool bSuccess = ParseOnlineExecParams(Cmd, *RawPtr, Services);
704   Если (bSuccess)
706     Записывает в Ptr значение MakeShareable<T>(RawPtr)
708   Иначе
710     Операция — delete RawPtr
712   Возвращает bSuccess
```

<a id="sym-546176"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 717 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TSharedRef<T> & Ref,IOnlineServices * Services)
```

Возвращает результат ParseOnlineExecParams с аргументами Cmd, *Ref, Services. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает ParseOnlineExecParams(Cmd, *Ref, Services)
```

<a id="sym-546177"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 723 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TOptional<T> & Optional,IOnlineServices * Services)
```

AST · строки 723–746

```
725 Объявляет — FString PrecedingToken;
726 Объявляет — const TCHAR* OldCmd = Cmd;
727 Вызывает FParse::Token(Cmd, PrecedingToken, true)
729 Если (PrecedingToken.Equals(TEXT("null")))
731   Вызывает Optional.Reset()
732   Возвращает true
736 Записывает в Cmd значение OldCmd
738 Объявляет — T Temp;
739 Объявляет — bool bSuccess = ParseOnlineExecParams(Cmd, Temp, Services);
740 Если (bSuccess)
742   Записывает в Optional значение MoveTemp(Temp)
745 Возвращает bSuccess
```

<a id="sym-546178"></a>

## UE::Online::Private::VisitVariantTypes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 749 · function

```
bool UE::Online::Private::VisitVariantTypes(VariantType & Variant,FString & VariantPrefix,FString & VariantValue,IOnlineServices * Services)
```

AST · строки 749–759

```
751 Перебор — for(const TCHAR* Prefix : TOnlineVariantVisitInfo<LastType, VariantType>::Prefixes)
753   Если (!VariantPrefix.IsEmpty() && FCString::Stricmp(Prefix, *VariantPrefix) == 0)
755     Возвращает TOnlineVariantVisitInfo<LastType, VariantType>::Assign(VariantValue, Variant, Services)
758 Возвращает false
```

<a id="sym-546179"></a>

## UE::Online::Private::VisitVariantTypes

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 762 · function

```
bool UE::Online::Private::VisitVariantTypes(VariantType & Variant,FString & VariantPrefix,FString & VariantValue,IOnlineServices * Services)
```

AST · строки 762–772

```
764 Перебор — for(const TCHAR* Prefix : TOnlineVariantVisitInfo<FirstType, VariantType>::Prefixes)
766   Если (!VariantPrefix.IsEmpty() && FCString::Stricmp(Prefix, *VariantPrefix) == 0)
768     Возвращает TOnlineVariantVisitInfo<FirstType, VariantType>::Assign(VariantValue, Variant, Services)
771 Возвращает VisitVariantTypes<VariantType, SecondType, RemainingTypes...>(Variant, VariantPrefix, VariantValue, Services)
```

<a id="sym-546180"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 776 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TVariant<Ts...> & Variant,IOnlineServices * Services)
```

AST · строки 776–790

```
778 Объявляет — FString Token;
779 Если (FParse::Token(Cmd, Token, true))
781   Объявляет — FString VariantType;
782   Объявляет — FString VariantValue;
784   Если (Token.Split(TEXT(":"), &VariantType, &VariantValue, ESearchCase::CaseSensitive))
786     Возвращает VisitVariantTypes<TVariant<Ts...>, Ts...>(Variant, VariantType, VariantValue, Services)
789 Возвращает false
```

<a id="sym-546181"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 793 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TOnlineId<IdType> & Value,IOnlineServices * Services)
```

AST · строки 793–812

```
795 Объявляет — FString Token;
796 Если (FParse::Token(Cmd, Token, true))
798   Объявляет — FString ServicesString;
799   Объявляет — FString HandleString;
801   Если (Token.Split(TEXT(":"), &ServicesString, &HandleString, ESearchCase::CaseSensitive))
803     Объявляет — EOnlineServices ServiceEnum;
804     Вызывает LexFromString(ServiceEnum, *ServicesString)
805     Объявляет — uint32 Handle = static_cast<uint32>(FCString::Strtoui64(*HandleString, nullptr, 10));
806     Записывает в Value значение TOnlineId<IdType>(ServiceEnum, Handle)
807     Возвращает true
811 Возвращает false
```

<a id="sym-546182"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 815 · function

```
bool UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,TOnlineId<OnlineIdHandleTags::FAccount> & Value,IOnlineServices * Services)
```

AST · строки 815–858

```
817 Объявляет — FString Token;
818 Если (FParse::Token(Cmd, Token, true))
820   Объявляет — FString ServicesString;
821   Объявляет — FString HandleString;
823   Если (Token.Split(TEXT(":"), &ServicesString, &HandleString, ESearchCase::CaseSensitive))
825     Объявляет — EOnlineServices ServicesEnum;
826     Вызывает LexFromString(ServicesEnum, *ServicesString)
827     Объявляет — uint32 Handle = static_cast<uint32>(FCString::Strtoui64(*HandleString, nullptr, 10));
828     Записывает в Value значение TOnlineId<OnlineIdHandleTags::FAccount>(ServicesEnum, Handle)
829     Возвращает true
831   Иначе
831     Если (Token.Len() == 1 && **Token >= TEXT('0') && **Token <= TEXT('9'))
833       Объявляет — FPlatformUserId PlatformUserId = FPlatformMisc::GetPlatformUserForUserIndex(FCString::Strtoi(*Token, nullptr, 10));
837       Если (Services)
839         Объявляет — IAuthPtr AuthPtr = Services->GetAuthInterface();
840         Если (AuthPtr.IsValid())
842           Объявляет — TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> AuthResult = AuthPtr->GetLocalOnlineUserByPlatformUserId({PlatformUserId});
843           Если (AuthResult.IsOk())
845             Записывает в Value значение AuthResult.GetOkValue().AccountInfo->AccountId
846             Возвращает true
848           Иначе
850             Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to resolve user id %d - not logged in!", PlatformUserId.GetInternalId())
857 Возвращает false
```

<a id="sym-546183"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 861 · function

```
std::enable_if_t<!TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,T & Value,IOnlineServices * Services)
```

AST · строки 861–875

```
863 Объявляет — FString Token;
864 Если (FParse::Token(Cmd, Token, true))
866   Объявляет — using ::LexFromString;
867   Вызывает LexFromString(Value, *Token)
869 Иначе
871   Возвращает false
874 Возвращает true
```

<a id="sym-546184"></a>

## UE::Online::Private::ParseOnlineExecParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 878 · function

```
std::enable_if_t<TModels_V<Meta::COnlineMetadataAvailable,T>,bool> UE::Online::Private::ParseOnlineExecParams(const TCHAR * & Cmd,T & Value,IOnlineServices * Services)
```

AST · строки 878–902

```
880 Объявляет — bool bSuccess = true;
882 Объявляет — FString Token;
883 Если (ParseTokenExt(Cmd, Token, true))
885   Объявляет — const TCHAR* TokenTCHAR = *Token;
886   Вызывает Meta::VisitFields(Value, [&TokenTCHAR, &bSuccess, Services](const TCHAR* Name, auto& Field) { bool bResult = ParseOnlineExecParams(TokenTCHAR, Field, Services); if (!bResult) { UE_LOGF(LogOnlineServices, Warning, "Failed to resolve inner-field %ls", Name); } bSuccess &= bResult; })
896 Иначе
898   Записывает в bSuccess значение false
901 Возвращает bSuccess
```

<a id="sym-546185"></a>

## UE::Online::Private::ParseOnlineExecParams::__anon10fcd1a30102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 887 · function

```
UE::Online::Private::ParseOnlineExecParams::__anon10fcd1a30102(const TCHAR* Name, auto& Field)
```

Лямбда AST · строки 887–894

```
886 Захват лямбды — [&TokenTCHAR, &bSuccess, Services]
888 Объявляет — bool bResult = ParseOnlineExecParams(TokenTCHAR, Field, Services);
889 Если (!bResult)
891   Вызывает UE_LOGF(LogOnlineServices, Warning, "Failed to resolve inner-field %ls", Name)
893 Обновляет bSuccess операцией &= с bResult
```

<a id="sym-546186"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::TOnlineInterfaceOperationExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 912 · function

```
UE::Online::TOnlineInterfaceOperationExecHandler::TOnlineInterfaceOperationExecHandler(InterfaceType * InInterface,MemberFunctionPtrType InFunction)
```

AST · строки 912–916

```
913 Инициализирует — : Interface(InInterface) , Function(InFunction)
915 Пустое тело функции.
```

<a id="sym-546187"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 918 · function

```
bool UE::Online::TOnlineInterfaceOperationExecHandler::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 918–959

```
920 Объявляет — IOnlineServices* Services = &Interface->GetServices();
922 Объявляет — typename OpType::Params Params;
923 Объявляет — bool bSuccess = true;
924 Вызывает Meta::VisitFields(Params, [&Cmd, &bSuccess, &Ar, &Services](const TCHAR* Name, auto& Field) { bool bResult = Private::ParseOnlineExecParams(Cmd, Field, Services); #if WITH_ENGINE if (!bResult) { UE_LOGF(LogConsoleResponse, Warning, "Failed to resolve outer field %ls", Name); } #endif bSuccess &= bResult; })
936 Если (!bSuccess)
938   Вызывает Ar.Log(TEXT("Failed to parse params"))
939   Возвращает false
941 Ветка препроцессора — #if WITH_ENGINE
942   Если (Private::TOnlineInterfaceOperationMemberFunctionPtrTraits<MemberFunctionPtrType>::bAsync)
944     Объявляет — TOnlineAsyncOpHandle<OpType> AsyncOpHandle = Invoke(Function, Interface, MoveTemp(Params));
946     Вызывает AsyncOpHandle.OnComplete([&Ar](const TOnlineResult<OpType>& Result) { UE_LOGF(LogConsoleResponse, Display, "%ls result: %ls", OpType::Name, *ToLogString(Result)); })
951   Иначе
953     Объявляет — TOnlineResult<OpType> Result = Invoke(Function, Interface, MoveTemp(Params));
954     Вызывает UE_LOGF(LogConsoleResponse, Display, "%ls result: %ls", OpType::Name, *ToLogString(Result))
958 Возвращает true
```

<a id="sym-546188"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::Exec::__anon10fcd1a30202

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 925 · function

```
UE::Online::TOnlineInterfaceOperationExecHandler::Exec::__anon10fcd1a30202(const TCHAR* Name, auto& Field)
```

Лямбда AST · строки 925–934

```
924 Захват лямбды — [&Cmd, &bSuccess, &Ar, &Services]
926 Объявляет — bool bResult = Private::ParseOnlineExecParams(Cmd, Field, Services);
927 Ветка препроцессора — #if WITH_ENGINE
928   Если (!bResult)
930     Вызывает UE_LOGF(LogConsoleResponse, Warning, "Failed to resolve outer field %ls", Name)
933 Обновляет bSuccess операцией &= с bResult
```

<a id="sym-546189"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::Exec::__anon10fcd1a30302

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 947 · function

```
UE::Online::TOnlineInterfaceOperationExecHandler::Exec::__anon10fcd1a30302(const TOnlineResult<OpType>& Result)
```

Лямбда AST · строки 947–949

```
946 Захват лямбды — [&Ar]
948 Вызывает UE_LOGF(LogConsoleResponse, Display, "%ls result: %ls", OpType::Name, *ToLogString(Result))
```

<a id="sym-546190"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 961 · function

```
bool UE::Online::TOnlineInterfaceOperationExecHandler::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 961–973

```
963 Объявляет — FString HelpString = OpType::Name;
964 Вызывает Meta::VisitFields<typename OpType::Params>([&HelpString](const auto& Field) { HelpString += TEXT(" "); HelpString += Field.Name; })
970 Вызывает Ar.Log(HelpString)
972 Возвращает true
```

<a id="sym-546191"></a>

## UE::Online::TOnlineInterfaceOperationExecHandler::Help::__anon10fcd1a30402

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 965 · function

```
UE::Online::TOnlineInterfaceOperationExecHandler::Help::__anon10fcd1a30402(const auto& Field)
```

Лямбда AST · строки 965–968

```
964 Захват лямбды — [&HelpString]
966 Обновляет HelpString операцией += с TEXT(" ")
967 Обновляет HelpString операцией += с Field.Name
```

<a id="sym-546192"></a>

## UE::Online::TOnlineComponentExecHandler::TOnlineComponentExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 985 · function

```
UE::Online::TOnlineComponentExecHandler::TOnlineComponentExecHandler(T * InComponent)
```

AST · строки 985–988

```
986 Инициализирует — : Component(InComponent)
987 Пустое тело функции.
```

<a id="sym-546193"></a>

## UE::Online::TOnlineComponentExecHandler::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 990 · function

```
bool UE::Online::TOnlineComponentExecHandler::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат Component->Exec с аргументами World, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 990–993

```
992 Возвращает Component->Exec(World, Cmd, Ar)
```

<a id="sym-546194"></a>

## UE::Online::TOnlineComponentExecHandler::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 995 · function

```
bool UE::Online::TOnlineComponentExecHandler::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат Component->Help с аргументами World, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 995–998

```
997 Возвращает Component->Help(World, Cmd, Ar)
```

<a id="sym-546195"></a>

## UE::Online::FOnlineFunctionExecHandler::FOnlineFunctionExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1010 · function

```
UE::Online::FOnlineFunctionExecHandler::FOnlineFunctionExecHandler(FunctionType && InFunction,FString && InHelpString)
```

AST · строки 1010–1014

```
1011 Инициализирует — : Function(MoveTemp(InFunction)) , HelpString(MoveTemp(InHelpString))
1013 Пустое тело функции.
```

<a id="sym-546196"></a>

## UE::Online::FOnlineFunctionExecHandler::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1016 · function

```
bool UE::Online::FOnlineFunctionExecHandler::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1016–1026

```
1018 Если (Function)
1020   Возвращает Function(World, Cmd, Ar)
1022 Иначе
1024   Возвращает false
```

<a id="sym-546197"></a>

## UE::Online::FOnlineFunctionExecHandler::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1028 · function

```
bool UE::Online::FOnlineFunctionExecHandler::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1028–1032

```
1030 Вызывает Ar.Log(HelpString)
1031 Возвращает true
```

<a id="sym-546198"></a>

## UE::Online::TOnlineMemberFunctionExecHandler::TOnlineMemberFunctionExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1046 · function

```
UE::Online::TOnlineMemberFunctionExecHandler::TOnlineMemberFunctionExecHandler(T * InObject,MemberFunctionPtrType InFunction,FString && InHelpString)
```

AST · строки 1046–1051

```
1047 Инициализирует — : Object(InObject) , Function(InFunction) , HelpString(MoveTemp(InHelpString))
1050 Пустое тело функции.
```

<a id="sym-546199"></a>

## UE::Online::TOnlineMemberFunctionExecHandler::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1053 · function

```
bool UE::Online::TOnlineMemberFunctionExecHandler::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

Возвращает результат Invoke с аргументами Function, Object, World, Cmd, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1053–1056

```
1055 Возвращает Invoke(Function, Object, World, Cmd, Ar)
```

<a id="sym-546200"></a>

## UE::Online::TOnlineMemberFunctionExecHandler::Help

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1058 · function

```
bool UE::Online::TOnlineMemberFunctionExecHandler::Help(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 1058–1062

```
1060 Вызывает Ar.Log(HelpString)
1061 Возвращает true
```

<a id="sym-546201"></a>

## UE::Online::MakeExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1071 · function

```
TUniquePtr<IOnlineExecHandler> UE::Online::MakeExecHandler(TFunction<bool (UWorld *,const TCHAR *,FOutputDevice &)> && Function,FString && HelpString=FString ())
```

AST · строки 1071–1074

```
1073 Возвращает MakeUnique<FOnlineFunctionExecHandler>(MoveTempIfPossible(Function), MoveTemp(HelpString))
```

<a id="sym-546202"></a>

## UE::Online::MakeExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineExecHandler.h, строка 1078 · function

```
TUniquePtr<IOnlineExecHandler> UE::Online::MakeExecHandler(T * Object,bool (T::* Function)(UWorld *,const TCHAR *,FOutputDevice &),FString && HelpString=FString ())
```

AST · строки 1078–1081

```
1080 Возвращает MakeUnique<TOnlineMemberFunctionExecHandler<T>>(Object, Function, MoveTemp(HelpString))
```

<a id="sym-546203"></a>

## UE::Online::TOnlineBasicIdRegistry::TOnlineBasicIdRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 20 · function

```
UE::Online::TOnlineBasicIdRegistry::TOnlineBasicIdRegistry(EOnlineServices InOnlineServicesType)
```

AST · строки 20–24

```
21 Инициализирует — : OnlineServicesType(InOnlineServicesType)
22 Пустое тело функции.
```

<a id="sym-546204"></a>

## UE::Online::TOnlineBasicIdRegistry::~TOnlineBasicIdRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 26 · prototype

```
UE::Online::TOnlineBasicIdRegistry::~TOnlineBasicIdRegistry()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546205"></a>

## UE::Online::TOnlineBasicIdRegistry::GetInvalidHandle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 30 · function

```
HandleType UE::Online::TOnlineBasicIdRegistry::GetInvalidHandle() const
```

Возвращает результат HandleType с аргументами OnlineServicesType, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает HandleType(OnlineServicesType, 0)
```

<a id="sym-546206"></a>

## UE::Online::TOnlineBasicIdRegistry::FindHandle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 35 · function

```
HandleType UE::Online::TOnlineBasicIdRegistry::FindHandle(const IdValueType & IdValue) const
```

AST · строки 35–43

```
37 Объявляет — UE::TReadScopeLock ReadLock(Lock);
38 Если (const HandleType* FoundHandle = IdValueToHandleMap.Find(IdValue))
40   Возвращает *FoundHandle
42 Возвращает GetInvalidHandle()
```

<a id="sym-546207"></a>

## UE::Online::TOnlineBasicIdRegistry::FindOrAddHandle

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 45 · function

```
HandleType UE::Online::TOnlineBasicIdRegistry::FindOrAddHandle(const IdValueType & IdValue)
```

AST · строки 45–65

```
47 Объявляет — HandleType Handle = FindHandle(IdValue);
48 Если (!Handle.IsValid())
51   Объявляет — UE::TWriteScopeLock WriteLock(Lock);
52   Если (const HandleType* FoundHandle = IdValueToHandleMap.Find(IdValue))
54     Записывает в Handle значение *FoundHandle
57   Если (!Handle.IsValid())
59     Вызывает IdValues.Emplace(IdValue)
60     Записывает в Handle значение HandleType(OnlineServicesType, IdValues.Num())
61     Вызывает IdValueToHandleMap.Emplace(IdValue, Handle)
64 Возвращает Handle
```

<a id="sym-546208"></a>

## UE::Online::TOnlineBasicIdRegistry::FindIdValue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 68 · function

```
IdValueType UE::Online::TOnlineBasicIdRegistry::FindIdValue(const HandleType & Handle) const
```

AST · строки 68–79

```
70 Если (ValidateOnlineId(Handle))
72   Объявляет — UE::TReadScopeLock ReadLock(Lock);
73   Если (IdValues.IsValidIndex(Handle.GetHandle() - 1))
75     Возвращает IdValues[Handle.GetHandle() -1]
78 Возвращает IdValueType()
```

<a id="sym-546209"></a>

## UE::Online::TOnlineBasicIdRegistry::ValidateOnlineId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineIdCommon.h, строка 81 · function

```
bool UE::Online::TOnlineBasicIdRegistry::ValidateOnlineId(const HandleType & Handle) const
```

AST · строки 81–84

```
83 Возвращает ensure(Handle.GetOnlineServicesType() == OnlineServicesType) && Handle.IsValid()
```

<a id="sym-546210"></a>

## UE::Online::FOnlineServicesCommon::FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 27 · prototype

```
UE_API UE::Online::FOnlineServicesCommon::FOnlineServicesCommon(const FString & InServiceConfigName,FName InInstanceName,FName InInstanceConfigName)
```

[Разбор связанной реализации](symbols-0546.md#sym-545308)

<a id="sym-546211"></a>

## UE::Online::FOnlineServicesCommon::FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 28 · prototype

```
UE::Online::FOnlineServicesCommon::FOnlineServicesCommon(const FOnlineServicesCommon &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546212"></a>

## UE::Online::FOnlineServicesCommon::FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 29 · prototype

```
UE::Online::FOnlineServicesCommon::FOnlineServicesCommon(FOnlineServicesCommon &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546213"></a>

## UE::Online::FOnlineServicesCommon::~FOnlineServicesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 30 · prototype

```
UE_API UE::Online::FOnlineServicesCommon::~FOnlineServicesCommon()
```

[Разбор связанной реализации](symbols-0546.md#sym-545309)

<a id="sym-546214"></a>

## UE::Online::FOnlineServicesCommon::Init

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 33 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::Init()
```

[Разбор связанной реализации](symbols-0546.md#sym-545310)

Комментарий исходника

```
IOnlineServices
```

<a id="sym-546215"></a>

## UE::Online::FOnlineServicesCommon::Destroy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 34 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::Destroy()
```

[Разбор связанной реализации](symbols-0546.md#sym-545314)

<a id="sym-546216"></a>

## UE::Online::FOnlineServicesCommon::GetAchievementsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 35 · prototype

```
UE_API IAchievementsPtr UE::Online::FOnlineServicesCommon::GetAchievementsInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545315)

<a id="sym-546217"></a>

## UE::Online::FOnlineServicesCommon::GetAuthInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 36 · prototype

```
UE_API IAuthPtr UE::Online::FOnlineServicesCommon::GetAuthInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545317)

<a id="sym-546218"></a>

## UE::Online::FOnlineServicesCommon::GetUserInfoInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 37 · prototype

```
UE_API IUserInfoPtr UE::Online::FOnlineServicesCommon::GetUserInfoInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545318)

<a id="sym-546219"></a>

## UE::Online::FOnlineServicesCommon::GetCommerceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 38 · prototype

```
UE_API ICommercePtr UE::Online::FOnlineServicesCommon::GetCommerceInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545316)

<a id="sym-546220"></a>

## UE::Online::FOnlineServicesCommon::GetSocialInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 39 · prototype

```
UE_API ISocialPtr UE::Online::FOnlineServicesCommon::GetSocialInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545319)

<a id="sym-546221"></a>

## UE::Online::FOnlineServicesCommon::GetPresenceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 40 · prototype

```
UE_API IPresencePtr UE::Online::FOnlineServicesCommon::GetPresenceInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545320)

<a id="sym-546222"></a>

## UE::Online::FOnlineServicesCommon::GetExternalUIInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 41 · prototype

```
UE_API IExternalUIPtr UE::Online::FOnlineServicesCommon::GetExternalUIInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545321)

<a id="sym-546223"></a>

## UE::Online::FOnlineServicesCommon::GetLeaderboardsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 42 · prototype

```
UE_API ILeaderboardsPtr UE::Online::FOnlineServicesCommon::GetLeaderboardsInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545322)

<a id="sym-546224"></a>

## UE::Online::FOnlineServicesCommon::GetLobbiesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 43 · prototype

```
UE_API ILobbiesPtr UE::Online::FOnlineServicesCommon::GetLobbiesInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545323)

<a id="sym-546225"></a>

## UE::Online::FOnlineServicesCommon::GetSessionsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 44 · prototype

```
UE_API ISessionsPtr UE::Online::FOnlineServicesCommon::GetSessionsInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545324)

<a id="sym-546226"></a>

## UE::Online::FOnlineServicesCommon::GetStatsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 45 · prototype

```
UE_API IStatsPtr UE::Online::FOnlineServicesCommon::GetStatsInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545325)

<a id="sym-546227"></a>

## UE::Online::FOnlineServicesCommon::GetConnectivityInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 46 · prototype

```
UE_API IConnectivityPtr UE::Online::FOnlineServicesCommon::GetConnectivityInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545326)

<a id="sym-546228"></a>

## UE::Online::FOnlineServicesCommon::GetPrivilegesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 47 · prototype

```
UE_API IPrivilegesPtr UE::Online::FOnlineServicesCommon::GetPrivilegesInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545327)

<a id="sym-546229"></a>

## UE::Online::FOnlineServicesCommon::GetTitleFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 48 · prototype

```
UE_API ITitleFilePtr UE::Online::FOnlineServicesCommon::GetTitleFileInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545328)

<a id="sym-546230"></a>

## UE::Online::FOnlineServicesCommon::GetUserFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 49 · prototype

```
UE_API IUserFilePtr UE::Online::FOnlineServicesCommon::GetUserFileInterface()
```

[Разбор связанной реализации](symbols-0546.md#sym-545329)

<a id="sym-546231"></a>

## UE::Online::FOnlineServicesCommon::GetResolvedConnectString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 50 · prototype

```
UE_API TOnlineResult<FGetResolvedConnectString> UE::Online::FOnlineServicesCommon::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545330)

<a id="sym-546232"></a>

## UE::Online::FOnlineServicesCommon::GetInstanceName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 51 · prototype

```
UE_API FName UE::Online::FOnlineServicesCommon::GetInstanceName() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545331)

<a id="sym-546233"></a>

## UE::Online::FOnlineServicesCommon::GetInstanceConfigName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 52 · prototype

```
UE_API FName UE::Online::FOnlineServicesCommon::GetInstanceConfigName() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545332)

<a id="sym-546234"></a>

## UE::Online::FOnlineServicesCommon::AssignBaseInterfaceSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 53 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::AssignBaseInterfaceSharedPtr(const FOnlineTypeName & TypeName,void * OutBaseInterfaceSP)
```

[Разбор связанной реализации](symbols-0546.md#sym-545333)

<a id="sym-546235"></a>

## UE::Online::FOnlineServicesCommon::Get

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 61 · function

```
ComponentType * UE::Online::FOnlineServicesCommon::Get()
```

AST · строки 61–64

```
63 Возвращает Components.Get<ComponentType>()
```

<a id="sym-546236"></a>

## UE::Online::FOnlineServicesCommon::RegisterComponents

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 69 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::RegisterComponents()
```

[Разбор связанной реализации](symbols-0546.md#sym-545334)

Комментарий исходника

```
Called to register all the IOnlineComponents with the IOnlineService, called after this is constructed
```

<a id="sym-546237"></a>

## UE::Online::FOnlineServicesCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 74 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::Initialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545335)

Комментарий исходника

```
Calls Initialize on all the components, called after RegisterComponents
```

<a id="sym-546238"></a>

## UE::Online::FOnlineServicesCommon::PostInitialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 79 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::PostInitialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545336)

Комментарий исходника

```
Calls PostInitialize on all the components, called after Initialize
```

<a id="sym-546239"></a>

## UE::Online::FOnlineServicesCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 84 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545337)

Комментарий исходника

```
Calls UpdateConfig on all the components
```

<a id="sym-546240"></a>

## UE::Online::FOnlineServicesCommon::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 89 · prototype

```
UE_API bool UE::Online::FOnlineServicesCommon::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0546.md#sym-545338)

Комментарий исходника

```
Calls Tick on all the components
```

<a id="sym-546241"></a>

## UE::Online::FOnlineServicesCommon::PreShutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 94 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::PreShutdown()
```

[Разбор связанной реализации](symbols-0546.md#sym-545339)

Комментарий исходника

```
Calls PreShutdown on all the components, called prior to Shutdown
```

<a id="sym-546242"></a>

## UE::Online::FOnlineServicesCommon::Shutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 99 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::Shutdown()
```

[Разбор связанной реализации](symbols-0546.md#sym-545340)

Комментарий исходника

```
Calls Shutdown on all the components, called before this is destructed
```

<a id="sym-546243"></a>

## UE::Online::FOnlineServicesCommon::Execute

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 105 · function

```
void UE::Online::FOnlineServicesCommon::Execute(FOnlineAsyncExecutionPolicy ExecutionPolicy,CallableType && Callable)
```

AST · строки 105–129

```
107 Выбор ветви — switch (ExecutionPolicy.GetExecutionPolicy())
109   Ветка EOnlineAsyncExecutionPolicy::RunOnGameThread
110     Вызывает ExecuteOnGameThread(MoveTemp(Callable))
111     Выходит из ближайшего цикла или switch — break;
113   Ветка EOnlineAsyncExecutionPolicy::RunOnNextTick
114     Вызывает Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(Callable))
115     Выходит из ближайшего цикла или switch — break;
117   Ветка EOnlineAsyncExecutionPolicy::RunOnThreadPool
118     Вызывает Async(EAsyncExecution::ThreadPool, MoveTemp(Callable))
119     Выходит из ближайшего цикла или switch — break;
121   Ветка EOnlineAsyncExecutionPolicy::RunOnTaskGraph
122     Вызывает Async(EAsyncExecution::TaskGraph, MoveTemp(Callable))
123     Выходит из ближайшего цикла или switch — break;
125   Ветка EOnlineAsyncExecutionPolicy::RunImmediately
126     Вызывает Callable()
127     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-546244"></a>

## UE::Online::FOnlineServicesCommon::ExecuteOnGameThread

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 135 · function

```
void UE::Online::FOnlineServicesCommon::ExecuteOnGameThread(CallableType && Callable)
```

AST · строки 135–145

```
137 Если (IsInGameThread())
139   Вызывает Callable()
141 Иначе
143   Вызывает Async(EAsyncExecution::TaskGraphMainThread, MoveTemp(Callable))
```

<a id="sym-546245"></a>

## UE::Online::FOnlineServicesCommon::SetConfigProvider

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 150 · function

```
void UE::Online::FOnlineServicesCommon::SetConfigProvider(TUniquePtr<IOnlineConfigProvider> && InConfigProvider)
```

AST · строки 150–153

```
152 Записывает в ConfigProvider значение MoveTemp(InConfigProvider)
```

<a id="sym-546246"></a>

## UE::Online::FOnlineServicesCommon::ResetConfigSectionOverrides

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 158 · function

```
void UE::Online::FOnlineServicesCommon::ResetConfigSectionOverrides()
```

Передаёт управление ConfigSectionOverrides.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает ConfigSectionOverrides.Reset()
```

<a id="sym-546247"></a>

## UE::Online::FOnlineServicesCommon::AddConfigSectionOverride

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 166 · function

```
void UE::Online::FOnlineServicesCommon::AddConfigSectionOverride(const FString & Override)
```

Передаёт управление ConfigSectionOverrides.Add с аргументами Override. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ConfigSectionOverrides.Add(Override)
```

<a id="sym-546248"></a>

## UE::Online::FOnlineServicesCommon::GetServiceConfigName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 174 · function

```
const FString & UE::Online::FOnlineServicesCommon::GetServiceConfigName() const
```

Границы Ctags · строки 174–174

```
174 Возвращает ServiceConfigName
```

<a id="sym-546249"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHeiarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 177 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHeiarchy(const FString & OperationName=FString ()) const
```

Возвращает результат GetConfigSectionHierarchy с аргументами OperationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает GetConfigSectionHierarchy(OperationName)
```

<a id="sym-546250"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHeirarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 183 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHeirarchy(const FString & OperationName=FString ()) const
```

Возвращает результат GetConfigSectionHierarchy с аргументами OperationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает GetConfigSectionHierarchy(OperationName)
```

<a id="sym-546251"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHierarchy

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 188 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHierarchy(const FString & OperationName=FString ()) const
```

AST · строки 188–201

```
190 Объявляет — TArray<FString> SectionHierarchy;
191 Объявляет — FString SectionName = TEXT("OnlineServices");
192 Вызывает SectionHierarchy.Add(SectionName)
193 Обновляет SectionName операцией += с TEXT(".") + GetServiceConfigName()
194 Вызывает SectionHierarchy.Add(SectionName)
195 Если (!OperationName.IsEmpty())
197   Обновляет SectionName операцией += с TEXT(".") + OperationName
198   Вызывает SectionHierarchy.Add(SectionName)
200 Возвращает SectionHierarchy
```

<a id="sym-546252"></a>

## UE::Online::FOnlineServicesCommon::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 223 · function

```
bool UE::Online::FOnlineServicesCommon::LoadConfig(StructType & Struct,const FString & InterfaceName=FString (),const FString & OperationName=FString ()) const
```

AST · строки 223–249

```
225 Объявляет — TArray<FString> SectionHierarchy;
227 Объявляет — auto PushSection = [&SectionHierarchy](const TArray<const FStringView>& SectionNames) { if (Algo::NoneOf(SectionNames, UE_PROJECTION_MEMBER(FStringView, IsEmpty))) { SectionHierarchy.Emplace(FString::Join(SectionNames, TEXT("."))); } };
235 Объявляет — const FString& BaseSection = TEXT("OnlineServices");
236 Объявляет — const FString& InstanceConfigNameStr = InstanceConfigName.ToString();
238 Вызывает PushSection({ BaseSection })
239 Вызывает PushSection({ BaseSection, InterfaceName })
240 Вызывает PushSection({ BaseSection, InterfaceName, OperationName })
241 Вызывает PushSection({ BaseSection, ServiceConfigName })
242 Вызывает PushSection({ BaseSection, ServiceConfigName, InterfaceName })
243 Вызывает PushSection({ BaseSection, ServiceConfigName, InterfaceName, OperationName })
244 Вызывает PushSection({ BaseSection, ServiceConfigName, InstanceConfigNameStr })
245 Вызывает PushSection({ BaseSection, ServiceConfigName, InstanceConfigNameStr, InterfaceName })
246 Вызывает PushSection({ BaseSection, ServiceConfigName, InstanceConfigNameStr, InterfaceName, OperationName })
248 Возвращает LoadConfig(Struct, SectionHierarchy)
```

<a id="sym-546253"></a>

## UE::Online::FOnlineServicesCommon::LoadConfig::__anon526b4f6d0102

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 228 · function

```
UE::Online::FOnlineServicesCommon::LoadConfig::__anon526b4f6d0102(const TArray<const FStringView>& SectionNames)
```

Лямбда AST · строки 228–233

```
227 Захват лямбды — [&SectionHierarchy]
229 Если (Algo::NoneOf(SectionNames, UE_PROJECTION_MEMBER(FStringView, IsEmpty)))
231   Вызывает SectionHierarchy.Emplace(FString::Join(SectionNames, TEXT(".")))
```

<a id="sym-546254"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHeirachWithOverrides

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 252 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHeirachWithOverrides(const TArray<FString> & SectionHierarchy) const
```

Возвращает результат GetConfigSectionHierarchyWithOverrides с аргументами SectionHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает GetConfigSectionHierarchyWithOverrides(SectionHierarchy)
```

<a id="sym-546255"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHeirarchyWithOverrides

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 258 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHeirarchyWithOverrides(const TArray<FString> & SectionHierarchy) const
```

Возвращает результат GetConfigSectionHierarchyWithOverrides с аргументами SectionHierarchy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает GetConfigSectionHierarchyWithOverrides(SectionHierarchy)
```

<a id="sym-546256"></a>

## UE::Online::FOnlineServicesCommon::GetConfigSectionHierarchyWithOverrides

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 270 · function

```
TArray<FString> UE::Online::FOnlineServicesCommon::GetConfigSectionHierarchyWithOverrides(const TArray<FString> & SectionHierarchy) const
```

AST · строки 270–296

```
272 Объявляет — TArray<FString> AllConfigSectionOverrides = ConfigSectionOverrides;
274 Если (GIsEditor)
276   Вызывает AllConfigSectionOverrides.Add("Editor")
279 Объявляет — TArray<FString> SectionHierarchyWithOverrides;
280 Перебор — for (const FString& Section : SectionHierarchy)
282   Вызывает SectionHierarchyWithOverrides.Add(Section)
284   Перебор — for (const FString& Override : AllConfigSectionOverrides)
287     Объявляет — FString OverrideSection = Section + TEXT(" ") + Override;
288     Вызывает SectionHierarchyWithOverrides.Add(OverrideSection)
290     Записывает в OverrideSection значение Section + TEXT(":") + Override
291     Вызывает SectionHierarchyWithOverrides.Add(OverrideSection)
295 Возвращает SectionHierarchyWithOverrides
```

<a id="sym-546257"></a>

## UE::Online::FOnlineServicesCommon::LoadConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 307 · function

```
bool UE::Online::FOnlineServicesCommon::LoadConfig(StructType & Struct,const TArray<FString> & SectionHierarchy) const
```

AST · строки 307–310

```
309 Возвращает ::UE::Online::LoadConfig(*ConfigProvider, GetConfigSectionHierarchyWithOverrides(SectionHierarchy), Struct)
```

<a id="sym-546258"></a>

## UE::Online::FOnlineServicesCommon::GetOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 314 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetOp(typename OpType::Params && Params)
```

AST · строки 314–318

```
316 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
317 Возвращает OpCache.GetOp<OpType>(MoveTemp(Params), GetConfigSectionHierarchy())
```

<a id="sym-546259"></a>

## UE::Online::FOnlineServicesCommon::GetJoinableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 321 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetJoinableOp(typename OpType::Params && Params)
```

AST · строки 321–325

```
323 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
324 Возвращает OpCache.GetJoinableOp<OpType, ParamsFuncsType>(MoveTemp(Params), GetConfigSectionHierarchy())
```

<a id="sym-546260"></a>

## UE::Online::FOnlineServicesCommon::GetMergeableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 328 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetMergeableOp(typename OpType::Params && Params)
```

AST · строки 328–332

```
330 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
331 Возвращает OpCache.GetMergeableOp<OpType, ParamsFuncsType>(MoveTemp(Params), GetConfigSectionHierarchy())
```

<a id="sym-546261"></a>

## UE::Online::FOnlineServicesCommon::GetOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 336 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 336–340

```
338 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
339 Возвращает OpCache.GetOp<OpType>(MoveTemp(Params), ConfigSectionHierarchy)
```

<a id="sym-546262"></a>

## UE::Online::FOnlineServicesCommon::GetJoinableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 343 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetJoinableOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 343–347

```
345 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
346 Возвращает OpCache.GetJoinableOp<OpType, ParamsFuncsType>(MoveTemp(Params), ConfigSectionHierarchy)
```

<a id="sym-546263"></a>

## UE::Online::FOnlineServicesCommon::GetMergeableOp

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 350 · function

```
TOnlineAsyncOpRef<OpType> UE::Online::FOnlineServicesCommon::GetMergeableOp(typename OpType::Params && Params,const TArray<FString> & ConfigSectionHierarchy)
```

AST · строки 350–354

```
352 Вызывает LogErrorIfOnlineServicesHasShutdown<OpType>()
353 Возвращает OpCache.GetMergeableOp<OpType, ParamsFuncsType>(MoveTemp(Params), ConfigSectionHierarchy)
```

<a id="sym-546264"></a>

## UE::Online::FOnlineServicesCommon::GetParallelQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 357 · prototype

```
UE_API FOnlineAsyncOpQueueParallel & UE::Online::FOnlineServicesCommon::GetParallelQueue()
```

[Разбор связанной реализации](symbols-0546.md#sym-545341)

Комментарий исходника

```
Queue for executing tasks in parallel. Serial queues feed into this
```

<a id="sym-546265"></a>

## UE::Online::FOnlineServicesCommon::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 360 · prototype

```
UE_API FOnlineAsyncOpQueue & UE::Online::FOnlineServicesCommon::GetSerialQueue()
```

[Разбор связанной реализации](symbols-0546.md#sym-545342)

Комментарий исходника

```
Queue for executing tasks in serial
```

<a id="sym-546266"></a>

## UE::Online::FOnlineServicesCommon::GetSerialQueue

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 363 · prototype

```
UE_API FOnlineAsyncOpQueue & UE::Online::FOnlineServicesCommon::GetSerialQueue(const FAccountId & AccountId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545343)

Комментарий исходника

```
Queues for executing per-user tasks in serial
```

<a id="sym-546267"></a>

## UE::Online::FOnlineServicesCommon::RegisterExecHandler

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 365 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::RegisterExecHandler(const FString & Name,TUniquePtr<IOnlineExecHandler> && Handler)
```

[Разбор связанной реализации](symbols-0546.md#sym-545344)

<a id="sym-546268"></a>

## UE::Online::FOnlineServicesCommon::Exec

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 368 · prototype

```
UE_API bool UE::Online::FOnlineServicesCommon::Exec(UWorld * World,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0546.md#sym-545345)

<a id="sym-546269"></a>

## UE::Online::FOnlineServicesCommon::LogErrorIfOnlineServicesHasShutdown

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 381 · function

```
void UE::Online::FOnlineServicesCommon::LogErrorIfOnlineServicesHasShutdown()
```

AST · строки 381–384

```
383 Вызывает UE_CLOGF(bPreShutdownComplete, LogOnlineServices, Error, "Can't add op %ls anymore after shutdown in %p %ls online services!", OpType::Name, this, LexToString(GetServicesProvider()))
```

<a id="sym-546270"></a>

## UE::Online::FOnlineServicesCommon::Flush

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 386 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::Flush(EAsyncOpFlushReason FlushReason)
```

[Разбор связанной реализации](symbols-0546.md#sym-545312)

<a id="sym-546271"></a>

## UE::Online::FOnlineServicesCommon::FlushTick

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 387 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::FlushTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0546.md#sym-545313)

<a id="sym-546272"></a>

## UE::Online::FOnlineServicesCommon::LoadCommonConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommon.h, строка 388 · prototype

```
UE_API void UE::Online::FOnlineServicesCommon::LoadCommonConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545346)

<a id="sym-546273"></a>

## UE::Online::FOnOnlineAsyncOpCompletedParams::FOnOnlineAsyncOpCompletedParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommonDelegates.h, строка 23 · prototype

```
UE_API UE::Online::FOnOnlineAsyncOpCompletedParams::FOnOnlineAsyncOpCompletedParams(FOnlineServicesCommon & InOnlineServicesCommon,const TOptional<FOnlineError> & InOnlineError)
```

[Разбор связанной реализации](symbols-0546.md#sym-545347)

Комментарий исходника

```
FOnOnlineAsyncOpCompletedParams ctor

@param OnlineServicesCommon the OnlineServices instance
@param OnlineError the result of completed operation
```

<a id="sym-546274"></a>

## UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineServicesCommonDelegates.h, строка 44 · prototype

```
UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOnlineAsyncOpCompletedV2,const FOnOnlineAsyncOpCompletedParams & Params)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlineAsyncOpCompletedV2,const FOnOnlineAsyncOpCompletedParams & Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-546275"></a>

## UE::Online::GetOpDataChecked

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/OnlineUtilsCommon.h, строка 10 · function

```
const DataType & UE::Online::GetOpDataChecked(const TOnlineAsyncOp<OpType> & Op,const FString & Key)
```

Границы Ctags · строки 10–15

```
12 Объявляет — const DataType* Data = Op.Data.template Get<DataType>(Key);
13 Вызывает check(Data)
14 Возвращает *Data
```

<a id="sym-546276"></a>

## UE::Online::FPresenceCommon::FPresenceCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 19 · prototype

```
UE_API UE::Online::FPresenceCommon::FPresenceCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545427)

<a id="sym-546277"></a>

## UE::Online::FPresenceCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FPresenceCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545428)

Комментарий исходника

```
IOnlineComponent
```

<a id="sym-546278"></a>

## UE::Online::FPresenceCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 23 · prototype

```
UE_API void UE::Online::FPresenceCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545429)

<a id="sym-546279"></a>

## UE::Online::FPresenceCommon::QueryPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 26 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryPresence> UE::Online::FPresenceCommon::QueryPresence(FQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545430)

Комментарий исходника

```
IPresence
```

<a id="sym-546280"></a>

## UE::Online::FPresenceCommon::BatchQueryPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FBatchQueryPresence> UE::Online::FPresenceCommon::BatchQueryPresence(FBatchQueryPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545434)

<a id="sym-546281"></a>

## UE::Online::FPresenceCommon::GetCachedPresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 28 · prototype

```
UE_API TOnlineResult<FGetCachedPresence> UE::Online::FPresenceCommon::GetCachedPresence(FGetCachedPresence::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545437)

<a id="sym-546282"></a>

## UE::Online::FPresenceCommon::UpdatePresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FUpdatePresence> UE::Online::FPresenceCommon::UpdatePresence(FUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545438)

<a id="sym-546283"></a>

## UE::Online::FPresenceCommon::PartialUpdatePresence

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 30 · prototype

```
UE_API TOnlineAsyncOpHandle<FPartialUpdatePresence> UE::Online::FPresenceCommon::PartialUpdatePresence(FPartialUpdatePresence::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545439)

<a id="sym-546284"></a>

## UE::Online::FPresenceCommon::OnPresenceUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PresenceCommon.h, строка 31 · prototype

```
UE_API TOnlineEvent<void (const FPresenceUpdated &)> UE::Online::FPresenceCommon::OnPresenceUpdated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545441)

<a id="sym-546285"></a>

## UE::Online::FPrivilegesCommon::FPrivilegesCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PrivilegesCommon.h, строка 19 · prototype

```
UE_API UE::Online::FPrivilegesCommon::FPrivilegesCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545442)

<a id="sym-546286"></a>

## UE::Online::FPrivilegesCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PrivilegesCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FPrivilegesCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545443)

Комментарий исходника

```
Begin TOnlineComponent
```

<a id="sym-546287"></a>

## UE::Online::FPrivilegesCommon::QueryUserPrivilege

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/PrivilegesCommon.h, строка 26 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryUserPrivilege> UE::Online::FPrivilegesCommon::QueryUserPrivilege(FQueryUserPrivilege::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545444)

Комментарий исходника

```
Begin IPrivileges
```

<a id="sym-546288"></a>

## UE::Online::FOnlineSessionIdStringRegistry::ToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 21 · function

```
FString UE::Online::FOnlineSessionIdStringRegistry::ToString(const FOnlineSessionId & SessionId) const
```

AST · строки 21–31

```
23 Объявляет — FString IdValue = BasicRegistry.FindIdValue(SessionId);
25 Если (IdValue.IsEmpty())
27   Записывает в IdValue значение FString(TEXT("Invalid"))
30 Возвращает IdValue
```

<a id="sym-546289"></a>

## UE::Online::FOnlineSessionIdStringRegistry::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 33 · function

```
FString UE::Online::FOnlineSessionIdStringRegistry::ToLogString(const FOnlineSessionId & SessionId) const
```

Возвращает результат ToString с аргументами SessionId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает ToString(SessionId)
```

<a id="sym-546290"></a>

## UE::Online::FOnlineSessionIdStringRegistry::ToReplicationData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 38 · function

```
TArray<uint8> UE::Online::FOnlineSessionIdStringRegistry::ToReplicationData(const FOnlineSessionId & SessionId) const
```

AST · строки 38–49

```
40 Объявляет — const FString IdValue = BasicRegistry.FindIdValue(SessionId);
41 Объявляет — const FTCHARToUTF8 IdValueUtf8(*IdValue);
43 Объявляет — TArray<uint8> ReplicationData;
44 Вызывает ReplicationData.SetNumUninitialized(IdValueUtf8.Length())
46 Вызывает FMemory::Memcpy(ReplicationData.GetData(), IdValueUtf8.Get(), IdValueUtf8.Length())
48 Возвращает ReplicationData
```

<a id="sym-546291"></a>

## UE::Online::FOnlineSessionIdStringRegistry::FromReplicationData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 51 · function

```
FOnlineSessionId UE::Online::FOnlineSessionIdStringRegistry::FromReplicationData(const TArray<uint8> & ReplicationData)
```

AST · строки 51–56

```
53 Объявляет — const FUTF8ToTCHAR IdValueTCHAR((char*)ReplicationData.GetData(), ReplicationData.Num());
54 Объявляет — const FString IdValue = FString::ConstructFromPtrSize(IdValueTCHAR.Get(), IdValueTCHAR.Length());
55 Возвращает FromStringData(IdValue)
```

<a id="sym-546292"></a>

## UE::Online::FOnlineSessionIdStringRegistry::FromStringData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 58 · function

```
FOnlineSessionId UE::Online::FOnlineSessionIdStringRegistry::FromStringData(const FString & StringData)
```

AST · строки 58–66

```
60 Если (!StringData.IsEmpty())
62   Возвращает BasicRegistry.FindOrAddHandle(StringData)
65 Возвращает FOnlineSessionId()
```

<a id="sym-546293"></a>

## UE::Online::FOnlineSessionIdStringRegistry::IsSessionIdExpired

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 70 · function

```
bool UE::Online::FOnlineSessionIdStringRegistry::IsSessionIdExpired(const FOnlineSessionId & InSessionId) const
```

AST · строки 70–73

```
72 Возвращает BasicRegistry.FindIdValue(InSessionId).IsEmpty()
```

<a id="sym-546294"></a>

## UE::Online::FOnlineSessionIdStringRegistry::FOnlineSessionIdStringRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 75 · function

```
UE::Online::FOnlineSessionIdStringRegistry::FOnlineSessionIdStringRegistry(EOnlineServices OnlineServicesType)
```

AST · строки 75–79

```
76 Инициализирует — : BasicRegistry(OnlineServicesType)
77 Пустое тело функции.
```

<a id="sym-546295"></a>

## UE::Online::FOnlineSessionIdStringRegistry::~FOnlineSessionIdStringRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 81 · prototype

```
UE::Online::FOnlineSessionIdStringRegistry::~FOnlineSessionIdStringRegistry()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546296"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::ToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 91 · function

```
FString UE::Online::FOnlineSessionInviteIdStringRegistry::ToString(const FSessionInviteId & SessionInviteId) const
```

AST · строки 91–101

```
93 Объявляет — FString IdValue = BasicRegistry.FindIdValue(SessionInviteId);
95 Если (IdValue.IsEmpty())
97   Записывает в IdValue значение TEXT("Invalid")
100 Возвращает IdValue
```

<a id="sym-546297"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 103 · function

```
FString UE::Online::FOnlineSessionInviteIdStringRegistry::ToLogString(const FSessionInviteId & SessionInviteId) const
```

Возвращает результат ToString с аргументами SessionInviteId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает ToString(SessionInviteId)
```

<a id="sym-546298"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::ToReplicationData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 108 · function

```
TArray<uint8> UE::Online::FOnlineSessionInviteIdStringRegistry::ToReplicationData(const FSessionInviteId & SessionInviteId) const
```

AST · строки 108–119

```
110 Объявляет — const FString IdValue = BasicRegistry.FindIdValue(SessionInviteId);
111 Объявляет — const FTCHARToUTF8 IdValueUtf8(IdValue);
113 Объявляет — TArray<uint8> ReplicationData;
114 Вызывает ReplicationData.SetNumUninitialized(IdValueUtf8.Length())
116 Вызывает FMemory::Memcpy(ReplicationData.GetData(), IdValueUtf8.Get(), IdValueUtf8.Length())
118 Возвращает ReplicationData
```

<a id="sym-546299"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::FromReplicationData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 121 · function

```
FSessionInviteId UE::Online::FOnlineSessionInviteIdStringRegistry::FromReplicationData(const TArray<uint8> & ReplicationData)
```

AST · строки 121–126

```
123 Объявляет — const FUTF8ToTCHAR IdValueTCHAR((char*)ReplicationData.GetData(), ReplicationData.Num());
124 Объявляет — const FString IdValue = FString::ConstructFromPtrSize(IdValueTCHAR.Get(), IdValueTCHAR.Length());
125 Возвращает FromStringData(IdValue)
```

<a id="sym-546300"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::FromStringData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 128 · function

```
FSessionInviteId UE::Online::FOnlineSessionInviteIdStringRegistry::FromStringData(const FString & StringData)
```

AST · строки 128–136

```
130 Если (!StringData.IsEmpty())
132   Возвращает BasicRegistry.FindOrAddHandle(StringData)
135 Возвращает FSessionInviteId()
```

<a id="sym-546301"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::FOnlineSessionInviteIdStringRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 140 · function

```
UE::Online::FOnlineSessionInviteIdStringRegistry::FOnlineSessionInviteIdStringRegistry(EOnlineServices OnlineServicesType)
```

AST · строки 140–144

```
141 Инициализирует — : BasicRegistry(OnlineServicesType)
142 Пустое тело функции.
```

<a id="sym-546302"></a>

## UE::Online::FOnlineSessionInviteIdStringRegistry::~FOnlineSessionInviteIdStringRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 146 · prototype

```
UE::Online::FOnlineSessionInviteIdStringRegistry::~FOnlineSessionInviteIdStringRegistry()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546303"></a>

## UE::Online::FSessionCommon::FSessionCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 155 · prototype

```
UE::Online::FSessionCommon::FSessionCommon()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546304"></a>

## UE::Online::FSessionCommon::FSessionCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 156 · prototype

```
UE::Online::FSessionCommon::FSessionCommon(const FSessionCommon & InSession)
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546305"></a>

## UE::Online::FSessionCommon::~FSessionCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 157 · prototype

```
UE::Online::FSessionCommon::~FSessionCommon()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546306"></a>

## UE::Online::FSessionCommon::GetOwnerAccountId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 160 · function

```
const FAccountId UE::Online::FSessionCommon::GetOwnerAccountId() const
```

AST · строки 160–160

```
160 Возвращает OwnerAccountId
```

<a id="sym-546307"></a>

## UE::Online::FSessionCommon::GetSessionId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 161 · function

```
const FOnlineSessionId UE::Online::FSessionCommon::GetSessionId() const
```

AST · строки 161–161

```
161 Возвращает GetSessionInfo().SessionId
```

<a id="sym-546308"></a>

## UE::Online::FSessionCommon::GetNumOpenConnections

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 162 · function

```
const uint32 UE::Online::FSessionCommon::GetNumOpenConnections() const
```

AST · строки 162–162

```
162 Возвращает SessionSettings.NumMaxConnections - SessionMembers.Num()
```

<a id="sym-546309"></a>

## UE::Online::FSessionCommon::GetSessionInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 163 · function

```
const FSessionInfo & UE::Online::FSessionCommon::GetSessionInfo() const
```

Границы Ctags · строки 163–163

```
163 Возвращает SessionInfo
```

<a id="sym-546310"></a>

## UE::Online::FSessionCommon::GetSessionSettings

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 164 · function

```
const FSessionSettings & UE::Online::FSessionCommon::GetSessionSettings() const
```

Границы Ctags · строки 164–164

```
164 Возвращает SessionSettings
```

<a id="sym-546311"></a>

## UE::Online::FSessionCommon::GetSessionMembers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 165 · function

```
const FSessionMemberIdsSet & UE::Online::FSessionCommon::GetSessionMembers() const
```

Границы Ctags · строки 165–165

```
165 Возвращает SessionMembers
```

<a id="sym-546312"></a>

## UE::Online::FSessionCommon::IsJoinable

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 167 · function

```
bool UE::Online::FSessionCommon::IsJoinable() const
```

AST · строки 167–167

```
167 Возвращает GetNumOpenConnections() > 0 && SessionSettings.bAllowNewMembers
```

<a id="sym-546313"></a>

## UE::Online::FSessionCommon::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 169 · prototype

```
UE_API FString UE::Online::FSessionCommon::ToLogString() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545446)

<a id="sym-546314"></a>

## UE::Online::FSessionCommon::DumpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 171 · prototype

```
UE_API void UE::Online::FSessionCommon::DumpState() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545447)

<a id="sym-546315"></a>

## UE::Online::FSessionCommon::DumpMemberData

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 174 · prototype

```
UE_API void UE::Online::FSessionCommon::DumpMemberData() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545448)

<a id="sym-546316"></a>

## UE::Online::FSessionCommon::DumpSessionInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 175 · prototype

```
UE_API void UE::Online::FSessionCommon::DumpSessionInfo() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545449)

<a id="sym-546317"></a>

## UE::Online::FSessionCommon::DumpSessionSettings

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 176 · prototype

```
UE_API void UE::Online::FSessionCommon::DumpSessionSettings() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545450)

<a id="sym-546318"></a>

## UE::Online::FSessionCommon::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 193 · prototype

```
UE_API FSessionCommon & UE::Online::FSessionCommon::operator +=(const FSessionUpdate & SessionUpdate)
```

[Разбор связанной реализации](symbols-0546.md#sym-545445)

<a id="sym-546319"></a>

## UE::Online::FSessionInviteCommon::FSessionInviteCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 199 · prototype

```
UE::Online::FSessionInviteCommon::FSessionInviteCommon()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546320"></a>

## UE::Online::FSessionInviteCommon::FSessionInviteCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 200 · prototype

```
UE_API UE::Online::FSessionInviteCommon::FSessionInviteCommon(const FAccountId & InRecipientId,const FAccountId & InSenderId,const FSessionInviteId & InInviteId,const FOnlineSessionId & InSessionId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545451)

<a id="sym-546321"></a>

## UE::Online::FSessionInviteCommon::GetRecipientId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 202 · function

```
const FAccountId UE::Online::FSessionInviteCommon::GetRecipientId() const
```

AST · строки 202–202

```
202 Возвращает RecipientId
```

<a id="sym-546322"></a>

## UE::Online::FSessionInviteCommon::GetSenderId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 203 · function

```
const FAccountId UE::Online::FSessionInviteCommon::GetSenderId() const
```

AST · строки 203–203

```
203 Возвращает SenderId
```

<a id="sym-546323"></a>

## UE::Online::FSessionInviteCommon::GetInviteId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 204 · function

```
const FSessionInviteId UE::Online::FSessionInviteCommon::GetInviteId() const
```

AST · строки 204–204

```
204 Возвращает InviteId
```

<a id="sym-546324"></a>

## UE::Online::FSessionInviteCommon::GetSessionId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 205 · function

```
const FOnlineSessionId UE::Online::FSessionInviteCommon::GetSessionId() const
```

AST · строки 205–205

```
205 Возвращает SessionId
```

<a id="sym-546325"></a>

## UE::Online::FSessionInviteCommon::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 207 · prototype

```
UE_API FString UE::Online::FSessionInviteCommon::ToLogString() const
```

[Разбор связанной реализации](symbols-0546.md#sym-545452)

<a id="sym-546326"></a>

## UE::Online::FSessionsCommon::FSessionsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 258 · prototype

```
UE_API UE::Online::FSessionsCommon::FSessionsCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545453)

<a id="sym-546327"></a>

## UE::Online::FSessionsCommon::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 261 · prototype

```
UE_API void UE::Online::FSessionsCommon::Initialize()
```

[Разбор связанной реализации](symbols-0546.md#sym-545454)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546328"></a>

## UE::Online::FSessionsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 262 · prototype

```
UE_API void UE::Online::FSessionsCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545455)

<a id="sym-546329"></a>

## UE::Online::FSessionsCommon::GetAllSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 265 · prototype

```
UE_API TOnlineResult<FGetAllSessions> UE::Online::FSessionsCommon::GetAllSessions(FGetAllSessions::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545456)

Комментарий исходника

```
ISessions
```

<a id="sym-546330"></a>

## UE::Online::FSessionsCommon::GetSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 266 · prototype

```
UE_API TOnlineResult<FGetSessionByName> UE::Online::FSessionsCommon::GetSessionByName(FGetSessionByName::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545457)

<a id="sym-546331"></a>

## UE::Online::FSessionsCommon::GetSessionName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 267 · prototype

```
UE_API TOnlineResult<FGetSessionName> UE::Online::FSessionsCommon::GetSessionName(FGetSessionName::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545458)

<a id="sym-546332"></a>

## UE::Online::FSessionsCommon::GetSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 268 · prototype

```
UE_API TOnlineResult<FGetSessionById> UE::Online::FSessionsCommon::GetSessionById(FGetSessionById::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545459)

<a id="sym-546333"></a>

## UE::Online::FSessionsCommon::GetPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 269 · prototype

```
UE_API TOnlineResult<FGetPresenceSession> UE::Online::FSessionsCommon::GetPresenceSession(FGetPresenceSession::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545460)

<a id="sym-546334"></a>

## UE::Online::FSessionsCommon::IsPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 270 · prototype

```
UE_API TOnlineResult<FIsPresenceSession> UE::Online::FSessionsCommon::IsPresenceSession(FIsPresenceSession::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545461)

<a id="sym-546335"></a>

## UE::Online::FSessionsCommon::SetPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 271 · prototype

```
UE_API TOnlineResult<FSetPresenceSession> UE::Online::FSessionsCommon::SetPresenceSession(FSetPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545462)

<a id="sym-546336"></a>

## UE::Online::FSessionsCommon::ClearPresenceSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 272 · prototype

```
UE_API TOnlineResult<FClearPresenceSession> UE::Online::FSessionsCommon::ClearPresenceSession(FClearPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545463)

<a id="sym-546337"></a>

## UE::Online::FSessionsCommon::CreateSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 273 · prototype

```
UE_API TOnlineAsyncOpHandle<FCreateSession> UE::Online::FSessionsCommon::CreateSession(FCreateSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545473)

<a id="sym-546338"></a>

## UE::Online::FSessionsCommon::UpdateSessionSettings

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 274 · prototype

```
UE_API TOnlineAsyncOpHandle<FUpdateSessionSettings> UE::Online::FSessionsCommon::UpdateSessionSettings(FUpdateSessionSettings::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545477)

<a id="sym-546339"></a>

## UE::Online::FSessionsCommon::LeaveSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 275 · prototype

```
UE_API TOnlineAsyncOpHandle<FLeaveSession> UE::Online::FSessionsCommon::LeaveSession(FLeaveSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545481)

<a id="sym-546340"></a>

## UE::Online::FSessionsCommon::FindSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 276 · prototype

```
UE_API TOnlineAsyncOpHandle<FFindSessions> UE::Online::FSessionsCommon::FindSessions(FFindSessions::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545485)

<a id="sym-546341"></a>

## UE::Online::FSessionsCommon::StartMatchmaking

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 277 · prototype

```
UE_API TOnlineAsyncOpHandle<FStartMatchmaking> UE::Online::FSessionsCommon::StartMatchmaking(FStartMatchmaking::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545489)

<a id="sym-546342"></a>

## UE::Online::FSessionsCommon::JoinSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 278 · prototype

```
UE_API TOnlineAsyncOpHandle<FJoinSession> UE::Online::FSessionsCommon::JoinSession(FJoinSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545493)

<a id="sym-546343"></a>

## UE::Online::FSessionsCommon::AddSessionMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 279 · prototype

```
UE_API TOnlineAsyncOpHandle<FAddSessionMember> UE::Online::FSessionsCommon::AddSessionMember(FAddSessionMember::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545497)

<a id="sym-546344"></a>

## UE::Online::FSessionsCommon::RemoveSessionMember

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 280 · prototype

```
UE_API TOnlineAsyncOpHandle<FRemoveSessionMember> UE::Online::FSessionsCommon::RemoveSessionMember(FRemoveSessionMember::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545502)

<a id="sym-546345"></a>

## UE::Online::FSessionsCommon::SendSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 281 · prototype

```
UE_API TOnlineAsyncOpHandle<FSendSessionInvite> UE::Online::FSessionsCommon::SendSessionInvite(FSendSessionInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545507)

<a id="sym-546346"></a>

## UE::Online::FSessionsCommon::GetSessionInviteById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 282 · prototype

```
UE_API TOnlineResult<FGetSessionInviteById> UE::Online::FSessionsCommon::GetSessionInviteById(FGetSessionInviteById::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545468)

<a id="sym-546347"></a>

## UE::Online::FSessionsCommon::GetAllSessionInvites

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 283 · prototype

```
UE_API TOnlineResult<FGetAllSessionInvites> UE::Online::FSessionsCommon::GetAllSessionInvites(FGetAllSessionInvites::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545469)

<a id="sym-546348"></a>

## UE::Online::FSessionsCommon::RejectSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 284 · prototype

```
UE_API TOnlineAsyncOpHandle<FRejectSessionInvite> UE::Online::FSessionsCommon::RejectSessionInvite(FRejectSessionInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545511)

<a id="sym-546349"></a>

## UE::Online::FSessionsCommon::OnSessionCreated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 286 · prototype

```
UE_API TOnlineEvent<void (const FSessionCreated &)> UE::Online::FSessionsCommon::OnSessionCreated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545515)

<a id="sym-546350"></a>

## UE::Online::FSessionsCommon::OnSessionJoined

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 287 · prototype

```
UE_API TOnlineEvent<void (const FSessionJoined &)> UE::Online::FSessionsCommon::OnSessionJoined()
```

[Разбор связанной реализации](symbols-0546.md#sym-545516)

<a id="sym-546351"></a>

## UE::Online::FSessionsCommon::OnSessionLeft

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 288 · prototype

```
UE_API TOnlineEvent<void (const FSessionLeft &)> UE::Online::FSessionsCommon::OnSessionLeft()
```

[Разбор связанной реализации](symbols-0546.md#sym-545517)

<a id="sym-546352"></a>

## UE::Online::FSessionsCommon::OnSessionUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 289 · prototype

```
UE_API TOnlineEvent<void (const FSessionUpdated &)> UE::Online::FSessionsCommon::OnSessionUpdated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545518)

<a id="sym-546353"></a>

## UE::Online::FSessionsCommon::OnSessionInviteReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 290 · prototype

```
UE_API TOnlineEvent<void (const FSessionInviteReceived &)> UE::Online::FSessionsCommon::OnSessionInviteReceived()
```

[Разбор связанной реализации](symbols-0546.md#sym-545519)

<a id="sym-546354"></a>

## UE::Online::FSessionsCommon::OnUISessionJoinRequested

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 291 · prototype

```
UE_API TOnlineEvent<void (const FUISessionJoinRequested &)> UE::Online::FSessionsCommon::OnUISessionJoinRequested()
```

[Разбор связанной реализации](symbols-0546.md#sym-545520)

<a id="sym-546355"></a>

## UE::Online::FSessionsCommon::GetMutableSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 295 · prototype

```
UE_API TOnlineResult<FGetMutableSessionByName> UE::Online::FSessionsCommon::GetMutableSessionByName(FGetMutableSessionByName::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545466)

Комментарий исходника

```
Auxiliary methods
```

<a id="sym-546356"></a>

## UE::Online::FSessionsCommon::GetMutableSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 296 · prototype

```
UE_API TOnlineResult<FGetMutableSessionById> UE::Online::FSessionsCommon::GetMutableSessionById(FGetMutableSessionById::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545467)

<a id="sym-546357"></a>

## UE::Online::FSessionsCommon::AddSessionInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 298 · prototype

```
UE_API void UE::Online::FSessionsCommon::AddSessionInvite(const TSharedRef<FSessionInviteCommon> SessionInvite,const TSharedRef<FSessionCommon> Session,const FAccountId & LocalAccountId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545521)

<a id="sym-546358"></a>

## UE::Online::FSessionsCommon::AddSearchResult

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 299 · prototype

```
UE_API void UE::Online::FSessionsCommon::AddSearchResult(const TSharedRef<FSessionCommon> Session,const FAccountId & LocalAccountId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545522)

<a id="sym-546359"></a>

## UE::Online::FSessionsCommon::AddSessionWithReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 300 · prototype

```
UE_API void UE::Online::FSessionsCommon::AddSessionWithReferences(const TSharedRef<FSessionCommon> Session,const FName & SessionName,const FAccountId & LocalAccountId,bool bIsPresenceSession)
```

[Разбор связанной реализации](symbols-0546.md#sym-545523)

<a id="sym-546360"></a>

## UE::Online::FSessionsCommon::AddSessionReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 301 · prototype

```
UE_API void UE::Online::FSessionsCommon::AddSessionReferences(const FOnlineSessionId SessionId,const FName & SessionName,const FAccountId & LocalAccountId,bool bIsPresenceSession)
```

[Разбор связанной реализации](symbols-0546.md#sym-545524)

<a id="sym-546361"></a>

## UE::Online::FSessionsCommon::ClearSessionInvitesForSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 303 · prototype

```
UE_API void UE::Online::FSessionsCommon::ClearSessionInvitesForSession(const FAccountId & LocalAccountId,const FOnlineSessionId SessionId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545525)

<a id="sym-546362"></a>

## UE::Online::FSessionsCommon::ClearSessionReferences

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 304 · prototype

```
UE_API void UE::Online::FSessionsCommon::ClearSessionReferences(const FOnlineSessionId SessionId,const FName & SessionName,const FAccountId & LocalAccountId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545526)

<a id="sym-546363"></a>

## UE::Online::FSessionsCommon::BuildSessionUpdate

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 306 · prototype

```
UE_API FSessionUpdate UE::Online::FSessionsCommon::BuildSessionUpdate(const TSharedRef<FSessionCommon> & Session,const FSessionSettingsUpdate & UpdatedValues) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545529)

<a id="sym-546364"></a>

## UE::Online::FSessionsCommon::SetPresenceSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 310 · prototype

```
UE_API TOnlineResult<FSetPresenceSession> UE::Online::FSessionsCommon::SetPresenceSessionImpl(FSetPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545464)

<a id="sym-546365"></a>

## UE::Online::FSessionsCommon::ClearPresenceSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 311 · prototype

```
UE_API TOnlineResult<FClearPresenceSession> UE::Online::FSessionsCommon::ClearPresenceSessionImpl(FClearPresenceSession::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545465)

<a id="sym-546366"></a>

## UE::Online::FSessionsCommon::CreateSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 313 · prototype

```
UE_API TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsCommon::CreateSessionImpl(const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545474)

<a id="sym-546367"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 314 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FCreateSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545475)

<a id="sym-546368"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 315 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FCreateSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545476)

<a id="sym-546369"></a>

## UE::Online::FSessionsCommon::UpdateSessionSettingsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 317 · prototype

```
UE_API TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsCommon::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545478)

<a id="sym-546370"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 318 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FUpdateSessionSettings::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545479)

<a id="sym-546371"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 319 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FUpdateSessionSettings::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545480)

<a id="sym-546372"></a>

## UE::Online::FSessionsCommon::LeaveSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 321 · prototype

```
UE_API TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsCommon::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545482)

<a id="sym-546373"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 322 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FLeaveSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545483)

<a id="sym-546374"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 323 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FLeaveSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545484)

<a id="sym-546375"></a>

## UE::Online::FSessionsCommon::FindSessionsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 325 · prototype

```
UE_API TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsCommon::FindSessionsImpl(const FFindSessions::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545486)

<a id="sym-546376"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 326 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FFindSessions::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545487)

<a id="sym-546377"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 327 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FFindSessions::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545488)

<a id="sym-546378"></a>

## UE::Online::FSessionsCommon::StartMatchmakingImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 329 · prototype

```
UE_API TFuture<TOnlineResult<FStartMatchmaking>> UE::Online::FSessionsCommon::StartMatchmakingImpl(const FStartMatchmaking::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545490)

<a id="sym-546379"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 330 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FStartMatchmaking::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545491)

<a id="sym-546380"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 331 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FStartMatchmaking::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545492)

<a id="sym-546381"></a>

## UE::Online::FSessionsCommon::JoinSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 333 · prototype

```
UE_API TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsCommon::JoinSessionImpl(const FJoinSession::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545494)

<a id="sym-546382"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 334 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FJoinSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545495)

<a id="sym-546383"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 335 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FJoinSession::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545496)

<a id="sym-546384"></a>

## UE::Online::FSessionsCommon::AddSessionMemberImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 337 · prototype

```
UE_API TFuture<TOnlineResult<FAddSessionMember>> UE::Online::FSessionsCommon::AddSessionMemberImpl(const FAddSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545498)

<a id="sym-546385"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 338 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FAddSessionMember::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545500)

<a id="sym-546386"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 339 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FAddSessionMember::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545501)

<a id="sym-546387"></a>

## UE::Online::FSessionsCommon::AddSessionMemberInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 340 · prototype

```
UE_API TOnlineResult<FAddSessionMember> UE::Online::FSessionsCommon::AddSessionMemberInternal(const FAddSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545499)

<a id="sym-546388"></a>

## UE::Online::FSessionsCommon::RemoveSessionMemberImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 342 · prototype

```
UE_API TFuture<TOnlineResult<FRemoveSessionMember>> UE::Online::FSessionsCommon::RemoveSessionMemberImpl(const FRemoveSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545503)

<a id="sym-546389"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 343 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FRemoveSessionMember::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545505)

<a id="sym-546390"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 344 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FRemoveSessionMember::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545506)

<a id="sym-546391"></a>

## UE::Online::FSessionsCommon::RemoveSessionMemberInternal

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 345 · prototype

```
UE_API TOnlineResult<FRemoveSessionMember> UE::Online::FSessionsCommon::RemoveSessionMemberInternal(const FRemoveSessionMember::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545504)

<a id="sym-546392"></a>

## UE::Online::FSessionsCommon::SendSessionInviteImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 347 · prototype

```
UE_API TFuture<TOnlineResult<FSendSessionInvite>> UE::Online::FSessionsCommon::SendSessionInviteImpl(const FSendSessionInvite::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545508)

<a id="sym-546393"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 348 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FSendSessionInvite::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545509)

<a id="sym-546394"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 349 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FSendSessionInvite::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545510)

<a id="sym-546395"></a>

## UE::Online::FSessionsCommon::RejectSessionInviteImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 351 · prototype

```
UE_API TFuture<TOnlineResult<FRejectSessionInvite>> UE::Online::FSessionsCommon::RejectSessionInviteImpl(const FRejectSessionInvite::Params & Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545512)

<a id="sym-546396"></a>

## UE::Online::FSessionsCommon::CheckParams

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 352 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckParams(const FRejectSessionInvite::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545513)

<a id="sym-546397"></a>

## UE::Online::FSessionsCommon::CheckState

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 353 · prototype

```
UE_API TOptional<FOnlineError> UE::Online::FSessionsCommon::CheckState(const FRejectSessionInvite::Params & Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545514)

<a id="sym-546398"></a>

## UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 357 · prototype

```
TOnlineAsyncOpHandle<MethodStruct> UE::Online::FSessionsCommon::ExecuteAsyncSessionsMethod(typename MethodStruct::Params && Params,TFuture<TOnlineResult<MethodStruct>> (FSessionsCommon::* ImplFunc)(const typename MethodStruct::Params & Params),bool bUseParallelQueue=false)
```

[Разбор связанной реализации](symbols-0546.md#sym-545470)

<a id="sym-546399"></a>

## UE::Online::FSessionsCommon::ClearSessionByName

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 359 · prototype

```
void UE::Online::FSessionsCommon::ClearSessionByName(const FName & SessionName)
```

[Разбор связанной реализации](symbols-0546.md#sym-545527)

<a id="sym-546400"></a>

## UE::Online::FSessionsCommon::ClearSessionById

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SessionsCommon.h, строка 360 · prototype

```
void UE::Online::FSessionsCommon::ClearSessionById(const FOnlineSessionId & SessionId)
```

[Разбор связанной реализации](symbols-0546.md#sym-545528)

<a id="sym-546401"></a>

## UE::Online::FSocialCommon::FSocialCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 19 · prototype

```
UE_API UE::Online::FSocialCommon::FSocialCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545530)

<a id="sym-546402"></a>

## UE::Online::FSocialCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FSocialCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545531)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546403"></a>

## UE::Online::FSocialCommon::QueryFriends

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryFriends> UE::Online::FSocialCommon::QueryFriends(FQueryFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545532)

Комментарий исходника

```
ISocial
```

<a id="sym-546404"></a>

## UE::Online::FSocialCommon::GetFriends

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 26 · prototype

```
UE_API TOnlineResult<FGetFriends> UE::Online::FSocialCommon::GetFriends(FGetFriends::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545533)

<a id="sym-546405"></a>

## UE::Online::FSocialCommon::SendFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FSendFriendInvite> UE::Online::FSocialCommon::SendFriendInvite(FSendFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545534)

<a id="sym-546406"></a>

## UE::Online::FSocialCommon::AcceptFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 28 · prototype

```
UE_API TOnlineAsyncOpHandle<FAcceptFriendInvite> UE::Online::FSocialCommon::AcceptFriendInvite(FAcceptFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545535)

<a id="sym-546407"></a>

## UE::Online::FSocialCommon::RejectFriendInvite

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FRejectFriendInvite> UE::Online::FSocialCommon::RejectFriendInvite(FRejectFriendInvite::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545536)

<a id="sym-546408"></a>

## UE::Online::FSocialCommon::OnRelationshipUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 30 · prototype

```
UE_API TOnlineEvent<void (const FRelationshipUpdated &)> UE::Online::FSocialCommon::OnRelationshipUpdated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545537)

<a id="sym-546409"></a>

## UE::Online::FSocialCommon::QueryBlockedUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 31 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryBlockedUsers> UE::Online::FSocialCommon::QueryBlockedUsers(FQueryBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545538)

<a id="sym-546410"></a>

## UE::Online::FSocialCommon::GetBlockedUsers

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 32 · prototype

```
UE_API TOnlineResult<FGetBlockedUsers> UE::Online::FSocialCommon::GetBlockedUsers(FGetBlockedUsers::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545539)

<a id="sym-546411"></a>

## UE::Online::FSocialCommon::BlockUser

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 33 · prototype

```
UE_API TOnlineAsyncOpHandle<FBlockUser> UE::Online::FSocialCommon::BlockUser(FBlockUser::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545540)

<a id="sym-546412"></a>

## UE::Online::FSocialCommon::BroadcastRelationshipUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/SocialCommon.h, строка 36 · prototype

```
UE_API void UE::Online::FSocialCommon::BroadcastRelationshipUpdated(FAccountId LocalAccountId,FAccountId RemoteAccountId,ERelationship OldRelationship,ERelationship NewRelationship)
```

[Разбор связанной реализации](symbols-0546.md#sym-545541)

<a id="sym-546413"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 24 · prototype

```
const TCHAR * UE::Online::LexToString(EStatModifyMethod Value)
```

[Разбор связанной реализации](symbols-0546.md#sym-545542)

<a id="sym-546414"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 25 · prototype

```
void UE::Online::LexFromString(EStatModifyMethod & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0546.md#sym-545543)

<a id="sym-546415"></a>

## UE::Online::FFindUserStatsByAccountId::FFindUserStatsByAccountId

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 61 · function

```
UE::Online::FFindUserStatsByAccountId::FFindUserStatsByAccountId(const FAccountId & InAccountId)
```

AST · строки 61–64

```
62 Инициализирует — : AccountId(InAccountId)
63 Пустое тело функции.
```

<a id="sym-546416"></a>

## UE::Online::FFindUserStatsByAccountId::operator ()

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 66 · function

```
bool UE::Online::FFindUserStatsByAccountId::operator ()(const FUserStats & UserStats) const
```

Результат определяет оператор == для левого операнда UserStats.AccountId и правого операнда AccountId.

AST · строки 66–69

```
68 Возвращает UserStats.AccountId == AccountId
```

<a id="sym-546417"></a>

## UE::Online::FStatsCommon::FStatsCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 79 · prototype

```
UE_API UE::Online::FStatsCommon::FStatsCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545544)

<a id="sym-546418"></a>

## UE::Online::FStatsCommon::UpdateConfig

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 82 · prototype

```
UE_API void UE::Online::FStatsCommon::UpdateConfig()
```

[Разбор связанной реализации](symbols-0546.md#sym-545545)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546419"></a>

## UE::Online::FStatsCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 83 · prototype

```
UE_API void UE::Online::FStatsCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545546)

<a id="sym-546420"></a>

## UE::Online::FStatsCommon::UpdateStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 86 · prototype

```
UE_API TOnlineAsyncOpHandle<FUpdateStats> UE::Online::FStatsCommon::UpdateStats(FUpdateStats::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545547)

Комментарий исходника

```
IStats
```

<a id="sym-546421"></a>

## UE::Online::FStatsCommon::QueryStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 87 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryStats> UE::Online::FStatsCommon::QueryStats(FQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545548)

<a id="sym-546422"></a>

## UE::Online::FStatsCommon::BatchQueryStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 88 · prototype

```
UE_API TOnlineAsyncOpHandle<FBatchQueryStats> UE::Online::FStatsCommon::BatchQueryStats(FBatchQueryStats::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545552)

<a id="sym-546423"></a>

## UE::Online::FStatsCommon::TriggerEvent

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 95 · prototype

```
UE_API TOnlineAsyncOpHandle<FTriggerEvent> UE::Online::FStatsCommon::TriggerEvent(FTriggerEvent::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545550)

Комментарий исходника

```
Example implementation that uses the event to stats mapping rules
In this version we assume that FTriggerEvent::Params is a mapping of property names to values,
Assumes that FTriggerEvent::Params is defined as TMap<FString, FSchemaVariant>
and that each stat referenced in the event has a defined modify rule: Set, Sum, Largest, Smallest
After applying the stat changes to the base class cache, we're also broadcasting an update through OnStatsUpdatedEvent.Broadcast().
```

<a id="sym-546424"></a>

## UE::Online::FStatsCommon::ResetStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 98 · prototype

```
UE_API TOnlineAsyncOpHandle<FResetStats> UE::Online::FStatsCommon::ResetStats(FResetStats::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545554)

<a id="sym-546425"></a>

## UE::Online::FStatsCommon::GetCachedStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 100 · prototype

```
UE_API TOnlineResult<FGetCachedStats> UE::Online::FStatsCommon::GetCachedStats(FGetCachedStats::Params && Params) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545556)

<a id="sym-546426"></a>

## UE::Online::FStatsCommon::OnStatsUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 102 · prototype

```
UE_API TOnlineEvent<void (const FStatsUpdated &)> UE::Online::FStatsCommon::OnStatsUpdated()
```

[Разбор связанной реализации](symbols-0546.md#sym-545558)

<a id="sym-546427"></a>

## UE::Online::FStatsCommon::GetStatDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 103 · prototype

```
UE_API const FStatDefinition * UE::Online::FStatsCommon::GetStatDefinition(const FString & StatName) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545559)

<a id="sym-546428"></a>

## UE::Online::FStatsCommon::UpdateStats_Implementation

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 106 · prototype

```
UE_API TOnlineAsyncOpRef<FUpdateStats> UE::Online::FStatsCommon::UpdateStats_Implementation(FUpdateStats::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545560)

<a id="sym-546429"></a>

## UE::Online::FStatsCommon::ReadStatsFromCache

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 107 · prototype

```
UE_API void UE::Online::FStatsCommon::ReadStatsFromCache(const FUserStats * ExistingUserStats,const TArray<FString> & StatNames,TMap<FString,FStatValue> & OutStats) const
```

[Разбор связанной реализации](symbols-0546.md#sym-545562)

<a id="sym-546430"></a>

## UE::Online::FStatsCommon::CacheUserStats

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/StatsCommon.h, строка 108 · prototype

```
UE_API void UE::Online::FStatsCommon::CacheUserStats(const FUserStats & UserStats)
```

[Разбор связанной реализации](symbols-0546.md#sym-545557)

<a id="sym-546431"></a>

## UE::Online::FTitleFileCommon::FTitleFileCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/TitleFileCommon.h, строка 19 · prototype

```
UE_API UE::Online::FTitleFileCommon::FTitleFileCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545563)

<a id="sym-546432"></a>

## UE::Online::FTitleFileCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/TitleFileCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FTitleFileCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545564)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546433"></a>

## UE::Online::FTitleFileCommon::EnumerateFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/TitleFileCommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FTitleFileEnumerateFiles> UE::Online::FTitleFileCommon::EnumerateFiles(FTitleFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545565)

Комментарий исходника

```
ITitleFile
```

<a id="sym-546434"></a>

## UE::Online::FTitleFileCommon::GetEnumeratedFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/TitleFileCommon.h, строка 26 · prototype

```
UE_API TOnlineResult<FTitleFileGetEnumeratedFiles> UE::Online::FTitleFileCommon::GetEnumeratedFiles(FTitleFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545566)

<a id="sym-546435"></a>

## UE::Online::FTitleFileCommon::ReadFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/TitleFileCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FTitleFileReadFile> UE::Online::FTitleFileCommon::ReadFile(FTitleFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545567)

<a id="sym-546436"></a>

## UE::Online::FUserFileCommon::FUserFileCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 19 · prototype

```
UE_API UE::Online::FUserFileCommon::FUserFileCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545568)

<a id="sym-546437"></a>

## UE::Online::FUserFileCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FUserFileCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545569)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546438"></a>

## UE::Online::FUserFileCommon::EnumerateFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileEnumerateFiles> UE::Online::FUserFileCommon::EnumerateFiles(FUserFileEnumerateFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545570)

Комментарий исходника

```
IUserFile
```

<a id="sym-546439"></a>

## UE::Online::FUserFileCommon::GetEnumeratedFiles

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 26 · prototype

```
UE_API TOnlineResult<FUserFileGetEnumeratedFiles> UE::Online::FUserFileCommon::GetEnumeratedFiles(FUserFileGetEnumeratedFiles::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545571)

<a id="sym-546440"></a>

## UE::Online::FUserFileCommon::ReadFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileReadFile> UE::Online::FUserFileCommon::ReadFile(FUserFileReadFile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545572)

<a id="sym-546441"></a>

## UE::Online::FUserFileCommon::WriteFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 28 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileWriteFile> UE::Online::FUserFileCommon::WriteFile(FUserFileWriteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545573)

<a id="sym-546442"></a>

## UE::Online::FUserFileCommon::CopyFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileCopyFile> UE::Online::FUserFileCommon::CopyFile(FUserFileCopyFile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545574)

<a id="sym-546443"></a>

## UE::Online::FUserFileCommon::DeleteFile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserFileCommon.h, строка 30 · prototype

```
UE_API TOnlineAsyncOpHandle<FUserFileDeleteFile> UE::Online::FUserFileCommon::DeleteFile(FUserFileDeleteFile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545575)

<a id="sym-546444"></a>

## UE::Online::FUserInfoCommon::FUserInfoCommon

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 19 · prototype

```
UE_API UE::Online::FUserInfoCommon::FUserInfoCommon(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0546.md#sym-545576)

<a id="sym-546445"></a>

## UE::Online::FUserInfoCommon::RegisterCommands

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 22 · prototype

```
UE_API void UE::Online::FUserInfoCommon::RegisterCommands()
```

[Разбор связанной реализации](symbols-0546.md#sym-545577)

Комментарий исходника

```
TOnlineComponent
```

<a id="sym-546446"></a>

## UE::Online::FUserInfoCommon::QueryUserInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 25 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryUserInfo> UE::Online::FUserInfoCommon::QueryUserInfo(FQueryUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545578)

Комментарий исходника

```
IUserInfo
```

<a id="sym-546447"></a>

## UE::Online::FUserInfoCommon::GetUserInfo

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 26 · prototype

```
UE_API TOnlineResult<FGetUserInfo> UE::Online::FUserInfoCommon::GetUserInfo(FGetUserInfo::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545579)

<a id="sym-546448"></a>

## UE::Online::FUserInfoCommon::QueryUserAvatar

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 27 · prototype

```
UE_API TOnlineAsyncOpHandle<FQueryUserAvatar> UE::Online::FUserInfoCommon::QueryUserAvatar(FQueryUserAvatar::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545580)

<a id="sym-546449"></a>

## UE::Online::FUserInfoCommon::GetUserAvatar

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 28 · prototype

```
UE_API TOnlineResult<FGetUserAvatar> UE::Online::FUserInfoCommon::GetUserAvatar(FGetUserAvatar::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545581)

<a id="sym-546450"></a>

## UE::Online::FUserInfoCommon::ShowUserProfile

Plugins/Online/OnlineServices/Source/OnlineServicesCommon/Public/Online/UserInfoCommon.h, строка 29 · prototype

```
UE_API TOnlineAsyncOpHandle<FShowUserProfile> UE::Online::FUserInfoCommon::ShowUserProfile(FShowUserProfile::Params && Params)
```

[Разбор связанной реализации](symbols-0546.md#sym-545582)

<a id="sym-546451"></a>

## UE::Online::GetWorldForOnline

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/OnlineServicesCommonEngineUtils.cpp, строка 15 · function

```
UWorld * UE::Online::GetWorldForOnline(FName InstanceName)
```

AST с фрагментами · строки 15–36

```
17 Объявляет — UWorld* World = NULL;
18 Ветка препроцессора — #if WITH_EDITOR
19   Если (InstanceName.ToString() != LexToString(UE::Online::EOnlineServices::Default) && InstanceName != NAME_None)
22     Если (const FWorldContext* WorldContext = GEngine->GetWorldContextFromHandle(InstanceName))
24       Вызывает check(WorldContext->WorldType == EWorldType::Game || WorldContext->WorldType == EWorldType::PIE)
25       Записывает в World значение WorldContext->World()
28   Фрагмент с неоднозначным синтаксисом — else
31 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
32 Записывает в World значение GameEngine ? GameEngine->GetGameWorld() : NULL
35 Возвращает World
```

<a id="sym-546452"></a>

## UE::Online::GetPortFromNetDriver

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/OnlineServicesCommonEngineUtils.cpp, строка 39 · function

```
int32 UE::Online::GetPortFromNetDriver(FName InstanceName)
```

AST · строки 39–76

```
41 Объявляет — int32 Port = 0;
42 Ветка препроцессора — #if WITH_ENGINE
43   Если (GEngine)
45     Объявляет — UWorld* World = GetWorldForOnline(InstanceName);
46     Объявляет — UNetDriver* NetDriver = World ? GEngine->FindNamedNetDriver(World, NAME_GameNetDriver) : NULL;
47     Если (NetDriver && NetDriver->GetNetMode() < NM_Client)
49       Объявляет — FString AddressStr = NetDriver->LowLevelGetNetworkNumber();
50       Объявляет — int32 Colon = AddressStr.Find(":", ESearchCase::IgnoreCase, ESearchDir::FromEnd);
51       Если (Colon != INDEX_NONE)
53         Объявляет — FString PortStr = AddressStr.Mid(Colon + 1);
55         Если (PortStr.IsNumeric())
57           Объявляет — const int32 ParsedPort = FCString::Atoi(*PortStr);
58           Если (ParsedPort >= 0 && ParsedPort <= MAX_uint16)
60             Записывает в Port значение ParsedPort
62           Иначе
64             Вызывает UE_LOGF(LogOnlineServices, Verbose, "GetPortFromNetDriver: parsed port %d from address '%ls' is out of range [0, %u]; returning 0.", ParsedPort, *AddressStr, MAX_uint16)
67         Иначе
69           Вызывает UE_LOGF(LogOnlineServices, Verbose, "GetPortFromNetDriver: trailing token '%ls' from address '%ls' is not numeric; returning 0.", *PortStr, *AddressStr)
75 Возвращает Port
```

<a id="sym-546453"></a>

## FOnlineServicesCommonEngineUtilsModule::StartupModule

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/OnlineServicesCommonEngineUtilsModule.cpp, строка 8 · function

```
void FOnlineServicesCommonEngineUtilsModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-546454"></a>

## FOnlineServicesCommonEngineUtilsModule::ShutdownModule

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/OnlineServicesCommonEngineUtilsModule.cpp, строка 13 · function

```
void FOnlineServicesCommonEngineUtilsModule::ShutdownModule()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-546455"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/OnlineServicesCommonEngineUtilsModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FOnlineServicesCommonEngineUtilsModule,OnlineServicesCommonEngineUtils)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-546456"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::FOnlineSessionIdRegistryLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 15 · function

```
UE::Online::FOnlineSessionIdRegistryLAN::FOnlineSessionIdRegistryLAN(EOnlineServices ServicesType)
```

AST · строки 15–19

```
16 Инициализирует — : FOnlineSessionIdStringRegistry(ServicesType)
17 Пустое тело функции.
```

<a id="sym-546457"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::GetChecked

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 21 · function

```
FOnlineSessionIdRegistryLAN & UE::Online::FOnlineSessionIdRegistryLAN::GetChecked(EOnlineServices ServicesType)
```

Границы Ctags · строки 21–26

```
23 Объявляет — FOnlineSessionIdRegistryLAN* SessionIdRegistry = static_cast<FOnlineSessionIdRegistryLAN*>(FOnlineIdRegistryRegistry::Get().GetSessionIdRegistry(ServicesType));
24 Вызывает check(SessionIdRegistry)
25 Возвращает *SessionIdRegistry
```

<a id="sym-546458"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::GetNextSessionId

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 28 · function

```
FOnlineSessionId UE::Online::FOnlineSessionIdRegistryLAN::GetNextSessionId()
```

AST · строки 28–31

```
30 Возвращает BasicRegistry.FindOrAddHandle(FGuid::NewGuid().ToString())
```

<a id="sym-546459"></a>

## UE::Online::NboSerializerLANSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 37 · function

```
void UE::Online::NboSerializerLANSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

AST · строки 37–41

```
39 Вызывает NboSerializerCommonSvc::SerializeToBuffer(Packet, Session)
40 Операция — Packet << *Session.OwnerInternetAddr
```

<a id="sym-546460"></a>

## UE::Online::NboSerializerLANSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 43 · function

```
void UE::Online::NboSerializerLANSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

AST · строки 43–47

```
45 Вызывает NboSerializerCommonSvc::SerializeFromBuffer(Packet, Session)
46 Операция — Packet >> *Session.OwnerInternetAddr
```

<a id="sym-546461"></a>

## UE::Online::FSessionLAN::FSessionLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 53 · function

```
UE::Online::FSessionLAN::FSessionLAN()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Initialize()
```

<a id="sym-546462"></a>

## UE::Online::FSessionLAN::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 58 · function

```
void UE::Online::FSessionLAN::Initialize()
```

AST · строки 58–94

```
60 Объявляет — bool bCanBindAll;
61 Записывает в OwnerInternetAddr значение ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM)->GetLocalHostAddr(*GLog, bCanBindAll)
68 Объявляет — uint32 HostIp = 0;
69 Вызывает OwnerInternetAddr->GetIp(HostIp)
72 Если ((HostIp & 0xff000000) == 0x7f000000)
74   Вызывает OwnerInternetAddr->SetIp(0x7f000001)
78 Объявляет — const int32 NetDriverPort = GetPortFromNetDriver(NAME_None);
79 Если (OwnerInternetAddr->IsPortValid(NetDriverPort))
81   Вызывает OwnerInternetAddr->SetPort(NetDriverPort)
84 Если (OwnerInternetAddr->GetPort() == 0)
86   Вызывает OwnerInternetAddr->SetPort(7777)
90 Объявляет — FCustomSessionSetting ConnectString;
91 Вызывает ConnectString.Data.Set(OwnerInternetAddr->ToString(true))
92 Записывает в ConnectString.Visibility значение ESchemaAttributeVisibility::Public
93 Вызывает SessionSettings.CustomSettings.Add(CONNECT_STRING_TAG, ConnectString)
```

<a id="sym-546463"></a>

## UE::Online::FSessionLAN::Cast

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 96 · function

```
FSessionLAN & UE::Online::FSessionLAN::Cast(FSessionCommon & InSession)
```

Границы Ctags · строки 96–99

```
98 Возвращает static_cast<FSessionLAN&>(InSession)
```

<a id="sym-546464"></a>

## UE::Online::FSessionLAN::Cast

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 101 · function

```
const FSessionLAN & UE::Online::FSessionLAN::Cast(const ISession & InSession)
```

Границы Ctags · строки 101–104

```
103 Возвращает static_cast<const FSessionLAN&>(InSession)
```

<a id="sym-546465"></a>

## UE::Online::FSessionLAN::DumpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 106 · function

```
void UE::Online::FSessionLAN::DumpState() const
```

AST · строки 106–110

```
108 Вызывает FSessionCommon::DumpState()
109 Вызывает UE_LOGF(LogOnlineServices, Log, "OwnerInternetAddr [%ls]", *OwnerInternetAddr->ToString(true))
```

<a id="sym-546466"></a>

## UE::Online::FSessionsLAN::FSessionsLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 114 · function

```
UE::Online::FSessionsLAN::FSessionsLAN(FOnlineServicesCommon & InServices)
```

AST · строки 114–119

```
115 Инициализирует — : Super(InServices) , LANSessionManager(MakeShared<FLANSession>())
117 Пустое тело функции.
```

<a id="sym-546467"></a>

## UE::Online::FSessionsLAN::~FSessionsLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 121 · function

```
UE::Online::FSessionsLAN::~FSessionsLAN()
```

AST · строки 121–128

```
124 Если (HostedLANSession)
126   Вызывает StopLANSession()
```

<a id="sym-546468"></a>

## UE::Online::FSessionsLAN::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 130 · function

```
void UE::Online::FSessionsLAN::Tick(float DeltaSeconds)
```

AST · строки 130–138

```
132 Если (LANSessionManager->GetBeaconState() > ELanBeaconState::NotUsingLanBeacon)
134   Вызывает LANSessionManager->Tick(DeltaSeconds)
137 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-546469"></a>

## UE::Online::FSessionsLAN::CreateSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 140 · function

```
TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsLAN::CreateSessionImpl(const FCreateSession::Params & Params)
```

AST · строки 140–166

```
142 Объявляет — TPromise<TOnlineResult<FCreateSession>> Promise;
143 Объявляет — TFuture<TOnlineResult<FCreateSession>> Future = Promise.GetFuture();
146 Если (Params.SessionSettings.JoinPolicy == ESessionJoinPolicy::Public)
148   Объявляет — FHostSessionResult TryHostLANSessionResult = TryHostLANSession();
149   Если (TryHostLANSessionResult.HasError())
151     Вызывает Promise.EmplaceValue(TryHostLANSessionResult.StealError())
152     Возвращает Future
155   Вызывает UE_LOGF(LogOnlineServices, Verbose, "Hosting LAN session named '%ls'", *(Params.SessionName.ToString()))
156   Записывает в HostedLANSession значение AddLANSession(Params)
158 Иначе
160   Вызывает AddLANSession(Params)
163 Вызывает Promise.EmplaceValue(FCreateSession::Result{ })
165 Возвращает Future
```

<a id="sym-546470"></a>

## UE::Online::FSessionsLAN::UpdateSessionSettingsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 168 · function

```
TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsLAN::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

AST · строки 168–220

```
170 Объявляет — TPromise<TOnlineResult<FUpdateSessionSettings>> Promise;
171 Объявляет — TFuture<TOnlineResult<FUpdateSessionSettings>> Future = Promise.GetFuture();
173 Объявляет — TOnlineResult<FGetMutableSessionByName> GetMutableSessionByNameResult = GetMutableSessionByName({ Params.SessionName });
174 Вызывает check(GetMutableSessionByNameResult.IsOk())
178 Объявляет — TSharedRef<FSessionCommon> FoundSession = GetMutableSessionByNameResult.GetOkValue().Session;
179 Объявляет — FSessionSettings& SessionSettings = FoundSession->SessionSettings;
181 Если (Params.Mutations.JoinPolicy.IsSet())
185   Если (SessionSettings.JoinPolicy != ESessionJoinPolicy::Public && Params.Mutations.JoinPolicy.GetValue() == ESessionJoinPolicy::Public)
187     Объявляет — FHostSessionResult TryHostLANSessionResult = TryHostLANSession();
188     Если (TryHostLANSessionResult.HasError())
190       Вызывает Promise.EmplaceValue(TryHostLANSessionResult.StealError())
191       Возвращает Future
196     Вызывает UE_LOGF(LogOnlineServices, Verbose, "Transitioning session %ls to a hosted LAN session.", *Params.SessionName.ToString())
197     Записывает в HostedLANSession значение StaticCastSharedRef<FSessionLAN>(FoundSession).ToSharedPtr()
199   Иначе
199     Если (SessionSettings.JoinPolicy == ESessionJoinPolicy::Public && Params.Mutations.JoinPolicy.GetValue() != ESessionJoinPolicy::Public)
202       Вызывает LANSessionManager->StopLANSession()
203       Вызывает HostedLANSession.Reset()
204       Вызывает UE_LOGF(LogOnlineServices, Verbose, "No longer hosting LAN session %ls as it's no longer publicly accessible.", *Params.SessionName.ToString())
209 Объявляет — FSessionUpdate SessionUpdateData = BuildSessionUpdate(FoundSession, Params.Mutations);
211 Обновляет (*FoundSession) операцией += с SessionUpdateData
214 Вызывает Promise.EmplaceValue(FUpdateSessionSettings::Result{ })
216 Объявляет — FSessionUpdated SessionUpdatedEvent{ Params.SessionName, SessionUpdateData };
217 Вызывает SessionEvents.OnSessionUpdated.Broadcast(SessionUpdatedEvent)
219 Возвращает Future
```

<a id="sym-546471"></a>

## UE::Online::FSessionsLAN::FindSessionsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 222 · function

```
TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsLAN::FindSessionsImpl(const FFindSessions::Params & Params)
```

AST · строки 222–241

```
224 Объявляет — TPromise<TOnlineResult<FFindSessions>> Promise;
225 Объявляет — TFuture<TOnlineResult<FFindSessions>> Future = Promise.GetFuture();
228 Вызывает SearchResultsUserMap.FindOrAdd(Params.LocalAccountId).Reset()
229 Вызывает CurrentSessionSearchPromisesUserMap.Emplace(Params.LocalAccountId, MoveTemp(Promise))
232 Если (HostedLANSession)
234   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsLAN::FindSessionsImpl] Adding local hosted LAN session with ID %ls to search results.", *ToString(HostedLANSession->GetSessionId()))
235   Вызывает SearchResultsUserMap.FindOrAdd(Params.LocalAccountId).Add(HostedLANSession->GetSessionId())
238 Вызывает FindLANSessions(Params.LocalAccountId)
240 Возвращает Future
```

<a id="sym-546472"></a>

## UE::Online::FSessionsLAN::JoinSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 243 · function

```
TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsLAN::JoinSessionImpl(const FJoinSession::Params & Params)
```

AST · строки 243–273

```
245 Объявляет — TPromise<TOnlineResult<FJoinSession>> Promise;
246 Объявляет — TFuture<TOnlineResult<FJoinSession>> Future = Promise.GetFuture();
248 Объявляет — TOnlineResult<FGetSessionById> GetSessionByIdResult = GetSessionById({ Params.SessionId });
249 Если (GetSessionByIdResult.IsError())
252   Если (FOnlineSessionIdRegistryLAN::GetChecked(Services.GetServicesProvider()).IsSessionIdExpired(Params.SessionId))
254     Вызывает UE_LOGF(LogOnlineServices, Warning, "[%ls] SessionId parameter [%ls] is expired. Please call FindSessions to get an updated list of available sessions ", UTF8_TO_TCHAR(__FUNCTION__), *ToLogString(Params.SessionId))
257   Вызывает Promise.EmplaceValue(GetSessionByIdResult.GetErrorValue())
258   Возвращает Future
261 Объявляет — const TSharedRef<const ISession>& FoundSession = GetSessionByIdResult.GetOkValue().Session;
264 Вызывает AddSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled)
266 Вызывает Promise.EmplaceValue(FJoinSession::Result{ })
268 Объявляет — FSessionJoined SessionJoinedEvent = { Params.LocalAccountId, FoundSession->GetSessionId() };
270 Вызывает SessionEvents.OnSessionJoined.Broadcast(SessionJoinedEvent)
272 Возвращает Future
```

<a id="sym-546473"></a>

## UE::Online::FSessionsLAN::LeaveSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 275 · function

```
TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsLAN::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

AST · строки 275–304

```
277 Объявляет — TPromise<TOnlineResult<FLeaveSession>> Promise;
278 Объявляет — TFuture<TOnlineResult<FLeaveSession>> Future = Promise.GetFuture();
280 Объявляет — TOnlineResult<FGetSessionByName> GetSessionByNameResult = GetSessionByName({ Params.SessionName });
281 Если (GetSessionByNameResult.IsOk())
283   Объявляет — TSharedRef<const ISession> FoundSession = GetSessionByNameResult.GetOkValue().Session;
285   Если (FoundSession->GetOwnerAccountId() == Params.LocalAccountId && FoundSession->GetSessionSettings().JoinPolicy == ESessionJoinPolicy::Public)
287     Вызывает StopLANSession()
290   Вызывает ClearSessionReferences(FoundSession->GetSessionId(), Params.SessionName, Params.LocalAccountId)
292   Вызывает Promise.EmplaceValue(FLeaveSession::Result{ })
294   Объявляет — FSessionLeft SessionLeftEvent;
295   Записывает в SessionLeftEvent.LocalAccountId значение Params.LocalAccountId
296   Вызывает SessionEvents.OnSessionLeft.Broadcast(SessionLeftEvent)
298 Иначе
300   Вызывает Promise.EmplaceValue(GetSessionByNameResult.GetErrorValue())
303 Возвращает Future
```

<a id="sym-546474"></a>

## UE::Online::FSessionsLAN::TryHostLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 308 · function

```
FSessionsLAN::FHostSessionResult UE::Online::FSessionsLAN::TryHostLANSession()
```

AST · строки 308–335

```
311 Если (LANSessionManager->GetBeaconState() == ELanBeaconState::NotUsingLanBeacon)
313   Объявляет — FOnValidQueryPacketDelegate QueryPacketDelegate = FOnValidQueryPacketDelegate::CreateThreadSafeSP(this, &FSessionsLAN::OnValidQueryPacketReceived);
315   Если (LANSessionManager->Host(QueryPacketDelegate))
317     Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[FSessionsLAN::TryHostLANSession] LAN Beacon hosting...")
319     Возвращает MakeValue()
321   Иначе
323     Вызывает UE_LOGF(LogOnlineServices, VeryVerbose, "[FSessionsLAN::TryHostLANSession] LAN Beacon failed to host!")
325     Вызывает LANSessionManager->StopLANSession()
327     Возвращает MakeError(Errors::RequestFailure())
330 Иначе
332   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsLAN::TryHostLANSession] LAN Beacon already in use!")
333   Возвращает MakeError(Errors::AlreadyPending())
```

<a id="sym-546475"></a>

## UE::Online::FSessionsLAN::AddLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 337 · function

```
TSharedRef<FSessionLAN> UE::Online::FSessionsLAN::AddLANSession(const FCreateSession::Params & Params)
```

AST · строки 337–353

```
339 Объявляет — TSharedRef<FSessionLAN> NewSessionLANRef = MakeShared<FSessionLAN>();
340 Записывает в NewSessionLANRef->OwnerAccountId значение Params.LocalAccountId
341 Записывает в NewSessionLANRef->SessionInfo.bAllowSanctionedPlayers значение Params.bAllowSanctionedPlayers
342 Записывает в NewSessionLANRef->SessionInfo.bAntiCheatProtected значение Params.bAntiCheatProtected
343 Записывает в NewSessionLANRef->SessionInfo.bIsDedicatedServerSession значение IsRunningDedicatedServer()
344 Записывает в NewSessionLANRef->SessionInfo.bIsLANSession значение true
345 Записывает в NewSessionLANRef->SessionInfo.SessionId значение FOnlineSessionIdRegistryLAN::GetChecked(Services.GetServicesProvider()).GetNextSessionId()
346 Записывает в NewSessionLANRef->SessionInfo.SessionIdOverride значение Params.SessionIdOverride
347 Записывает в NewSessionLANRef->SessionSettings значение Params.SessionSettings
350 Вызывает AddSessionWithReferences(NewSessionLANRef, Params.SessionName, Params.LocalAccountId, Params.bPresenceEnabled)
352 Возвращает NewSessionLANRef
```

<a id="sym-546476"></a>

## UE::Online::FSessionsLAN::FindLANSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 355 · function

```
void UE::Online::FSessionsLAN::FindLANSessions(const FAccountId & LocalAccountId)
```

AST · строки 355–388

```
358 Вызывает GenerateNonce((uint8*)&LANSessionManager->LanNonce, 8)
361 Объявляет — FOnValidResponsePacketDelegate ResponseDelegate = FOnValidResponsePacketDelegate::CreateThreadSafeSP(this, &FSessionsLAN::OnValidResponsePacketReceived, LocalAccountId);
362 Объявляет — FOnSearchingTimeoutDelegate TimeoutDelegate = FOnSearchingTimeoutDelegate::CreateThreadSafeSP(this, &FSessionsLAN::OnLANSearchTimeout, LocalAccountId);
364 Объявляет — FNboSerializeToBuffer Packet(LAN_BEACON_MAX_PACKET_SIZE);
365 Вызывает LANSessionManager->CreateClientQueryPacket(Packet, LANSessionManager->LanNonce)
366 Если (LANSessionManager->Search(Packet, ResponseDelegate, TimeoutDelegate) == false)
368   Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsLAN::FindLANSessions] Search failed!")
370   Если (LANSessionManager->GetBeaconState() == ELanBeaconState::Searching)
372     Вызывает LANSessionManager->StopLANSession()
376   Вызывает CurrentSessionSearchPromisesUserMap.FindAndRemoveChecked(LocalAccountId).EmplaceValue(Errors::RequestFailure())
379   Если (HostedLANSession)
381     Вызывает TryHostLANSession()
384 Иначе
386   Вызывает UE_LOGF(LogOnlineServices, Verbose, "[]FSessionsLAN::FindLANSessions] Searching....")
```

<a id="sym-546477"></a>

## UE::Online::FSessionsLAN::StopLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 390 · function

```
void UE::Online::FSessionsLAN::StopLANSession()
```

AST · строки 390–395

```
392 Вызывает check(HostedLANSession)
393 Вызывает HostedLANSession.Reset()
394 Вызывает LANSessionManager->StopLANSession()
```

<a id="sym-546478"></a>

## UE::Online::FSessionsLAN::OnValidQueryPacketReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 397 · function

```
void UE::Online::FSessionsLAN::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

AST · строки 397–424

```
400 Перебор — for (const TPair<FOnlineSessionId, TSharedRef<FSessionCommon>>& Entry : AllSessionsById)
402   Объявляет — const TSharedRef<FSessionCommon>& Session = Entry.Value;
404   Если (Session->SessionSettings.JoinPolicy == ESessionJoinPolicy::Public)
406     Объявляет — FNboSerializeToBuffer Packet(LAN_BEACON_MAX_PACKET_SIZE);
408     Вызывает LANSessionManager->CreateHostResponsePacket(Packet, ClientNonce)
411     Вызывает AppendSessionToPacket(Packet, FSessionLAN::Cast(*Session))
414     Если (!Packet.HasOverflow())
416       Вызывает LANSessionManager->BroadcastPacket(Packet, Packet.GetByteCount())
418     Иначе
420       Вызывает UE_LOGF(LogOnlineServices, Warning, "[FSessionsLAN::OnValidQueryPacketReceived] LAN broadcast packet overflow, cannot broadcast on LAN")
```

<a id="sym-546479"></a>

## UE::Online::FSessionsLAN::OnValidResponsePacketReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 426 · function

```
void UE::Online::FSessionsLAN::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength,const FAccountId LocalAccountId)
```

AST · строки 426–434

```
428 Объявляет — TSharedRef<FSessionLAN> Session = MakeShared<FSessionLAN>();
430 Объявляет — FNboSerializeFromBuffer Packet(PacketData, PacketLength);
431 Вызывает ReadSessionFromPacket(Packet, *Session)
433 Вызывает AddSearchResult(Session, LocalAccountId)
```

<a id="sym-546480"></a>

## UE::Online::FSessionsLAN::OnLANSearchTimeout

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Private/Online/SessionsLAN.cpp, строка 436 · function

```
void UE::Online::FSessionsLAN::OnLANSearchTimeout(const FAccountId LocalAccountId)
```

AST · строки 436–453

```
438 Если (LANSessionManager->GetBeaconState() == ELanBeaconState::Searching)
440   Вызывает LANSessionManager->StopLANSession()
443 Объявляет — const TArray<FOnlineSessionId>& FoundSessionIds = SearchResultsUserMap.FindChecked(LocalAccountId);
444 Вызывает UE_LOGF(LogOnlineServices, Verbose, "[FSessionsLAN::OnLANSearchTimeout] %d sessions found!", FoundSessionIds.Num())
446 Вызывает CurrentSessionSearchPromisesUserMap.FindAndRemoveChecked(LocalAccountId).EmplaceValue(FFindSessions::Result{ FoundSessionIds })
449 Если (HostedLANSession)
451   Вызывает TryHostLANSession()
```

<a id="sym-546481"></a>

## UE::Online::GetPortFromNetDriver

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/OnlineServicesCommonEngineUtils.h, строка 11 · prototype

```
int32 UE::Online::GetPortFromNetDriver(FName InstanceName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546452)

<a id="sym-546482"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::GetChecked

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 21 · prototype

```
UE_API FOnlineSessionIdRegistryLAN & UE::Online::FOnlineSessionIdRegistryLAN::GetChecked(EOnlineServices ServicesType)
```

[Разбор связанной реализации](symbols-0547.md#sym-546457)

<a id="sym-546483"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::GetNextSessionId

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 23 · prototype

```
UE_API FOnlineSessionId UE::Online::FOnlineSessionIdRegistryLAN::GetNextSessionId()
```

[Разбор связанной реализации](symbols-0547.md#sym-546458)

<a id="sym-546484"></a>

## UE::Online::FOnlineSessionIdRegistryLAN::FOnlineSessionIdRegistryLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 26 · prototype

```
UE_API UE::Online::FOnlineSessionIdRegistryLAN::FOnlineSessionIdRegistryLAN(EOnlineServices ServicesType)
```

[Разбор связанной реализации](symbols-0547.md#sym-546456)

<a id="sym-546485"></a>

## UE::Online::FSessionLAN::FSessionLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 32 · prototype

```
UE_API UE::Online::FSessionLAN::FSessionLAN()
```

[Разбор связанной реализации](symbols-0547.md#sym-546461)

<a id="sym-546486"></a>

## UE::Online::FSessionLAN::Cast

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 34 · prototype

```
UE_API FSessionLAN & UE::Online::FSessionLAN::Cast(FSessionCommon & InSession)
```

[Разбор связанной реализации](symbols-0547.md#sym-546463)

<a id="sym-546487"></a>

## UE::Online::FSessionLAN::Cast

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 35 · prototype

```
UE_API const FSessionLAN & UE::Online::FSessionLAN::Cast(const ISession & InSession)
```

[Разбор связанной реализации](symbols-0547.md#sym-546464)

<a id="sym-546488"></a>

## UE::Online::FSessionLAN::DumpState

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 37 · prototype

```
UE_API void UE::Online::FSessionLAN::DumpState() const
```

[Разбор связанной реализации](symbols-0547.md#sym-546465)

<a id="sym-546489"></a>

## UE::Online::FSessionLAN::Initialize

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 40 · prototype

```
void UE::Online::FSessionLAN::Initialize()
```

[Разбор связанной реализации](symbols-0547.md#sym-546462)

<a id="sym-546490"></a>

## UE::Online::NboSerializerLANSvc::SerializeToBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 49 · prototype

```
void UE::Online::NboSerializerLANSvc::SerializeToBuffer(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0547.md#sym-546459)

<a id="sym-546491"></a>

## UE::Online::NboSerializerLANSvc::SerializeFromBuffer

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 50 · prototype

```
void UE::Online::NboSerializerLANSvc::SerializeFromBuffer(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

[Разбор связанной реализации](symbols-0547.md#sym-546460)

<a id="sym-546492"></a>

## UE::Online::FSessionsLAN::FSessionsLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 59 · prototype

```
UE_API UE::Online::FSessionsLAN::FSessionsLAN(FOnlineServicesCommon & InServices)
```

[Разбор связанной реализации](symbols-0547.md#sym-546466)

<a id="sym-546493"></a>

## UE::Online::FSessionsLAN::~FSessionsLAN

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 60 · prototype

```
UE_API UE::Online::FSessionsLAN::~FSessionsLAN()
```

[Разбор связанной реализации](symbols-0547.md#sym-546467)

<a id="sym-546494"></a>

## UE::Online::FSessionsLAN::Tick

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 62 · prototype

```
UE_API void UE::Online::FSessionsLAN::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0547.md#sym-546468)

<a id="sym-546495"></a>

## UE::Online::FSessionsLAN::CreateSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 65 · prototype

```
UE_API TFuture<TOnlineResult<FCreateSession>> UE::Online::FSessionsLAN::CreateSessionImpl(const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546469)

Комментарий исходника

```
FSessionsCommon
```

<a id="sym-546496"></a>

## UE::Online::FSessionsLAN::UpdateSessionSettingsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 66 · prototype

```
UE_API TFuture<TOnlineResult<FUpdateSessionSettings>> UE::Online::FSessionsLAN::UpdateSessionSettingsImpl(const FUpdateSessionSettings::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546470)

<a id="sym-546497"></a>

## UE::Online::FSessionsLAN::LeaveSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 67 · prototype

```
UE_API TFuture<TOnlineResult<FLeaveSession>> UE::Online::FSessionsLAN::LeaveSessionImpl(const FLeaveSession::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546473)

<a id="sym-546498"></a>

## UE::Online::FSessionsLAN::FindSessionsImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 68 · prototype

```
UE_API TFuture<TOnlineResult<FFindSessions>> UE::Online::FSessionsLAN::FindSessionsImpl(const FFindSessions::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546471)

<a id="sym-546499"></a>

## UE::Online::FSessionsLAN::JoinSessionImpl

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 69 · prototype

```
UE_API TFuture<TOnlineResult<FJoinSession>> UE::Online::FSessionsLAN::JoinSessionImpl(const FJoinSession::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546472)

<a id="sym-546500"></a>

## UE::Online::FSessionsLAN::TryHostLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 74 · prototype

```
UE_API FHostSessionResult UE::Online::FSessionsLAN::TryHostLANSession()
```

[Разбор связанной реализации](symbols-0547.md#sym-546474)

<a id="sym-546501"></a>

## UE::Online::FSessionsLAN::AddLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 75 · prototype

```
UE_API TSharedRef<FSessionLAN> UE::Online::FSessionsLAN::AddLANSession(const FCreateSession::Params & Params)
```

[Разбор связанной реализации](symbols-0547.md#sym-546475)

<a id="sym-546502"></a>

## UE::Online::FSessionsLAN::FindLANSessions

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 76 · prototype

```
UE_API void UE::Online::FSessionsLAN::FindLANSessions(const FAccountId & LocalAccountId)
```

[Разбор связанной реализации](symbols-0547.md#sym-546476)

<a id="sym-546503"></a>

## UE::Online::FSessionsLAN::StopLANSession

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 77 · prototype

```
UE_API void UE::Online::FSessionsLAN::StopLANSession()
```

[Разбор связанной реализации](symbols-0547.md#sym-546477)

<a id="sym-546504"></a>

## UE::Online::FSessionsLAN::OnValidQueryPacketReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 78 · prototype

```
UE_API void UE::Online::FSessionsLAN::OnValidQueryPacketReceived(uint8 * PacketData,int32 PacketLength,uint64 ClientNonce)
```

[Разбор связанной реализации](symbols-0547.md#sym-546478)

<a id="sym-546505"></a>

## UE::Online::FSessionsLAN::OnValidResponsePacketReceived

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 79 · prototype

```
UE_API void UE::Online::FSessionsLAN::OnValidResponsePacketReceived(uint8 * PacketData,int32 PacketLength,const FAccountId LocalAccountId)
```

[Разбор связанной реализации](symbols-0547.md#sym-546479)

<a id="sym-546506"></a>

## UE::Online::FSessionsLAN::OnLANSearchTimeout

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 80 · prototype

```
UE_API void UE::Online::FSessionsLAN::OnLANSearchTimeout(const FAccountId LocalAccountId)
```

[Разбор связанной реализации](symbols-0547.md#sym-546480)

<a id="sym-546507"></a>

## UE::Online::FSessionsLAN::AppendSessionToPacket

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 81 · prototype

```
void UE::Online::FSessionsLAN::AppendSessionToPacket(FNboSerializeToBuffer & Packet,const FSessionLAN & Session)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546508"></a>

## UE::Online::FSessionsLAN::ReadSessionFromPacket

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/SessionsLAN.h, строка 82 · prototype

```
void UE::Online::FSessionsLAN::ReadSessionFromPacket(FNboSerializeFromBuffer & Packet,FSessionLAN & Session)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546509"></a>

## FWorldContextScopedObjectCache::FWorldContextScopedObjectCache

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/WorldContextScopedObjectCache.h, строка 21 · function

```
FWorldContextScopedObjectCache::FWorldContextScopedObjectCache()
```

AST · строки 21–38

```
23 Ветка препроцессора — #if UE_EDITOR && !UE_IS_COOKED_EDITOR
24   Записывает в EndPlayMapDelegateHandle значение FGameDelegates::Get().GetEndPlayMapDelegate().AddLambda( [this]() { TArray<FName> ContextNames; Objects.GenerateKeyArray(ContextNames); for (FName ContextName : ContextNames) { if (ContextName != NAME_None && (!GEngine || !GEngine->GetWorldContextFromHandle(ContextName))) { Objects.Remove(ContextName); } } })
```

<a id="sym-546510"></a>

## FWorldContextScopedObjectCache::FWorldContextScopedObjectCache::__anon2f740d380102

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/WorldContextScopedObjectCache.h, строка 26 · function

```
FWorldContextScopedObjectCache::FWorldContextScopedObjectCache::__anon2f740d380102()
```

Лямбда AST · строки 26–36

```
25 Захват лямбды — [this]
27 Объявляет — TArray<FName> ContextNames;
28 Вызывает Objects.GenerateKeyArray(ContextNames)
29 Перебор — for (FName ContextName : ContextNames)
31   Если (ContextName != NAME_None && (!GEngine || !GEngine->GetWorldContextFromHandle(ContextName)))
33     Вызывает Objects.Remove(ContextName)
```

<a id="sym-546511"></a>

## FWorldContextScopedObjectCache::~FWorldContextScopedObjectCache

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/WorldContextScopedObjectCache.h, строка 40 · function

```
FWorldContextScopedObjectCache::~FWorldContextScopedObjectCache()
```

AST · строки 40–45

```
42 Ветка препроцессора — #if UE_EDITOR && !UE_IS_COOKED_EDITOR
43   Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().Remove(EndPlayMapDelegateHandle)
```

<a id="sym-546512"></a>

## FWorldContextScopedObjectCache::FindOrAdd

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/WorldContextScopedObjectCache.h, строка 47 · function

```
TSharedPtr<ObjectType> FWorldContextScopedObjectCache::FindOrAdd(FName ContextName,const TFunctionRef<TSharedRef<ObjectType> ()> & Create,bool bSkipWorldContextCheck=false)
```

AST с фрагментами · строки 47–66

```
49 Если (TSharedRef<ObjectType>* Object = Objects.Find(ContextName))
51   Возвращает *Object
55 Ветка препроцессора — #if UE_EDITOR && !UE_IS_COOKED_EDITOR
56   Если (ContextName == NAME_None || bSkipWorldContextCheck || GEngine->GetWorldContextFromHandle(ContextName))
58     Операция — #endif // UE_EDITOR && !UE_IS_COOKED_EDITOR
59     Возвращает Objects.Emplace(ContextName, Create())
60     Ветка препроцессора — #if UE_EDITOR && !UE_IS_COOKED_EDITOR
63   Вызывает UE_LOGF(LogOnlineServices, Log, "[FWorldContextScopedObjectCache::FindOrAdd] Trying to create object for context that does not exist: %ls", *ContextName.ToString())
64   Возвращает nullptr
```

<a id="sym-546513"></a>

## FWorldContextScopedObjectCache::Clear

Plugins/Online/OnlineServices/Source/OnlineServicesCommonEngineUtils/Public/Online/WorldContextScopedObjectCache.h, строка 69 · function

```
void FWorldContextScopedObjectCache::Clear(FName ContextName)
```

Передаёт управление Objects.Remove с аргументами ContextName. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Objects.Remove(ContextName)
```

<a id="sym-546514"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Achievements.cpp, строка 7 · function

```
FString UE::Online::ToLogString(const FAchievementStatDefinition & Definition)
```

AST · строки 7–11

```
9 Возвращает FString::Printf(TEXT("StatId=\"%s\" UnlockThreshold=%d"), *Definition.StatId, Definition.UnlockThreshold)
```

<a id="sym-546515"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Achievements.cpp, строка 13 · function

```
FString UE::Online::ToLogString(const FAchievementDefinition & Definition)
```

AST · строки 13–39

```
15 Объявляет — static constexpr TCHAR FormatString[] = TEXT( "AchievementId=\"%s\" " "UnlockedDisplayName=\"%s\" " "UnlockedDescription=\"%s\" " "LockedDisplayName=\"%s\" " "LockedDescription=\"%s\" " "FlavorText=\"%s\" " "UnlockedIconUrl=\"%s\" " "LockedIconUrl=\"%s\" " "bIsHidden=%s " "StatDefinitions=[%s]");
27 Возвращает FString::Printf(FormatString, *Definition.AchievementId, *Definition.UnlockedDisplayName.ToString(), *Definition.UnlockedDescription.ToString(), *Definition.LockedDisplayName.ToString(), *Definition.LockedDescription.ToString(), *Definition.FlavorText.ToString(), *Definition.UnlockedIconUrl, *Definition.LockedIconUrl, *::LexToString(Definition.bIsHidden), *FString::JoinBy(Definition.StatDefinitions, TEXT(", "), [](const FAchievementStatDefinition& Definition) { return ToLogString(Definition); }) )
```

<a id="sym-546516"></a>

## UE::Online::ToLogString::__anona99732960102

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Achievements.cpp, строка 37 · function

```
UE::Online::ToLogString::__anona99732960102(const FAchievementStatDefinition& Definition)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает ToLogString(Definition)
```

<a id="sym-546517"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Achievements.cpp, строка 41 · function

```
FString UE::Online::ToLogString(const FAchievementState & State)
```

AST · строки 41–45

```
43 Возвращает FString::Printf(TEXT("AchievementId=\"%s\" Progress=%.2f UnlockTime=%s"), *State.AchievementId, State.Progress, *State.UnlockTime.ToString())
```

<a id="sym-546518"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Achievements.cpp, строка 47 · function

```
bool UE::Online::operator ==(const FAchievementStateUpdated & A,const FAchievementStateUpdated & B)
```

AST · строки 47–51

```
49 Возвращает A.LocalAccountId == B.LocalAccountId && A.AchievementIds == B.AchievementIds
```

<a id="sym-546519"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 52 · function

```
const TCHAR * UE::Online::LexToString(ELoginStatus Value)
```

AST · строки 52–62

```
54 Выбор ветви — switch (Value)
56   Ветка ELoginStatus::UsingLocalProfile
56     Возвращает TEXT("UsingLocalProfile")
57   Ветка ELoginStatus::LoggedIn
57     Возвращает TEXT("LoggedIn")
58   Ветка ELoginStatus::LoggedInReducedFunctionality
58     Возвращает TEXT("LoggedInReducedFunctionality")
59   Ветка default
59     Вызывает checkNoEntry()
60   Ветка ELoginStatus::NotLoggedIn
60     Возвращает TEXT("NotLoggedIn")
```

<a id="sym-546520"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 64 · function

```
bool UE::Online::LexTryParseString(ELoginStatus & OutValue,const TCHAR * InStr)
```

AST · строки 64–73

```
66 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(InStr, TEXT(#Enum)) == 0) { OutValue = ELoginStatus::Enum; return true; }
67 Вызывает ENUM_CASE_FROM_STRING(LoggedIn)
68 Вызывает ENUM_CASE_FROM_STRING(UsingLocalProfile)
69 Вызывает ENUM_CASE_FROM_STRING(LoggedInReducedFunctionality)
70 Вызывает ENUM_CASE_FROM_STRING(NotLoggedIn)
71 Операция — #undef ENUM_CASE_FROM_STRING
72 Возвращает false
```

<a id="sym-546521"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 75 · function

```
void UE::Online::LexFromString(ELoginStatus & OutValue,const TCHAR * InStr)
```

AST · строки 75–81

```
77 Если (!ensureAlwaysMsgf(LexTryParseString(OutValue, InStr), TEXT("Unable to parse ELoginStatus value: %s"), InStr))
79   Записывает в OutValue значение ELoginStatus::NotLoggedIn
```

<a id="sym-546522"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 83 · function

```
const TCHAR * UE::Online::LexToString(ERemoteAuthTicketAudience Value)
```

AST · строки 83–91

```
85 Выбор ветви — switch (Value)
87   Ветка ERemoteAuthTicketAudience::DedicatedServer
87     Возвращает TEXT("DedicatedServer")
88   Ветка default
88     Вызывает checkNoEntry()
89   Ветка ERemoteAuthTicketAudience::Peer
89     Возвращает TEXT("Peer")
```

<a id="sym-546523"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 93 · function

```
bool UE::Online::LexTryParseString(ERemoteAuthTicketAudience & OutValue,const TCHAR * InStr)
```

AST · строки 93–100

```
95 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(InStr, TEXT(#Enum)) == 0) { OutValue = ERemoteAuthTicketAudience::Enum; return true; }
96 Вызывает ENUM_CASE_FROM_STRING(Peer)
97 Вызывает ENUM_CASE_FROM_STRING(DedicatedServer)
98 Операция — #undef ENUM_CASE_FROM_STRING
99 Возвращает false
```

<a id="sym-546524"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 102 · function

```
void UE::Online::LexFromString(ERemoteAuthTicketAudience & OutValue,const TCHAR * InStr)
```

AST · строки 102–108

```
104 Если (!ensureAlwaysMsgf(LexTryParseString(OutValue, InStr), TEXT("Unable to parse EExternalAuthTokenMethod value: %s"), InStr))
106   Записывает в OutValue значение ERemoteAuthTicketAudience::Peer
```

<a id="sym-546525"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 110 · function

```
const TCHAR * UE::Online::LexToString(EExternalAuthTokenMethod Value)
```

AST · строки 110–118

```
112 Выбор ветви — switch (Value)
114   Ветка EExternalAuthTokenMethod::Primary
114     Возвращает TEXT("Primary")
115   Ветка default
115     Вызывает checkNoEntry()
116   Ветка EExternalAuthTokenMethod::Secondary
116     Возвращает TEXT("Secondary")
```

<a id="sym-546526"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 120 · function

```
bool UE::Online::LexTryParseString(EExternalAuthTokenMethod & OutValue,const TCHAR * InStr)
```

AST · строки 120–127

```
122 Операция — #define ENUM_CASE_FROM_STRING(Enum) if (FCString::Stricmp(InStr, TEXT(#Enum)) == 0) { OutValue = EExternalAuthTokenMethod::Enum; return true; }
123 Вызывает ENUM_CASE_FROM_STRING(Primary)
124 Вызывает ENUM_CASE_FROM_STRING(Secondary)
125 Операция — #undef ENUM_CASE_FROM_STRING
126 Возвращает false
```

<a id="sym-546527"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Auth.cpp, строка 129 · function

```
void UE::Online::LexFromString(EExternalAuthTokenMethod & OutValue,const TCHAR * InStr)
```

AST · строки 129–135

```
131 Если (!ensureAlwaysMsgf(LexTryParseString(OutValue, InStr), TEXT("Unable to parse EExternalAuthTokenMethod value: %s"), InStr))
133   Записывает в OutValue значение EExternalAuthTokenMethod::Primary
```

<a id="sym-546528"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Commerce.cpp, строка 7 · function

```
const TCHAR * UE::Online::LexToString(EOfferType OfferType)
```

AST · строки 7–17

```
9 Выбор ветви — switch (OfferType)
11   Ветка EOfferType::Nonconsumable
11     Возвращает TEXT("Nonconsumable")
12   Ветка EOfferType::Consumable
12     Возвращает TEXT("Consumable")
13   Ветка EOfferType::Subscription
13     Возвращает TEXT("Subscription")
14   Ветка default
14     Вызывает checkNoEntry()
15   Ветка EOfferType::Unknown
15     Возвращает TEXT("Unknown")
```

<a id="sym-546529"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Commerce.cpp, строка 19 · function

```
void UE::Online::LexFromString(EOfferType & OutOfferType,const TCHAR * InStr)
```

AST · строки 19–42

```
21 Если (FCString::Stricmp(InStr, TEXT("Nonconsumable")) == 0)
23   Записывает в OutOfferType значение EOfferType::Nonconsumable
25 Иначе
25   Если (FCString::Stricmp(InStr, TEXT("Consumable")) == 0)
27     Записывает в OutOfferType значение EOfferType::Consumable
29   Иначе
29     Если (FCString::Stricmp(InStr, TEXT("Subscription")) == 0)
31       Записывает в OutOfferType значение EOfferType::Subscription
33     Иначе
33       Если (FCString::Stricmp(InStr, TEXT("Unknown")) == 0)
35         Записывает в OutOfferType значение EOfferType::Unknown
37       Иначе
39         Вызывает checkNoEntry()
40         Записывает в OutOfferType значение EOfferType::Unknown
```

<a id="sym-546530"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Connectivity.cpp, строка 8 · function

```
const TCHAR * UE::Online::LexToString(EOnlineServicesConnectionStatus Status)
```

AST · строки 8–16

```
10 Выбор ветви — switch (Status)
12   Ветка EOnlineServicesConnectionStatus::Connected
12     Возвращает TEXT("Connected")
13   Ветка default
13     Вызывает checkNoEntry()
14   Ветка EOnlineServicesConnectionStatus::NotConnected
14     Возвращает TEXT("NotConnected")
```

<a id="sym-546531"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Connectivity.cpp, строка 18 · function

```
void UE::Online::LexFromString(EOnlineServicesConnectionStatus & OutStatus,const TCHAR * InStr)
```

AST · строки 18–33

```
20 Если (FCString::Stricmp(InStr, TEXT("Connected")) == 0)
22   Записывает в OutStatus значение EOnlineServicesConnectionStatus::Connected
24 Иначе
24   Если (FCString::Stricmp(InStr, TEXT("NotConnected")) == 0)
26     Записывает в OutStatus значение EOnlineServicesConnectionStatus::NotConnected
28   Иначе
30     Вызывает checkNoEntry()
31     Записывает в OutStatus значение EOnlineServicesConnectionStatus::NotConnected
```

<a id="sym-546532"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 7 · function

```
const TCHAR * UE::Online::LexToString(ELobbyJoinPolicy Policy)
```

AST · строки 7–16

```
9 Выбор ветви — switch (Policy)
11   Ветка ELobbyJoinPolicy::PublicAdvertised
11     Возвращает TEXT("PublicAdvertised")
12   Ветка ELobbyJoinPolicy::PublicNotAdvertised
12     Возвращает TEXT("PublicNotAdvertised")
13   Ветка default
13     Вызывает checkNoEntry()
14   Ветка ELobbyJoinPolicy::InvitationOnly
14     Возвращает TEXT("InvitationOnly")
```

<a id="sym-546533"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 18 · function

```
void UE::Online::LexFromString(ELobbyJoinPolicy & OutPolicy,const TCHAR * InStr)
```

AST · строки 18–37

```
20 Если (FCString::Stricmp(InStr, TEXT("PublicAdvertised")) == 0)
22   Записывает в OutPolicy значение ELobbyJoinPolicy::PublicAdvertised
24 Иначе
24   Если (FCString::Stricmp(InStr, TEXT("PublicNotAdvertised")) == 0)
26     Записывает в OutPolicy значение ELobbyJoinPolicy::PublicNotAdvertised
28   Иначе
28     Если (FCString::Stricmp(InStr, TEXT("InvitationOnly")) == 0)
30       Записывает в OutPolicy значение ELobbyJoinPolicy::InvitationOnly
32     Иначе
34       Вызывает checkNoEntry()
35       Записывает в OutPolicy значение ELobbyJoinPolicy::InvitationOnly
```

<a id="sym-546534"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 39 · function

```
const TCHAR * UE::Online::LexToString(ELobbyMemberLeaveReason LeaveReason)
```

AST · строки 39–49

```
41 Выбор ветви — switch (LeaveReason)
43   Ветка ELobbyMemberLeaveReason::Left
43     Возвращает TEXT("Left")
44   Ветка ELobbyMemberLeaveReason::Kicked
44     Возвращает TEXT("Kicked")
45   Ветка ELobbyMemberLeaveReason::Disconnected
45     Возвращает TEXT("Disconnected")
46   Ветка default
46     Вызывает checkNoEntry()
47   Ветка ELobbyMemberLeaveReason::Closed
47     Возвращает TEXT("Closed")
```

<a id="sym-546535"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 51 · function

```
void UE::Online::LexFromString(ELobbyMemberLeaveReason & OutLeaveReason,const TCHAR * InStr)
```

AST · строки 51–74

```
53 Если (FCString::Stricmp(InStr, TEXT("Left")) == 0)
55   Записывает в OutLeaveReason значение ELobbyMemberLeaveReason::Left
57 Иначе
57   Если (FCString::Stricmp(InStr, TEXT("Kicked")) == 0)
59     Записывает в OutLeaveReason значение ELobbyMemberLeaveReason::Kicked
61   Иначе
61     Если (FCString::Stricmp(InStr, TEXT("Disconnected")) == 0)
63       Записывает в OutLeaveReason значение ELobbyMemberLeaveReason::Disconnected
65     Иначе
65       Если (FCString::Stricmp(InStr, TEXT("Closed")) == 0)
67         Записывает в OutLeaveReason значение ELobbyMemberLeaveReason::Closed
69       Иначе
71         Вызывает checkNoEntry()
72         Записывает в OutLeaveReason значение ELobbyMemberLeaveReason::Closed
```

<a id="sym-546536"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 76 · function

```
const TCHAR * UE::Online::LexToString(EUILobbyJoinRequestedSource UILobbyJoinRequestedSource)
```

AST · строки 76–84

```
78 Выбор ветви — switch (UILobbyJoinRequestedSource)
80   Ветка EUILobbyJoinRequestedSource::FromInvitation
80     Возвращает TEXT("FromInvitation")
81   Ветка default
81     Вызывает checkNoEntry()
82   Ветка EUILobbyJoinRequestedSource::Unspecified
82     Возвращает TEXT("Unspecified")
```

<a id="sym-546537"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 86 · function

```
void UE::Online::LexFromString(EUILobbyJoinRequestedSource & OutUILobbyJoinRequestedSource,const TCHAR * InStr)
```

AST · строки 86–101

```
88 Если (FCString::Stricmp(InStr, TEXT("FromInvitation")) == 0)
90   Записывает в OutUILobbyJoinRequestedSource значение EUILobbyJoinRequestedSource::FromInvitation
92 Иначе
92   Если (FCString::Stricmp(InStr, TEXT("Unspecified")) == 0)
94     Записывает в OutUILobbyJoinRequestedSource значение EUILobbyJoinRequestedSource::Unspecified
96   Иначе
98     Вызывает checkNoEntry()
99     Записывает в OutUILobbyJoinRequestedSource значение EUILobbyJoinRequestedSource::Unspecified
```

<a id="sym-546538"></a>

## UE::Online::SortLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Lobbies.cpp, строка 103 · function

```
void UE::Online::SortLobbies(const TArray<FFindLobbySearchFilter> & Filters,TArray<TSharedRef<const FLobby>> & Lobbies)
```

AST · строки 103–106

```
104 Пустое тело функции.
```

<a id="sym-546539"></a>

## UE::Online::Errors::ErrorCodeSystem

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 15 · function

```
uint64 UE::Online::Errors::ErrorCodeSystem(ErrorCodeType ErrorCode)
```

AST · строки 15–15

```
15 Возвращает (ErrorCode >> 60 & 0xfull)
```

<a id="sym-546540"></a>

## UE::Online::Errors::ErrorCodeCategory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 16 · function

```
uint64 UE::Online::Errors::ErrorCodeCategory(ErrorCodeType ErrorCode)
```

AST · строки 16–16

```
16 Возвращает (ErrorCode >> 32 & 0x0fffffffull)
```

<a id="sym-546541"></a>

## UE::Online::Errors::ErrorCodeValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 17 · function

```
uint64 UE::Online::Errors::ErrorCodeValue(ErrorCodeType ErrorCode)
```

AST · строки 17–17

```
17 Возвращает ErrorCode & 0xffffffffull
```

<a id="sym-546542"></a>

## UE::Online::Errors::ErrorCode::ToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 21 · function

```
FString UE::Online::Errors::ErrorCode::ToString(ErrorCodeType ErrorCode)
```

AST · строки 21–27

```
23 Объявляет — const uint64 System = ErrorCodeSystem(ErrorCode);
24 Объявляет — const uint64 Category = ErrorCodeCategory(ErrorCode);
25 Объявляет — const uint64 Code = ErrorCodeValue(ErrorCode);
26 Возвращает FString::Printf(TEXT("%llx.%llx.%llx"), System, Category, Code)
```

<a id="sym-546543"></a>

## UE::Online::Errors::ErrorCode::FromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 29 · function

```
TOptional<ErrorCodeType> UE::Online::Errors::ErrorCode::FromString(FStringView ErrorCode)
```

AST · строки 29–54

```
31 Объявляет — int32 Count = 0;
32 Объявляет — FStringView Fields[3];
33 Вызывает UE::String::ParseTokens(ErrorCode, TCHAR('.'), [&Fields, &Count](FStringView Token) { if (Count < 3) { if (Algo::AllOf(Token, &FChar::IsHexDigit)) { Fields[Count] = Token; } } Count++; })
45 Если (Count != 3 || Algo::AnyOf(Fields, &FStringView::IsEmpty))
47   Возвращает NullOpt
50 Объявляет — const uint64 System = FParse::HexNumber64(Fields[0]);
51 Объявляет — const uint64 Category = FParse::HexNumber64(Fields[1]);
52 Объявляет — const uint64 Code = FParse::HexNumber64(Fields[2]);
53 Возвращает Create(System, Category, Code)
```

<a id="sym-546544"></a>

## UE::Online::Errors::ErrorCode::FromString::__anonabf804a90102

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 34 · function

```
UE::Online::Errors::ErrorCode::FromString::__anonabf804a90102(FStringView Token)
```

Лямбда AST · строки 34–43

```
33 Захват лямбды — [&Fields, &Count]
35 Если (Count < 3)
37   Если (Algo::AllOf(Token, &FChar::IsHexDigit))
39     Записывает в Fields[Count] значение Token
42 Операция — Count++
```

<a id="sym-546545"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 58 · function

```
bool UE::Online::operator ==(const FOnlineError & Lhs,const FOnlineError & Rhs)
```

AST · строки 58–70

```
60 Объявляет — const FOnlineError * Error = &Lhs;
61 Цикл с условием — while(Error)
63   Если (Rhs == Error->GetErrorCode())
65     Возвращает true
67   Записывает в Error значение Error->GetInner()
69 Возвращает false
```

<a id="sym-546546"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 72 · function

```
bool UE::Online::operator ==(const FOnlineError & Lhs,ErrorCodeType OtherErrorCode)
```

AST · строки 72–90

```
74 Если (Lhs.GetErrorCode() == OtherErrorCode)
76   Возвращает true
79 Объявляет — const FOnlineError* LoopInner = Lhs.GetInner();
80 Цикл с условием — while (LoopInner != nullptr)
82   Если (LoopInner->GetErrorCode() == OtherErrorCode)
84     Возвращает true
86   Записывает в LoopInner значение LoopInner->GetInner()
89 Возвращает false
```

<a id="sym-546547"></a>

## UE::Online::SerializeForLog

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 94 · function

```
void UE::Online::SerializeForLog(FCbWriter & Writer,const FOnlineError & OnlineError)
```

AST · строки 94–149

```
97 Вызывает Writer.BeginObject()
98 Вызывает Writer.AddString(ANSITEXTVIEW("$type"), ANSITEXTVIEW("OnlineError"))
101 Объявляет — FText ErrorMessage;
102 Объявляет — FFormatNamedArguments ErrorMessageArgs;
104 Объявляет — bool bHasDetails = false;
105 Объявляет — bool bHasInner = false;
107 Объявляет — FString ErrorCodeString = OnlineError.GetErrorId();
108 Вызывает ErrorMessageArgs.Add(TEXT("ErrorCode"), FText::FromString(ErrorCodeString))
109 Вызывает Writer.AddString(ANSITEXTVIEW("ErrorCode"), ErrorCodeString)
111 Если (OnlineError.Details)
113   Объявляет — FText ErrorDetails = OnlineError.Details->GetText(OnlineError);
114   Вызывает ErrorMessageArgs.Add(TEXT("ErrorDetails"), ErrorDetails)
115   Вызывает Writer.AddString(ANSITEXTVIEW("ErrorDetails"), ErrorDetails.ToString())
116   Записывает в bHasDetails значение true
117   Вызывает ErrorMessageArgs.Add(TEXT("FriendlyErrorCode"), FText::FromString(OnlineError.Details->GetFriendlyErrorCode(OnlineError)))
118   Вызывает Writer.AddString(ANSITEXTVIEW("FriendlyErrorCode"), OnlineError.Details->GetFriendlyErrorCode(OnlineError))
121 Если (OnlineError.GetInner() != nullptr)
123   Объявляет — FText InnerText = OnlineError.GetInner()->GetText();
124   Вызывает ErrorMessageArgs.Add(TEXT("InnerError"), InnerText)
125   Вызывает Writer.AddString(ANSITEXTVIEW("InnerError"), InnerText.ToString())
126   Записывает в bHasInner значение true
129 Если (bHasInner && bHasDetails)
131   Вызывает Writer.AddString("$text", FText::Format(NSLOCTEXT("OnlineError", "ErrorDetailsErrorInner", "{ErrorCode} ({FriendlyErrorCode}), {ErrorDetails}, InnerError:{InnerError}"), ErrorMessageArgs).ToString())
133 Иначе
133   Если (bHasDetails)
135     Вызывает Writer.AddString("$text", FText::Format(NSLOCTEXT("OnlineError", "ErrorDetails", "{ErrorCode} ({FriendlyErrorCode}), {ErrorDetails}"), ErrorMessageArgs).ToString())
137   Иначе
137     Если (bHasInner)
139       Вызывает Writer.AddString("$text", FText::Format(NSLOCTEXT("OnlineError", "ErrorInner", "{ErrorCode}, InnerError:{InnerError}"), ErrorMessageArgs).ToString())
141     Иначе
143       Вызывает Writer.AddString("$text", FText::Format(NSLOCTEXT("OnlineError", "ErrorCode", "{ErrorCode}"), ErrorMessageArgs).ToString())
148 Вызывает Writer.EndObject()
```

<a id="sym-546548"></a>

## UE::Online::FOnlineError::IsSuccess

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineError.cpp, строка 151 · function

```
bool UE::Online::FOnlineError::IsSuccess() const
```

Результат определяет оператор == для левого операнда ErrorCode и правого операнда Errors::ErrorCode::Common::Success.

AST · строки 151–154

```
153 Возвращает ErrorCode == Errors::ErrorCode::Common::Success
```

<a id="sym-546549"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogOnlineServices)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-546550"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 16 · function

```
const TCHAR * UE::Online::LexToString(EOnlinePlatformType EnumVal)
```

AST · строки 16–28

```
18 Выбор ветви — switch (EnumVal)
20   Ветка EOnlinePlatformType::Epic
20     Возвращает TEXT("Epic")
21   Ветка EOnlinePlatformType::Steam
21     Возвращает TEXT("Steam")
22   Ветка EOnlinePlatformType::PSN
22     Возвращает TEXT("PSN")
23   Ветка EOnlinePlatformType::Nintendo
23     Возвращает TEXT("Nintendo")
24   Ветка EOnlinePlatformType::XBL
24     Возвращает TEXT("XBL")
25   Ветка default
25     Вызывает checkNoEntry()
26   Ветка EOnlinePlatformType::Unknown
26     Возвращает TEXT("Unknown")
```

<a id="sym-546551"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 30 · function

```
void UE::Online::LexFromString(EOnlinePlatformType & OutPlatformType,const TCHAR * InStr)
```

AST · строки 30–61

```
32 Если (FCString::Stricmp(InStr, TEXT("Epic")) == 0)
34   Записывает в OutPlatformType значение EOnlinePlatformType::Epic
36 Иначе
36   Если (FCString::Stricmp(InStr, TEXT("Steam")) == 0)
38     Записывает в OutPlatformType значение EOnlinePlatformType::Steam
40   Иначе
40     Если (FCString::Stricmp(InStr, TEXT("PSN")) == 0)
42       Записывает в OutPlatformType значение EOnlinePlatformType::PSN
44     Иначе
44       Если (FCString::Stricmp(InStr, TEXT("Nintendo")) == 0)
46         Записывает в OutPlatformType значение EOnlinePlatformType::Nintendo
48       Иначе
48         Если (FCString::Stricmp(InStr, TEXT("XBL")) == 0)
50           Записывает в OutPlatformType значение EOnlinePlatformType::XBL
52         Иначе
52           Если (FCString::Stricmp(InStr, TEXT("Unknown")) == 0)
54             Записывает в OutPlatformType значение EOnlinePlatformType::Unknown
56           Иначе
58             Вызывает checkNoEntry()
59             Записывает в OutPlatformType значение EOnlinePlatformType::Unknown
```

<a id="sym-546552"></a>

## UE::Online::GetBuildUniqueId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 63 · function

```
int32 UE::Online::GetBuildUniqueId()
```

AST · строки 63–112

```
65 Объявляет — static bool bStaticCheck = false;
66 Объявляет — static int32 BuildId = 0;
67 Объявляет — static bool bUseBuildIdOverride = false;
68 Объявляет — static int32 BuildIdOverride = 0;
70 Если (!bStaticCheck)
72   Записывает в bStaticCheck значение true
73   Объявляет — FString BuildIdOverrideCommandLineString;
74   Если (FParse::Value(FCommandLine::Get(), TEXT("BuildIdOverride="), BuildIdOverrideCommandLineString))
76     Записывает в BuildIdOverride значение FCString::Atoi(*BuildIdOverrideCommandLineString)
78   Если (BuildIdOverride != 0)
80     Записывает в bUseBuildIdOverride значение true
82   Иначе
84     Если (!GConfig->GetBool(TEXT("OnlineServices"), TEXT("bUseBuildIdOverride"), bUseBuildIdOverride, GEngineIni))
86       Вызывает UE_LOGF(LogOnlineServices, Warning, "Missing bUseBuildIdOverride= in [OnlineServices] of DefaultEngine.ini")
89     Если (!GConfig->GetInt(TEXT("OnlineServices"), TEXT("BuildIdOverride"), BuildIdOverride, GEngineIni))
91       Вызывает UE_LOGF(LogOnlineServices, Warning, "Missing BuildIdOverride= in [OnlineServices] of DefaultEngine.ini")
95   Если (bUseBuildIdOverride == false)
99     Записывает в BuildId значение FNetworkVersion::GetNetworkCompatibleChangelist()
101   Иначе
103     Записывает в BuildId значение BuildIdOverride
107   Объявляет — TAutoConsoleVariable<int32>& CVarBuildIdOverride = GetBuildIdOverrideCVar();
108   Вызывает CVarBuildIdOverride->Set(BuildId)
111 Возвращает GetBuildIdOverrideCVar()->GetInt()
```

<a id="sym-546553"></a>

## UE::Online::IsLoaded

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 114 · function

```
bool UE::Online::IsLoaded(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 114–117

```
116 Возвращает FOnlineServicesRegistry::Get().IsLoaded(OnlineServices, InstanceName, InstanceConfigName)
```

<a id="sym-546554"></a>

## UE::Online::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 119 · function

```
TSharedPtr<IOnlineServices> UE::Online::GetServices(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 119–122

```
121 Возвращает FOnlineServicesRegistry::Get().GetNamedServicesInstance(OnlineServices, InstanceName, InstanceConfigName)
```

<a id="sym-546555"></a>

## UE::Online::DestroyService

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 124 · function

```
void UE::Online::DestroyService(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 124–127

```
126 Вызывает FOnlineServicesRegistry::Get().DestroyNamedServicesInstance(OnlineServices, InstanceName, InstanceConfigName)
```

<a id="sym-546556"></a>

## UE::Online::DestroyAllNamedServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 129 · function

```
void UE::Online::DestroyAllNamedServices(EOnlineServices OnlineServices)
```

AST · строки 129–132

```
131 Вызывает FOnlineServicesRegistry::Get().DestroyAllNamedServicesInstances(OnlineServices)
```

<a id="sym-546557"></a>

## UE::Online::DestroyAllServicesWithName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServices.cpp, строка 134 · function

```
void UE::Online::DestroyAllServicesWithName(FName InstanceName)
```

AST · строки 134–137

```
136 Вызывает FOnlineServicesRegistry::Get().DestroyAllServicesInstancesWithName(InstanceName)
```

<a id="sym-546558"></a>

## FOnlineServicesInterfaceModule::ShutdownModule

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesInterfaceModule.cpp, строка 10 · function

```
void FOnlineServicesInterfaceModule::ShutdownModule()
```

Передаёт управление UE::Online::FOnlineServicesRegistry::TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает UE::Online::FOnlineServicesRegistry::TearDown()
```

<a id="sym-546559"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesInterfaceModule.cpp, строка 16 · prototype

```
IMPLEMENT_MODULE(FOnlineServicesInterfaceModule,OnlineServicesInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-546560"></a>

## UE::Online::FOnlineServicesRegistry::Get

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 13 · function

```
FOnlineServicesRegistry & UE::Online::FOnlineServicesRegistry::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает TLazySingleton<FOnlineServicesRegistry>::Get()
```

<a id="sym-546561"></a>

## UE::Online::FOnlineServicesRegistry::TearDown

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 18 · function

```
void UE::Online::FOnlineServicesRegistry::TearDown()
```

AST · строки 18–21

```
20 Возвращает TLazySingleton<FOnlineServicesRegistry>::TearDown()
```

<a id="sym-546562"></a>

## UE::Online::FOnlineServicesRegistry::ResolveServiceName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 23 · function

```
EOnlineServices UE::Online::FOnlineServicesRegistry::ResolveServiceName(EOnlineServices OnlineServices) const
```

AST · строки 23–52

```
25 Если (OnlineServices == EOnlineServices::Default)
27   Если (DefaultServiceOverride != EOnlineServices::Default)
29     Записывает в OnlineServices значение DefaultServiceOverride
31   Иначе
33     Объявляет — FString Value;
35     Если (GConfig->GetString(TEXT("OnlineServices"), TEXT("DefaultServices"), Value, GEngineIni))
37       Вызывает LexFromString(OnlineServices, *Value)
39   Операция — ;
41 Иначе
41   Если (OnlineServices == EOnlineServices::Platform)
43     Объявляет — FString Value;
45     Если (GConfig->GetString(TEXT("OnlineServices"), TEXT("PlatformServices"), Value, GEngineIni))
47       Вызывает LexFromString(OnlineServices, *Value)
51 Возвращает OnlineServices
```

<a id="sym-546563"></a>

## UE::Online::FOnlineServicesRegistry::RegisterServicesFactory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 54 · function

```
void UE::Online::FOnlineServicesRegistry::RegisterServicesFactory(EOnlineServices OnlineServices,TUniquePtr<IOnlineServicesFactory> && Factory,int32 Priority)
```

AST · строки 54–65

```
56 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
58 Объявляет — FFactoryAndPriority* ExistingFactoryAndPriority = ServicesFactories.Find(OnlineServices);
59 Если (ExistingFactoryAndPriority == nullptr || ExistingFactoryAndPriority->Priority < Priority)
61   Вызывает UE_LOGF(LogOnlineServices, Log, "%s Type=%ls Priority=%d", __FUNCTION__, LexToString(OnlineServices), Priority)
63   Вызывает ServicesFactories.Add(OnlineServices, FFactoryAndPriority(MoveTemp(Factory), Priority))
```

<a id="sym-546564"></a>

## UE::Online::FOnlineServicesRegistry::UnregisterServicesFactory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 67 · function

```
void UE::Online::FOnlineServicesRegistry::UnregisterServicesFactory(EOnlineServices OnlineServices,int32 Priority)
```

AST · строки 67–80

```
69 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
71 Объявляет — FFactoryAndPriority* ExistingFactoryAndPriority = ServicesFactories.Find(OnlineServices);
72 Если (ExistingFactoryAndPriority != nullptr && ExistingFactoryAndPriority->Priority == Priority)
74   Вызывает UE_LOGF(LogOnlineServices, Log, "%s Type=%ls Priority=%d", __FUNCTION__, LexToString(OnlineServices), Priority)
76   Вызывает ServicesFactories.Remove(OnlineServices)
79 Вызывает DestroyAllNamedServicesInstances(OnlineServices)
```

<a id="sym-546565"></a>

## UE::Online::FOnlineServicesRegistry::IsLoaded

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 82 · function

```
bool UE::Online::FOnlineServicesRegistry::IsLoaded(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName) const
```

AST · строки 82–92

```
84 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
86 Объявляет — bool bExists = false;
87 Если (const TMap<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>* OnlineServicesInstances = NamedServiceInstances.Find(OnlineServices))
89   Записывает в bExists значение OnlineServicesInstances->Find({ InstanceName, InstanceConfigName }) != nullptr
91 Возвращает bExists
```

<a id="sym-546566"></a>

## UE::Online::FOnlineServicesRegistry::GetNamedServicesInstance

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 94 · function

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesRegistry::GetNamedServicesInstance(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 94–118

```
96 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
98 Объявляет — TSharedPtr<IOnlineServices> Services;
100 Если (OnlineServices < EOnlineServices::None)
102   Если (TSharedRef<IOnlineServices>* ServicesPtr = NamedServiceInstances.FindOrAdd(OnlineServices).Find({ InstanceName, InstanceConfigName }))
104     Записывает в Services значение *ServicesPtr
106   Иначе
108     Записывает в Services значение CreateServices(OnlineServices, InstanceName, InstanceConfigName)
109     Если (Services.IsValid())
111       Вызывает NamedServiceInstances.FindOrAdd(OnlineServices).Add({ InstanceName, InstanceConfigName }, Services.ToSharedRef())
112       Вызывает OnOnlineServicesCreated.Broadcast(Services.ToSharedRef())
117 Возвращает Services
```

<a id="sym-546567"></a>

## UE::Online::FOnlineServicesRegistry::SetDefaultServiceOverride

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 121 · function

```
void UE::Online::FOnlineServicesRegistry::SetDefaultServiceOverride(EOnlineServices DefaultService)
```

Выполняет присваивание DefaultServiceOverride из DefaultService. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–125

```
124 Записывает в DefaultServiceOverride значение DefaultService
```

<a id="sym-546568"></a>

## UE::Online::FOnlineServicesRegistry::ClearDefaultServiceOverride

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 127 · function

```
void UE::Online::FOnlineServicesRegistry::ClearDefaultServiceOverride()
```

Выполняет присваивание DefaultServiceOverride из EOnlineServices::Default. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в DefaultServiceOverride значение EOnlineServices::Default
```

<a id="sym-546569"></a>

## UE::Online::FOnlineServicesRegistry::DestroyNamedServicesInstance

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 133 · function

```
void UE::Online::FOnlineServicesRegistry::DestroyNamedServicesInstance(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 133–144

```
135 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
137 Если (TSharedRef<IOnlineServices>* ServicesPtr = NamedServiceInstances.FindOrAdd(OnlineServices).Find({ InstanceName, InstanceConfigName }))
139   Вызывает (*ServicesPtr)->Destroy()
141   Вызывает UE_CLOGF(!ServicesPtr->IsUnique(), LogOnlineServices, Error, "%ls online services is still been referenced after shutting down", LexToString((*ServicesPtr)->GetServicesProvider()))
142   Вызывает NamedServiceInstances.FindOrAdd(OnlineServices).Remove({ InstanceName, InstanceConfigName })
```

<a id="sym-546570"></a>

## UE::Online::FOnlineServicesRegistry::DestroyAllNamedServicesInstances

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 146 · function

```
void UE::Online::FOnlineServicesRegistry::DestroyAllNamedServicesInstances(EOnlineServices OnlineServices)
```

AST · строки 146–160

```
148 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
150 Если (TMap<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>* ServicesMapPtr = NamedServiceInstances.Find(OnlineServices))
152   Перебор — for (const TPair<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>& ServicesEntryRef : *ServicesMapPtr)
154     Вызывает ServicesEntryRef.Value->Destroy()
155     Вызывает UE_CLOGF(!ServicesEntryRef.Value.IsUnique(), LogOnlineServices, Error, "%ls online services is still been referenced after shutting down", LexToString(ServicesEntryRef.Value->GetServicesProvider()))
158   Вызывает NamedServiceInstances.Remove(OnlineServices)
```

<a id="sym-546571"></a>

## UE::Online::FOnlineServicesRegistry::DestroyAllServicesInstancesWithName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 162 · function

```
void UE::Online::FOnlineServicesRegistry::DestroyAllServicesInstancesWithName(FName InstanceName)
```

AST · строки 162–182

```
164 Цикл — for (auto NamedServiceIterator = NamedServiceInstances.CreateIterator(); NamedServiceIterator; ++NamedServiceIterator)
166   Цикл — for (auto InstanceIterator = NamedServiceIterator->Value.CreateIterator(); InstanceIterator; ++InstanceIterator)
168     Если (InstanceIterator->Key.Key == InstanceName)
170       Объявляет — TSharedRef<IOnlineServices> Service = InstanceIterator->Value;
171       Вызывает Service->Destroy()
172       Вызывает InstanceIterator.RemoveCurrent()
173       Вызывает UE_CLOGF(!Service.IsUnique(), LogOnlineServices, Error, "%ls online services is still been referenced after shutting down", LexToString(Service->GetServicesProvider()))
177   Если (NamedServiceIterator->Value.IsEmpty())
179     Вызывает NamedServiceIterator.RemoveCurrent()
```

<a id="sym-546572"></a>

## UE::Online::FOnlineServicesRegistry::CreateServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 184 · function

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesRegistry::CreateServices(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

AST · строки 184–209

```
186 Записывает в OnlineServices значение ResolveServiceName(OnlineServices)
189 Объявляет — const bool bIsMonolithicPlugin = OnlineServices == EOnlineServices::Epic;
190 Вызывает ensure(!(TEMP_ShouldUseEpicModularPlugins() && bIsMonolithicPlugin))
192 Объявляет — TSharedPtr<IOnlineServices> Services;
194 Если (FFactoryAndPriority* FactoryAndPriority = ServicesFactories.Find(OnlineServices))
196   Записывает в Services значение FactoryAndPriority->Factory->Create(InstanceName, InstanceConfigName)
197   Если (Services)
199     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[service_creation_succeeded] OnlineServices=[%ls], InstanceName=[%ls], InstanceConfigName=[%ls]", LexToString(OnlineServices), *InstanceName.ToString(), *InstanceConfigName.ToString())
200     Вызывает Services->Init()
202   Иначе
204     Вызывает UE_LOGF(LogOnlineServices, Verbose, "[service_creation_failed] OnlineServices=[%ls], InstanceName=[%ls], InstanceConfigName=[%ls]", LexToString(OnlineServices), *InstanceName.ToString(), *InstanceConfigName.ToString())
208 Возвращает Services
```

<a id="sym-546573"></a>

## UE::Online::FOnlineServicesRegistry::GetAllServicesInstances

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 211 · function

```
void UE::Online::FOnlineServicesRegistry::GetAllServicesInstances(TArray<TSharedRef<IOnlineServices>> & OutOnlineServices) const
```

AST · строки 211–220

```
213 Перебор — for (const TPair<EOnlineServices, TMap<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>>& OnlineServiceTypesMaps : NamedServiceInstances)
215   Перебор — for (const TPair<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>& NamedInstance : OnlineServiceTypesMaps.Value)
217     Вызывает OutOnlineServices.Emplace(NamedInstance.Value)
```

<a id="sym-546574"></a>

## UE::Online::FOnlineServicesRegistry::~FOnlineServicesRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineServicesRegistry.cpp, строка 222 · function

```
UE::Online::FOnlineServicesRegistry::~FOnlineServicesRegistry()
```

AST · строки 222–231

```
224 Перебор — for (TPair<EOnlineServices, TMap<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>>& ServiceInstances : NamedServiceInstances)
226   Перебор — for (TPair<FInstanceNameInstanceConfigNamePair, TSharedRef<IOnlineServices>>& ServiceInstance : ServiceInstances.Value)
228     Вызывает ServiceInstance.Value->Destroy()
```

<a id="sym-546575"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/OnlineUtils.cpp, строка 9 · function

```
FString UE::Online::ToLogString(const FDateTime & Time)
```

Возвращает результат Time.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает Time.ToString()
```

<a id="sym-546576"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 7 · function

```
const TCHAR * UE::Online::LexToString(EUserPresenceStatus EnumVal)
```

AST · строки 7–19

```
9 Выбор ветви — switch (EnumVal)
11   Ветка EUserPresenceStatus::Offline
11     Возвращает TEXT("Offline")
12   Ветка EUserPresenceStatus::Online
12     Возвращает TEXT("Online")
13   Ветка EUserPresenceStatus::Away
13     Возвращает TEXT("Away")
14   Ветка EUserPresenceStatus::ExtendedAway
14     Возвращает TEXT("ExtendedAway")
15   Ветка EUserPresenceStatus::DoNotDisturb
15     Возвращает TEXT("DoNotDisturb")
16   Ветка default
16     Вызывает checkNoEntry()
17   Ветка EUserPresenceStatus::Unknown
17     Возвращает TEXT("Unknown")
```

<a id="sym-546577"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 21 · function

```
void UE::Online::LexFromString(EUserPresenceStatus & OutStatus,const TCHAR * InStr)
```

AST · строки 21–52

```
23 Если (FCString::Stricmp(InStr, TEXT("Offline")) == 0)
25   Записывает в OutStatus значение EUserPresenceStatus::Offline
27 Иначе
27   Если (FCString::Stricmp(InStr, TEXT("Online")) == 0)
29     Записывает в OutStatus значение EUserPresenceStatus::Online
31   Иначе
31     Если (FCString::Stricmp(InStr, TEXT("Away")) == 0)
33       Записывает в OutStatus значение EUserPresenceStatus::Away
35     Иначе
35       Если (FCString::Stricmp(InStr, TEXT("ExtendedAway")) == 0)
37         Записывает в OutStatus значение EUserPresenceStatus::ExtendedAway
39       Иначе
39         Если (FCString::Stricmp(InStr, TEXT("DoNotDisturb")) == 0)
41           Записывает в OutStatus значение EUserPresenceStatus::DoNotDisturb
43         Иначе
43           Если (FCString::Stricmp(InStr, TEXT("Unknown")) == 0)
45             Записывает в OutStatus значение EUserPresenceStatus::Unknown
47           Иначе
49             Вызывает checkNoEntry()
50             Записывает в OutStatus значение EUserPresenceStatus::Unknown
```

<a id="sym-546578"></a>

## UE::Online::ToLocText

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 54 · function

```
FText UE::Online::ToLocText(EUserPresenceStatus EnumVal)
```

AST · строки 54–79

```
56 Объявляет — static FText OnlineText = NSLOCTEXT("OnlinePresence", "Online", "Online");
57 Объявляет — static FText OfflineText = NSLOCTEXT("OnlinePresence", "Offline", "Offline");
58 Объявляет — static FText AwayText = NSLOCTEXT("OnlinePresence", "Away", "Away");
59 Объявляет — static FText DoNotDisturbText = NSLOCTEXT("OnlinePresence", "DoNotDisturb", "Do Not Disturb");
60 Объявляет — static FText UnknownText = NSLOCTEXT("OnlinePresence", "Unknown", "Unknown");
62 Выбор ветви — switch (EnumVal)
64   Ветка EUserPresenceStatus::Online
65     Возвращает OnlineText
66   Ветка EUserPresenceStatus::Offline
67     Возвращает OfflineText
68   Ветка EUserPresenceStatus::ExtendedAway
70   Ветка EUserPresenceStatus::Away
71     Возвращает AwayText
72   Ветка EUserPresenceStatus::DoNotDisturb
73     Возвращает DoNotDisturbText
74   Ветка EUserPresenceStatus::Unknown
75     Возвращает UnknownText
78 Возвращает FText::GetEmpty()
```

<a id="sym-546579"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 81 · function

```
const TCHAR * UE::Online::LexToString(EUserPresenceJoinability EnumVal)
```

AST · строки 81–92

```
83 Выбор ветви — switch (EnumVal)
85   Ветка EUserPresenceJoinability::Public
85     Возвращает TEXT("Public")
86   Ветка EUserPresenceJoinability::FriendsOnly
86     Возвращает TEXT("FriendsOnly")
87   Ветка EUserPresenceJoinability::InviteOnly
87     Возвращает TEXT("InviteOnly")
88   Ветка EUserPresenceJoinability::Private
88     Возвращает TEXT("Private")
89   Ветка default
89     Вызывает checkNoEntry()
90   Ветка EUserPresenceJoinability::Unknown
90     Возвращает TEXT("Unknown")
```

<a id="sym-546580"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 94 · function

```
void UE::Online::LexFromString(EUserPresenceJoinability & OutJoinability,const TCHAR * InStr)
```

AST · строки 94–121

```
96 Если (FCString::Stricmp(InStr, TEXT("Public")) == 0)
98   Записывает в OutJoinability значение EUserPresenceJoinability::Public
100 Иначе
100   Если (FCString::Stricmp(InStr, TEXT("FriendsOnly")) == 0)
102     Записывает в OutJoinability значение EUserPresenceJoinability::FriendsOnly
104   Иначе
104     Если (FCString::Stricmp(InStr, TEXT("InviteOnly")) == 0)
106       Записывает в OutJoinability значение EUserPresenceJoinability::InviteOnly
108     Иначе
108       Если (FCString::Stricmp(InStr, TEXT("Private")) == 0)
110         Записывает в OutJoinability значение EUserPresenceJoinability::Private
112       Иначе
112         Если (FCString::Stricmp(InStr, TEXT("Unknown")) == 0)
114           Записывает в OutJoinability значение EUserPresenceJoinability::Unknown
116         Иначе
118           Вызывает checkNoEntry()
119           Записывает в OutJoinability значение EUserPresenceJoinability::Unknown
```

<a id="sym-546581"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 123 · function

```
const TCHAR * UE::Online::LexToString(EUserPresenceGameStatus EnumVal)
```

AST · строки 123–132

```
125 Выбор ветви — switch (EnumVal)
127   Ветка EUserPresenceGameStatus::PlayingThisGame
127     Возвращает TEXT("PlayingThisGame")
128   Ветка EUserPresenceGameStatus::PlayingOtherGame
128     Возвращает TEXT("PlayingOtherGame")
129   Ветка default
129     Вызывает checkNoEntry()
130   Ветка EUserPresenceGameStatus::Unknown
130     Возвращает TEXT("Unknown")
```

<a id="sym-546582"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Presence.cpp, строка 134 · function

```
void UE::Online::LexFromString(EUserPresenceGameStatus & OutGameStatus,const TCHAR * InStr)
```

AST · строки 134–153

```
136 Если (FCString::Stricmp(InStr, TEXT("PlayingThisGame")) == 0)
138   Записывает в OutGameStatus значение EUserPresenceGameStatus::PlayingThisGame
140 Иначе
140   Если (FCString::Stricmp(InStr, TEXT("PlayingOtherGame")) == 0)
142     Записывает в OutGameStatus значение EUserPresenceGameStatus::PlayingOtherGame
144   Иначе
144     Если (FCString::Stricmp(InStr, TEXT("Unknown")) == 0)
146       Записывает в OutGameStatus значение EUserPresenceGameStatus::Unknown
148     Иначе
150       Вызывает checkNoEntry()
151       Записывает в OutGameStatus значение EUserPresenceGameStatus::Unknown
```

<a id="sym-546583"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 7 · function

```
const TCHAR * UE::Online::LexToString(EUserPrivileges Type)
```

AST · строки 7–20

```
9 Выбор ветви — switch (Type)
12   Ветка EUserPrivileges::CanPlayOnline
12     Возвращает TEXT("CanPlayOnline")
13   Ветка EUserPrivileges::CanCommunicateViaTextOnline
13     Возвращает TEXT("CanCommunicateViaTextOnline")
14   Ветка EUserPrivileges::CanCommunicateViaVoiceOnline
14     Возвращает TEXT("CanCommunicateViaVoiceOnline")
15   Ветка EUserPrivileges::CanUseUserGeneratedContent
15     Возвращает TEXT("CanUseUserGeneratedContent")
16   Ветка EUserPrivileges::CanCrossPlay
16     Возвращает TEXT("CanCrossPlay")
17   Ветка default
17     Вызывает checkNoEntry()
18   Ветка EUserPrivileges::CanPlay
18     Возвращает TEXT("CanPlay")
```

<a id="sym-546584"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 22 · function

```
void UE::Online::LexFromString(EUserPrivileges & OutType,const TCHAR * InStr)
```

AST · строки 22–53

```
24 Если (FCString::Stricmp(InStr, TEXT("CanPlay")) == 0)
26   Записывает в OutType значение EUserPrivileges::CanPlay
28 Иначе
28   Если (FCString::Stricmp(InStr, TEXT("CanPlayOnline")) == 0)
30     Записывает в OutType значение EUserPrivileges::CanPlayOnline
32   Иначе
32     Если (FCString::Stricmp(InStr, TEXT("CanCommunicateViaTextOnline")) == 0)
34       Записывает в OutType значение EUserPrivileges::CanCommunicateViaTextOnline
36     Иначе
36       Если (FCString::Stricmp(InStr, TEXT("CanCommunicateViaVoiceOnline")) == 0)
38         Записывает в OutType значение EUserPrivileges::CanCommunicateViaVoiceOnline
40       Иначе
40         Если (FCString::Stricmp(InStr, TEXT("CanUseUserGeneratedContent")) == 0)
42           Записывает в OutType значение EUserPrivileges::CanUseUserGeneratedContent
44         Иначе
44           Если (FCString::Stricmp(InStr, TEXT("CanUserCrossPlay")) == 0)
46             Записывает в OutType значение EUserPrivileges::CanCrossPlay
48           Иначе
50             Вызывает checkNoEntry()
51             Записывает в OutType значение EUserPrivileges::CanPlay
```

<a id="sym-546585"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 55 · function

```
FString UE::Online::LexToString(EPrivilegeResults Type)
```

AST · строки 55–79

```
57 Если (Type == EPrivilegeResults::NoFailures)
59   Возвращает TEXT("NoFailures")
61 Иначе
63   Объявляет — TArray<FString> ResultNames;
65   Если (EnumHasAllFlags(Type, EPrivilegeResults::RequiredPatchAvailable))
65     Вызывает ResultNames.Emplace(TEXT("RequiredPatchAvailable"))
66   Если (EnumHasAllFlags(Type, EPrivilegeResults::RequiredSystemUpdate))
66     Вызывает ResultNames.Emplace(TEXT("RequiredSystemUpdate"))
67   Если (EnumHasAllFlags(Type, EPrivilegeResults::AgeRestrictionFailure))
67     Вызывает ResultNames.Emplace(TEXT("AgeRestrictionFailure"))
68   Если (EnumHasAllFlags(Type, EPrivilegeResults::AccountTypeFailure))
68     Вызывает ResultNames.Emplace(TEXT("AccountTypeFailure"))
69   Если (EnumHasAllFlags(Type, EPrivilegeResults::UserNotFound))
69     Вызывает ResultNames.Emplace(TEXT("UserNotFound"))
70   Если (EnumHasAllFlags(Type, EPrivilegeResults::UserNotLoggedIn))
70     Вызывает ResultNames.Emplace(TEXT("UserNotLoggedIn"))
71   Если (EnumHasAllFlags(Type, EPrivilegeResults::ChatRestriction))
71     Вызывает ResultNames.Emplace(TEXT("ChatRestriction"))
72   Если (EnumHasAllFlags(Type, EPrivilegeResults::UGCRestriction))
72     Вызывает ResultNames.Emplace(TEXT("UGCRestriction"))
73   Если (EnumHasAllFlags(Type, EPrivilegeResults::GenericFailure))
73     Вызывает ResultNames.Emplace(TEXT("GenericFailure"))
74   Если (EnumHasAllFlags(Type, EPrivilegeResults::OnlinePlayRestricted))
74     Вызывает ResultNames.Emplace(TEXT("OnlinePlayRestricted"))
75   Если (EnumHasAllFlags(Type, EPrivilegeResults::NetworkConnectionUnavailable))
75     Вызывает ResultNames.Emplace(TEXT("NetworkConnectionUnavailable"))
77   Возвращает FString::Join(ResultNames, TEXT(" | "))
```

<a id="sym-546586"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 81 · function

```
void UE::Online::LexFromString(EPrivilegeResults & OutType,const FString & InStr)
```

AST · строки 81–140

```
83 Если (FCString::Stricmp(*InStr, TEXT("NoFailures")) == 0)
85   Записывает в OutType значение EPrivilegeResults::NoFailures
87 Иначе
89   Объявляет — TArray<FString> PrivilegeNames;
90   Вызывает InStr.ParseIntoArray(PrivilegeNames, TEXT(" | "))
92   Перебор — for (const FString& PrivilegeName : PrivilegeNames)
94     Если (FCString::Stricmp(*PrivilegeName, TEXT("RequiredPatchAvailable")) == 0)
96       Обновляет OutType операцией |= с EPrivilegeResults::RequiredPatchAvailable
98     Иначе
98       Если (FCString::Stricmp(*PrivilegeName, TEXT("RequiredSystemUpdate")) == 0)
100         Обновляет OutType операцией |= с EPrivilegeResults::RequiredSystemUpdate
102       Иначе
102         Если (FCString::Stricmp(*PrivilegeName, TEXT("AgeRestrictionFailure")) == 0)
104           Обновляет OutType операцией |= с EPrivilegeResults::AgeRestrictionFailure
106         Иначе
106           Если (FCString::Stricmp(*PrivilegeName, TEXT("AccountTypeFailure")) == 0)
108             Обновляет OutType операцией |= с EPrivilegeResults::AccountTypeFailure
110           Иначе
110             Если (FCString::Stricmp(*PrivilegeName, TEXT("UserNotFound")) == 0)
112               Обновляет OutType операцией |= с EPrivilegeResults::UserNotFound
114             Иначе
114               Если (FCString::Stricmp(*PrivilegeName, TEXT("UserNotLoggedIn")) == 0)
116                 Обновляет OutType операцией |= с EPrivilegeResults::UserNotLoggedIn
118               Иначе
118                 Если (FCString::Stricmp(*PrivilegeName, TEXT("ChatRestriction")) == 0)
120                   Обновляет OutType операцией |= с EPrivilegeResults::ChatRestriction
122                 Иначе
122                   Если (FCString::Stricmp(*PrivilegeName, TEXT("UGCRestriction")) == 0)
124                     Обновляет OutType операцией |= с EPrivilegeResults::UGCRestriction
126                   Иначе
126                     Если (FCString::Stricmp(*PrivilegeName, TEXT("GenericFailure")) == 0)
128                       Обновляет OutType операцией |= с EPrivilegeResults::GenericFailure
130                     Иначе
130                       Если (FCString::Stricmp(*PrivilegeName, TEXT("OnlinePlayRestricted")) == 0)
132                         Обновляет OutType операцией |= с EPrivilegeResults::OnlinePlayRestricted
134                       Иначе
134                         Если (FCString::Stricmp(*PrivilegeName, TEXT("NetworkConnectionUnavailable")) == 0)
136                           Обновляет OutType операцией |= с EPrivilegeResults::NetworkConnectionUnavailable
```

<a id="sym-546587"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 142 · function

```
FString UE::Online::LexToString(EShowPrivilegeResolutionUI Type)
```

AST · строки 142–148

```
144 Если (EnumHasAllFlags(Type, EShowPrivilegeResolutionUI::Default))
144   Возвращает TEXT("Default")
145 Если (EnumHasAllFlags(Type, EShowPrivilegeResolutionUI::Show))
145   Возвращает TEXT("Show")
146 Если (EnumHasAllFlags(Type, EShowPrivilegeResolutionUI::NotShow))
146   Возвращает TEXT("NotShow")
147 Возвращает TEXT("Invalid value")
```

<a id="sym-546588"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Privileges.cpp, строка 150 · function

```
void UE::Online::LexFromString(EShowPrivilegeResolutionUI & OutType,const FString & InStr)
```

AST · строки 150–165

```
152 Если (FCString::Stricmp(*InStr, TEXT("Show")) == 0)
154   Записывает в OutType значение EShowPrivilegeResolutionUI::Show
155   Завершает вызов без значения
157 Если (FCString::Stricmp(*InStr, TEXT("NotShow")) == 0)
159   Записывает в OutType значение EShowPrivilegeResolutionUI::NotShow
160   Завершает вызов без значения
163 Записывает в OutType значение EShowPrivilegeResolutionUI::Default
164 Завершает вызов без значения
```

<a id="sym-546589"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogOnlineSchema,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-546590"></a>

## UE::Online::__anonf619b58b0111::BuildFlagsFromArray

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 20 · function

```
T UE::Online::__anonf619b58b0111::BuildFlagsFromArray(const TArray<T> & Input)
```

AST · строки 20–25

```
22 Объявляет — T OutValue = T::None;
23 Вызывает Algo::ForEach(Input, [&](T FlagValue){ OutValue |= FlagValue; })
24 Возвращает OutValue
```

<a id="sym-546591"></a>

## UE::Online::__anonf619b58b0111::BuildFlagsFromArray::__anonf619b58b0202

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 23 · function

```
UE::Online::__anonf619b58b0111::BuildFlagsFromArray::__anonf619b58b0202(T FlagValue)
```

Лямбда AST · строки 23–23

```
23 Захват лямбды — [&]
23 Обновляет OutValue операцией |= с FlagValue
```

<a id="sym-546592"></a>

## UE::Online::__anonf619b58b0111::SchemaNameCrc32

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 27 · function

```
uint32 UE::Online::__anonf619b58b0111::SchemaNameCrc32(const FName & Name,uint32 CRC=0)
```

AST · строки 27–31

```
29 Объявляет — const FString NameString = Name.ToString();
30 Возвращает FCrc::StrCrc32<TCHAR>(*NameString, CRC)
```

<a id="sym-546593"></a>

## UE::Online::__anonf619b58b0111::TranslateAttributeType

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 33 · function

```
ESchemaServiceAttributeSupportedTypeFlags UE::Online::__anonf619b58b0111::TranslateAttributeType(ESchemaAttributeType InType)
```

AST · строки 33–51

```
35 Выбор ветви — switch (InType)
37   Ветка ESchemaAttributeType::Bool
38     Возвращает ESchemaServiceAttributeSupportedTypeFlags::Bool
39   Ветка ESchemaAttributeType::Int64
40     Возвращает ESchemaServiceAttributeSupportedTypeFlags::Int64
41   Ветка ESchemaAttributeType::Double
42     Возвращает ESchemaServiceAttributeSupportedTypeFlags::Double
43   Ветка ESchemaAttributeType::String
44     Возвращает ESchemaServiceAttributeSupportedTypeFlags::String
45   Ветка default
46     Вызывает checkNoEntry()
48   Ветка ESchemaAttributeType::None
49     Возвращает ESchemaServiceAttributeSupportedTypeFlags::None
```

<a id="sym-546594"></a>

## UE::Online::__anonf619b58b0111::TranslateAttributeFlags

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 53 · function

```
ESchemaServiceAttributeFlags UE::Online::__anonf619b58b0111::TranslateAttributeFlags(ESchemaAttributeFlags InFlags)
```

AST · строки 53–60

```
55 Объявляет — ESchemaServiceAttributeFlags OutFlags = ESchemaServiceAttributeFlags::None;
56 Обновляет OutFlags операцией |= с EnumHasAnyFlags(InFlags, ESchemaAttributeFlags::Public) ? ESchemaServiceAttributeFlags::Public : ESchemaServiceAttributeFlags::None
57 Обновляет OutFlags операцией |= с EnumHasAnyFlags(InFlags, ESchemaAttributeFlags::Private) ? ESchemaServiceAttributeFlags::Private : ESchemaServiceAttributeFlags::None
58 Обновляет OutFlags операцией |= с EnumHasAnyFlags(InFlags, ESchemaAttributeFlags::Searchable) ? ESchemaServiceAttributeFlags::Searchable : ESchemaServiceAttributeFlags::None
59 Возвращает OutFlags
```

<a id="sym-546595"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 62 · function

```
void UE::Online::__anonf619b58b0111::LogSchemaDefinition(const FSchemaDefinition & Definition)
```

AST с фрагментами · строки 62–112

```
64 Если (UE_LOG_ACTIVE(LogOnlineSchema, Verbose))
66   Объявляет — auto GetParentString = [](const FSchemaDefinition& Definition) -> FString { TArray<FString> ParentNames; Algo::Transform(Definition.ParentSchemaIds, ParentNames, [](const FSchemaId& ParentSchemaId){ return ParentSchemaId.ToString(); }); return FString::Join(ParentNames, TEXT(",")); };
72   Объявляет — auto GetCategoryString = [](const FSchemaDefinition& Definition) -> FString { TArray<FString> CategoryNames; Algo::Transform(Definition.Categories, CategoryNames, [](const TPair<FSchemaCategoryId, FSchemaCategoryDefinition>& CategoryPair){ return CategoryPair.Key.ToString(); }); return FString::Join(CategoryNames, TEXT(",")); };
78   Объявляет — auto GetFlagsString = [](ESchemaAttributeFlags Flags) -> FString { return FString::JoinBy(MakeFlagsRange(Flags), TEXT("|"), [](ESchemaAttributeFlags Flag){ return LexToString(Flag); }); };
82   Объявляет — const FString SchemaName = Definition.Id.ToString();
83   Объявляет — const FString ParentSchema = GetParentString(Definition);
84   Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition] SchemaName: [%ls]", *SchemaName)
85   Вызывает UE_LOG(LogOnlineSchema, Verbose, TEXT("[SchemaDefinition][%s] CompatabilityId: [0x%08" INT64_X_FMT "]"), *SchemaName, Definition.CompatibilityId)
86   Если (!ParentSchema.IsEmpty())
88     Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition][%ls] Parent: [%ls]", *SchemaName, *ParentSchema)
90   Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition][%ls] Categories: [%ls]", *SchemaName, *GetCategoryString(Definition))
91   Перебор — for (const TPair<FSchemaCategoryId, FSchemaCategoryDefinition>& CategoryPair : Definition.Categories)
93     Объявляет — const FSchemaCategoryDefinition& Category = CategoryPair.Value;
94     Объявляет — const FString CategoryName = Category.Id.ToString();
95     Если (Category.SchemaCompatibilityAttributeId != FSchemaId())
97       Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition][%ls][%ls] SchemaCompatibilityAttributeId: [%ls]", *SchemaName, *CategoryName, *Category.SchemaCompatibilityAttributeId.ToString())
99     Если (Category.SchemaCompatibilityServiceAttributeId != FSchemaId())
101       Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition][%ls][%ls] SchemaCompatibilityServiceAttributeId: [%ls]", *SchemaName, *CategoryName, *Category.SchemaCompatibilityServiceAttributeId.ToString())
104     Перебор — for (const TPair<FSchemaAttributeId, FSchemaAttributeDefinition>& AttributeDefinitionPair : Category.SchemaAttributeDefinitions)
106       Объявляет — const FSchemaAttributeDefinition& AttributeDefinition = AttributeDefinitionPair.Value;
107       Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[SchemaDefinition][%ls][%ls][%ls] Type: [%ls], Flags: [%ls], MaxSize: [%d], ServiceAttributeId: [%ls]", *SchemaName, *CategoryName, *AttributeDefinition.Id.ToString(), LexToString(AttributeDefinition.Type), *GetFlagsString(AttributeDefinition.Flags), AttributeDefinition.MaxSize, *AttributeDefinition.ServiceAttributeId.ToString())
```

<a id="sym-546596"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0302

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 66 · function

```
FString UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0302(const FSchemaDefinition& Definition)
```

Лямбда AST · строки 66–70

```
66 Захват лямбды — []
67 Объявляет — TArray<FString> ParentNames;
68 Вызывает Algo::Transform(Definition.ParentSchemaIds, ParentNames, [](const FSchemaId& ParentSchemaId){ return ParentSchemaId.ToString(); })
69 Возвращает FString::Join(ParentNames, TEXT(","))
```

<a id="sym-546597"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0302::__anonf619b58b0402

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 68 · function

```
UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0302::__anonf619b58b0402(const FSchemaId& ParentSchemaId)
```

Лямбда AST · строки 68–68

```
68 Захват лямбды — []
68 Возвращает ParentSchemaId.ToString()
```

<a id="sym-546598"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0502

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 72 · function

```
FString UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0502(const FSchemaDefinition& Definition)
```

Лямбда AST · строки 72–76

```
72 Захват лямбды — []
73 Объявляет — TArray<FString> CategoryNames;
74 Вызывает Algo::Transform(Definition.Categories, CategoryNames, [](const TPair<FSchemaCategoryId, FSchemaCategoryDefinition>& CategoryPair){ return CategoryPair.Key.ToString(); })
75 Возвращает FString::Join(CategoryNames, TEXT(","))
```

<a id="sym-546599"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0502::__anonf619b58b0602

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 74 · function

```
UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0502::__anonf619b58b0602(const TPair<FSchemaCategoryId, FSchemaCategoryDefinition>& CategoryPair)
```

Лямбда AST · строки 74–74

```
74 Захват лямбды — []
74 Возвращает CategoryPair.Key.ToString()
```

<a id="sym-546600"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0702

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 78 · function

```
FString UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0702(ESchemaAttributeFlags Flags)
```

Лямбда AST · строки 78–80

```
78 Захват лямбды — []
79 Возвращает FString::JoinBy(MakeFlagsRange(Flags), TEXT("|"), [](ESchemaAttributeFlags Flag){ return LexToString(Flag); })
```

<a id="sym-546601"></a>

## UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0702::__anonf619b58b0802

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 79 · function

```
UE::Online::__anonf619b58b0111::LogSchemaDefinition::__anonf619b58b0702::__anonf619b58b0802(ESchemaAttributeFlags Flag)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает LexToString(Flag)
```

<a id="sym-546602"></a>

## UE::Online::FSchemaRegistry::ParseConfig

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 116 · function

```
bool UE::Online::FSchemaRegistry::ParseConfig(const FSchemaRegistryDescriptorConfig & Config)
```

AST с фрагментами · строки 116–837

```
118 Объявляет — bool ParsedSuccessfully = true;
121 Объявляет — TMap<FSchemaServiceAttributeId, const FSchemaServiceAttributeDescriptor*> KnownSchemaServiceAttributeDescriptors;
122 Перебор — for (const FSchemaServiceAttributeDescriptor& SchemaServiceAttributeDescriptor : Config.ServiceAttributeDescriptors)
125   Если (KnownSchemaServiceAttributeDescriptors.Contains(SchemaServiceAttributeDescriptor.Id))
127     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema service attribute descriptor found: [%ls]", *SchemaServiceAttributeDescriptor.Id.ToString())
128     Записывает в ParsedSuccessfully значение false
129     Переходит к следующей итерации — continue;
132   Вызывает KnownSchemaServiceAttributeDescriptors.Add(SchemaServiceAttributeDescriptor.Id, &SchemaServiceAttributeDescriptor)
136 Объявляет — TMap<FSchemaId, const FSchemaServiceDescriptor*> KnownSchemaServiceDescriptors;
137 Перебор — for (const FSchemaServiceDescriptor& SchemaServiceDescriptor : Config.ServiceDescriptors)
140   Если (KnownSchemaServiceDescriptors.Contains(SchemaServiceDescriptor.Id))
142     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema service descriptor found: [%ls]", *SchemaServiceDescriptor.Id.ToString())
143     Записывает в ParsedSuccessfully значение false
144     Переходит к следующей итерации — continue;
148   Объявляет — TSet<FSchemaServiceAttributeId> SeenAttributes;
149   Перебор — for (const FSchemaServiceAttributeId& SchemaServiceAttributeId : SchemaServiceDescriptor.AttributeIds)
152     Если (SeenAttributes.Contains(SchemaServiceAttributeId))
154       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema service attribute %ls.%ls: Attribute id has already been used.", *SchemaServiceDescriptor.Id.ToString(), *SchemaServiceAttributeId.ToString())
157       Записывает в ParsedSuccessfully значение false
158       Переходит к следующей итерации — continue;
160     Вызывает SeenAttributes.Add(SchemaServiceAttributeId)
162     Объявляет — const FSchemaServiceAttributeDescriptor** SchemaServiceAttributeDescriptorPtr = KnownSchemaServiceAttributeDescriptors.Find(SchemaServiceAttributeId);
163     Если (!SchemaServiceAttributeDescriptorPtr)
165       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema service attribute %ls.%ls: Attribute does not exist.", *SchemaServiceDescriptor.Id.ToString(), *SchemaServiceAttributeId.ToString())
168       Записывает в ParsedSuccessfully значение false
169       Переходит к следующей итерации — continue;
171     Объявляет — const FSchemaServiceAttributeDescriptor& SchemaServiceAttributeDescriptor = **SchemaServiceAttributeDescriptorPtr;
172     Объявляет — const ESchemaServiceAttributeSupportedTypeFlags SupportedTypes = BuildFlagsFromArray(SchemaServiceAttributeDescriptor.SupportedTypes);
175     Если (SupportedTypes == ESchemaServiceAttributeSupportedTypeFlags::None)
177       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema service attribute %ls.%ls: A valid supported type must be selected.", *SchemaServiceDescriptor.Id.ToString(), *SchemaServiceAttributeDescriptor.Id.ToString())
180       Записывает в ParsedSuccessfully значение false
184     Если (EnumHasAnyFlags(SupportedTypes, ESchemaServiceAttributeSupportedTypeFlags::String) && SchemaServiceAttributeDescriptor.MaxSize <= 0)
186       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema service attribute %ls.%ls: A valid max size must be set for variable length data.", *SchemaServiceDescriptor.Id.ToString(), *SchemaServiceAttributeDescriptor.Id.ToString())
189       Записывает в ParsedSuccessfully значение false
193     Объявляет — const ESchemaServiceAttributeFlags ServiceAttributeFlags = BuildFlagsFromArray(SchemaServiceAttributeDescriptor.Flags);
194     Если (!EnumHasAnyFlags(ServiceAttributeFlags, ESchemaServiceAttributeFlags::Public | ESchemaServiceAttributeFlags::Private))
196       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema service attribute %ls.%ls: Either Public or Private visibility must be set.", *SchemaServiceDescriptor.Id.ToString(), *SchemaServiceAttributeDescriptor.Id.ToString())
199       Записывает в ParsedSuccessfully значение false
203   Вызывает KnownSchemaServiceDescriptors.Add(SchemaServiceDescriptor.Id, &SchemaServiceDescriptor)
207 Объявляет — TMap<FSchemaCategoryId, const FSchemaCategoryDescriptor*> KnownSchemaCategoryDescriptors;
208 Перебор — for (const FSchemaCategoryDescriptor& SchemaCategoryDescriptor : Config.SchemaCategoryDescriptors)
211   Если (KnownSchemaCategoryDescriptors.Contains(SchemaCategoryDescriptor.Id))
213     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema category descriptor found: %ls", *SchemaCategoryDescriptor.Id.ToString())
214     Записывает в ParsedSuccessfully значение false
215     Переходит к следующей итерации — continue;
217   Вызывает KnownSchemaCategoryDescriptors.Add(SchemaCategoryDescriptor.Id, &SchemaCategoryDescriptor)
220   Если (SchemaCategoryDescriptor.ServiceDescriptorId != FSchemaServiceDescriptorId() && !KnownSchemaServiceDescriptors.Contains(SchemaCategoryDescriptor.ServiceDescriptorId))
223     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema category %ls: Service descriptor id %ls not found.", *SchemaCategoryDescriptor.Id.ToString(), *SchemaCategoryDescriptor.ServiceDescriptorId.ToString())
226     Записывает в ParsedSuccessfully значение false
231 Объявляет — TMap<FSchemaId, const FSchemaDescriptor*> KnownSchemaDescriptors;
232 Перебор — for (const FSchemaDescriptor& SchemaDescriptor : Config.SchemaDescriptors)
235   Если (KnownSchemaDescriptors.Contains(SchemaDescriptor.Id))
237     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema descriptor found: %ls", *SchemaDescriptor.Id.ToString())
238     Записывает в ParsedSuccessfully значение false
239     Переходит к следующей итерации — continue;
241   Вызывает KnownSchemaDescriptors.Add(SchemaDescriptor.Id, &SchemaDescriptor)
244   Если (SchemaDescriptor.ParentId == FSchemaId() && SchemaDescriptor.CategoryIds.IsEmpty())
247     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema %ls: Base schema must define at least one category.", *SchemaDescriptor.Id.ToString())
249     Записывает в ParsedSuccessfully значение false
253   Если (SchemaDescriptor.ParentId != FSchemaId() && !SchemaDescriptor.CategoryIds.IsEmpty())
256     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema %ls: Child schema cannot define categories.", *SchemaDescriptor.Id.ToString())
258     Записывает в ParsedSuccessfully значение false
261   Объявляет — TSet<FSchemaCategoryId> SeenCategoryIds;
262   Перебор — for (const FSchemaCategoryId& CategoryId : SchemaDescriptor.CategoryIds)
264     Если (SeenCategoryIds.Contains(CategoryId))
266       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema category %ls.%ls: Category id has already been used.", *SchemaDescriptor.Id.ToString(), *CategoryId.ToString())
269       Записывает в ParsedSuccessfully значение false
270       Переходит к следующей итерации — continue;
272     Вызывает SeenCategoryIds.Emplace(CategoryId)
274     Если (!KnownSchemaCategoryDescriptors.Contains(CategoryId))
276       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema category %ls.%ls: Category does not exist.", *SchemaDescriptor.Id.ToString(), *CategoryId.ToString())
279       Записывает в ParsedSuccessfully значение false
285 Объявляет — TMap<FSchemaAttributeId, const FSchemaAttributeDescriptor*> KnownSchemaAttributeDescriptors;
286 Перебор — for (const FSchemaAttributeDescriptor& SchemaAttributeDescriptor : Config.SchemaAttributeDescriptors)
289   Если (KnownSchemaAttributeDescriptors.Contains(SchemaAttributeDescriptor.Id))
291     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema attribute descriptor found: %ls", *SchemaAttributeDescriptor.Id.ToString())
292     Записывает в ParsedSuccessfully значение false
293     Переходит к следующей итерации — continue;
295   Вызывает KnownSchemaAttributeDescriptors.Emplace(SchemaAttributeDescriptor.Id, &SchemaAttributeDescriptor)
298   Если (SchemaAttributeDescriptor.Type == ESchemaAttributeType::None)
300     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: A valid type must be set.", *SchemaAttributeDescriptor.Id.ToString())
302     Записывает в ParsedSuccessfully значение false
306   Если (SchemaAttributeDescriptor.Type == ESchemaAttributeType::String && SchemaAttributeDescriptor.MaxSize <= 0)
308     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: A valid max size must be set for variable length data.", *SchemaAttributeDescriptor.Id.ToString())
310     Записывает в ParsedSuccessfully значение false
314   Если (SchemaAttributeDescriptor.UpdateGroupId < 0)
316     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: UpdateGroupId must be set to either 0 or a positive integer value.", *SchemaAttributeDescriptor.Id.ToString())
318     Записывает в ParsedSuccessfully значение false
321   Объявляет — const ESchemaAttributeFlags AttributeFlags = BuildFlagsFromArray(SchemaAttributeDescriptor.Flags);
323   Если (EnumHasAllFlags(AttributeFlags, ESchemaAttributeFlags::SchemaCompatibilityId))
325     Если (SchemaAttributeDescriptor.Type != ESchemaAttributeType::Int64)
327       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: SchemaCompatibilityId field may only be set to Int64.", *SchemaAttributeDescriptor.Id.ToString())
329       Записывает в ParsedSuccessfully значение false
332     Если (EnumHasAnyFlags(AttributeFlags, ESchemaAttributeFlags::Private))
334       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: SchemaCompatibilityId attribute may not be private.", *SchemaAttributeDescriptor.Id.ToString())
336       Записывает в ParsedSuccessfully значение false
341   Если (EnumHasAllFlags(AttributeFlags, ESchemaAttributeFlags::Public | ESchemaAttributeFlags::Private))
343     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: Public and Private visibility are mutually exclusive.", *SchemaAttributeDescriptor.Id.ToString())
345     Записывает в ParsedSuccessfully значение false
347   Если (!EnumHasAnyFlags(AttributeFlags, ESchemaAttributeFlags::Public | ESchemaAttributeFlags::Private))
349     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: Either Public or Private visibility must be set.", *SchemaAttributeDescriptor.Id.ToString())
351     Записывает в ParsedSuccessfully значение false
353   Если (EnumHasAllFlags(AttributeFlags, ESchemaAttributeFlags::Searchable | ESchemaAttributeFlags::Private))
355     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls: Searchable attributes may not be private.", *SchemaAttributeDescriptor.Id.ToString())
357     Записывает в ParsedSuccessfully значение false
362 Операция — using FCategoryToAttributesMap = TMap<FSchemaCategoryId, TArray<FSchemaAttributeId>>;
363 Операция — using FSchemaToCategoryAttributesMap = TMap<FSchemaId, FCategoryToAttributesMap>;
364 Объявляет — FSchemaToCategoryAttributesMap KnownSchemaCategoryAttributes;
365 Перебор — for (const FSchemaCategoryAttributesDescriptor& SchemaCategoryAttributesDescriptor : Config.SchemaCategoryAttributeDescriptors)
368   Объявляет — FCategoryToAttributesMap* FoundSchema = KnownSchemaCategoryAttributes.Find(SchemaCategoryAttributesDescriptor.SchemaId);
369   Если (FoundSchema && FoundSchema->Contains(SchemaCategoryAttributesDescriptor.CategoryId))
371     Вызывает UE_LOGF(LogOnlineSchema, Error, "Duplicate schema additional category attributes descriptor found: %ls.%ls", *SchemaCategoryAttributesDescriptor.SchemaId.ToString(), *SchemaCategoryAttributesDescriptor.CategoryId.ToString())
374     Записывает в ParsedSuccessfully значение false
375     Переходит к следующей итерации — continue;
379   Если (!KnownSchemaDescriptors.Contains(SchemaCategoryAttributesDescriptor.SchemaId))
381     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid additional category attributes %ls.%ls: Schema does not exist", *SchemaCategoryAttributesDescriptor.SchemaId.ToString(), *SchemaCategoryAttributesDescriptor.CategoryId.ToString())
384     Записывает в ParsedSuccessfully значение false
385     Переходит к следующей итерации — continue;
389   Если (!KnownSchemaCategoryDescriptors.Contains(SchemaCategoryAttributesDescriptor.CategoryId))
391     Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid additional category attributes %ls.%ls: Category does not exist", *SchemaCategoryAttributesDescriptor.SchemaId.ToString(), *SchemaCategoryAttributesDescriptor.CategoryId.ToString())
394     Записывает в ParsedSuccessfully значение false
395     Переходит к следующей итерации — continue;
398   Объявляет — bool bAttributesParsedSuccessfully = true;
399   Объявляет — TSet<FSchemaAttributeId> SeenAttributeIds;
400   Перебор — for (const FSchemaAttributeId& AttributeId : SchemaCategoryAttributesDescriptor.AttributeIds)
402     Если (SeenAttributeIds.Contains(AttributeId))
404       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid category attributes %ls.%ls: Attribute %ls duplicated", *SchemaCategoryAttributesDescriptor.SchemaId.ToString(), *SchemaCategoryAttributesDescriptor.CategoryId.ToString(), *AttributeId.ToString())
408       Записывает в bAttributesParsedSuccessfully значение false
409       Переходит к следующей итерации — continue;
411     Вызывает SeenAttributeIds.Emplace(AttributeId)
413     Если (!KnownSchemaAttributeDescriptors.Contains(AttributeId))
415       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid category attributes %ls.%ls: Attribute %ls does not exist", *SchemaCategoryAttributesDescriptor.SchemaId.ToString(), *SchemaCategoryAttributesDescriptor.CategoryId.ToString(), *AttributeId.ToString())
419       Записывает в bAttributesParsedSuccessfully значение false
420       Переходит к следующей итерации — continue;
423   Если (!bAttributesParsedSuccessfully)
425     Записывает в ParsedSuccessfully значение false
426     Переходит к следующей итерации — continue;
429   Если (!FoundSchema)
431     Записывает в FoundSchema значение &KnownSchemaCategoryAttributes.Emplace(SchemaCategoryAttributesDescriptor.SchemaId)
433   Вызывает FoundSchema->Emplace(SchemaCategoryAttributesDescriptor.CategoryId, SchemaCategoryAttributesDescriptor.AttributeIds)
437 Перебор — for (const TPair<FSchemaId, const FSchemaDescriptor*>& SchemaDescriptorPair : KnownSchemaDescriptors)
439   Объявляет — const FSchemaDescriptor& SchemaDescriptorToVerify = *SchemaDescriptorPair.Value;
442   Объявляет — TArray<FSchemaId> SchemaHierarchy;
445   Объявляет — const FSchemaDescriptor* TestSchemaDescriptor = &SchemaDescriptorToVerify;
446   Цикл с условием — while (TestSchemaDescriptor)
449     Если (SchemaHierarchy.Contains(TestSchemaDescriptor->Id))
451       Вызывает UE_LOGF(LogOnlineSchema, Error, "Circular parent dependency found in schema: %ls", *SchemaDescriptorToVerify.Id.ToString())
452       Записывает в ParsedSuccessfully значение false
453       Выходит из ближайшего цикла или switch — break;
455     Вызывает SchemaHierarchy.Push(TestSchemaDescriptor->Id)
457     Если (TestSchemaDescriptor->ParentId != FSchemaId())
460       Если (const FSchemaDescriptor** ParentDescriptor = KnownSchemaDescriptors.Find(TestSchemaDescriptor->ParentId))
462         Записывает в TestSchemaDescriptor значение *ParentDescriptor
464       Иначе
466         Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema %ls: Parent schema %ls does not exist.", *SchemaDescriptorToVerify.Id.ToString(), *TestSchemaDescriptor->ParentId.ToString())
469         Записывает в ParsedSuccessfully значение false
470         Выходит из ближайшего цикла или switch — break;
473     Иначе
475       Записывает в TestSchemaDescriptor значение nullptr
480   Вызывает Algo::Reverse(SchemaHierarchy)
481   Вызывает check(SchemaHierarchy.Num() > 0)
482   Объявляет — const FSchemaId RootSchemaId = SchemaHierarchy[0];
483   Объявляет — const FSchemaDescriptor& RootSchemaDescriptor = *KnownSchemaDescriptors.FindChecked(RootSchemaId);
486   Объявляет — TSet<FSchemaServiceDescriptorId> SeenSchemaServiceDescriptorIds;
487   Перебор — for (const FSchemaCategoryId& SchemaCategoryId : RootSchemaDescriptor.CategoryIds)
489     Объявляет — const FSchemaCategoryDescriptor** SchemaCategoryDescriptorPtr = KnownSchemaCategoryDescriptors.Find(SchemaCategoryId);
490     Если (!SchemaCategoryDescriptorPtr)
493       Переходит к следующей итерации — continue;
495     Объявляет — const FSchemaCategoryDescriptor& SchemaCategoryDescriptor = **SchemaCategoryDescriptorPtr;
498     Если (SchemaCategoryDescriptor.ServiceDescriptorId != FSchemaServiceDescriptorId())
501       Если (SeenSchemaServiceDescriptorIds.Find(SchemaCategoryDescriptor.ServiceDescriptorId) != nullptr)
503         Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema category %ls.%ls: Service descriptor id %ls has already been used by another category.", *SchemaDescriptorToVerify.Id.ToString(), *SchemaCategoryDescriptor.Id.ToString(), *SchemaCategoryDescriptor.ServiceDescriptorId.ToString())
507         Записывает в ParsedSuccessfully значение false
510       Вызывает SeenSchemaServiceDescriptorIds.Add(SchemaCategoryDescriptor.ServiceDescriptorId)
514     Объявляет — TSet<FSchemaServiceAttributeId> SeenAttributes;
515     Объявляет — FSchemaAttributeId SeenSchemaCompatibilityAttributeId;
516     Объявляет — TSet<FSchemaAttributeId> SchemaCategoryAttributeIds;
518     Перебор — for (const FSchemaId SchemaHierarchyLayerId : SchemaHierarchy)
520       Объявляет — const FCategoryToAttributesMap* FoundSchemaCategories = KnownSchemaCategoryAttributes.Find(SchemaHierarchyLayerId);
521       Объявляет — const TArray<FSchemaAttributeId>* FoundCategoryAttributes = FoundSchemaCategories ? FoundSchemaCategories->Find(SchemaCategoryId) : nullptr;
522       Если (!FoundCategoryAttributes)
525         Переходит к следующей итерации — continue;
528       Перебор — for (const FSchemaAttributeId& SchemaAttributeId : *FoundCategoryAttributes)
531         Если (SeenAttributes.Find(SchemaAttributeId))
533           Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls.%ls.%ls: Attribute id has already been used.", *SchemaDescriptorToVerify.Id.ToString(), *SchemaCategoryDescriptor.Id.ToString(), *SchemaAttributeId.ToString())
537           Записывает в ParsedSuccessfully значение false
538           Переходит к следующей итерации — continue;
540         Вызывает SeenAttributes.Add(SchemaAttributeId)
542         Объявляет — const FSchemaAttributeDescriptor** SchemaAttributeDescriptorPtr = KnownSchemaAttributeDescriptors.Find(SchemaAttributeId);
543         Если (!SchemaAttributeDescriptorPtr)
546           Переходит к следующей итерации — continue;
548         Объявляет — const FSchemaAttributeDescriptor& SchemaAttributeDescriptor = **SchemaAttributeDescriptorPtr;
549         Объявляет — const ESchemaAttributeFlags AttributeFlags = BuildFlagsFromArray(SchemaAttributeDescriptor.Flags);
552         Если (EnumHasAllFlags(AttributeFlags, ESchemaAttributeFlags::Searchable) && SchemaHierarchyLayerId != RootSchemaId)
554           Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls.%ls.%ls: Searchable fields may only exist in the base schema.", *SchemaDescriptorToVerify.Id.ToString(), *SchemaCategoryDescriptor.Id.ToString(), *SchemaAttributeDescriptor.Id.ToString())
558           Записывает в ParsedSuccessfully значение false
562         Если (EnumHasAllFlags(AttributeFlags, ESchemaAttributeFlags::SchemaCompatibilityId))
564           Если (SchemaHierarchyLayerId != RootSchemaId)
566             Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls.%ls.%ls: SchemaCompatibilityId field may only exist in the base schema.", *SchemaDescriptorToVerify.Id.ToString(), *SchemaCategoryDescriptor.Id.ToString(), *SchemaAttributeDescriptor.Id.ToString())
570             Записывает в ParsedSuccessfully значение false
573           Если (SeenSchemaCompatibilityAttributeId != FSchemaId())
575             Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema attribute %ls.%ls.%ls: SchemaCompatibilityId field has already been used by attribute %ls.", *SchemaDescriptorToVerify.Id.ToString(), *SchemaCategoryDescriptor.Id.ToString(), *SchemaAttributeDescriptor.Id.ToString(), *SeenSchemaCompatibilityAttributeId.ToString())
580             Записывает в ParsedSuccessfully значение false
582           Иначе
584             Записывает в SeenSchemaCompatibilityAttributeId значение SchemaAttributeDescriptor.Id
593 Объявляет — TMap<FSchemaId, TSharedRef<const FSchemaDefinition>> ParsedSchemaDefinitions;
594 Объявляет — TMap<int64, TSharedRef<const FSchemaDefinition>> ParsedSchemaDefinitionsByCompatibilityId;
595 Если (ParsedSuccessfully)
598   Объявляет — TSet<uint32> SeenSchemaCrcs;
599   Перебор — for (const TPair<FSchemaId, const FSchemaDescriptor*>& SchemaDescriptorPair : KnownSchemaDescriptors)
601     Объявляет — uint32 SchemaDataCrc = 0;
602     Объявляет — const FSchemaDescriptor& SchemaDescriptor = *SchemaDescriptorPair.Get<1>();
604     Объявляет — TSharedRef<FSchemaDefinition> SchemaDefinition = MakeShared<FSchemaDefinition>();
605     Вызывает ParsedSchemaDefinitions.Add(SchemaDescriptor.Id, SchemaDefinition)
606     Записывает в SchemaDefinition->Id значение SchemaDescriptor.Id
609     Объявляет — TArray<FSchemaId> SchemaHierarchy;
610     Вызывает SchemaHierarchy.Emplace(SchemaDefinition->Id)
611     Цикл — for (const FSchemaDescriptor** IterSchemaDescriptor = KnownSchemaDescriptors.Find(SchemaDescriptor.ParentId); IterSchemaDescriptor != nullptr; IterSchemaDescriptor = KnownSchemaDescriptors.Find((*IterSchemaDescriptor)->ParentId))
615       Объявляет — const FSchemaId& IterSchemaId = (*IterSchemaDescriptor)->Id;
616       Вызывает SchemaHierarchy.Emplace(IterSchemaId)
619       Вызывает SchemaDefinition->ParentSchemaIds.Add(IterSchemaId)
620       Записывает в SchemaDataCrc значение SchemaNameCrc32(IterSchemaId, SchemaDataCrc)
622     Вызывает Algo::Reverse(SchemaHierarchy)
623     Вызывает check(SchemaHierarchy.Num() > 0)
624     Объявляет — const FSchemaId RootSchemaId = SchemaHierarchy[0];
625     Объявляет — const FSchemaDescriptor& RootSchemaDescriptor = *KnownSchemaDescriptors.FindChecked(RootSchemaId);
628     Перебор — for (const FSchemaCategoryId& CategoryId : RootSchemaDescriptor.CategoryIds)
630       Объявляет — FSchemaCategoryDefinition& SchemaCategoryDefinition = SchemaDefinition->Categories.Emplace(CategoryId);
631       Записывает в SchemaCategoryDefinition.Id значение CategoryId
633       Записывает в SchemaDataCrc значение SchemaNameCrc32(CategoryId, SchemaDataCrc)
637     Перебор — for (const FSchemaId& SchemaHierarchyLayerId : SchemaHierarchy)
639       Объявляет — const FSchemaDescriptor& CurrentSchemaDescriptor = *KnownSchemaDescriptors.FindChecked(SchemaHierarchyLayerId);
642       Перебор — for (const FSchemaCategoryId& CurrentSchemaCategoryId : RootSchemaDescriptor.CategoryIds)
644         Если (const FCategoryToAttributesMap* FoundSchemaCategoryAttributes = KnownSchemaCategoryAttributes.Find(CurrentSchemaDescriptor.Id))
646           Если (const TArray<FSchemaAttributeId>* FoundCategoryAttributeIds = FoundSchemaCategoryAttributes->Find(CurrentSchemaCategoryId))
648             Объявляет — const FSchemaCategoryDescriptor& CurrentSchemaCategoryDescriptor = *KnownSchemaCategoryDescriptors.FindChecked(CurrentSchemaCategoryId);
649             Объявляет — FSchemaCategoryDefinition& SchemaCategoryDefinition = SchemaDefinition->Categories.FindChecked(CurrentSchemaCategoryDescriptor.Id);
651             Перебор — for (const FSchemaAttributeId& CurrentSchemaAttributeId : *FoundCategoryAttributeIds)
653               Вызывает check(!SchemaCategoryDefinition.SchemaAttributeDefinitions.Contains(CurrentSchemaAttributeId))
655               Объявляет — const FSchemaAttributeDescriptor& CurrentSchemaAttributeDescriptor = *KnownSchemaAttributeDescriptors.FindChecked(CurrentSchemaAttributeId);
657               Объявляет — FSchemaAttributeDefinition& AttributeDefinition = SchemaCategoryDefinition.SchemaAttributeDefinitions.Emplace(CurrentSchemaAttributeDescriptor.Id);
658               Записывает в AttributeDefinition.Id значение CurrentSchemaAttributeDescriptor.Id
659               Записывает в AttributeDefinition.Flags значение BuildFlagsFromArray(CurrentSchemaAttributeDescriptor.Flags)
660               Записывает в AttributeDefinition.Type значение CurrentSchemaAttributeDescriptor.Type
661               Записывает в AttributeDefinition.MaxSize значение CurrentSchemaAttributeDescriptor.MaxSize
663               Если (EnumHasAnyFlags(AttributeDefinition.Flags, ESchemaAttributeFlags::SchemaCompatibilityId))
665                 Записывает в SchemaCategoryDefinition.SchemaCompatibilityAttributeId значение AttributeDefinition.Id
668               Записывает в SchemaDataCrc значение SchemaNameCrc32(AttributeDefinition.Id, SchemaDataCrc)
669               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(AttributeDefinition.Flags, SchemaDataCrc)
670               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(AttributeDefinition.Type, SchemaDataCrc)
671               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(AttributeDefinition.MaxSize, SchemaDataCrc)
679     Перебор — for (const FSchemaCategoryId& CategoryId : RootSchemaDescriptor.CategoryIds)
681       Объявляет — FSchemaCategoryDefinition& SchemaCategoryDefinition = SchemaDefinition->Categories.FindChecked(CategoryId);
683       Объявляет — const FSchemaCategoryDescriptor& SchemaCategoryDescriptor = *KnownSchemaCategoryDescriptors.FindChecked(CategoryId);
684       Если (SchemaCategoryDescriptor.ServiceDescriptorId != FSchemaServiceDescriptorId())
686         Объявляет — const FSchemaServiceDescriptor& SchemaServiceDescriptor = *KnownSchemaServiceDescriptors.FindChecked(SchemaCategoryDescriptor.ServiceDescriptorId);
692         Объявляет — TMap<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags> PublicAttributes;
693         Объявляет — TMap<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags> PrivateAttributes;
694         Объявляет — TMap<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags> SearchableAttributes;
697         Перебор — for (const FSchemaServiceAttributeId& SchemaServiceAttributeId : SchemaServiceDescriptor.AttributeIds)
699           Объявляет — const FSchemaServiceAttributeDescriptor& SchemaServiceAttributeDescriptor = *KnownSchemaServiceAttributeDescriptors.FindChecked(SchemaServiceAttributeId);
700           Объявляет — const ESchemaServiceAttributeSupportedTypeFlags SupportedTypes = BuildFlagsFromArray(SchemaServiceAttributeDescriptor.SupportedTypes);
701           Объявляет — const ESchemaServiceAttributeFlags ServiceAttributeFlags = BuildFlagsFromArray(SchemaServiceAttributeDescriptor.Flags);
702           Если (EnumHasAnyFlags(ServiceAttributeFlags, ESchemaServiceAttributeFlags::Public))
704             Вызывает PublicAttributes.Add(&SchemaServiceAttributeDescriptor, SupportedTypes)
706           Если (EnumHasAnyFlags(ServiceAttributeFlags, ESchemaServiceAttributeFlags::Private))
708             Вызывает PrivateAttributes.Add(&SchemaServiceAttributeDescriptor, SupportedTypes)
710           Если (EnumHasAnyFlags(ServiceAttributeFlags, ESchemaServiceAttributeFlags::Searchable))
712             Вызывает SearchableAttributes.Add(&SchemaServiceAttributeDescriptor, SupportedTypes)
717         Перебор — for (const FSchemaId& SchemaHierarchyLayerId : SchemaHierarchy)
719           Объявляет — const FCategoryToAttributesMap* FoundSchemaCategoryAttributes = KnownSchemaCategoryAttributes.Find(SchemaHierarchyLayerId);
720           Объявляет — const TArray<FSchemaAttributeId>* FoundCategoryAttributeIds = FoundSchemaCategoryAttributes ? FoundSchemaCategoryAttributes->Find(CategoryId) : nullptr;
721           Если (!FoundCategoryAttributeIds)
723             Переходит к следующей итерации — continue;
726           Перебор — for (const FSchemaAttributeId& SchemaAttributeId : *FoundCategoryAttributeIds)
728             Объявляет — FSchemaAttributeDefinition& SchemaAttributeDefinition = SchemaCategoryDefinition.SchemaAttributeDefinitions.FindChecked(SchemaAttributeId);
731             Объявляет — TMap<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags>* Bucket = nullptr;
732             Если (EnumHasAnyFlags(SchemaAttributeDefinition.Flags, ESchemaAttributeFlags::Public))
734               Записывает в Bucket значение EnumHasAnyFlags(SchemaAttributeDefinition.Flags, ESchemaAttributeFlags::Searchable) ? &SearchableAttributes : &PublicAttributes
736             Иначе
738               Записывает в Bucket значение &PrivateAttributes
741             Объявляет — const TPair<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags>* SchemaServiceAttributeDescriptorPair = Algo::FindByPredicate(*Bucket, [SchemaAttributeDefinition](const TPair<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags>& ServiceAttributePair) { const FSchemaServiceAttributeDescriptor* SchemaServiceAttributeDescriptor = ServiceAttributePair.Get<0>(); const ESchemaServiceAttributeSupportedTypeFlags SchemaServiceAttributeSupportedTypeFlags = ServiceAttributePair.Get<1>(); return EnumHasAnyFlags(SchemaServiceAttributeSupportedTypeFlags, TranslateAttributeType(SchemaAttributeDefinition.Type)) && SchemaAttributeDefinition.MaxSize <= SchemaServiceAttributeDescriptor->MaxSize; });
749             Объявляет — const FSchemaServiceAttributeDescriptor* FoundServiceAttributeDescriptor = SchemaServiceAttributeDescriptorPair ? SchemaServiceAttributeDescriptorPair->Get<0>() : nullptr;
751             Если (FoundServiceAttributeDescriptor)
758               Вызывает PublicAttributes.RemoveStable(FoundServiceAttributeDescriptor)
759               Вызывает PrivateAttributes.RemoveStable(FoundServiceAttributeDescriptor)
760               Вызывает SearchableAttributes.RemoveStable(FoundServiceAttributeDescriptor)
763               Объявляет — FSchemaServiceAttributeDefinition& SchemaServiceAttributeDefinition = SchemaCategoryDefinition.ServiceAttributeDefinitions.Add(FoundServiceAttributeDescriptor->Id);
764               Записывает в SchemaServiceAttributeDefinition.Id значение FoundServiceAttributeDescriptor->Id
765               Записывает в SchemaServiceAttributeDefinition.Type значение TranslateAttributeType(SchemaAttributeDefinition.Type)
766               Записывает в SchemaServiceAttributeDefinition.Flags значение TranslateAttributeFlags(SchemaAttributeDefinition.Flags)
767               Записывает в SchemaServiceAttributeDefinition.MaxSize значение FoundServiceAttributeDescriptor->MaxSize
768               Вызывает SchemaServiceAttributeDefinition.SchemaAttributeIds.Add(SchemaAttributeDefinition.Id)
769               Записывает в SchemaAttributeDefinition.ServiceAttributeId значение SchemaServiceAttributeDefinition.Id
771               Если (EnumHasAnyFlags(SchemaAttributeDefinition.Flags, ESchemaAttributeFlags::SchemaCompatibilityId))
773                 Записывает в SchemaCategoryDefinition.SchemaCompatibilityServiceAttributeId значение SchemaServiceAttributeDefinition.Id
777               Записывает в SchemaDataCrc значение SchemaNameCrc32(SchemaServiceAttributeDefinition.Id, SchemaDataCrc)
778               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(SchemaServiceAttributeDefinition.Type, SchemaDataCrc)
779               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(SchemaServiceAttributeDefinition.Flags, SchemaDataCrc)
780               Записывает в SchemaDataCrc значение FCrc::TypeCrc32(SchemaServiceAttributeDefinition.MaxSize, SchemaDataCrc)
782               Вызывает Algo::ForEach(SchemaServiceAttributeDefinition.SchemaAttributeIds, [&SchemaDataCrc](const FSchemaAttributeId& Id) { SchemaDataCrc = SchemaNameCrc32(Id, SchemaDataCrc); })
784             Иначе
786               Вызывает UE_LOGF(LogOnlineSchema, Error, "Failed to find service attribute to fit schema attribute %ls.%ls.%ls.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition.Id.ToString(), *SchemaAttributeDefinition.Id.ToString())
790               Записывает в ParsedSuccessfully значение false
795         Записывает в SchemaDataCrc значение SchemaNameCrc32(SchemaCategoryDefinition.SchemaCompatibilityAttributeId, SchemaDataCrc)
796         Записывает в SchemaDataCrc значение SchemaNameCrc32(SchemaCategoryDefinition.SchemaCompatibilityServiceAttributeId, SchemaDataCrc)
802     Объявляет — const uint32 SchemaIdCrc = SchemaNameCrc32(SchemaDefinition->Id);
803     Если (SeenSchemaCrcs.Find(SchemaIdCrc) != nullptr)
805       Вызывает UE_LOGF(LogOnlineSchema, Error, "Invalid schema %ls: CRC collision processing schema name, please rename the schema to avoid collision.", *SchemaDefinition->Id.ToString())
807       Записывает в ParsedSuccessfully значение false
809     Вызывает SeenSchemaCrcs.Add(SchemaIdCrc)
811     Объявляет — const uint64 CompatibilityIdUint = (static_cast<uint64>(SchemaIdCrc) << 32) | SchemaDataCrc;
812     Записывает в SchemaDefinition->CompatibilityId значение *reinterpret_cast<const int64*>(&CompatibilityIdUint)
814     Вызывает UE_LOGF(LogOnlineSchema, Verbose, "Building compatability id: SchemaId: [%ls], SchemaIdCrc: [0x%04X], SchemaDataCrc [0x%04X].", *SchemaDefinition->Id.ToString(), SchemaIdCrc, SchemaDataCrc)
818     Вызывает ParsedSchemaDefinitionsByCompatibilityId.Add(SchemaDefinition->CompatibilityId, SchemaDefinition)
820     Вызывает UE_LOG(LogOnlineSchema, Log, TEXT("Parsed Schema definition: SchemaId: [%s], SchemaCompatabilityId: [0x%08" INT64_X_FMT "]"), *SchemaDefinition->Id.ToString(), SchemaDefinition->CompatibilityId)
823     Вызывает LogSchemaDefinition(*SchemaDefinition)
827 Если (ParsedSuccessfully)
829   Записывает в SchemaDefinitionsById значение MoveTemp(ParsedSchemaDefinitions)
830   Записывает в SchemaDefinitionsByCompatibilityId значение MoveTemp(ParsedSchemaDefinitionsByCompatibilityId)
831   Возвращает true
833 Иначе
835   Возвращает false
```

<a id="sym-546603"></a>

## UE::Online::FSchemaRegistry::ParseConfig::__anonf619b58b0902

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 743 · function

```
UE::Online::FSchemaRegistry::ParseConfig::__anonf619b58b0902(const TPair<const FSchemaServiceAttributeDescriptor*, ESchemaServiceAttributeSupportedTypeFlags>& ServiceAttributePair)
```

Лямбда AST · строки 743–748

```
742 Захват лямбды — [SchemaAttributeDefinition]
744 Объявляет — const FSchemaServiceAttributeDescriptor* SchemaServiceAttributeDescriptor = ServiceAttributePair.Get<0>();
745 Объявляет — const ESchemaServiceAttributeSupportedTypeFlags SchemaServiceAttributeSupportedTypeFlags = ServiceAttributePair.Get<1>();
746 Возвращает EnumHasAnyFlags(SchemaServiceAttributeSupportedTypeFlags, TranslateAttributeType(SchemaAttributeDefinition.Type)) && SchemaAttributeDefinition.MaxSize <= SchemaServiceAttributeDescriptor->MaxSize
```

<a id="sym-546604"></a>

## UE::Online::FSchemaRegistry::ParseConfig::__anonf619b58b0a02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 782 · function

```
UE::Online::FSchemaRegistry::ParseConfig::__anonf619b58b0a02(const FSchemaAttributeId& Id)
```

Лямбда AST · строки 782–782

```
782 Захват лямбды — [&SchemaDataCrc]
782 Записывает в SchemaDataCrc значение SchemaNameCrc32(Id, SchemaDataCrc)
```

<a id="sym-546605"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::FSchemaCategoryInstanceBase

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 841 · function

```
UE::Online::Private::FSchemaCategoryInstanceBase::FSchemaCategoryInstanceBase(const FSchemaId & DerivedSchemaId,const FSchemaId & BaseSchemaId,const FSchemaCategoryId & CategoryId,const TSharedRef<const FSchemaRegistry> & SchemaRegistry)
```

AST · строки 841–882

```
846 Инициализирует — : SchemaRegistry(SchemaRegistry)
848 Объявляет — bool bInitSuccess = true;
850 Если (InitializeSchemaDefinition(BaseSchemaId, nullptr, CategoryId, &BaseSchemaDefinition, &BaseSchemaCategoryDefinition))
852   Если (DerivedSchemaId == FSchemaId())
859   Иначе
861     Если (!InitializeSchemaDefinition(DerivedSchemaId, BaseSchemaDefinition.Get(), CategoryId, &DerivedSchemaDefinition, &DerivedSchemaCategoryDefinition))
864       Записывает в bInitSuccess значение false
869 Если (!bInitSuccess)
871   Вызывает UE_LOGF(LogOnlineSchema, Error, "[FSchemaCategoryInstance] init failed. DerivedSchema[%ls], BaseSchema[%ls], CategoryId[%ls]", *DerivedSchemaId.ToString(), *BaseSchemaId.ToString(), *CategoryId.ToString())
877   Вызывает BaseSchemaDefinition.Reset()
878   Записывает в BaseSchemaCategoryDefinition значение nullptr
879   Вызывает DerivedSchemaDefinition.Reset()
880   Записывает в DerivedSchemaCategoryDefinition значение nullptr
```

<a id="sym-546606"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::PrepareClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 884 · function

```
TOnlineResult<FSchemaCategoryInstancePrepareClientChanges> UE::Online::Private::FSchemaCategoryInstanceBase::PrepareClientChanges(FSchemaCategoryInstancePrepareClientChanges::Params && Params) const
```

AST · строки 884–1097

```
889 Вызывает ResetPreparedChanges()
891 Объявляет — const FSchemaDefinition* SchemaDefinition = nullptr;
892 Объявляет — const FSchemaCategoryDefinition* SchemaCategoryDefinition = nullptr;
893 Если (!GetSerializationSchema(&SchemaDefinition, &SchemaCategoryDefinition))
895   Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] Serialization schema category definition not found.")
896   Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidState())
899 Объявляет — FSchemaClientServiceChanges ServiceChanges;
900 Объявляет — FPreparedClientChanges NewPreparedClientChanges;
903 Если (Params.ClientChanges.SchemaId)
905   Если (InitializeSchemaDefinition( *Params.ClientChanges.SchemaId, BaseSchemaDefinition.Get(), BaseSchemaCategoryDefinition->Id, &NewPreparedClientChanges.DerivedSchemaDefinition, &NewPreparedClientChanges.DerivedSchemaCategoryDefinition))
912     Если (DerivedSchemaDefinition)
915       Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::NotImplemented())
917     Иначе
920       Записывает в SchemaDefinition значение NewPreparedClientChanges.DerivedSchemaDefinition.Get()
921       Записывает в SchemaCategoryDefinition значение NewPreparedClientChanges.DerivedSchemaCategoryDefinition
923       Вызывает NewPreparedClientChanges.ClientChanges.SchemaId.Emplace(SchemaDefinition->Id)
926   Иначе
928     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] Schema change failed: NewDerivedSchema[%ls], BaseSchema[%ls]", *Params.ClientChanges.SchemaId->ToString(), *BaseSchemaCategoryDefinition->Id.ToString())
931     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
936 Перебор — for (TPair<FSchemaAttributeId, FSchemaVariant>& UpdatedAttributeData : Params.ClientChanges.UpdatedAttributes)
938   Объявляет — const FSchemaAttributeId& UpdatedAttributeId = UpdatedAttributeData.Key;
939   Объявляет — FSchemaVariant& UpdatedAttributeValue = UpdatedAttributeData.Value;
941   Объявляет — const FSchemaAttributeDefinition* AttributeDefinition = SchemaCategoryDefinition->SchemaAttributeDefinitions.Find(UpdatedAttributeId);
942   Если (AttributeDefinition == nullptr)
944     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Attribute definition does not exist in schema category.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *UpdatedAttributeId.ToString())
948     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
952   Если (EnumHasAnyFlags(AttributeDefinition->Flags, ESchemaAttributeFlags::SchemaCompatibilityId))
954     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: It is not valid to set SchemaCompatibilityId in an attribute update", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString())
958     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
962   Если (AttributeDefinition->Type != UpdatedAttributeValue.GetType())
964     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Attribute type %ls does not match the expected type %ls.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), LexToString(UpdatedAttributeValue.GetType()), LexToString(AttributeDefinition->Type))
970     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
974   Если (AttributeDefinition->Type == ESchemaAttributeType::String && UpdatedAttributeValue.GetString().Len() > AttributeDefinition->MaxSize)
976     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Variably sized attribute exceeds maximum defined length. %d > %d.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), UpdatedAttributeValue.GetString().Len(), AttributeDefinition->MaxSize)
982     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
986   Если (const FSchemaVariant* PreviousValue = GetClientSnapshot().Find(UpdatedAttributeId))
989     Если (*PreviousValue != UpdatedAttributeValue)
992       Вызывает NewPreparedClientChanges.ClientChanges.ChangedAttributes.Add(UpdatedAttributeId, { *PreviousValue, UpdatedAttributeValue })
995   Иначе
998     Вызывает NewPreparedClientChanges.ClientChanges.AddedAttributes.Add(UpdatedAttributeId, UpdatedAttributeValue)
1001   Если (AttributeDefinition->ServiceAttributeId != FSchemaServiceAttributeId())
1003     Объявляет — const FSchemaServiceAttributeDefinition* ServiceAttributeDefinition = SchemaCategoryDefinition->ServiceAttributeDefinitions.Find(AttributeDefinition->ServiceAttributeId);
1004     Если (ensure(ServiceAttributeDefinition))
1007       Вызывает ServiceChanges.UpdatedAttributes.Add(AttributeDefinition->ServiceAttributeId, { AttributeDefinition->ServiceAttributeId, ServiceAttributeDefinition->Flags, MoveTemp(UpdatedAttributeValue) })
1009     Иначе
1011       Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Unable to find service attribute definition for service attribute %ls.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), *AttributeDefinition->ServiceAttributeId.ToString())
1016       Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidState())
1022 Перебор — for (FSchemaAttributeId& RemovedAttributeId : Params.ClientChanges.RemovedAttributes)
1024   Если (const FSchemaAttributeDefinition* AttributeDefinition = SchemaCategoryDefinition->SchemaAttributeDefinitions.Find(RemovedAttributeId))
1027     Если (EnumHasAnyFlags(AttributeDefinition->Flags, ESchemaAttributeFlags::SchemaCompatibilityId))
1029       Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: It is not valid to set SchemaCompatibilityId in an attribute update", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString())
1033       Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
1035     Иначе
1038       Вызывает NewPreparedClientChanges.ClientChanges.RemovedAttributes.Add(RemovedAttributeId)
1040       Если (AttributeDefinition->ServiceAttributeId != FSchemaServiceAttributeId())
1043         Вызывает ServiceChanges.RemovedAttributes.Add(AttributeDefinition->ServiceAttributeId)
1047   Иначе
1049     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Attribute definition does not exist in schema category.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *RemovedAttributeId.ToString())
1053     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidParams())
1058 Если (SchemaCategoryDefinition->SchemaCompatibilityAttributeId != FSchemaAttributeId() && LastSentSchemaCompatibilityId == 0)
1060   Объявляет — const FSchemaAttributeDefinition* AttributeDefinition = SchemaCategoryDefinition->SchemaAttributeDefinitions.Find(SchemaCategoryDefinition->SchemaCompatibilityAttributeId);
1061   Если (ensure(AttributeDefinition))
1063     Если (AttributeDefinition->ServiceAttributeId != FSchemaServiceAttributeId())
1065       Объявляет — const FSchemaServiceAttributeDefinition* ServiceAttributeDefinition = SchemaCategoryDefinition->ServiceAttributeDefinitions.Find(AttributeDefinition->ServiceAttributeId);
1066       Если (ensure(ServiceAttributeDefinition))
1068         Вызывает ServiceChanges.UpdatedAttributes.Add(AttributeDefinition->ServiceAttributeId, { AttributeDefinition->ServiceAttributeId, ServiceAttributeDefinition->Flags, SchemaDefinition->CompatibilityId })
1070       Иначе
1072         Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Unable to find service attribute definition for service attribute %ls.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), *AttributeDefinition->ServiceAttributeId.ToString())
1077         Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidState())
1081     Записывает в NewPreparedClientChanges.SchemaCompatibilityId значение SchemaDefinition->CompatibilityId
1083   Иначе
1085     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareClientChanges] %ls.%ls.%ls: Failed to find attribute definition for SchemaCompatibilityId field.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *SchemaCategoryDefinition->SchemaCompatibilityAttributeId.ToString())
1089     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>(Errors::InvalidState())
1094 Записывает в PreparedClientChanges значение MoveTemp(NewPreparedClientChanges)
1096 Возвращает TOnlineResult<FSchemaCategoryInstancePrepareClientChanges>({MoveTemp(ServiceChanges)})
```

<a id="sym-546607"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1099 · function

```
FSchemaCategoryInstanceCommitClientChanges::Result UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges()
```

AST · строки 1099–1154

```
1101 Объявляет — FSchemaServiceClientChanges ClientChanges;
1104 Если (!PreparedClientChanges.IsSet())
1106   Возвращает FSchemaCategoryInstanceCommitClientChanges::Result({ MoveTemp(ClientChanges) })
1110 Объявляет — TMap<FSchemaAttributeId, FSchemaVariant>& ClientDataSnapshot = GetMutableClientSnapshot();
1113 Вызывает Algo::ForEach(PreparedClientChanges->ClientChanges.AddedAttributes, [&ClientDataSnapshot](const TPair<FSchemaAttributeId, FSchemaVariant>& AddedPair) -> void { ClientDataSnapshot.Add(AddedPair.Key, AddedPair.Value); })
1120 Вызывает Algo::ForEach(PreparedClientChanges->ClientChanges.ChangedAttributes, [&ClientDataSnapshot](const TPair<FSchemaAttributeId, TPair<FSchemaVariant, FSchemaVariant>>& ChangedPair) -> void { ClientDataSnapshot.Add(ChangedPair.Key, ChangedPair.Value.Value); })
1127 Вызывает Algo::ForEach(PreparedClientChanges->ClientChanges.RemovedAttributes, [&ClientDataSnapshot](FSchemaAttributeId RemovedAttributeId) -> void { ClientDataSnapshot.Remove(RemovedAttributeId); })
1134 Если (PreparedClientChanges->SchemaCompatibilityId != 0)
1136   Записывает в LastSentSchemaCompatibilityId значение PreparedClientChanges->SchemaCompatibilityId
1140 Если (PreparedClientChanges->DerivedSchemaCategoryDefinition)
1142   Записывает в DerivedSchemaDefinition значение PreparedClientChanges->DerivedSchemaDefinition
1143   Записывает в DerivedSchemaCategoryDefinition значение PreparedClientChanges->DerivedSchemaCategoryDefinition
1147 Записывает в ClientChanges значение MoveTemp(PreparedClientChanges->ClientChanges)
1150 Вызывает ResetPreparedChanges()
1153 Возвращает FSchemaCategoryInstanceCommitClientChanges::Result({MoveTemp(ClientChanges)})
```

<a id="sym-546608"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0b02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1115 · function

```
void UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0b02(const TPair<FSchemaAttributeId, FSchemaVariant>& AddedPair)
```

Лямбда AST · строки 1115–1117

```
1114 Захват лямбды — [&ClientDataSnapshot]
1116 Вызывает ClientDataSnapshot.Add(AddedPair.Key, AddedPair.Value)
```

<a id="sym-546609"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0c02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1122 · function

```
void UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0c02(const TPair<FSchemaAttributeId, TPair<FSchemaVariant, FSchemaVariant>>& ChangedPair)
```

Лямбда AST · строки 1122–1124

```
1121 Захват лямбды — [&ClientDataSnapshot]
1123 Вызывает ClientDataSnapshot.Add(ChangedPair.Key, ChangedPair.Value.Value)
```

<a id="sym-546610"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0d02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1129 · function

```
void UE::Online::Private::FSchemaCategoryInstanceBase::CommitClientChanges::__anonf619b58b0d02(FSchemaAttributeId RemovedAttributeId)
```

Лямбда AST · строки 1129–1131

```
1128 Захват лямбды — [&ClientDataSnapshot]
1130 Вызывает ClientDataSnapshot.Remove(RemovedAttributeId)
```

<a id="sym-546611"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1156 · function

```
TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot> UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot(FSchemaCategoryInstancePrepareServiceSnapshot::Params && Params) const
```

AST с фрагментами · строки 1156–1337

```
1161 Вызывает ResetPreparedChanges()
1162 Объявляет — FPreparedServiceChanges NewPreparedServiceChanges;
1163 Объявляет — FSchemaCategoryInstancePrepareServiceSnapshot::Result ApplyResult;
1165 Объявляет — const FSchemaDefinition* SchemaDefinition = nullptr;
1166 Объявляет — const FSchemaCategoryDefinition* SchemaCategoryDefinition = nullptr;
1167 Если (!GetSerializationSchema(&SchemaDefinition, &SchemaCategoryDefinition))
1169   Вызывает UE_LOGF(LogOnlineSchema, Warning, "[CommitServiceSnapshot] Serialization schema category definition not found.")
1170   Возвращает TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot>(Errors::InvalidState())
1174 Объявляет — TPair<FSchemaServiceAttributeId, FSchemaVariant>* SchemaCompatibilityAttributeData = Algo::FindByPredicate(Params.ServiceSnapshot.Attributes, [&SchemaCategoryDefinition](const TPair<FSchemaServiceAttributeId, FSchemaVariant>& AttributeData) { return AttributeData.Key == SchemaCategoryDefinition->SchemaCompatibilityServiceAttributeId; });
1181 Если (SchemaCompatibilityAttributeData)
1183   Объявляет — const int64 SchemaCompatibilityId = SchemaCompatibilityAttributeData->Value.GetInt64();
1185   Если (InitializeSchemaDefinition( SchemaCompatibilityId, BaseSchemaDefinition.Get(), SchemaCategoryDefinition->Id, &NewPreparedServiceChanges.DerivedSchemaDefinition, &NewPreparedServiceChanges.DerivedSchemaCategoryDefinition))
1193     Если (DerivedSchemaDefinition == nullptr || DerivedSchemaDefinition->Id != NewPreparedServiceChanges.DerivedSchemaDefinition->Id)
1196       Записывает в SchemaDefinition значение NewPreparedServiceChanges.DerivedSchemaDefinition.Get()
1197       Записывает в SchemaCategoryDefinition значение NewPreparedServiceChanges.DerivedSchemaCategoryDefinition
1199       Вызывает NewPreparedServiceChanges.ClientChanges.SchemaId.Emplace(SchemaDefinition->Id)
1200       Вызывает ApplyResult.DerivedSchemaId.Emplace(SchemaDefinition->Id)
1203   Иначе
1205     Вызывает UE_LOG(LogOnlineSchema, Warning, TEXT("[PrepareServiceSnapshot] %s.%s.%s: Failed to find valid definition for SchemaCompatibilityId 0x%08" INT64_X_FMT "."), *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *SchemaCategoryDefinition->SchemaCompatibilityServiceAttributeId.ToString(), SchemaCompatibilityId)
1210     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot>(Errors::InvalidParams())
1215 Если (Params.SchemaId)
1218   Если (SchemaCompatibilityAttributeData)
1220     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareServiceSnapshot] %ls.%ls: Unable to handle user schema swap when service defines a schema compatibility id.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString())
1223     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot>(Errors::InvalidParams())
1226   Если (InitializeSchemaDefinition( *Params.SchemaId, BaseSchemaDefinition.Get(), SchemaCategoryDefinition->Id, &NewPreparedServiceChanges.DerivedSchemaDefinition, &NewPreparedServiceChanges.DerivedSchemaCategoryDefinition))
1234     Если (DerivedSchemaDefinition == nullptr || DerivedSchemaDefinition->Id != NewPreparedServiceChanges.DerivedSchemaDefinition->Id)
1237       Записывает в SchemaDefinition значение NewPreparedServiceChanges.DerivedSchemaDefinition.Get()
1238       Записывает в SchemaCategoryDefinition значение NewPreparedServiceChanges.DerivedSchemaCategoryDefinition
1240       Вызывает NewPreparedServiceChanges.ClientChanges.SchemaId.Emplace(SchemaDefinition->Id)
1241       Вызывает ApplyResult.DerivedSchemaId.Emplace(SchemaDefinition->Id)
1244   Иначе
1246     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareServiceSnapshot] %ls.%ls: Failed to find valid definition for SchemaId %ls.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *Params.SchemaId->ToString())
1250     Возвращает TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot>(Errors::InvalidParams())
1255 Перебор — for (TPair<FSchemaServiceAttributeId, FSchemaVariant>& SchemaServiceAttributeData : Params.ServiceSnapshot.Attributes)
1257   Объявляет — const FSchemaServiceAttributeId& SchemaServiceAttributeId = SchemaServiceAttributeData.Key;
1258   Объявляет — FSchemaVariant& SchemaServiceAttributeValue = SchemaServiceAttributeData.Value;
1260   Если (const FSchemaServiceAttributeDefinition* SchemaServiceAttributeDefinition = SchemaCategoryDefinition->ServiceAttributeDefinitions.Find(SchemaServiceAttributeId))
1263     Перебор — for (const FSchemaAttributeId& SchemaAttributeId : SchemaServiceAttributeDefinition->SchemaAttributeIds)
1266       Вызывает check(SchemaServiceAttributeDefinition->SchemaAttributeIds.Num() == 1)
1268       Объявляет — const FSchemaAttributeDefinition* SchemaAttributeDefinition = SchemaCategoryDefinition->SchemaAttributeDefinitions.Find(SchemaAttributeId);
1271       Вызывает check(SchemaAttributeDefinition)
1274       Если (EnumHasAnyFlags(SchemaAttributeDefinition->Flags, ESchemaAttributeFlags::SchemaCompatibilityId))
1276         Вызывает UE_LOG(LogOnlineSchema, Verbose, TEXT("[PrepareServiceSnapshot] %s.%s.%s: Consuming SchemaCompatibility attribute: 0x%08" INT64_X_FMT "."), *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *SchemaAttributeDefinition->Id.ToString(), SchemaServiceAttributeValue.GetInt64())
1282       Иначе
1284         Вызывает NewPreparedServiceChanges.ClientDataSnapshot.Emplace(SchemaAttributeDefinition->Id, MoveTemp(SchemaServiceAttributeValue))
1288   Иначе
1290     Вызывает UE_LOGF(LogOnlineSchema, Warning, "[PrepareServiceSnapshot] %ls.%ls.%ls: Service attribute definition does not exist in schema category.", *SchemaDefinition->Id.ToString(), *SchemaCategoryDefinition->Id.ToString(), *SchemaServiceAttributeId.ToString())
1295     Переходит к следующей итерации — continue;
1302 Перебор — for (const TPair<FSchemaAttributeId, FSchemaVariant>& NewSnapshotAttributeData : NewPreparedServiceChanges.ClientDataSnapshot)
1304   Объявляет — const FSchemaServiceAttributeId& NewSnapshotAttributeId = NewSnapshotAttributeData.Key;
1305   Объявляет — const FSchemaVariant& NewSnapshotAttributeValue = NewSnapshotAttributeData.Value;
1307   Если (const FSchemaVariant* OldSnapshotAttributeValue = GetClientSnapshot().Find(NewSnapshotAttributeId))
1309     Если (*OldSnapshotAttributeValue != NewSnapshotAttributeValue)
1311       Вызывает NewPreparedServiceChanges.ClientChanges.ChangedAttributes.Add(NewSnapshotAttributeId, { *OldSnapshotAttributeValue, NewSnapshotAttributeValue })
1314   Иначе
1316     Вызывает NewPreparedServiceChanges.ClientChanges.AddedAttributes.Add(NewSnapshotAttributeId, NewSnapshotAttributeValue)
1321 Вызывает Algo::TransformIf(GetClientSnapshot(), NewPreparedServiceChanges.ClientChanges.RemovedAttributes, [&NewPreparedServiceChanges](const TPair<FSchemaAttributeId, FSchemaVariant>& OldSnapshotAttributeData) -> bool { const FSchemaServiceAttributeId& OldSnapshotAttributeId = OldSnapshotAttributeData.Key; return !NewPreparedServiceChanges.ClientDataSnapshot.Contains(OldSnapshotAttributeId); }, [](const TPair<FSchemaAttributeId, FSchemaVariant>& OldSnapshotAttributeData) -> FSchemaAttributeId { const FSchemaServiceAttributeId& OldSnapshotAttributeId = OldSnapshotAttributeData.Key; return OldSnapshotAttributeId; })
1335 Записывает в PreparedServiceChanges значение MoveTemp(NewPreparedServiceChanges)
1336 Возвращает TOnlineResult<FSchemaCategoryInstancePrepareServiceSnapshot>(MoveTemp(ApplyResult))
```

<a id="sym-546612"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b0e02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1176 · function

```
UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b0e02(const TPair<FSchemaServiceAttributeId, FSchemaVariant>& AttributeData)
```

Лямбда AST · строки 1176–1178

```
1175 Захват лямбды — [&SchemaCategoryDefinition]
1177 Возвращает AttributeData.Key == SchemaCategoryDefinition->SchemaCompatibilityServiceAttributeId
```

<a id="sym-546613"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b0f02

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1323 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b0f02(const TPair<FSchemaAttributeId, FSchemaVariant>& OldSnapshotAttributeData)
```

Лямбда AST · строки 1323–1326

```
1322 Захват лямбды — [&NewPreparedServiceChanges]
1324 Объявляет — const FSchemaServiceAttributeId& OldSnapshotAttributeId = OldSnapshotAttributeData.Key;
1325 Возвращает !NewPreparedServiceChanges.ClientDataSnapshot.Contains(OldSnapshotAttributeId)
```

<a id="sym-546614"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b1002

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1328 · function

```
FSchemaAttributeId UE::Online::Private::FSchemaCategoryInstanceBase::PrepareServiceSnapshot::__anonf619b58b1002(const TPair<FSchemaAttributeId, FSchemaVariant>& OldSnapshotAttributeData)
```

Лямбда AST · строки 1328–1331

```
1327 Захват лямбды — []
1329 Объявляет — const FSchemaServiceAttributeId& OldSnapshotAttributeId = OldSnapshotAttributeData.Key;
1330 Возвращает OldSnapshotAttributeId
```

<a id="sym-546615"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::CommitServiceSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1339 · function

```
FSchemaCategoryInstanceCommitServiceSnapshot::Result UE::Online::Private::FSchemaCategoryInstanceBase::CommitServiceSnapshot()
```

AST · строки 1339–1367

```
1341 Объявляет — FSchemaServiceClientChanges ClientChanges;
1344 Если (!PreparedServiceChanges.IsSet())
1346   Возвращает FSchemaCategoryInstanceCommitServiceSnapshot::Result({ MoveTemp(ClientChanges) })
1350 Записывает в GetMutableClientSnapshot() значение MoveTemp(PreparedServiceChanges->ClientDataSnapshot)
1353 Если (PreparedServiceChanges->DerivedSchemaCategoryDefinition)
1355   Записывает в DerivedSchemaDefinition значение PreparedServiceChanges->DerivedSchemaDefinition
1356   Записывает в DerivedSchemaCategoryDefinition значение PreparedServiceChanges->DerivedSchemaCategoryDefinition
1360 Записывает в ClientChanges значение MoveTemp(PreparedServiceChanges->ClientChanges)
1363 Вызывает ResetPreparedChanges()
1366 Возвращает FSchemaCategoryInstanceCommitServiceSnapshot::Result({ MoveTemp(ClientChanges) })
```

<a id="sym-546616"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::IsValid

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1369 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::IsValid() const
```

Результат определяет оператор != для левого операнда BaseSchemaCategoryDefinition и правого операнда nullptr.

AST · строки 1369–1372

```
1371 Возвращает BaseSchemaCategoryDefinition != nullptr
```

<a id="sym-546617"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::VerifyBaseAttributeData

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1374 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::VerifyBaseAttributeData(const FSchemaAttributeId & Id,const FSchemaVariant & Data,FSchemaServiceAttributeId & OutSchemaServiceAttributeId,ESchemaServiceAttributeFlags & OutSchemaServiceAttributeFlags)
```

AST · строки 1374–1442

```
1380 Если (ensure(IsValid()))
1382   Если (const FSchemaAttributeDefinition* AttributeDefinition = BaseSchemaCategoryDefinition->SchemaAttributeDefinitions.Find(Id))
1384     Если (AttributeDefinition->Type == Data.GetType())
1386       Объявляет — const bool bIsDataSizeValid = AttributeDefinition->Type != ESchemaAttributeType::String || Data.GetString().Len() <= AttributeDefinition->MaxSize;
1387       Если (bIsDataSizeValid)
1389         Записывает в OutSchemaServiceAttributeId значение AttributeDefinition->ServiceAttributeId
1391         Если (AttributeDefinition->ServiceAttributeId != FSchemaServiceAttributeId())
1393           Объявляет — const FSchemaServiceAttributeDefinition* ServiceAttributeDefinition = BaseSchemaCategoryDefinition->ServiceAttributeDefinitions.Find(AttributeDefinition->ServiceAttributeId);
1394           Если (ensure(ServiceAttributeDefinition))
1396             Записывает в OutSchemaServiceAttributeFlags значение ServiceAttributeDefinition->Flags
1398           Иначе
1400             Вызывает UE_LOGF(LogOnlineSchema, Warning, "[VerifyBaseAttributeData] %ls.%ls.%ls: Unable to find service attribute definition for service attribute %ls.", *BaseSchemaCategoryDefinition->Id.ToString(), *BaseSchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), *AttributeDefinition->ServiceAttributeId.ToString())
1405             Возвращает false
1409         Возвращает true
1411       Иначе
1413         Возвращает false
1416     Иначе
1418       Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[VerifyBaseAttributeData] Schema attribute %ls.%ls.%ls set with invalid type %ls. Expected type %ls", *BaseSchemaDefinition->Id.ToString(), *BaseSchemaCategoryDefinition->Id.ToString(), *AttributeDefinition->Id.ToString(), LexToString(Data.GetType()), LexToString(AttributeDefinition->Type))
1424       Возвращает false
1427   Иначе
1429     Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[VerifyBaseAttributeData] Attribute %ls not found in schema definition %ls.%ls", *Id.ToString(), *BaseSchemaDefinition->Id.ToString(), *BaseSchemaCategoryDefinition->Id.ToString())
1433     Возвращает false
1436 Иначе
1438   Вызывает UE_LOGF(LogOnlineSchema, Verbose, "[VerifyBaseAttributeData] Unable to set attribute %ls. Schema is not valid", *Id.ToString())
1440   Возвращает false
```

<a id="sym-546618"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::GetClientSnapshot

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1444 · function

```
const TMap<FSchemaAttributeId,FSchemaVariant> & UE::Online::Private::FSchemaCategoryInstanceBase::GetClientSnapshot() const
```

Границы Ctags · строки 1444–1447

```
1446 Возвращает const_cast<FSchemaCategoryInstanceBase*>(this)->GetMutableClientSnapshot()
```

<a id="sym-546619"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1449 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition(int64 SchemaCompatibilityId,const FSchemaDefinition * OptionalBaseDefinition,const FSchemaCategoryId & CategoryId,TSharedPtr<const FSchemaDefinition> * OutSchemaDefinition,const FSchemaCategoryDefinition ** OutSchemaCategoryDefinition) const
```

AST с фрагментами · строки 1449–1466

```
1456 Если (TSharedPtr<const FSchemaDefinition> SchemaDefinition = SchemaRegistry->GetDefinition(SchemaCompatibilityId))
1458   Возвращает InitializeSchemaDefinition(SchemaDefinition.ToSharedRef(), OptionalBaseDefinition, CategoryId, OutSchemaDefinition, OutSchemaCategoryDefinition)
1460 Иначе
1462   Вызывает UE_LOG(LogOnlineSchema, Error, TEXT("[InitializeSchemaDefinition] init error: Unable to find definition for SchemaCompatibilityId 0x%08" INT64_X_FMT "."), SchemaCompatibilityId)
1464   Возвращает false
```

<a id="sym-546620"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1468 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition(const FSchemaId & SchemaId,const FSchemaDefinition * OptionalBaseDefinition,const FSchemaCategoryId & CategoryId,TSharedPtr<const FSchemaDefinition> * OutSchemaDefinition,const FSchemaCategoryDefinition ** OutSchemaCategoryDefinition) const
```

AST · строки 1468–1485

```
1475 Если (TSharedPtr<const FSchemaDefinition> SchemaDefinition = SchemaRegistry->GetDefinition(SchemaId))
1477   Возвращает InitializeSchemaDefinition(SchemaDefinition.ToSharedRef(), OptionalBaseDefinition, CategoryId, OutSchemaDefinition, OutSchemaCategoryDefinition)
1479 Иначе
1481   Вызывает UE_LOGF(LogOnlineSchema, Error, "[InitializeSchemaDefinition] init error: Unable to find definition for schema %ls", *SchemaId.ToString())
1483   Возвращает false
```

<a id="sym-546621"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1487 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::InitializeSchemaDefinition(const TSharedRef<const FSchemaDefinition> & NewDefinition,const FSchemaDefinition * OptionalBaseDefinition,const FSchemaCategoryId & CategoryId,TSharedPtr<const FSchemaDefinition> * OutSchemaDefinition,const FSchemaCategoryDefinition ** OutSchemaCategoryDefinition) const
```

AST · строки 1487–1519

```
1494 Вызывает check(OutSchemaDefinition)
1495 Вызывает check(OutSchemaCategoryDefinition)
1498 Если (OptionalBaseDefinition && !SchemaRegistry->IsSchemaChildOf(NewDefinition->Id, OptionalBaseDefinition->Id))
1500   Вызывает UE_LOGF(LogOnlineSchema, Warning, "[InitializeSchemaDefinition] Invalid schema definition. New schema %ls is not a child of %ls.", *NewDefinition->Id.ToString(), *OptionalBaseDefinition->Id.ToString())
1503   Возвращает false
1507 Объявляет — const FSchemaCategoryDefinition* SchemaCategoryDefinition = NewDefinition->Categories.Find(CategoryId);
1508 Если (SchemaCategoryDefinition == nullptr)
1510   Вызывает UE_LOGF(LogOnlineSchema, Error, "[InitializeSchemaDefinition] init error: Unable to find category %ls in schema %ls", *CategoryId.ToString(), *NewDefinition->Id.ToString())
1513   Возвращает false
1516 Записывает в *OutSchemaDefinition значение NewDefinition
1517 Записывает в *OutSchemaCategoryDefinition значение SchemaCategoryDefinition
1518 Возвращает true
```

<a id="sym-546622"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::GetSerializationSchema

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1521 · function

```
bool UE::Online::Private::FSchemaCategoryInstanceBase::GetSerializationSchema(const FSchemaDefinition ** OutSchemaDefinition,const FSchemaCategoryDefinition ** OutSchemaCategoryDefinition) const
```

AST · строки 1521–1547

```
1525 Вызывает check(OutSchemaDefinition)
1526 Вызывает check(OutSchemaCategoryDefinition)
1528 Если (IsValid())
1530   Если (DerivedSchemaCategoryDefinition)
1532     Записывает в *OutSchemaDefinition значение DerivedSchemaDefinition.Get()
1533     Записывает в *OutSchemaCategoryDefinition значение DerivedSchemaCategoryDefinition
1535   Иначе
1537     Записывает в *OutSchemaDefinition значение BaseSchemaDefinition.Get()
1538     Записывает в *OutSchemaCategoryDefinition значение BaseSchemaCategoryDefinition
1541   Возвращает true
1543 Иначе
1545   Возвращает false
```

<a id="sym-546623"></a>

## UE::Online::Private::FSchemaCategoryInstanceBase::ResetPreparedChanges

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1549 · function

```
void UE::Online::Private::FSchemaCategoryInstanceBase::ResetPreparedChanges() const
```

AST · строки 1549–1553

```
1551 Вызывает PreparedClientChanges.Reset()
1552 Вызывает PreparedServiceChanges.Reset()
```

<a id="sym-546624"></a>

## UE::Online::FSchemaRegistry::GetDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1557 · function

```
TSharedPtr<const FSchemaDefinition> UE::Online::FSchemaRegistry::GetDefinition(const FSchemaId & SchemaId) const
```

AST · строки 1557–1561

```
1559 Объявляет — const TSharedRef<const FSchemaDefinition>* Definition = SchemaDefinitionsById.Find(SchemaId);
1560 Возвращает Definition ? *Definition : TSharedPtr<const FSchemaDefinition>()
```

<a id="sym-546625"></a>

## UE::Online::FSchemaRegistry::GetDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1563 · function

```
TSharedPtr<const FSchemaDefinition> UE::Online::FSchemaRegistry::GetDefinition(int64 CompatibilityId) const
```

AST · строки 1563–1567

```
1565 Объявляет — const TSharedRef<const FSchemaDefinition>* Definition = SchemaDefinitionsByCompatibilityId.Find(CompatibilityId);
1566 Возвращает Definition ? *Definition : TSharedPtr<const FSchemaDefinition>()
```

<a id="sym-546626"></a>

## UE::Online::FSchemaRegistry::IsSchemaChildOf

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Schema.cpp, строка 1569 · function

```
bool UE::Online::FSchemaRegistry::IsSchemaChildOf(const FSchemaId & SchemaId,const FSchemaId & ParentSchemaId) const
```

AST · строки 1569–1577

```
1571 Объявляет — const FSchemaId* FoundSchemaId = nullptr;
1572 Если (const TSharedRef<const FSchemaDefinition>* Definition = SchemaDefinitionsById.Find(SchemaId))
1574   Записывает в FoundSchemaId значение (* Definition)->ParentSchemaIds.Find(ParentSchemaId)
1576 Возвращает FoundSchemaId != nullptr
```

<a id="sym-546627"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 8 · function

```
const TCHAR * UE::Online::LexToString(ESchemaAttributeComparisonOp Comparison)
```

AST · строки 8–23

```
10 Выбор ветви — switch (Comparison)
12   Ветка ESchemaAttributeComparisonOp::Equals
12     Возвращает TEXT("Equals")
13   Ветка ESchemaAttributeComparisonOp::NotEquals
13     Возвращает TEXT("NotEquals")
14   Ветка ESchemaAttributeComparisonOp::GreaterThan
14     Возвращает TEXT("GreaterThan")
15   Ветка ESchemaAttributeComparisonOp::GreaterThanEquals
15     Возвращает TEXT("GreaterThanEquals")
16   Ветка ESchemaAttributeComparisonOp::LessThan
16     Возвращает TEXT("LessThan")
17   Ветка ESchemaAttributeComparisonOp::LessThanEquals
17     Возвращает TEXT("LessThanEquals")
18   Ветка ESchemaAttributeComparisonOp::Near
18     Возвращает TEXT("Near")
19   Ветка ESchemaAttributeComparisonOp::In
19     Возвращает TEXT("In")
20   Ветка default
20     Вызывает checkNoEntry()
21   Ветка ESchemaAttributeComparisonOp::NotIn
21     Возвращает TEXT("NotIn")
```

<a id="sym-546628"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 25 · function

```
void UE::Online::LexFromString(ESchemaAttributeComparisonOp & OutComparison,const TCHAR * InStr)
```

AST · строки 25–64

```
27 Если (FCString::Stricmp(InStr, TEXT("Equals")) == 0)
29   Записывает в OutComparison значение ESchemaAttributeComparisonOp::Equals
31 Иначе
31   Если (FCString::Stricmp(InStr, TEXT("NotEquals")) == 0)
33     Записывает в OutComparison значение ESchemaAttributeComparisonOp::NotEquals
35   Иначе
35     Если (FCString::Stricmp(InStr, TEXT("GreaterThan")) == 0)
37       Записывает в OutComparison значение ESchemaAttributeComparisonOp::GreaterThan
39     Иначе
39       Если (FCString::Stricmp(InStr, TEXT("GreaterThanEquals")) == 0)
41         Записывает в OutComparison значение ESchemaAttributeComparisonOp::GreaterThanEquals
43       Иначе
43         Если (FCString::Stricmp(InStr, TEXT("LessThan")) == 0)
45           Записывает в OutComparison значение ESchemaAttributeComparisonOp::LessThan
47         Иначе
47           Если (FCString::Stricmp(InStr, TEXT("LessThanEquals")) == 0)
49             Записывает в OutComparison значение ESchemaAttributeComparisonOp::LessThanEquals
51           Иначе
51             Если (FCString::Stricmp(InStr, TEXT("Near")) == 0)
53               Записывает в OutComparison значение ESchemaAttributeComparisonOp::Near
55             Иначе
55               Если (FCString::Stricmp(InStr, TEXT("In")) == 0)
57                 Записывает в OutComparison значение ESchemaAttributeComparisonOp::In
59               Иначе
61                 Вызывает checkNoEntry()
62                 Записывает в OutComparison значение ESchemaAttributeComparisonOp::In
```

<a id="sym-546629"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 66 · function

```
const TCHAR * UE::Online::LexToString(ESchemaAttributeVisibility Visibility)
```

AST · строки 66–74

```
68 Выбор ветви — switch (Visibility)
70   Ветка ESchemaAttributeVisibility::Public
70     Возвращает TEXT("Public")
71   Ветка default
71     Вызывает checkNoEntry()
72   Ветка ESchemaAttributeVisibility::Private
72     Возвращает TEXT("Private")
```

<a id="sym-546630"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 76 · function

```
void UE::Online::LexFromString(ESchemaAttributeVisibility & OutVisibility,const TCHAR * InStr)
```

AST · строки 76–91

```
78 Если (FCString::Stricmp(InStr, TEXT("Public")) == 0)
80   Записывает в OutVisibility значение ESchemaAttributeVisibility::Public
82 Иначе
82   Если (FCString::Stricmp(InStr, TEXT("Private")) == 0)
84     Записывает в OutVisibility значение ESchemaAttributeVisibility::Private
86   Иначе
88     Вызывает checkNoEntry()
89     Записывает в OutVisibility значение ESchemaAttributeVisibility::Private
```

<a id="sym-546631"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 93 · function

```
const TCHAR * UE::Online::LexToString(ESchemaAttributeFlags SchemaAttributeFlags)
```

AST · строки 93–104

```
95 Выбор ветви — switch (SchemaAttributeFlags)
97   Ветка default
97     Вызывает checkNoEntry()
98   Ветка ESchemaAttributeFlags::None
98     Возвращает TEXT("None")
99   Ветка ESchemaAttributeFlags::Searchable
99     Возвращает TEXT("Searchable")
100   Ветка ESchemaAttributeFlags::Public
100     Возвращает TEXT("Public")
101   Ветка ESchemaAttributeFlags::Private
101     Возвращает TEXT("Private")
102   Ветка ESchemaAttributeFlags::SchemaCompatibilityId
102     Возвращает TEXT("SchemaCompatibilityId")
```

<a id="sym-546632"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 106 · function

```
void UE::Online::LexFromString(ESchemaAttributeFlags & OutSchemaAttributeFlags,const TCHAR * InStr)
```

AST · строки 106–133

```
108 Если (FCString::Stricmp(InStr, TEXT("None")) == 0)
110   Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::None
112 Иначе
112   Если (FCString::Stricmp(InStr, TEXT("Searchable")) == 0)
114     Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::Searchable
116   Иначе
116     Если (FCString::Stricmp(InStr, TEXT("Public")) == 0)
118       Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::Public
120     Иначе
120       Если (FCString::Stricmp(InStr, TEXT("Private")) == 0)
122         Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::Private
124       Иначе
124         Если (FCString::Stricmp(InStr, TEXT("SchemaCompatibilityId")) == 0)
126           Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::SchemaCompatibilityId
128         Иначе
130           Вызывает checkNoEntry()
131           Записывает в OutSchemaAttributeFlags значение ESchemaAttributeFlags::None
```

<a id="sym-546633"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 135 · function

```
const TCHAR * UE::Online::LexToString(ESchemaAttributeType SchemaAttributeType)
```

AST · строки 135–145

```
137 Выбор ветви — switch (SchemaAttributeType)
139   Ветка default
139     Вызывает checkNoEntry()
140   Ветка ESchemaAttributeType::Bool
140     Возвращает TEXT("Bool")
141   Ветка ESchemaAttributeType::Int64
141     Возвращает TEXT("Int64")
142   Ветка ESchemaAttributeType::Double
142     Возвращает TEXT("Double")
143   Ветка ESchemaAttributeType::String
143     Возвращает TEXT("String")
```

<a id="sym-546634"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 147 · function

```
void UE::Online::LexFromString(ESchemaAttributeType & OutSchemaAttributeType,const TCHAR * InStr)
```

AST · строки 147–171

```
149 Если (FCString::Stricmp(InStr, TEXT("Bool")) == 0)
151   Записывает в OutSchemaAttributeType значение ESchemaAttributeType::Bool
153 Иначе
153   Если (FCString::Stricmp(InStr, TEXT("Int64")) == 0)
155     Записывает в OutSchemaAttributeType значение ESchemaAttributeType::Int64
157   Иначе
157     Если (FCString::Stricmp(InStr, TEXT("Double")) == 0)
159       Записывает в OutSchemaAttributeType значение ESchemaAttributeType::Double
161     Иначе
161       Если (FCString::Stricmp(InStr, TEXT("String")) == 0)
163         Записывает в OutSchemaAttributeType значение ESchemaAttributeType::String
166       Иначе
168         Вызывает checkNoEntry()
169         Записывает в OutSchemaAttributeType значение ESchemaAttributeType::Bool
```

<a id="sym-546635"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 173 · function

```
const TCHAR * UE::Online::LexToString(ESchemaServiceAttributeFlags SchemaAttributeFlags)
```

AST · строки 173–183

```
175 Выбор ветви — switch (SchemaAttributeFlags)
177   Ветка default
177     Вызывает checkNoEntry()
178   Ветка ESchemaServiceAttributeFlags::None
178     Возвращает TEXT("None")
179   Ветка ESchemaServiceAttributeFlags::Searchable
179     Возвращает TEXT("Searchable")
180   Ветка ESchemaServiceAttributeFlags::Public
180     Возвращает TEXT("Public")
181   Ветка ESchemaServiceAttributeFlags::Private
181     Возвращает TEXT("Private")
```

<a id="sym-546636"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 185 · function

```
void UE::Online::LexFromString(ESchemaServiceAttributeFlags & OutSchemaAttributeFlags,const TCHAR * InStr)
```

AST · строки 185–208

```
187 Если (FCString::Stricmp(InStr, TEXT("None")) == 0)
189   Записывает в OutSchemaAttributeFlags значение ESchemaServiceAttributeFlags::None
191 Иначе
191   Если (FCString::Stricmp(InStr, TEXT("Searchable")) == 0)
193     Записывает в OutSchemaAttributeFlags значение ESchemaServiceAttributeFlags::Searchable
195   Иначе
195     Если (FCString::Stricmp(InStr, TEXT("Public")) == 0)
197       Записывает в OutSchemaAttributeFlags значение ESchemaServiceAttributeFlags::Public
199     Иначе
199       Если (FCString::Stricmp(InStr, TEXT("Private")) == 0)
201         Записывает в OutSchemaAttributeFlags значение ESchemaServiceAttributeFlags::Private
203       Иначе
205         Вызывает checkNoEntry()
206         Записывает в OutSchemaAttributeFlags значение ESchemaServiceAttributeFlags::None
```

<a id="sym-546637"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 210 · function

```
const TCHAR * UE::Online::LexToString(ESchemaServiceAttributeSupportedTypeFlags SchemaServiceAttributeTypeFlags)
```

AST · строки 210–220

```
212 Выбор ветви — switch (SchemaServiceAttributeTypeFlags)
214   Ветка default
214     Вызывает checkNoEntry()
215   Ветка ESchemaServiceAttributeSupportedTypeFlags::Bool
215     Возвращает TEXT("Bool")
216   Ветка ESchemaServiceAttributeSupportedTypeFlags::Int64
216     Возвращает TEXT("Int64")
217   Ветка ESchemaServiceAttributeSupportedTypeFlags::Double
217     Возвращает TEXT("Double")
218   Ветка ESchemaServiceAttributeSupportedTypeFlags::String
218     Возвращает TEXT("String")
```

<a id="sym-546638"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 222 · function

```
void UE::Online::LexFromString(ESchemaServiceAttributeSupportedTypeFlags & OutSchemaServiceAttributeTypeFlags,const TCHAR * InStr)
```

AST · строки 222–245

```
224 Если (FCString::Stricmp(InStr, TEXT("Bool")) == 0)
226   Записывает в OutSchemaServiceAttributeTypeFlags значение ESchemaServiceAttributeSupportedTypeFlags::Bool
228 Иначе
228   Если (FCString::Stricmp(InStr, TEXT("Int64")) == 0)
230     Записывает в OutSchemaServiceAttributeTypeFlags значение ESchemaServiceAttributeSupportedTypeFlags::Int64
232   Иначе
232     Если (FCString::Stricmp(InStr, TEXT("Double")) == 0)
234       Записывает в OutSchemaServiceAttributeTypeFlags значение ESchemaServiceAttributeSupportedTypeFlags::Double
236     Иначе
236       Если (FCString::Stricmp(InStr, TEXT("String")) == 0)
238         Записывает в OutSchemaServiceAttributeTypeFlags значение ESchemaServiceAttributeSupportedTypeFlags::String
240       Иначе
242         Вызывает checkNoEntry()
243         Записывает в OutSchemaServiceAttributeTypeFlags значение ESchemaServiceAttributeSupportedTypeFlags::Bool
```

<a id="sym-546639"></a>

## UE::Online::FSchemaVariant::FSchemaVariant

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 247 · function

```
UE::Online::FSchemaVariant::FSchemaVariant(FSchemaVariant && InOther)
```

AST · строки 247–252

```
249 Записывает в VariantData значение MoveTemp(InOther.VariantData)
250 Записывает в VariantType значение InOther.VariantType
251 Записывает в InOther.VariantType значение ESchemaAttributeType::None
```

<a id="sym-546640"></a>

## UE::Online::FSchemaVariant::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 254 · function

```
FSchemaVariant & UE::Online::FSchemaVariant::operator =(FSchemaVariant && InOther)
```

Границы Ctags · строки 254–260

```
256 Записывает в VariantData значение MoveTemp(InOther.VariantData)
257 Записывает в VariantType значение InOther.VariantType
258 Записывает в InOther.VariantType значение ESchemaAttributeType::None
259 Возвращает *this
```

<a id="sym-546641"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 262 · function

```
void UE::Online::FSchemaVariant::Set(const TCHAR * AsString)
```

AST · строки 262–266

```
264 Вызывает VariantData.Emplace<FString>(AsString)
265 Записывает в VariantType значение ESchemaAttributeType::String
```

<a id="sym-546642"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 268 · function

```
void UE::Online::FSchemaVariant::Set(const FString & AsString)
```

AST · строки 268–272

```
270 Вызывает VariantData.Emplace<FString>(AsString)
271 Записывает в VariantType значение ESchemaAttributeType::String
```

<a id="sym-546643"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 274 · function

```
void UE::Online::FSchemaVariant::Set(FString && AsString)
```

AST · строки 274–278

```
276 Вызывает VariantData.Emplace<FString>(MoveTemp(AsString))
277 Записывает в VariantType значение ESchemaAttributeType::String
```

<a id="sym-546644"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 280 · function

```
void UE::Online::FSchemaVariant::Set(int64 AsInt)
```

AST · строки 280–284

```
282 Вызывает VariantData.Emplace<int64>(AsInt)
283 Записывает в VariantType значение ESchemaAttributeType::Int64
```

<a id="sym-546645"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 286 · function

```
void UE::Online::FSchemaVariant::Set(double AsDouble)
```

AST · строки 286–290

```
288 Вызывает VariantData.Emplace<double>(AsDouble)
289 Записывает в VariantType значение ESchemaAttributeType::Double
```

<a id="sym-546646"></a>

## UE::Online::FSchemaVariant::Set

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 292 · function

```
void UE::Online::FSchemaVariant::Set(bool bAsBool)
```

AST · строки 292–296

```
294 Вызывает VariantData.Emplace<bool>(bAsBool)
295 Записывает в VariantType значение ESchemaAttributeType::Bool
```

<a id="sym-546647"></a>

## UE::Online::FSchemaVariant::GetInt64

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 298 · function

```
int64 UE::Online::FSchemaVariant::GetInt64() const
```

AST · строки 298–308

```
300 Если (ensure(VariantType == ESchemaAttributeType::Int64))
302   Возвращает VariantData.Get<int64>()
304 Иначе
306   Возвращает 0
```

<a id="sym-546648"></a>

## UE::Online::FSchemaVariant::GetDouble

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 310 · function

```
double UE::Online::FSchemaVariant::GetDouble() const
```

AST · строки 310–320

```
312 Если (ensure(VariantType == ESchemaAttributeType::Double))
314   Возвращает VariantData.Get<double>()
316 Иначе
318   Возвращает 0
```

<a id="sym-546649"></a>

## UE::Online::FSchemaVariant::GetBoolean

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 322 · function

```
bool UE::Online::FSchemaVariant::GetBoolean() const
```

AST · строки 322–332

```
324 Если (ensure(VariantType == ESchemaAttributeType::Bool))
326   Возвращает VariantData.Get<bool>()
328 Иначе
330   Возвращает 0
```

<a id="sym-546650"></a>

## UE::Online::FSchemaVariant::GetString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 334 · function

```
const FString & UE::Online::FSchemaVariant::GetString() const
```

Границы Ctags · строки 334–345

```
336 Если (ensure(VariantType == ESchemaAttributeType::String))
338   Возвращает VariantData.Get<FString>()
340 Иначе
342   Объявляет — static FString EmptyString;
343   Возвращает EmptyString
```

<a id="sym-546651"></a>

## UE::Online::FSchemaVariant::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 347 · function

```
FString UE::Online::FSchemaVariant::ToLogString() const
```

AST с фрагментами · строки 347–369

```
349 Объявляет — FString ValueString;
351 Если (VariantData.IsType<FString>())
353   Записывает в ValueString значение VariantData.Get<FString>()
355 Иначе
355   Если (VariantData.IsType<int64>())
357     Записывает в ValueString значение FString::Printf(TEXT("%" INT64_FMT), VariantData.Get<int64>())
359   Иначе
359     Если (VariantData.IsType<bool>())
361       Записывает в ValueString значение ::LexToString(VariantData.Get<bool>())
363     Иначе
363       Если (VariantData.IsType<double>())
365         Записывает в ValueString значение FString::Printf(TEXT("%.3f"), VariantData.Get<double>())
368 Возвращает FString::Printf(TEXT("%s:%s"), LexToString(VariantType), *ValueString)
```

<a id="sym-546652"></a>

## UE::Online::FSchemaVariant::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 371 · function

```
bool UE::Online::FSchemaVariant::operator ==(const FSchemaVariant & Other) const
```

AST · строки 371–390

```
373 Если (VariantData.GetIndex() != Other.VariantData.GetIndex())
375   Возвращает false
379 Вызывает check(VariantType == Other.VariantType)
381 Выбор ветви — switch (VariantData.GetIndex())
383   Ветка FVariantType::IndexOfType<FString>()
383     Возвращает VariantData.Get<FString>() == Other.VariantData.Get<FString>()
384   Ветка FVariantType::IndexOfType<int64>()
384     Возвращает VariantData.Get<int64>() == Other.VariantData.Get<int64>()
385   Ветка FVariantType::IndexOfType<double>()
385     Возвращает VariantData.Get<double>() == Other.VariantData.Get<double>()
387   Ветка default
387     Вызывает checkNoEntry()
388   Ветка FVariantType::IndexOfType<bool>()
388     Возвращает VariantData.Get<bool>() == Other.VariantData.Get<bool>()
```

<a id="sym-546653"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 392 · function

```
const FString UE::Online::LexToString(const FLexToStringAdaptor<FSchemaVariant> & Adaptor)
```

Возвращает результат Adaptor.SchemaVariant.ToLogString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает Adaptor.SchemaVariant.ToLogString()
```

<a id="sym-546654"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/SchemaTypes.cpp, строка 397 · function

```
void UE::Online::LexFromString(FSchemaVariant & OutSchemaVariant,const TCHAR * InStr)
```

AST · строки 397–425

```
399 Если (const TCHAR* ValueStr = FCString::Strchr(InStr, ':'))
401   Объявляет — const int32 TypeLen = UE_PTRDIFF_TO_INT32(ValueStr - InStr);
402   Объявляет — const FString TypeStr = FString::ConstructFromPtrSize(InStr, TypeLen);
403   Операция — ValueStr++
405   Вызывает LexFromString(OutSchemaVariant.VariantType, *TypeStr)
406   Выбор ветви — switch (OutSchemaVariant.VariantType)
408     Ветка ESchemaAttributeType::None
409       Записывает в OutSchemaVariant.VariantData значение FSchemaVariant::FVariantType()
410       Выходит из ближайшего цикла или switch — break;
411     Ветка ESchemaAttributeType::Bool
412       Вызывает OutSchemaVariant.VariantData.Emplace<bool>(FCString::ToBool(ValueStr))
413       Выходит из ближайшего цикла или switch — break;
414     Ветка ESchemaAttributeType::Int64
415       Вызывает OutSchemaVariant.VariantData.Emplace<int64>(FCString::Strtoi64(ValueStr, nullptr, 10))
416       Выходит из ближайшего цикла или switch — break;
417     Ветка ESchemaAttributeType::Double
418       Вызывает OutSchemaVariant.VariantData.Emplace<double>(FCString::Atod(ValueStr))
419       Выходит из ближайшего цикла или switch — break;
420     Ветка ESchemaAttributeType::String
421       Вызывает OutSchemaVariant.VariantData.Emplace<FString>(ValueStr)
422       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-546655"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 7 · function

```
const TCHAR * UE::Online::LexToString(ESessionJoinPolicy Value)
```

AST · строки 7–16

```
9 Выбор ветви — switch (Value)
11   Ветка ESessionJoinPolicy::Public
11     Возвращает TEXT("Public")
12   Ветка ESessionJoinPolicy::FriendsOnly
12     Возвращает TEXT("FriendsOnly")
13   Ветка default
13     Вызывает checkNoEntry()
14   Ветка ESessionJoinPolicy::InviteOnly
14     Возвращает TEXT("InviteOnly")
```

<a id="sym-546656"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 18 · function

```
void UE::Online::LexFromString(ESessionJoinPolicy & Value,const TCHAR * InStr)
```

AST · строки 18–37

```
20 Если (FCString::Stricmp(InStr, TEXT("Public")) == 0)
22   Записывает в Value значение ESessionJoinPolicy::Public
24 Иначе
24   Если (FCString::Stricmp(InStr, TEXT("FriendsOnly")) == 0)
26     Записывает в Value значение ESessionJoinPolicy::FriendsOnly
28   Иначе
28     Если (FCString::Stricmp(InStr, TEXT("InviteOnly")) == 0)
30       Записывает в Value значение ESessionJoinPolicy::InviteOnly
32     Иначе
34       Вызывает checkNoEntry()
35       Записывает в Value значение ESessionJoinPolicy::InviteOnly
```

<a id="sym-546657"></a>

## UE::Online::FSessionSettingsUpdate::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 45 · function

```
FSessionSettingsUpdate & UE::Online::FSessionSettingsUpdate::operator +=(FSessionSettingsUpdate && UpdatedValue)
```

Границы Ctags с фрагментами · строки 45–68

```
47 Вызывает MOVE_TOPTIONAL_IF_SET(SchemaName)
48 Вызывает MOVE_TOPTIONAL_IF_SET(NumMaxConnections)
49 Вызывает MOVE_TOPTIONAL_IF_SET(JoinPolicy)
50 Вызывает MOVE_TOPTIONAL_IF_SET(bAllowNewMembers)
52 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSetting>& UpdatedCustomSetting : UpdatedValue.UpdatedCustomSettings)
55   Вызывает RemovedCustomSettings.Remove(UpdatedCustomSetting.Key)
58 Вызывает UpdatedCustomSettings.Append(MoveTemp(UpdatedValue.UpdatedCustomSettings))
60 Перебор — for (FSchemaAttributeId& Key : UpdatedValue.RemovedCustomSettings)
63   Вызывает UpdatedCustomSettings.Remove(Key)
64   Вызывает RemovedCustomSettings.AddUnique(MoveTemp(Key))
67 Возвращает *this
```

<a id="sym-546658"></a>

## UE::Online::FSessionSettings::operator +=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 78 · function

```
FSessionSettings & UE::Online::FSessionSettings::operator +=(const FSessionSettingsChanges & SettingsChanges)
```

Границы Ctags с фрагментами · строки 78–102

```
81 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(SchemaName)
82 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(NumMaxConnections)
83 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(JoinPolicy)
84 Вызывает COPY_TOPTIONAL_VALUE_IF_SET(bAllowNewMembers)
86 Перебор — for (const FSchemaAttributeId& Key : SettingsChanges.RemovedCustomSettings)
88   Вызывает CustomSettings.Remove(Key)
91 Вызывает CustomSettings.Append(SettingsChanges.AddedCustomSettings)
93 Перебор — for (const TPair<FSchemaAttributeId, FCustomSessionSettingUpdate>& SettingEntry : SettingsChanges.ChangedCustomSettings)
95   Если (FCustomSessionSetting* CustomSetting = CustomSettings.Find(SettingEntry.Key))
97     Записывает в (*CustomSetting) значение SettingEntry.Value.NewValue
101 Возвращает *this
```

<a id="sym-546659"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 106 · function

```
const FString UE::Online::ToLogString(const ISession & Session)
```

Возвращает результат Session.ToLogString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Session.ToLogString()
```

<a id="sym-546660"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 111 · function

```
const FString UE::Online::ToLogString(const ISessionInvite & SessionInvite)
```

Возвращает результат SessionInvite.ToLogString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает SessionInvite.ToLogString()
```

<a id="sym-546661"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 116 · function

```
const TCHAR * UE::Online::LexToString(EUISessionJoinRequestedSource UISessionJoinRequestedSource)
```

AST · строки 116–124

```
118 Выбор ветви — switch (UISessionJoinRequestedSource)
120   Ветка EUISessionJoinRequestedSource::FromInvitation
120     Возвращает TEXT("FromInvitation")
121   Ветка default
121     Вызывает checkNoEntry()
122   Ветка EUISessionJoinRequestedSource::Unspecified
122     Возвращает TEXT("Unspecified")
```

<a id="sym-546662"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Private/Online/Sessions.cpp, строка 126 · function

```
void UE::Online::LexFromString(EUISessionJoinRequestedSource & OutUISessionJoinRequestedSource,const TCHAR * InStr)
```

AST · строки 126–141

```
128 Если (FCString::Stricmp(InStr, TEXT("FromInvitation")) == 0)
130   Записывает в OutUISessionJoinRequestedSource значение EUISessionJoinRequestedSource::FromInvitation
132 Иначе
132   Если (FCString::Stricmp(InStr, TEXT("Unspecified")) == 0)
134     Записывает в OutUISessionJoinRequestedSource значение EUISessionJoinRequestedSource::Unspecified
136   Иначе
138     Вызывает checkNoEntry()
139     Записывает в OutUISessionJoinRequestedSource значение EUISessionJoinRequestedSource::Unspecified
```

<a id="sym-546663"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 56 · prototype

```
FString UE::Online::ToLogString(const FAchievementStatDefinition &)
```

[Разбор связанной реализации](symbols-0547.md#sym-546514)

<a id="sym-546664"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 82 · prototype

```
FString UE::Online::ToLogString(const FAchievementDefinition &)
```

[Разбор связанной реализации](symbols-0547.md#sym-546515)

<a id="sym-546665"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 128 · prototype

```
FString UE::Online::ToLogString(const FAchievementState &)
```

[Разбор связанной реализации](symbols-0547.md#sym-546517)

<a id="sym-546666"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 192 · prototype

```
bool UE::Online::operator ==(const FAchievementStateUpdated &,const FAchievementStateUpdated &)
```

[Разбор связанной реализации](symbols-0547.md#sym-546518)

<a id="sym-546667"></a>

## UE::Online::IAchievements::~IAchievements

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 197 · prototype

```
UE::Online::IAchievements::~IAchievements()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546668"></a>

## UE::Online::IAchievements::QueryAchievementDefinitions

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 202 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementDefinitions> UE::Online::IAchievements::QueryAchievementDefinitions(FQueryAchievementDefinitions::Params && Params)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546669"></a>

## UE::Online::IAchievements::GetAchievementIds

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 208 · prototype

```
TOnlineResult<FGetAchievementIds> UE::Online::IAchievements::GetAchievementIds(FGetAchievementIds::Params && Params)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546670"></a>

## UE::Online::IAchievements::GetAchievementDefinition

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 214 · prototype

```
TOnlineResult<FGetAchievementDefinition> UE::Online::IAchievements::GetAchievementDefinition(FGetAchievementDefinition::Params && Params)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546671"></a>

## UE::Online::IAchievements::QueryAchievementStates

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 220 · prototype

```
TOnlineAsyncOpHandle<FQueryAchievementStates> UE::Online::IAchievements::QueryAchievementStates(FQueryAchievementStates::Params && Params)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546672"></a>

## UE::Online::IAchievements::GetAchievementState

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 226 · prototype

```
TOnlineResult<FGetAchievementState> UE::Online::IAchievements::GetAchievementState(FGetAchievementState::Params && Params) const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546673"></a>

## UE::Online::IAchievements::UnlockAchievements

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 232 · prototype

```
TOnlineAsyncOpHandle<FUnlockAchievements> UE::Online::IAchievements::UnlockAchievements(FUnlockAchievements::Params && Params)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546674"></a>

## UE::Online::IAchievements::DisplayAchievementUI

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 237 · prototype

```
TOnlineResult<FDisplayAchievementUI> UE::Online::IAchievements::DisplayAchievementUI(FDisplayAchievementUI::Params && Params)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546675"></a>

## UE::Online::IAchievements::OnAchievementStateUpdated

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Achievements.h, строка 242 · prototype

```
TOnlineEvent<void (const FAchievementStateUpdated &)> UE::Online::IAchievements::OnAchievementStateUpdated()
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546676"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 73 · prototype

```
const TCHAR * UE::Online::LexToString(ELoginStatus Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546519)

<a id="sym-546677"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 74 · prototype

```
bool UE::Online::LexTryParseString(ELoginStatus & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546520)

<a id="sym-546678"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 75 · prototype

```
void UE::Online::LexFromString(ELoginStatus & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546521)

<a id="sym-546679"></a>

## UE::Online::IsOnlineStatus

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 77 · function

```
bool UE::Online::IsOnlineStatus(ELoginStatus LoginStatus)
```

AST · строки 77–80

```
79 Возвращает LoginStatus == ELoginStatus::LoggedIn || LoginStatus == ELoginStatus::LoggedInReducedFunctionality
```

<a id="sym-546680"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 92 · prototype

```
const TCHAR * UE::Online::LexToString(ERemoteAuthTicketAudience Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546522)

<a id="sym-546681"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 93 · prototype

```
bool UE::Online::LexTryParseString(ERemoteAuthTicketAudience & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546523)

<a id="sym-546682"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 94 · prototype

```
void UE::Online::LexFromString(ERemoteAuthTicketAudience & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546524)

<a id="sym-546683"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 108 · prototype

```
const TCHAR * UE::Online::LexToString(EExternalAuthTokenMethod Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546525)

<a id="sym-546684"></a>

## UE::Online::LexTryParseString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 109 · prototype

```
bool UE::Online::LexTryParseString(EExternalAuthTokenMethod & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546526)

<a id="sym-546685"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 110 · prototype

```
void UE::Online::LexFromString(EExternalAuthTokenMethod & OutValue,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546527)

<a id="sym-546686"></a>

## UE::Online::IAuth::~IAuth

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 467 · prototype

```
UE::Online::IAuth::~IAuth()
```

Явное объявление · строки 467–467

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546687"></a>

## UE::Online::IAuth::Login

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 477 · prototype

```
TOnlineAsyncOpHandle<FAuthLogin> UE::Online::IAuth::Login(FAuthLogin::Params && Params)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546688"></a>

## UE::Online::IAuth::Logout

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 482 · prototype

```
TOnlineAsyncOpHandle<FAuthLogout> UE::Online::IAuth::Logout(FAuthLogout::Params && Params)
```

Явное объявление · строки 482–482

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546689"></a>

## UE::Online::IAuth::CreateAccount

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 487 · prototype

```
TOnlineAsyncOpHandle<FAuthCreateAccount> UE::Online::IAuth::CreateAccount(FAuthCreateAccount::Params && Params)
```

Явное объявление · строки 487–487

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546690"></a>

## UE::Online::IAuth::LinkAccount

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 492 · prototype

```
TOnlineAsyncOpHandle<FAuthLinkAccount> UE::Online::IAuth::LinkAccount(FAuthLinkAccount::Params && Params)
```

Явное объявление · строки 492–492

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546691"></a>

## UE::Online::IAuth::ModifyAccountAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 497 · prototype

```
TOnlineAsyncOpHandle<FAuthModifyAccountAttributes> UE::Online::IAuth::ModifyAccountAttributes(FAuthModifyAccountAttributes::Params && Params)
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546692"></a>

## UE::Online::IAuth::QueryExternalServerAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 504 · prototype

```
TOnlineAsyncOpHandle<FAuthQueryExternalServerAuthTicket> UE::Online::IAuth::QueryExternalServerAuthTicket(FAuthQueryExternalServerAuthTicket::Params && Params)
```

Явное объявление · строки 504–504

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546693"></a>

## UE::Online::IAuth::QueryExternalAuthToken

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 511 · prototype

```
TOnlineAsyncOpHandle<FAuthQueryExternalAuthToken> UE::Online::IAuth::QueryExternalAuthToken(FAuthQueryExternalAuthToken::Params && Params)
```

Явное объявление · строки 511–511

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546694"></a>

## UE::Online::IAuth::QueryVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 526 · prototype

```
TOnlineAsyncOpHandle<FAuthQueryVerifiedAuthTicket> UE::Online::IAuth::QueryVerifiedAuthTicket(FAuthQueryVerifiedAuthTicket::Params && Params)
```

Явное объявление · строки 526–526

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546695"></a>

## UE::Online::IAuth::CancelVerifiedAuthTicket

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 533 · prototype

```
TOnlineAsyncOpHandle<FAuthCancelVerifiedAuthTicket> UE::Online::IAuth::CancelVerifiedAuthTicket(FAuthCancelVerifiedAuthTicket::Params && Params)
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546696"></a>

## UE::Online::IAuth::BeginVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 549 · prototype

```
TOnlineAsyncOpHandle<FAuthBeginVerifiedAuthSession> UE::Online::IAuth::BeginVerifiedAuthSession(FAuthBeginVerifiedAuthSession::Params && Params)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546697"></a>

## UE::Online::IAuth::EndVerifiedAuthSession

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 554 · prototype

```
TOnlineAsyncOpHandle<FAuthEndVerifiedAuthSession> UE::Online::IAuth::EndVerifiedAuthSession(FAuthEndVerifiedAuthSession::Params && Params)
```

Явное объявление · строки 554–554

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546698"></a>

## UE::Online::IAuth::GetLocalOnlineUserByOnlineAccountId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 559 · prototype

```
TOnlineResult<FAuthGetLocalOnlineUserByOnlineAccountId> UE::Online::IAuth::GetLocalOnlineUserByOnlineAccountId(FAuthGetLocalOnlineUserByOnlineAccountId::Params && Params) const
```

Явное объявление · строки 559–559

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546699"></a>

## UE::Online::IAuth::GetLocalOnlineUserByPlatformUserId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 564 · prototype

```
TOnlineResult<FAuthGetLocalOnlineUserByPlatformUserId> UE::Online::IAuth::GetLocalOnlineUserByPlatformUserId(FAuthGetLocalOnlineUserByPlatformUserId::Params && Params) const
```

Явное объявление · строки 564–564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546700"></a>

## UE::Online::IAuth::GetAllLocalOnlineUsers

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 569 · prototype

```
TOnlineResult<FAuthGetAllLocalOnlineUsers> UE::Online::IAuth::GetAllLocalOnlineUsers(FAuthGetAllLocalOnlineUsers::Params && Params) const
```

Явное объявление · строки 569–569

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546701"></a>

## UE::Online::IAuth::GetLinkAccountContinuationId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 574 · prototype

```
TOnlineResult<FAuthGetLinkAccountContinuationId> UE::Online::IAuth::GetLinkAccountContinuationId(FAuthGetLinkAccountContinuationId::Params && Params) const
```

Явное объявление · строки 574–574

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546702"></a>

## UE::Online::IAuth::GetRelyingParty

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 579 · prototype

```
TOnlineResult<FAuthGetRelyingParty> UE::Online::IAuth::GetRelyingParty(FAuthGetRelyingParty::Params && Params) const
```

Явное объявление · строки 579–579

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546703"></a>

## UE::Online::IAuth::OnLoginStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 584 · prototype

```
TOnlineEvent<void (const FAuthLoginStatusChanged &)> UE::Online::IAuth::OnLoginStatusChanged()
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546704"></a>

## UE::Online::IAuth::OnPendingAuthExpiration

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 591 · prototype

```
TOnlineEvent<void (const FAuthPendingAuthExpiration &)> UE::Online::IAuth::OnPendingAuthExpiration()
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546705"></a>

## UE::Online::IAuth::OnAccountAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 596 · prototype

```
TOnlineEvent<void (const FAuthAccountAttributesChanged &)> UE::Online::IAuth::OnAccountAttributesChanged()
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546706"></a>

## UE::Online::IAuth::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 601 · prototype

```
bool UE::Online::IAuth::IsLoggedIn(const FAccountId & AccountId) const
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546707"></a>

## UE::Online::IAuth::IsLoggedIn

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Auth.h, строка 606 · prototype

```
bool UE::Online::IAuth::IsLoggedIn(const FPlatformUserId & PlatformUserId) const
```

Явное объявление · строки 606–606

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546708"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 30 · prototype

```
const TCHAR * UE::Online::LexToString(EOfferType Status)
```

[Разбор связанной реализации](symbols-0547.md#sym-546528)

<a id="sym-546709"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 31 · prototype

```
void UE::Online::LexFromString(EOfferType & OutStatus,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546529)

<a id="sym-546710"></a>

## UE::Online::ICommerce::~ICommerce

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 322 · prototype

```
UE::Online::ICommerce::~ICommerce()
```

Явное объявление · строки 322–322

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546711"></a>

## UE::Online::ICommerce::QueryOffers

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 325 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffers> UE::Online::ICommerce::QueryOffers(FCommerceQueryOffers::Params && Params)
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546712"></a>

## UE::Online::ICommerce::QueryOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 328 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryOffersById> UE::Online::ICommerce::QueryOffersById(FCommerceQueryOffersById::Params && Params)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546713"></a>

## UE::Online::ICommerce::GetOffers

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 331 · prototype

```
TOnlineResult<FCommerceGetOffers> UE::Online::ICommerce::GetOffers(FCommerceGetOffers::Params && Params)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546714"></a>

## UE::Online::ICommerce::GetOffersById

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 334 · prototype

```
TOnlineResult<FCommerceGetOffersById> UE::Online::ICommerce::GetOffersById(FCommerceGetOffersById::Params && Params)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546715"></a>

## UE::Online::ICommerce::ShowStoreUI

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 337 · prototype

```
TOnlineAsyncOpHandle<FCommerceShowStoreUI> UE::Online::ICommerce::ShowStoreUI(FCommerceShowStoreUI::Params && Params)
```

Явное объявление · строки 337–337

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546716"></a>

## UE::Online::ICommerce::Checkout

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 340 · prototype

```
TOnlineAsyncOpHandle<FCommerceCheckout> UE::Online::ICommerce::Checkout(FCommerceCheckout::Params && Params)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546717"></a>

## UE::Online::ICommerce::QueryTransactionEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 343 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryTransactionEntitlements> UE::Online::ICommerce::QueryTransactionEntitlements(FCommerceQueryTransactionEntitlements::Params && Params)
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546718"></a>

## UE::Online::ICommerce::QueryEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 346 · prototype

```
TOnlineAsyncOpHandle<FCommerceQueryEntitlements> UE::Online::ICommerce::QueryEntitlements(FCommerceQueryEntitlements::Params && Params)
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546719"></a>

## UE::Online::ICommerce::GetEntitlements

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 349 · prototype

```
TOnlineResult<FCommerceGetEntitlements> UE::Online::ICommerce::GetEntitlements(FCommerceGetEntitlements::Params && Params)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546720"></a>

## UE::Online::ICommerce::RedeemEntitlement

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 352 · prototype

```
TOnlineAsyncOpHandle<FCommerceRedeemEntitlement> UE::Online::ICommerce::RedeemEntitlement(FCommerceRedeemEntitlement::Params && Params)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546721"></a>

## UE::Online::ICommerce::RetrieveS2SToken

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 355 · prototype

```
TOnlineAsyncOpHandle<FCommerceRetrieveS2SToken> UE::Online::ICommerce::RetrieveS2SToken(FCommerceRetrieveS2SToken::Params && Params)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546722"></a>

## UE::Online::ICommerce::OnPurchaseCompleted

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Commerce.h, строка 358 · prototype

```
TOnlineEvent<void (const FCommerceOnPurchaseComplete &)> UE::Online::ICommerce::OnPurchaseCompleted()
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546723"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Connectivity.h, строка 22 · prototype

```
const TCHAR * UE::Online::LexToString(EOnlineServicesConnectionStatus Status)
```

[Разбор связанной реализации](symbols-0547.md#sym-546530)

<a id="sym-546724"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Connectivity.h, строка 23 · prototype

```
void UE::Online::LexFromString(EOnlineServicesConnectionStatus & OutStatus,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546531)

<a id="sym-546725"></a>

## UE::Online::IConnectivity::~IConnectivity

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Connectivity.h, строка 58 · prototype

```
UE::Online::IConnectivity::~IConnectivity()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546726"></a>

## UE::Online::IConnectivity::GetConnectionStatus

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Connectivity.h, строка 63 · prototype

```
TOnlineResult<FGetConnectionStatus> UE::Online::IConnectivity::GetConnectionStatus(FGetConnectionStatus::Params && Params)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546727"></a>

## UE::Online::IConnectivity::OnConnectionStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Connectivity.h, строка 68 · prototype

```
TOnlineEvent<void (const FConnectionStatusChanged &)> UE::Online::IConnectivity::OnConnectionStatusChanged()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546728"></a>

## UE::Online::IExternalUI::~IExternalUI

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/ExternalUI.h, строка 61 · prototype

```
UE::Online::IExternalUI::~IExternalUI()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546729"></a>

## UE::Online::IExternalUI::ShowLoginUI

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/ExternalUI.h, строка 66 · prototype

```
TOnlineAsyncOpHandle<FExternalUIShowLoginUI> UE::Online::IExternalUI::ShowLoginUI(FExternalUIShowLoginUI::Params && Params)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546730"></a>

## UE::Online::IExternalUI::ShowFriendsUI

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/ExternalUI.h, строка 71 · prototype

```
TOnlineAsyncOpHandle<FExternalUIShowFriendsUI> UE::Online::IExternalUI::ShowFriendsUI(FExternalUIShowFriendsUI::Params && Params)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546731"></a>

## UE::Online::IExternalUI::OnExternalUIStatusChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/ExternalUI.h, строка 76 · prototype

```
TOnlineEvent<void (const FExternalUIStatusChanged &)> UE::Online::IExternalUI::OnExternalUIStatusChanged()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546732"></a>

## UE::Online::ILeaderboards::~ILeaderboards

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Leaderboards.h, строка 100 · prototype

```
UE::Online::ILeaderboards::~ILeaderboards()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546733"></a>

## UE::Online::ILeaderboards::ReadEntriesForUsers

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Leaderboards.h, строка 105 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesForUsers> UE::Online::ILeaderboards::ReadEntriesForUsers(FReadEntriesForUsers::Params && Params)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546734"></a>

## UE::Online::ILeaderboards::ReadEntriesAroundRank

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Leaderboards.h, строка 110 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundRank> UE::Online::ILeaderboards::ReadEntriesAroundRank(FReadEntriesAroundRank::Params && Params)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546735"></a>

## UE::Online::ILeaderboards::ReadEntriesAroundUser

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Leaderboards.h, строка 117 · prototype

```
TOnlineAsyncOpHandle<FReadEntriesAroundUser> UE::Online::ILeaderboards::ReadEntriesAroundUser(FReadEntriesAroundUser::Params && Params)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546736"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 29 · prototype

```
const TCHAR * UE::Online::LexToString(ELobbyJoinPolicy Policy)
```

[Разбор связанной реализации](symbols-0547.md#sym-546532)

<a id="sym-546737"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 30 · prototype

```
void UE::Online::LexFromString(ELobbyJoinPolicy & OutPolicy,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546533)

<a id="sym-546738"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 49 · prototype

```
const TCHAR * UE::Online::LexToString(ELobbyMemberLeaveReason LeaveReason)
```

[Разбор связанной реализации](symbols-0547.md#sym-546534)

<a id="sym-546739"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 50 · prototype

```
void UE::Online::LexFromString(ELobbyMemberLeaveReason & OutLeaveReason,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546535)

<a id="sym-546740"></a>

## UE::Online::SortLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 83 · prototype

```
void UE::Online::SortLobbies(const TArray<FFindLobbySearchFilter> & Filters,TArray<TSharedRef<const FLobby>> & Lobbies)
```

[Разбор связанной реализации](symbols-0547.md#sym-546538)

<a id="sym-546741"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 604 · prototype

```
const TCHAR * UE::Online::LexToString(EUILobbyJoinRequestedSource UILobbyJoinRequestedSource)
```

[Разбор связанной реализации](symbols-0547.md#sym-546536)

<a id="sym-546742"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 605 · prototype

```
void UE::Online::LexFromString(EUILobbyJoinRequestedSource & OutUILobbyJoinRequestedSource,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546537)

<a id="sym-546743"></a>

## UE::Online::ILobbies::~ILobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 623 · prototype

```
UE::Online::ILobbies::~ILobbies()
```

Явное объявление · строки 623–623

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546744"></a>

## UE::Online::ILobbies::CreateLobby

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 634 · prototype

```
TOnlineAsyncOpHandle<FCreateLobby> UE::Online::ILobbies::CreateLobby(FCreateLobby::Params && Params)
```

Явное объявление · строки 634–634

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546745"></a>

## UE::Online::ILobbies::FindLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 642 · prototype

```
TOnlineAsyncOpHandle<FFindLobbies> UE::Online::ILobbies::FindLobbies(FFindLobbies::Params && Params)
```

Явное объявление · строки 642–642

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546746"></a>

## UE::Online::ILobbies::RestoreLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 650 · prototype

```
TOnlineAsyncOpHandle<FRestoreLobbies> UE::Online::ILobbies::RestoreLobbies(FRestoreLobbies::Params && Params)
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546747"></a>

## UE::Online::ILobbies::JoinLobby

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 658 · prototype

```
TOnlineAsyncOpHandle<FJoinLobby> UE::Online::ILobbies::JoinLobby(FJoinLobby::Params && Params)
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546748"></a>

## UE::Online::ILobbies::LeaveLobby

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 666 · prototype

```
TOnlineAsyncOpHandle<FLeaveLobby> UE::Online::ILobbies::LeaveLobby(FLeaveLobby::Params && Params)
```

Явное объявление · строки 666–666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546749"></a>

## UE::Online::ILobbies::InviteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 674 · prototype

```
TOnlineAsyncOpHandle<FInviteLobbyMember> UE::Online::ILobbies::InviteLobbyMember(FInviteLobbyMember::Params && Params)
```

Явное объявление · строки 674–674

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546750"></a>

## UE::Online::ILobbies::DeclineLobbyInvitation

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 682 · prototype

```
TOnlineAsyncOpHandle<FDeclineLobbyInvitation> UE::Online::ILobbies::DeclineLobbyInvitation(FDeclineLobbyInvitation::Params && Params)
```

Явное объявление · строки 682–682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546751"></a>

## UE::Online::ILobbies::KickLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 690 · prototype

```
TOnlineAsyncOpHandle<FKickLobbyMember> UE::Online::ILobbies::KickLobbyMember(FKickLobbyMember::Params && Params)
```

Явное объявление · строки 690–690

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546752"></a>

## UE::Online::ILobbies::PromoteLobbyMember

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 699 · prototype

```
TOnlineAsyncOpHandle<FPromoteLobbyMember> UE::Online::ILobbies::PromoteLobbyMember(FPromoteLobbyMember::Params && Params)
```

Явное объявление · строки 699–699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546753"></a>

## UE::Online::ILobbies::ModifyLobbySchema

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 712 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbySchema> UE::Online::ILobbies::ModifyLobbySchema(FModifyLobbySchema::Params && Params)
```

Явное объявление · строки 712–712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546754"></a>

## UE::Online::ILobbies::ModifyLobbyJoinPolicy

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 721 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyJoinPolicy> UE::Online::ILobbies::ModifyLobbyJoinPolicy(FModifyLobbyJoinPolicy::Params && Params)
```

Явное объявление · строки 721–721

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546755"></a>

## UE::Online::ILobbies::ModifyLobbyAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 731 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyAttributes> UE::Online::ILobbies::ModifyLobbyAttributes(FModifyLobbyAttributes::Params && Params)
```

Явное объявление · строки 731–731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546756"></a>

## UE::Online::ILobbies::ModifyLobbyMemberAttributes

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 741 · prototype

```
TOnlineAsyncOpHandle<FModifyLobbyMemberAttributes> UE::Online::ILobbies::ModifyLobbyMemberAttributes(FModifyLobbyMemberAttributes::Params && Params)
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546757"></a>

## UE::Online::ILobbies::GetPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 752 · prototype

```
TOnlineResult<FGetPresenceLobby> UE::Online::ILobbies::GetPresenceLobby(FGetPresenceLobby::Params && Params)
```

Явное объявление · строки 752–752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546758"></a>

## UE::Online::ILobbies::IsPresenceLobby

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 760 · prototype

```
TOnlineResult<FIsPresenceLobby> UE::Online::ILobbies::IsPresenceLobby(FIsPresenceLobby::Params && Params)
```

Явное объявление · строки 760–760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546759"></a>

## UE::Online::ILobbies::GetJoinedLobbies

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 768 · prototype

```
TOnlineResult<FGetJoinedLobbies> UE::Online::ILobbies::GetJoinedLobbies(FGetJoinedLobbies::Params && Params)
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546760"></a>

## UE::Online::ILobbies::GetReceivedInvitations

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 776 · prototype

```
TOnlineResult<FGetReceivedInvitations> UE::Online::ILobbies::GetReceivedInvitations(FGetReceivedInvitations::Params && Params)
```

Явное объявление · строки 776–776

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546761"></a>

## UE::Online::ILobbies::OnLobbyJoined

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 787 · prototype

```
TOnlineEvent<void (const FLobbyJoined &)> UE::Online::ILobbies::OnLobbyJoined()
```

Явное объявление · строки 787–787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546762"></a>

## UE::Online::ILobbies::OnLobbyLeft

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 794 · prototype

```
TOnlineEvent<void (const FLobbyLeft &)> UE::Online::ILobbies::OnLobbyLeft()
```

Явное объявление · строки 794–794

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546763"></a>

## UE::Online::ILobbies::OnLobbyMemberJoined

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 803 · prototype

```
TOnlineEvent<void (const FLobbyMemberJoined &)> UE::Online::ILobbies::OnLobbyMemberJoined()
```

Явное объявление · строки 803–803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546764"></a>

## UE::Online::ILobbies::OnLobbyMemberLeft

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 810 · prototype

```
TOnlineEvent<void (const FLobbyMemberLeft &)> UE::Online::ILobbies::OnLobbyMemberLeft()
```

Явное объявление · строки 810–810

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546765"></a>

## UE::Online::ILobbies::OnLobbyLeaderChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 817 · prototype

```
TOnlineEvent<void (const FLobbyLeaderChanged &)> UE::Online::ILobbies::OnLobbyLeaderChanged()
```

Явное объявление · строки 817–817

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546766"></a>

## UE::Online::ILobbies::OnLobbySchemaChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 824 · prototype

```
TOnlineEvent<void (const FLobbySchemaChanged &)> UE::Online::ILobbies::OnLobbySchemaChanged()
```

Явное объявление · строки 824–824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546767"></a>

## UE::Online::ILobbies::OnLobbyAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 831 · prototype

```
TOnlineEvent<void (const FLobbyAttributesChanged &)> UE::Online::ILobbies::OnLobbyAttributesChanged()
```

Явное объявление · строки 831–831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546768"></a>

## UE::Online::ILobbies::OnLobbyMemberAttributesChanged

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 838 · prototype

```
TOnlineEvent<void (const FLobbyMemberAttributesChanged &)> UE::Online::ILobbies::OnLobbyMemberAttributesChanged()
```

Явное объявление · строки 838–838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546769"></a>

## UE::Online::ILobbies::OnLobbyInvitationAdded

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 845 · prototype

```
TOnlineEvent<void (const FLobbyInvitationAdded &)> UE::Online::ILobbies::OnLobbyInvitationAdded()
```

Явное объявление · строки 845–845

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546770"></a>

## UE::Online::ILobbies::OnLobbyInvitationRemoved

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 852 · prototype

```
TOnlineEvent<void (const FLobbyInvitationRemoved &)> UE::Online::ILobbies::OnLobbyInvitationRemoved()
```

Явное объявление · строки 852–852

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546771"></a>

## UE::Online::ILobbies::OnUILobbyJoinRequested

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Lobbies.h, строка 859 · prototype

```
TOnlineEvent<void (const FUILobbyJoinRequested &)> UE::Online::ILobbies::OnUILobbyJoinRequested()
```

Явное объявление · строки 859–859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546772"></a>

## UE::Online::Private::CAsSharedCallable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 20 · prototype

```
decltype(Object->AsShared ()) UE::Online::Private::CAsSharedCallable::Requires(T && Object)
```

Реализация для этой записи пока не установлена.

<a id="sym-546773"></a>

## UE::Online::Private::TSharedPtrHelper2::GetWeak

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 55 · function

```
WeakPtrType UE::Online::Private::TSharedPtrHelper2::GetWeak(T Ptr)
```

Возвращает результат Ptr->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает Ptr->AsShared()
```

<a id="sym-546774"></a>

## UE::Online::Private::TSharedPtrHelper2::GetWeak

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 64 · function

```
WeakPtrType UE::Online::Private::TSharedPtrHelper2::GetWeak(const TSharedPtr<T,SPMode> & Ptr)
```

AST · строки 64–64

```
64 Возвращает Ptr
```

<a id="sym-546775"></a>

## UE::Online::Private::TSharedPtrHelper2::GetWeak

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 73 · function

```
WeakPtrType UE::Online::Private::TSharedPtrHelper2::GetWeak(const TSharedRef<T,SPMode> & Ptr)
```

AST · строки 73–73

```
73 Возвращает Ptr
```

<a id="sym-546776"></a>

## UE::Online::Private::ConstructFunctionDelegate

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 92 · function

```
TDelegate<DelegateSignature> UE::Online::Private::ConstructFunctionDelegate(CallableType && Callable,VarTypes &&...Vars)
```

AST · строки 92–102

```
94 Если (std::is_function_v<std::remove_reference_t<std::remove_pointer_t<CallableType>>>)
96   Возвращает TDelegate<DelegateSignature>::CreateStatic(Forward<CallableType>(Callable), Forward<VarTypes>(Vars)...)
98 Иначе
100   Возвращает TDelegate<DelegateSignature>::CreateLambda(Forward<CallableType>(Callable), Forward<VarTypes>(Vars)...)
```

<a id="sym-546777"></a>

## UE::Online::Private::ConstructObjectDelegate

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 105 · function

```
TDelegate<DelegateSignature> UE::Online::Private::ConstructObjectDelegate(ObjectType Object,CallableType && Callable,VarTypes &&...Vars)
```

AST · строки 105–156

```
107 Если (std::is_member_function_pointer_v<CallableType>)
109   Если (std::is_convertible_v<ObjectType, const UObjectBase*>)
111     Возвращает TDelegate<DelegateSignature>::CreateUObject(Object, Forward<decltype(Callable)>(Callable), Forward<VarTypes>(Vars)...)
113   Иначе
113     Если (TSharedPtrHelper<ObjectType>::bIsSharedPtr)
115       Если (TSharedPtrHelper<ObjectType>::bIsThreadSafe)
117         Возвращает TDelegate<DelegateSignature>::CreateThreadSafeSP(Object, Callable, Forward<VarTypes>(Vars)...)
119       Иначе
121         Возвращает TDelegate<DelegateSignature>::CreateSP(Object, Callable, Forward<VarTypes>(Vars)...)
124     Иначе
126       Возвращает TDelegate<DelegateSignature>::CreateRaw(Object, Callable, Forward<VarTypes>(Vars)...)
129 Иначе
131   Если (std::is_convertible_v<ObjectType, const UObjectBase*>)
133     Если (std::is_same_v<FName, std::remove_cv_t<CallableType>>)
135       Возвращает TDelegate<DelegateSignature>::CreateUFunction(Object, Callable, Forward<VarTypes>(Vars)...)
137     Иначе
139       Возвращает TDelegate<DelegateSignature>::CreateWeakLambda(Object, Callable, Forward<VarTypes>(Vars)...)
142   Иначе
144     Операция — static_assert(TSharedPtrHelper<ObjectType>::bIsSharedPtr, "When using non pointer to member functions, the first parameter can only be a UObject*, TSharedRef, or pointer to a class that derives from TSharedFromThis");
145     Объявляет — auto InnerDelegate = ConstructFunctionDelegate<DelegateSignature>(Callable, Forward<VarTypes>(Vars)...);
146     Возвращает TDelegate<DelegateSignature>::CreateLambda([WeakObject = TSharedPtrHelper<ObjectType>::GetWeak(Object), Delegate = MoveTemp(InnerDelegate)](auto&&... Params) { auto StrongObject = WeakObject.Pin(); if (StrongObject.IsValid()) { Delegate.ExecuteIfBound(Forward<decltype(Params)>(Params)...); } })
```

<a id="sym-546778"></a>

## UE::Online::Private::ConstructObjectDelegate::__anon2b958ff10102

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 147 · function

```
UE::Online::Private::ConstructObjectDelegate::__anon2b958ff10102(auto&&... Params)
```

Лямбда AST · строки 147–153

```
146 Захват лямбды — [WeakObject = TSharedPtrHelper<ObjectType>::GetWeak(Object), Delegate = MoveTemp(InnerDelegate)]
148 Объявляет — auto StrongObject = WeakObject.Pin();
149 Если (StrongObject.IsValid())
151   Вызывает Delegate.ExecuteIfBound(Forward<decltype(Params)>(Params)...)
```

<a id="sym-546779"></a>

## UE::Online::Private::ConstructDelegate

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 159 · function

```
TDelegate<DelegateSignature> UE::Online::Private::ConstructDelegate(ObjectOrCallableType && ObjectOrCallable,VarTypes &&...Vars)
```

AST · строки 159–169

```
161 Если ((std::is_pointer_v<std::remove_reference_t<ObjectOrCallableType>> && !std::is_function_v<std::remove_reference_t<std::remove_pointer_t<ObjectOrCallableType>>>) || TSharedPtrHelper<std::remove_reference_t<ObjectOrCallableType>>::bIsSharedPtr)
163   Возвращает ConstructObjectDelegate<DelegateSignature>(Forward<ObjectOrCallableType>(ObjectOrCallable), Forward<VarTypes>(Vars)...)
165 Иначе
167   Возвращает ConstructFunctionDelegate<DelegateSignature>(Forward<ObjectOrCallableType>(ObjectOrCallable), Forward<VarTypes>(Vars)...)
```

<a id="sym-546780"></a>

## UE::Online::TOnlineCallback::Bind

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 193 · function

```
void UE::Online::TOnlineCallback::Bind(ConstructDelegateParamTypes &&...Params)
```

AST · строки 193–196

```
195 Записывает в Delegate значение Private::ConstructDelegate<DelegateSignature>(Forward<ConstructDelegateParamTypes>(Params)...)
```

<a id="sym-546781"></a>

## UE::Online::TOnlineCallback::Unbind

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 201 · function

```
void UE::Online::TOnlineCallback::Unbind()
```

Передаёт управление Delegate.Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Delegate.Unbind()
```

<a id="sym-546782"></a>

## UE::Online::TOnlineCallback::ExecuteIfBound

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 209 · function

```
void UE::Online::TOnlineCallback::ExecuteIfBound(ParamTypes &&...Params)
```

AST · строки 209–212

```
211 Вызывает Delegate.ExecuteIfBound(Forward<ParamTypes>(Params)...)
```

<a id="sym-546783"></a>

## UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 224 · prototype

```
UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546784"></a>

## UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 225 · function

```
UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle(FOnlineEventDelegateHandle && Other)
```

AST · строки 225–228

```
227 Записывает в DelegateUnbinder значение MoveTemp(Other.DelegateUnbinder)
```

<a id="sym-546785"></a>

## UE::Online::FOnlineEventDelegateHandle::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 230 · function

```
FOnlineEventDelegateHandle & UE::Online::FOnlineEventDelegateHandle::operator =(FOnlineEventDelegateHandle && Other)
```

Границы Ctags · строки 230–235

```
232 Вызывает Unbind()
233 Записывает в DelegateUnbinder значение MoveTemp(Other.DelegateUnbinder)
234 Возвращает *this
```

<a id="sym-546786"></a>

## UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 241 · function

```
UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle(FDelegateHandle Handle,TSharedRef<TMulticastDelegate<DelegateSignature>> & DelegateRef)
```

AST · строки 241–252

```
243 Записывает в DelegateUnbinder значение [Handle, DelegateWeakPtr = TWeakPtr<TMulticastDelegate<DelegateSignature>>(DelegateRef)]() { TSharedPtr<TMulticastDelegate<DelegateSignature>> DelegateSP = DelegateWeakPtr.Pin(); if (DelegateSP) { check(IsInGameThread()); DelegateSP->Remove(Handle); } }
```

<a id="sym-546787"></a>

## UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle::__anon2b958ff10202

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 244 · function

```
UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle::__anon2b958ff10202()
```

Лямбда AST · строки 244–251

```
243 Захват лямбды — [Handle, DelegateWeakPtr = TWeakPtr<TMulticastDelegate<DelegateSignature>>(DelegateRef)]
245 Объявляет — TSharedPtr<TMulticastDelegate<DelegateSignature>> DelegateSP = DelegateWeakPtr.Pin();
246 Если (DelegateSP)
248   Вызывает check(IsInGameThread())
249   Вызывает DelegateSP->Remove(Handle)
```

<a id="sym-546788"></a>

## UE::Online::FOnlineEventDelegateHandle::~FOnlineEventDelegateHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 257 · function

```
UE::Online::FOnlineEventDelegateHandle::~FOnlineEventDelegateHandle()
```

Передаёт управление Unbind без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает Unbind()
```

<a id="sym-546789"></a>

## UE::Online::FOnlineEventDelegateHandle::Unbind

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 265 · function

```
void UE::Online::FOnlineEventDelegateHandle::Unbind()
```

AST · строки 265–272

```
267 Если (DelegateUnbinder)
269   Вызывает DelegateUnbinder()
270   Записывает в DelegateUnbinder значение nullptr
```

<a id="sym-546790"></a>

## UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 275 · prototype

```
UE::Online::FOnlineEventDelegateHandle::FOnlineEventDelegateHandle(const FOnlineEventDelegateHandle &)
```

Явное объявление · строки 275–275

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546791"></a>

## UE::Online::FOnlineEventDelegateHandle::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 276 · prototype

```
FOnlineEventDelegateHandle & UE::Online::FOnlineEventDelegateHandle::operator =(const FOnlineEventDelegateHandle &)
```

Явное объявление · строки 276–276

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-546792"></a>

## UE::Online::TOnlineEventCallable::TOnlineEventCallable

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 300 · function

```
UE::Online::TOnlineEventCallable::TOnlineEventCallable()
```

AST · строки 300–303

```
301 Инициализирует — : DelegateRef(MakeShared<TMulticastDelegate<DelegateSignature>>())
302 Пустое тело функции.
```

<a id="sym-546793"></a>

## UE::Online::TOnlineEventCallable::Add

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 309 · function

```
FOnlineEventDelegateHandle UE::Online::TOnlineEventCallable::Add(ConstructDelegateParamTypes &&...Params)
```

AST · строки 309–313

```
311 Объявляет — FDelegateHandle Handle = DelegateRef->Add(Private::ConstructDelegate<DelegateSignature>(Forward<ConstructDelegateParamTypes>(Params)...));
312 Возвращает FOnlineEventDelegateHandle(Handle, DelegateRef)
```

<a id="sym-546794"></a>

## UE::Online::TOnlineEventCallable::Clear

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 315 · function

```
void UE::Online::TOnlineEventCallable::Clear()
```

Передаёт управление DelegateRef->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 315–318

```
317 Вызывает DelegateRef->Clear()
```

<a id="sym-546795"></a>

## UE::Online::TOnlineEventCallable::Broadcast

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 323 · function

```
void UE::Online::TOnlineEventCallable::Broadcast(ParamTypes &&...Params)
```

AST · строки 323–326

```
325 Вызывает DelegateRef->Broadcast(Forward<ParamTypes>(Params)...)
```

<a id="sym-546796"></a>

## UE::Online::TOnlineEvent::TOnlineEvent

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 342 · function

```
UE::Online::TOnlineEvent::TOnlineEvent(TOnlineEventCallable<DelegateSignature> & InEvent)
```

AST · строки 342–345

```
343 Инициализирует — : Event(InEvent)
344 Пустое тело функции.
```

<a id="sym-546797"></a>

## UE::Online::TOnlineEvent::Add

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 351 · function

```
FOnlineEventDelegateHandle UE::Online::TOnlineEvent::Add(ConstructDelegateParamTypes &&...Params)
```

AST · строки 351–354

```
353 Возвращает Event.Add(Forward<ConstructDelegateParamTypes>(Params)...)
```

<a id="sym-546798"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 370 · function

```
const TCHAR * UE::Online::LexToString(EAsyncOpState Value)
```

AST · строки 370–382

```
372 Выбор ветви — switch (Value)
374   Ветка EAsyncOpState::Queued
374     Возвращает TEXT("Queued")
375   Ветка EAsyncOpState::Running
375     Возвращает TEXT("Running")
376   Ветка EAsyncOpState::RetryQueued
376     Возвращает TEXT("RetryQueued")
377   Ветка EAsyncOpState::Complete
377     Возвращает TEXT("Complete")
378   Ветка EAsyncOpState::Cancelled
378     Возвращает TEXT("Cancelled")
379   Ветка default
379     Вызывает checkNoEntry()
380   Ветка EAsyncOpState::Invalid
380     Возвращает TEXT("Invalid")
```

<a id="sym-546799"></a>

## UE::Online::IOnlineAsyncOp::~IOnlineAsyncOp

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 387 · prototype

```
UE::Online::IOnlineAsyncOp::~IOnlineAsyncOp()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546800"></a>

## UE::Online::IOnlineAsyncOp::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 389 · prototype

```
void UE::Online::IOnlineAsyncOp::Cancel()
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546801"></a>

## UE::Online::IOnlineAsyncOp::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 390 · prototype

```
EAsyncOpState UE::Online::IOnlineAsyncOp::GetState() const
```

Явное объявление · строки 390–390

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546802"></a>

## UE::Online::IOnlineAsyncOp::DetachHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 391 · prototype

```
void UE::Online::IOnlineAsyncOp::DetachHandle(class IAsyncHandle * Handle)
```

Явное объявление · строки 391–391

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546803"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::~IOnlineAsyncOpSharedState

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 423 · prototype

```
UE::Online::Private::IOnlineAsyncOpSharedState::~IOnlineAsyncOpSharedState()
```

Явное объявление · строки 423–423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546804"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 424 · prototype

```
void UE::Online::Private::IOnlineAsyncOpSharedState::Cancel(const FOnlineError & Reason)
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546805"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 425 · prototype

```
EAsyncOpState UE::Online::Private::IOnlineAsyncOpSharedState::GetState() const
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546806"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::SetOnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 426 · prototype

```
void UE::Online::Private::IOnlineAsyncOpSharedState::SetOnProgress(TDelegate<void (const FAsyncProgress &)> && Delegate)
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546807"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::SetOnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 427 · prototype

```
void UE::Online::Private::IOnlineAsyncOpSharedState::SetOnWillRetry(TDelegate<void (TOnlineAsyncOpHandle<OpType> &,const FWillRetry &)> && Delegate)
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546808"></a>

## UE::Online::Private::IOnlineAsyncOpSharedState::SetOnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 428 · prototype

```
void UE::Online::Private::IOnlineAsyncOpSharedState::SetOnComplete(TDelegate<void (const TOnlineResult<OpType> &)> && Delegate)
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546809"></a>

## UE::Online::TOnlineAsyncOpHandle::TOnlineAsyncOpHandle

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 442 · function

```
UE::Online::TOnlineAsyncOpHandle::TOnlineAsyncOpHandle(TSharedRef<Private::IOnlineAsyncOpSharedState<OpType>> && InSharedState)
```

AST · строки 442–445

```
443 Инициализирует — : State(MoveTemp(InSharedState))
444 Пустое тело функции.
```

<a id="sym-546810"></a>

## UE::Online::TOnlineAsyncOpHandle::OnProgress

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 460 · function

```
TOnlineAsyncOpHandle & UE::Online::TOnlineAsyncOpHandle::OnProgress(ArgTypes &&...Args)
```

Границы Ctags · строки 460–465

```
462 Вызывает State->SetOnProgress(Private::ConstructDelegate<void(const FAsyncProgress&)>(Forward<ArgTypes>(Args)...))
464 Возвращает *this
```

<a id="sym-546811"></a>

## UE::Online::TOnlineAsyncOpHandle::OnWillRetry

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 474 · function

```
TOnlineAsyncOpHandle & UE::Online::TOnlineAsyncOpHandle::OnWillRetry(ArgTypes &&...Args)
```

Границы Ctags · строки 474–479

```
476 Вызывает State->SetOnWillRetry(Private::ConstructDelegate<void(TOnlineAsyncOpHandle<OpType>&, const FWillRetry&)>(Forward<ArgTypes>(Args)...))
478 Возвращает *this
```

<a id="sym-546812"></a>

## UE::Online::TOnlineAsyncOpHandle::OnComplete

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 488 · function

```
TOnlineAsyncOpHandle & UE::Online::TOnlineAsyncOpHandle::OnComplete(ArgTypes &&...Args)
```

Границы Ctags · строки 488–493

```
490 Вызывает State->SetOnComplete(Private::ConstructDelegate<void(const TOnlineResult<OpType>&)>(Forward<ArgTypes>(Args)...))
492 Возвращает *this
```

<a id="sym-546813"></a>

## UE::Online::TOnlineAsyncOpHandle::Cancel

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 500 · function

```
void UE::Online::TOnlineAsyncOpHandle::Cancel(const FOnlineError & Reason=Errors::Cancelled ())
```

Передаёт управление State->Cancel с аргументами Reason. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает State->Cancel(Reason)
```

<a id="sym-546814"></a>

## UE::Online::TOnlineAsyncOpHandle::GetState

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineAsyncOpHandle.h, строка 510 · function

```
EAsyncOpState UE::Online::TOnlineAsyncOpHandle::GetState() const
```

Возвращает результат State->GetState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает State->GetState()
```

<a id="sym-546815"></a>

## UE::Online::IOnlineErrorDetails::~IOnlineErrorDetails

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 17 · prototype

```
UE::Online::IOnlineErrorDetails::~IOnlineErrorDetails()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546816"></a>

## UE::Online::IOnlineErrorDetails::GetFriendlyErrorCode

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 19 · prototype

```
FString UE::Online::IOnlineErrorDetails::GetFriendlyErrorCode(const FOnlineError &) const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546817"></a>

## UE::Online::IOnlineErrorDetails::GetText

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 20 · prototype

```
FText UE::Online::IOnlineErrorDetails::GetText(const FOnlineError &) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546818"></a>

## UE::Online::IOnlineErrorDetails::GetLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 21 · prototype

```
FString UE::Online::IOnlineErrorDetails::GetLogString(const FOnlineError &) const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546819"></a>

## UE::Online::FOnlineErrorDetails::FOnlineErrorDetails

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 27 · function

```
UE::Online::FOnlineErrorDetails::FOnlineErrorDetails(FString && InFriendlyErrorCode,FString && InLogString,FText && InText)
```

AST · строки 27–32

```
28 Инициализирует — : FriendlyErrorCode(MoveTemp(InFriendlyErrorCode)) , LogString(MoveTemp(InLogString)) , Text(MoveTemp(InText))
31 Пустое тело функции.
```

<a id="sym-546820"></a>

## UE::Online::FOnlineErrorDetails::~FOnlineErrorDetails

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 34 · prototype

```
UE::Online::FOnlineErrorDetails::~FOnlineErrorDetails()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546821"></a>

## UE::Online::FOnlineErrorDetails::GetFriendlyErrorCode

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 36 · function

```
FString UE::Online::FOnlineErrorDetails::GetFriendlyErrorCode(const FOnlineError &) const
```

AST · строки 36–39

```
38 Возвращает FriendlyErrorCode
```

<a id="sym-546822"></a>

## UE::Online::FOnlineErrorDetails::GetLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 41 · function

```
FString UE::Online::FOnlineErrorDetails::GetLogString(const FOnlineError &) const
```

AST · строки 41–44

```
43 Возвращает LogString
```

<a id="sym-546823"></a>

## UE::Online::FOnlineErrorDetails::GetText

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 46 · function

```
FText UE::Online::FOnlineErrorDetails::GetText(const FOnlineError &) const
```

AST · строки 46–49

```
48 Возвращает Text
```

<a id="sym-546824"></a>

## UE::Online::FOnlineErrorDetails::FOnlineErrorDetails

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 52 · function

```
UE::Online::FOnlineErrorDetails::FOnlineErrorDetails()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-546825"></a>

## UE::Online::FOnlineError::FOnlineError

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 67 · function

```
UE::Online::FOnlineError::FOnlineError(ErrorCodeType InErrorCode,TSharedPtr<const IOnlineErrorDetails,ESPMode::ThreadSafe> InDetails=nullptr,TSharedPtr<const FOnlineError,ESPMode::ThreadSafe> InInner=nullptr)
```

AST · строки 67–72

```
68 Инициализирует — : Details(InDetails) , Inner(InInner) , ErrorCode(InErrorCode)
71 Пустое тело функции.
```

<a id="sym-546826"></a>

## UE::Online::FOnlineError::FOnlineError

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 73 · prototype

```
UE::Online::FOnlineError::FOnlineError(bool)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-546827"></a>

## UE::Online::FOnlineError::GetText

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 75 · function

```
FText UE::Online::FOnlineError::GetText() const
```

AST · строки 75–85

```
77 Если (Details)
79   Возвращает Details->GetText(*this)
81 Иначе
83   Возвращает FText::FromString(GetErrorId())
```

<a id="sym-546828"></a>

## UE::Online::FOnlineError::GetLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 87 · function

```
FString UE::Online::FOnlineError::GetLogString(bool bIncludePrefix=true) const
```

AST · строки 87–126

```
89 Ветка препроцессора — #if !NO_LOGGING
90   Объявляет — FString MyLogString = TEXT("");
92   Если (Details)
95     Объявляет — FString LogPrefix = TEXT("");
96     Если (bIncludePrefix)
98       Записывает в LogPrefix значение FString::Printf(TEXT("[%s] "), *GetErrorId())
101     Объявляет — FString LogString = Details->GetLogString(*this);
102     Записывает в MyLogString значение FString::Printf(TEXT("%s%s"), *LogPrefix, *Details->GetLogString(*this))
104   Иначе
106     Записывает в MyLogString значение FString::Printf(TEXT("[%s]"), *GetErrorId())
109   Если (GetInner() != nullptr)
111     Объявляет — FString InnerLogStr = GetInner()->GetLogString(false);
112     Если (!InnerLogStr.IsEmpty())
114       Возвращает FString::Printf(TEXT("%s (%s)"), *MyLogString, *InnerLogStr)
116     Иначе
118       Возвращает MyLogString
122   Возвращает MyLogString
123   Ветка препроцессора — #else
124     Возвращает TEXT("")
```

<a id="sym-546829"></a>

## UE::Online::FOnlineError::GetErrorId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 128 · function

```
FString UE::Online::FOnlineError::GetErrorId() const
```

AST · строки 128–140

```
130 Объявляет — FString ErrorId = FString::Printf(TEXT("%s"), *Errors::ErrorCode::ToString(ErrorCode));
132 Объявляет — const FOnlineError* LoopInner = GetInner();
133 Цикл с условием — while (LoopInner != nullptr)
135   Обновляет ErrorId операцией += с FString::Printf(TEXT("-%s"), *Errors::ErrorCode::ToString(LoopInner->ErrorCode))
136   Записывает в LoopInner значение LoopInner->GetInner()
139 Возвращает ErrorId
```

<a id="sym-546830"></a>

## UE::Online::FOnlineError::GetFriendlyErrorCode

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 142 · function

```
FString UE::Online::FOnlineError::GetFriendlyErrorCode() const
```

AST · строки 142–152

```
144 Если (Details)
146   Возвращает Details->GetFriendlyErrorCode(*this)
148 Иначе
150   Возвращает GetErrorId()
```

<a id="sym-546831"></a>

## UE::Online::FOnlineError::GetInner

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 154 · function

```
const FOnlineError * UE::Online::FOnlineError::GetInner() const
```

Возвращает результат Inner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает Inner.Get()
```

<a id="sym-546832"></a>

## UE::Online::FOnlineError::GetErrorDetails

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 159 · function

```
const IOnlineErrorDetails * UE::Online::FOnlineError::GetErrorDetails() const
```

Возвращает результат Details.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Details.Get()
```

<a id="sym-546833"></a>

## UE::Online::FOnlineError::GetSystem

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 164 · function

```
ErrorCodeType UE::Online::FOnlineError::GetSystem() const
```

Возвращает результат Errors::ErrorCodeSystem с аргументами ErrorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает Errors::ErrorCodeSystem(ErrorCode)
```

<a id="sym-546834"></a>

## UE::Online::FOnlineError::GetCategory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 169 · function

```
ErrorCodeType UE::Online::FOnlineError::GetCategory() const
```

Возвращает результат Errors::ErrorCodeCategory с аргументами ErrorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Errors::ErrorCodeCategory(ErrorCode)
```

<a id="sym-546835"></a>

## UE::Online::FOnlineError::GetValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 174 · function

```
ErrorCodeType UE::Online::FOnlineError::GetValue() const
```

Возвращает результат Errors::ErrorCodeValue с аргументами ErrorCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает Errors::ErrorCodeValue(ErrorCode)
```

<a id="sym-546836"></a>

## UE::Online::FOnlineError::GetErrorCode

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 179 · function

```
ErrorCodeType UE::Online::FOnlineError::GetErrorCode() const
```

AST · строки 179–182

```
181 Возвращает ErrorCode
```

<a id="sym-546837"></a>

## UE::Online::FOnlineError::IsSuccess

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 184 · prototype

```
bool UE::Online::FOnlineError::IsSuccess() const
```

[Разбор связанной реализации](symbols-0547.md#sym-546548)

<a id="sym-546838"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 200 · prototype

```
bool UE::Online::operator ==(const FOnlineError & Lhs,const FOnlineError & Rhs)
```

[Разбор связанной реализации](symbols-0547.md#sym-546545)

Комментарий исходника

```
the comparison with ErrorCodeType is the one I would expect to see in almost every case
```

<a id="sym-546839"></a>

## UE::Online::operator !=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 201 · function

```
bool UE::Online::operator !=(const FOnlineError & Lhs,const FOnlineError & Rhs)
```

AST · строки 201–201

```
201 Возвращает !(Lhs == Rhs)
```

<a id="sym-546840"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 202 · prototype

```
bool UE::Online::operator ==(const FOnlineError & OnlineError,ErrorCodeType OtherErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546546)

<a id="sym-546841"></a>

## UE::Online::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 203 · function

```
bool UE::Online::operator ==(ErrorCodeType OtherErrorCode,const FOnlineError & OnlineError)
```

Результат определяет оператор == для левого операнда OnlineError и правого операнда OtherErrorCode.

AST · строки 203–203

```
203 Возвращает OnlineError == OtherErrorCode
```

<a id="sym-546842"></a>

## UE::Online::operator !=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 204 · function

```
bool UE::Online::operator !=(const FOnlineError & OnlineError,ErrorCodeType OtherErrorCode)
```

AST · строки 204–204

```
204 Возвращает !(OnlineError == OtherErrorCode)
```

<a id="sym-546843"></a>

## UE::Online::operator !=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 205 · function

```
bool UE::Online::operator !=(ErrorCodeType OtherErrorCode,const FOnlineError & OnlineError)
```

AST · строки 205–205

```
205 Возвращает !(OnlineError == OtherErrorCode)
```

<a id="sym-546844"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineError.h, строка 207 · function

```
FString UE::Online::ToLogString(const FOnlineError & Error)
```

Возвращает результат Error.GetLogString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает Error.GetLogString()
```

<a id="sym-546845"></a>

## UE::Online::Errors::ErrorCode::ToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 24 · prototype

```
FString UE::Online::Errors::ErrorCode::ToString(ErrorCodeType ErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546542)

<a id="sym-546846"></a>

## UE::Online::Errors::ErrorCode::FromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 25 · prototype

```
TOptional<ErrorCodeType> UE::Online::Errors::ErrorCode::FromString(FStringView ErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546543)

<a id="sym-546847"></a>

## UE::Online::Errors::ErrorCode::Create

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 27 · function

```
ErrorCodeType UE::Online::Errors::ErrorCode::Create(uint32 System,uint32 Category,uint32 Code)
```

AST · строки 27–30

```
29 Возвращает ((System & 0xfull) << 60ull) | ((Category & 0x0fffffffull) << 32ull) | static_cast<ErrorCodeType>(Code)
```

<a id="sym-546848"></a>

## UE::Online::Errors::ErrorCodeSystem

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 43 · prototype

```
uint64 UE::Online::Errors::ErrorCodeSystem(ErrorCodeType ErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546539)

Комментарий исходника

```
These three functions are responsible for reading the parts of the uint64 error representation
The uint64 error is formatted as follows (big endian):
ssss cccc cccc cccc cccc cccc cccc cccc vvvv vvvv vvvv vvvv vvvv vvvv vvvv vvvv
```

<a id="sym-546849"></a>

## UE::Online::Errors::ErrorCodeCategory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 44 · prototype

```
uint64 UE::Online::Errors::ErrorCodeCategory(ErrorCodeType ErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546540)

<a id="sym-546850"></a>

## UE::Online::Errors::ErrorCodeValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineErrorCode.h, строка 45 · prototype

```
uint64 UE::Online::Errors::ErrorCodeValue(ErrorCodeType ErrorCode)
```

[Разбор связанной реализации](symbols-0547.md#sym-546541)

<a id="sym-546851"></a>

## UE::Online::Meta::CSuperDefined::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 15 · prototype

```
T::Super & UE::Online::Meta::CSuperDefined::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-546852"></a>

## UE::Online::Meta::Private::TField::TField

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 40 · function

```
UE::Online::Meta::Private::TField::TField(FieldType StructType::* InPointer,const TCHAR * InName)
```

AST · строки 40–40

```
40 Инициализирует — : Pointer(InPointer), Name(InName)
40 Пустое тело функции.
```

<a id="sym-546853"></a>

## UE::Online::Meta::Private::MakeTField

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 47 · function

```
TField<StructType,FieldType> UE::Online::Meta::Private::MakeTField(FieldType StructType::* Pointer,const TCHAR * Name)
```

AST · строки 47–50

```
49 Возвращает TField<StructType, FieldType>(Pointer, Name)
```

<a id="sym-546854"></a>

## UE::Online::Meta::VisitFields

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 89 · function

```
void UE::Online::Meta::VisitFields(FuncType && Func)
```

AST · строки 89–92

```
91 Вызывает VisitTupleElements(Forward<FuncType>(Func), TStruct<StructType>::Fields())
```

<a id="sym-546855"></a>

## UE::Online::Meta::VisitFields

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 101 · function

```
void UE::Online::Meta::VisitFields(StructType && Object,FuncType && Func)
```

AST · строки 101–108

```
103 Вызывает VisitFields<StructType>( [&Object, &Func](const auto& Field) { Func(Field.Name, Object.*Field.Pointer); })
```

<a id="sym-546856"></a>

## UE::Online::Meta::VisitFields::__anonecf1b44f0102

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 105 · function

```
UE::Online::Meta::VisitFields::__anonecf1b44f0102(const auto& Field)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [&Object, &Func]
106 Вызывает Func(Field.Name, Object.*Field.Pointer)
```

<a id="sym-546857"></a>

## UE::Online::Meta::VisitFields

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 117 · function

```
void UE::Online::Meta::VisitFields(const StructType & Object,FuncType && Func)
```

AST · строки 117–124

```
119 Вызывает VisitFields<StructType>( [&Object, &Func](const auto& Field) { Func(Field.Name, Object.*Field.Pointer); })
```

<a id="sym-546858"></a>

## UE::Online::Meta::VisitFields::__anonecf1b44f0202

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 121 · function

```
UE::Online::Meta::VisitFields::__anonecf1b44f0202(const auto& Field)
```

Лямбда AST · строки 121–123

```
120 Захват лямбды — [&Object, &Func]
122 Вызывает Func(Field.Name, Object.*Field.Pointer)
```

<a id="sym-546859"></a>

## UE::Online::Meta::COnlineMetadataAvailable::Requires

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineMeta.h, строка 132 · prototype

```
decltype(TStructDetails<std::remove_cv_t<std::remove_reference_t<T>>>::Fields ()) UE::Online::Meta::COnlineMetadataAvailable::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-546860"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 27 · function

```
UE::Online::TResult::TResult(const SuccessType & OkValue)
```

AST · строки 27–30

```
28 Инициализирует — : Storage(TInPlaceType<SuccessType>(), OkValue)
29 Пустое тело функции.
```

<a id="sym-546861"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 35 · function

```
UE::Online::TResult::TResult(SuccessType && OkValue)
```

AST · строки 35–38

```
36 Инициализирует — : Storage(TInPlaceType<SuccessType>(), MoveTemp(OkValue))
37 Пустое тело функции.
```

<a id="sym-546862"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 43 · function

```
UE::Online::TResult::TResult(const ErrorType & ErrValue)
```

AST · строки 43–46

```
44 Инициализирует — : Storage(TInPlaceType<ErrorType>(), ErrValue)
45 Пустое тело функции.
```

<a id="sym-546863"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 51 · function

```
UE::Online::TResult::TResult(ErrorType && ErrValue)
```

AST · строки 51–54

```
52 Инициализирует — : Storage(TInPlaceType<ErrorType>(), MoveTemp(ErrValue))
53 Пустое тело функции.
```

<a id="sym-546864"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 59 · prototype

```
UE::Online::TResult::TResult(const TResult & Other)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546865"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 64 · prototype

```
UE::Online::TResult::TResult(TResult && Other)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546866"></a>

## UE::Online::TResult::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 69 · function

```
TResult & UE::Online::TResult::operator =(const TResult & Other)
```

Границы Ctags · строки 69–76

```
71 Если (&Other != this)
73   Записывает в Storage значение Other.Storage
75 Возвращает *this
```

<a id="sym-546867"></a>

## UE::Online::TResult::operator =

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 81 · function

```
TResult & UE::Online::TResult::operator =(TResult && Other)
```

Границы Ctags · строки 81–88

```
83 Если (&Other != this)
85   Записывает в Storage значение MoveTemp(Other.Storage)
87 Возвращает *this
```

<a id="sym-546868"></a>

## UE::Online::TResult::~TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 90 · prototype

```
UE::Online::TResult::~TResult()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546869"></a>

## UE::Online::TResult::IsOk

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 99 · function

```
bool UE::Online::TResult::IsOk() const
```

AST · строки 99–102

```
101 Возвращает Storage.template IsType<SuccessType>()
```

<a id="sym-546870"></a>

## UE::Online::TResult::IsError

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 111 · function

```
bool UE::Online::TResult::IsError() const
```

AST · строки 111–114

```
113 Возвращает Storage.template IsType<ErrorType>()
```

<a id="sym-546871"></a>

## UE::Online::TResult::GetOkValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 117 · function

```
const SuccessType & UE::Online::TResult::GetOkValue() const
```

Границы Ctags · строки 117–121

```
119 Вызывает checkf(IsOk(), TEXT("It is an error to call GetOkValue() on a TResult that does not hold an ok value. Please either check IsOk() or use TryGetOkValue"))
120 Возвращает Storage.template Get<SuccessType>()
```

<a id="sym-546872"></a>

## UE::Online::TResult::GetOkValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 124 · function

```
SuccessType & UE::Online::TResult::GetOkValue()
```

Границы Ctags · строки 124–128

```
126 Вызывает checkf(IsOk(), TEXT("It is an error to call GetOkValue() on a TResult that does not hold an ok value. Please either check IsOk() or use TryGetOkValue"))
127 Возвращает Storage.template Get<SuccessType>()
```

<a id="sym-546873"></a>

## UE::Online::TResult::GetErrorValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 131 · function

```
const ErrorType & UE::Online::TResult::GetErrorValue() const
```

Границы Ctags · строки 131–135

```
133 Вызывает checkf(IsError(), TEXT("It is an error to call GetErrorValue() on a TResult that does not hold an error value. Please either check IsError() or use TryGetErrorValue"))
134 Возвращает Storage.template Get<ErrorType>()
```

<a id="sym-546874"></a>

## UE::Online::TResult::GetErrorValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 138 · function

```
ErrorType & UE::Online::TResult::GetErrorValue()
```

Границы Ctags · строки 138–142

```
140 Вызывает checkf(IsError(), TEXT("It is an error to call GetErrorValue() on a TResult that does not hold an error value. Please either check IsError() or use TryGetErrorValue"))
141 Возвращает Storage.template Get<ErrorType>()
```

<a id="sym-546875"></a>

## UE::Online::TResult::TryGetOkValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 149 · function

```
const SuccessType * UE::Online::TResult::TryGetOkValue() const
```

AST · строки 149–152

```
151 Возвращает const_cast<TResult*>(this)->TryGetOkValue()
```

<a id="sym-546876"></a>

## UE::Online::TResult::TryGetOkValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 159 · function

```
SuccessType * UE::Online::TResult::TryGetOkValue()
```

AST · строки 159–162

```
161 Возвращает Storage.template TryGet<SuccessType>()
```

<a id="sym-546877"></a>

## UE::Online::TResult::TryGetErrorValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 169 · function

```
const ErrorType * UE::Online::TResult::TryGetErrorValue() const
```

AST · строки 169–172

```
171 Возвращает const_cast<TResult*>(this)->TryGetErrorValue()
```

<a id="sym-546878"></a>

## UE::Online::TResult::TryGetErrorValue

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 179 · function

```
ErrorType * UE::Online::TResult::TryGetErrorValue()
```

AST · строки 179–182

```
181 Возвращает Storage.template TryGet<ErrorType>()
```

<a id="sym-546879"></a>

## UE::Online::TResult::GetOkOrDefault

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 189 · function

```
const SuccessType & UE::Online::TResult::GetOkOrDefault(const SuccessType & DefaultValue) const
```

Границы Ctags · строки 189–192

```
191 Возвращает IsOk() ? GetOkValue() : DefaultValue
```

<a id="sym-546880"></a>

## UE::Online::TResult::TResult

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 196 · prototype

```
UE::Online::TResult::TResult()
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546881"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineResult.h, строка 211 · function

```
FString UE::Online::ToLogString(const TOnlineResult<T> & Result)
```

AST · строки 211–221

```
213 Если (Result.IsOk())
215   Возвращает ToLogString(Result.GetOkValue())
217 Иначе
219   Возвращает ToLogString(Result.GetErrorValue())
```

<a id="sym-546882"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 25 · prototype

```
const TCHAR * UE::Online::LexToString(EOnlinePlatformType EnumVal)
```

[Разбор связанной реализации](symbols-0547.md#sym-546550)

<a id="sym-546883"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 26 · prototype

```
void UE::Online::LexFromString(EOnlinePlatformType & OutPlatformType,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546551)

<a id="sym-546884"></a>

## UE::Online::IOnlineServices::~IOnlineServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 67 · prototype

```
UE::Online::IOnlineServices::~IOnlineServices()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546885"></a>

## UE::Online::IOnlineServices::Init

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 72 · prototype

```
void UE::Online::IOnlineServices::Init()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546886"></a>

## UE::Online::IOnlineServices::Destroy

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 77 · prototype

```
void UE::Online::IOnlineServices::Destroy()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546887"></a>

## UE::Online::IOnlineServices::GetAchievementsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 82 · prototype

```
IAchievementsPtr UE::Online::IOnlineServices::GetAchievementsInterface()
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546888"></a>

## UE::Online::IOnlineServices::GetAuthInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 87 · prototype

```
IAuthPtr UE::Online::IOnlineServices::GetAuthInterface()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546889"></a>

## UE::Online::IOnlineServices::GetCommerceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 92 · prototype

```
ICommercePtr UE::Online::IOnlineServices::GetCommerceInterface()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546890"></a>

## UE::Online::IOnlineServices::GetUserInfoInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 97 · prototype

```
IUserInfoPtr UE::Online::IOnlineServices::GetUserInfoInterface()
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546891"></a>

## UE::Online::IOnlineServices::GetSocialInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 104 · prototype

```
ISocialPtr UE::Online::IOnlineServices::GetSocialInterface()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546892"></a>

## UE::Online::IOnlineServices::GetPresenceInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 109 · prototype

```
IPresencePtr UE::Online::IOnlineServices::GetPresenceInterface()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546893"></a>

## UE::Online::IOnlineServices::GetExternalUIInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 114 · prototype

```
IExternalUIPtr UE::Online::IOnlineServices::GetExternalUIInterface()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546894"></a>

## UE::Online::IOnlineServices::GetLeaderboardsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 120 · prototype

```
ILeaderboardsPtr UE::Online::IOnlineServices::GetLeaderboardsInterface()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546895"></a>

## UE::Online::IOnlineServices::GetLobbiesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 126 · prototype

```
ILobbiesPtr UE::Online::IOnlineServices::GetLobbiesInterface()
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546896"></a>

## UE::Online::IOnlineServices::GetSessionsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 132 · prototype

```
ISessionsPtr UE::Online::IOnlineServices::GetSessionsInterface()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546897"></a>

## UE::Online::IOnlineServices::GetStatsInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 138 · prototype

```
IStatsPtr UE::Online::IOnlineServices::GetStatsInterface()
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546898"></a>

## UE::Online::IOnlineServices::GetConnectivityInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 143 · prototype

```
IConnectivityPtr UE::Online::IOnlineServices::GetConnectivityInterface()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546899"></a>

## UE::Online::IOnlineServices::GetPrivilegesInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 148 · prototype

```
IPrivilegesPtr UE::Online::IOnlineServices::GetPrivilegesInterface()
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546900"></a>

## UE::Online::IOnlineServices::GetTitleFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 153 · prototype

```
ITitleFilePtr UE::Online::IOnlineServices::GetTitleFileInterface()
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546901"></a>

## UE::Online::IOnlineServices::GetUserFileInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 158 · prototype

```
IUserFilePtr UE::Online::IOnlineServices::GetUserFileInterface()
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546902"></a>

## UE::Online::IOnlineServices::GetResolvedConnectString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 163 · prototype

```
TOnlineResult<FGetResolvedConnectString> UE::Online::IOnlineServices::GetResolvedConnectString(FGetResolvedConnectString::Params && Params)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546903"></a>

## UE::Online::IOnlineServices::GetServicesProvider

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 169 · prototype

```
EOnlineServices UE::Online::IOnlineServices::GetServicesProvider() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546904"></a>

## UE::Online::IOnlineServices::GetInstanceName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 175 · prototype

```
FName UE::Online::IOnlineServices::GetInstanceName() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546905"></a>

## UE::Online::IOnlineServices::GetInstanceConfigName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 181 · prototype

```
FName UE::Online::IOnlineServices::GetInstanceConfigName() const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546906"></a>

## UE::Online::IOnlineServices::GetInterface

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 187 · function

```
TSharedPtr<InterfaceType> UE::Online::IOnlineServices::GetInterface()
```

AST · строки 187–201

```
189 Объявляет — const FOnlineTypeName TypeName = TOnlineTypeInfo<InterfaceType>::GetTypeName();
190 Операция — using BaseInterfaceType = Meta::TBaseClass_T<InterfaceType>;
191 Объявляет — TSharedPtr<BaseInterfaceType> Interface;
192 Вызывает AssignBaseInterfaceSharedPtr(TypeName, &Interface)
193 Если (std::is_same_v<BaseInterfaceType, InterfaceType>)
195   Возвращает Interface
197 Иначе
199   Возвращает StaticCastSharedPtr<InterfaceType>(Interface)
```

<a id="sym-546907"></a>

## UE::Online::IOnlineServices::AssignBaseInterfaceSharedPtr

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 204 · prototype

```
void UE::Online::IOnlineServices::AssignBaseInterfaceSharedPtr(const FOnlineTypeName & TypeName,void * InterfaceSP)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546908"></a>

## UE::Online::GetBuildUniqueId

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 213 · prototype

```
int32 UE::Online::GetBuildUniqueId()
```

[Разбор связанной реализации](symbols-0547.md#sym-546552)

Комментарий исходника

```
Retrieve the unique id for the executable build. The build id is used for ensuring that client
and server builds are compatible.

@return The unique id for the executable build.
```

<a id="sym-546909"></a>

## UE::Online::IsLoaded

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 222 · prototype

```
bool UE::Online::IsLoaded(EOnlineServices OnlineServices=EOnlineServices::Default,FName InstanceName=NAME_None,FName InstanceConfigName=NAME_None)
```

[Разбор связанной реализации](symbols-0547.md#sym-546553)

Комментарий исходника

```
Check if an instance of the online service is loaded

@param OnlineServices Type of online services for the IOnlineServices instance
@param InstanceName Name of the instance
@return true if the instance is loaded
```

<a id="sym-546910"></a>

## UE::Online::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 232 · prototype

```
TSharedPtr<IOnlineServices> UE::Online::GetServices(EOnlineServices OnlineServices=EOnlineServices::Default,FName InstanceName=NAME_None,FName InstanceConfigName=NAME_None)
```

[Разбор связанной реализации](symbols-0547.md#sym-546554)

Комментарий исходника

```
Get an instance of the online service

@param OnlineServices Type of online services to retrieve
@param InstanceName Name of the services instance to retrieve
@param InstanceConfigName Name of the implementation specific config to use for this services instance
@return The services instance or an invalid pointer if the services is unavailable
```

<a id="sym-546911"></a>

## UE::Online::GetServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 241 · function

```
TSharedPtr<ServicesClass> UE::Online::GetServices(FName InstanceName=NAME_None,FName InstanceConfigName=NAME_None)
```

AST · строки 241–244

```
243 Возвращает StaticCastSharedPtr<ServicesClass>(GetServices(ServicesClass::GetServicesProvider(), InstanceName, InstanceConfigName))
```

<a id="sym-546912"></a>

## UE::Online::DestroyService

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 252 · prototype

```
void UE::Online::DestroyService(EOnlineServices OnlineServices=EOnlineServices::Default,FName InstanceName=NAME_None,FName InstanceConfigName=NAME_None)
```

[Разбор связанной реализации](symbols-0547.md#sym-546555)

Комментарий исходника

```
Destroy an instance of the online service

@param OnlineServices Type of online services to destroy
@param InstanceName Name of the services instance to destroy
```

<a id="sym-546913"></a>

## UE::Online::DestroyAllNamedServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 259 · prototype

```
void UE::Online::DestroyAllNamedServices(EOnlineServices OnlineServices)
```

[Разбор связанной реализации](symbols-0547.md#sym-546556)

Комментарий исходника

```
Destroy all instances of the online services specified by EOnlineServices type

@param OnlineServices Type of online services to destroy all instances from
```

<a id="sym-546914"></a>

## UE::Online::DestroyAllServicesWithName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServices.h, строка 266 · prototype

```
void UE::Online::DestroyAllServicesWithName(FName InstanceName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546557)

Комментарий исходника

```
Destroy all instances of the online services with specified instance name

@param InstanceName Name of online services to destroy all instances from
```

<a id="sym-546915"></a>

## UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesDelegates.h, строка 23 · prototype

```
UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOnlineServicesCreated,TSharedRef<class IOnlineServices>)
```

Явное объявление · строки 23–23

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOnlineServicesCreated,TSharedRef<class IOnlineServices>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-546916"></a>

## UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesDelegates.h, строка 48 · prototype

```
UE::Online::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAsyncOpCompleted,const FOnAsyncOpCompletedParams & Params)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncOpCompleted,const FOnAsyncOpCompletedParams & Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-546917"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOnlineServices,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-546918"></a>

## UE::Online::IOnlineServicesFactory::~IOnlineServicesFactory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 22 · prototype

```
UE::Online::IOnlineServicesFactory::~IOnlineServicesFactory()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-546919"></a>

## UE::Online::IOnlineServicesFactory::Create

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 29 · prototype

```
TSharedPtr<IOnlineServices> UE::Online::IOnlineServicesFactory::Create(FName InstanceName,FName InstanceConfigName)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-546920"></a>

## UE::Online::FOnlineServicesRegistry::Get

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 40 · prototype

```
FOnlineServicesRegistry & UE::Online::FOnlineServicesRegistry::Get()
```

[Разбор связанной реализации](symbols-0547.md#sym-546560)

Комментарий исходника

```
Get the FOnlineServicesRegistry singleton

@return The FOnlineServicesRegistry singleton instance
```

<a id="sym-546921"></a>

## UE::Online::FOnlineServicesRegistry::TearDown

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 45 · prototype

```
void UE::Online::FOnlineServicesRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0547.md#sym-546561)

Комментарий исходника

```
Tear down the singleton instance
```

<a id="sym-546922"></a>

## UE::Online::FOnlineServicesRegistry::RegisterServicesFactory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 54 · prototype

```
void UE::Online::FOnlineServicesRegistry::RegisterServicesFactory(EOnlineServices OnlineServices,TUniquePtr<IOnlineServicesFactory> && Factory,int32 Priority=0)
```

[Разбор связанной реализации](symbols-0547.md#sym-546563)

Комментарий исходника

```
Register a factory for creation of IOnlineServices instances

@param OnlineServices Services that the factory is for
@param Factory Factory for creation of IOnlineServices instances
@param Priority Integer priority, allows an existing OnlineServices implementation to be extended and registered with a higher priority so it is used instead
```

<a id="sym-546923"></a>

## UE::Online::FOnlineServicesRegistry::UnregisterServicesFactory

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 62 · prototype

```
void UE::Online::FOnlineServicesRegistry::UnregisterServicesFactory(EOnlineServices OnlineServices,int32 Priority=0)
```

[Разбор связанной реализации](symbols-0547.md#sym-546564)

Комментарий исходника

```
Unregister a previously registered IOnlineServices factory

@param OnlineServices Services that the factory is for
@param Priority Integer priority, will be unregistered only if the priority matches the one that is registered
```

<a id="sym-546924"></a>

## UE::Online::FOnlineServicesRegistry::IsLoaded

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 73 · prototype

```
bool UE::Online::FOnlineServicesRegistry::IsLoaded(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName=NAME_None) const
```

[Разбор связанной реализации](symbols-0547.md#sym-546565)

Комментарий исходника

```
Check if an online service instance is loaded

@param OnlineServices Type of online services for the IOnlineServices instance
@param InstanceName Name of the instance
@param InstanceConfigName Name of the config

@return true if the instance is loaded
```

<a id="sym-546925"></a>

## UE::Online::FOnlineServicesRegistry::GetNamedServicesInstance

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 84 · prototype

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesRegistry::GetNamedServicesInstance(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546566)

Комментарий исходника

```
Get a named instance of a specific IOnlineServices

@param OnlineServices Type of online services for the IOnlineServices instance
@param InstanceName Name of the instance
@param InstanceConfigName Name of the config to use

@return The services instance, or an invalid pointer if the OnlineServices is unavailable
```

<a id="sym-546926"></a>

## UE::Online::FOnlineServicesRegistry::DestroyNamedServicesInstance

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 93 · prototype

```
void UE::Online::FOnlineServicesRegistry::DestroyNamedServicesInstance(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546569)

Комментарий исходника

```
Destroy a named instance of a specific OnlineServices

@param OnlineServices Type of online services for the IOnlineServices instance
@param InstanceName Name of the instance
@param InstanceConfigName Name of the config
```

<a id="sym-546927"></a>

## UE::Online::FOnlineServicesRegistry::DestroyAllNamedServicesInstances

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 100 · prototype

```
void UE::Online::FOnlineServicesRegistry::DestroyAllNamedServicesInstances(EOnlineServices OnlineServices)
```

[Разбор связанной реализации](symbols-0547.md#sym-546570)

Комментарий исходника

```
Destroy all instances of a specific OnlineServices

@param OnlineServices  Type of online services for the IOnlineServices instance
```

<a id="sym-546928"></a>

## UE::Online::FOnlineServicesRegistry::DestroyAllServicesInstancesWithName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 107 · prototype

```
void UE::Online::FOnlineServicesRegistry::DestroyAllServicesInstancesWithName(FName InstanceName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546571)

Комментарий исходника

```
Destroy all instances of a specific InstanceName

@param InstanceName  Name of online services for the IOnlineServices instance
```

<a id="sym-546929"></a>

## UE::Online::FOnlineServicesRegistry::CreateServices

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 118 · prototype

```
TSharedPtr<IOnlineServices> UE::Online::FOnlineServicesRegistry::CreateServices(EOnlineServices OnlineServices,FName InstanceName,FName InstanceConfigName)
```

[Разбор связанной реализации](symbols-0547.md#sym-546572)

Комментарий исходника

```
Create and initialize a new IOnlineServices instance

@param OnlineServices Type of online services for the IOnlineServices instance
@param InstanceName Name of the instance
@param InstanceConfigName Name of the config

@return The initialized IOnlineServices instance, or an invalid pointer if the OnlineServices is unavailable
```

<a id="sym-546930"></a>

## UE::Online::FOnlineServicesRegistry::GetAllServicesInstances

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 125 · prototype

```
void UE::Online::FOnlineServicesRegistry::GetAllServicesInstances(TArray<TSharedRef<IOnlineServices>> & OutOnlineServices) const
```

[Разбор связанной реализации](symbols-0547.md#sym-546573)

Комментарий исходника

```
Get list of all instantiated OnlineServices

@param OutOnlineServices Array of online services to fill
```

<a id="sym-546931"></a>

## UE::Online::FOnlineServicesRegistry::SetDefaultServiceOverride

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 133 · prototype

```
void UE::Online::FOnlineServicesRegistry::SetDefaultServiceOverride(EOnlineServices DefaultService)
```

[Разбор связанной реализации](symbols-0547.md#sym-546567)

Комментарий исходника

```
Adds a temporary override to the default online service. Used for testing to quickly run tests with different default online services.

@param Service the name of the Online Service to force default online service to return
```

<a id="sym-546932"></a>

## UE::Online::FOnlineServicesRegistry::ClearDefaultServiceOverride

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 138 · prototype

```
void UE::Online::FOnlineServicesRegistry::ClearDefaultServiceOverride()
```

[Разбор связанной реализации](symbols-0547.md#sym-546568)

Комментарий исходника

```
Removes an override for the target service.
```

<a id="sym-546933"></a>

## UE::Online::FOnlineServicesRegistry::FFactoryAndPriority::FFactoryAndPriority

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 143 · function

```
UE::Online::FOnlineServicesRegistry::FFactoryAndPriority::FFactoryAndPriority(TUniquePtr<IOnlineServicesFactory> && InFactory,int32 InPriority)
```

AST · строки 143–147

```
144 Инициализирует — : Factory(MoveTemp(InFactory)) , Priority(InPriority)
146 Пустое тело функции.
```

<a id="sym-546934"></a>

## UE::Online::FOnlineServicesRegistry::FOnlineServicesRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 159 · function

```
UE::Online::FOnlineServicesRegistry::FOnlineServicesRegistry()
```

AST · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-546935"></a>

## UE::Online::FOnlineServicesRegistry::~FOnlineServicesRegistry

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 160 · prototype

```
UE::Online::FOnlineServicesRegistry::~FOnlineServicesRegistry()
```

[Разбор связанной реализации](symbols-0547.md#sym-546574)

<a id="sym-546936"></a>

## UE::Online::FOnlineServicesRegistry::ResolveServiceName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineServicesRegistry.h, строка 166 · prototype

```
EOnlineServices UE::Online::FOnlineServicesRegistry::ResolveServiceName(EOnlineServices OnlineServices) const
```

[Разбор связанной реализации](symbols-0547.md#sym-546562)

Комментарий исходника

```
Resolves a generic (like Platform and Default) service enum value into the value of the real corresponding service.
```

<a id="sym-546937"></a>

## UE::Online::FOnlineTypeName::operator ==

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineTypeInfo.h, строка 18 · function

```
bool UE::Online::FOnlineTypeName::operator ==(const FOnlineTypeName & Other) const
```

AST · строки 18–21

```
20 Возвращает FCString::Strcmp(Name, Other.Name) == 0
```

<a id="sym-546938"></a>

## UE::Online::FOnlineTypeName::operator !=

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineTypeInfo.h, строка 23 · function

```
bool UE::Online::FOnlineTypeName::operator !=(const FOnlineTypeName & Other) const
```

AST · строки 23–26

```
25 Возвращает !operator==(Other)
```

<a id="sym-546939"></a>

## UE::Online::GetTypeHash

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineTypeInfo.h, строка 29 · function

```
uint32 UE::Online::GetTypeHash(const FOnlineTypeName & TypeName)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами TypeName.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FCrc::Strihash_DEPRECATED(TypeName.Name)
```

<a id="sym-546940"></a>

## UE::Online::TOnlineTypeInfo::GetTypeName

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineTypeInfo.h, строка 37 · function

```
FOnlineTypeName UE::Online::TOnlineTypeInfo::GetTypeName()
```

AST · строки 37–40

```
39 Возвращает FOnlineTypeName{ GetGeneratedTypeName<std::remove_reference_t<T>>() }
```

<a id="sym-546941"></a>

## UE::Online::TOnlineTypeInfo::IsA

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineTypeInfo.h, строка 42 · function

```
bool UE::Online::TOnlineTypeInfo::IsA(FOnlineTypeName TypeName)
```

AST · строки 42–57

```
44 Если (TypeName == GetTypeName())
46   Возвращает true
49 Если (TModels_V<Meta::CSuperDefined, T>)
51   Возвращает TOnlineTypeInfo<typename T::Super>::IsA(TypeName)
53 Иначе
55   Возвращает false
```

<a id="sym-546942"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 18 · prototype

```
FString UE::Online::ToLogString(const TSet<T> & Set)
```

[Разбор связанной реализации](symbols-0547.md#sym-546966)

<a id="sym-546943"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 19 · prototype

```
FString UE::Online::ToLogString(const TPair<T,U> & Pair)
```

[Разбор связанной реализации](symbols-0547.md#sym-546968)

<a id="sym-546944"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 20 · prototype

```
FString UE::Online::ToLogString(const TSharedPtr<T,Mode> & Ptr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546969)

<a id="sym-546945"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 21 · prototype

```
FString UE::Online::ToLogString(const TSharedRef<T,Mode> & Ref)
```

[Разбор связанной реализации](symbols-0547.md#sym-546970)

<a id="sym-546946"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 22 · prototype

```
FString UE::Online::ToLogString(const TOptional<T> Optional)
```

[Разбор связанной реализации](symbols-0547.md#sym-546971)

<a id="sym-546947"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 23 · prototype

```
FString UE::Online::ToLogString(const TVariant<Ts...> & Variant)
```

[Разбор связанной реализации](symbols-0547.md#sym-546972)

<a id="sym-546948"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 24 · prototype

```
FString UE::Online::ToLogString(const TSharedRef<T,Mode> & Ref)
```

[Разбор связанной реализации](symbols-0547.md#sym-546970)

<a id="sym-546949"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 25 · prototype

```
FString UE::Online::ToLogString(const FString & String)
```

[Разбор связанной реализации](symbols-0547.md#sym-546974)

<a id="sym-546950"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 26 · prototype

```
FString UE::Online::ToLogString(const FName & Name)
```

[Разбор связанной реализации](symbols-0547.md#sym-546975)

<a id="sym-546951"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 27 · prototype

```
FString UE::Online::ToLogString(const FUtf8String & Name)
```

[Разбор связанной реализации](symbols-0547.md#sym-546976)

<a id="sym-546952"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 28 · prototype

```
FString UE::Online::ToLogString(const FText & Text)
```

[Разбор связанной реализации](symbols-0547.md#sym-546977)

<a id="sym-546953"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 29 · prototype

```
FString UE::Online::ToLogString(uint8 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546978)

<a id="sym-546954"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 30 · prototype

```
FString UE::Online::ToLogString(int8 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546979)

<a id="sym-546955"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 31 · prototype

```
FString UE::Online::ToLogString(uint16 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546980)

<a id="sym-546956"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 32 · prototype

```
FString UE::Online::ToLogString(int16 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546981)

<a id="sym-546957"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 33 · prototype

```
FString UE::Online::ToLogString(uint32 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546982)

<a id="sym-546958"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 34 · prototype

```
FString UE::Online::ToLogString(int32 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546983)

<a id="sym-546959"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 35 · prototype

```
FString UE::Online::ToLogString(uint64 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546984)

<a id="sym-546960"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 36 · prototype

```
FString UE::Online::ToLogString(int64 Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546985)

<a id="sym-546961"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 37 · prototype

```
FString UE::Online::ToLogString(bool Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546988)

<a id="sym-546962"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 38 · prototype

```
FString UE::Online::ToLogString(float Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546986)

<a id="sym-546963"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 39 · prototype

```
FString UE::Online::ToLogString(double Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546987)

<a id="sym-546964"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 40 · prototype

```
FString UE::Online::ToLogString(const FDateTime & Time)
```

[Разбор связанной реализации](symbols-0547.md#sym-546575)

<a id="sym-546965"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 41 · prototype

```
FString UE::Online::ToLogString(const T & Value)
```

[Разбор связанной реализации](symbols-0547.md#sym-546990)

<a id="sym-546966"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 44 · function

```
FString UE::Online::ToLogString(const TSet<T> & Set)
```

AST · строки 44–47

```
46 Возвращает FString::Printf(TEXT("{%s}"), *FString::JoinBy(Set, TEXT(", "), [](const T& Value) { return ToLogString(Value); }))
```

<a id="sym-546967"></a>

## UE::Online::ToLogString::__anon15379eb90102

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 46 · function

```
UE::Online::ToLogString::__anon15379eb90102(const T& Value)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Возвращает ToLogString(Value)
```

<a id="sym-546968"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 50 · function

```
FString UE::Online::ToLogString(const TPair<T,U> & Pair)
```

AST · строки 50–53

```
52 Возвращает FString::Printf(TEXT("%s:%s"), *ToLogString(Pair.template Get<0>()), *ToLogString(Pair.template Get<1>()))
```

<a id="sym-546969"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 56 · function

```
FString UE::Online::ToLogString(const TSharedPtr<T,Mode> & Ptr)
```

AST · строки 56–66

```
58 Если (Ptr.IsValid())
60   Возвращает ToLogString(*Ptr)
62 Иначе
64   Возвращает TEXT("null")
```

<a id="sym-546970"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 69 · function

```
FString UE::Online::ToLogString(const TSharedRef<T,Mode> & Ref)
```

Возвращает результат ToLogString с аргументами *Ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает ToLogString(*Ref)
```

<a id="sym-546971"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 75 · function

```
FString UE::Online::ToLogString(const TOptional<T> Optional)
```

AST · строки 75–85

```
77 Если (Optional.IsSet())
79   Возвращает ToLogString(Optional.GetValue())
81 Иначе
83   Возвращает TEXT("unset")
```

<a id="sym-546972"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 88 · function

```
FString UE::Online::ToLogString(const TVariant<Ts...> & Variant)
```

AST · строки 88–94

```
90 Возвращает Visit([](const auto& Value) { return ToLogString(Value); }, Variant)
```

<a id="sym-546973"></a>

## UE::Online::ToLogString::__anon15379eb90202

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 91 · function

```
UE::Online::ToLogString::__anon15379eb90202(const auto& Value)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Возвращает ToLogString(Value)
```

<a id="sym-546974"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 96 · function

```
FString UE::Online::ToLogString(const FString & String)
```

AST · строки 96–99

```
98 Возвращает String
```

<a id="sym-546975"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 101 · function

```
FString UE::Online::ToLogString(const FName & Name)
```

Возвращает результат Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Name.ToString()
```

<a id="sym-546976"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 106 · function

```
FString UE::Online::ToLogString(const FUtf8String & String)
```

AST · строки 106–109

```
108 Возвращает FString(StringCast<TCHAR>(*String, String.Len()))
```

<a id="sym-546977"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 111 · function

```
FString UE::Online::ToLogString(const FText & Text)
```

Возвращает результат Text.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Text.ToString()
```

<a id="sym-546978"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 116 · function

```
FString UE::Online::ToLogString(uint8 Value)
```

AST · строки 116–119

```
118 Возвращает FString::Printf(TEXT("%hhu"), Value)
```

<a id="sym-546979"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 121 · function

```
FString UE::Online::ToLogString(int8 Value)
```

AST · строки 121–124

```
123 Возвращает FString::Printf(TEXT("%hhi"), Value)
```

<a id="sym-546980"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 126 · function

```
FString UE::Online::ToLogString(uint16 Value)
```

AST · строки 126–129

```
128 Возвращает FString::Printf(TEXT("%hu"), Value)
```

<a id="sym-546981"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 131 · function

```
FString UE::Online::ToLogString(int16 Value)
```

AST · строки 131–134

```
133 Возвращает FString::Printf(TEXT("%hi"), Value)
```

<a id="sym-546982"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 136 · function

```
FString UE::Online::ToLogString(uint32 Value)
```

AST · строки 136–139

```
138 Возвращает FString::Printf(TEXT("%u"), Value)
```

<a id="sym-546983"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 141 · function

```
FString UE::Online::ToLogString(int32 Value)
```

AST · строки 141–144

```
143 Возвращает FString::Printf(TEXT("%i"), Value)
```

<a id="sym-546984"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 146 · function

```
FString UE::Online::ToLogString(uint64 Value)
```

AST · строки 146–149

```
148 Возвращает FString::Printf(TEXT("%llu"), Value)
```

<a id="sym-546985"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 151 · function

```
FString UE::Online::ToLogString(int64 Value)
```

AST · строки 151–154

```
153 Возвращает FString::Printf(TEXT("%lli"), Value)
```

<a id="sym-546986"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 156 · function

```
FString UE::Online::ToLogString(float Value)
```

AST · строки 156–159

```
158 Возвращает FString::Printf(TEXT("%.2f"), Value)
```

<a id="sym-546987"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 161 · function

```
FString UE::Online::ToLogString(double Value)
```

AST · строки 161–164

```
163 Возвращает FString::Printf(TEXT("%.2f"), Value)
```

<a id="sym-546988"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 166 · function

```
FString UE::Online::ToLogString(bool Value)
```

AST · строки 166–169

```
168 Возвращает ::LexToString(Value)
```

<a id="sym-546989"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 171 · function

```
FString UE::Online::ToLogString(FPlatformUserId PlatformUserId)
```

AST · строки 171–174

```
173 Возвращает ToLogString(PlatformUserId.GetInternalId())
```

<a id="sym-546990"></a>

## UE::Online::ToLogString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 194 · function

```
FString UE::Online::ToLogString(const T & Value)
```

AST · строки 194–231

```
196 Если (CDerivesFromArray<T>)
198   Возвращает FString::Printf(TEXT("[%s]"), *FString::JoinBy(Value, TEXT(", "), [](const typename T::ElementType& Element) { return ToLogString(Element); }))
200 Иначе
200   Если (CDerivesFromMap<T>)
202     Возвращает FString::Printf(TEXT("{%s}"), *FString::JoinBy(Value, TEXT(", "), [](const TPair<typename T::KeyType, typename T::ValueType>& Pair) { return ToLogString(Pair); }))
204   Иначе
204     Если (TModels_V<Meta::COnlineMetadataAvailable, T>)
206       Объявляет — FString LogString;
207       Обновляет LogString операцией += с TEXT("{ ")
208       Объявляет — bool bFirst = true;
209       Вызывает Meta::VisitFields(Value, [&LogString, &bFirst](const TCHAR* Name, auto& Field) { if (bFirst) { bFirst = false; } else { LogString += TEXT(", "); } LogString += Name; LogString += TEXT(": "); LogString += ToLogString(Field); })
223       Обновляет LogString операцией += с TEXT(" }")
225       Возвращает LogString
227     Иначе
229       Возвращает LexToString(Value)
```

<a id="sym-546991"></a>

## UE::Online::ToLogString::__anon15379eb90302

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 198 · function

```
UE::Online::ToLogString::__anon15379eb90302(const typename T::ElementType& Element)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — []
198 Возвращает ToLogString(Element)
```

<a id="sym-546992"></a>

## UE::Online::ToLogString::__anon15379eb90402

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 202 · function

```
UE::Online::ToLogString::__anon15379eb90402(const TPair<typename T::KeyType, typename T::ValueType>& Pair)
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — []
202 Возвращает ToLogString(Pair)
```

<a id="sym-546993"></a>

## UE::Online::ToLogString::__anon15379eb90502

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/OnlineUtils.h, строка 210 · function

```
UE::Online::ToLogString::__anon15379eb90502(const TCHAR* Name, auto& Field)
```

Лямбда AST · строки 210–222

```
209 Захват лямбды — [&LogString, &bFirst]
211 Если (bFirst)
213   Записывает в bFirst значение false
215 Иначе
217   Обновляет LogString операцией += с TEXT(", ")
219 Обновляет LogString операцией += с Name
220 Обновляет LogString операцией += с TEXT(": ")
221 Обновляет LogString операцией += с ToLogString(Field)
```

<a id="sym-546994"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 56 · prototype

```
const TCHAR * UE::Online::LexToString(EUserPresenceStatus EnumVal)
```

[Разбор связанной реализации](symbols-0547.md#sym-546576)

<a id="sym-546995"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 57 · prototype

```
void UE::Online::LexFromString(EUserPresenceStatus & OutStatus,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546577)

<a id="sym-546996"></a>

## UE::Online::ToLocText

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 58 · prototype

```
FText UE::Online::ToLocText(EUserPresenceStatus EnumVal)
```

[Разбор связанной реализации](symbols-0547.md#sym-546578)

<a id="sym-546997"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 73 · prototype

```
const TCHAR * UE::Online::LexToString(EUserPresenceJoinability EnumVal)
```

[Разбор связанной реализации](symbols-0547.md#sym-546579)

<a id="sym-546998"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 74 · prototype

```
void UE::Online::LexFromString(EUserPresenceJoinability & OutJoinability,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546580)

<a id="sym-546999"></a>

## UE::Online::LexToString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 85 · prototype

```
const TCHAR * UE::Online::LexToString(EUserPresenceGameStatus EnumVal)
```

[Разбор связанной реализации](symbols-0547.md#sym-546581)

<a id="sym-547000"></a>

## UE::Online::LexFromString

Plugins/Online/OnlineServices/Source/OnlineServicesInterface/Public/Online/Presence.h, строка 86 · prototype

```
void UE::Online::LexFromString(EUserPresenceGameStatus & OutGameStatus,const TCHAR * InStr)
```

[Разбор связанной реализации](symbols-0547.md#sym-546582)

