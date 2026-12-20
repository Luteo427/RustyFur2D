# Записи 938001–939000

[По модулям](README.md) · [Предыдущий том](symbols-0938.md) · [Следующий том](symbols-0940.md)

<a id="sym-938001"></a>

## FTestCommandBuilder::Then

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 34 · function

```
FTestCommandBuilder & FTestCommandBuilder::Then(TFunction<void ()> Action)
```

Возвращает результат Do с аргументами Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 34–37

```
36 Возвращает Do(Action)
```

<a id="sym-938002"></a>

## FTestCommandBuilder::Then

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 39 · function

```
FTestCommandBuilder & FTestCommandBuilder::Then(const TCHAR * Description,TFunction<void ()> Action)
```

Возвращает результат Do с аргументами Description, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 39–42

```
41 Возвращает Do(Description, Action)
```

<a id="sym-938003"></a>

## FTestCommandBuilder::Until

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 44 · function

```
FTestCommandBuilder & FTestCommandBuilder::Until(const TCHAR * Description,TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Границы Ctags · строки 44–51

```
46 Если (!TestRunner.HasAnyErrors())
48   Вызывает CommandQueue.Add(MakeShared<FWaitUntil>(TestRunner, Query, Timeout, Description))
50 Возвращает *this
```

<a id="sym-938004"></a>

## FTestCommandBuilder::Until

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 53 · function

```
FTestCommandBuilder & FTestCommandBuilder::Until(TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Возвращает результат Until с аргументами nullptr, Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 53–56

```
55 Возвращает Until(nullptr, Query, Timeout)
```

<a id="sym-938005"></a>

## FTestCommandBuilder::DoAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 59 · function

```
FTestCommandBuilder & FTestCommandBuilder::DoAsync(const TCHAR * Description,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Границы Ctags · строки 59–66

```
61 Если (!TestRunner.HasAnyErrors())
63   Вызывает CommandQueue.Add(MakeShared<TAsyncExecute<ResultType>>(TestRunner, MoveTemp(AsyncAction), Timeout, Description))
65 Возвращает *this
```

<a id="sym-938006"></a>

## FTestCommandBuilder::DoAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 69 · function

```
FTestCommandBuilder & FTestCommandBuilder::DoAsync(TFunction<TAsyncResult<ResultType> ()> AsyncAction,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Границы Ctags · строки 69–72

```
71 Возвращает DoAsync<ResultType>(nullptr, MoveTemp(AsyncAction), Timeout)
```

<a id="sym-938007"></a>

## FTestCommandBuilder::DoAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 75 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::DoAsync(const TCHAR * Description,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<void (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

AST · строки 75–86

```
81 Если (!TestRunner.HasAnyErrors())
83   Вызывает CommandQueue.Add(MakeShared<TAsyncExecute<ResultType, FExecute>>(TestRunner, MoveTemp(AsyncAction), Timeout, Description, MoveTemp(ResultCallback)))
85 Возвращает *this
```

<a id="sym-938008"></a>

## FTestCommandBuilder::DoAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 89 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::DoAsync(TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<void (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

AST · строки 89–95

```
94 Возвращает DoAsync<ResultType>(nullptr, MoveTemp(AsyncAction), MoveTemp(ResultCallback), Timeout)
```

<a id="sym-938009"></a>

## FTestCommandBuilder::ThenAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 98 · function

```
FTestCommandBuilder & FTestCommandBuilder::ThenAsync(const TCHAR * Description,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Границы Ctags · строки 98–101

```
100 Возвращает DoAsync<ResultType>(Description, MoveTemp(AsyncAction), Timeout)
```

<a id="sym-938010"></a>

## FTestCommandBuilder::ThenAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 104 · function

```
FTestCommandBuilder & FTestCommandBuilder::ThenAsync(TFunction<TAsyncResult<ResultType> ()> AsyncAction,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Границы Ctags · строки 104–107

```
106 Возвращает DoAsync<ResultType>(nullptr, MoveTemp(AsyncAction), Timeout)
```

<a id="sym-938011"></a>

## FTestCommandBuilder::ThenAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 110 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::ThenAsync(const TCHAR * Description,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<void (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

AST · строки 110–117

```
116 Возвращает DoAsync<ResultType>(Description, MoveTemp(AsyncAction), MoveTemp(ResultCallback), Timeout)
```

<a id="sym-938012"></a>

## FTestCommandBuilder::ThenAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 120 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::ThenAsync(TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<void (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

AST · строки 120–126

```
125 Возвращает DoAsync<ResultType>(nullptr, MoveTemp(AsyncAction), MoveTemp(ResultCallback), Timeout)
```

<a id="sym-938013"></a>

## FTestCommandBuilder::UntilAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 129 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::UntilAsync(const TCHAR * Description,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<bool (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> AsyncActionTimeout=CQTest::DefaultTimeout,TOptional<FTimespan> ConditionTimeout=CQTest::DefaultTimeout)
```

AST · строки 129–141

```
136 Если (!TestRunner.HasAnyErrors())
138   Вызывает CommandQueue.Add(MakeShared<TAsyncExecute<ResultType, FWaitUntil>>(TestRunner, MoveTemp(AsyncAction), AsyncActionTimeout, Description, MoveTemp(ResultCallback), ConditionTimeout))
140 Возвращает *this
```

<a id="sym-938014"></a>

## FTestCommandBuilder::UntilAsync

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 144 · function

```
TEnableIf<!std::is_void_v<ResultType>,FTestCommandBuilder &>::Type FTestCommandBuilder::UntilAsync(TFunction<TAsyncResult<ResultType> ()> AsyncAction,TFunction<bool (typename TAsyncResultCallbackArg<ResultType>::Type)> ResultCallback,TOptional<FTimespan> AsyncActionTimeout=CQTest::DefaultTimeout,TOptional<FTimespan> ConditionTimeout=CQTest::DefaultTimeout)
```

AST · строки 144–151

```
150 Возвращает UntilAsync<ResultType>(nullptr, MoveTemp(AsyncAction), MoveTemp(ResultCallback), AsyncActionTimeout, ConditionTimeout)
```

<a id="sym-938015"></a>

## FTestCommandBuilder::StartWhen

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 153 · function

```
FTestCommandBuilder & FTestCommandBuilder::StartWhen(TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Возвращает результат Until с аргументами Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–156

```
155 Возвращает Until(Query, Timeout)
```

<a id="sym-938016"></a>

## FTestCommandBuilder::StartWhen

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 158 · function

```
FTestCommandBuilder & FTestCommandBuilder::StartWhen(const TCHAR * Description,TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Возвращает результат Until с аргументами Description, Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 158–161

```
160 Возвращает Until(Description, Query, Timeout)
```

<a id="sym-938017"></a>

## FTestCommandBuilder::WaitDelay

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 164 · function

```
FTestCommandBuilder & FTestCommandBuilder::WaitDelay(FTimespan Timeout)
```

Возвращает результат WaitDelay с аргументами nullptr, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 164–167

```
166 Возвращает WaitDelay(nullptr, Timeout)
```

<a id="sym-938018"></a>

## FTestCommandBuilder::WaitDelay

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 170 · function

```
FTestCommandBuilder & FTestCommandBuilder::WaitDelay(const TCHAR * Description,FTimespan Timeout)
```

Границы Ctags · строки 170–177

```
172 Если (!TestRunner.HasAnyErrors())
174   Вызывает CommandQueue.Add(MakeShared<FWaitDelay>(TestRunner, Timeout, Description))
176 Возвращает *this
```

<a id="sym-938019"></a>

## FTestCommandBuilder::OnTearDown

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 179 · function

```
FTestCommandBuilder & FTestCommandBuilder::OnTearDown(const TCHAR * Description,TFunction<void ()> Action)
```

Границы Ctags · строки 179–186

```
181 Если (!TestRunner.HasAnyErrors())
183   Вызывает TearDownQueue.Add(MakeShared<FExecute>(TestRunner, Action, Description, ECQTestFailureBehavior::Run))
185 Возвращает *this
```

<a id="sym-938020"></a>

## FTestCommandBuilder::OnTearDown

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 188 · function

```
FTestCommandBuilder & FTestCommandBuilder::OnTearDown(TFunction<void ()> Action)
```

Возвращает результат OnTearDown с аргументами nullptr, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 188–191

```
190 Возвращает OnTearDown(nullptr, Action)
```

<a id="sym-938021"></a>

## FTestCommandBuilder::CleanUpWith

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 193 · function

```
FTestCommandBuilder & FTestCommandBuilder::CleanUpWith(const TCHAR * Description,TFunction<void ()> Action)
```

Возвращает результат OnTearDown с аргументами Description, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 193–196

```
195 Возвращает OnTearDown(Description, Action)
```

<a id="sym-938022"></a>

## FTestCommandBuilder::CleanUpWith

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 198 · function

```
FTestCommandBuilder & FTestCommandBuilder::CleanUpWith(TFunction<void ()> Action)
```

Возвращает результат OnTearDown с аргументами nullptr, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 198–201

```
200 Возвращает OnTearDown(nullptr, Action)
```

<a id="sym-938023"></a>

## FTestCommandBuilder::Build

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 203 · function

```
TSharedPtr<IAutomationLatentCommand> FTestCommandBuilder::Build()
```

Возвращает результат BuildQueue с аргументами CommandQueue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает BuildQueue(CommandQueue)
```

<a id="sym-938024"></a>

## FTestCommandBuilder::BuildTearDown

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 208 · function

```
TSharedPtr<IAutomationLatentCommand> FTestCommandBuilder::BuildTearDown()
```

AST · строки 208–213

```
211 Вызывает Algo::Reverse(TearDownQueue)
212 Возвращает BuildQueue(TearDownQueue)
```

<a id="sym-938025"></a>

## FTestCommandBuilder::BuildQueue

Source/Developer/CQTest/Public/Commands/TestCommandBuilder.h, строка 216 · function

```
TSharedPtr<IAutomationLatentCommand> FTestCommandBuilder::BuildQueue(TArray<TSharedPtr<IAutomationLatentCommand>> & Queue)
```

AST · строки 216–234

```
218 Объявляет — TSharedPtr<IAutomationLatentCommand> Result = nullptr;
219 Если (Queue.Num() == 0)
221   Возвращает Result
223 Иначе
223   Если (Queue.Num() == 1)
225     Записывает в Result значение Queue[0]
227   Иначе
229     Записывает в Result значение MakeShared<FRunSequence>(Queue)
232 Вызывает Queue.Empty()
233 Возвращает Result
```

<a id="sym-938026"></a>

## FWaitUntil::FWaitUntil

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 19 · function

```
FWaitUntil::FWaitUntil(FAutomationTestBase & InTestRunner,TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout,const TCHAR * InDescription=nullptr)
```

AST · строки 19–24

```
20 Инициализирует — : TestRunner(InTestRunner) , Query(MoveTemp(Query)) , Timeout(MakeTimeout(Timeout)) , Description(InDescription)
24 Пустое тело функции.
```

<a id="sym-938027"></a>

## FWaitUntil::Update

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 26 · prototype

```
UE_API bool FWaitUntil::Update()
```

Реализация для этой записи пока не установлена.

<a id="sym-938028"></a>

## FWaitUntil::MakeTimeout

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 36 · prototype

```
UE_API FTimespan FWaitUntil::MakeTimeout(TOptional<FTimespan> InTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937743)

<a id="sym-938029"></a>

## FWaitDelay::FWaitDelay

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 45 · function

```
FWaitDelay::FWaitDelay(FAutomationTestBase & InTestRunner,FTimespan Timeout,const TCHAR * InDescription=nullptr)
```

AST · строки 45–49

```
46 Инициализирует — : TestRunner(InTestRunner) , Timeout(Timeout) , Description(InDescription)
49 Пустое тело функции.
```

<a id="sym-938030"></a>

## FWaitDelay::Update

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 51 · prototype

```
UE_API bool FWaitDelay::Update()
```

[Разбор связанной реализации](symbols-0938.md#sym-937744)

<a id="sym-938031"></a>

## FExecute::FExecute

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 70 · function

```
FExecute::FExecute(FAutomationTestBase & InTestRunner,TFunction<void ()> Func,const TCHAR * InDescription=nullptr,ECQTestFailureBehavior InFailureBehavior=ECQTestFailureBehavior::Skip)
```

AST · строки 70–75

```
71 Инициализирует — : TestRunner(InTestRunner) , Func(MoveTemp(Func)) , Description(InDescription) , FailureBehavior(InFailureBehavior)
75 Пустое тело функции.
```

<a id="sym-938032"></a>

## FExecute::Update

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 77 · prototype

```
UE_API bool FExecute::Update()
```

[Разбор связанной реализации](symbols-0938.md#sym-937745)

<a id="sym-938033"></a>

## FRunSequence::FRunSequence

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 89 · function

```
FRunSequence::FRunSequence(const TArray<TSharedPtr<IAutomationLatentCommand>> & ToAdd)
```

AST · строки 89–92

```
90 Инициализирует — : Commands(ToAdd)
91 Пустое тело функции.
```

<a id="sym-938034"></a>

## FRunSequence::FRunSequence

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 95 · function

```
FRunSequence::FRunSequence(Cmds...Commands)
```

AST · строки 95–98

```
96 Инициализирует — : FRunSequence(TArray<TSharedPtr<IAutomationLatentCommand>>{ Commands... })
97 Пустое тело функции.
```

<a id="sym-938035"></a>

## FRunSequence::Append

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 100 · prototype

```
UE_API void FRunSequence::Append(TSharedPtr<IAutomationLatentCommand> ToAdd)
```

[Разбор связанной реализации](symbols-0938.md#sym-937746)

<a id="sym-938036"></a>

## FRunSequence::AppendAll

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 101 · prototype

```
UE_API void FRunSequence::AppendAll(TArray<TSharedPtr<IAutomationLatentCommand>> ToAdd)
```

[Разбор связанной реализации](symbols-0938.md#sym-937747)

<a id="sym-938037"></a>

## FRunSequence::Prepend

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 102 · prototype

```
UE_API void FRunSequence::Prepend(TSharedPtr<IAutomationLatentCommand> ToAdd)
```

[Разбор связанной реализации](symbols-0938.md#sym-937748)

<a id="sym-938038"></a>

## FRunSequence::IsEmpty

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 104 · function

```
bool FRunSequence::IsEmpty() const
```

Возвращает результат Commands.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Commands.IsEmpty()
```

<a id="sym-938039"></a>

## FRunSequence::Update

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 109 · prototype

```
UE_API bool FRunSequence::Update()
```

[Разбор связанной реализации](symbols-0938.md#sym-937749)

<a id="sym-938040"></a>

## AsyncExecuteDetails::CreateInternalCommandDescription

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 126 · function

```
const TCHAR * AsyncExecuteDetails::CreateInternalCommandDescription(TArray<FString> & OutDescriptions,const TCHAR * External,const TCHAR * Internal)
```

AST · строки 126–131

```
128 Если (!External)
128   Возвращает nullptr
129 Вызывает OutDescriptions.Emplace(FString::Printf(TEXT("%s [%s]"), External, Internal))
130 Возвращает *OutDescriptions.Last()
```

<a id="sym-938041"></a>

## AsyncExecuteDetails::TResultCommandFactory::Create

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 140 · function

```
TSharedRef<IAutomationLatentCommand> AsyncExecuteDetails::TResultCommandFactory::Create(FAutomationTestBase & TestRunner,TAsyncResult<ResultType> & AsyncResult,TArray<FString> & OutDescriptions,const TCHAR * BaseDescription,TFunction<void (typename TAsyncResultCallbackArg<ResultType>::Type)> && InFunc)
```

AST · строки 140–152

```
147 Возвращает MakeShared<FExecute>( TestRunner, [&Result = AsyncResult, Func = MoveTemp(InFunc)]() { return Func(Result.GetFuture().Get()); }, CreateInternalCommandDescription(OutDescriptions, BaseDescription, TEXT("Handle result [FExecute]")) )
```

<a id="sym-938042"></a>

## AsyncExecuteDetails::TResultCommandFactory::Create::__anonbe9e77340102

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 149 · function

```
AsyncExecuteDetails::TResultCommandFactory::Create::__anonbe9e77340102()
```

Лямбда AST · строки 149–149

```
149 Захват лямбды — [&Result = AsyncResult, Func = MoveTemp(InFunc)]
149 Возвращает Func(Result.GetFuture().Get())
```

<a id="sym-938043"></a>

## AsyncExecuteDetails::TResultCommandFactory::Create

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 161 · function

```
TSharedRef<IAutomationLatentCommand> AsyncExecuteDetails::TResultCommandFactory::Create(FAutomationTestBase & TestRunner,TAsyncResult<ResultType> & AsyncResult,TArray<FString> & OutDescriptions,const TCHAR * BaseDescription,TFunction<bool (typename TAsyncResultCallbackArg<ResultType>::Type)> && InFunc,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

AST · строки 161–175

```
169 Возвращает MakeShared<FWaitUntil>( TestRunner, [&Result = AsyncResult, Func = MoveTemp(InFunc)]() { return Func(Result.GetFuture().Get()); }, Timeout, CreateInternalCommandDescription(OutDescriptions, BaseDescription, TEXT("Handle result [FWaitUntil]")) )
```

<a id="sym-938044"></a>

## AsyncExecuteDetails::TResultCommandFactory::Create::__anonbe9e77340202

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 171 · function

```
AsyncExecuteDetails::TResultCommandFactory::Create::__anonbe9e77340202()
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&Result = AsyncResult, Func = MoveTemp(InFunc)]
171 Возвращает Func(Result.GetFuture().Get())
```

<a id="sym-938045"></a>

## TAsyncExecute::TAsyncExecute

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 187 · function

```
TAsyncExecute::TAsyncExecute(FAutomationTestBase & TestRunner,TFunction<TAsyncResult<ResultType> ()> AsyncAction,TOptional<FTimespan> AsyncActionTimeout=CQTest::DefaultTimeout,const TCHAR * Description=nullptr,ResultCommandArgs &&...Args)
```

AST · строки 187–220

```
195 Вызывает RunSequence.Append(MakeShared<FExecute>( TestRunner, [&Result = AsyncResult, Action = MoveTemp(AsyncAction)]() { Result = Action(); }, AsyncExecuteDetails::CreateInternalCommandDescription(Descriptions, Description, TEXT("Execute async action")) ))
200 Вызывает RunSequence.Append(MakeShared<FWaitUntil>( TestRunner, [&Result = AsyncResult]() { return Result.GetFuture().IsReady(); }, AsyncActionTimeout, AsyncExecuteDetails::CreateInternalCommandDescription(Descriptions, Description, TEXT("Wait async result")) ))
206 Если (!std::is_void_v<ResultCommandType>)
208   Операция — static_assert(!std::is_void_v<ResultType>, "The <ResultType> 'void' should not be used with <ResultCommandType>. " "Instead, consider using a standalone command for any subsequent actions.");
212   Вызывает RunSequence.Append(AsyncExecuteDetails::TResultCommandFactory<ResultType, ResultCommandType>::Create( TestRunner, AsyncResult, Descriptions, Description, std::forward<ResultCommandArgs>(Args)...) )
```

<a id="sym-938046"></a>

## TAsyncExecute::TAsyncExecute::__anonbe9e77340302

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 197 · function

```
TAsyncExecute::TAsyncExecute::__anonbe9e77340302()
```

Лямбда AST · строки 197–197

```
197 Захват лямбды — [&Result = AsyncResult, Action = MoveTemp(AsyncAction)]
197 Записывает в Result значение Action()
```

<a id="sym-938047"></a>

## TAsyncExecute::TAsyncExecute::__anonbe9e77340402

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 202 · function

```
TAsyncExecute::TAsyncExecute::__anonbe9e77340402()
```

Лямбда AST · строки 202–202

```
202 Захват лямбды — [&Result = AsyncResult]
202 Возвращает Result.GetFuture().IsReady()
```

<a id="sym-938048"></a>

## TAsyncExecute::Update

Source/Developer/CQTest/Public/Commands/TestCommands.h, строка 222 · function

```
bool TAsyncExecute::Update()
```

Возвращает результат RunSequence.Update без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает RunSequence.Update()
```

<a id="sym-938049"></a>

## FActorTestSpawner::FActorTestSpawner

Source/Developer/CQTest/Public/Components/ActorTestSpawner.h, строка 38 · prototype

```
FActorTestSpawner::FActorTestSpawner()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938050"></a>

## FActorTestSpawner::~FActorTestSpawner

Source/Developer/CQTest/Public/Components/ActorTestSpawner.h, строка 40 · prototype

```
UE_API FActorTestSpawner::~FActorTestSpawner()
```

[Разбор связанной реализации](symbols-0938.md#sym-937753)

<a id="sym-938051"></a>

## FActorTestSpawner::InitializeGameSubsystems

Source/Developer/CQTest/Public/Components/ActorTestSpawner.h, строка 43 · prototype

```
UE_API void FActorTestSpawner::InitializeGameSubsystems()
```

[Разбор связанной реализации](symbols-0938.md#sym-937755)

Комментарий исходника

```
Initialize the GameSubsystem for the test world.
```

<a id="sym-938052"></a>

## FActorTestSpawner::GetGameInstance

Source/Developer/CQTest/Public/Components/ActorTestSpawner.h, строка 46 · prototype

```
UE_API UTestGameInstance * FActorTestSpawner::GetGameInstance()
```

[Разбор связанной реализации](symbols-0938.md#sym-937756)

Комментарий исходника

```
Returns a pointer to the test game instance.
```

<a id="sym-938053"></a>

## FActorTestSpawner::CreateWorld

Source/Developer/CQTest/Public/Components/ActorTestSpawner.h, строка 50 · prototype

```
UE_API UWorld * FActorTestSpawner::CreateWorld()
```

[Разбор связанной реализации](symbols-0938.md#sym-937754)

Комментарий исходника

```
Returns a newly created world.
```

<a id="sym-938054"></a>

## FCQTestBlueprintHelper::FindDataBlueprint

Source/Developer/CQTest/Public/Components/CQTestBlueprintHelper.h, строка 45 · prototype

```
UObject * FCQTestBlueprintHelper::FindDataBlueprint(const FString & Directory,const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937758)

Комментарий исходника

```
Finds the UObject given a directory and asset name to find.

@param Directory - Directory path where the asset resides.
@param Name - Name of the asset.

@return pointer to the UObject that was found and loaded, returns nullptr if no object was found

@note Method uses a static cache to store information regarding directories and assets.
```

<a id="sym-938055"></a>

## FCQTestBlueprintHelper::GetBlueprintClass

Source/Developer/CQTest/Public/Components/CQTestBlueprintHelper.h, строка 57 · prototype

```
UClass * FCQTestBlueprintHelper::GetBlueprintClass(const FString & Directory,const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937757)

Комментарий исходника

```
Gets the UClass of a UObject loaded from a given directory and asset name.

@param Directory - Directory path where the asset resides.
@param Name - Name of the asset.

@return pointer of the blueprint's generated class

@note Method guarantees that the UClass returned is valid, will assert otherwise.
```

<a id="sym-938056"></a>

## FCQTestSlateComponent::FCQTestSlateComponent

Source/Developer/CQTest/Public/Components/CQTestSlateComponent.h, строка 41 · prototype

```
UE_API FCQTestSlateComponent::FCQTestSlateComponent()
```

[Разбор связанной реализации](symbols-0938.md#sym-937760)

<a id="sym-938057"></a>

## FCQTestSlateComponent::~FCQTestSlateComponent

Source/Developer/CQTest/Public/Components/CQTestSlateComponent.h, строка 42 · prototype

```
UE_API FCQTestSlateComponent::~FCQTestSlateComponent()
```

[Разбор связанной реализации](symbols-0938.md#sym-937761)

<a id="sym-938058"></a>

## FCQTestSlateComponent::HaveTicksElapsed

Source/Developer/CQTest/Public/Components/CQTestSlateComponent.h, строка 54 · prototype

```
UE_API bool FCQTestSlateComponent::HaveTicksElapsed(uint32 Ticks)
```

[Разбор связанной реализации](symbols-0938.md#sym-937762)

Комментарий исходника

```
Initializes the ExpectedTick variable to be checked against the amount of times Slate has ticked.
Will be used to check Slate has ticked the expected amount before confirming and resetting the ExpectedTick.

@param Ticks - Number of ticks we're expecting to have elapsed

@return true when Slate has ticked the provided number of times.

@note Method is meant to be used as the only statement within a latent command that waits until the predicate is met, such as FWaitUntil, Until, or StartWhen methods.
```

<a id="sym-938059"></a>

## FCQTestSlateComponent::GetTotalElapsedTicks

Source/Developer/CQTest/Public/Components/CQTestSlateComponent.h, строка 57 · function

```
uint32 FCQTestSlateComponent::GetTotalElapsedTicks()
```

AST · строки 57–60

```
59 Возвращает TickCounter
```

<a id="sym-938060"></a>

## FCQTestSlateComponent::OnPostTick

Source/Developer/CQTest/Public/Components/CQTestSlateComponent.h, строка 68 · prototype

```
UE_API void FCQTestSlateComponent::OnPostTick(const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0938.md#sym-937763)

Комментарий исходника

```
Called on Slate's Post Tick

@param InDeltaTime - Elapsed time since the last tick. While the value is not being used directly, it is needed to register for Slate's delegate.
```

<a id="sym-938061"></a>

## FMapTestSpawner::FMapTestSpawner

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 57 · function

```
FMapTestSpawner::FMapTestSpawner(const FString & MapDirectory,const FString & MapName)
```

AST · строки 57–58

```
58 Инициализирует — : MapDirectory(MapDirectory), MapName(MapName)
58 Пустое тело функции.
```

<a id="sym-938062"></a>

## FMapTestSpawner::~FMapTestSpawner

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 61 · prototype

```
FMapTestSpawner::~FMapTestSpawner()
```

[Разбор связанной реализации](symbols-0938.md#sym-937768)

Комментарий исходника

```
Destructor
```

<a id="sym-938063"></a>

## FMapTestSpawner::CreateFromTempLevel

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 70 · prototype

```
TUniquePtr<FMapTestSpawner> FMapTestSpawner::CreateFromTempLevel(FTestCommandBuilder & InCommandBuilder)
```

[Разбор связанной реализации](symbols-0938.md#sym-937769)

Комментарий исходника

```
Creates an instance of the MapTestSpawner with a temporary level ready for use.

@param InCommandBuilder - Test Command Builder used to assist with setup.

@return unique instance of the FMapTestSpawner, nullptr otherwise
```

<a id="sym-938064"></a>

## FMapTestSpawner::AddWaitUntilLoadedCommand

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 81 · prototype

```
void FMapTestSpawner::AddWaitUntilLoadedCommand(FAutomationTestBase * TestRunner,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937771)

Комментарий исходника

```
Loads the map specified from the MapDirectory and MapName to be prepared for the test.

@param TestRunner - TestRunner used to send the latent command needed for map preparations.
@param Timeout - Duration that the latent command can execute before reporting an error.

@note Must be called outside of a latent action. Preferably within BEFORE_TEST.
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.MapTest` CVar.
```

<a id="sym-938065"></a>

## FMapTestSpawner::FindFirstPlayerPawn

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 86 · prototype

```
APawn * FMapTestSpawner::FindFirstPlayerPawn()
```

[Разбор связанной реализации](symbols-0938.md#sym-937774)

Комментарий исходника

```
Finds the first pawn in the given map.
```

<a id="sym-938066"></a>

## FMapTestSpawner::CreateWorld

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 90 · prototype

```
UWorld * FMapTestSpawner::CreateWorld()
```

[Разбор связанной реализации](symbols-0938.md#sym-937773)

Комментарий исходника

```
Returns a newly created world.
```

<a id="sym-938067"></a>

## FMapTestSpawner::OnEndPlayMap

Source/Developer/CQTest/Public/Components/MapTestSpawner.h, строка 94 · prototype

```
void FMapTestSpawner::OnEndPlayMap()
```

[Разбор связанной реализации](symbols-0938.md#sym-937775)

Комментарий исходника

```
Handler called when the PIE session ends.
```

<a id="sym-938068"></a>

## FBasePIENetworkComponentState::~FBasePIENetworkComponentState

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 74 · prototype

```
FBasePIENetworkComponentState::~FBasePIENetworkComponentState()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938069"></a>

## FBasePIENetworkComponent::FBasePIENetworkComponent

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 113 · prototype

```
FBasePIENetworkComponent::FBasePIENetworkComponent(FAutomationTestBase * InTestRunner,FTestCommandBuilder & InCommandBuilder,bool IsInitializing,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937777)

Комментарий исходника

```
Construct the BasePIENetworkComponent.

@param InTestRunner - Pointer to the TestRunner used for test reporting.
@param InCommandBuilder - Reference to the latent command manager.
@param IsInitializing - Bool specifying if the Automation framework is still being initialized.
@param Timeout - Duration that the latent command can execute before reporting an error.

@note Requires that the `FBasePIENetworkComponent` is built using the `FNetworkComponentBuilder` as this will setup the server and client `FBasePIENetworkComponentState`
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938070"></a>

## FBasePIENetworkComponent::Then

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 122 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Then(TFunction<void ()> Action)
```

[Разбор связанной реализации](symbols-0938.md#sym-937786)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame.

@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938071"></a>

## FBasePIENetworkComponent::Then

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 132 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Then(const TCHAR * Description,TFunction<void ()> Action)
```

[Разбор связанной реализации](symbols-0938.md#sym-937788)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame.

@param Description - Description of the provided function to be logged.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938072"></a>

## FBasePIENetworkComponent::Do

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 141 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Do(TFunction<void ()> Action)
```

[Разбор связанной реализации](symbols-0938.md#sym-937787)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame.

@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938073"></a>

## FBasePIENetworkComponent::Do

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 151 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Do(const TCHAR * Description,TFunction<void ()> Action)
```

[Разбор связанной реализации](symbols-0938.md#sym-937789)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame.

@param Description - Description of the provided function to be logged.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938074"></a>

## FBasePIENetworkComponent::Until

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 164 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Until(TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937790)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout.

@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note Will continue to execute until the function provided evaluates to `true` or the duration exceeds the specified timeout.
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938075"></a>

## FBasePIENetworkComponent::Until

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 178 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::Until(const TCHAR * Description,TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937791)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout.

@param Description - Description of the provided function to be logged.
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note Will continue to execute until the function provided evaluates to `true` or the duration exceeds the specified timeout.
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938076"></a>

## FBasePIENetworkComponent::StartWhen

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 191 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::StartWhen(TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937792)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout.

@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note Will continue to execute until the function provided evaluates to `true` or the duration exceeds the specified timeout.
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938077"></a>

## FBasePIENetworkComponent::StartWhen

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 205 · prototype

```
FBasePIENetworkComponent & FBasePIENetworkComponent::StartWhen(const TCHAR * Description,TFunction<bool ()> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937793)

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout.

@param Description - Description of the provided function to be logged.
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note Will continue to execute until the function provided evaluates to `true` or the duration exceeds the specified timeout.
@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938078"></a>

## FBasePIENetworkComponent::StopPie

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 209 · prototype

```
void FBasePIENetworkComponent::StopPie()
```

[Разбор связанной реализации](symbols-0938.md#sym-937794)

Комментарий исходника

```
Prepares the active PIE sessions to be stopped.
```

<a id="sym-938079"></a>

## FBasePIENetworkComponent::StartPie

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 212 · prototype

```
void FBasePIENetworkComponent::StartPie()
```

[Разбор связанной реализации](symbols-0938.md#sym-937795)

Комментарий исходника

```
Setup settings for a network session and start PIE sessions for both the server and client with the network settings applied.
```

<a id="sym-938080"></a>

## FBasePIENetworkComponent::SetWorlds

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 221 · prototype

```
bool FBasePIENetworkComponent::SetWorlds()
```

[Разбор связанной реализации](symbols-0938.md#sym-937796)

Комментарий исходника

```
Fetch all of the worlds that will be used for the networked session.

@return true if an error was encountered or if the PIE sessions were created with the correct network settings, false otherwise.

@note Method is expected to be used within the `Until` latent command to then wait until the worlds are ready for use.
```

<a id="sym-938081"></a>

## FBasePIENetworkComponent::SetPacketSettings

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 224 · prototype

```
void FBasePIENetworkComponent::SetPacketSettings() const
```

[Разбор связанной реализации](symbols-0938.md#sym-937800)

Комментарий исходника

```
Sets the packet settings used to simulate packet behavior over a network.
```

<a id="sym-938082"></a>

## FBasePIENetworkComponent::ConnectClientsToServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 227 · prototype

```
void FBasePIENetworkComponent::ConnectClientsToServer()
```

[Разбор связанной реализации](symbols-0938.md#sym-937801)

Комментарий исходника

```
Connects all available clients to the server.
```

<a id="sym-938083"></a>

## FBasePIENetworkComponent::AwaitClientsReady

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 236 · prototype

```
bool FBasePIENetworkComponent::AwaitClientsReady() const
```

[Разбор связанной реализации](symbols-0938.md#sym-937803)

Комментарий исходника

```
Go through all of the client connections to make sure they are connected and ready.

@return true if an error was encountered or if the connections all have a valid controller, false otherwise.

@note Method is expected to be used within the `Until` latent command to then wait until the worlds are ready for use.
```

<a id="sym-938084"></a>

## FBasePIENetworkComponent::RestoreState

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 239 · prototype

```
void FBasePIENetworkComponent::RestoreState()
```

[Разбор связанной реализации](symbols-0938.md#sym-937804)

Комментарий исходника

```
Restore back to the state prior to test execution.
```

<a id="sym-938085"></a>

## FBasePIENetworkComponent::MakeTimeout

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 248 · prototype

```
FTimespan FBasePIENetworkComponent::MakeTimeout(TOptional<FTimespan> Timeout)
```

[Разбор связанной реализации](symbols-0938.md#sym-937805)

Комментарий исходника

```
Creates a timeout to be used.

@param Timeout - Duration that the latent command can execute before reporting an error.

@return either the FTimespan specified or the value from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938086"></a>

## FPIENetworkComponent::FPIENetworkComponent

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 280 · function

```
FPIENetworkComponent::FPIENetworkComponent(FAutomationTestBase * InTestRunner,FTestCommandBuilder & InCommandBuilder,bool IsInitializing)
```

AST · строки 280–281

```
281 Инициализирует — : FBasePIENetworkComponent(InTestRunner, InCommandBuilder, IsInitializing)
281 Пустое тело функции.
```

<a id="sym-938087"></a>

## FPIENetworkComponent::ThenServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 290 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenServer(TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on the server.

@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938088"></a>

## FPIENetworkComponent::ThenServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 300 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenServer(const TCHAR * Description,TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on the server.

@param Description - Description of the provided function to be logged.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938089"></a>

## FPIENetworkComponent::ThenClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 309 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenClients(TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on all clients.

@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938090"></a>

## FPIENetworkComponent::ThenClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 319 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenClients(const TCHAR * Description,TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on all clients.

@param Description - Description of the provided function to be logged.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938091"></a>

## FPIENetworkComponent::ThenClient

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 329 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenClient(int32 ClientIndex,TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on a given client.

@param ClientIndex - Index of the connected client.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938092"></a>

## FPIENetworkComponent::ThenClient

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 340 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenClient(const TCHAR * Description,int32 ClientIndex,TFunction<void (NetworkDataType &)> Action)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution on a subsequent frame on a given client.

@param Description - Description of the provided function to be logged.
@param ClientIndex - Index of the connected client.
@param Action - Function to be executed.

@return a reference to this
```

<a id="sym-938093"></a>

## FPIENetworkComponent::UntilServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 352 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilServer(TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on the server.

@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938094"></a>

## FPIENetworkComponent::UntilServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 365 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilServer(const TCHAR * Description,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on the server.

@param Description - Description of the latent command
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938095"></a>

## FPIENetworkComponent::UntilClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 377 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilClients(TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on all clients.

@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938096"></a>

## FPIENetworkComponent::UntilClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 390 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilClients(const TCHAR * Description,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on all clients.

@param Description - Description of the latent command
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938097"></a>

## FPIENetworkComponent::UntilClient

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 403 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilClient(int32 ClientIndex,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on a given client.

@param ClientIndex - Index of the connected client.
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938098"></a>

## FPIENetworkComponent::UntilClient

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 417 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::UntilClient(const TCHAR * Description,int32 ClientIndex,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Enqueues a function to the latent command manager for execution until completion or timeout on a given client.

@param Description - Description of the latent command
@param ClientIndex - Index of the connected client.
@param Query - Function to be executed.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938099"></a>

## FPIENetworkComponent::ThenClientJoins

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 428 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::ThenClientJoins(TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Has a new client request a late join and syncs the server and other clients with the new client PIE session.

@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938100"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 440 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::SpawnAndReplicate(TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Spawns an actor on the server and replicates to the clients.

@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938101"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 453 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::SpawnAndReplicate(const FActorSpawnParameters & SpawnParameters,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Spawns an actor on the server and replicates to the clients.

@param SpawnParameters - Parameters that can be used when spawning an Actor.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938102"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 466 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::SpawnAndReplicate(TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Spawns an actor on the server and replicates to the clients.

@param BeforeReplicate - Function to be called after Actor has been spawned, but before being replicated to the other clients.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938103"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 480 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::SpawnAndReplicate(const FActorSpawnParameters & SpawnParameters,TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Spawns an actor on the server and replicates to the connected clients.

@param SpawnParameters - Parameters that can be used when spawning an Actor.
@param BeforeReplicate - Function to be called after Actor has been spawned, but before being replicated to the other clients.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938104"></a>

## FPIENetworkComponent::SpawnOnServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 497 · prototype

```
FPIENetworkComponent & FPIENetworkComponent::SpawnOnServer(const FActorSpawnParameters & SpawnParameters,TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout=CQTest::DefaultTimeout)
```

Комментарий исходника

```
Spawns an actor on the server.

@param SpawnParameters - Parameters that can be used when spawning an Actor.
@param BeforeReplicate - Function to be called after Actor has been spawned.
@param Timeout - Duration that the latent command can execute before reporting an error.

@return a reference to this

@note If no value is provided for the timeout, value will be pulled from the `TestFramework.CQTest.CommandTimeout.Network` CVar.
```

<a id="sym-938105"></a>

## FPIENetworkComponent::ReplicateToClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 506 · prototype

```
bool FPIENetworkComponent::ReplicateToClients(NetworkDataType & ClientState)
```

[Разбор связанной реализации](symbols-0939.md#sym-938209)

Комментарий исходника

```
Replicates all Actors to the connected client.

@param ClientState - Client state to receive the updated Actor.

@return true if all Actors have been successfully replicated on this client
```

<a id="sym-938106"></a>

## FNetworkComponentBuilder::FNetworkComponentBuilder

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 522 · prototype

```
FNetworkComponentBuilder::FNetworkComponentBuilder()
```

[Разбор связанной реализации](symbols-0939.md#sym-938210)

Комментарий исходника

```
Construct the NetworkComponentBuilder.

@note Will assert if the `NetworkDataType` used is not of type or derived from `FBasePIENetworkComponentState`
```

<a id="sym-938107"></a>

## FNetworkComponentBuilder::WithClients

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 533 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::WithClients(int32 ClientCount)
```

Комментарий исходника

```
Specifies the number of clients to be used.

@param ClientCount - Number of clients not including the listen server.

@return a reference to this

@note Number of clients should exclude the server, even if using the server as a listen server.
```

<a id="sym-938108"></a>

## FNetworkComponentBuilder::AsDedicatedServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 540 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::AsDedicatedServer()
```

Комментарий исходника

```
Build the server as a dedicated server.

@return a reference to this
```

<a id="sym-938109"></a>

## FNetworkComponentBuilder::AsListenServer

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 547 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::AsListenServer()
```

Комментарий исходника

```
Build the server as a listen server.

@return a reference to this
```

<a id="sym-938110"></a>

## FNetworkComponentBuilder::WithPacketSimulationSettings

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 556 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::WithPacketSimulationSettings(FPacketSimulationSettings * InPacketSimulationSettings)
```

Комментарий исходника

```
Build the FPIENetworkComponent to use the provided packet simulation settings.

@param InPacketSimulationSettings - Settings used to simulate packet behavior over a network.

@return a reference to this
```

<a id="sym-938111"></a>

## FNetworkComponentBuilder::WithGameMode

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 565 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::WithGameMode(TSubclassOf<AGameModeBase> InGameMode)
```

Комментарий исходника

```
Build the FPIENetworkComponent to use the provided game mode.

@param InGameMode - GameMode used for the networked session.

@return a reference to this
```

<a id="sym-938112"></a>

## FNetworkComponentBuilder::WithGameInstanceClass

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 574 · prototype

```
FNetworkComponentBuilder & FNetworkComponentBuilder::WithGameInstanceClass(FSoftClassPath InGameInstanceClass)
```

Комментарий исходника

```
Build the FPIENetworkComponent to restore back to the provided game instance.

@param InGameInstanceClass - GameInstance to restore back to.

@return a reference to this
```

<a id="sym-938113"></a>

## FNetworkComponentBuilder::Build

Source/Developer/CQTest/Public/Components/PIENetworkComponent.h, строка 581 · prototype

```
void FNetworkComponentBuilder::Build(FPIENetworkComponent<NetworkDataType> & OutNetwork)
```

[Разбор связанной реализации](symbols-0939.md#sym-938217)

Комментарий исходника

```
Build the FPIENetworkComponent with the provided data.

@param OutNetwork - Reference to the FPIENetworkComponent.
```

<a id="sym-938114"></a>

## FPIENetworkTestStateRestorer::FPIENetworkTestStateRestorer

Source/Developer/CQTest/Public/Components/PIENetworkTestStateRestorer.h, строка 19 · prototype

```
FPIENetworkTestStateRestorer::FPIENetworkTestStateRestorer()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938115"></a>

## FPIENetworkTestStateRestorer::FPIENetworkTestStateRestorer

Source/Developer/CQTest/Public/Components/PIENetworkTestStateRestorer.h, строка 27 · prototype

```
UE_API FPIENetworkTestStateRestorer::FPIENetworkTestStateRestorer(const FSoftClassPath InGameInstanceClass,TSubclassOf<AGameModeBase> InGameMode)
```

[Разбор связанной реализации](symbols-0938.md#sym-937807)

Комментарий исходника

```
Construct the PIENetworkTestStateRestorer.

@param InGameInstanceClass - Current game instance prior to the test.
@param InGameMode - Current game mode prior to the test.
```

<a id="sym-938116"></a>

## FPIENetworkTestStateRestorer::Restore

Source/Developer/CQTest/Public/Components/PIENetworkTestStateRestorer.h, строка 30 · prototype

```
UE_API void FPIENetworkTestStateRestorer::Restore()
```

[Разбор связанной реализации](symbols-0938.md#sym-937808)

Комментарий исходника

```
Restore to the previous game instance and mode.
```

<a id="sym-938117"></a>

## FSpawnHelper::~FSpawnHelper

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 19 · prototype

```
UE_API FSpawnHelper::~FSpawnHelper()
```

[Разбор связанной реализации](symbols-0938.md#sym-937809)

Комментарий исходника

```
Destruct the Spawn Helper.
```

<a id="sym-938118"></a>

## FSpawnHelper::SpawnActor

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 32 · function

```
ActorType & FSpawnHelper::SpawnActor(const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters (),UClass * Class=nullptr)
```

Границы Ctags · строки 32–35

```
34 Возвращает SpawnActorAtInWorld<ActorType>(GetWorld(), FVector::ZeroVector, FRotator::ZeroRotator, SpawnParameters, Class)
```

<a id="sym-938119"></a>

## FSpawnHelper::SpawnActorAt

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 50 · function

```
ActorType & FSpawnHelper::SpawnActorAt(FVector const & Location,FRotator const & Rotation,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters (),UClass * Class=nullptr)
```

Границы Ctags · строки 50–53

```
52 Возвращает SpawnActorAtInWorld<ActorType>(GetWorld(), Location, Rotation, SpawnParameters, Class)
```

<a id="sym-938120"></a>

## FSpawnHelper::SpawnObject

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 61 · function

```
ObjectType & FSpawnHelper::SpawnObject()
```

Границы Ctags · строки 61–69

```
63 Операция — static_assert(!TIsDerivedFrom<ObjectType, AActor>::IsDerived, "Use SpawnActor to spawn AActors.");
64 Операция — static_assert(TIsDerivedFrom<ObjectType, UObject>::IsDerived, "Objects must derive from UObject.");
65 Объявляет — ObjectType* const Object = NewObject<ObjectType>();
66 Вызывает check(Object != nullptr)
67 Вызывает SpawnedObjects.Add(Object)
68 Возвращает *Object
```

<a id="sym-938121"></a>

## FSpawnHelper::GetWorld

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 72 · prototype

```
UE_API UWorld & FSpawnHelper::GetWorld()
```

[Разбор связанной реализации](symbols-0938.md#sym-937810)

Комментарий исходника

```
Returns a reference to the current world.
```

<a id="sym-938122"></a>

## FSpawnHelper::CreateWorld

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 80 · prototype

```
UWorld * FSpawnHelper::CreateWorld()
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938123"></a>

## FSpawnHelper::SpawnActorAtInWorld

Source/Developer/CQTest/Public/Components/SpawnHelper.h, строка 102 · function

```
ActorType & FSpawnHelper::SpawnActorAtInWorld(UWorld & World,const FVector & Location,const FRotator & Rotation,const FActorSpawnParameters & SpawnParameters=FActorSpawnParameters (),UClass * Class=nullptr)
```

Границы Ctags · строки 102–111

```
104 Операция — static_assert(TIsDerivedFrom<ActorType, AActor>::IsDerived, "Provided type does not derive from AActor");
106 Объявляет — ActorType* const Actor = Class ? World.SpawnActor<ActorType>(Class, Location, Rotation, SpawnParameters) : World.SpawnActor<ActorType>(Location, Rotation, SpawnParameters);
108 Вызывает check(Actor != nullptr)
109 Вызывает SpawnedActors.Add(Actor)
110 Возвращает *Actor
```

<a id="sym-938124"></a>

## CQTestAssetHelper::FAssetFilterBuilder::FAssetFilterBuilder

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 21 · prototype

```
CQTestAssetHelper::FAssetFilterBuilder::FAssetFilterBuilder()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938125"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithPackageName

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 32 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithPackageName(const FName & PackageName)
```

[Разбор связанной реализации](symbols-0938.md#sym-937811)

Комментарий исходника

```
Specifies the package name to be matched against.

@param PackageName - Full name of the package.

@return a reference to this

@note Method can be called multiple times to provide additional names.
```

<a id="sym-938126"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithPackagePath

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 45 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithPackagePath(const FName & PackagePath)
```

[Разбор связанной реализации](symbols-0938.md#sym-937812)

Комментарий исходника

```
Specifies the package path to be matched against.

@param PackagePath - Path of the package.

@return a reference to this

@note Method can be called multiple times to provide additional paths.
@note The path will be sanitized prior to being added to the filer (e.g. `Game/Assets/` converts to `/Game/Assets`).
@note The specified path, but not sub paths(by default), will be included. Sub paths will be included only if IncludeRecursivePaths is called with true.
```

<a id="sym-938127"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithSoftObjectPath

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 56 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithSoftObjectPath(const FSoftObjectPath & SoftObjectPath)
```

[Разбор связанной реализации](symbols-0938.md#sym-937813)

Комментарий исходника

```
Specifies the paths of specific assets to match.

@param SoftObjectPath - Top level asset path.

@return a reference to this

@note Method can be called multiple times to provide additional paths.
```

<a id="sym-938128"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithClassPath

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 68 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithClassPath(const FTopLevelAssetPath & ClassPath)
```

[Разбор связанной реализации](symbols-0938.md#sym-937814)

Комментарий исходника

```
Specifies the class paths of specific class instances to match.

@param ClassPath - Name of the Class instance.

@return a reference to this

@note Method can be called multiple times to provide additional paths.
@note Instances of the specified classes, but not subclasses (by default), will be included. Derived classes will be included only if IncludeRecursiveClasses is called with true.
```

<a id="sym-938129"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithTagAndValue

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 81 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithTagAndValue(const FName & Tag,TOptional<FString> Value)
```

[Разбор связанной реализации](symbols-0938.md#sym-937815)

Комментарий исходника

```
Specifies the tag and value of an asset to match.

@param Tag - Name of the asset property.
@param Value - Value of the asset property.

@return a reference to this

@note Method can be called multiple times to provide additional tag/value pairs.
@note Will only work on assets with properties marked with the AssetRegistrySearchable flag.
```

<a id="sym-938130"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithRecursiveClassPathsExclusion

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 92 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithRecursiveClassPathsExclusion(const FTopLevelAssetPath & RecursiveClassPathsExclusion)
```

[Разбор связанной реализации](symbols-0938.md#sym-937816)

Комментарий исходника

```
Specifies the class paths to exclude.

@param RecursiveClassPathsExclusion - Name of the Class instance.

@return a reference to this

@note Method can be called multiple times to provide additional paths.
```

<a id="sym-938131"></a>

## CQTestAssetHelper::FAssetFilterBuilder::IncludeRecursivePaths

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 99 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::IncludeRecursivePaths()
```

[Разбор связанной реализации](symbols-0938.md#sym-937817)

Комментарий исходника

```
Enables the inclusion of sub paths.

@return a reference to this
```

<a id="sym-938132"></a>

## CQTestAssetHelper::FAssetFilterBuilder::IncludeRecursiveClasses

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 106 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::IncludeRecursiveClasses()
```

[Разбор связанной реализации](symbols-0938.md#sym-937818)

Комментарий исходника

```
Enables the inclusion of subclass paths.

@return a reference to this
```

<a id="sym-938133"></a>

## CQTestAssetHelper::FAssetFilterBuilder::IncludeOnlyOnDiskAssets

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 113 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::IncludeOnlyOnDiskAssets()
```

[Разбор связанной реализации](symbols-0938.md#sym-937819)

Комментарий исходника

```
Enables matching only on assets found on disk and not in memory.

@return a reference to this
```

<a id="sym-938134"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithPackageFlags

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 122 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithPackageFlags(uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-0938.md#sym-937820)

Комментарий исходника

```
Specifies matching only on assets with the specified flags.

@param PackageFlags - Bitmask of package flags.

@return a reference to this
```

<a id="sym-938135"></a>

## CQTestAssetHelper::FAssetFilterBuilder::WithoutPackageFlags

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 131 · prototype

```
UE_API FAssetFilterBuilder & CQTestAssetHelper::FAssetFilterBuilder::WithoutPackageFlags(uint32 PackageFlags)
```

[Разбор связанной реализации](symbols-0938.md#sym-937821)

Комментарий исходника

```
Specifies matching only on assets without the specified flags.

@param PackageFlags - Bitmask of package flags.

@return a reference to this
```

<a id="sym-938136"></a>

## CQTestAssetHelper::FAssetFilterBuilder::Build

Source/Developer/CQTest/Public/Helpers/CQTestAssetFilterBuilder.h, строка 138 · prototype

```
UE_API FARFilter CQTestAssetHelper::FAssetFilterBuilder::Build()
```

[Разбор связанной реализации](symbols-0938.md#sym-937822)

Комментарий исходника

```
Build the FARFilter with the provided data.

@return the generated FARFilterparam OutFilter - Reference to the FARFilter.
```

<a id="sym-938137"></a>

## CQTestAssetHelper::FindAssetPackagePathByName

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 56 · prototype

```
TOptional<FString> CQTestAssetHelper::FindAssetPackagePathByName(const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937827)

Комментарий исходника

```
Looks for the package path of an asset by its name in the AssetRegistry.

@param Name - Name of the asset to find.

@return package path of the asset if found

@note If the asset name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938138"></a>

## CQTestAssetHelper::FindAssetPackagePathByName

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 68 · prototype

```
TOptional<FString> CQTestAssetHelper::FindAssetPackagePathByName(const FARFilter & Filter,const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937828)

Комментарий исходника

```
Looks for the package path of an asset by its name in the AssetRegistry.

@param Filter - AssetRegistry filter.
@param Name - Name of the asset to find.

@return package path of the asset if found

@note If the asset name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938139"></a>

## CQTestAssetHelper::FindAssetsByFilter

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 77 · prototype

```
TArray<FAssetData> CQTestAssetHelper::FindAssetsByFilter(const FARFilter & Filter)
```

[Разбор связанной реализации](symbols-0938.md#sym-937829)

Комментарий исходника

```
Looks for any assets matching the filter in the AssetRegistry.

@param Filter - AssetRegistry filter.

@return array of assets matching the filter
```

<a id="sym-938140"></a>

## CQTestAssetHelper::GetBlueprintClass

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 88 · prototype

```
UClass * CQTestAssetHelper::GetBlueprintClass(const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937830)

Комментарий исходника

```
Looks for a Blueprint class by its name in the AssetRegistry.

@param Name - Name of the Blueprint to find.

@return UClass of the Blueprint if found

@note If the name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938141"></a>

## CQTestAssetHelper::GetBlueprintClass

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 100 · prototype

```
UClass * CQTestAssetHelper::GetBlueprintClass(const FARFilter & Filter,const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937831)

Комментарий исходника

```
Looks for a Blueprint class by its name in the AssetRegistry.

@param Filter - AssetRegistry filter.
@param Name - Name of the Blueprint to find.

@return UClass of the Blueprint if found

@note If the name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938142"></a>

## CQTestAssetHelper::GetBlueprintClasses

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 109 · prototype

```
TArray<UClass * > CQTestAssetHelper::GetBlueprintClasses(const FARFilter & Filter)
```

Комментарий исходника

```
Looks for all Blueprint classes matching the filter in the AssetRegistry.

@param Filter - AssetRegistry filter.

@return array of available UClasses matching the filter
```

<a id="sym-938143"></a>

## CQTestAssetHelper::FindDataBlueprint

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 120 · prototype

```
UObject * CQTestAssetHelper::FindDataBlueprint(const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937832)

Комментарий исходника

```
Looks for a Data Blueprint by its name in the AssetRegistry.

@param Name - Name of the Data Blueprint to find.

@return UObject of the Data Blueprint if found

@note If the name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938144"></a>

## CQTestAssetHelper::FindDataBlueprint

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 132 · prototype

```
UObject * CQTestAssetHelper::FindDataBlueprint(const FARFilter & Filter,const FString & Name)
```

[Разбор связанной реализации](symbols-0938.md#sym-937833)

Комментарий исходника

```
Looks for a Data Blueprint by its name in the AssetRegistry.

@param Filter - AssetRegistry filter.
@param Name - Name of the Data Blueprint to find

@return UObject of the Data Blueprint if found

@note If the name is found in multiple package paths, it's unspecified which one is returned.
```

<a id="sym-938145"></a>

## CQTestAssetHelper::FindDataBlueprints

Source/Developer/CQTest/Public/Helpers/CQTestAssetHelper.h, строка 141 · prototype

```
TArray<UObject * > CQTestAssetHelper::FindDataBlueprints(const FARFilter & Filter)
```

Комментарий исходника

```
Looks for all UObjects matching the filter in the AssetRegistry.

@param Filter - AssetRegistry filter.

@return array of available UObjects matching the filter
```

<a id="sym-938146"></a>

## __anon7261de910111::DEFINE_LOG_CATEGORY_STATIC

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 5 · prototype

```
__anon7261de910111::DEFINE_LOG_CATEGORY_STATIC(LogCqTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-938147"></a>

## __anon7261de910111::TBeforeTestCommand::TBeforeTestCommand

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 10 · function

```
__anon7261de910111::TBeforeTestCommand::TBeforeTestCommand(TBaseTest<AsserterType> & InCurrentTest,TSharedRef<FRunSequence> InSequence)
```

AST · строки 10–13

```
11 Инициализирует — : CurrentTest(InCurrentTest) , Sequence(InSequence)
13 Пустое тело функции.
```

<a id="sym-938148"></a>

## __anon7261de910111::TBeforeTestCommand::Update

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 15 · function

```
bool __anon7261de910111::TBeforeTestCommand::Update()
```

AST · строки 15–32

```
17 Вызывает UE_LOGF(LogCqTest, Log, "Before Test")
19 Если (GEngine != nullptr)
22   Вызывает GEngine->DelayGarbageCollection()
25 Вызывает CurrentTest.Setup()
26 Если (auto LatentActions = CurrentTest.TestCommandBuilder.Build())
28   Вызывает Sequence->Prepend(LatentActions)
31 Возвращает true
```

<a id="sym-938149"></a>

## __anon7261de910111::TRunTestCommand::TRunTestCommand

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 41 · function

```
__anon7261de910111::TRunTestCommand::TRunTestCommand(TBaseTest<AsserterType> & InCurrentTest,const FString & InRequestedTest,const TTestRunner<AsserterType> & InTestRunner,TSharedRef<FRunSequence> InSequence)
```

AST · строки 41–47

```
42 Инициализирует — : CurrentTest(InCurrentTest) , RequestedTest(InRequestedTest) , TestRunner(InTestRunner) , Sequence(InSequence)
46 Пустое тело функции.
```

<a id="sym-938150"></a>

## __anon7261de910111::TRunTestCommand::Update

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 49 · function

```
bool __anon7261de910111::TRunTestCommand::Update()
```

AST · строки 49–66

```
51 Вызывает UE_LOGF(LogCqTest, Log, "RunTest")
53 Если (TestRunner.HasAnyErrors())
55   Вызывает UE_LOGF(LogCqTest, Log, "Skipping Test due to existing errors")
56   Возвращает true
59 Вызывает CurrentTest.RunTest(RequestedTest)
60 Если (auto LatentActions = CurrentTest.TestCommandBuilder.Build())
62   Вызывает Sequence->Prepend(LatentActions)
65 Возвращает true
```

<a id="sym-938151"></a>

## __anon7261de910111::TAfterTestCommand::TAfterTestCommand

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 77 · function

```
__anon7261de910111::TAfterTestCommand::TAfterTestCommand(TBaseTest<AsserterType> & InCurrentTest,TSharedRef<FRunSequence> InSequence)
```

AST · строки 77–80

```
78 Инициализирует — : CurrentTest(InCurrentTest) , Sequence(InSequence)
80 Пустое тело функции.
```

<a id="sym-938152"></a>

## __anon7261de910111::TAfterTestCommand::Update

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 82 · function

```
bool __anon7261de910111::TAfterTestCommand::Update()
```

AST · строки 82–97

```
84 Вызывает UE_LOGF(LogCqTest, Log, "Running After Test")
86 Вызывает CurrentTest.TearDown()
87 Если (auto LatentActions = CurrentTest.TestCommandBuilder.BuildTearDown())
89   Вызывает Sequence->Prepend(LatentActions)
91 Если (auto LatentActions = CurrentTest.TestCommandBuilder.Build())
93   Вызывает Sequence->Prepend(LatentActions)
96 Возвращает true
```

<a id="sym-938153"></a>

## __anon7261de910111::TTearDownRunner::TTearDownRunner

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 106 · function

```
__anon7261de910111::TTearDownRunner::TTearDownRunner(TTestRunner<AsserterType> & TestRunner)
```

AST · строки 106–107

```
107 Инициализирует — : TestRunner(TestRunner)
107 Пустое тело функции.
```

<a id="sym-938154"></a>

## __anon7261de910111::TTearDownRunner::Update

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 109 · function

```
bool __anon7261de910111::TTearDownRunner::Update()
```

AST · строки 109–124

```
111 Вызывает UE_LOGF(LogCqTest, Log, "Tearing Down Test")
113 Вызывает TestRunner.SetSuppressLogWarnings(ECQTestSuppressLogBehavior::Default)
114 Вызывает TestRunner.SetSuppressLogErrors(ECQTestSuppressLogBehavior::Default)
116 Записывает в TestRunner.CurrentTestPtr значение nullptr
117 Если (GEngine != nullptr)
120   Вызывает GEngine->ForceGarbageCollection()
123 Возвращает true
```

<a id="sym-938155"></a>

## TTestRunner::TTestRunner

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 131 · function

```
TTestRunner::TTestRunner(FString InName,int32 InLineNumber,const char * InFileName,FString InTestDir,EAutomationTestFlags InTestFlags,TTestInstanceGenerator<AsserterType> InFactory,FString InTestTags)
```

AST · строки 131–162

```
132 Инициализирует — : FAutomationTestBase(InName, true) , LineNumber(InLineNumber) , FileName(FString(InFileName)) , TestDir(InTestDir) , TestFlags(InTestFlags) , TestInstanceFactory(InFactory) , TestTags(InTestTags)
140 Записывает в bInitializing значение true
141 Если (TestDir.Equals(GenerateTestDirectory))
143   Записывает в TestDir значение TestDirectoryGenerator::Generate(FileName)
145 Иначе
145   Если (TestDir.Contains(TEXT("[GenerateTestDirectory]"), ESearchCase::IgnoreCase))
147     Записывает в TestDir значение TestDir.Replace(TEXT("[GenerateTestDirectory]"), *TestDirectoryGenerator::Generate(FileName), ESearchCase::IgnoreCase)
150 Записывает в CurrentTestPtr значение TestInstanceFactory(*this)
152 Если (CurrentTestPtr->BeforeAllFunc)
154   Записывает в BeforeAllDelegate значение FAutomationTestFramework::Get().GetOnEnteringTestSection(GetBeautifiedTestName()).AddStatic(CurrentTestPtr->BeforeAllFunc)
156 Если (CurrentTestPtr->AfterAllFunc)
158   Записывает в AfterAllDelegate значение FAutomationTestFramework::Get().GetOnLeavingTestSection(GetBeautifiedTestName()).AddStatic(CurrentTestPtr->AfterAllFunc)
161 Записывает в bInitializing значение false
```

<a id="sym-938156"></a>

## TTestRunner::~TTestRunner

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 165 · function

```
TTestRunner::~TTestRunner()
```

AST · строки 165–174

```
166 Если (BeforeAllDelegate.IsValid())
168   Вызывает FAutomationTestFramework::Get().GetOnEnteringTestSection(GetBeautifiedTestName()).Remove(BeforeAllDelegate)
170 Если (AfterAllDelegate.IsValid())
172   Вызывает FAutomationTestFramework::Get().GetOnLeavingTestSection(GetBeautifiedTestName()).Remove(AfterAllDelegate)
```

<a id="sym-938157"></a>

## TTestRunner::RunTest

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 177 · function

```
bool TTestRunner::RunTest(const FString & RequestedTest)
```

AST · строки 177–209

```
179 Если (RequestedTest.Len() == 0)
181   Возвращает false
184 Записывает в CurrentTestPtr значение TestInstanceFactory(*this)
185 Вызывает check(CurrentTestPtr != nullptr)
186 Объявляет — auto& CurrentTest = *CurrentTestPtr;
188 Объявляет — TSharedRef<FRunSequence> CommandSequence = MakeShareable<FRunSequence>(new FRunSequence());
189 Объявляет — auto Before = MakeShared<TBeforeTestCommand<AsserterType>>(CurrentTest, CommandSequence);
190 Объявляет — auto Run = MakeShared<TRunTestCommand<AsserterType>>(CurrentTest, RequestedTest, *this, CommandSequence);
191 Объявляет — auto After = MakeShared<TAfterTestCommand<AsserterType>>(CurrentTest, CommandSequence);
192 Объявляет — auto TearDown = MakeShared<TTearDownRunner<AsserterType>>(*this);
194 Объявляет — auto RemainingSteps = TArray<TSharedPtr<IAutomationLatentCommand>>{ Before, Run, After, TearDown };
196 Цикл с условием — while (!RemainingSteps.IsEmpty())
198   Вызывает RemainingSteps[0]->Update()
199   Вызывает RemainingSteps.RemoveAt(0)
200   Если (CurrentTestPtr != nullptr && !CommandSequence->IsEmpty())
202     Вызывает CommandSequence->AppendAll(RemainingSteps)
203     Вызывает FAutomationTestFramework::Get().EnqueueLatentCommand(CommandSequence)
204     Возвращает true
208 Возвращает true
```

<a id="sym-938158"></a>

## TTestRunner::GetBeautifiedTestName

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 212 · function

```
FString TTestRunner::GetBeautifiedTestName() const
```

AST · строки 212–215

```
214 Возвращает FString::Printf(TEXT("%s.%s"), *TestDir, *TestName)
```

<a id="sym-938159"></a>

## TTestRunner::GetRequiredDeviceNum

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 218 · function

```
uint32 TTestRunner::GetRequiredDeviceNum() const
```

AST · строки 218–221

```
220 Возвращает 1
```

<a id="sym-938160"></a>

## TTestRunner::GetTestFlags

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 224 · function

```
EAutomationTestFlags TTestRunner::GetTestFlags() const
```

AST · строки 224–227

```
226 Возвращает TestFlags
```

<a id="sym-938161"></a>

## TTestRunner::GetTestSourceFileName

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 230 · function

```
FString TTestRunner::GetTestSourceFileName() const
```

AST · строки 230–233

```
232 Возвращает FileName
```

<a id="sym-938162"></a>

## TTestRunner::GetTestSourceFileLine

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 236 · function

```
int32 TTestRunner::GetTestSourceFileLine() const
```

AST · строки 236–239

```
238 Возвращает LineNumber
```

<a id="sym-938163"></a>

## TTestRunner::GetTestSourceFileLine

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 242 · function

```
int32 TTestRunner::GetTestSourceFileLine(const FString & Name) const
```

AST · строки 242–255

```
244 Объявляет — FString TestParam(Name);
245 Объявляет — int32 Pos = Name.Find(TEXT(" "));
246 Если (Pos != INDEX_NONE)
248   Записывает в TestParam значение Name.RightChop(Pos + 1)
250 Если (TestNames.Contains(TestParam))
252   Возвращает TestLineNumbers[TestParam]
254 Возвращает GetTestSourceFileLine()
```

<a id="sym-938164"></a>

## TTestRunner::SuppressLogWarnings

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 258 · function

```
bool TTestRunner::SuppressLogWarnings()
```

AST · строки 258–265

```
260 Если (SuppressLogWarningsBehavior == ECQTestSuppressLogBehavior::Default)
262   Возвращает bSuppressLogWarnings
264 Возвращает SuppressLogWarningsBehavior == ECQTestSuppressLogBehavior::True
```

<a id="sym-938165"></a>

## TTestRunner::SuppressLogErrors

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 268 · function

```
bool TTestRunner::SuppressLogErrors()
```

AST · строки 268–275

```
270 Если (SuppressLogErrorsBehavior == ECQTestSuppressLogBehavior::Default)
272   Возвращает bSuppressLogErrors
274 Возвращает SuppressLogErrorsBehavior == ECQTestSuppressLogBehavior::True
```

<a id="sym-938166"></a>

## TTestRunner::SetSuppressLogWarnings

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 278 · function

```
void TTestRunner::SetSuppressLogWarnings(ECQTestSuppressLogBehavior Behavior)
```

Выполняет присваивание SuppressLogWarningsBehavior из Behavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 278–281

```
280 Записывает в SuppressLogWarningsBehavior значение Behavior
```

<a id="sym-938167"></a>

## TTestRunner::SetSuppressLogErrors

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 284 · function

```
void TTestRunner::SetSuppressLogErrors(ECQTestSuppressLogBehavior Behavior)
```

Выполняет присваивание SuppressLogErrorsBehavior из Behavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 284–287

```
286 Записывает в SuppressLogErrorsBehavior значение Behavior
```

<a id="sym-938168"></a>

## TTestRunner::GetTests

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 290 · function

```
void TTestRunner::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 290–297

```
292 Перебор — for (const auto& testName : TestNames)
294   Вызывает OutBeautifiedNames.Add(testName)
295   Вызывает OutTestCommands.Add(testName)
```

<a id="sym-938169"></a>

## TTest::RunTest

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 302 · function

```
void TTest::RunTest(const FString & TestName)
```

AST с фрагментами · строки 302–308

```
304 Объявляет — auto TestMethod = Methods[TestName];
305 Объявляет — Derived& Self = static_cast<Derived&>(*this);
307 Вызывает (Self.*(TestMethod))()
```

<a id="sym-938170"></a>

## TBaseTest::TBaseTest

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 311 · function

```
TBaseTest::TBaseTest(FAutomationTestBase & TestRunner,bool bInitializing)
```

AST · строки 311–317

```
312 Инициализирует — : bInitializing(bInitializing) , TestRunner(TestRunner) , Assert(AsserterType{ TestRunner }) , TestCommandBuilder(FTestCommandBuilder{ TestRunner })
316 Пустое тело функции.
```

<a id="sym-938171"></a>

## TBaseTest::AddCommand

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 320 · function

```
void TBaseTest::AddCommand(IAutomationLatentCommand * Cmd)
```

AST · строки 320–323

```
322 Вызывает TestCommandBuilder.CommandQueue.Add(MakeShareable<IAutomationLatentCommand>(Cmd))
```

<a id="sym-938172"></a>

## TBaseTest::AddCommand

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 326 · function

```
void TBaseTest::AddCommand(TSharedPtr<IAutomationLatentCommand> Cmd)
```

Передаёт управление TestCommandBuilder.CommandQueue.Add с аргументами Cmd. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает TestCommandBuilder.CommandQueue.Add(Cmd)
```

<a id="sym-938173"></a>

## TBaseTest::AddError

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 332 · function

```
void TBaseTest::AddError(const FString & InError) const
```

Передаёт управление TestRunner.AddError с аргументами InError, 0. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает TestRunner.AddError(InError, 0)
```

<a id="sym-938174"></a>

## TBaseTest::AddErrorIfFalse

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 338 · function

```
bool TBaseTest::AddErrorIfFalse(bool bCondition,const FString & InError) const
```

Возвращает результат TestRunner.AddErrorIfFalse с аргументами bCondition, InError, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает TestRunner.AddErrorIfFalse(bCondition, InError, 0)
```

<a id="sym-938175"></a>

## TBaseTest::AddWarning

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 344 · function

```
void TBaseTest::AddWarning(const FString & InWarning) const
```

Передаёт управление TestRunner.AddWarning с аргументами InWarning, 0. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает TestRunner.AddWarning(InWarning, 0)
```

<a id="sym-938176"></a>

## TBaseTest::AddInfo

Source/Developer/CQTest/Public/Impl/CQTest.inl, строка 350 · function

```
void TBaseTest::AddInfo(const FString & InLogItem) const
```

Передаёт управление TestRunner.AddInfo с аргументами InLogItem, 0, false. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает TestRunner.AddInfo(InLogItem, 0, false)
```

<a id="sym-938177"></a>

## FPIENetworkComponent::ThenServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 7 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenServer(TFunction<void (NetworkDataType &)> Action)
```

Возвращает результат ThenServer с аргументами nullptr, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 7–10

```
9 Возвращает ThenServer(nullptr, Action)
```

<a id="sym-938178"></a>

## FPIENetworkComponent::ThenServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 13 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenServer(const TCHAR * Description,TFunction<void (NetworkDataType &)> Action)
```

Границы Ctags · строки 13–17

```
15 Вызывает CommandBuilder->Do(Description, [this, Action] { Action(static_cast<NetworkDataType&>(*ServerState)); })
16 Возвращает *this
```

<a id="sym-938179"></a>

## FPIENetworkComponent::ThenServer::__anon11120b980102

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 15 · function

```
FPIENetworkComponent::ThenServer::__anon11120b980102
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this, Action]
15 Вызывает Action(static_cast<NetworkDataType&>(*ServerState))
```

<a id="sym-938180"></a>

## FPIENetworkComponent::ThenClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 20 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenClients(TFunction<void (NetworkDataType &)> Action)
```

Возвращает результат ThenClients с аргументами nullptr, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–23

```
22 Возвращает ThenClients(nullptr, Action)
```

<a id="sym-938181"></a>

## FPIENetworkComponent::ThenClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 26 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenClients(const TCHAR * Description,TFunction<void (NetworkDataType &)> Action)
```

Границы Ctags · строки 26–37

```
29 Вызывает CommandBuilder->Do(Description, [this, Action]() { for (int32 Index = 0; Index < ClientStates.Num(); Index++) { Action(static_cast<NetworkDataType&>(*ClientStates[Index])); } })
36 Возвращает *this
```

<a id="sym-938182"></a>

## FPIENetworkComponent::ThenClients::__anon11120b980202

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 29 · function

```
FPIENetworkComponent::ThenClients::__anon11120b980202()
```

Лямбда AST · строки 29–34

```
29 Захват лямбды — [this, Action]
30 Цикл — for (int32 Index = 0; Index < ClientStates.Num(); Index++)
32   Вызывает Action(static_cast<NetworkDataType&>(*ClientStates[Index]))
```

<a id="sym-938183"></a>

## FPIENetworkComponent::ThenClient

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 40 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenClient(int32 ClientIndex,TFunction<void (NetworkDataType &)> Action)
```

Возвращает результат ThenClient с аргументами nullptr, ClientIndex, Action. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 40–43

```
42 Возвращает ThenClient(nullptr, ClientIndex, Action)
```

<a id="sym-938184"></a>

## FPIENetworkComponent::ThenClient

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 46 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenClient(const TCHAR * Description,int32 ClientIndex,TFunction<void (NetworkDataType &)> Action)
```

Границы Ctags · строки 46–59

```
49 Вызывает CommandBuilder->Do(Description, [this, Action, ClientIndex]() { if (!ClientStates.IsValidIndex(ClientIndex)) { TestRunner->AddError(FString::Printf(TEXT("Invalid client index specified. Requested Index: %d MaxIndex: %d"), ClientIndex, ClientStates.Num() - 1)); return; } Action(static_cast<NetworkDataType&>(*ClientStates[ClientIndex])); })
58 Возвращает *this
```

<a id="sym-938185"></a>

## FPIENetworkComponent::ThenClient::__anon11120b980302

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 49 · function

```
FPIENetworkComponent::ThenClient::__anon11120b980302()
```

Лямбда AST · строки 49–56

```
49 Захват лямбды — [this, Action, ClientIndex]
50 Если (!ClientStates.IsValidIndex(ClientIndex))
52   Вызывает TestRunner->AddError(FString::Printf(TEXT("Invalid client index specified. Requested Index: %d MaxIndex: %d"), ClientIndex, ClientStates.Num() - 1))
53   Завершает вызов без значения
55 Вызывает Action(static_cast<NetworkDataType&>(*ClientStates[ClientIndex]))
```

<a id="sym-938186"></a>

## FPIENetworkComponent::UntilServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 62 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilServer(TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Возвращает результат UntilServer с аргументами nullptr, Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает UntilServer(nullptr, Query, Timeout)
```

<a id="sym-938187"></a>

## FPIENetworkComponent::UntilServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 68 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilServer(const TCHAR * Description,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 68–76

```
70 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
71 Вызывает CommandBuilder->Until(Description, [this, Query]() { return Query(static_cast<NetworkDataType&>(*ServerState)); }, TimeoutValue)
75 Возвращает *this
```

<a id="sym-938188"></a>

## FPIENetworkComponent::UntilServer::__anon11120b980402

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 71 · function

```
FPIENetworkComponent::UntilServer::__anon11120b980402()
```

Лямбда AST · строки 71–73

```
71 Захват лямбды — [this, Query]
72 Возвращает Query(static_cast<NetworkDataType&>(*ServerState))
```

<a id="sym-938189"></a>

## FPIENetworkComponent::UntilClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 79 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilClients(TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Возвращает результат UntilClients с аргументами nullptr, Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 79–82

```
81 Возвращает UntilClients(nullptr, Query, Timeout)
```

<a id="sym-938190"></a>

## FPIENetworkComponent::UntilClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 85 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilClients(const TCHAR * Description,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 85–118

```
88 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
89 Объявляет — TArray<bool> ClientsFinishedTask{};
90 Вызывает CommandBuilder->Until(Description, [this, Query, ClientsFinishedTask]() mutable { // Array with be initially empty and will need to be resized to match our current client count // It is safe to assume that no clients will join in the middle of this action so the resize will occur only once if (ClientsFinishedTask.Num() < ClientStates.Num()) { ClientsFinishedTask.SetNumZeroed(ClientStates.Num()); } bool bIsAllDone = true; for (int32 Index = 0; Index < ClientStates.Num(); Index++) { if (!ClientsFinishedTask[Index]) { if (Query(static_cast<NetworkDataType&>(*ClientStates[Index]))) { ClientsFinishedTask[Index] = true; } else { bIsAllDone = false; } } } return bIsAllDone; }, TimeoutValue)
117 Возвращает *this
```

<a id="sym-938191"></a>

## FPIENetworkComponent::UntilClients::__anon11120b980502

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 90 · function

```
FPIENetworkComponent::UntilClients::__anon11120b980502()
```

Лямбда AST · строки 90–115

```
90 Захват лямбды — [this, Query, ClientsFinishedTask]
93 Если (ClientsFinishedTask.Num() < ClientStates.Num())
95   Вызывает ClientsFinishedTask.SetNumZeroed(ClientStates.Num())
98 Объявляет — bool bIsAllDone = true;
99 Цикл — for (int32 Index = 0; Index < ClientStates.Num(); Index++)
101   Если (!ClientsFinishedTask[Index])
103     Если (Query(static_cast<NetworkDataType&>(*ClientStates[Index])))
105       Записывает в ClientsFinishedTask[Index] значение true
107     Иначе
109       Записывает в bIsAllDone значение false
114 Возвращает bIsAllDone
```

<a id="sym-938192"></a>

## FPIENetworkComponent::UntilClient

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 121 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilClient(int32 ClientIndex,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Возвращает результат UntilClient с аргументами nullptr, ClientIndex, Query, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–124

```
123 Возвращает UntilClient(nullptr, ClientIndex, Query, Timeout)
```

<a id="sym-938193"></a>

## FPIENetworkComponent::UntilClient

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 127 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::UntilClient(const TCHAR * Description,int32 ClientIndex,TFunction<bool (NetworkDataType &)> Query,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 127–140

```
129 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
130 Вызывает CommandBuilder->Until(Description, [this, Query, ClientIndex]() { if (!ClientStates.IsValidIndex(ClientIndex)) { TestRunner->AddError(FString::Printf(TEXT("Invalid client index specified. Requested Index: %d MaxIndex: %d"), ClientIndex, ClientStates.Num() - 1)); return true; } return Query(static_cast<NetworkDataType&>(*ClientStates[ClientIndex])); }, TimeoutValue)
139 Возвращает *this
```

<a id="sym-938194"></a>

## FPIENetworkComponent::UntilClient::__anon11120b980602

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 130 · function

```
FPIENetworkComponent::UntilClient::__anon11120b980602()
```

Лямбда AST · строки 130–137

```
130 Захват лямбды — [this, Query, ClientIndex]
131 Если (!ClientStates.IsValidIndex(ClientIndex))
133   Вызывает TestRunner->AddError(FString::Printf(TEXT("Invalid client index specified. Requested Index: %d MaxIndex: %d"), ClientIndex, ClientStates.Num() - 1))
134   Возвращает true
136 Возвращает Query(static_cast<NetworkDataType&>(*ClientStates[ClientIndex]))
```

<a id="sym-938195"></a>

## FPIENetworkComponent::ThenClientJoins

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 143 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::ThenClientJoins(TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 143–162

```
145 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
146 Вызывает Do(TEXT("Update Server State"), [this]() { int32 NextClientIndex = ServerState->ClientCount++; ClientStates.Add(MakeUnique<NetworkDataType>(NetworkDataType{})); ClientStates.Last()->ClientIndex = NextClientIndex; ServerState->ClientConnections.SetNum(ServerState->ClientCount); GEditor->RequestLateJoin(); }) .Until(TEXT("Setting Worlds"), [this]() { return SetWorlds(); }, TimeoutValue) .Then(TEXT("Setup Packet Settings"), [this]() { SetPacketSettings(); }) .Then(TEXT("Connect Clients to Server"), [this]() { ConnectClientsToServer(); })
157 Вызывает UntilClient(TEXT("Replicate to new Client"), ServerState->ClientCount, [this](NetworkDataType& State) { return ReplicateToClients(State); }, TimeoutValue)
161 Возвращает *this
```

<a id="sym-938196"></a>

## FPIENetworkComponent::ThenClientJoins::__anon11120b980702

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 146 · function

```
FPIENetworkComponent::ThenClientJoins::__anon11120b980702()
```

Лямбда AST · строки 146–152

```
146 Захват лямбды — [this]
147 Объявляет — int32 NextClientIndex = ServerState->ClientCount++;
148 Вызывает ClientStates.Add(MakeUnique<NetworkDataType>(NetworkDataType{}))
149 Записывает в ClientStates.Last()->ClientIndex значение NextClientIndex
150 Вызывает ServerState->ClientConnections.SetNum(ServerState->ClientCount)
151 Вызывает GEditor->RequestLateJoin()
```

<a id="sym-938197"></a>

## FPIENetworkComponent::ThenClientJoins::__anon11120b980802

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 153 · function

```
FPIENetworkComponent::ThenClientJoins::__anon11120b980802()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [this]
153 Возвращает SetWorlds()
```

<a id="sym-938198"></a>

## FPIENetworkComponent::ThenClientJoins::__anon11120b980902

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 154 · function

```
FPIENetworkComponent::ThenClientJoins::__anon11120b980902()
```

Лямбда AST · строки 154–154

```
154 Захват лямбды — [this]
154 Вызывает SetPacketSettings()
```

<a id="sym-938199"></a>

## FPIENetworkComponent::ThenClientJoins::__anon11120b980a02

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 155 · function

```
FPIENetworkComponent::ThenClientJoins::__anon11120b980a02()
```

Лямбда AST · строки 155–155

```
155 Захват лямбды — [this]
155 Вызывает ConnectClientsToServer()
```

<a id="sym-938200"></a>

## FPIENetworkComponent::ThenClientJoins::__anon11120b980b02

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 157 · function

```
FPIENetworkComponent::ThenClientJoins::__anon11120b980b02(NetworkDataType& State)
```

Лямбда AST · строки 157–159

```
157 Захват лямбды — [this]
158 Возвращает ReplicateToClients(State)
```

<a id="sym-938201"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 166 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::SpawnAndReplicate(TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 166–169

```
168 Возвращает SpawnAndReplicate<ActorToSpawn, ResultStorage>({}, {}, Timeout)
```

<a id="sym-938202"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 173 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::SpawnAndReplicate(const FActorSpawnParameters & SpawnParameters,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 173–175

```
174 Возвращает SpawnAndReplicate<ActorToSpawn, ResultStorage>(SpawnParameters, {}, Timeout)
```

<a id="sym-938203"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 179 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::SpawnAndReplicate(TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 179–181

```
180 Возвращает SpawnAndReplicate<ActorToSpawn, ResultStorage>({}, BeforeReplicate, Timeout)
```

<a id="sym-938204"></a>

## FPIENetworkComponent::SpawnAndReplicate

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 185 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::SpawnAndReplicate(const FActorSpawnParameters & SpawnParameters,TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 185–192

```
187 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
188 Вызывает SpawnOnServer<ActorToSpawn, ResultStorage>(SpawnParameters, BeforeReplicate, TimeoutValue)
189 Вызывает UntilClients([this](NetworkDataType& ClientState) { return ReplicateToClients(ClientState); }, TimeoutValue)
191 Возвращает *this
```

<a id="sym-938205"></a>

## FPIENetworkComponent::SpawnAndReplicate::__anon11120b980c02

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 189 · function

```
FPIENetworkComponent::SpawnAndReplicate::__anon11120b980c02(NetworkDataType& ClientState)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this]
189 Возвращает ReplicateToClients(ClientState)
```

<a id="sym-938206"></a>

## FPIENetworkComponent::SpawnOnServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 196 · function

```
FPIENetworkComponent<NetworkDataType> & FPIENetworkComponent::SpawnOnServer(const FActorSpawnParameters & SpawnParameters,TFunction<void (ActorToSpawn &)> BeforeReplicate,TOptional<FTimespan> Timeout)
```

Границы Ctags · строки 196–251

```
197 Операция — static_assert(std::is_convertible_v<ActorToSpawn*, AActor*>, "ActorToSpawn must derive from AActor");
198 Операция — static_assert(std::is_default_constructible<NetworkDataType>::value, "NetworkDataType must have a default constructor accessible");
200 Объявляет — FTimespan TimeoutValue = MakeTimeout(Timeout);
205 Объявляет — TSharedPtr<ActorToSpawn*> ServerActor = MakeShareable(new ActorToSpawn * (nullptr));
207 Вызывает ThenServer(TEXT("Spawning Actor On Server"), [ServerActor, SpawnParameters, BeforeReplicate](NetworkDataType& State) { *ServerActor = State.World->template SpawnActor<ActorToSpawn>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnParameters); if(BeforeReplicate) { BeforeReplicate(**ServerActor); } if (ResultStorage != nullptr) { State.*ResultStorage = *ServerActor; } }) .UntilServer(TEXT("Waiting for Net ID"), [this, ServerActor](NetworkDataType& State) { UE::Net::FNetIDVariant NetIDVariant; if (State.World->GetNetDriver()->IsUsingIrisReplication()) { UReplicationSystem* ReplicationSystem = State.World->GetNetDriver()->GetReplicationSystem(); UObjectReplicationBridge* ReplicationBridge = Cast<UObjectReplicationBridge>(ReplicationSystem->GetReplicationBridge()); checkf(IsValid(ReplicationBridge), TEXT("Unable to create a ReplicationBridge.")); NetIDVariant = UE::Net::FNetIDVariant(ReplicationBridge->GetReplicatedRefHandle(*ServerActor)); } else { NetIDVariant = UE::Net::FNetIDVariant(State.World->GetNetDriver()->GetNetGuidCache()->GetNetGUID(*ServerActor)); } if (!NetIDVariant.IsValid()) { return false; } // Calculate the pointer offset to the storage location on NetworkDataType // Do this by allocating a temporary NetworkDataType object and then calculate // the address of the storage location as an int64 // This allows ReplicateToClients to not need the ActorToSpawn or ResultStorage template parameters // which in turn allows ThenClientJoins to use ReplicateToClients NetworkDataType TempDataType {}; int64 StorageOffset = reinterpret_cast<int64>(&(TempDataType.*ResultStorage)) - reinterpret_cast<int64>(&TempDataType); SpawnedActors.Add(NetIDVariant, StorageOffset); State.LocallySpawnedActors.Add(NetIDVariant); return true; }, TimeoutValue)
250 Возвращает *this
```

<a id="sym-938207"></a>

## FPIENetworkComponent::SpawnOnServer::__anon11120b980d02

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 207 · function

```
FPIENetworkComponent::SpawnOnServer::__anon11120b980d02(NetworkDataType& State)
```

Лямбда AST · строки 207–217

```
207 Захват лямбды — [ServerActor, SpawnParameters, BeforeReplicate]
208 Записывает в *ServerActor значение State.World->template SpawnActor<ActorToSpawn>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnParameters)
209 Если (BeforeReplicate)
211   Вызывает BeforeReplicate(**ServerActor)
213 Если (ResultStorage != nullptr)
215   Записывает в State.*ResultStorage значение *ServerActor
```

<a id="sym-938208"></a>

## FPIENetworkComponent::SpawnOnServer::__anon11120b980e02

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 218 · function

```
FPIENetworkComponent::SpawnOnServer::__anon11120b980e02(NetworkDataType& State)
```

Лямбда AST · строки 218–248

```
218 Захват лямбды — [this, ServerActor]
219 Объявляет — UE::Net::FNetIDVariant NetIDVariant;
220 Если (State.World->GetNetDriver()->IsUsingIrisReplication())
222   Объявляет — UReplicationSystem* ReplicationSystem = State.World->GetNetDriver()->GetReplicationSystem();
223   Объявляет — UObjectReplicationBridge* ReplicationBridge = Cast<UObjectReplicationBridge>(ReplicationSystem->GetReplicationBridge());
224   Вызывает checkf(IsValid(ReplicationBridge), TEXT("Unable to create a ReplicationBridge."))
225   Записывает в NetIDVariant значение UE::Net::FNetIDVariant(ReplicationBridge->GetReplicatedRefHandle(*ServerActor))
227 Иначе
229   Записывает в NetIDVariant значение UE::Net::FNetIDVariant(State.World->GetNetDriver()->GetNetGuidCache()->GetNetGUID(*ServerActor))
232 Если (!NetIDVariant.IsValid())
234   Возвращает false
242 Объявляет — NetworkDataType TempDataType {};
243 Объявляет — int64 StorageOffset = reinterpret_cast<int64>(&(TempDataType.*ResultStorage)) - reinterpret_cast<int64>(&TempDataType);
245 Вызывает SpawnedActors.Add(NetIDVariant, StorageOffset)
246 Вызывает State.LocallySpawnedActors.Add(NetIDVariant)
247 Возвращает true
```

<a id="sym-938209"></a>

## FPIENetworkComponent::ReplicateToClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 254 · function

```
bool FPIENetworkComponent::ReplicateToClients(NetworkDataType & ClientState)
```

AST · строки 254–288

```
256 Перебор — for(const auto& [NetIDVariant, StorageOffset] : SpawnedActors)
258   Если (ClientState.LocallySpawnedActors.Contains(NetIDVariant))
260     Переходит к следующей итерации — continue;
263   Объявляет — AActor* ClientActor = nullptr;
264   Если (ClientState.World->GetNetDriver()->IsUsingIrisReplication())
266     Объявляет — UReplicationSystem* ReplicationSystem = ClientState.World->GetNetDriver()->GetReplicationSystem();
267     Объявляет — UObjectReplicationBridge* ReplicationBridge = Cast<UObjectReplicationBridge>(ReplicationSystem->GetReplicationBridge());
268     Вызывает checkf(IsValid(ReplicationBridge), TEXT("Unable to create a ReplicationBridge."))
269     Записывает в ClientActor значение Cast<AActor>(ReplicationBridge->GetReplicatedObject(NetIDVariant.GetVariant().template Get<UE::Net::FNetRefHandle>()))
271   Иначе
273     Записывает в ClientActor значение Cast<AActor>(ClientState.World->GetNetDriver()->GetNetGuidCache()->GetObjectFromNetGUID(NetIDVariant.GetVariant().template Get<FNetworkGUID>(), true))
276   Если (ClientActor != nullptr)
281     Объявляет — AActor** Storage = reinterpret_cast<AActor**>(reinterpret_cast<char*>(&ClientState) + StorageOffset);
282     Записывает в *Storage значение ClientActor
283     Вызывает ClientState.LocallySpawnedActors.Add(NetIDVariant)
287 Возвращает ClientState.LocallySpawnedActors.Num() == SpawnedActors.Num()
```

<a id="sym-938210"></a>

## FNetworkComponentBuilder::FNetworkComponentBuilder

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 294 · function

```
FNetworkComponentBuilder::FNetworkComponentBuilder()
```

AST · строки 294–297

```
296 Операция — static_assert(std::is_convertible_v<NetworkDataType*, FBasePIENetworkComponentState*>, "NetworkDataType must derive from FBaseNetworkComponentState");
```

<a id="sym-938211"></a>

## FNetworkComponentBuilder::WithClients

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 300 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::WithClients(int32 InClientCount)
```

Границы Ctags · строки 300–305

```
302 Вызывает checkf(InClientCount > 0, TEXT("Client count must be greater than 0.  Server only tests should simply use a Spawner"))
303 Записывает в ClientCount значение InClientCount
304 Возвращает *this
```

<a id="sym-938212"></a>

## FNetworkComponentBuilder::WithPacketSimulationSettings

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 308 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::WithPacketSimulationSettings(FPacketSimulationSettings * InPacketSimulationSettings)
```

Границы Ctags · строки 308–312

```
310 Записывает в PacketSimulationSettings значение InPacketSimulationSettings
311 Возвращает *this
```

<a id="sym-938213"></a>

## FNetworkComponentBuilder::AsDedicatedServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 315 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::AsDedicatedServer()
```

Границы Ctags · строки 315–319

```
317 Записывает в bIsDedicatedServer значение true
318 Возвращает *this
```

<a id="sym-938214"></a>

## FNetworkComponentBuilder::AsListenServer

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 322 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::AsListenServer()
```

Границы Ctags · строки 322–326

```
324 Записывает в bIsDedicatedServer значение false
325 Возвращает *this
```

<a id="sym-938215"></a>

## FNetworkComponentBuilder::WithGameMode

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 329 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::WithGameMode(TSubclassOf<AGameModeBase> InGameMode)
```

Границы Ctags · строки 329–333

```
331 Записывает в GameMode значение InGameMode
332 Возвращает *this
```

<a id="sym-938216"></a>

## FNetworkComponentBuilder::WithGameInstanceClass

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 336 · function

```
FNetworkComponentBuilder<NetworkDataType> & FNetworkComponentBuilder::WithGameInstanceClass(FSoftClassPath InGameInstanceClass)
```

Границы Ctags · строки 336–340

```
338 Записывает в GameInstanceClass значение InGameInstanceClass
339 Возвращает *this
```

<a id="sym-938217"></a>

## FNetworkComponentBuilder::Build

Source/Developer/CQTest/Public/Impl/PIENetworkComponent.inl, строка 343 · function

```
void FNetworkComponentBuilder::Build(FPIENetworkComponent<NetworkDataType> & OutNetwork)
```

AST · строки 343–361

```
345 Объявляет — NetworkDataType DefaultState{};
346 Записывает в DefaultState.ClientCount значение ClientCount
347 Записывает в DefaultState.bIsDedicatedServer значение bIsDedicatedServer
349 Записывает в OutNetwork.ServerState значение MakeUnique<NetworkDataType>(DefaultState)
350 Вызывает OutNetwork.ServerState->ClientConnections.SetNum(ClientCount)
352 Цикл — for (int32 ClientIndex = 0; ClientIndex < ClientCount; ClientIndex++)
354   Вызывает OutNetwork.ClientStates.Add(MakeUnique<NetworkDataType>(DefaultState))
355   Записывает в OutNetwork.ClientStates.Last()->ClientIndex значение ClientIndex
358 Записывает в OutNetwork.PacketSimulationSettings значение PacketSimulationSettings
359 Записывает в OutNetwork.GameMode значение GameMode
360 Записывает в OutNetwork.StateRestorer значение FPIENetworkTestStateRestorer{GameInstanceClass, GameMode}
```

<a id="sym-938218"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogObjectBuilder,Log,Log)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-938219"></a>

## TObjectBuilder::TObjectBuilder

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 20 · function

```
TObjectBuilder::TObjectBuilder(UObject * InOwner=static_cast<UObject * > (GetTransientPackage ()))
```

AST · строки 20–26

```
21 Инициализирует — : Object(NewObject<TUObject>(InOwner))
23 Операция — static_assert(std::is_base_of<UObject, TUObject>::value, "Template param must be a UObject type");
24 Операция — static_assert(!std::is_base_of<AActor, TUObject>::value, "Template param must not be an Actor type, supply a FSpawnHelper to the constructor for Actor configuration");
25 Вызывает check(Object)
```

<a id="sym-938220"></a>

## TObjectBuilder::TObjectBuilder

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 28 · function

```
TObjectBuilder::TObjectBuilder(FSpawnHelper & Spawner,UClass * Clazz=nullptr)
```

AST · строки 28–37

```
29 Инициализирует — : Object(nullptr)
31 Операция — static_assert(std::is_base_of<AActor, TUObject>::value, "Template param must be an Actor type, use the default constructor for non-actor UObjects");
33 Объявляет — FActorSpawnParameters DeferredConstructionParams;
34 Записывает в DeferredConstructionParams.bDeferConstruction значение true
36 Записывает в Object значение &Spawner.SpawnActor<TUObject>(DeferredConstructionParams, Clazz)
```

<a id="sym-938221"></a>

## TObjectBuilder::SetParam

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 40 · function

```
TObjectBuilder<TUObject> & TObjectBuilder::SetParam(const FName & InPropertyName,T InValue)
```

Границы Ctags · строки 40–104

```
42 Операция — using Raw = std::decay_t<T>;
44 Если (!Object)
46   Вызывает UE_LOGF(LogObjectBuilder, Error, "Tried to SetParam on property %ls after Spawning. ObjectBuilder can only be used to paramaterise pre-spawn", *InPropertyName.ToString())
47   Возвращает *this
50 Объявляет — auto TrySet = [&](auto Property) { if (!Property) { UE_LOGF(LogObjectBuilder, Error, "Failed to find %ls property %ls on object %ls, check type and Property name are correct", *GetTypeName<Raw>(), *InPropertyName.ToString(), *Object->GetName()); return; } if (!IsCompatibleWith<Raw>(*Property)) { UE_LOGF(LogObjectBuilder, Error, "Type mismatch: Tried to set %ls property %ls on object %ls to a %ls", *Property->GetCPPType(nullptr, 0), *InPropertyName.ToString(), *Object->GetName(), *GetTypeName<Raw>()); return; } if (auto TypeMatched = Property->template ContainerPtrToValuePtr<Raw>(Object)) { *TypeMatched = InValue; } else { UE_LOGF(LogObjectBuilder, Error, "Container type mismatch: Could not cast from %ls to %ls", *Property->GetCPPType(nullptr, 0), *GetTypeName<Raw>()); } };
72 Если (TIsArray<Raw>::Value)
74   Вызывает TrySet(FindFProperty<FArrayProperty>(Object->GetClass(), InPropertyName))
76 Иначе
76   Если (TIsTMap_V<Raw>)
78     Вызывает TrySet(FindFProperty<FMapProperty>(Object->GetClass(), InPropertyName))
80   Иначе
80     Если (TIsTSet_V<Raw>)
82       Вызывает TrySet(FindFProperty<FSetProperty>(Object->GetClass(), InPropertyName))
84     Иначе
86       Если (auto Property = FindFProperty<FProperty>(Object->GetClass(), InPropertyName))
88         Если (this->template IsCompatibleWith<Raw>(*Property))
90           Вызывает Property->SetValue_InContainer(Object, &InValue)
92         Иначе
94           Вызывает UE_LOGF(LogObjectBuilder, Error, "Type mismatch: Tried to set %ls property %ls on object %ls to a %ls", *Property->GetCPPType(nullptr, 0), *InPropertyName.ToString(), *Object->GetName(), *this->template GetTypeName<Raw>())
97       Иначе
99         Вызывает UE_LOGF(LogObjectBuilder, Error, "Failed to find %ls property %ls on object %ls, check type and Property name are correct", *GetTypeName<Raw>(), *InPropertyName.ToString(), *Object->GetName())
103 Возвращает *this
```

<a id="sym-938222"></a>

## TObjectBuilder::SetParam::__anon2808305f0102

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 50 · function

```
TObjectBuilder::SetParam::__anon2808305f0102(auto Property)
```

Лямбда AST · строки 50–70

```
50 Захват лямбды — [&]
51 Если (!Property)
53   Вызывает UE_LOGF(LogObjectBuilder, Error, "Failed to find %ls property %ls on object %ls, check type and Property name are correct", *GetTypeName<Raw>(), *InPropertyName.ToString(), *Object->GetName())
54   Завершает вызов без значения
56 Если (!IsCompatibleWith<Raw>(*Property))
58   Вызывает UE_LOGF(LogObjectBuilder, Error, "Type mismatch: Tried to set %ls property %ls on object %ls to a %ls", *Property->GetCPPType(nullptr, 0), *InPropertyName.ToString(), *Object->GetName(), *GetTypeName<Raw>())
59   Завершает вызов без значения
62 Если (auto TypeMatched = Property->template ContainerPtrToValuePtr<Raw>(Object))
64   Записывает в *TypeMatched значение InValue
66 Иначе
68   Вызывает UE_LOGF(LogObjectBuilder, Error, "Container type mismatch: Could not cast from %ls to %ls", *Property->GetCPPType(nullptr, 0), *GetTypeName<Raw>())
```

<a id="sym-938223"></a>

## TObjectBuilder::Spawn

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 107 · function

```
T & TObjectBuilder::Spawn(FTransform InTransform=FTransform::Identity)
```

Границы Ctags · строки 107–124

```
109 Если (!Object)
111   Вызывает UE_LOGF(LogObjectBuilder, Error, "Tried to spawn from builder multiple times.  Builder can only spawn a single object")
112   Объявляет — auto* DefaultObject = NewObject<T>();
113   Возвращает *DefaultObject
116 Если (std::is_base_of_v<AActor, T>)
118   Вызывает Object->FinishSpawning(InTransform)
121 Объявляет — auto& ObjectRef = *Object;
122 Записывает в Object значение nullptr
123 Возвращает ObjectRef
```

<a id="sym-938224"></a>

## TObjectBuilder::AddComponentTo

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 127 · function

```
TObjectBuilder<TUObject> & TObjectBuilder::AddComponentTo(TComponent * InComponentToAdd=nullptr)
```

Границы Ctags · строки 127–150

```
129 Операция — static_assert(std::is_base_of_v<AActor, T>, "Can only add components to AActors");
130 Операция — static_assert(std::is_base_of<UActorComponent, TComponent>::value, "Template param must be a UActorComponent type");
131 Если (!Object)
133   Вызывает UE_LOGF(LogObjectBuilder, Error, "Tried to AddComponentTo actor after Spawning. ObjectBuilder can only be used to paramaterise pre-spawn")
134   Возвращает *this
137 Объявляет — TComponent* Component = InComponentToAdd;
138 Если (Component)
140   Вызывает Component->Rename(nullptr, Object)
142 Иначе
144   Записывает в Component значение NewObject<TComponent>(Object)
145   Вызывает check(Component)
148 Вызывает Component->RegisterComponent()
149 Возвращает *this
```

<a id="sym-938225"></a>

## TObjectBuilder::AddChildActorComponentTo

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 153 · function

```
TObjectBuilder<TUObject> & TObjectBuilder::AddChildActorComponentTo()
```

Границы Ctags · строки 153–167

```
155 Операция — static_assert(std::is_base_of_v<AActor, T>, "Can only add components to AActors");
156 Операция — static_assert(std::is_base_of<AActor, TChildActorType>::value, "Template param must be an Actor type");
157 Если (!Object)
159   Вызывает UE_LOGF(LogObjectBuilder, Error, "Tried to AddChildActorComponentTo actor after Spawning. ObjectBuilder can only be used to paramaterise pre-spawn")
160   Возвращает *this
163 Объявляет — auto* Component = NewObject<UChildActorComponent>(Object);
164 Вызывает Component->SetChildActorClass(TChildActorType::StaticClass())
165 Вызывает Component->RegisterComponent()
166 Возвращает *this
```

<a id="sym-938226"></a>

## TObjectBuilder::IsCompatibleWith

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 173 · function

```
bool TObjectBuilder::IsCompatibleWith(const FProperty & Prop) const
```

AST · строки 173–252

```
175 Операция — using Raw = std::decay_t<T>;
176 Если (std::is_pointer_v<T> && std::is_base_of_v<UObject, std::remove_pointer_t<Raw>>)
178   Если (auto AsProperty = CastField<FObjectProperty>(&Prop))
180     Возвращает std::remove_pointer_t<Raw>::StaticClass()->IsChildOf(AsProperty->PropertyClass)
183 Иначе
183   Если (TIsTObjectPtr<Raw>::Value)
185     Если (auto AsProperty = CastField<FObjectProperty>(&Prop))
187       Возвращает Raw::ElementType::StaticClass()->IsChildOf(AsProperty->PropertyClass)
190   Иначе
190     Если (TIsTArray<Raw>::Value)
192       Если (auto AsProperty = CastField<FArrayProperty>(&Prop))
194         Возвращает IsCompatibleWith<typename Raw::ElementType>(*AsProperty->Inner)
197     Иначе
197       Если (TIsTSet_V<Raw>)
199         Если (auto AsProperty = CastField<FSetProperty>(&Prop))
201           Возвращает IsCompatibleWith<typename Raw::ElementType>(*AsProperty->ElementProp)
204       Иначе
204         Если (TIsTMap_V<Raw>)
206           Если (auto AsProperty = CastField<FMapProperty>(&Prop))
208             Операция — using Key = typename Raw::KeyInitType;
209             Операция — using Value = typename Raw::ValueInitType;
210             Возвращает IsCompatibleWith<Key>(*AsProperty->KeyProp) && IsCompatibleWith<Value>(*AsProperty->ValueProp)
213         Иначе
213           Если (TIsEnum<Raw>::Value)
215             Если (auto AsProperty = CastField<FEnumProperty>(&Prop))
217               Возвращает AsProperty->GetUnderlyingProperty()->GetSize() == sizeof(T)
220           Иначе
220             Если (std::is_base_of_v<UObject, Raw>)
222               Если (auto AsProperty = CastField<FObjectProperty>(&Prop))
224                 Возвращает Raw::StaticClass()->IsChildOf(AsProperty->PropertyClass)
227             Иначе
227               Если (std::is_same_v<FVector, Raw>)
229                 Если (auto AsProperty = CastField<FStructProperty>(&Prop))
231                   Возвращает AsProperty->Struct->GetFName() == NAME_Vector
234               Иначе
234                 Если (std::is_same_v<FStructProperty, typename TPropType<Raw>::Value>)
236                   Если (auto AsProperty = CastField<FStructProperty>(&Prop))
238                     Возвращает AsProperty->Struct->GetName() == Raw::StaticStruct()->GetName()
241                 Иначе
243                   Операция — using PropType = typename TPropType<Raw>::Value;
245                   Если (auto AsProperty = CastField<PropType>(&Prop))
247                     Возвращает PropType::StaticClass()->IsChildOf(AsProperty->GetClass())
251 Возвращает false
```

<a id="sym-938227"></a>

## TObjectBuilder::GetTypeName

Source/Developer/CQTest/Public/ObjectBuilder.h, строка 255 · function

```
FString TObjectBuilder::GetTypeName() const
```

AST · строки 255–303

```
257 Операция — using Raw = std::decay_t<T>;
258 Если (std::is_pointer_v<Raw> && std::is_base_of_v<UObject, std::remove_pointer_t<Raw>>)
260   Возвращает FString::Printf(TEXT("%s*"), *std::remove_pointer_t<Raw>::StaticClass()->GetName())
262 Иначе
262   Если (TIsTObjectPtr<Raw>::Value)
264     Операция — using PtrType = typename Raw::ElementType;
265     Возвращает FString::Printf(TEXT("TObjectPtr<%s>"), *GetTypeName<PtrType>())
267   Иначе
267     Если (TIsTArray<Raw>::Value)
269       Операция — using ElementType = typename Raw::ElementType;
270       Возвращает FString::Printf(TEXT("TArray<%s>"), *GetTypeName<ElementType>())
272     Иначе
272       Если (TIsTSet<Raw>::Value)
274         Операция — using ElementType = typename Raw::ElementType;
275         Возвращает FString::Printf(TEXT("TSet<%s>"), *GetTypeName<ElementType>())
277       Иначе
277         Если (TIsTMap<Raw>::Value)
279           Операция — using Key = typename Raw::KeyInitType;
280           Операция — using Value = typename Raw::ValueInitType;
281           Возвращает FString::Printf(TEXT("TMap<%s, %s>"), *GetTypeName<Key>(), *GetTypeName<Value>())
283         Иначе
283           Если (TIsEnum<Raw>::Value)
285             Возвращает TEXT("EnumProperty")
287           Иначе
287             Если (std::is_same_v<FVector, Raw>)
289               Возвращает TEXT("FVector")
291             Иначе
291               Если (std::is_base_of_v<UObject, Raw>)
293                 Возвращает FString::Printf(TEXT("%s"), *Raw::StaticClass()->GetName())
295               Иначе
295                 Если (std::is_same_v<FStructProperty, typename TPropType<Raw>::Value>)
297                   Возвращает Raw::StaticStruct()->GetName()
299                 Иначе
301                   Возвращает TNameOf<Raw>::GetName()
```

<a id="sym-938228"></a>

## UTestGameInstance::InitializeForTest

Source/Developer/CQTest/Public/TestGameInstance.h, строка 17 · prototype

```
UE_API void UTestGameInstance::InitializeForTest(UWorld & InWorld)
```

[Разбор связанной реализации](symbols-0938.md#sym-937837)

<a id="sym-938229"></a>

## CsvUtils::CsvUtils::Private::ENUM_CLASS_FLAGS

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 53 · prototype

```
CsvUtils::CsvUtils::Private::ENUM_CLASS_FLAGS(ECsvBinFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-938230"></a>

## CsvUtils::CsvUtils::Private::LineIsMetadata

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 69 · function

```
bool CsvUtils::CsvUtils::Private::LineIsMetadata(FStringView Line)
```

AST · строки 69–76

```
71 Если (Line.TrimStartAndEnd().StartsWith(TEXT('[')))
73   Возвращает true
75 Возвращает false
```

<a id="sym-938231"></a>

## CsvUtils::CsvUtils::Private::SerializeMetadataText

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 83 · function

```
void CsvUtils::CsvUtils::Private::SerializeMetadataText(const FString & Line,TMap<FString,FString> & OutMetadata)
```

AST · строки 83–121

```
86 Объявляет — bool bIsKey = false;
87 Объявляет — FString CurrentKey;
90 Объявляет — const TCHAR* LinePtr = *Line;
91 Объявляет — FString Token;
92 Цикл с условием — while (FParse::Token(LinePtr, Token, false, ','))
95   Если (!bIsKey && Token.StartsWith(TEXT("[")) && Token.EndsWith(TEXT("]")))
98     Записывает в CurrentKey значение MoveTemp(Token)
99     Вызывает CurrentKey.MidInline(1, CurrentKey.Len() - 2)
100     Вызывает CurrentKey.ToLowerInline()
101     Записывает в bIsKey значение true
102     Переходит к следующей итерации — continue;
106   Если (bIsKey)
109     Если (FString* ExistingValue = OutMetadata.Find(CurrentKey))
111       Обновляет *ExistingValue операцией += с TEXT(",") + Token
113     Иначе
115       Вызывает OutMetadata.Add(MoveTemp(CurrentKey), MoveTemp(Token))
118     Записывает в bIsKey значение false
```

<a id="sym-938232"></a>

## CsvUtils::CsvUtils::Private::SerializeText

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 130 · function

```
bool CsvUtils::CsvUtils::Private::SerializeText(TConstArrayView<FString> Lines,FCsvProfilerCapture & OutCapture,TArray<FText> * OutErrors=nullptr)
```

AST · строки 130–266

```
132 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText)
134 Если (Lines.IsEmpty())
136   Возвращает false
140 Объявляет — const FString* HeaderRow = &Lines[0];
143 Вызывает Lines.RightChopInline(1)
145 Объявляет — TMap<FString, FString> Metadata;
146 Если (LineIsMetadata(Lines.Last()))
148   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Metadata)
151   Вызывает SerializeMetadataText(Lines.Last(), Metadata)
154   Вызывает Lines.LeftChopInline(1)
158   Объявляет — const FString* HasHeaderRowAtEndValue = Metadata.Find("hasheaderrowatend");
159   Если (HasHeaderRowAtEndValue && *HasHeaderRowAtEndValue == "1")
162     Записывает в HeaderRow значение &Lines[Lines.Num() - 1]
165     Вызывает Lines.LeftChopInline(1)
170 Объявляет — const int32 NumSamples = Lines.Num();
172 Объявляет — TArray<FString> SampleNames;
173 Объявляет — TArray<TArray<float>> SampleData;
175 Объявляет — int32 EventsHeadingIndex = INDEX_NONE;
179 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Headers)
180 Объявляет — TArray<FString> Headings;
181 Вызывает HeaderRow->ParseIntoArray(Headings, TEXT(","), false)
182 Вызывает SampleNames.SetNum(Headings.Num())
183 Вызывает SampleData.SetNum(Headings.Num())
184 Цикл — for (TArray<FString>::TIterator Iter(Headings); Iter; ++Iter)
186   Объявляет — const int32 ColumnIndex = Iter.GetIndex();
187   Если (FStringView(*Iter).Equals(TEXTVIEW("events"), ESearchCase::IgnoreCase))
189     Записывает в EventsHeadingIndex значение ColumnIndex
191   Иначе
193     Записывает в SampleNames[ColumnIndex] значение MoveTemp(*Iter)
194     Вызывает SampleData[ColumnIndex].SetNum(NumSamples)
199 Объявляет — TArray<FString> EventStrings;
200 Вызывает EventStrings.SetNum(NumSamples)
204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Samples)
205 Вызывает ParallelFor(NumSamples, [&](int32 Index) { TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Samples::Work); // Split the metadata line into segments at commas const TCHAR* LinePtr = *Lines[Index]; FString Token; int32 ColumnIndex = 0; while (FParse::Token(LinePtr, Token, false, TEXT(','))) { if (LIKELY(ColumnIndex != EventsHeadingIndex)) { LexFromString(SampleData[ColumnIndex][Index], Token); } else { EventStrings[Index] = MoveTemp(Token); } ++ColumnIndex; } })
229 Объявляет — TArray<FCsvProfilerEvent> Events;
230 Если (EventsHeadingIndex != INDEX_NONE)
232   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Events)
233   Цикл — for (TArray<FString>::TConstIterator Iter(EventStrings); Iter; ++Iter)
235     Если (Iter->IsEmpty())
237       Переходит к следующей итерации — continue;
240     Вызывает ParseTokens( *Iter, TEXT(';'), [&](FStringView EventToken) { Events.Add({ .Name = FString(EventToken), .Frame = Iter.GetIndex() }); }, UE::String::EParseTokensOptions::IgnoreCase | UE::String::EParseTokensOptions::SkipEmpty)
248   Вызывает SampleNames.RemoveAt(EventsHeadingIndex, EAllowShrinking::No)
249   Вызывает SampleData.RemoveAt(EventsHeadingIndex, EAllowShrinking::No)
254 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Finalize)
255 Вызывает OutCapture.Samples.Reserve(SampleNames.Num())
256 Цикл — for (int32 SeriesIndex = 0; SeriesIndex < SampleNames.Num(); ++SeriesIndex)
258   Объявляет — FCsvProfilerSample& Sample = OutCapture.Samples.Add(SampleNames[SeriesIndex]);
259   Записывает в Sample.Name значение SampleNames[SeriesIndex]
260   Записывает в Sample.Values значение MoveTemp(SampleData[SeriesIndex])
262 Записывает в OutCapture.Events значение MoveTemp(Events)
263 Записывает в OutCapture.Metadata значение MoveTemp(Metadata)
265 Возвращает true
```

<a id="sym-938233"></a>

## CsvUtils::CsvUtils::Private::SerializeText::__anonb9e7a9c10102

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 206 · function

```
CsvUtils::CsvUtils::Private::SerializeText::__anonb9e7a9c10102(int32 Index)
```

Лямбда AST · строки 206–225

```
205 Захват лямбды — [&]
207 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeText::Samples::Work)
209 Объявляет — const TCHAR* LinePtr = *Lines[Index];
210 Объявляет — FString Token;
211 Объявляет — int32 ColumnIndex = 0;
212 Цикл с условием — while (FParse::Token(LinePtr, Token, false, TEXT(',')))
214   Если (LIKELY(ColumnIndex != EventsHeadingIndex))
216     Вызывает LexFromString(SampleData[ColumnIndex][Index], Token)
218   Иначе
220     Записывает в EventStrings[Index] значение MoveTemp(Token)
223   Операция — ++ColumnIndex
```

<a id="sym-938234"></a>

## CsvUtils::CsvUtils::Private::SerializeText::__anonb9e7a9c10202

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 243 · function

```
CsvUtils::CsvUtils::Private::SerializeText::__anonb9e7a9c10202(FStringView EventToken)
```

Лямбда AST · строки 243–243

```
242 Захват лямбды — [&]
243 Вызывает Events.Add({ .Name = FString(EventToken), .Frame = Iter.GetIndex() })
```

<a id="sym-938235"></a>

## CsvUtils::CsvUtils::Private::Decode7bit

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 273 · function

```
uint64 CsvUtils::CsvUtils::Private::Decode7bit(FArchive & Ar)
```

AST · строки 273–287

```
275 Объявляет — uint64 Value = 0;
276 Объявляет — uint64 ByteIndex = 0;
277 Объявляет — bool HasMoreBytes;
278 Тело цикла — do
280   Объявляет — uint8 ByteValue;
281   Вызывает Ar.Serialize(&ByteValue, 1)
282   Записывает в HasMoreBytes значение ByteValue & 0x80
283   Обновляет Value операцией |= с uint64(ByteValue & 0x7f) << (ByteIndex * 7)
284   Операция — ++ByteIndex
278 Условие продолжения — (HasMoreBytes)
286 Возвращает Value
```

<a id="sym-938236"></a>

## CsvUtils::CsvUtils::Private::SerializeCsString

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 296 · function

```
void CsvUtils::CsvUtils::Private::SerializeCsString(FArchive & Ar,TStringBuilderBase<CharType> & Builder)
```

AST · строки 296–315

```
299 Объявляет — uint32 StringLength = Decode7bit(Ar);
301 Если (TIsCharEncodingCompatibleWith_V<UTF8CHAR, CharType>)
303   Объявляет — const int32 Offset = Builder.AddUninitialized(StringLength);
304   Вызывает Ar.Serialize(Builder.GetData() + Offset, StringLength)
306 Иначе
308   Объявляет — TArray<UTF8CHAR, TInlineAllocator<128>> Buffer;
309   Вызывает Buffer.SetNumUninitialized(StringLength)
310   Вызывает Ar.Serialize(Buffer.GetData(), StringLength)
311   Объявляет — const int32 ConvertedLength = FPlatformString::ConvertedLength<CharType>(Buffer.GetData(), StringLength);
312   Объявляет — const int32 Offset = Builder.AddUninitialized(ConvertedLength);
313   Вызывает FPlatformString::Convert(Builder.GetData() + Offset, ConvertedLength, Buffer.GetData(), Buffer.Num())
```

<a id="sym-938237"></a>

## CsvUtils::CsvUtils::Private::SerializeCsString

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 324 · function

```
void CsvUtils::CsvUtils::Private::SerializeCsString(FArchive & Ar,TString<CharType> & OutString)
```

AST · строки 324–346

```
327 Объявляет — uint32 StringLength = Decode7bit(Ar);
329 Объявляет — TArray<CharType, typename TString<CharType>::AllocatorType>& Data = OutString.GetCharArray();
330 Если (TIsCharEncodingCompatibleWith_V<UTF8CHAR, CharType>)
332   Вызывает Data.SetNumUninitialized(StringLength + 1)
333   Вызывает Ar.Serialize(Data.GetData(), StringLength)
334   Записывает в Data[StringLength] значение CHARTEXT(CharType, '\0')
336 Иначе
338   Объявляет — TArray<UTF8CHAR, TInlineAllocator<128>> Buffer;
339   Вызывает Buffer.SetNumUninitialized(StringLength)
340   Вызывает Ar.Serialize(Buffer.GetData(), Buffer.Num())
341   Объявляет — const int32 ConvertedLength = FPlatformString::ConvertedLength<CharType>(Buffer.GetData(), Buffer.Num());
342   Вызывает Data.SetNumUninitialized(ConvertedLength + 1)
343   Вызывает FPlatformString::Convert(Data.GetData(), ConvertedLength, Buffer.GetData(), Buffer.Num())
344   Записывает в Data[ConvertedLength] значение CHARTEXT(CharType, '\0')
```

<a id="sym-938238"></a>

## CsvUtils::CsvUtils::Private::SerializeCsString

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 355 · function

```
TString<CharType> CsvUtils::CsvUtils::Private::SerializeCsString(FArchive & Ar)
```

AST · строки 355–360

```
357 Объявляет — TString<CharType> String;
358 Вызывает SerializeCsString<CharType>(Ar, String)
359 Возвращает String
```

<a id="sym-938239"></a>

## CsvUtils::CsvUtils::Private::SerializeMetadataBin

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 367 · function

```
void CsvUtils::CsvUtils::Private::SerializeMetadataBin(FArchive & Ar,TMap<FString,FString> & OutMetadata)
```

AST · строки 367–379

```
369 Объявляет — int32 NumValues;
370 Операция — Ar << NumValues
372 Вызывает OutMetadata.Reserve(NumValues)
373 Цикл — for (int32 Index = 0; Index < NumValues; Index++)
375   Объявляет — FString Key = SerializeCsString<TCHAR>(Ar);
376   Объявляет — FString Value = SerializeCsString<TCHAR>(Ar);
377   Вызывает OutMetadata.Add(MoveTemp(Key), MoveTemp(Value))
```

<a id="sym-938240"></a>

## CsvUtils::CsvUtils::Private::SerializeBin

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 388 · function

```
bool CsvUtils::CsvUtils::Private::SerializeBin(FArchive & Ar,FCsvProfilerCapture & OutCapture,TArray<FText> * OutErrors=nullptr)
```

AST · строки 388–557

```
390 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Private::SerializeBin)
394 Объявляет — TUtf8StringBuilder<256> Builder;
395 Вызывает SerializeCsString(Ar, Builder)
396 Объявляет — const FUtf8StringView CsvBinMagic(UTF8TEXTVIEW("CSVBIN"));
397 Если (Builder != CsvBinMagic)
399   Если (OutErrors)
401     Вызывает OutErrors->Add(IncorrectFormatText)
403   Возвращает false
407 Объявляет — ECsvBinVersion Version;
408 Операция — Ar << Version
409 Если (Version < ECsvBinVersion::InitialRelease)
411   Если (OutErrors)
413     Вызывает OutErrors->Add(UnsupportedVersionText)
415   Возвращает false
419 Объявляет — ECsvBinFlags Flags = ECsvBinFlags::None;
420 Объявляет — bool bCompressed = false;
421 Если (Version >= ECsvBinVersion::CompressionSupportAndFlags)
423   Операция — Ar << Flags
425   Объявляет — ECsvBinCompressionLevel CompressionLevel;
426   Операция — Ar << CompressionLevel
427   Записывает в bCompressed значение CompressionLevel != ECsvBinCompressionLevel::None
429   Если (bCompressed)
431     Объявляет — CsvBinCompressionType CompressionType;
432     Операция — Ar << CompressionType
433     Если (CompressionType != CsvBinCompressionType::MsDeflate)
435       Если (OutErrors)
437         Вызывает OutErrors->Add(UnsupportedCompressionTypeText)
439       Возвращает false
442   Иначе
444     Если (OutErrors)
446       Вызывает OutErrors->Add(UncompressedFormatSupportText)
448     Возвращает false
451 Иначе
453   Объявляет — bool bHasMetadata = false;
454   Операция — Ar << bHasMetadata
455   Если (bHasMetadata)
457     Вызывает EnumAddFlags(Flags, ECsvBinFlags::HasMetadata)
461 Объявляет — TMap<FString, FString> Metadata;
462 Если (EnumHasAnyFlags(Flags, ECsvBinFlags::HasMetadata))
464   Вызывает SerializeMetadataBin(Ar, Metadata)
468 Объявляет — int32 EventCount, ValueCount, SampleCount;
469 Операция — Ar << EventCount << ValueCount << SampleCount
472 Объявляет — TMap<FString, FCsvProfilerSample> Samples;
473 Вызывает Samples.Reserve(SampleCount)
474 Цикл — for (int32 Index = 0; Index < SampleCount; Index++)
476   Вызывает Samples.Add(SerializeCsString<TCHAR>(Ar))
480 Цикл — for (int32 Index = 0; Index < SampleCount; Index++)
482   Объявляет — FString SampleName = SerializeCsString<TCHAR>(Ar);
484   Объявляет — FCsvProfilerSample* FoundSample = Samples.Find(SampleName);
485   Если (!FoundSample)
487     Если (OutErrors)
489       Вызывает OutErrors->Add( FText::FormatNamed(SampleDataNotFoundText, FString(SampleNameKey), FText::FromString(SampleName)))
492     Возвращает false
495   Объявляет — FCsvProfilerSample& Sample = *FoundSample;
497   Записывает в Sample.Name значение MoveTemp(SampleName)
498   Операция — Ar << Sample.Average
499   Операция — Ar << Sample.Total
501   Объявляет — int32 StatSizeBytes;
502   Операция — Ar << StatSizeBytes
504   Если (bCompressed)
506     Объявляет — int32 CompressedBufferLength;
507     Операция — Ar << CompressedBufferLength
509     Объявляет — TArray<uint8> CompressedBuffer;
510     Вызывает CompressedBuffer.SetNumUninitialized(CompressedBufferLength)
511     Вызывает Ar.Serialize(CompressedBuffer.GetData(), CompressedBufferLength)
513     Объявляет — int32 UncompressedBufferLength = sizeof(float) * ValueCount;
514     Объявляет — TArray<float> UncompressedValuesBuffer;
515     Вызывает UncompressedValuesBuffer.SetNumUninitialized(ValueCount)
520     Объявляет — constexpr int32 WindowSizeRawDeflate = -15;
521     Если (!FCompression::UncompressMemory( /* FormatName = */ NAME_Zlib, /* UncompressedBuffer = */ UncompressedValuesBuffer.GetData(), /* UncompressedSize = */ UncompressedBufferLength, /* CompressedBuffer = */ CompressedBuffer.GetData(), /* CompressedSize = */ CompressedBufferLength, /* Flags = */ COMPRESS_NoFlags, /* CompressionData = */ WindowSizeRawDeflate))
530       Возвращает false
533     Записывает в Sample.Values значение MoveTemp(UncompressedValuesBuffer)
535   Иначе
537     Вызывает unimplemented()
542 Объявляет — TArray<FCsvProfilerEvent> Events;
543 Вызывает Events.Reserve(SampleCount)
544 Цикл — for (int i = 0; i < EventCount; i++)
546   Объявляет — int32 Frame;
547   Операция — Ar << Frame
548   Объявляет — FString Name = SerializeCsString<TCHAR>(Ar);
549   Вызывает Events.Add({.Name = MoveTemp(Name), .Frame = Frame})
553 Записывает в OutCapture.Samples значение MoveTemp(Samples)
554 Записывает в OutCapture.Events значение MoveTemp(Events)
555 Записывает в OutCapture.Metadata значение MoveTemp(Metadata)
556 Возвращает true
```

<a id="sym-938241"></a>

## CsvUtils::ReadFromCsv

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 561 · function

```
bool CsvUtils::ReadFromCsv(FCsvProfilerCapture & OutCapture,const TCHAR * FilePath,TArray<FText> * OutErrors)
```

AST · строки 561–574

```
563 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadFromCsv)
564 Объявляет — FScopedSlowTask SlowTask(1, LOCTEXT("ReadFromCsv", "Reading CSV data"));
565 Вызывает SlowTask.MakeDialog()
566 Вызывает SlowTask.EnterProgressFrame()
567 Записывает в OutCapture значение FCsvProfilerCapture{}
568 Объявляет — TArray<FString> Lines;
569 Если (FFileHelper::LoadFileToStringArray(Lines, FilePath))
571   Возвращает CsvUtils::Private::SerializeText(Lines, OutCapture, OutErrors)
573 Возвращает false
```

<a id="sym-938242"></a>

## CsvUtils::ReadFromCsvBin

Source/Developer/CSVUtils/Private/CSVProfilerUtils.cpp, строка 576 · function

```
bool CsvUtils::ReadFromCsvBin(FCsvProfilerCapture & OutCapture,const TCHAR * FilePath,TArray<FText> * OutErrors)
```

AST · строки 576–588

```
578 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ReadFromCsvBin)
579 Объявляет — FScopedSlowTask SlowTask(1, LOCTEXT("ReadFromCsvBin", "Reading CSV data"));
580 Вызывает SlowTask.MakeDialog()
581 Вызывает SlowTask.EnterProgressFrame()
582 Записывает в OutCapture значение FCsvProfilerCapture{}
583 Если (TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(FilePath)); Archive.IsValid())
585   Возвращает CsvUtils::Private::SerializeBin(*Archive, OutCapture, OutErrors)
587 Возвращает false
```

<a id="sym-938243"></a>

## CsvUtils::ReadFromCsv

Source/Developer/CSVUtils/Public/CSVProfilerUtils.h, строка 39 · prototype

```
bool CsvUtils::ReadFromCsv(FCsvProfilerCapture & OutCapture,const TCHAR * FilePath,TArray<FText> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938241)

Комментарий исходника

```
Reads a csv profiler capture from the parameter file path into the parameter container.
@param OutCapture The destination capture container.
@param FilePath The source file path.
@param OutErrors Optional output array to hold any reported errors.
@return True if the capture was successfully read.
```

<a id="sym-938244"></a>

## CsvUtils::ReadFromCsvBin

Source/Developer/CSVUtils/Public/CSVProfilerUtils.h, строка 48 · prototype

```
bool CsvUtils::ReadFromCsvBin(FCsvProfilerCapture & OutCapture,const TCHAR * FilePath,TArray<FText> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938242)

Комментарий исходника

```
Reads a binary csv profiler capture from the parameter file path into the parameter container.
@param OutCapture The destination capture container.
@param FilePath The source file path.
@param OutErrors Optional output array to hold any reported errors.
@return True if the capture was successfully read.
```

<a id="sym-938245"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Private/ChaosTestErrorLogSuppressor.cpp, строка 8 · function

```
Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor()
```

AST · строки 8–13

```
9 Инициализирует — : OldWarn(GWarn)
11 Записывает в GWarn значение this
12 Вызывает GLog->AddOutputDevice(this)
```

<a id="sym-938246"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::~FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Private/ChaosTestErrorLogSuppressor.cpp, строка 15 · function

```
Chaos::LowLevelTest::FErrorLogSuppressor::~FErrorLogSuppressor()
```

AST · строки 15–19

```
17 Вызывает GLog->RemoveOutputDevice(this)
18 Записывает в GWarn значение OldWarn
```

<a id="sym-938247"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::ExpectError

Source/Developer/ChaosTestHarness/Private/ChaosTestErrorLogSuppressor.cpp, строка 21 · function

```
FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::ExpectError(FStringView InPattern)
```

Границы Ctags · строки 21–25

```
23 Вызывает ErrorPatterns.Emplace(InPattern)
24 Возвращает *this
```

<a id="sym-938248"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::ExpectWarning

Source/Developer/ChaosTestHarness/Private/ChaosTestErrorLogSuppressor.cpp, строка 27 · function

```
FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::ExpectWarning(FStringView InPattern)
```

Границы Ctags · строки 27–31

```
29 Вызывает WarningPatterns.Emplace(InPattern)
30 Возвращает *this
```

<a id="sym-938249"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::Serialize

Source/Developer/ChaosTestHarness/Private/ChaosTestErrorLogSuppressor.cpp, строка 33 · function

```
void Chaos::LowLevelTest::FErrorLogSuppressor::Serialize(const TCHAR * InData,ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

AST · строки 33–63

```
35 Если (InVerbosity == ELogVerbosity::Error)
37   Объявляет — FStringView Message(InData);
38   Перебор — for (const FString& Pattern : ErrorPatterns)
41     Если (Message.Contains(Pattern))
43       Завершает вызов без значения
47 Иначе
47   Если (InVerbosity == ELogVerbosity::Warning)
49     Объявляет — FStringView Message(InData);
50     Перебор — for (const FString& Pattern : WarningPatterns)
52       Если (Message.Contains(Pattern))
54         Завершает вызов без значения
59 Если (OldWarn)
61   Вызывает OldWarn->Serialize(InData, InVerbosity, InCategory)
```

<a id="sym-938250"></a>

## Chaos::LowLevelTest::FChaosTestScene::FChaosTestScene

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 16 · function

```
Chaos::LowLevelTest::FChaosTestScene::FChaosTestScene()
```

AST · строки 16–21

```
17 Инициализирует — : NumTicks(0)
19 Вызывает CreateScene()
20 Вызывает CreateSolver()
```

<a id="sym-938251"></a>

## Chaos::LowLevelTest::FChaosTestScene::~FChaosTestScene

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 23 · function

```
Chaos::LowLevelTest::FChaosTestScene::~FChaosTestScene()
```

AST · строки 23–27

```
25 Вызывает DestroySolver()
26 Вызывает DestroyScene()
```

<a id="sym-938252"></a>

## Chaos::LowLevelTest::FChaosTestScene::GetSolver

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 29 · function

```
Chaos::FPBDRigidsSolver * Chaos::LowLevelTest::FChaosTestScene::GetSolver()
```

AST · строки 29–32

```
31 Возвращает Solver
```

<a id="sym-938253"></a>

## Chaos::LowLevelTest::FChaosTestScene::TickSolver

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 34 · function

```
void Chaos::LowLevelTest::FChaosTestScene::TickSolver(float Dt)
```

AST · строки 34–40

```
36 Вызывает Solver->AdvanceAndDispatch_External(Dt)
37 Вызывает Solver->UpdateGameThreadStructures()
38 Вызывает Solver->SyncEvents_GameThread()
39 Операция — ++NumTicks
```

<a id="sym-938254"></a>

## Chaos::LowLevelTest::FChaosTestScene::TickSolverToSleep

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 42 · function

```
bool Chaos::LowLevelTest::FChaosTestScene::TickSolverToSleep(float Dt,int32 MaxTicks)
```

AST · строки 42–50

```
44 Цикл — for (int32 SleepTickIndex = 0; (SleepTickIndex < MaxTicks) && !IsSceneSleeping(); ++SleepTickIndex)
46   Вызывает TickSolver(Dt)
49 Возвращает IsSceneSleeping()
```

<a id="sym-938255"></a>

## Chaos::LowLevelTest::FChaosTestScene::IsSceneSleeping

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 52 · function

```
bool Chaos::LowLevelTest::FChaosTestScene::IsSceneSleeping() const
```

AST · строки 52–65

```
54 Объявляет — using namespace Chaos;
56 Перебор — for (Chaos::FSingleParticlePhysicsProxy* Proxy : Proxies)
58   Если (Proxy->GetGameThreadAPI().ObjectState() == EObjectStateType::Dynamic)
60     Возвращает false
64 Возвращает true
```

<a id="sym-938256"></a>

## Chaos::LowLevelTest::FChaosTestScene::GetNumTicks

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 67 · function

```
int Chaos::LowLevelTest::FChaosTestScene::GetNumTicks() const
```

AST · строки 67–70

```
69 Возвращает NumTicks
```

<a id="sym-938257"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicSphere

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 72 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicSphere(const TCHAR * InName,const FTransform3d & InTransform,const double & InRadius)
```

AST · строки 72–81

```
74 Объявляет — using namespace Chaos;
76 Объявляет — FSingleParticlePhysicsProxy* Proxy = CreateDynamicSphere(InName, InTransform, InRadius);
78 Вызывает Solver->RegisterObject(Proxy)
80 Возвращает Proxy
```

<a id="sym-938258"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicBox

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 83 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

AST · строки 83–92

```
85 Объявляет — using namespace Chaos;
87 Объявляет — FSingleParticlePhysicsProxy* Proxy = CreateDynamicBox(InName, InTransform, InHalfExtents);
89 Вызывает Solver->RegisterObject(Proxy)
91 Возвращает Proxy
```

<a id="sym-938259"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicProxy

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 94 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

AST · строки 94–103

```
96 Объявляет — using namespace Chaos;
98 Объявляет — FSingleParticlePhysicsProxy* Proxy = CreateDynamicProxy(InName, InTransform, InGeometry);
100 Вызывает Solver->RegisterObject(Proxy)
102 Возвращает Proxy
```

<a id="sym-938260"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddKinematicBox

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 105 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddKinematicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

AST · строки 105–115

```
107 Объявляет — using namespace Chaos;
109 Объявляет — FSingleParticlePhysicsProxy* Proxy = CreateDynamicBox(InName, InTransform, InHalfExtents);
110 Вызывает Proxy->GetGameThreadAPI().SetObjectState(EObjectStateType::Kinematic)
112 Вызывает Solver->RegisterObject(Proxy)
114 Возвращает Proxy
```

<a id="sym-938261"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddKinematicProxy

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 117 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddKinematicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

AST · строки 117–127

```
119 Объявляет — using namespace Chaos;
121 Объявляет — FSingleParticlePhysicsProxy* Proxy = CreateDynamicProxy(InName, InTransform, InGeometry);
122 Вызывает Proxy->GetGameThreadAPI().SetObjectState(EObjectStateType::Kinematic)
124 Вызывает Solver->RegisterObject(Proxy)
126 Возвращает Proxy
```

<a id="sym-938262"></a>

## Chaos::LowLevelTest::FChaosTestScene::SetGravity

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 129 · function

```
void Chaos::LowLevelTest::FChaosTestScene::SetGravity(const FVector3d & InG)
```

AST · строки 129–132

```
131 Вызывает Solver->GetEvolution()->GetGravityForces().SetAcceleration(InG, 0)
```

<a id="sym-938263"></a>

## Chaos::LowLevelTest::FChaosTestScene::SetCollisionCallback

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 135 · function

```
void Chaos::LowLevelTest::FChaosTestScene::SetCollisionCallback(const TFunction<void (const Chaos::FCollisionEventData &)> & InCollisionCallback)
```

Выполняет присваивание CollisionCallback из InCollisionCallback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в CollisionCallback значение InCollisionCallback
```

<a id="sym-938264"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateScene

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 140 · function

```
void Chaos::LowLevelTest::FChaosTestScene::CreateScene()
```

AST · строки 140–144

```
142 Объявляет — float AsyncDt = -1.0f;
143 Записывает в Scene значение new FChaosScene(nullptr, AsyncDt)
```

<a id="sym-938265"></a>

## Chaos::LowLevelTest::FChaosTestScene::DestroyScene

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 146 · function

```
void Chaos::LowLevelTest::FChaosTestScene::DestroyScene()
```

AST · строки 146–150

```
148 Операция — delete Scene
149 Записывает в Scene значение nullptr
```

<a id="sym-938266"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateSolver

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 152 · function

```
void Chaos::LowLevelTest::FChaosTestScene::CreateSolver()
```

AST · строки 152–162

```
154 Объявляет — using namespace Chaos;
156 Объявляет — const float AsyncDt = -1.0f;
157 Записывает в Solver значение FChaosSolversModule::GetModule()->CreateSolver(nullptr, AsyncDt, Chaos::EThreadingMode::SingleThread, TEXT("Collision Test Scene"))
158 Записывает в Solver->PhysSceneHack значение Scene
160 Объявляет — Chaos::FEventManager* EventManager = Solver->GetEventManager();
161 Вызывает EventManager->RegisterHandler<Chaos::FCollisionEventData>(Chaos::EEventType::Collision, this, &FChaosTestScene::OnCollision)
```

<a id="sym-938267"></a>

## Chaos::LowLevelTest::FChaosTestScene::DestroySolver

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 164 · function

```
void Chaos::LowLevelTest::FChaosTestScene::DestroySolver()
```

AST · строки 164–170

```
166 Объявляет — using namespace Chaos;
168 Вызывает FChaosSolversModule::GetModule()->DestroySolver(Solver)
169 Записывает в Solver значение nullptr
```

<a id="sym-938268"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicSphere

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 172 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicSphere(const TCHAR * InName,const FTransform3d & InTransform,const double & InRadius)
```

AST · строки 172–177

```
174 Объявляет — using namespace Chaos;
175 Объявляет — FImplicitObjectPtr SphereGeom = FImplicitObjectPtr(new Chaos::FImplicitSphere3(FVector3f::Zero(), (float)InRadius));
176 Возвращает CreateDynamicProxy(InName, InTransform, SphereGeom)
```

<a id="sym-938269"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicBox

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 179 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

AST · строки 179–185

```
181 Объявляет — using namespace Chaos;
182 Объявляет — FVector3d HalfExtents = InHalfExtents * InTransform.GetScale3D().GetAbs();
183 Объявляет — FImplicitObjectPtr BoxGeom = FImplicitObjectPtr(new Chaos::FImplicitBox3(-HalfExtents, HalfExtents));
184 Возвращает CreateDynamicProxy(InName, InTransform, BoxGeom)
```

<a id="sym-938270"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicProxy

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 187 · function

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

AST · строки 187–211

```
189 Объявляет — using namespace Chaos;
191 Объявляет — FSingleParticlePhysicsProxy* Proxy = FSingleParticlePhysicsProxy::Create(Chaos::TPBDRigidParticle<FReal, 3>::CreateParticle());
192 Объявляет — FRigidBodyHandle_External& ParticleGT = Proxy->GetGameThreadAPI();
194 Ветка препроцессора — #if CHAOS_DEBUG_NAME
195   Если (InName != nullptr)
197     Объявляет — TSharedPtr<FString> NamePtr = MakeShared<FString>(InName);
198     Вызывает ParticleGT.SetDebugName(NamePtr)
201 Вызывает ParticleGT.SetGeometry(InGeometry)
202 Вызывает ParticleGT.SetX(InTransform.GetLocation())
203 Вызывает ParticleGT.SetR(InTransform.GetRotation())
205 Вызывает InitCollisionFilter(Proxy)
206 Вызывает InitMassProperties(Proxy)
208 Вызывает Proxies.Add(Proxy)
210 Возвращает Proxy
```

<a id="sym-938271"></a>

## Chaos::LowLevelTest::FChaosTestScene::InitCollisionFilter

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 213 · function

```
void Chaos::LowLevelTest::FChaosTestScene::InitCollisionFilter(Chaos::FSingleParticlePhysicsProxy * Proxy)
```

AST · строки 213–226

```
215 Объявляет — using namespace Chaos;
217 Объявляет — constexpr EFilterFlags FilterFlags = EFilterFlags::SimpleCollision | EFilterFlags::ContactNotify | EFilterFlags::ModifyContacts;
218 Объявляет — const Filter::FShapeFilterData ShapeFilter = Filter::FShapeFilterBuilder::BuildBlockAll(FilterFlags);
220 Цикл — for (int32 ShapeIndex = 0; ShapeIndex < Proxy->GetGameThreadAPI().ShapesArray().Num(); ++ShapeIndex)
222   Вызывает Proxy->GetGameThreadAPI().SetShapeSimCollisionEnabled(ShapeIndex, true)
223   Вызывает Proxy->GetGameThreadAPI().SetShapeQueryCollisionEnabled(ShapeIndex, true)
224   Вызывает Proxy->GetGameThreadAPI().SetShapeFilterData(ShapeIndex, ShapeFilter)
```

<a id="sym-938272"></a>

## Chaos::LowLevelTest::FChaosTestScene::InitMassProperties

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 228 · function

```
void Chaos::LowLevelTest::FChaosTestScene::InitMassProperties(Chaos::FSingleParticlePhysicsProxy * Proxy)
```

AST · строки 228–274

```
230 Объявляет — using namespace Chaos;
232 Объявляет — FRigidBodyHandle_External& ParticleGT = Proxy->GetGameThreadAPI();
233 Объявляет — const FShapesArray& ShapesArray = ParticleGT.ShapesArray();
236 Объявляет — float DensityKgPerCm3 = 1.e-3f;
239 Объявляет — FMassProperties MassProps;
240 Вызывает Chaos::CalculateMassPropertiesFromShapeCollection( MassProps, ShapesArray.Num(), DensityKgPerCm3, TArray<bool>(), [&ShapesArray](int32 ShapeIndex) { return ShapesArray[ShapeIndex].Get(); } )
249 Вызывает TransformToLocalSpace(MassProps)
252 Если (MassProps.Mass > 0)
254   Вызывает ParticleGT.SetM(MassProps.Mass)
255   Вызывает ParticleGT.SetInvM(1.0f / MassProps.Mass)
257 Иначе
259   Вызывает ParticleGT.SetM(0)
260   Вызывает ParticleGT.SetInvM(0)
262 Если (MassProps.InertiaTensor.GetDiagonal().GetAbsMin() > 0)
264   Вызывает ParticleGT.SetI(MassProps.InertiaTensor.GetDiagonal())
265   Вызывает ParticleGT.SetInvI(FVec3(1.0f) / MassProps.InertiaTensor.GetDiagonal())
267 Иначе
269   Вызывает ParticleGT.SetI(FVec3(0))
270   Вызывает ParticleGT.SetInvI(FVec3(0))
272 Вызывает ParticleGT.SetCenterOfMass(MassProps.CenterOfMass)
273 Вызывает ParticleGT.SetRotationOfMass(MassProps.RotationOfMass)
```

<a id="sym-938273"></a>

## Chaos::LowLevelTest::FChaosTestScene::InitMassProperties::__anona76308620102

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 245 · function

```
Chaos::LowLevelTest::FChaosTestScene::InitMassProperties::__anona76308620102(int32 ShapeIndex)
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [&ShapesArray]
245 Возвращает ShapesArray[ShapeIndex].Get()
```

<a id="sym-938274"></a>

## Chaos::LowLevelTest::FChaosTestScene::OnCollision

Source/Developer/ChaosTestHarness/Private/ChaosTestScene.cpp, строка 276 · function

```
void Chaos::LowLevelTest::FChaosTestScene::OnCollision(const Chaos::FCollisionEventData & CollisionEventData)
```

AST · строки 276–282

```
278 Если (CollisionCallback.IsSet())
280   Вызывает CollisionCallback(CollisionEventData)
```

<a id="sym-938275"></a>

## GROUP_BEFORE_GLOBAL

Source/Developer/ChaosTestHarness/Private/Init.cpp, строка 19 · function

```
GROUP_BEFORE_GLOBAL(Catch::DefaultGroup)
```

AST · строки 19–31

```
22 Вызывает FPlatformMisc::EngineDir()
23 Вызывает UE::Geometry::ExactPredicates::GlobalInit()
26 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogSlate, ELogVerbosity::Error)
27 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogSlateStyle, ELogVerbosity::Error)
28 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogUObjectGlobals, ELogVerbosity::Error)
30 Вызывает InitAll(true, true)
```

<a id="sym-938276"></a>

## GROUP_AFTER_GLOBAL

Source/Developer/ChaosTestHarness/Private/Init.cpp, строка 33 · function

```
GROUP_AFTER_GLOBAL(Catch::DefaultGroup)
```

AST · строки 33–37

```
35 Вызывает CleanupAll()
36 Записывает в GIsRunning значение false
```

<a id="sym-938277"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 26 · prototype

```
UE_INTERNAL Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor()
```

Реализация для этой записи пока не установлена.

<a id="sym-938278"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::~FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 27 · prototype

```
UE_INTERNAL Chaos::LowLevelTest::FErrorLogSuppressor::~FErrorLogSuppressor()
```

Реализация для этой записи пока не установлена.

<a id="sym-938279"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 28 · prototype

```
Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor(const FErrorLogSuppressor &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-938280"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 29 · prototype

```
Chaos::LowLevelTest::FErrorLogSuppressor::FErrorLogSuppressor(FErrorLogSuppressor &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-938281"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::operator =

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 30 · prototype

```
FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::operator =(const FErrorLogSuppressor &)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-938282"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::operator =

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 31 · prototype

```
FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::operator =(FErrorLogSuppressor &&)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-938283"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::ExpectError

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 34 · prototype

```
UE_INTERNAL FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::ExpectError(FStringView InPattern)
```

Комментарий исходника

```
Register a substring pattern. Errors containing this text will be swallowed.
```

<a id="sym-938284"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::ExpectWarning

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 37 · prototype

```
UE_INTERNAL FErrorLogSuppressor & Chaos::LowLevelTest::FErrorLogSuppressor::ExpectWarning(FStringView InPattern)
```

Комментарий исходника

```
Register a substring pattern. Warnings containing this text will be swallowed.
```

<a id="sym-938285"></a>

## Chaos::LowLevelTest::FErrorLogSuppressor::Serialize

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestErrorLogSuppressor.h, строка 39 · prototype

```
void Chaos::LowLevelTest::FErrorLogSuppressor::Serialize(const TCHAR * InData,ELogVerbosity::Type Verbosity,const FName & Category)
```

[Разбор связанной реализации](symbols-0939.md#sym-938249)

<a id="sym-938286"></a>

## Catch::FVectorEqualityMatcher::FVectorEqualityMatcher

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 18 · function

```
Catch::FVectorEqualityMatcher::FVectorEqualityMatcher(const FVector & InTarget,const T InEpsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 18–22

```
19 Инициализирует — : Target(InTarget) , Epsilon(InEpsilon)
21 Пустое тело функции.
```

<a id="sym-938287"></a>

## Catch::FVectorEqualityMatcher::match

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 25 · function

```
bool Catch::FVectorEqualityMatcher::match(const FVector & ToCompare) const
```

Возвращает результат FVector::PointsAreNear с аргументами ToCompare, Target, Epsilon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает FVector::PointsAreNear(ToCompare, Target, Epsilon)
```

<a id="sym-938288"></a>

## Catch::FVectorEqualityMatcher::describe

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 34 · function

```
std::string Catch::FVectorEqualityMatcher::describe() const
```

AST · строки 34–39

```
36 Объявляет — std::ostringstream Stream;
37 Операция — Stream << "is equal to (" << Catch::StringMaker<FVector>::convert(Target) << ") with epsilon " << Epsilon
38 Возвращает Stream.str()
```

<a id="sym-938289"></a>

## Catch::ApproxEq

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 43 · function

```
FVectorEqualityMatcher<T,D> Catch::ApproxEq(const Chaos::TVector<T,D> & Target,const T Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 43–46

```
45 Возвращает FVectorEqualityMatcher<T, D>(Target, Epsilon)
```

<a id="sym-938290"></a>

## Catch::ApproxEq

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 49 · function

```
FVectorEqualityMatcher<T,3> Catch::ApproxEq(const UE::Math::TVector<T> & Target,const T Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 49–52

```
51 Возвращает ApproxEq(Chaos::TVec3<T>(Target), Epsilon)
```

<a id="sym-938291"></a>

## Catch::FQuatEqualityMatcher::FQuatEqualityMatcher

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 62 · function

```
Catch::FQuatEqualityMatcher::FQuatEqualityMatcher(const FQuat & InTarget,const T InEpsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 62–66

```
63 Инициализирует — : Target(InTarget) , Epsilon(InEpsilon)
65 Пустое тело функции.
```

<a id="sym-938292"></a>

## Catch::FQuatEqualityMatcher::match

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 69 · function

```
bool Catch::FQuatEqualityMatcher::match(const FQuat & ToCompare) const
```

Возвращает результат Target.Equals с аргументами ToCompare, Epsilon. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Target.Equals(ToCompare, Epsilon)
```

<a id="sym-938293"></a>

## Catch::FQuatEqualityMatcher::describe

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 78 · function

```
std::string Catch::FQuatEqualityMatcher::describe() const
```

AST · строки 78–83

```
80 Объявляет — std::ostringstream Stream;
81 Операция — Stream << "is equal to (" << Catch::StringMaker<FQuat>::convert(Target) << ") with epsilon " << Epsilon
82 Возвращает Stream.str()
```

<a id="sym-938294"></a>

## Catch::ApproxEq

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 87 · function

```
FQuatEqualityMatcher<T> Catch::ApproxEq(const UE::Math::TQuat<T> & Target,const T Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 87–90

```
89 Возвращает FQuatEqualityMatcher<T>(Target, Epsilon)
```

<a id="sym-938295"></a>

## Catch::TAABBEqualityMatcher::TAABBEqualityMatcher

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 100 · function

```
Catch::TAABBEqualityMatcher::TAABBEqualityMatcher(const FAABB & InTarget,const T InEpsilon=static_cast<T> (UE_KINDA_SMALL_NUMBER))
```

AST · строки 100–104

```
101 Инициализирует — : Target(InTarget) , Epsilon(InEpsilon)
103 Пустое тело функции.
```

<a id="sym-938296"></a>

## Catch::TAABBEqualityMatcher::match

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 107 · function

```
bool Catch::TAABBEqualityMatcher::match(const FAABB & ToCompare) const
```

AST · строки 107–114

```
109 Если (Epsilon == 0)
111   Возвращает ToCompare.Min() == Target.Min() && ToCompare.Max() == Target.Max()
113 Возвращает FVector::PointsAreNear(ToCompare.Min(), Target.Min(), Epsilon) && FVector::PointsAreNear(ToCompare.Max(), Target.Max(), Epsilon)
```

<a id="sym-938297"></a>

## Catch::TAABBEqualityMatcher::describe

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 120 · function

```
std::string Catch::TAABBEqualityMatcher::describe() const
```

AST · строки 120–125

```
122 Объявляет — std::ostringstream Stream;
123 Операция — Stream << "is equal to (" << Catch::StringMaker<FAABB>::convert(Target) << ") with epsilon " << Epsilon
124 Возвращает Stream.str()
```

<a id="sym-938298"></a>

## Catch::Equal

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 129 · function

```
TAABBEqualityMatcher<T,D> Catch::Equal(const Chaos::TAABB<T,D> & Target)
```

AST · строки 129–132

```
131 Возвращает TAABBEqualityMatcher<T, D>(Target, 0)
```

<a id="sym-938299"></a>

## Catch::ApproxEq

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestMatchers.h, строка 135 · function

```
TAABBEqualityMatcher<T,D> Catch::ApproxEq(const Chaos::TAABB<T,D> & Target,const T Epsilon=static_cast<T> (UE_KINDA_SMALL_NUMBER))
```

AST · строки 135–138

```
137 Возвращает TAABBEqualityMatcher<T, D>(Target, Epsilon)
```

<a id="sym-938300"></a>

## Chaos::LowLevelTest::FChaosTestScene::FChaosTestScene

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 26 · prototype

```
UE_INTERNAL Chaos::LowLevelTest::FChaosTestScene::FChaosTestScene()
```

Реализация для этой записи пока не установлена.

<a id="sym-938301"></a>

## Chaos::LowLevelTest::FChaosTestScene::~FChaosTestScene

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 27 · prototype

```
UE_INTERNAL Chaos::LowLevelTest::FChaosTestScene::~FChaosTestScene()
```

Реализация для этой записи пока не установлена.

<a id="sym-938302"></a>

## Chaos::LowLevelTest::FChaosTestScene::GetSolver

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 29 · prototype

```
UE_INTERNAL Chaos::FPBDRigidsSolver * Chaos::LowLevelTest::FChaosTestScene::GetSolver()
```

Реализация для этой записи пока не установлена.

<a id="sym-938303"></a>

## Chaos::LowLevelTest::FChaosTestScene::TickSolver

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 32 · prototype

```
UE_INTERNAL void Chaos::LowLevelTest::FChaosTestScene::TickSolver(float Dt)
```

Комментарий исходника

```
Tick the solver.
```

<a id="sym-938304"></a>

## Chaos::LowLevelTest::FChaosTestScene::TickSolverToSleep

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 36 · prototype

```
UE_INTERNAL bool Chaos::LowLevelTest::FChaosTestScene::TickSolverToSleep(float Dt,int32 MaxTicks)
```

Комментарий исходника

```
Tick the solver until it sleeps (or until we reach MaxTicks ticks).
Return true if the scene is sleeping.
```

<a id="sym-938305"></a>

## Chaos::LowLevelTest::FChaosTestScene::IsSceneSleeping

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 39 · prototype

```
UE_INTERNAL bool Chaos::LowLevelTest::FChaosTestScene::IsSceneSleeping() const
```

Комментарий исходника

```
Return true if all dynamic bodies are asleep.
```

<a id="sym-938306"></a>

## Chaos::LowLevelTest::FChaosTestScene::GetNumTicks

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 42 · prototype

```
UE_INTERNAL int Chaos::LowLevelTest::FChaosTestScene::GetNumTicks() const
```

Комментарий исходника

```
How many ticks have been run (useful if using TickSolverToSleep)
```

<a id="sym-938307"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicSphere

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 45 · prototype

```
UE_INTERNAL Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicSphere(const TCHAR * InName,const FTransform3d & InTransform,const double & InRadius)
```

Комментарий исходника

```
Add a dynamic awake body to the scene.
```

<a id="sym-938308"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicBox

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 46 · prototype

```
UE_INTERNAL Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

Реализация для этой записи пока не установлена.

<a id="sym-938309"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddDynamicProxy

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 47 · prototype

```
UE_INTERNAL Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddDynamicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-938310"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddKinematicBox

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 50 · prototype

```
UE_INTERNAL Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddKinematicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

Комментарий исходника

```
Add a kinematic (which can be promoted to dynamic) body to the scene
```

<a id="sym-938311"></a>

## Chaos::LowLevelTest::FChaosTestScene::AddKinematicProxy

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 51 · prototype

```
UE_INTERNAL Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::AddKinematicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

Реализация для этой записи пока не установлена.

<a id="sym-938312"></a>

## Chaos::LowLevelTest::FChaosTestScene::SetGravity

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 54 · prototype

```
UE_INTERNAL void Chaos::LowLevelTest::FChaosTestScene::SetGravity(const FVector3d & InG)
```

Комментарий исходника

```
Set the gravity (for gravity group 0)
```

<a id="sym-938313"></a>

## Chaos::LowLevelTest::FChaosTestScene::SetCollisionCallback

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 57 · prototype

```
UE_INTERNAL void Chaos::LowLevelTest::FChaosTestScene::SetCollisionCallback(const TFunction<void (const Chaos::FCollisionEventData &)> & InCollisionCallback)
```

Комментарий исходника

```
Set the collision event callback (can only be one)
```

<a id="sym-938314"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateScene

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 60 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::CreateScene()
```

[Разбор связанной реализации](symbols-0939.md#sym-938264)

<a id="sym-938315"></a>

## Chaos::LowLevelTest::FChaosTestScene::DestroyScene

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 61 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::DestroyScene()
```

[Разбор связанной реализации](symbols-0939.md#sym-938265)

<a id="sym-938316"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateSolver

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 62 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::CreateSolver()
```

[Разбор связанной реализации](symbols-0939.md#sym-938266)

<a id="sym-938317"></a>

## Chaos::LowLevelTest::FChaosTestScene::DestroySolver

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 63 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::DestroySolver()
```

[Разбор связанной реализации](symbols-0939.md#sym-938267)

<a id="sym-938318"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicSphere

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 65 · prototype

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicSphere(const TCHAR * InName,const FTransform3d & InTransform,const double & InRadius)
```

[Разбор связанной реализации](symbols-0939.md#sym-938268)

<a id="sym-938319"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicBox

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 66 · prototype

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicBox(const TCHAR * InName,const FTransform3d & InTransform,const FVector3d & InHalfExtents)
```

[Разбор связанной реализации](symbols-0939.md#sym-938269)

<a id="sym-938320"></a>

## Chaos::LowLevelTest::FChaosTestScene::CreateDynamicProxy

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 67 · prototype

```
Chaos::FSingleParticlePhysicsProxy * Chaos::LowLevelTest::FChaosTestScene::CreateDynamicProxy(const TCHAR * InName,const FTransform3d & InTransform,const Chaos::FImplicitObjectPtr & InGeometry)
```

[Разбор связанной реализации](symbols-0939.md#sym-938270)

<a id="sym-938321"></a>

## Chaos::LowLevelTest::FChaosTestScene::InitCollisionFilter

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 68 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::InitCollisionFilter(Chaos::FSingleParticlePhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-0939.md#sym-938271)

<a id="sym-938322"></a>

## Chaos::LowLevelTest::FChaosTestScene::InitMassProperties

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 69 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::InitMassProperties(Chaos::FSingleParticlePhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-0939.md#sym-938272)

<a id="sym-938323"></a>

## Chaos::LowLevelTest::FChaosTestScene::OnCollision

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 71 · prototype

```
void Chaos::LowLevelTest::FChaosTestScene::OnCollision(const Chaos::FCollisionEventData & CollisionEventData)
```

[Разбор связанной реализации](symbols-0939.md#sym-938274)

<a id="sym-938324"></a>

## Chaos::LowLevelTest::FChaosTestSimCallback::OnContactModification_Internal

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestScene.h, строка 86 · function

```
void Chaos::LowLevelTest::FChaosTestSimCallback::OnContactModification_Internal(Chaos::FCollisionContactModifier & Modifier)
```

AST · строки 86–92

```
88 Если (ContactModifier)
90   Вызывает ContactModifier(Modifier)
```

<a id="sym-938325"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 16 · function

```
std::string Catch::StringMaker::convert(UE::Math::TQuat<T> const & Value)
```

AST · строки 16–16

```
16 Возвращает StringMaker<FString>::convert(Value.ToString())
```

<a id="sym-938326"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 22 · function

```
std::string Catch::StringMaker::convert(Chaos::FRotation3 const & Value)
```

AST · строки 22–22

```
22 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-938327"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 28 · function

```
std::string Catch::StringMaker::convert(Chaos::FRotation3f const & Value)
```

AST · строки 28–28

```
28 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-938328"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 34 · function

```
std::string Catch::StringMaker::convert(Chaos::FVec3 const & Value)
```

AST · строки 34–34

```
34 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-938329"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 40 · function

```
std::string Catch::StringMaker::convert(Chaos::FVec3f const & Value)
```

AST · строки 40–40

```
40 Возвращает std::string(TCHAR_TO_UTF8(*Chaos::ToString(Value)))
```

<a id="sym-938330"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 46 · function

```
std::string Catch::StringMaker::convert(UE::Math::TVector<T> const & Value)
```

AST · строки 46–46

```
46 Возвращает StringMaker<Chaos::TVec3<T>>::convert(Chaos::TVec3<T>(Value))
```

<a id="sym-938331"></a>

## Catch::StringMaker::convert

Source/Developer/ChaosTestHarness/Public/Chaos/LowLevelTest/ChaosTestStringMakers.h, строка 52 · function

```
std::string Catch::StringMaker::convert(Chaos::TAABB<T,d> const & Value)
```

AST · строки 52–52

```
52 Возвращает StringMaker<FString>::convert(Value.ToString())
```

<a id="sym-938332"></a>

## FCollectionUtils::AppendCollectionToArray

Source/Developer/CollectionManager/Private/Collection.cpp, строка 34 · function

```
void FCollectionUtils::AppendCollectionToArray(const TSet<FSoftObjectPath> & InObjectSet,TArray<FSoftObjectPath> & OutObjectArray)
```

AST · строки 34–41

```
36 Вызывает OutObjectArray.Reserve(OutObjectArray.Num() + InObjectSet.Num())
37 Перебор — for (const FSoftObjectPath& ObjectName : InObjectSet)
39   Вызывает OutObjectArray.Add(ObjectName)
```

<a id="sym-938333"></a>

## FCollection::FCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 44 · function

```
FCollection::FCollection(const FString & InFilename,bool InUseSCC,ECollectionStorageMode::Type InStorageMode)
```

AST · строки 44–58

```
46 Вызывает ensure(InFilename.Len() > 0)
48 Записывает в bUseSCC значение InUseSCC
49 Записывает в SourceFilename значение InFilename
50 Записывает в CollectionName значение FName(*FPaths::GetBaseFilename(InFilename))
52 Записывает в StorageMode значение InStorageMode
54 Записывает в CollectionGuid значение FGuid::NewGuid()
57 Записывает в FileVersion значение ECollectionVersion::CurrentVersion
```

<a id="sym-938334"></a>

## FCollection::Clone

Source/Developer/CollectionManager/Private/Collection.cpp, строка 60 · function

```
TSharedRef<FCollection> FCollection::Clone(const FString & InFilename,bool InUseSCC,ECollectionCloneMode InCloneMode) const
```

AST · строки 60–78

```
62 Объявляет — TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(*this));
65 Записывает в NewCollection->bUseSCC значение InUseSCC
66 Записывает в NewCollection->SourceFilename значение InFilename
67 Записывает в NewCollection->CollectionName значение FName(*FPaths::GetBaseFilename(InFilename))
69 Записывает в NewCollection->StorageMode значение StorageMode
72 Если (InCloneMode == ECollectionCloneMode::Unique)
74   Записывает в NewCollection->CollectionGuid значение FGuid::NewGuid()
77 Возвращает NewCollection
```

<a id="sym-938335"></a>

## ParseUtf8Bom

Source/Developer/CollectionManager/Private/Collection.cpp, строка 80 · function

```
bool ParseUtf8Bom(FMutableMemoryView & Buffer)
```

AST · строки 80–101

```
82 Объявляет — const uint64 Size = Buffer.GetSize();
83 Объявляет — const uint8* const Bytes = static_cast<const uint8*>(Buffer.GetData());
84 Если (!(Size & 1) && Size >= 2 && Bytes[0] == 0xff && Bytes[1] == 0xfe)
87   Возвращает false
89 Если (!(Size & 1) && Size >= 2 && Bytes[0] == 0xfe && Bytes[1] == 0xff)
92   Возвращает false
94 Если (Size >= 3 && Bytes[0] == 0xef && Bytes[1] == 0xbb && Bytes[2] == 0xbf)
97   Обновляет Buffer операцией += с 3
100 Возвращает true
```

<a id="sym-938336"></a>

## FCollection::Load

Source/Developer/CollectionManager/Private/Collection.cpp, строка 103 · function

```
bool FCollection::Load(FText & OutError)
```

AST с фрагментами · строки 103–129

```
105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCollection::Load)
106 Вызывает Empty()
108 Объявляет — TArray<uint8> Buffer;
109 Если (!FFileHelper::LoadFileToArray(Buffer, *SourceFilename))
111   Записывает в OutError значение FText::Format(LOCTEXT("LoadError_FailedToLoadFile", "Failed to load the collection '{0}' from disk."), FText::FromString(SourceFilename))
112   Возвращает false
115 Объявляет — FMutableMemoryView BufferView(Buffer.GetData(), Buffer.Num());
116 Если (ParseUtf8Bom(BufferView))
118   Объявляет — FUtf8StringView FullFileContentsString( reinterpret_cast<const UTF8CHAR*>(BufferView.GetData()), IntCastChecked<int32>(BufferView.GetSize()));
120   Возвращает ParseCollection(FullFileContentsString, OutError)
122 Иначе
124   Объявляет — FString FullFileContentsString;
125   Вызывает FFileHelper::BufferToString(FullFileContentsString, Buffer.GetData(), Buffer.Num())
126   Вызывает Buffer.Reset()
127   Возвращает ParseCollection(FStringView(FullFileContentsString), OutError)
```

<a id="sym-938337"></a>

## FCollection::ParseCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 132 · function

```
bool FCollection::ParseCollection(TStringView<CharType> FullFileContentsString,FText & OutError)
```

AST · строки 132–230

```
135 Объявляет — TArray<TStringView<CharType>> FileContents;
136 Вызывает FileContents.Reserve(FullFileContentsString.Len() / 64)
137 Вызывает UE::String::ParseLines(FullFileContentsString, [&FileContents](const TStringView<CharType>& Line) { FileContents.Add(Line); })
139 Если (FileContents.Num() == 0)
142   Возвращает true
146 Объявляет — TMap<FString, FString> HeaderPairs;
148 Объявляет — int32 LineIndex = 0;
149 Цикл — for (int32 Num = FileContents.Num(); LineIndex < Num; ++LineIndex)
151   Объявляет — TStringView<CharType> Line(FileContents[LineIndex]);
152   Вызывает Line.TrimStartAndEndInline()
154   Если (Line.Len() == 0)
157     Операция — ++LineIndex
158     Выходит из ближайшего цикла или switch — break;
161   Объявляет — int32 Offset;
162   Если (Line.FindChar(CharType(':'), Offset))
164     Объявляет — FString Key(Line.Left(Offset));
165     Объявляет — FString Value(Line.Right(Line.Len() - Offset - 1));
166     Вызывает HeaderPairs.Emplace(MoveTemp(Key), MoveTemp(Value))
171 Если ( !LoadHeaderPairs(HeaderPairs) )
174   Записывает в OutError значение FText::Format(LOCTEXT("LoadError_BadHeader", "The collection file '{0}' contains a bad header and could not be loaded."), FText::FromString(SourceFilename))
175   Возвращает false
179 Если (StorageMode == ECollectionStorageMode::Static)
181   Если (const int32 NamesNum = FileContents.Num() - LineIndex; NamesNum > 0)
183     Операция — struct FItem { FSoftObjectPath Path; int32 Hash; }
189     Объявляет — TArray<FItem> Paths;
190     Вызывает Paths.SetNum(NamesNum)
192     Операция — typedef decltype(ObjectSet)::KeyFuncsType KeyFuncsType;
195     Объявляет — TStringView<CharType>* Lines = &FileContents[LineIndex];
196     Вызывает ParallelFor( NamesNum, [&Lines, &Paths](int32 LocalLineIndex) { Paths[LocalLineIndex].Path = FSoftObjectPath::ConstructFromStringPath(Lines[LocalLineIndex].TrimStartAndEnd()); Paths[LocalLineIndex].Hash = KeyFuncsType::GetKeyHash(KeyFuncsType::GetSetKey(Paths[LocalLineIndex].Path)); }, // Do not pay for scheduling cost if number of items is too low NamesNum < 1000 ? EParallelForFlags::ForceSingleThread : EParallelForFlags::None )
207     Вызывает ObjectSet.Reserve(ObjectSet.Num() + Paths.Num())
209     Перебор — for (FItem& Item : Paths)
211       Если (Item.Path.IsNull())
213         Переходит к следующей итерации — continue;
216       Вызывает ObjectSet.EmplaceByHash(Item.Hash, MoveTemp(Item.Path))
220 Иначе
223   Записывает в DynamicQueryText значение (FileContents.Num() > LineIndex) ? FString(FileContents[LineIndex].TrimStartAndEnd()) : FString()
226 Вызывает DiskSnapshot.TakeSnapshot(*this)
227 Записывает в bChangedSinceLastDiskSnapshot значение false
229 Возвращает true
```

<a id="sym-938338"></a>

## FCollection::ParseCollection::__anoneebd30b70102

Source/Developer/CollectionManager/Private/Collection.cpp, строка 137 · function

```
FCollection::ParseCollection::__anoneebd30b70102(const TStringView<CharType>& Line)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&FileContents]
137 Вызывает FileContents.Add(Line)
```

<a id="sym-938339"></a>

## FCollection::ParseCollection::__anoneebd30b70202

Source/Developer/CollectionManager/Private/Collection.cpp, строка 199 · function

```
FCollection::ParseCollection::__anoneebd30b70202(int32 LocalLineIndex)
```

Лямбда AST · строки 199–202

```
198 Захват лямбды — [&Lines, &Paths]
200 Записывает в Paths[LocalLineIndex].Path значение FSoftObjectPath::ConstructFromStringPath(Lines[LocalLineIndex].TrimStartAndEnd())
201 Записывает в Paths[LocalLineIndex].Hash значение KeyFuncsType::GetKeyHash(KeyFuncsType::GetSetKey(Paths[LocalLineIndex].Path))
```

<a id="sym-938340"></a>

## FCollection::Save

Source/Developer/CollectionManager/Private/Collection.cpp, строка 232 · function

```
bool FCollection::Save(const TArray<FText> & AdditionalChangelistText,FText & OutError,bool bForceCommitToRevisionControl)
```

AST · строки 232–362

```
234 Если ( !ensure(SourceFilename.Len()) )
236   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
237   Возвращает false
241 Объявляет — double SaveStartTime = FPlatformTime::Seconds();
244 Объявляет — const int32 SaveProgressDenominator = 3;
245 Объявляет — int32 SaveProgressNumerator = 0;
248 Вызывает GWarn->BeginSlowTask( FText::Format( LOCTEXT("SavingCollection", "Saving Collection {0}"), FText::FromName( CollectionName ) ), true)
249 Вызывает GWarn->UpdateProgress(SaveProgressNumerator++, SaveProgressDenominator)
251 Если ( bUseSCC )
254   Если ( !CheckoutCollection(OutError) )
256     Вызывает UE_LOGF(LogCollectionManager, Error, "Failed to check out a collection file: %ls", *CollectionName.ToString())
257     Вызывает GWarn->EndSlowTask()
258     Возвращает false
262 Вызывает GWarn->UpdateProgress(SaveProgressNumerator++, SaveProgressDenominator)
265 Объявляет — FString FileOutput;
268 Объявляет — TMap<FString,FString> HeaderPairs;
269 Вызывает SaveHeaderPairs(HeaderPairs)
270 Перебор — for (const auto& HeaderPair : HeaderPairs)
272   Обновляет FileOutput операцией += с HeaderPair.Key + TEXT(":") + HeaderPair.Value + LINE_TERMINATOR
274 Обновляет FileOutput операцией += с LINE_TERMINATOR
277 Если (StorageMode == ECollectionStorageMode::Static)
280   Объявляет — TArray<FSoftObjectPath> ObjectList = ObjectSet.Array();
281   Вызывает ObjectList.Sort([](FSoftObjectPath A, FSoftObjectPath B){ return A.LexicalLess(B); })
284   Перебор — for (const FSoftObjectPath& ObjectName : ObjectList)
286     Обновляет FileOutput операцией += с ObjectName.ToString() + LINE_TERMINATOR
289 Иначе
292   Обновляет FileOutput операцией += с DynamicQueryText + LINE_TERMINATOR
296 Объявляет — bool bSaveSuccessful = false;
297 Если ( ensure(FileOutput.Len()) )
300   Если ( FFileHelper::SaveStringToFile(FileOutput, *SourceFilename) )
302     Записывает в bSaveSuccessful значение true
304   Иначе
306     Записывает в OutError значение FText::Format(LOCTEXT("Error_WriteFailed", "Failed to write to collection file: {0}"), FText::FromString(SourceFilename))
307     Вызывает UE_LOGF(LogCollectionManager, Error, "%ls", *OutError.ToString())
310 Иначе
312   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
315 Вызывает GWarn->UpdateProgress(SaveProgressNumerator++, SaveProgressDenominator)
317 Если ( bSaveSuccessful )
319   Если ( bUseSCC && (bForceCommitToRevisionControl || GetDefault<UCollectionSettings>()->bAutoCommitOnSave))
322     Если ( bSaveSuccessful )
324       Если ( !CheckinCollection(AdditionalChangelistText, OutError) )
326         Вызывает UE_LOGF(LogCollectionManager, Error, "Failed to check in a collection successfully saving: %ls", *CollectionName.ToString())
327         Записывает в bSaveSuccessful значение false
332     Если ( !bSaveSuccessful )
334       Объявляет — FText Unused;
335       Если ( !RevertCollection(Unused) )
340         Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to revert a checked out collection after failing to save or checkin: %ls", *CollectionName.ToString())
346 Вызывает GWarn->UpdateProgress(SaveProgressNumerator++, SaveProgressDenominator)
348 Если ( bSaveSuccessful )
351   Записывает в FileVersion значение ECollectionVersion::CurrentVersion
353   Вызывает DiskSnapshot.TakeSnapshot(*this)
354   Записывает в bChangedSinceLastDiskSnapshot значение false
357 Вызывает GWarn->EndSlowTask()
359 Вызывает UE_LOGF(LogCollectionManager, Verbose, "Saved collection %ls in %0.6f seconds", *CollectionName.ToString(), FPlatformTime::Seconds() - SaveStartTime)
361 Возвращает bSaveSuccessful
```

<a id="sym-938341"></a>

## FCollection::Save::__anoneebd30b70302

Source/Developer/CollectionManager/Private/Collection.cpp, строка 281 · function

```
FCollection::Save::__anoneebd30b70302(FSoftObjectPath A, FSoftObjectPath B)
```

Лямбда AST · строки 281–281

```
281 Захват лямбды — []
281 Возвращает A.LexicalLess(B)
```

<a id="sym-938342"></a>

## FCollection::Update

Source/Developer/CollectionManager/Private/Collection.cpp, строка 364 · function

```
bool FCollection::Update(FText & OutError)
```

AST · строки 364–435

```
366 Если ( !ensure(SourceFilename.Len()) )
368   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
369   Возвращает false
372 Если ( !bUseSCC )
375   Возвращает true
378 Объявляет — FScopedSlowTask SlowTask(1.0f, FText::Format(LOCTEXT("UpdatingCollection", "Updating Collection {0}"), FText::FromName(CollectionName )));
380 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
381 Если ( !ISourceControlModule::Get().IsEnabled() )
383   Записывает в OutError значение LOCTEXT("Error_SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
384   Возвращает false
387 Если ( !SourceControlProvider.IsAvailable() )
389   Записывает в OutError значение LOCTEXT("Error_SCCNotAvailable", "Revision control is currently not available. Check your connection and try again.")
390   Возвращает false
393 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
394 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
397 Если (SourceControlState.IsValid() && !SourceControlState->IsCurrent())
399   Если ( SourceControlProvider.Execute(ISourceControlOperation::Create<FSync>(), AbsoluteFilename) == ECommandResult::Failed )
402     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCSync", "Failed to sync collection '{0}' to the head revision."), FText::FromName(CollectionName))
403     Возвращает false
407   Если ( IFileManager::Get().FileExists(*SourceFilename) )
410     Объявляет — FText LoadErrorText;
411     Объявляет — FCollection NewCollection(SourceFilename, false, ECollectionStorageMode::Static);
412     Если ( !NewCollection.Load(LoadErrorText) )
415       Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCBadHead", "Failed to load the collection '{0}' at the head revision. {1}"), FText::FromName(CollectionName), LoadErrorText)
416       Возвращает false
420     Вызывает MergeWithCollection(NewCollection)
424   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
427   Если (SourceControlState.IsValid() && !SourceControlState->IsCurrent())
429     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCNotCurrent", "Collection '{0}' is not at head revision after sync."), FText::FromName(CollectionName))
430     Возвращает false
434 Возвращает true
```

<a id="sym-938343"></a>

## FCollection::Merge

Source/Developer/CollectionManager/Private/Collection.cpp, строка 437 · function

```
bool FCollection::Merge(const FCollection & NewCollection)
```

Возвращает результат MergeWithCollection с аргументами NewCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает MergeWithCollection(NewCollection)
```

<a id="sym-938344"></a>

## FCollection::DeleteSourceFile

Source/Developer/CollectionManager/Private/Collection.cpp, строка 442 · function

```
bool FCollection::DeleteSourceFile(FText & OutError)
```

AST · строки 442–474

```
444 Объявляет — bool bSuccessfullyDeleted = false;
446 Если ( SourceFilename.Len() )
448   Если ( bUseSCC )
450     Записывает в bSuccessfullyDeleted значение DeleteFromSourceControl(OutError)
452   Иначе
454     Записывает в bSuccessfullyDeleted значение IFileManager::Get().Delete(*SourceFilename)
455     Если ( !bSuccessfullyDeleted )
457       Записывает в OutError значение FText::Format(LOCTEXT("Error_DiskDeleteFailed", "Failed to delete the collection file: {0}"), FText::FromString(SourceFilename))
461 Иначе
464   Записывает в bSuccessfullyDeleted значение true
467 Если ( bSuccessfullyDeleted )
469   Записывает в DiskSnapshot значение FCollectionSnapshot()
470   Записывает в bChangedSinceLastDiskSnapshot значение (ObjectSet.Num() == 0)
473 Возвращает bSuccessfullyDeleted
```

<a id="sym-938345"></a>

## FCollection::Empty

Source/Developer/CollectionManager/Private/Collection.cpp, строка 476 · function

```
void FCollection::Empty()
```

AST · строки 476–484

```
478 Вызывает ObjectSet.Reset()
479 Вызывает DynamicQueryText.Reset()
480 Вызывает DynamicQueryExpressionEvaluatorPtr.Reset()
482 Вызывает DiskSnapshot.TakeSnapshot(*this)
483 Записывает в bChangedSinceLastDiskSnapshot значение false
```

<a id="sym-938346"></a>

## FCollection::AddObjectToCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 486 · function

```
bool FCollection::AddObjectToCollection(const FSoftObjectPath & ObjectPath)
```

AST · строки 486–502

```
488 Если (ObjectPath.IsNull())
490   Возвращает false
493 Если (StorageMode == ECollectionStorageMode::Static)
495   Объявляет — bool bAlreadyInSet = false;
496   Вызывает ObjectSet.Add(ObjectPath, &bAlreadyInSet)
497   Обновляет bChangedSinceLastDiskSnapshot операцией |= с !bAlreadyInSet
498   Возвращает !bAlreadyInSet
501 Возвращает false
```

<a id="sym-938347"></a>

## FCollection::RemoveObjectFromCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 504 · function

```
bool FCollection::RemoveObjectFromCollection(const FSoftObjectPath & ObjectPath)
```

AST · строки 504–518

```
506 Если (ObjectPath.IsNull())
508   Возвращает false
511 Если (StorageMode == ECollectionStorageMode::Static && ObjectSet.Remove(ObjectPath) > 0)
513   Записывает в bChangedSinceLastDiskSnapshot значение true
514   Возвращает true
517 Возвращает false
```

<a id="sym-938348"></a>

## FCollection::GetAssetsInCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 520 · function

```
void FCollection::GetAssetsInCollection(TArray<FSoftObjectPath> & Assets) const
```

AST · строки 520–532

```
522 Если (StorageMode == ECollectionStorageMode::Static)
524   Перебор — for (const FSoftObjectPath& ObjectName : ObjectSet)
526     Если (!ObjectName.GetLongPackageName().StartsWith(TEXT("/Script/")))
528       Вызывает Assets.Add(ObjectName)
```

<a id="sym-938349"></a>

## FCollection::GetClassesInCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 534 · function

```
void FCollection::GetClassesInCollection(TArray<FTopLevelAssetPath> & Classes) const
```

AST · строки 534–546

```
536 Если (StorageMode == ECollectionStorageMode::Static)
538   Перебор — for (const FSoftObjectPath& ObjectName : ObjectSet)
540     Если (ObjectName.GetLongPackageName().StartsWith(TEXT("/Script/")))
542       Вызывает Classes.Add(ObjectName.GetAssetPath())
```

<a id="sym-938350"></a>

## FCollection::GetObjectsInCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 548 · function

```
void FCollection::GetObjectsInCollection(TArray<FSoftObjectPath> & Objects) const
```

AST · строки 548–554

```
550 Если (StorageMode == ECollectionStorageMode::Static)
552   Вызывает FCollectionUtils::AppendCollectionToArray(ObjectSet, Objects)
```

<a id="sym-938351"></a>

## FCollection::IsObjectInCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 556 · function

```
bool FCollection::IsObjectInCollection(const FSoftObjectPath & ObjectPath) const
```

AST · строки 556–564

```
558 Если (StorageMode == ECollectionStorageMode::Static)
560   Возвращает ObjectSet.Contains(ObjectPath)
563 Возвращает false
```

<a id="sym-938352"></a>

## FCollection::IsRedirectorInCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 566 · function

```
bool FCollection::IsRedirectorInCollection(const FSoftObjectPath & ObjectPath) const
```

AST · строки 566–576

```
568 Если (StorageMode == ECollectionStorageMode::Static)
572   Возвращает DiskSnapshot.ObjectSet.Contains(ObjectPath)
575 Возвращает false
```

<a id="sym-938353"></a>

## FCollection::SetDynamicQueryText

Source/Developer/CollectionManager/Private/Collection.cpp, строка 578 · function

```
bool FCollection::SetDynamicQueryText(const FString & InQueryText)
```

AST · строки 578–587

```
580 Если (StorageMode == ECollectionStorageMode::Dynamic)
582   Записывает в DynamicQueryText значение InQueryText
583   Возвращает true
586 Возвращает false
```

<a id="sym-938354"></a>

## FCollection::GetDynamicQueryText

Source/Developer/CollectionManager/Private/Collection.cpp, строка 589 · function

```
FString FCollection::GetDynamicQueryText() const
```

AST · строки 589–592

```
591 Возвращает (StorageMode == ECollectionStorageMode::Dynamic) ? DynamicQueryText : FString()
```

<a id="sym-938355"></a>

## FCollection::PrepareDynamicQuery

Source/Developer/CollectionManager/Private/Collection.cpp, строка 594 · function

```
void FCollection::PrepareDynamicQuery()
```

AST · строки 594–609

```
596 Если (StorageMode == ECollectionStorageMode::Dynamic)
598   Объявляет — UE::TUniqueLock Lock(*DynamicQueryExpressionEvaluatorLock);
599   Если (!DynamicQueryExpressionEvaluatorPtr.IsValid())
601     Записывает в DynamicQueryExpressionEvaluatorPtr значение MakeShareable(new FTextFilterExpressionEvaluator(ETextFilterExpressionEvaluatorMode::Complex))
604   Если (!DynamicQueryExpressionEvaluatorPtr->GetFilterText().ToString().Equals(DynamicQueryText, ESearchCase::CaseSensitive))
606     Вызывает DynamicQueryExpressionEvaluatorPtr->SetFilterText(FText::FromString(DynamicQueryText))
```

<a id="sym-938356"></a>

## FCollection::TestDynamicQuery

Source/Developer/CollectionManager/Private/Collection.cpp, строка 611 · function

```
bool FCollection::TestDynamicQuery(const ITextFilterExpressionContext & InContext) const
```

AST · строки 611–619

```
613 Если (StorageMode == ECollectionStorageMode::Dynamic)
615   Возвращает DynamicQueryExpressionEvaluatorPtr->TestTextFilter(InContext)
618 Возвращает false
```

<a id="sym-938357"></a>

## FCollection::GetStatusInfo

Source/Developer/CollectionManager/Private/Collection.cpp, строка 621 · function

```
FCollectionStatusInfo FCollection::GetStatusInfo(bool bIsReadOnly) const
```

AST · строки 621–644

```
623 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCollection::GetStatusInfo)
625 Объявляет — FCollectionStatusInfo StatusInfo;
627 Записывает в StatusInfo.bIsDirty значение !bIsReadOnly && IsDirty()
628 Записывает в StatusInfo.bIsEmpty значение IsEmpty()
629 Записывает в StatusInfo.bUseSCC значение !bIsReadOnly && bUseSCC
631 Записывает в StatusInfo.NumObjects значение ObjectSet.Num()
633 Если (StatusInfo.bUseSCC && ISourceControlModule::Get().IsEnabled())
635   Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
636   Если (SourceControlProvider.IsAvailable())
638     Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
639     Записывает в StatusInfo.SCCState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::Use)
643 Возвращает StatusInfo
```

<a id="sym-938358"></a>

## FCollection::IsDirty

Source/Developer/CollectionManager/Private/Collection.cpp, строка 646 · function

```
bool FCollection::IsDirty() const
```

AST · строки 646–668

```
648 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCollection::IsDirty)
650 Если (ParentCollectionGuid != DiskSnapshot.ParentCollectionGuid)
652   Возвращает true
655 Если (CollectionColor != DiskSnapshot.CollectionColor)
657   Возвращает true
660 Если (StorageMode == ECollectionStorageMode::Static)
662   Возвращает bChangedSinceLastDiskSnapshot
664 Иначе
666   Возвращает DynamicQueryText != DiskSnapshot.DynamicQueryText
```

<a id="sym-938359"></a>

## FCollection::IsEmpty

Source/Developer/CollectionManager/Private/Collection.cpp, строка 670 · function

```
bool FCollection::IsEmpty() const
```

AST · строки 670–680

```
672 Если (StorageMode == ECollectionStorageMode::Static)
674   Возвращает ObjectSet.Num() == 0
676 Иначе
678   Возвращает DynamicQueryText.IsEmpty()
```

<a id="sym-938360"></a>

## FCollection::PrintCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 682 · function

```
void FCollection::PrintCollection() const
```

AST · строки 682–704

```
684 Если (StorageMode == ECollectionStorageMode::Static)
686   Вызывает UE_LOGF(LogCollectionManager, Log, "    Printing static elements of collection %ls", *CollectionName.ToString())
687   Вызывает UE_LOGF(LogCollectionManager, Log, "    =============================")
690   Объявляет — TArray<FSoftObjectPath> ObjectList = ObjectSet.Array();
691   Вызывает ObjectList.Sort([](const FSoftObjectPath& A, const FSoftObjectPath& B){ return A.LexicalLess(B); })
693   Перебор — for (const FSoftObjectPath& ObjectName : ObjectList)
695     Вызывает UE_LOGF(LogCollectionManager, Log, "        %ls", *ObjectName.ToString())
698 Иначе
700   Вызывает UE_LOGF(LogCollectionManager, Log, "    Printing dynamic query of collection %ls", *CollectionName.ToString())
701   Вызывает UE_LOGF(LogCollectionManager, Log, "    =============================")
702   Вызывает UE_LOGF(LogCollectionManager, Log, "        %ls", *DynamicQueryText)
```

<a id="sym-938361"></a>

## FCollection::PrintCollection::__anoneebd30b70402

Source/Developer/CollectionManager/Private/Collection.cpp, строка 691 · function

```
FCollection::PrintCollection::__anoneebd30b70402(const FSoftObjectPath& A, const FSoftObjectPath& B)
```

Лямбда AST · строки 691–691

```
691 Захват лямбды — []
691 Возвращает A.LexicalLess(B)
```

<a id="sym-938362"></a>

## FCollection::SaveHeaderPairs

Source/Developer/CollectionManager/Private/Collection.cpp, строка 706 · function

```
void FCollection::SaveHeaderPairs(TMap<FString,FString> & OutHeaderPairs) const
```

AST · строки 706–718

```
709 Вызывает OutHeaderPairs.Add(TEXT("FileVersion"), FString::FromInt(ECollectionVersion::CurrentVersion))
710 Вызывает OutHeaderPairs.Add(TEXT("Type"), ECollectionStorageMode::ToString(StorageMode))
711 Вызывает OutHeaderPairs.Add(TEXT("Guid"), CollectionGuid.ToString(EGuidFormats::DigitsWithHyphens))
712 Вызывает OutHeaderPairs.Add(TEXT("ParentGuid"), ParentCollectionGuid.ToString(EGuidFormats::DigitsWithHyphens))
713 Вызывает OutHeaderPairs.Add(TEXT("IsAutoGenerated"), bIsAutoGenerated ? TEXT("true") : TEXT("false"))
714 Если (CollectionColor)
716   Вызывает OutHeaderPairs.Add(TEXT("Color"), CollectionColor->ToString())
```

<a id="sym-938363"></a>

## FCollection::LoadHeaderPairs

Source/Developer/CollectionManager/Private/Collection.cpp, строка 720 · function

```
bool FCollection::LoadHeaderPairs(const TMap<FString,FString> & InHeaderPairs)
```

AST · строки 720–776

```
724 Объявляет — const FString* Version = InHeaderPairs.Find(TEXT("FileVersion"));
725 Если ( !Version )
728   Возвращает false
731 Объявляет — const FString* Type = InHeaderPairs.Find(TEXT("Type"));
732 Если ( !Type )
735   Возвращает false
738 Записывает в StorageMode значение ECollectionStorageMode::FromString(**Type)
740 Записывает в FileVersion значение (ECollectionVersion::Type)FCString::Atoi(**Version)
742 Если (FileVersion >= ECollectionVersion::AddedCollectionGuid)
744   Объявляет — const FString* GuidStr = InHeaderPairs.Find(TEXT("Guid"));
745   Если ( !GuidStr || !FGuid::Parse(*GuidStr, CollectionGuid) )
748     Возвращает false
751   Объявляет — const FString* ParentGuidStr = InHeaderPairs.Find(TEXT("ParentGuid"));
752   Если ( !ParentGuidStr || !FGuid::Parse(*ParentGuidStr, ParentCollectionGuid) )
754     Записывает в ParentCollectionGuid значение FGuid()
759 Вызывает CollectionColor.Reset()
760 Если (const FString* ColorStr = InHeaderPairs.Find(TEXT("Color")))
762   Объявляет — FLinearColor NewColor;
763   Если (NewColor.InitFromString(*ColorStr))
765     Записывает в CollectionColor значение MoveTemp(NewColor)
769 Записывает в bIsAutoGenerated значение false
770 Если (const FString* IsAutoGeneratedString = InHeaderPairs.Find(TEXT("IsAutoGenerated")))
772   Записывает в bIsAutoGenerated значение IsAutoGeneratedString->ToBool()
775 Возвращает FileVersion > 0 && FileVersion <= ECollectionVersion::CurrentVersion
```

<a id="sym-938364"></a>

## FCollection::MergeWithCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 778 · function

```
bool FCollection::MergeWithCollection(const FCollection & Other)
```

AST · строки 778–836

```
780 Объявляет — bool bHasChanges = ParentCollectionGuid != Other.ParentCollectionGuid;
782 Записывает в ParentCollectionGuid значение Other.ParentCollectionGuid
784 Если (StorageMode != Other.StorageMode)
786   Записывает в bHasChanges значение true
787   Записывает в StorageMode значение Other.StorageMode
790   Вызывает Empty()
793 Если (StorageMode == ECollectionStorageMode::Static)
796   Объявляет — TArray<FSoftObjectPath> ObjectsAdded;
797   Объявляет — TArray<FSoftObjectPath> ObjectsRemoved;
798   Вызывает GetObjectDifferences(ObjectSet, Other.ObjectSet, ObjectsAdded, ObjectsRemoved)
800   Записывает в bHasChanges значение bHasChanges || ObjectsAdded.Num() > 0 || ObjectsRemoved.Num() > 0
802   Если (bHasChanges)
805     Вызывает ObjectsAdded.Reset()
806     Вызывает ObjectsRemoved.Reset()
807     Вызывает GetObjectDifferencesFromDisk(ObjectsAdded, ObjectsRemoved)
810     Записывает в ObjectSet значение Other.ObjectSet
813     Перебор — for (const FSoftObjectPath& AddedObjectName : ObjectsAdded)
815       Вызывает ObjectSet.Add(AddedObjectName)
819     Перебор — for (const FSoftObjectPath& RemovedObjectName : ObjectsRemoved)
821       Вызывает ObjectSet.Remove(RemovedObjectName)
824     Записывает в bChangedSinceLastDiskSnapshot значение true
827 Иначе
829   Записывает в bHasChanges значение bHasChanges || DynamicQueryText != Other.DynamicQueryText
830   Записывает в DynamicQueryText значение Other.DynamicQueryText
833 Записывает в DiskSnapshot значение Other.DiskSnapshot
835 Возвращает bHasChanges
```

<a id="sym-938365"></a>

## FCollection::GetObjectDifferences

Source/Developer/CollectionManager/Private/Collection.cpp, строка 838 · function

```
void FCollection::GetObjectDifferences(const TSet<FSoftObjectPath> & BaseSet,const TSet<FSoftObjectPath> & NewSet,TArray<FSoftObjectPath> & ObjectsAdded,TArray<FSoftObjectPath> & ObjectsRemoved)
```

AST · строки 838–865

```
841 Перебор — for (const FSoftObjectPath& BaseObjectName : BaseSet)
843   Если (!NewSet.Contains(BaseObjectName))
845     Вызывает ObjectsRemoved.Add(BaseObjectName)
852 Если (ObjectsRemoved.Num() == 0 && BaseSet.Num() == NewSet.Num())
854   Завершает вызов без значения
858 Перебор — for (const FSoftObjectPath& NewObjectName : NewSet)
860   Если (!BaseSet.Contains(NewObjectName))
862     Вызывает ObjectsAdded.Add(NewObjectName)
```

<a id="sym-938366"></a>

## FCollection::GetObjectDifferencesFromDisk

Source/Developer/CollectionManager/Private/Collection.cpp, строка 867 · function

```
void FCollection::GetObjectDifferencesFromDisk(TArray<FSoftObjectPath> & ObjectsAdded,TArray<FSoftObjectPath> & ObjectsRemoved) const
```

AST · строки 867–873

```
869 Если (StorageMode == ECollectionStorageMode::Static)
871   Вызывает GetObjectDifferences(DiskSnapshot.ObjectSet, ObjectSet, ObjectsAdded, ObjectsRemoved)
```

<a id="sym-938367"></a>

## FCollection::CheckoutCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 875 · function

```
bool FCollection::CheckoutCollection(FText & OutError)
```

AST · строки 875–984

```
877 Если ( !ensure(SourceFilename.Len()) )
879   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
880   Возвращает false
883 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
884 Если ( !ISourceControlModule::Get().IsEnabled() )
886   Записывает в OutError значение LOCTEXT("Error_SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
887   Возвращает false
890 Если ( !SourceControlProvider.IsAvailable() )
892   Записывает в OutError значение LOCTEXT("Error_SCCNotAvailable", "Revision control is currently not available. Check your connection and try again.")
893   Возвращает false
896 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
897 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
899 Объявляет — bool bSuccessfullyCheckedOut = false;
901 Если (SourceControlState.IsValid() && SourceControlState->IsDeleted())
904   Если ( !RevertCollection(OutError) )
906     Возвращает false
910   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
914 Если (SourceControlState.IsValid() && !SourceControlState->IsCurrent())
916   Если ( SourceControlProvider.Execute(ISourceControlOperation::Create<FSync>(), AbsoluteFilename) == ECommandResult::Failed )
919     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCSync", "Failed to sync collection '{0}' to the head revision."), FText::FromName(CollectionName))
920     Возвращает false
924   Если ( IFileManager::Get().FileExists(*SourceFilename) )
927     Объявляет — FText LoadErrorText;
928     Объявляет — FCollection NewCollection(SourceFilename, false, ECollectionStorageMode::Static);
929     Если ( !NewCollection.Load(LoadErrorText) )
932       Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCBadHead", "Failed to load the collection '{0}' at the head revision. {1}"), FText::FromName(CollectionName), LoadErrorText)
933       Возвращает false
937     Вызывает MergeWithCollection(NewCollection)
941   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
944 Если (SourceControlState.IsValid())
946   Если (!SourceControlState->IsSourceControlled())
949     Записывает в bSuccessfullyCheckedOut значение true
951   Иначе
951     Если (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut())
954       Записывает в bSuccessfullyCheckedOut значение true
956     Иначе
956       Если (SourceControlState->CanCheckout())
959         Записывает в bSuccessfullyCheckedOut значение (SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), AbsoluteFilename) == ECommandResult::Succeeded)
960         Если (!bSuccessfullyCheckedOut)
962           Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCCheckout", "Failed to check out collection '{0}'"), FText::FromName(CollectionName))
965       Иначе
965         Если (!SourceControlState->IsCurrent())
967           Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCNotCurrent", "Collection '{0}' is not at head revision after sync."), FText::FromName(CollectionName))
969         Иначе
969           Если (SourceControlState->IsCheckedOutOther())
971             Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCCheckedOutOther", "Collection '{0}' is checked out by another user."), FText::FromName(CollectionName))
973           Иначе
975             Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCUnknown", "Could not determine revision control state for collection '{0}'"), FText::FromName(CollectionName))
978 Иначе
980   Записывает в OutError значение LOCTEXT("Error_SCCInvalid", "Revision control state is invalid.")
983 Возвращает bSuccessfullyCheckedOut
```

<a id="sym-938368"></a>

## FCollection::CheckinCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 986 · function

```
bool FCollection::CheckinCollection(const TArray<FText> & AdditionalChangelistText,FText & OutError)
```

AST · строки 986–1150

```
988 Если ( !ensure(SourceFilename.Len()) )
990   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
991   Возвращает false
994 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
995 Если ( !ISourceControlModule::Get().IsEnabled() )
997   Записывает в OutError значение LOCTEXT("Error_SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
998   Возвращает false
1001 Если ( !SourceControlProvider.IsAvailable() )
1003   Записывает в OutError значение LOCTEXT("Error_SCCNotAvailable", "Revision control is currently not available. Check your connection and try again.")
1004   Возвращает false
1007 Объявляет — const FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
1008 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
1010 Если (SourceControlState.IsValid() && !SourceControlState->IsSourceControlled())
1013   Объявляет — const bool bWasAdded = (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), AbsoluteFilename) == ECommandResult::Succeeded);
1014   Если (!bWasAdded)
1016     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCAdd", "Failed to add collection '{0}' to revision control."), FText::FromName(CollectionName))
1017     Возвращает false
1019   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
1022 Если ( SourceControlState.IsValid() && !(SourceControlState->IsCheckedOut() || SourceControlState->IsAdded()) )
1024   Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCNotCheckedOut", "Collection '{0}' not checked out or open for add."), FText::FromName(CollectionName))
1025   Возвращает false
1029 Объявляет — const FText CollectionNameText = FText::FromName( CollectionName );
1030 Объявляет — FTextBuilder ChangelistDescBuilder;
1032 Если (SourceControlState.IsValid() && SourceControlState->IsAdded())
1034   Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionAddedNewDesc", "Added collection '{0}'"), CollectionNameText)
1036 Иначе
1038   Если (StorageMode == ECollectionStorageMode::Static)
1040     Объявляет — auto AddFileListToDescription = [&ChangelistDescBuilder](const TArray<FSoftObjectPath>& Paths) { const int32 MaxPaths = CVarCollectionsMaxCLDescriptionPathCount.GetValueOnAnyThread(); const int32 ReportedPaths = FMath::Min(Paths.Num(), MaxPaths); const int32 UnreportedPaths = FMath::Max(0, Paths.Num() - MaxPaths); for (int32 PathIdx = 0; PathIdx < ReportedPaths; ++PathIdx) { const FSoftObjectPath& AddedObjectName = Paths[PathIdx]; ChangelistDescBuilder.AppendLine(FText::FromString(AddedObjectName.ToString())); } if (UnreportedPaths > 0) { ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionUnreportedPathsDesc", "... {0} more path(s)"), UnreportedPaths); } };
1057     Объявляет — TArray<FSoftObjectPath> ObjectsAdded;
1058     Объявляет — TArray<FSoftObjectPath> ObjectsRemoved;
1059     Вызывает GetObjectDifferencesFromDisk(ObjectsAdded, ObjectsRemoved)
1061     Вызывает ObjectsAdded.Sort([](FSoftObjectPath A, FSoftObjectPath B){ return A.LexicalLess(B); })
1062     Вызывает ObjectsRemoved.Sort([](FSoftObjectPath A, FSoftObjectPath B) { return A.LexicalLess(B); })
1065     Объявляет — FFormatNamedArguments Args;
1066     Вызывает Args.Add(TEXT("FirstObjectAdded"), ObjectsAdded.Num() > 0 ? FText::FromString(ObjectsAdded[0].ToString()) : NSLOCTEXT("Core", "None", "None"))
1067     Вызывает Args.Add(TEXT("NumberAdded"), FText::AsNumber(ObjectsAdded.Num()))
1068     Вызывает Args.Add(TEXT("FirstObjectRemoved"), ObjectsRemoved.Num() > 0 ? FText::FromString(ObjectsRemoved[0].ToString()) : NSLOCTEXT("Core", "None", "None"))
1069     Вызывает Args.Add(TEXT("NumberRemoved"), FText::AsNumber(ObjectsRemoved.Num()))
1070     Вызывает Args.Add(TEXT("CollectionName"), CollectionNameText)
1072     Если (ObjectsAdded.Num() == 1)
1074       Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionAddedSingleDesc", "Added '{FirstObjectAdded}' to collection '{CollectionName}'"), Args)
1076     Иначе
1076       Если (ObjectsAdded.Num() > 1)
1078         Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionAddedMultipleDesc", "Added {NumberAdded} objects to collection '{CollectionName}':"), Args)
1080         Вызывает ChangelistDescBuilder.Indent()
1081         Вызывает AddFileListToDescription(ObjectsAdded)
1082         Вызывает ChangelistDescBuilder.Unindent()
1085     Если ( ObjectsRemoved.Num() == 1 )
1087       Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionRemovedSingleDesc", "Removed '{FirstObjectRemoved}' from collection '{CollectionName}'"), Args)
1089     Иначе
1089       Если (ObjectsRemoved.Num() > 1)
1091         Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionRemovedMultipleDesc", "Removed {NumberRemoved} objects from collection '{CollectionName}'"), Args)
1093         Вызывает ChangelistDescBuilder.Indent()
1094         Вызывает AddFileListToDescription(ObjectsRemoved)
1095         Вызывает ChangelistDescBuilder.Unindent()
1098   Иначе
1100     Если (DiskSnapshot.DynamicQueryText != DynamicQueryText)
1102       Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionChangedDynamicQueryDesc", "Changed the dynamic query of collection '{0}' to '{1}'"), CollectionNameText, FText::FromString(DynamicQueryText))
1107   Если (DiskSnapshot.ParentCollectionGuid != ParentCollectionGuid)
1109     Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionChangedParentDesc", "Changed the parent of collection '{0}'"), CollectionNameText)
1113   Если (DiskSnapshot.CollectionColor != CollectionColor)
1115     Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionChangedColorDesc", "Changed the color of collection '{0}'"), CollectionNameText)
1119   Если (FileVersion < ECollectionVersion::CurrentVersion)
1121     Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionUpgradedDesc", "Upgraded collection '{0}' (was version {1}, now version {2})"), CollectionNameText, FText::AsNumber(FileVersion), FText::AsNumber(ECollectionVersion::CurrentVersion))
1125 Если (ChangelistDescBuilder.IsEmpty())
1128   Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionNotModifiedDesc", "Collection '{0}' not modified"), CollectionNameText)
1131 Перебор — for (const FText& AdditionalText : AdditionalChangelistText)
1133   Вызывает ChangelistDescBuilder.AppendLine(AdditionalText)
1136 Объявляет — FText ChangelistDesc = ChangelistDescBuilder.ToText();
1139 Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
1140 Вызывает CheckInOperation->SetDescription( ChangelistDesc )
1141 Если ( SourceControlProvider.Execute( CheckInOperation, AbsoluteFilename ) )
1143   Возвращает true
1145 Иначе
1147   Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCCheckIn", "Failed to check in collection '{0}'."), FText::FromName(CollectionName))
1148   Возвращает false
```

<a id="sym-938369"></a>

## FCollection::CheckinCollection::__anoneebd30b70502

Source/Developer/CollectionManager/Private/Collection.cpp, строка 1041 · function

```
FCollection::CheckinCollection::__anoneebd30b70502(const TArray<FSoftObjectPath>& Paths)
```

Лямбда AST · строки 1041–1054

```
1040 Захват лямбды — [&ChangelistDescBuilder]
1042 Объявляет — const int32 MaxPaths = CVarCollectionsMaxCLDescriptionPathCount.GetValueOnAnyThread();
1043 Объявляет — const int32 ReportedPaths = FMath::Min(Paths.Num(), MaxPaths);
1044 Объявляет — const int32 UnreportedPaths = FMath::Max(0, Paths.Num() - MaxPaths);
1045 Цикл — for (int32 PathIdx = 0; PathIdx < ReportedPaths; ++PathIdx)
1047   Объявляет — const FSoftObjectPath& AddedObjectName = Paths[PathIdx];
1048   Вызывает ChangelistDescBuilder.AppendLine(FText::FromString(AddedObjectName.ToString()))
1050 Если (UnreportedPaths > 0)
1052   Вызывает ChangelistDescBuilder.AppendLineFormat(LOCTEXT("CollectionUnreportedPathsDesc", "... {0} more path(s)"), UnreportedPaths)
```

<a id="sym-938370"></a>

## FCollection::CheckinCollection::__anoneebd30b70602

Source/Developer/CollectionManager/Private/Collection.cpp, строка 1061 · function

```
FCollection::CheckinCollection::__anoneebd30b70602(FSoftObjectPath A, FSoftObjectPath B)
```

Лямбда AST · строки 1061–1061

```
1061 Захват лямбды — []
1061 Возвращает A.LexicalLess(B)
```

<a id="sym-938371"></a>

## FCollection::CheckinCollection::__anoneebd30b70702

Source/Developer/CollectionManager/Private/Collection.cpp, строка 1062 · function

```
FCollection::CheckinCollection::__anoneebd30b70702(FSoftObjectPath A, FSoftObjectPath B)
```

Лямбда AST · строки 1062–1062

```
1062 Захват лямбды — []
1062 Возвращает A.LexicalLess(B)
```

<a id="sym-938372"></a>

## FCollection::RevertCollection

Source/Developer/CollectionManager/Private/Collection.cpp, строка 1152 · function

```
bool FCollection::RevertCollection(FText & OutError)
```

AST · строки 1152–1191

```
1154 Если ( !ensure(SourceFilename.Len()) )
1156   Записывает в OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1157   Возвращает false
1160 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1161 Если ( !ISourceControlModule::Get().IsEnabled() )
1163   Записывает в OutError значение LOCTEXT("Error_SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
1164   Возвращает false
1167 Если ( !SourceControlProvider.IsAvailable() )
1169   Записывает в OutError значение LOCTEXT("Error_SCCNotAvailable", "Revision control is currently not available. Check your connection and try again.")
1170   Возвращает false
1173 Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
1174 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
1176 Если ( SourceControlState.IsValid() && !(SourceControlState->IsCheckedOut() || SourceControlState->IsAdded()) )
1178   Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCNotCheckedOut", "Collection '{0}' not checked out or open for add."), FText::FromName(CollectionName))
1179   Возвращает false
1182 Если ( SourceControlProvider.Execute(ISourceControlOperation::Create<FRevert>(), AbsoluteFilename) == ECommandResult::Succeeded)
1184   Возвращает true
1186 Иначе
1188   Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCRevert", "Could not revert collection '{0}'"), FText::FromName(CollectionName))
1189   Возвращает false
```

<a id="sym-938373"></a>

## FCollection::DeleteFromSourceControl

Source/Developer/CollectionManager/Private/Collection.cpp, строка 1193 · function

```
bool FCollection::DeleteFromSourceControl(FText & OutError)
```

AST · строки 1193–1346

```
1195 Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
1196 Если ( !ISourceControlModule::Get().IsEnabled() )
1198   Записывает в OutError значение LOCTEXT("Error_SCCDisabled", "Revision control is not enabled. Enable revision control in the preferences menu.")
1199   Возвращает false
1202 Если ( !SourceControlProvider.IsAvailable() )
1204   Записывает в OutError значение LOCTEXT("Error_SCCNotAvailable", "Revision control is currently not available. Check your connection and try again.")
1205   Возвращает false
1208 Объявляет — bool bDeletedSuccessfully = false;
1210 Объявляет — const int32 DeleteProgressDenominator = 2;
1211 Объявляет — int32 DeleteProgressNumerator = 0;
1213 Объявляет — const FText CollectionNameText = FText::FromName( CollectionName );
1215 Объявляет — FFormatNamedArguments Args;
1216 Вызывает Args.Add( TEXT("CollectionName"), CollectionNameText )
1217 Объявляет — const FText StatusUpdate = FText::Format( LOCTEXT("DeletingCollection", "Deleting Collection {CollectionName}"), Args );
1219 Вызывает GWarn->BeginSlowTask( StatusUpdate, true )
1220 Вызывает GWarn->UpdateProgress(DeleteProgressNumerator++, DeleteProgressDenominator)
1222 Объявляет — FString AbsoluteFilename = FPaths::ConvertRelativePathToFull(SourceFilename);
1223 Объявляет — FSourceControlStatePtr SourceControlState = SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate);
1225 Вызывает GWarn->UpdateProgress(DeleteProgressNumerator++, DeleteProgressDenominator)
1228 Если (SourceControlState.IsValid() && (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut() || SourceControlState->IsDeleted()))
1230   Если ( !RevertCollection(OutError) )
1233     Вызывает GWarn->EndSlowTask()
1234     Возвращает false
1238   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
1242 Если (SourceControlState.IsValid() && !SourceControlState->IsCurrent())
1244   Если ( SourceControlProvider.Execute(ISourceControlOperation::Create<FSync>(), AbsoluteFilename) == ECommandResult::Failed)
1247     Вызывает GWarn->EndSlowTask()
1248     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCSync", "Failed to sync collection '{0}' to the head revision."), FText::FromName(CollectionName))
1249     Возвращает false
1253   Если ( !IFileManager::Get().FileExists(*SourceFilename) )
1256     Вызывает GWarn->EndSlowTask()
1257     Возвращает true
1260   Объявляет — FCollection NewCollection(SourceFilename, false, ECollectionStorageMode::Static);
1261   Объявляет — FText LoadErrorText;
1262   Если ( !NewCollection.Load(LoadErrorText) )
1265     Вызывает GWarn->EndSlowTask()
1266     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCBadHead", "Failed to load the collection '{0}' at the head revision. {1}"), FText::FromName(CollectionName), LoadErrorText)
1267     Возвращает false
1271   Вызывает MergeWithCollection(NewCollection)
1274   Записывает в SourceControlState значение SourceControlProvider.GetState(AbsoluteFilename, EStateCacheUsage::ForceUpdate)
1277 Вызывает GWarn->UpdateProgress(DeleteProgressNumerator++, DeleteProgressDenominator)
1279 Если (SourceControlState.IsValid())
1281   Если (SourceControlState->IsAdded() || SourceControlState->IsCheckedOut())
1283     Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCDeleteWhileCheckedOut", "Failed to delete collection '{0}' in revision control because it is checked out or open for add."), FText::FromName(CollectionName))
1285   Иначе
1285     Если (SourceControlState->CanCheckout())
1287       Если ( SourceControlProvider.Execute(ISourceControlOperation::Create<FDelete>(), AbsoluteFilename) == ECommandResult::Succeeded )
1290         Объявляет — const FText ChangelistDesc = FText::Format( LOCTEXT("CollectionDeletedDesc", "Deleted collection: {CollectionName}"), Args );
1291         Объявляет — TSharedRef<FCheckIn, ESPMode::ThreadSafe> CheckInOperation = ISourceControlOperation::Create<FCheckIn>();
1292         Вызывает CheckInOperation->SetDescription(ChangelistDesc)
1293         Если ( SourceControlProvider.Execute( CheckInOperation, AbsoluteFilename ) )
1296           Записывает в bDeletedSuccessfully значение true
1298         Иначе
1300           Объявляет — FText Unused;
1301           Если ( !RevertCollection(Unused) )
1303             Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to revert collection '%ls' after failing to check in the file that was marked for delete.", *CollectionName.ToString())
1306           Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCCheckIn", "Failed to check in collection '{0}'."), FText::FromName(CollectionName))
1309       Иначе
1311         Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCDeleteFailed", "Failed to delete collection '{0}' in revision control."), FText::FromName(CollectionName))
1314     Иначе
1314       Если (!SourceControlState->IsSourceControlled())
1317         Записывает в bDeletedSuccessfully значение IFileManager::Get().Delete(*AbsoluteFilename)
1318         Если ( !bDeletedSuccessfully )
1320           Записывает в OutError значение FText::Format(LOCTEXT("Error_DiskDeleteFailed", "Failed to delete the collection file: {0}"), FText::FromString(AbsoluteFilename))
1323       Иначе
1323         Если (!SourceControlState->IsCurrent())
1325           Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCNotCurrent", "Collection '{0}' is not at head revision after sync."), FText::FromName(CollectionName))
1327         Иначе
1327           Если (SourceControlState->IsCheckedOutOther())
1329             Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCCheckedOutOther", "Collection '{0}' is checked out by another user."), FText::FromName(CollectionName))
1331           Иначе
1333             Записывает в OutError значение FText::Format(LOCTEXT("Error_SCCUnknown", "Could not determine revision control state for collection '{0}'"), FText::FromName(CollectionName))
1336 Иначе
1338   Записывает в OutError значение LOCTEXT("Error_SCCInvalid", "Revision control state is invalid.")
1341 Вызывает GWarn->UpdateProgress(DeleteProgressNumerator++, DeleteProgressDenominator)
1343 Вызывает GWarn->EndSlowTask()
1345 Возвращает bDeletedSuccessfully
```

<a id="sym-938374"></a>

## FCollection::FCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 50 · prototype

```
FCollection::FCollection(const FString & InFilename,bool InUseSCC,ECollectionStorageMode::Type InStorageMode)
```

[Разбор связанной реализации](symbols-0939.md#sym-938333)

<a id="sym-938375"></a>

## FCollection::Clone

Source/Developer/CollectionManager/Private/Collection.h, строка 53 · prototype

```
TSharedRef<FCollection> FCollection::Clone(const FString & InFilename,bool InUseSCC,ECollectionCloneMode InCloneMode) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938334)

Комментарий исходника

```
Clone this collection to a new location
```

<a id="sym-938376"></a>

## FCollection::Load

Source/Developer/CollectionManager/Private/Collection.h, строка 56 · prototype

```
bool FCollection::Load(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938336)

Комментарий исходника

```
Loads content from the SourceFilename into this collection. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938377"></a>

## FCollection::Save

Source/Developer/CollectionManager/Private/Collection.h, строка 58 · prototype

```
bool FCollection::Save(const TArray<FText> & AdditionalChangelistText,FText & OutError,bool bForceCommitToRevisionControl)
```

[Разбор связанной реализации](symbols-0939.md#sym-938340)

Комментарий исходника

```
Saves this collection to SourceFilename. If submitting to source control, AdditionalChangelistText will be added to the changelist description. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938378"></a>

## FCollection::Update

Source/Developer/CollectionManager/Private/Collection.h, строка 60 · prototype

```
bool FCollection::Update(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938342)

Комментарий исходника

```
Updates this collection to ensure it's the latest version from source control. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938379"></a>

## FCollection::Merge

Source/Developer/CollectionManager/Private/Collection.h, строка 62 · prototype

```
bool FCollection::Merge(const FCollection & NewCollection)
```

[Разбор связанной реализации](symbols-0939.md#sym-938343)

Комментарий исходника

```
Merge the contents of NewCollection into this collection. Returns true if there were changes to merge, or false if the collections were identical.
```

<a id="sym-938380"></a>

## FCollection::DeleteSourceFile

Source/Developer/CollectionManager/Private/Collection.h, строка 64 · prototype

```
bool FCollection::DeleteSourceFile(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938344)

Комментарий исходника

```
Deletes the source file for this collection. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938381"></a>

## FCollection::Empty

Source/Developer/CollectionManager/Private/Collection.h, строка 66 · prototype

```
void FCollection::Empty()
```

[Разбор связанной реализации](symbols-0939.md#sym-938345)

Комментарий исходника

```
Empty this collection
```

<a id="sym-938382"></a>

## FCollection::AddObjectToCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 69 · prototype

```
bool FCollection::AddObjectToCollection(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0939.md#sym-938346)

Комментарий исходника

```
Adds a single object to the collection. Static collections only.
```

<a id="sym-938383"></a>

## FCollection::RemoveObjectFromCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 71 · prototype

```
bool FCollection::RemoveObjectFromCollection(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0939.md#sym-938347)

Комментарий исходника

```
Removes a single object from the collection. Static collections only.
```

<a id="sym-938384"></a>

## FCollection::GetAssetsInCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 73 · prototype

```
void FCollection::GetAssetsInCollection(TArray<FSoftObjectPath> & Assets) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938348)

Комментарий исходника

```
Gets a list of assets in the collection. Static collections only.
```

<a id="sym-938385"></a>

## FCollection::GetClassesInCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 75 · prototype

```
void FCollection::GetClassesInCollection(TArray<FTopLevelAssetPath> & Classes) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938349)

Комментарий исходника

```
Gets a list of native classes in the collection. Static collections only.
```

<a id="sym-938386"></a>

## FCollection::GetObjectsInCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 77 · prototype

```
void FCollection::GetObjectsInCollection(TArray<FSoftObjectPath> & Objects) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938350)

Комментарий исходника

```
Gets a list of objects in the collection. Static collections only.
```

<a id="sym-938387"></a>

## FCollection::IsObjectInCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 79 · prototype

```
bool FCollection::IsObjectInCollection(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938351)

Комментарий исходника

```
Returns true when the specified object is in the collection. Static collections only.
```

<a id="sym-938388"></a>

## FCollection::IsRedirectorInCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 81 · prototype

```
bool FCollection::IsRedirectorInCollection(const FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938352)

Комментарий исходника

```
Returns true when the specified redirector is in the collection. Static collections only.
```

<a id="sym-938389"></a>

## FCollection::SetDynamicQueryText

Source/Developer/CollectionManager/Private/Collection.h, строка 84 · prototype

```
bool FCollection::SetDynamicQueryText(const FString & InQueryText)
```

[Разбор связанной реализации](symbols-0939.md#sym-938353)

Комментарий исходника

```
Set the dynamic query text for this collection. Dynamic collections only.
```

<a id="sym-938390"></a>

## FCollection::GetDynamicQueryText

Source/Developer/CollectionManager/Private/Collection.h, строка 86 · prototype

```
FString FCollection::GetDynamicQueryText() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938354)

Комментарий исходника

```
Get the dynamic query text for this collection. Dynamic collections only.
```

<a id="sym-938391"></a>

## FCollection::PrepareDynamicQuery

Source/Developer/CollectionManager/Private/Collection.h, строка 92 · prototype

```
void FCollection::PrepareDynamicQuery()
```

[Разбор связанной реализации](symbols-0939.md#sym-938355)

Комментарий исходника

```
Prepares an expression evaluator for TestDynamicQuery if it has not yet been created or is out of date.
The collection manager must prevent SetDynamicQueryText from being called between PrepareDynamicQuery and TestDynamicQuery.
Internally locks against concurrent calls to PrepareDynamicQuery from under a shared read lock.
```

<a id="sym-938392"></a>

## FCollection::TestDynamicQuery

Source/Developer/CollectionManager/Private/Collection.h, строка 94 · prototype

```
bool FCollection::TestDynamicQuery(const ITextFilterExpressionContext & InContext) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938356)

Комментарий исходника

```
Tests the dynamic query for against the context provided. Dynamic collections only. Must call PrepareDynamicQuery first.
```

<a id="sym-938393"></a>

## FCollection::GetStatusInfo

Source/Developer/CollectionManager/Private/Collection.h, строка 97 · prototype

```
FCollectionStatusInfo FCollection::GetStatusInfo(bool bIsReadOnly) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938357)

Комментарий исходника

```
Get the status info for this collection
```

<a id="sym-938394"></a>

## FCollection::IsDirty

Source/Developer/CollectionManager/Private/Collection.h, строка 100 · prototype

```
bool FCollection::IsDirty() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938358)

Комментарий исходника

```
Does this collection contain unsaved changes?
```

<a id="sym-938395"></a>

## FCollection::IsEmpty

Source/Developer/CollectionManager/Private/Collection.h, строка 103 · prototype

```
bool FCollection::IsEmpty() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938359)

Комментарий исходника

```
Whether the collection has any contents
```

<a id="sym-938396"></a>

## FCollection::IsUsingSourceControl

Source/Developer/CollectionManager/Private/Collection.h, строка 106 · prototype

```
bool FCollection::IsUsingSourceControl() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938420)

Комментарий исходника

```
Whether the Collection uses Source Control
```

<a id="sym-938397"></a>

## FCollection::PrintCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 109 · prototype

```
void FCollection::PrintCollection() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938360)

Комментарий исходника

```
Logs the contents of the collection
```

<a id="sym-938398"></a>

## FCollection::GetCollectionName

Source/Developer/CollectionManager/Private/Collection.h, строка 112 · function

```
const FName & FCollection::GetCollectionName() const
```

Границы Ctags · строки 112–112

```
112 Возвращает CollectionName
```

<a id="sym-938399"></a>

## FCollection::GetCollectionGuid

Source/Developer/CollectionManager/Private/Collection.h, строка 115 · function

```
const FGuid & FCollection::GetCollectionGuid() const
```

Границы Ctags · строки 115–115

```
115 Возвращает CollectionGuid
```

<a id="sym-938400"></a>

## FCollection::GetParentCollectionGuid

Source/Developer/CollectionManager/Private/Collection.h, строка 118 · function

```
const FGuid & FCollection::GetParentCollectionGuid() const
```

Границы Ctags · строки 118–118

```
118 Возвращает ParentCollectionGuid
```

<a id="sym-938401"></a>

## FCollection::SetParentCollectionGuid

Source/Developer/CollectionManager/Private/Collection.h, строка 121 · function

```
void FCollection::SetParentCollectionGuid(const FGuid & NewGuid)
```

Выполняет присваивание ParentCollectionGuid из NewGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–121

```
121 Записывает в ParentCollectionGuid значение NewGuid
```

<a id="sym-938402"></a>

## FCollection::IsAutoGenerated

Source/Developer/CollectionManager/Private/Collection.h, строка 124 · function

```
bool FCollection::IsAutoGenerated() const
```

AST · строки 124–124

```
124 Возвращает bIsAutoGenerated
```

<a id="sym-938403"></a>

## FCollection::GetCollectionColor

Source/Developer/CollectionManager/Private/Collection.h, строка 127 · function

```
TOptional<FLinearColor> FCollection::GetCollectionColor() const
```

AST · строки 127–127

```
127 Возвращает CollectionColor
```

<a id="sym-938404"></a>

## FCollection::SetCollectionColor

Source/Developer/CollectionManager/Private/Collection.h, строка 130 · function

```
void FCollection::SetCollectionColor(const TOptional<FLinearColor> & NewColor)
```

Выполняет присваивание CollectionColor из NewColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–130

```
130 Записывает в CollectionColor значение NewColor
```

<a id="sym-938405"></a>

## FCollection::GetCollectionVersion

Source/Developer/CollectionManager/Private/Collection.h, строка 133 · function

```
ECollectionVersion::Type FCollection::GetCollectionVersion() const
```

Границы Ctags · строки 133–133

```
133 Возвращает FileVersion
```

<a id="sym-938406"></a>

## FCollection::GetStorageMode

Source/Developer/CollectionManager/Private/Collection.h, строка 136 · function

```
ECollectionStorageMode::Type FCollection::GetStorageMode() const
```

AST · строки 136–136

```
136 Возвращает StorageMode
```

<a id="sym-938407"></a>

## FCollection::GetSourceFilename

Source/Developer/CollectionManager/Private/Collection.h, строка 139 · function

```
const FString & FCollection::GetSourceFilename() const
```

Границы Ctags · строки 139–139

```
139 Возвращает SourceFilename
```

<a id="sym-938408"></a>

## FCollection::GetObjectSet

Source/Developer/CollectionManager/Private/Collection.h, строка 142 · function

```
const TSet<FSoftObjectPath> & FCollection::GetObjectSet() const
```

Границы Ctags · строки 142–142

```
142 Возвращает ObjectSet
```

<a id="sym-938409"></a>

## FCollection::SaveHeaderPairs

Source/Developer/CollectionManager/Private/Collection.h, строка 146 · prototype

```
void FCollection::SaveHeaderPairs(TMap<FString,FString> & OutHeaderPairs) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938362)

Комментарий исходника

```
Generates the header pairs for the collection file.
```

<a id="sym-938410"></a>

## FCollection::LoadHeaderPairs

Source/Developer/CollectionManager/Private/Collection.h, строка 154 · prototype

```
bool FCollection::LoadHeaderPairs(const TMap<FString,FString> & InHeaderPairs)
```

[Разбор связанной реализации](symbols-0939.md#sym-938363)

Комментарий исходника

```
Processes header pairs from the top of a collection file.

@param InHeaderPairs The header pairs found at the start of a collection file
@return true if the header was valid and loaded properly
```

<a id="sym-938411"></a>

## FCollection::ParseCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 157 · prototype

```
bool FCollection::ParseCollection(TStringView<CharType> FullFileContentsString,FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938337)

<a id="sym-938412"></a>

## FCollection::MergeWithCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 160 · prototype

```
bool FCollection::MergeWithCollection(const FCollection & Other)
```

[Разбор связанной реализации](symbols-0939.md#sym-938364)

Комментарий исходника

```
Merges the assets from the specified collection with this collection
```

<a id="sym-938413"></a>

## FCollection::GetObjectDifferences

Source/Developer/CollectionManager/Private/Collection.h, строка 162 · prototype

```
void FCollection::GetObjectDifferences(const TSet<FSoftObjectPath> & BaseSet,const TSet<FSoftObjectPath> & NewSet,TArray<FSoftObjectPath> & ObjectsAdded,TArray<FSoftObjectPath> & ObjectsRemoved)
```

[Разбор связанной реализации](symbols-0939.md#sym-938365)

Комментарий исходника

```
Gets the object differences between object set A (base) and B (new)
```

<a id="sym-938414"></a>

## FCollection::GetObjectDifferencesFromDisk

Source/Developer/CollectionManager/Private/Collection.h, строка 164 · prototype

```
void FCollection::GetObjectDifferencesFromDisk(TArray<FSoftObjectPath> & ObjectsAdded,TArray<FSoftObjectPath> & ObjectsRemoved) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938366)

Комментарий исходника

```
Gets the object differences between what we have in memory, and what we loaded from disk. Static collections only.
```

<a id="sym-938415"></a>

## FCollection::CheckoutCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 166 · prototype

```
bool FCollection::CheckoutCollection(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938367)

Комментарий исходника

```
Checks the shared collection out from source control so it may be saved. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938416"></a>

## FCollection::CheckinCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 168 · prototype

```
bool FCollection::CheckinCollection(const TArray<FText> & AdditionalChangelistText,FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938368)

Комментарий исходника

```
Checks the shared collection in to source control after it is saved. In addition to the normal text, AdditionalChangelistText will be added to the checkin description. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938417"></a>

## FCollection::RevertCollection

Source/Developer/CollectionManager/Private/Collection.h, строка 170 · prototype

```
bool FCollection::RevertCollection(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938372)

Комментарий исходника

```
Reverts the collection in the event that the save was not successful. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938418"></a>

## FCollection::DeleteFromSourceControl

Source/Developer/CollectionManager/Private/Collection.h, строка 172 · prototype

```
bool FCollection::DeleteFromSourceControl(FText & OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938373)

Комментарий исходника

```
Marks the source file for delete in source control. If false, OutError is a human readable warning depicting the error.
```

<a id="sym-938419"></a>

## FCollection::FCollectionSnapshot::TakeSnapshot

Source/Developer/CollectionManager/Private/Collection.h, строка 178 · function

```
void FCollection::FCollectionSnapshot::TakeSnapshot(const FCollection & InCollection)
```

AST · строки 178–184

```
180 Записывает в ParentCollectionGuid значение InCollection.ParentCollectionGuid
181 Записывает в CollectionColor значение InCollection.CollectionColor
182 Записывает в ObjectSet значение InCollection.ObjectSet
183 Записывает в DynamicQueryText значение InCollection.DynamicQueryText
```

<a id="sym-938420"></a>

## FCollection::IsUsingSourceControl

Source/Developer/CollectionManager/Private/Collection.h, строка 245 · function

```
bool FCollection::IsUsingSourceControl() const
```

AST · строки 245–248

```
247 Возвращает bUseSCC
```

<a id="sym-938421"></a>

## FCollectionRecursiveRwLock::FThreadLockDepths::FThreadLockDepths

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 23 · function

```
FCollectionRecursiveRwLock::FThreadLockDepths::FThreadLockDepths(void * TlsSlotValue)
```

Границы Ctags · строки 23–27

```
25 Записывает в ThreadReadDepth значение static_cast<HalfUPtrInt>(reinterpret_cast<UPTRINT>(TlsSlotValue))
26 Записывает в ThreadWriteDepth значение static_cast<HalfUPtrInt>(reinterpret_cast<UPTRINT>(TlsSlotValue) >> (sizeof(HalfUPtrInt) * 8))
```

<a id="sym-938422"></a>

## FCollectionRecursiveRwLock::FThreadLockDepths::GetTlsSlotValue

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 29 · function

```
void * FCollectionRecursiveRwLock::FThreadLockDepths::GetTlsSlotValue()
```

Границы Ctags · строки 29–33

```
31 Объявляет — UPTRINT ValueOut = static_cast<UPTRINT>(ThreadReadDepth) | (static_cast<UPTRINT>(ThreadWriteDepth) << (sizeof(HalfUPtrInt) * 8));
32 Возвращает reinterpret_cast<void*>(ValueOut)
```

<a id="sym-938423"></a>

## FCollectionRecursiveRwLock::FCollectionRecursiveRwLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 35 · function

```
FCollectionRecursiveRwLock::FCollectionRecursiveRwLock()
```

AST · строки 35–40

```
37 Записывает в TlsSlot значение FPlatformTLS::AllocTlsSlot()
39 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
```

<a id="sym-938424"></a>

## FCollectionRecursiveRwLock::~FCollectionRecursiveRwLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 42 · function

```
FCollectionRecursiveRwLock::~FCollectionRecursiveRwLock()
```

AST · строки 42–47

```
44 Вызывает check(FPlatformTLS::IsValidTlsSlot(TlsSlot))
46 Вызывает FPlatformTLS::FreeTlsSlot(TlsSlot)
```

<a id="sym-938425"></a>

## FCollectionRecursiveRwLock::ReadLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 49 · function

```
void FCollectionRecursiveRwLock::ReadLock()
```

AST · строки 49–59

```
51 Объявляет — FThreadLockDepths LockDepths(FPlatformTLS::GetTlsValue(TlsSlot));
52 Операция — LockDepths.ThreadReadDepth++
53 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, LockDepths.GetTlsSlotValue())
55 Если (LockDepths.ThreadReadDepth + LockDepths.ThreadWriteDepth == 1)
57   Вызывает RwLock.ReadLock()
```

<a id="sym-938426"></a>

## FCollectionRecursiveRwLock::WriteLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 61 · function

```
void FCollectionRecursiveRwLock::WriteLock()
```

AST · строки 61–81

```
66 Объявляет — FThreadLockDepths LockDepths(FPlatformTLS::GetTlsValue(TlsSlot));
67 Операция — LockDepths.ThreadWriteDepth++
68 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, LockDepths.GetTlsSlotValue())
75 Вызывает checkf(LockDepths.ThreadReadDepth == 0, TEXT("Attempting to acquire a write lock on a collection container when the same thread already holds a read lock higher up the call stack."))
77 Если (LockDepths.ThreadReadDepth + LockDepths.ThreadWriteDepth == 1)
79   Вызывает RwLock.WriteLock()
```

<a id="sym-938427"></a>

## FCollectionRecursiveRwLock::ReadUnlock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 83 · function

```
void FCollectionRecursiveRwLock::ReadUnlock()
```

AST · строки 83–93

```
85 Объявляет — FThreadLockDepths LockDepths(FPlatformTLS::GetTlsValue(TlsSlot));
86 Операция — LockDepths.ThreadReadDepth--
87 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, LockDepths.GetTlsSlotValue())
89 Если (LockDepths.ThreadWriteDepth + LockDepths.ThreadReadDepth == 0)
91   Вызывает RwLock.ReadUnlock()
```

<a id="sym-938428"></a>

## FCollectionRecursiveRwLock::WriteUnlock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 95 · function

```
void FCollectionRecursiveRwLock::WriteUnlock()
```

AST · строки 95–105

```
97 Объявляет — FThreadLockDepths LockDepths(FPlatformTLS::GetTlsValue(TlsSlot));
98 Операция — LockDepths.ThreadWriteDepth--
99 Вызывает FPlatformTLS::SetTlsValue(TlsSlot, LockDepths.GetTlsSlotValue())
101 Если (LockDepths.ThreadWriteDepth + LockDepths.ThreadReadDepth == 0)
103   Вызывает RwLock.WriteUnlock()
```

<a id="sym-938429"></a>

## FCollectionRecursiveRwLock::PromoteInterruptible

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 107 · function

```
bool FCollectionRecursiveRwLock::PromoteInterruptible()
```

AST · строки 107–139

```
109 Объявляет — FThreadLockDepths LockDepths(FPlatformTLS::GetTlsValue(TlsSlot));
111 Если (LockDepths.ThreadWriteDepth > 0 && LockDepths.ThreadReadDepth == 0)
114   Возвращает true
118 Вызывает checkf(LockDepths.ThreadReadDepth > 0, TEXT("Attempting to promote a read lock to a write lock on a collection container when the thread isn't holding a read lock."))
127 Если (LockDepths.ThreadWriteDepth == 0 && LockDepths.ThreadReadDepth == 1)
129   Записывает в LockDepths.ThreadWriteDepth значение 1
130   Записывает в LockDepths.ThreadReadDepth значение 0
131   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, LockDepths.GetTlsSlotValue())
133   Вызывает RwLock.ReadUnlock()
134   Вызывает RwLock.WriteLock()
135   Возвращает true
138 Возвращает false
```

<a id="sym-938430"></a>

## FCollectionScopeLock::FCollectionScopeLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 145 · function

```
UE_NODISCARD_CTOR FCollectionScopeLock::FCollectionScopeLock(FCollectionRecursiveRwLock & InLockObject,bool InWriteLock)
```

Границы Ctags · строки 145–157

```
149 Если (InWriteLock)
151   Вызывает LockObject.WriteLock()
153 Иначе
155   Вызывает LockObject.ReadLock()
```

<a id="sym-938431"></a>

## FCollectionScopeLock::PromoteInterruptible

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 162 · function

```
bool FCollectionScopeLock::PromoteInterruptible()
```

AST · строки 162–176

```
164 Если (bWriteLock)
167   Возвращает true
170 Если (LockObject.PromoteInterruptible())
172   Записывает в bWriteLock значение true
175 Возвращает bWriteLock
```

<a id="sym-938432"></a>

## FCollectionScopeLock::~FCollectionScopeLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 178 · function

```
FCollectionScopeLock::~FCollectionScopeLock()
```

AST · строки 178–188

```
180 Если (bWriteLock)
182   Вызывает LockObject.WriteUnlock()
184 Иначе
186   Вызывает LockObject.ReadUnlock()
```

<a id="sym-938433"></a>

## FCollectionScopeLock::IsWriteLock

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 191 · function

```
bool FCollectionScopeLock::IsWriteLock()
```

AST · строки 191–194

```
193 Возвращает bWriteLock
```

<a id="sym-938434"></a>

## FCollectionScopeLock::UE_NONCOPYABLE

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 197 · prototype

```
FCollectionScopeLock::UE_NONCOPYABLE(FCollectionScopeLock)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-938435"></a>

## FCollectionScopeLock_Read::FCollectionScopeLock_Read

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 206 · function

```
UE_NODISCARD_CTOR FCollectionScopeLock_Read::FCollectionScopeLock_Read(FCollectionRecursiveRwLock & InLockObject)
```

Границы Ctags · строки 206–209

```
208 Пустое тело функции.
```

<a id="sym-938436"></a>

## FCollectionScopeLock_RW::FCollectionScopeLock_RW

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 216 · function

```
UE_NODISCARD_CTOR FCollectionScopeLock_RW::FCollectionScopeLock_RW(FCollectionRecursiveRwLock & InLockObject,bool bWrite=false)
```

Границы Ctags · строки 216–219

```
218 Пустое тело функции.
```

<a id="sym-938437"></a>

## FCollectionScopeLock_Write::FCollectionScopeLock_Write

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 231 · function

```
UE_NODISCARD_CTOR FCollectionScopeLock_Write::FCollectionScopeLock_Write(FCollectionRecursiveRwLock & InLockObject)
```

Границы Ctags · строки 231–234

```
233 Пустое тело функции.
```

<a id="sym-938438"></a>

## FCollectionContainerCache::FCollectionContainerCache

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 241 · prototype

```
FCollectionContainerCache::FCollectionContainerCache(TMap<FCollectionNameType,TSharedRef<FCollection>> * InAvailableCollections)
```

[Разбор связанной реализации](symbols-0939.md#sym-938450)

<a id="sym-938439"></a>

## FCollectionContainerCache::HandleCollectionAdded

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 247 · prototype

```
void FCollectionContainerCache::HandleCollectionAdded(FCollectionScopeLock_Write &)
```

[Разбор связанной реализации](symbols-0939.md#sym-938451)

Комментарий исходника

```
Dirty the parts of the cache that need to change when a collection is added to our collection container.
The collection container must be locked.
```

<a id="sym-938440"></a>

## FCollectionContainerCache::HandleCollectionRemoved

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 253 · prototype

```
void FCollectionContainerCache::HandleCollectionRemoved(FCollectionScopeLock_Write &)
```

[Разбор связанной реализации](symbols-0939.md#sym-938452)

Комментарий исходника

```
Dirty the parts of the cache that need to change when a collection is removed from our collection container 
The collection container must be locked.
```

<a id="sym-938441"></a>

## FCollectionContainerCache::HandleCollectionChanged

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 259 · prototype

```
void FCollectionContainerCache::HandleCollectionChanged(FCollectionScopeLock_Write &)
```

[Разбор связанной реализации](symbols-0939.md#sym-938453)

Комментарий исходника

```
Dirty the parts of the cache that need to change when a collection is modified 
The collcetion container must be lockedl
```

<a id="sym-938442"></a>

## FCollectionContainerCache::UpdateCaches

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 274 · prototype

```
bool FCollectionContainerCache::UpdateCaches(FCollectionScopeLock_RW & InGuard,ECollectionCacheFlags Flags)
```

[Разбор связанной реализации](symbols-0939.md#sym-938454)

Комментарий исходника

```
Update the given dirty parts of the cache based on which parts will be accessed while the given lock is held.
A read/write lock will be promoted to a write lock if the cache must be updated.
A write lock may also be passed as it extends the read/write lock.
The calling thread may be interrupted by another write operation during the promotion operation.
Therefore, caches should be updated as early as possible in order to prevent invalidation of state.

Returns false if the lock cannot be promoted preventing the cache from updating, which can happen if the
thread already holds a read lock then reenters and tries to promote to a write lock.

This function is used rather than updating the caches in the Get* functions to prevent issues with pre-emption 
on the lock upgrade deep into a method.
```

<a id="sym-938443"></a>

## FCollectionContainerCache::GetCachedCollectionNamesFromGuids

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 280 · prototype

```
const TMap<FGuid,FCollectionNameType> & FCollectionContainerCache::GetCachedCollectionNamesFromGuids(FCollectionScopeLock &) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938461)

Комментарий исходника

```
Access the CachedCollectionNamesFromGuids map, asserting that it is up-to-date.
The collection container must be read-locked.
```

<a id="sym-938444"></a>

## FCollectionContainerCache::GetCachedObjects

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 286 · prototype

```
const TMap<FSoftObjectPath,TArray<FObjectCollectionInfo>> & FCollectionContainerCache::GetCachedObjects(FCollectionScopeLock &) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938462)

Комментарий исходника

```
Access the CachedObjects map, asserting that it is up-to-date.
The collection container must be read-locked.
```

<a id="sym-938445"></a>

## FCollectionContainerCache::GetCachedHierarchy

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 292 · prototype

```
const TMap<FGuid,TArray<FGuid>> & FCollectionContainerCache::GetCachedHierarchy(FCollectionScopeLock &) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938463)

Комментарий исходника

```
Access the CachedHierarchy map, asserting that it is up-to-date.
The collection container must be read-locked.
```

<a id="sym-938446"></a>

## FCollectionContainerCache::GetCachedColors

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 298 · prototype

```
const TArray<FLinearColor> & FCollectionContainerCache::GetCachedColors(FCollectionScopeLock &) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938464)

Комментарий исходника

```
Access the CachedColors array, asserting that it is up-to-date 
The collection container must be read-locked.
```

<a id="sym-938447"></a>

## FCollectionContainerCache::RecursionHelper_DoWork

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 312 · prototype

```
void FCollectionContainerCache::RecursionHelper_DoWork(FCollectionScopeLock &,const FCollectionNameType & InCollectionKey,const ECollectionRecursionFlags::Flags InRecursionMode,FRecursiveWorkerFunc InWorkerFunc) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938458)

Комментарий исходника

```
Perform a recursive operation on the given collection and optionally its parents and children.
The collection container must be read-locked and UpdateCaches must be called for names and hierarchy.
```

<a id="sym-938448"></a>

## FCollectionContainerCache::RecursionHelper_DoWorkOnParents

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 333 · prototype

```
ERecursiveWorkerFlowControl FCollectionContainerCache::RecursionHelper_DoWorkOnParents(FCollectionScopeLock &,const FCollectionNameType & InCollectionKey,FRecursiveWorkerFunc InWorkerFunc) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938459)

<a id="sym-938449"></a>

## FCollectionContainerCache::RecursionHelper_DoWorkOnChildren

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 334 · prototype

```
ERecursiveWorkerFlowControl FCollectionContainerCache::RecursionHelper_DoWorkOnChildren(FCollectionScopeLock &,const FCollectionNameType & InCollectionKey,FRecursiveWorkerFunc InWorkerFunc) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938460)

<a id="sym-938450"></a>

## FCollectionContainerCache::FCollectionContainerCache

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 337 · function

```
FCollectionContainerCache::FCollectionContainerCache(TMap<FCollectionNameType,TSharedRef<FCollection>> * InAvailableCollections)
```

AST · строки 337–340

```
338 Инициализирует — : AvailableCollections(InAvailableCollections)
339 Пустое тело функции.
```

<a id="sym-938451"></a>

## FCollectionContainerCache::HandleCollectionAdded

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 342 · function

```
void FCollectionContainerCache::HandleCollectionAdded(FCollectionScopeLock_Write &)
```

AST · строки 342–345

```
344 Обновляет DirtyFlags операцией |= с ECollectionCacheFlags::Names
```

<a id="sym-938452"></a>

## FCollectionContainerCache::HandleCollectionRemoved

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 347 · function

```
void FCollectionContainerCache::HandleCollectionRemoved(FCollectionScopeLock_Write &)
```

AST · строки 347–350

```
349 Обновляет DirtyFlags операцией |= с ECollectionCacheFlags::All
```

<a id="sym-938453"></a>

## FCollectionContainerCache::HandleCollectionChanged

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 352 · function

```
void FCollectionContainerCache::HandleCollectionChanged(FCollectionScopeLock_Write &)
```

AST · строки 352–355

```
354 Обновляет DirtyFlags операцией |= с ECollectionCacheFlags::Objects | ECollectionCacheFlags::Hierarchy | ECollectionCacheFlags::Colors
```

<a id="sym-938454"></a>

## FCollectionContainerCache::UpdateCaches

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 357 · function

```
bool FCollectionContainerCache::UpdateCaches(FCollectionScopeLock_RW & InGuard,ECollectionCacheFlags ToUpdate)
```

AST · строки 357–503

```
360 Если (EnumHasAnyFlags(ToUpdate, ECollectionCacheFlags::Hierarchy | ECollectionCacheFlags::Objects))
362   Обновляет ToUpdate операцией |= с ECollectionCacheFlags::Names
366 Если (EnumHasAnyFlags(ToUpdate, ECollectionCacheFlags::Objects))
368   Обновляет ToUpdate операцией |= с ECollectionCacheFlags::Hierarchy
371 Если (EnumHasAnyFlags(DirtyFlags, ToUpdate))
373   Если (!InGuard.PromoteInterruptible())
377     Возвращает false
381 Если (!EnumHasAnyFlags(DirtyFlags, ToUpdate))
384   Возвращает true
388 Записывает в ToUpdate значение ToUpdate & DirtyFlags
389 Объявляет — const double CacheStartTime = FPlatformTime::Seconds();
391 Если (EnumHasAllFlags(ToUpdate, ECollectionCacheFlags::Names))
393   Вызывает CachedCollectionNamesFromGuids_Internal.Reset()
394   Вызывает EnumRemoveFlags(DirtyFlags, ECollectionCacheFlags::Names)
395   Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : *AvailableCollections)
397     Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
398     Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
400     Вызывает CachedCollectionNamesFromGuids_Internal.Add(Collection->GetCollectionGuid(), CollectionKey)
404 Если (EnumHasAllFlags(ToUpdate, ECollectionCacheFlags::Hierarchy))
406   Вызывает CachedHierarchy_Internal.Reset()
407   Вызывает EnumRemoveFlags(DirtyFlags, ECollectionCacheFlags::Hierarchy)
408   Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = GetCachedCollectionNamesFromGuids(InGuard);
410   Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : *AvailableCollections)
412     Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
413     Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
416     Объявляет — const FGuid& ParentCollectionGuid = Collection->GetParentCollectionGuid();
417     Если (CachedCollectionNamesFromGuids.Contains(ParentCollectionGuid))
419       Объявляет — TArray<FGuid>& CollectionChildren = CachedHierarchy_Internal.FindOrAdd(ParentCollectionGuid);
420       Вызывает CollectionChildren.AddUnique(Collection->GetCollectionGuid())
425 Если (EnumHasAllFlags(ToUpdate, ECollectionCacheFlags::Objects))
427   Вызывает CachedObjects_Internal.Reset()
428   Вызывает EnumRemoveFlags(DirtyFlags, ECollectionCacheFlags::Objects)
430   Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : *AvailableCollections)
432     Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
433     Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
434     Объявляет — const TSet<FSoftObjectPath>& ObjectsInCollection = Collection->GetObjectSet();
436     Если (ObjectsInCollection.Num() == 0)
438       Переходит к следующей итерации — continue;
441     Объявляет — auto RebuildCachedObjectsWorker = [CachedObjects_Internal=&CachedObjects_Internal, &ObjectsInCollection] (const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> ERecursiveWorkerFlowControl { // The worker reason will tell us why this collection is being processed (eg, because it is a parent of the collection we told it to DoWork on), // however, the reason this object exists in that parent collection is because a child collection contains it, and this is the reason we need // to put into the FObjectCollectionInfo, since that's what we'll test against later when we do the "do my children contain this object"? test // That's why we flip the reason logic here... ECollectionRecursionFlags::Flag ReasonObjectInCollection = InReason; switch (InReason) { case ECollectionRecursionFlags::Parents: ReasonObjectInCollection = ECollectionRecursionFlags::Children; break; case ECollectionRecursionFlags::Children: ReasonObjectInCollection = ECollectionRecursionFlags::Parents; break; default: break; } for (const FSoftObjectPath& ObjectPath : ObjectsInCollection) { TArray<FObjectCollectionInfo>& ObjectCollectionInfos = CachedObjects_Internal->FindOrAdd(ObjectPath); FObjectCollectionInfo* ObjectInfoPtr = ObjectCollectionInfos.FindByPredicate([InCollectionKey](FObjectCollectionInfo& InCollectionInfo) { return InCollectionInfo.CollectionKey == InCollectionKey; }); if (ObjectInfoPtr) { ObjectInfoPtr->Reason |= ReasonObjectInCollection; } else { ObjectCollectionInfos.Add(FObjectCollectionInfo(InCollectionKey, ReasonObjectInCollection)); } } return ERecursiveWorkerFlowControl::Continue; };
478     Вызывает RecursionHelper_DoWork(InGuard, CollectionKey, ECollectionRecursionFlags::All, RebuildCachedObjectsWorker)
483 Если (EnumHasAllFlags(ToUpdate, ECollectionCacheFlags::Colors))
485   Вызывает CachedColors_Internal.Reset()
486   Вызывает EnumRemoveFlags(DirtyFlags, ECollectionCacheFlags::Colors)
487   Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : *AvailableCollections)
489     Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
491     Если (const TOptional<FLinearColor> CollectionColor = Collection->GetCollectionColor())
493       Вызывает CachedColors_Internal.Add(CollectionColor.GetValue())
496     Вызывает Algo::SortBy(CachedColors_Internal, [](FLinearColor Color) { return GetTypeHash(Color); })
497     Вызывает CachedColors_Internal.SetNum(Algo::Unique(CachedColors_Internal))
501 Вызывает UE_LOGF(LogCollectionManager, Verbose, "Rebuilt caches for %d collections in in %0.6f seconds", AvailableCollections->Num(), FPlatformTime::Seconds() - CacheStartTime)
502 Возвращает true
```

<a id="sym-938455"></a>

## FCollectionContainerCache::UpdateCaches::__anon97360bba0102

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 443 · function

```
ERecursiveWorkerFlowControl FCollectionContainerCache::UpdateCaches::__anon97360bba0102(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 443–475

```
441 Захват лямбды — [CachedObjects_Internal=&CachedObjects_Internal, &ObjectsInCollection]
448 Объявляет — ECollectionRecursionFlags::Flag ReasonObjectInCollection = InReason;
449 Выбор ветви — switch (InReason)
451   Ветка ECollectionRecursionFlags::Parents
452     Записывает в ReasonObjectInCollection значение ECollectionRecursionFlags::Children
453     Выходит из ближайшего цикла или switch — break;
454   Ветка ECollectionRecursionFlags::Children
455     Записывает в ReasonObjectInCollection значение ECollectionRecursionFlags::Parents
456     Выходит из ближайшего цикла или switch — break;
457   Ветка default
458     Выходит из ближайшего цикла или switch — break;
461 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectsInCollection)
463   Объявляет — TArray<FObjectCollectionInfo>& ObjectCollectionInfos = CachedObjects_Internal->FindOrAdd(ObjectPath);
464   Объявляет — FObjectCollectionInfo* ObjectInfoPtr = ObjectCollectionInfos.FindByPredicate([InCollectionKey](FObjectCollectionInfo& InCollectionInfo) { return InCollectionInfo.CollectionKey == InCollectionKey; });
465   Если (ObjectInfoPtr)
467     Обновляет ObjectInfoPtr->Reason операцией |= с ReasonObjectInCollection
469   Иначе
471     Вызывает ObjectCollectionInfos.Add(FObjectCollectionInfo(InCollectionKey, ReasonObjectInCollection))
474 Возвращает ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938456"></a>

## FCollectionContainerCache::UpdateCaches::__anon97360bba0102::__anon97360bba0202

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 464 · function

```
FCollectionContainerCache::UpdateCaches::__anon97360bba0102::__anon97360bba0202(FObjectCollectionInfo& InCollectionInfo)
```

Лямбда AST · строки 464–464

```
464 Захват лямбды — [InCollectionKey]
464 Возвращает InCollectionInfo.CollectionKey == InCollectionKey
```

<a id="sym-938457"></a>

## FCollectionContainerCache::UpdateCaches::__anon97360bba0302

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 496 · function

```
FCollectionContainerCache::UpdateCaches::__anon97360bba0302(FLinearColor Color)
```

Лямбда AST · строки 496–496

```
496 Захват лямбды — []
496 Возвращает GetTypeHash(Color)
```

<a id="sym-938458"></a>

## FCollectionContainerCache::RecursionHelper_DoWork

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 505 · function

```
void FCollectionContainerCache::RecursionHelper_DoWork(FCollectionScopeLock & Guard,const FCollectionNameType & InCollectionKey,const ECollectionRecursionFlags::Flags InRecursionMode,FRecursiveWorkerFunc InWorkerFunc) const
```

AST · строки 505–526

```
510 Вызывает checkf(!EnumHasAnyFlags(DirtyFlags, ECollectionCacheFlags::RecursionWorker), TEXT("Collection cache must be updated with RecursionWorker flags before recursing through hierarchy."))
512 Если ((InRecursionMode & ECollectionRecursionFlags::Self) && InWorkerFunc(InCollectionKey, ECollectionRecursionFlags::Self) == ERecursiveWorkerFlowControl::Stop)
514   Завершает вызов без значения
517 Если ((InRecursionMode & ECollectionRecursionFlags::Parents) && RecursionHelper_DoWorkOnParents(Guard, InCollectionKey, InWorkerFunc) == ERecursiveWorkerFlowControl::Stop)
519   Завершает вызов без значения
522 Если ((InRecursionMode & ECollectionRecursionFlags::Children) && RecursionHelper_DoWorkOnChildren(Guard, InCollectionKey, InWorkerFunc) == ERecursiveWorkerFlowControl::Stop)
524   Завершает вызов без значения
```

<a id="sym-938459"></a>

## FCollectionContainerCache::RecursionHelper_DoWorkOnParents

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 528 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainerCache::RecursionHelper_DoWorkOnParents(FCollectionScopeLock & Guard,const FCollectionNameType & InCollectionKey,FRecursiveWorkerFunc InWorkerFunc) const
```

AST · строки 528–547

```
531 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
532 Если (CollectionRefPtr)
534   Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = GetCachedCollectionNamesFromGuids(Guard);
536   Объявляет — const FCollectionNameType* const ParentCollectionKeyPtr = CachedCollectionNamesFromGuids.Find((*CollectionRefPtr)->GetParentCollectionGuid());
537   Если (ParentCollectionKeyPtr)
539     Если (InWorkerFunc(*ParentCollectionKeyPtr, ECollectionRecursionFlags::Parents) == ERecursiveWorkerFlowControl::Stop || RecursionHelper_DoWorkOnParents(Guard, *ParentCollectionKeyPtr, InWorkerFunc) == ERecursiveWorkerFlowControl::Stop)
541       Возвращает ERecursiveWorkerFlowControl::Stop
546 Возвращает ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938460"></a>

## FCollectionContainerCache::RecursionHelper_DoWorkOnChildren

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 549 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainerCache::RecursionHelper_DoWorkOnChildren(FCollectionScopeLock & Guard,const FCollectionNameType & InCollectionKey,FRecursiveWorkerFunc InWorkerFunc) const
```

AST · строки 549–577

```
552 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
553 Если (CollectionRefPtr)
555   Объявляет — const TMap<FGuid, TArray<FGuid>>& CachedHierarchy = GetCachedHierarchy(Guard);
557   Объявляет — const TArray<FGuid>* const ChildCollectionGuids = CachedHierarchy.Find((*CollectionRefPtr)->GetCollectionGuid());
558   Если (ChildCollectionGuids)
560     Перебор — for (const FGuid& ChildCollectionGuid : *ChildCollectionGuids)
562       Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = GetCachedCollectionNamesFromGuids(Guard);
564       Объявляет — const FCollectionNameType* const ChildCollectionKeyPtr = CachedCollectionNamesFromGuids.Find(ChildCollectionGuid);
565       Если (ChildCollectionKeyPtr)
567         Если (InWorkerFunc(*ChildCollectionKeyPtr, ECollectionRecursionFlags::Children) == ERecursiveWorkerFlowControl::Stop || RecursionHelper_DoWorkOnChildren(Guard, *ChildCollectionKeyPtr, InWorkerFunc) == ERecursiveWorkerFlowControl::Stop)
569           Возвращает ERecursiveWorkerFlowControl::Stop
576 Возвращает ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938461"></a>

## FCollectionContainerCache::GetCachedCollectionNamesFromGuids

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 579 · function

```
const TMap<FGuid,FCollectionNameType> & FCollectionContainerCache::GetCachedCollectionNamesFromGuids(FCollectionScopeLock &) const
```

Границы Ctags · строки 579–583

```
581 Вызывает checkf(!EnumHasAnyFlags(DirtyFlags, ECollectionCacheFlags::Names), TEXT("Accessed guid->name map without updating cache"))
582 Возвращает CachedCollectionNamesFromGuids_Internal
```

<a id="sym-938462"></a>

## FCollectionContainerCache::GetCachedObjects

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 585 · function

```
const TMap<FSoftObjectPath,TArray<FObjectCollectionInfo>> & FCollectionContainerCache::GetCachedObjects(FCollectionScopeLock &) const
```

Границы Ctags · строки 585–589

```
587 Вызывает checkf(!EnumHasAnyFlags(DirtyFlags, ECollectionCacheFlags::Objects), TEXT("Accessd object->collection map without updating cache"))
588 Возвращает CachedObjects_Internal
```

<a id="sym-938463"></a>

## FCollectionContainerCache::GetCachedHierarchy

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 591 · function

```
const TMap<FGuid,TArray<FGuid>> & FCollectionContainerCache::GetCachedHierarchy(FCollectionScopeLock &) const
```

Границы Ctags · строки 591–595

```
593 Вызывает checkf(!EnumHasAnyFlags(DirtyFlags, ECollectionCacheFlags::Hierarchy), TEXT("Accessed collection hierarchy map without updating cache"))
594 Возвращает CachedHierarchy_Internal
```

<a id="sym-938464"></a>

## FCollectionContainerCache::GetCachedColors

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 597 · function

```
const TArray<FLinearColor> & FCollectionContainerCache::GetCachedColors(FCollectionScopeLock &) const
```

Границы Ctags · строки 597–601

```
599 Вызывает checkf(!EnumHasAnyFlags(DirtyFlags, ECollectionCacheFlags::Colors), TEXT("Accessed collection colors without updating cache"))
600 Возвращает CachedColors_Internal
```

<a id="sym-938465"></a>

## FCollectionContainer::FCollectionContainer

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 605 · function

```
FCollectionContainer::FCollectionContainer(FCollectionManager & InCollectionManager,const TSharedRef<ICollectionSource> & InCollectionSource)
```

AST · строки 605–636

```
606 Инициализирует — : CollectionManager(&InCollectionManager) , CollectionSource(InCollectionSource) , ReadOnlyFlags(0) , bIsHidden(false) , CollectionCache(MakePimpl<FCollectionContainerCache>(&AvailableCollections))
612 Вызывает LoadCollections()
615 Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
617   Объявляет — const FString& CollectionFolder = CollectionSource->GetCollectionFolder(static_cast<ECollectionShareType::Type>(CacheIdx));
619   Если (CollectionFolder.IsEmpty())
621     Переходит к следующей итерации — continue;
625   Если (!IFileManager::Get().MakeDirectory(*CollectionFolder, true))
627     Переходит к следующей итерации — continue;
630   Объявляет — DirectoryWatcher::FFileCacheConfig FileCacheConfig(FPaths::ConvertRelativePathToFull(CollectionFolder), FString());
631   Вызывает FileCacheConfig.DetectMoves(false)
632   Вызывает FileCacheConfig.RequireFileHashes(false)
634   Записывает в CollectionFileCaches[CacheIdx] значение MakeShareable(new DirectoryWatcher::FFileCache(FileCacheConfig))
```

<a id="sym-938466"></a>

## FCollectionContainer::~FCollectionContainer

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 638 · prototype

```
FCollectionContainer::~FCollectionContainer()
```

Явное объявление · строки 638–638

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938467"></a>

## FCollectionContainer::IsReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 640 · function

```
bool FCollectionContainer::IsReadOnly(ECollectionShareType::Type ShareType) const
```

AST · строки 640–645

```
642 Объявляет — FCollectionScopeLock_Read Guard(Lock);
644 Возвращает IsReadOnly(Guard, ShareType)
```

<a id="sym-938468"></a>

## FCollectionContainer::SetReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 647 · function

```
void FCollectionContainer::SetReadOnly(ECollectionShareType::Type ShareType,bool bReadOnly)
```

AST · строки 647–662

```
649 Вызывает check(ShareType <= ECollectionShareType::CST_All)
651 Объявляет — FCollectionScopeLock_Write Guard(Lock);
653 Объявляет — const uint8 ReadOnlyMask = GetReadOnlyMask(ShareType);
654 Если (bReadOnly)
656   Обновляет ReadOnlyFlags операцией |= с ReadOnlyMask
658 Иначе
660   Обновляет ReadOnlyFlags операцией &= с ~ReadOnlyMask
```

<a id="sym-938469"></a>

## FCollectionContainer::IsHidden

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 664 · function

```
bool FCollectionContainer::IsHidden() const
```

AST · строки 664–668

```
666 Объявляет — FCollectionScopeLock_Read Guard(Lock);
667 Возвращает bIsHidden
```

<a id="sym-938470"></a>

## FCollectionContainer::SetHidden

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 670 · function

```
void FCollectionContainer::SetHidden(bool bHidden)
```

AST · строки 670–684

```
673 Объявляет — FCollectionScopeLock_Write Guard(Lock);
675 Если (bIsHidden == bHidden)
677   Завершает вызов без значения
680 Записывает в bIsHidden значение bHidden
683 Вызывает IsHiddenChangedEvent.Broadcast(*this, bHidden)
```

<a id="sym-938471"></a>

## FCollectionContainer::HasCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 686 · function

```
bool FCollectionContainer::HasCollections() const
```

AST · строки 686–690

```
688 Объявляет — FCollectionScopeLock_Read Guard(Lock);
689 Возвращает AvailableCollections.Num() > 0
```

<a id="sym-938472"></a>

## FCollectionContainer::GetCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 692 · function

```
void FCollectionContainer::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

AST · строки 692–701

```
694 Объявляет — FCollectionScopeLock_Read Guard(Lock);
695 Вызывает OutCollections.Reserve(AvailableCollections.Num())
696 Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : AvailableCollections)
698   Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
699   Вызывает OutCollections.Add(CollectionKey)
```

<a id="sym-938473"></a>

## FCollectionContainer::GetCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 703 · function

```
void FCollectionContainer::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

AST · строки 703–713

```
705 Объявляет — FCollectionScopeLock_Read Guard(Lock);
706 Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
708   Если (AvailableCollections.Contains(FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx))))
710     Вызывает OutCollections.Add(FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx)))
```

<a id="sym-938474"></a>

## FCollectionContainer::GetCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 715 · function

```
void FCollectionContainer::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

AST · строки 715–726

```
717 Объявляет — FCollectionScopeLock_Read Guard(Lock);
718 Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : AvailableCollections)
720   Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
721   Если (ShareType == ECollectionShareType::CST_All || ShareType == CollectionKey.Type)
723     Вызывает CollectionNames.AddUnique(CollectionKey.Name)
```

<a id="sym-938475"></a>

## FCollectionContainer::GetRootCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 728 · function

```
void FCollectionContainer::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

AST · строки 728–746

```
730 Объявляет — FCollectionScopeLock_RW Guard(Lock);
731 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names)
732 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
734 Вызывает OutCollections.Reserve(AvailableCollections.Num())
735 Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : AvailableCollections)
737   Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
738   Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
741   Если (!CachedCollectionNamesFromGuids.Contains(Collection->GetParentCollectionGuid()))
743     Вызывает OutCollections.Add(CollectionKey)
```

<a id="sym-938476"></a>

## FCollectionContainer::GetRootCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 748 · function

```
void FCollectionContainer::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

AST · строки 748–768

```
750 Объявляет — FCollectionScopeLock_RW Guard(Lock);
751 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names)
752 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
754 Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : AvailableCollections)
756   Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
757   Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
759   Если (ShareType == ECollectionShareType::CST_All || ShareType == CollectionKey.Type)
762     Если (!CachedCollectionNamesFromGuids.Contains(Collection->GetParentCollectionGuid()))
764       Вызывает CollectionNames.AddUnique(CollectionKey.Name)
```

<a id="sym-938477"></a>

## FCollectionContainer::GetChildCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 770 · function

```
void FCollectionContainer::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

AST · строки 770–805

```
772 Объявляет — FCollectionScopeLock_RW Guard(Lock);
773 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names | ECollectionCacheFlags::Hierarchy)
775 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
776 Объявляет — const TMap<FGuid, TArray<FGuid>>& CachedHierarchy = CollectionCache->GetCachedHierarchy(Guard);
778 Объявляет — const int32 Start = ShareType == ECollectionShareType::CST_All ? 0 : int32(ShareType);
779 Объявляет — const int32 End = ShareType == ECollectionShareType::CST_All ? int32(ECollectionShareType::CST_All) : int32(ShareType) + 1;
781 Цикл — for (int32 CacheIdx = Start; CacheIdx < End; ++CacheIdx)
783   Объявляет — FCollectionNameType CollectionKey{ CollectionName, ECollectionShareType::Type(CacheIdx) };
784   Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
785   Если (!CollectionRefPtr)
787     Переходит к следующей итерации — continue;
790   Объявляет — const TArray<FGuid>* ChildCollectionGuids = CachedHierarchy.Find((*CollectionRefPtr)->GetCollectionGuid());
791   Если (!ChildCollectionGuids)
793     Переходит к следующей итерации — continue;
796   Перебор — for (const FGuid& ChildCollectionGuid : *ChildCollectionGuids)
798     Объявляет — const FCollectionNameType* const ChildCollectionKeyPtr = CachedCollectionNamesFromGuids.Find(ChildCollectionGuid);
799     Если (ChildCollectionKeyPtr)
801       Вызывает OutCollections.Add(*ChildCollectionKeyPtr)
804 Операция — ;
```

<a id="sym-938478"></a>

## FCollectionContainer::GetChildCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 807 · function

```
void FCollectionContainer::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

AST · строки 807–841

```
809 Объявляет — FCollectionScopeLock_RW Guard(Lock);
810 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names | ECollectionCacheFlags::Hierarchy)
811 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
812 Объявляет — const TMap<FGuid, TArray<FGuid>>& CachedHierarchy = CollectionCache->GetCachedHierarchy(Guard);
814 Объявляет — const int32 Start = ShareType == ECollectionShareType::CST_All ? 0 : int32(ShareType);
815 Объявляет — const int32 End = ShareType == ECollectionShareType::CST_All ? int32(ECollectionShareType::CST_All) : int32(ShareType) + 1;
817 Цикл — for (int32 CacheIdx = Start; CacheIdx < End; ++CacheIdx)
819   Объявляет — FCollectionNameType CollectionKey{ CollectionName, ECollectionShareType::Type(CacheIdx) };
820   Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
821   Если (!CollectionRefPtr)
823     Переходит к следующей итерации — continue;
826   Объявляет — const TArray<FGuid>* ChildCollectionGuids = CachedHierarchy.Find((*CollectionRefPtr)->GetCollectionGuid());
827   Если (!ChildCollectionGuids)
829     Переходит к следующей итерации — continue;
832   Перебор — for (const FGuid& ChildCollectionGuid : *ChildCollectionGuids)
834     Объявляет — const FCollectionNameType* const ChildCollectionKeyPtr = CachedCollectionNamesFromGuids.Find(ChildCollectionGuid);
835     Если (ChildCollectionKeyPtr && (ChildShareType == ECollectionShareType::CST_All || ChildShareType == ChildCollectionKeyPtr->Type))
837       Вызывает CollectionNames.AddUnique(ChildCollectionKeyPtr->Name)
840 Операция — ;
```

<a id="sym-938479"></a>

## FCollectionContainer::GetParentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 843 · function

```
TOptional<FCollectionNameType> FCollectionContainer::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

AST · строки 843–860

```
845 Объявляет — FCollectionScopeLock_RW Guard(Lock);
846 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(FCollectionNameType(CollectionName, ShareType));
847 Если (!CollectionRefPtr)
849   Возвращает TOptional<FCollectionNameType>()
852 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names)
853 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
854 Объявляет — const FCollectionNameType* const ParentCollectionKeyPtr = CachedCollectionNamesFromGuids.Find((*CollectionRefPtr)->GetParentCollectionGuid());
855 Если (ParentCollectionKeyPtr)
857   Возвращает *ParentCollectionKeyPtr
859 Возвращает TOptional<FCollectionNameType>()
```

<a id="sym-938480"></a>

## FCollectionContainer::CollectionExists

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 862 · function

```
bool FCollectionContainer::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

AST · строки 862–866

```
864 Объявляет — FCollectionScopeLock_Read Guard(Lock);
865 Возвращает CollectionExists_Locked(Guard, CollectionName, ShareType)
```

<a id="sym-938481"></a>

## FCollectionContainer::CollectionExists_Locked

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 868 · function

```
bool FCollectionContainer::CollectionExists_Locked(FCollectionScopeLock &,FName CollectionName,ECollectionShareType::Type ShareType) const
```

AST · строки 868–889

```
870 Если (ShareType == ECollectionShareType::CST_All)
873   Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
875     Если (AvailableCollections.Contains(FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx))))
878       Возвращает true
883   Возвращает false
885 Иначе
887   Возвращает AvailableCollections.Contains(FCollectionNameType(CollectionName, ShareType))
```

<a id="sym-938482"></a>

## FCollectionContainer::GetAssetsInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 891 · function

```
bool FCollectionContainer::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & AssetsPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 891–922

```
893 Объявляет — FCollectionScopeLock_RW Guard(Lock);
894 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker)
895 Объявляет — bool bFoundAssets = false;
897 Объявляет — auto GetAssetsInCollectionWorker = [AvailableCollections=&AvailableCollections, &AssetsPaths, &bFoundAssets](const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey); if (CollectionRefPtr) { (*CollectionRefPtr)->GetAssetsInCollection(AssetsPaths); bFoundAssets = true; } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
908 Если (ShareType == ECollectionShareType::CST_All)
911   Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
913     Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx)), RecursionMode, GetAssetsInCollectionWorker)
916 Иначе
918   Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ShareType), RecursionMode, GetAssetsInCollectionWorker)
921 Возвращает bFoundAssets
```

<a id="sym-938483"></a>

## FCollectionContainer::GetAssetsInCollection::__anon97360bba0402

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 898 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::GetAssetsInCollection::__anon97360bba0402(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 898–906

```
897 Захват лямбды — [AvailableCollections=&AvailableCollections, &AssetsPaths, &bFoundAssets]
899 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
900 Если (CollectionRefPtr)
902   Вызывает (*CollectionRefPtr)->GetAssetsInCollection(AssetsPaths)
903   Записывает в bFoundAssets значение true
905 Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938484"></a>

## FCollectionContainer::GetClassesInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 924 · function

```
bool FCollectionContainer::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 924–955

```
926 Объявляет — FCollectionScopeLock_RW Guard(Lock);
927 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker)
928 Объявляет — bool bFoundClasses = false;
930 Объявляет — auto GetClassesInCollectionWorker = [AvailableCollections=&AvailableCollections, &ClassPaths, &bFoundClasses](const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey); if (CollectionRefPtr) { (*CollectionRefPtr)->GetClassesInCollection(ClassPaths); bFoundClasses = true; } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
941 Если (ShareType == ECollectionShareType::CST_All)
944   Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
946     Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx)), RecursionMode, GetClassesInCollectionWorker)
949 Иначе
951   Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ShareType), RecursionMode, GetClassesInCollectionWorker)
954 Возвращает bFoundClasses
```

<a id="sym-938485"></a>

## FCollectionContainer::GetClassesInCollection::__anon97360bba0502

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 931 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::GetClassesInCollection::__anon97360bba0502(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 931–939

```
930 Захват лямбды — [AvailableCollections=&AvailableCollections, &ClassPaths, &bFoundClasses]
932 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
933 Если (CollectionRefPtr)
935   Вызывает (*CollectionRefPtr)->GetClassesInCollection(ClassPaths)
936   Записывает в bFoundClasses значение true
938 Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938486"></a>

## FCollectionContainer::GetObjectsInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 957 · function

```
bool FCollectionContainer::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 957–988

```
959 Объявляет — FCollectionScopeLock_RW Guard(Lock);
960 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker)
961 Объявляет — bool bFoundObjects = false;
963 Объявляет — auto GetObjectsInCollectionWorker = [AvailableCollections=&AvailableCollections, &ObjectPaths, &bFoundObjects](const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey); if (CollectionRefPtr) { (*CollectionRefPtr)->GetObjectsInCollection(ObjectPaths); bFoundObjects = true; } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
974 Если (ShareType == ECollectionShareType::CST_All)
977   Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
979     Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ECollectionShareType::Type(CacheIdx)), RecursionMode, GetObjectsInCollectionWorker)
982 Иначе
984   Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ShareType), RecursionMode, GetObjectsInCollectionWorker)
987 Возвращает bFoundObjects
```

<a id="sym-938487"></a>

## FCollectionContainer::GetObjectsInCollection::__anon97360bba0602

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 964 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::GetObjectsInCollection::__anon97360bba0602(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 964–972

```
963 Захват лямбды — [AvailableCollections=&AvailableCollections, &ObjectPaths, &bFoundObjects]
965 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
966 Если (CollectionRefPtr)
968   Вызывает (*CollectionRefPtr)->GetObjectsInCollection(ObjectPaths)
969   Записывает в bFoundObjects значение true
971 Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938488"></a>

## FCollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 990 · function

```
void FCollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 990–1007

```
992 Объявляет — FCollectionScopeLock_RW Guard(Lock);
993 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects)
994 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
996 Объявляет — const TArray<FObjectCollectionInfo>* ObjectCollectionInfosPtr = CachedObjects.Find(ObjectPath);
997 Если (ObjectCollectionInfosPtr)
999   Перебор — for (const FObjectCollectionInfo& ObjectCollectionInfo : *ObjectCollectionInfosPtr)
1001     Если ((ShareType == ECollectionShareType::CST_All || ShareType == ObjectCollectionInfo.CollectionKey.Type) && (RecursionMode & ObjectCollectionInfo.Reason) != 0)
1003       Вызывает OutCollectionNames.Add(ObjectCollectionInfo.CollectionKey.Name)
```

<a id="sym-938489"></a>

## FCollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1009 · function

```
void FCollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 1009–1027

```
1011 Объявляет — FCollectionScopeLock_RW Guard(Lock);
1012 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects)
1013 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
1015 Объявляет — const TArray<FObjectCollectionInfo>* ObjectCollectionInfosPtr = CachedObjects.Find(ObjectPath);
1016 Если (ObjectCollectionInfosPtr)
1018   Вызывает OutCollections.Reserve(OutCollections.Num() + ObjectCollectionInfosPtr->Num())
1019   Перебор — for (const FObjectCollectionInfo& ObjectCollectionInfo : *ObjectCollectionInfosPtr)
1021     Если ((RecursionMode & ObjectCollectionInfo.Reason) != 0)
1023       Вызывает OutCollections.Add(ObjectCollectionInfo.CollectionKey)
```

<a id="sym-938490"></a>

## FCollectionContainer::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1029 · function

```
void FCollectionContainer::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode) const
```

AST · строки 1029–1050

```
1031 Объявляет — FCollectionScopeLock_RW Guard(Lock);
1032 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects)
1033 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
1035 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
1037   Объявляет — const TArray<FObjectCollectionInfo>* ObjectCollectionInfosPtr = CachedObjects.Find(ObjectPath);
1038   Если (ObjectCollectionInfosPtr)
1040     Перебор — for (const FObjectCollectionInfo& ObjectCollectionInfo : *ObjectCollectionInfosPtr)
1042       Если ((RecursionMode & ObjectCollectionInfo.Reason) != 0)
1044         Объявляет — TArray<FSoftObjectPath>& MatchedObjects = OutCollectionsAndMatchedObjects.FindOrAdd(ObjectCollectionInfo.CollectionKey);
1045         Вызывает MatchedObjects.Add(ObjectPath)
```

<a id="sym-938491"></a>

## FCollectionContainer::GetCollectionsStringForObject

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1052 · function

```
FString FCollectionContainer::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode,bool bFullPaths) const
```

AST · строки 1052–1095

```
1054 Объявляет — FCollectionScopeLock_RW Guard(Lock);
1055 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects | ECollectionCacheFlags::RecursionWorker)
1056 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
1058 Объявляет — const TArray<FObjectCollectionInfo>* ObjectCollectionInfosPtr = CachedObjects.Find(ObjectPath);
1059 Если (ObjectCollectionInfosPtr)
1061   Объявляет — TArray<FString> CollectionNameStrings;
1062   Объявляет — TArray<FString> CollectionPathStrings;
1064   Объявляет — auto GetCollectionsStringForObjectWorker = [&CollectionPathStrings](const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { CollectionPathStrings.Insert(InCollectionKey.Name.ToString(), 0); return FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
1070   Перебор — for (const FObjectCollectionInfo& ObjectCollectionInfo : *ObjectCollectionInfosPtr)
1072     Если ((ShareType == ECollectionShareType::CST_All || ShareType == ObjectCollectionInfo.CollectionKey.Type) && (RecursionMode & ObjectCollectionInfo.Reason) != 0)
1074       Если (bFullPaths)
1076         Вызывает CollectionPathStrings.Reset()
1077         Вызывает CollectionCache->RecursionHelper_DoWork(Guard, ObjectCollectionInfo.CollectionKey, ECollectionRecursionFlags::SelfAndParents, GetCollectionsStringForObjectWorker)
1078         Вызывает CollectionNameStrings.Add(FString::Join(CollectionPathStrings, TEXT("/")))
1080       Иначе
1082         Вызывает CollectionNameStrings.Add(ObjectCollectionInfo.CollectionKey.Name.ToString())
1087   Если (CollectionNameStrings.Num() > 0)
1089     Вызывает CollectionNameStrings.Sort()
1090     Возвращает FString::Join(CollectionNameStrings, TEXT(", "))
1094 Возвращает FString()
```

<a id="sym-938492"></a>

## FCollectionContainer::GetCollectionsStringForObject::__anon97360bba0702

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1065 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::GetCollectionsStringForObject::__anon97360bba0702(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 1065–1068

```
1064 Захват лямбды — [&CollectionPathStrings]
1066 Вызывает CollectionPathStrings.Insert(InCollectionKey.Name.ToString(), 0)
1067 Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938493"></a>

## FCollectionContainer::MakeCollectionPath

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1097 · function

```
FString FCollectionContainer::MakeCollectionPath(FName CollectionName,ECollectionShareType::Type ShareType) const
```

AST · строки 1097–1107

```
1099 Если (ShareType == ECollectionShareType::CST_All)
1101   Возвращает FString::Printf(TEXT("/%s/%s"), *CollectionSource->GetName().ToString(), *CollectionName.ToString())
1103 Иначе
1105   Возвращает FString::Printf(TEXT("/%s/%s/%s"), *CollectionSource->GetName().ToString(), ECollectionShareType::ToString(ShareType), *CollectionName.ToString())
```

<a id="sym-938494"></a>

## FCollectionContainer::CreateUniqueCollectionName

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1109 · function

```
void FCollectionContainer::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

AST · строки 1109–1129

```
1111 Объявляет — FCollectionScopeLock_Read Guard(Lock);
1112 Объявляет — int32 IntSuffix = 1;
1113 Объявляет — bool CollectionAlreadyExists = false;
1114 Тело цикла — do
1116   Если (IntSuffix <= 1)
1118     Записывает в OutCollectionName значение BaseName
1120   Иначе
1122     Записывает в OutCollectionName значение *FString::Printf(TEXT("%s%d"), *BaseName.ToString(), IntSuffix)
1125   Записывает в CollectionAlreadyExists значение CollectionExists_Locked(Guard, OutCollectionName, ShareType)
1126   Операция — ++IntSuffix
1114 Условие продолжения — (CollectionAlreadyExists)
```

<a id="sym-938495"></a>

## FCollectionContainer::IsValidCollectionName

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1131 · function

```
bool FCollectionContainer::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError) const
```

AST с фрагментами · строки 1131–1174

```
1134 Если (CollectionName.Len() >= NAME_SIZE)
1136   Если (OutError)
1138     Записывает в *OutError значение FText::Format(LOCTEXT("Error_CollectionNameTooLong","This collection name is too long ({0} characters), the maximum is {1}. Please choose a shorter name. Collection name: {2}"), FText::AsNumber(CollectionName.Len()), FText::AsNumber(NAME_SIZE), FText::FromString(CollectionName))
1141   Возвращает false
1144 Объявляет — const FName CollectionNameFinal = *CollectionName;
1147 Если (CollectionNameFinal.IsNone())
1149   Если (OutError)
1151     Записывает в *OutError значение LOCTEXT("Error_CollectionNameEmptyOrNone", "This collection name cannot be empty or 'None'.")
1153   Возвращает false
1157 Если (!CollectionNameFinal.IsValidXName(INVALID_OBJECTNAME_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, OutError))
1159   Возвращает false
1164 Если (CollectionExists(CollectionNameFinal, ShareType))
1166   Если (OutError)
1168     Записывает в *OutError значение FText::Format(LOCTEXT("Error_CollectionAlreadyExists", "A collection already exists with the name '{0}'."), FText::FromName(CollectionNameFinal))
1170   Возвращает false
1173 Возвращает true
```

<a id="sym-938496"></a>

## FCollectionContainer::CreateCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1176 · function

```
bool FCollectionContainer::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError)
```

AST · строки 1176–1239

```
1178 Если (!ensure(ShareType < ECollectionShareType::CST_All))
1181   Если (OutError)
1183     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1185   Возвращает false
1188 Если (!IsValidCollectionName(CollectionName.ToString(), ShareType, OutError))
1190   Возвращает false
1194 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1196 Если (!ValidateWritable(Guard, ShareType, OutError))
1198   Возвращает false
1202 Объявляет — const bool bUseSCC = ShouldUseSCC(ShareType);
1203 Объявляет — const FString CollectionFilename = GetCollectionFilename(CollectionName, ShareType);
1206 Объявляет — FText UnusedError;
1207 Объявляет — bool bFilenameValid = FFileHelper::IsFilenameValidForSaving(CollectionName.ToString(), OutError ? *OutError : UnusedError);
1208 Если (!bFilenameValid)
1210   Возвращает false
1213 Объявляет — TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(CollectionFilename, bUseSCC, StorageMode));
1214 Если (!AddCollection(Guard, NewCollection, ShareType))
1217   Если (OutError)
1219     Записывает в *OutError значение LOCTEXT("Error_AlreadyExists", "The collection already exists.")
1221   Возвращает false
1224 Объявляет — constexpr bool bForceCommitToRevisionControl = true;
1225 Если (!InternalSaveCollection(Guard, NewCollection, OutError, bForceCommitToRevisionControl))
1228   Вызывает RemoveCollection(Guard, NewCollection, ShareType)
1229   Возвращает false
1232 Вызывает CollectionFileCaches[ShareType]->IgnoreNewFile(NewCollection->GetSourceFilename())
1237 Вызывает CollectionCreatedEvent.Broadcast(*this, FCollectionNameType(CollectionName, ShareType))
1238 Возвращает true
```

<a id="sym-938497"></a>

## FCollectionContainer::RenameCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1241 · function

```
bool FCollectionContainer::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError)
```

AST · строки 1241–1317

```
1243 Объявляет — const FCollectionNameType OriginalCollectionKey(CurrentCollectionName, CurrentShareType);
1244 Объявляет — const FCollectionNameType NewCollectionKey(NewCollectionName, NewShareType);
1246 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1248 Если (!ValidateWritable(Guard, CurrentShareType, OutError) || !ValidateWritable(Guard, NewShareType, OutError))
1250   Возвращает false
1253 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(OriginalCollectionKey);
1254 Если (!CollectionRefPtr)
1257   Если (OutError)
1259     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1261   Возвращает false
1265 Объявляет — TSharedPtr<FCollection> NewCollection;
1267 Объявляет — const bool bUseSCC = ShouldUseSCC(NewShareType);
1268 Объявляет — const FString NewCollectionFilename = GetCollectionFilename(NewCollectionName, NewShareType);
1271 Записывает в NewCollection значение (*CollectionRefPtr)->Clone(NewCollectionFilename, bUseSCC, ECollectionCloneMode::Exact)
1272 Если (!AddCollection(Guard, NewCollection.ToSharedRef(), NewShareType))
1275   Если (OutError)
1277     Записывает в *OutError значение LOCTEXT("Error_AlreadyExists", "The collection already exists.")
1279   Возвращает false
1282 Объявляет — bool bForceCommitToRevisionControl = true;
1283 Если (!InternalSaveCollection(Guard, NewCollection.ToSharedRef(), OutError, bForceCommitToRevisionControl))
1286   Вызывает RemoveCollection(Guard, NewCollection.ToSharedRef(), NewShareType)
1287   Возвращает false
1293 Объявляет — FText UnusedError;
1294 Если ((*CollectionRefPtr)->DeleteSourceFile(OutError ? *OutError : UnusedError))
1296   Вызывает CollectionFileCaches[CurrentShareType]->IgnoreDeletedFile((*CollectionRefPtr)->GetSourceFilename())
1298   Вызывает RemoveCollection(Guard, *CollectionRefPtr, CurrentShareType)
1300 Иначе
1303   Вызывает NewCollection->DeleteSourceFile(OutError ? *OutError : UnusedError)
1304   Вызывает RemoveCollection(Guard, NewCollection.ToSharedRef(), NewShareType)
1305   Возвращает false
1309 Вызывает CollectionFileCaches[NewShareType]->IgnoreNewFile(NewCollection->GetSourceFilename())
1311 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1315 Вызывает CollectionRenamedEvent.Broadcast(*this, OriginalCollectionKey, NewCollectionKey)
1316 Возвращает true
```

<a id="sym-938498"></a>

## FCollectionContainer::ReparentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1319 · function

```
bool FCollectionContainer::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError)
```

AST · строки 1319–1425

```
1321 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1322 Объявляет — TOptional<FCollectionNameType> OldParentCollectionKey;
1323 Объявляет — TOptional<FCollectionNameType> NewParentCollectionKey;
1325 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1327 Если (!ValidateWritable(Guard, ShareType, OutError) || (!ParentCollectionName.IsNone() && !ValidateWritable(Guard, ParentShareType, OutError)))
1329   Возвращает false
1332 Вызывает verifyf(CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker), TEXT("UpdateCaches must be called within a write lock to guarantee subsequent usage to function as expected"))
1334 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1335 Если (!CollectionRefPtr)
1338   Если (OutError)
1340     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1342   Возвращает false
1345 Объявляет — const FGuid OldParentGuid = (*CollectionRefPtr)->GetParentCollectionGuid();
1346 Объявляет — FGuid NewParentGuid;
1348 Если (!ParentCollectionName.IsNone())
1351   Записывает в NewParentCollectionKey значение FCollectionNameType(ParentCollectionName, ParentShareType)
1352   Объявляет — TSharedRef<FCollection>* const ParentCollectionRefPtr = AvailableCollections.Find(NewParentCollectionKey.GetValue());
1353   Если (!ParentCollectionRefPtr)
1356     Если (OutError)
1358       Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1360     Возвращает false
1364   Если ((*ParentCollectionRefPtr)->GetCollectionVersion() < ECollectionVersion::AddedCollectionGuid)
1366     Объявляет — bool bForceCommitToRevisionControl = false;
1368     Если (InternalSaveCollection(Guard, *ParentCollectionRefPtr, OutError, bForceCommitToRevisionControl))
1370       Вызывает CollectionFileCaches[ParentShareType]->IgnoreFileModification((*ParentCollectionRefPtr)->GetSourceFilename())
1372     Иначе
1374       Возвращает false
1378   Если (!IsValidParentCollection_Locked(Guard, CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError))
1380     Возвращает false
1383   Записывает в NewParentGuid значение (*ParentCollectionRefPtr)->GetCollectionGuid()
1387 Если (OldParentGuid == NewParentGuid)
1389   Возвращает true
1392 Вызывает (*CollectionRefPtr)->SetParentCollectionGuid(NewParentGuid)
1395 Объявляет — bool bForceCommitToRevisionControl = false;
1396 Если (InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1398   Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1400 Иначе
1403   Вызывает (*CollectionRefPtr)->SetParentCollectionGuid(OldParentGuid)
1404   Возвращает false
1407 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1408 Вызывает verifyf(CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Names), TEXT("UpdateCaches must be called within a write lock to guarantee subsequent usage to function as expected"))
1412 Объявляет — const TMap<FGuid, FCollectionNameType>& CachedCollectionNamesFromGuids = CollectionCache->GetCachedCollectionNamesFromGuids(Guard);
1414 Объявляет — const FCollectionNameType* const OldParentCollectionKeyPtr = CachedCollectionNamesFromGuids.Find(OldParentGuid);
1415 Если (OldParentCollectionKeyPtr)
1417   Записывает в OldParentCollectionKey значение *OldParentCollectionKeyPtr
1423 Вызывает CollectionReparentedEvent.Broadcast(*this, CollectionKey, OldParentCollectionKey, NewParentCollectionKey)
1424 Возвращает true
```

<a id="sym-938499"></a>

## FCollectionContainer::DestroyCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1427 · function

```
bool FCollectionContainer::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

AST · строки 1427–1466

```
1429 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1431 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1433 Если (!ValidateWritable(Guard, ShareType, OutError))
1435   Возвращает false
1438 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1439 Если (!CollectionRefPtr)
1442   Если (OutError)
1444     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1446   Возвращает false
1449 Объявляет — FText UnusedError;
1450 Если ((*CollectionRefPtr)->DeleteSourceFile(OutError ? *OutError : UnusedError))
1452   Вызывает CollectionFileCaches[ShareType]->IgnoreDeletedFile((*CollectionRefPtr)->GetSourceFilename())
1454   Вызывает RemoveCollection(Guard, *CollectionRefPtr, ShareType)
1456 Иначе
1459   Возвращает false
1464 Вызывает CollectionDestroyedEvent.Broadcast(*this, CollectionKey)
1465 Возвращает true
```

<a id="sym-938500"></a>

## FCollectionContainer::AddToCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1468 · function

```
bool FCollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError)
```

AST · строки 1468–1471

```
1470 Возвращает AddToCollection(CollectionName, ShareType, MakeArrayView(&ObjectPath, 1), nullptr, OutError)
```

<a id="sym-938501"></a>

## FCollectionContainer::AddToCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1473 · function

```
bool FCollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded,FText * OutError)
```

AST · строки 1473–1558

```
1475 Если (OutNumAdded)
1477   Записывает в *OutNumAdded значение 0
1480 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1482 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1484 Если (!ValidateWritable(Guard, ShareType, OutError))
1486   Возвращает false
1489 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1490 Если (!CollectionRefPtr)
1493   Если (OutError)
1495     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1497   Возвращает false
1500 Если ((*CollectionRefPtr)->GetStorageMode() != ECollectionStorageMode::Static)
1502   Если (OutError)
1504     Записывает в *OutError значение LOCTEXT("Error_AddNeedsStaticCollection", "Objects can only be added to static collections.")
1506   Возвращает false
1509 Объявляет — int32 NumAdded = 0;
1510 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
1512   Если ((*CollectionRefPtr)->AddObjectToCollection(ObjectPath))
1514     Операция — NumAdded++
1518 Если (NumAdded > 0)
1520   Объявляет — constexpr bool bForceCommitToRevisionControl = false;
1521   Если (InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1523     Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1526     Если (OutNumAdded)
1528       Записывает в *OutNumAdded значение NumAdded
1531     Вызывает CollectionCache->HandleCollectionChanged(Guard)
1534   Иначе
1537     Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
1539       Вызывает (*CollectionRefPtr)->RemoveObjectFromCollection(ObjectPath)
1541     Возвращает false
1544 Иначе
1547   Если (OutError)
1549     Записывает в *OutError значение FText::Format(LOCTEXT("Error_AlreadyInCollection", "The selected {0}|plural(one=item,other=items) {0}|plural(one=has,other=have) already been added to '{1}'"), ObjectPaths.Num(), FText::FromName(CollectionName))
1551   Возвращает false
1556 Вызывает AssetsAddedToCollectionDelegate.Broadcast(*this, CollectionKey, ObjectPaths)
1557 Возвращает true
```

<a id="sym-938502"></a>

## FCollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1560 · function

```
bool FCollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError)
```

AST · строки 1560–1563

```
1562 Возвращает RemoveFromCollection(CollectionName, ShareType, MakeArrayView(&ObjectPath, 1), nullptr, OutError)
```

<a id="sym-938503"></a>

## FCollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1565 · function

```
bool FCollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved,FText * OutError)
```

AST · строки 1565–1645

```
1567 Если (OutNumRemoved)
1569   Записывает в *OutNumRemoved значение 0
1572 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1574 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1576 Если (!ValidateWritable(Guard, ShareType, OutError))
1578   Возвращает false
1581 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1582 Если (!CollectionRefPtr)
1585   Если (OutError)
1587     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1589   Возвращает false
1592 Если ((*CollectionRefPtr)->GetStorageMode() != ECollectionStorageMode::Static)
1594   Если (OutError)
1596     Записывает в *OutError значение LOCTEXT("Error_RemoveNeedsStaticCollection", "Objects can only be removed from static collections.")
1598   Возвращает false
1601 Объявляет — TArray<FSoftObjectPath> RemovedAssets;
1602 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
1604   Если ((*CollectionRefPtr)->RemoveObjectFromCollection(ObjectPath))
1606     Вызывает RemovedAssets.Add(ObjectPath)
1610 Если (RemovedAssets.Num() == 0)
1613   Если (OutError)
1615     Записывает в *OutError значение LOCTEXT("Error_NotInCollection", "None of the assets were in the collection.")
1617   Возвращает false
1620 Объявляет — constexpr bool bForceCommitToRevisionControl = false;
1621 Если (!InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1624   Перебор — for (const FSoftObjectPath& RemovedAssetName : RemovedAssets)
1626     Вызывает (*CollectionRefPtr)->AddObjectToCollection(RemovedAssetName)
1628   Возвращает false
1631 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1634 Если (OutNumRemoved)
1636   Записывает в *OutNumRemoved значение RemovedAssets.Num()
1639 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1643 Вызывает AssetsRemovedFromCollectionDelegate.Broadcast(*this, CollectionKey, ObjectPaths)
1644 Возвращает true
```

<a id="sym-938504"></a>

## FCollectionContainer::SetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1647 · function

```
bool FCollectionContainer::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError)
```

AST · строки 1647–1693

```
1649 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1651 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1653 Если (!ValidateWritable(Guard, ShareType, OutError))
1655   Возвращает false
1658 Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1659 Если (!CollectionRefPtr)
1662   Если (OutError)
1664     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1666   Возвращает false
1669 Если ((*CollectionRefPtr)->GetStorageMode() != ECollectionStorageMode::Dynamic)
1671   Если (OutError)
1673     Записывает в *OutError значение LOCTEXT("Error_SetNeedsDynamicCollection", "Search queries can only be set on dynamic collections.")
1675   Возвращает false
1678 Вызывает (*CollectionRefPtr)->SetDynamicQueryText(InQueryText)
1680 Объявляет — constexpr bool bForceCommitToRevisionControl = true;
1681 Если (!InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1683   Возвращает false
1685 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1686 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1690 Вызывает CollectionUpdatedEvent.Broadcast(*this, CollectionKey)
1691 Возвращает true
```

<a id="sym-938505"></a>

## FCollectionContainer::GetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1695 · function

```
bool FCollectionContainer::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError) const
```

AST · строки 1695–1731

```
1697 Если (!ensure(ShareType < ECollectionShareType::CST_All))
1700   Если (OutError)
1702     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1704   Возвращает false
1707 Объявляет — FCollectionScopeLock_Read Guard(Lock);
1708 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1709 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1710 Если (!CollectionRefPtr)
1713   Если (OutError)
1715     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1717   Возвращает false
1720 Если ((*CollectionRefPtr)->GetStorageMode() != ECollectionStorageMode::Dynamic)
1722   Если (OutError)
1724     Записывает в *OutError значение LOCTEXT("Error_GetNeedsDynamicCollection", "Search queries can only be got from dynamic collections.")
1726   Возвращает false
1729 Записывает в OutQueryText значение (*CollectionRefPtr)->GetDynamicQueryText()
1730 Возвращает true
```

<a id="sym-938506"></a>

## FCollectionContainer::TestDynamicQuery

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1733 · function

```
bool FCollectionContainer::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError) const
```

AST · строки 1733–1770

```
1735 Если (!ensure(ShareType < ECollectionShareType::CST_All))
1738   Если (OutError)
1740     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1742   Возвращает false
1745 Объявляет — FCollectionScopeLock_Read Guard(Lock);
1746 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1747 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1748 Если (!CollectionRefPtr)
1751   Если (OutError)
1753     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1755   Возвращает false
1758 Если ((*CollectionRefPtr)->GetStorageMode() != ECollectionStorageMode::Dynamic)
1760   Если (OutError)
1762     Записывает в *OutError значение LOCTEXT("Error_TestNeedsDynamicCollection", "Search queries can only be tested on dynamic collections.")
1764   Возвращает false
1767 Вызывает (*CollectionRefPtr)->PrepareDynamicQuery()
1768 Записывает в OutResult значение (*CollectionRefPtr)->TestDynamicQuery(InContext)
1769 Возвращает true
```

<a id="sym-938507"></a>

## FCollectionContainer::EmptyCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1772 · function

```
bool FCollectionContainer::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

AST · строки 1772–1815

```
1774 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1776 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1778 Если (!ValidateWritable(Guard, ShareType, OutError))
1780   Возвращает false
1783 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1784 Если (!CollectionRefPtr)
1787   Если (OutError)
1789     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1791   Возвращает false
1794 Если ((*CollectionRefPtr)->IsEmpty())
1797   Возвращает true
1800 Вызывает (*CollectionRefPtr)->Empty()
1802 Объявляет — constexpr bool bForceCommitToRevisionControl = true;
1803 Если (!InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1805   Возвращает false
1807 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1809 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1813 Вызывает CollectionUpdatedEvent.Broadcast(*this, CollectionKey)
1814 Возвращает true
```

<a id="sym-938508"></a>

## FCollectionContainer::SaveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1817 · function

```
bool FCollectionContainer::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

AST · строки 1817–1861

```
1819 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1821 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1823 Если (!ValidateWritable(Guard, ShareType, OutError))
1825   Возвращает false
1828 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1829 Если (!CollectionRefPtr)
1831   Если (OutError)
1833     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1835   Возвращает false
1838 Объявляет — FCollectionStatusInfo StatusInfo = (*CollectionRefPtr)->GetStatusInfo(IsReadOnly(Guard, ShareType));
1840 Объявляет — const bool bNeedsSave = StatusInfo.bIsDirty || (StatusInfo.SCCState.IsValid() && StatusInfo.SCCState->IsModified());
1841 Если (!bNeedsSave)
1844   Возвращает true
1847 Объявляет — constexpr bool bForceCommitToRevisionControl = true;
1848 Если (!InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
1850   Возвращает false
1853 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1855 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1859 Вызывает CollectionUpdatedEvent.Broadcast(*this, CollectionKey)
1860 Возвращает true
```

<a id="sym-938509"></a>

## FCollectionContainer::UpdateCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1863 · function

```
bool FCollectionContainer::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

AST · строки 1863–1897

```
1865 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1867 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1869 Если (!ValidateWritable(Guard, ShareType, OutError))
1871   Возвращает false
1874 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1875 Если (!CollectionRefPtr)
1877   Если (OutError)
1879     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1881   Возвращает false
1884 Объявляет — FText UnusedError;
1885 Если (!(*CollectionRefPtr)->Update(OutError ? *OutError : UnusedError))
1887   Возвращает false
1890 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
1891 Вызывает CollectionCache->HandleCollectionChanged(Guard)
1895 Вызывает CollectionUpdatedEvent.Broadcast(*this, CollectionKey)
1896 Возвращает true
```

<a id="sym-938510"></a>

## FCollectionContainer::GetCollectionStatusInfo

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1899 · function

```
bool FCollectionContainer::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError) const
```

AST · строки 1899–1930

```
1901 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCollectionContainer::GetCollectionStatusInfo)
1903 Если (!ensure(ShareType < ECollectionShareType::CST_All))
1906   Если (OutError)
1908     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1910   Возвращает false
1913 Объявляет — FCollectionScopeLock_Read Guard(Lock);
1914 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1915 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1916 Если (CollectionRefPtr)
1918   Записывает в OutStatusInfo значение (*CollectionRefPtr)->GetStatusInfo(IsReadOnly(Guard, ShareType))
1919   Возвращает true
1921 Иначе
1923   Если (OutError)
1925     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1929 Возвращает false
```

<a id="sym-938511"></a>

## FCollectionContainer::HasCollectionColors

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1932 · function

```
bool FCollectionContainer::HasCollectionColors(TArray<FLinearColor> * OutColors) const
```

AST · строки 1932–1942

```
1934 Объявляет — FCollectionScopeLock_RW Guard(Lock);
1935 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Colors)
1936 Объявляет — const TArray<FLinearColor>& CollectionColors = CollectionCache->GetCachedColors(Guard);
1937 Если (OutColors)
1939   Записывает в *OutColors значение CollectionColors
1941 Возвращает CollectionColors.Num() > 0
```

<a id="sym-938512"></a>

## FCollectionContainer::GetCollectionColor

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1944 · function

```
bool FCollectionContainer::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError) const
```

AST · строки 1944–1973

```
1946 Если (!ensure(ShareType < ECollectionShareType::CST_All))
1949   Если (OutError)
1951     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
1953   Возвращает false
1956 Объявляет — FCollectionScopeLock_Read Guard(Lock);
1957 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1958 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1959 Если (CollectionRefPtr)
1961   Записывает в OutColor значение (*CollectionRefPtr)->GetCollectionColor()
1962   Возвращает true
1964 Иначе
1966   Если (OutError)
1968     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1972 Возвращает false
```

<a id="sym-938513"></a>

## FCollectionContainer::SetCollectionColor

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 1975 · function

```
bool FCollectionContainer::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError)
```

AST · строки 1975–2017

```
1977 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
1979 Объявляет — FCollectionScopeLock_Write Guard(Lock);
1981 Если (!ValidateWritable(Guard, ShareType, OutError))
1983   Возвращает false
1986 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
1987 Если (!CollectionRefPtr)
1989   Если (OutError)
1991     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
1993   Возвращает false
1996 Если ((*CollectionRefPtr)->GetCollectionColor() == NewColor)
1998   Возвращает true
2001 Вызывает (*CollectionRefPtr)->SetCollectionColor(NewColor)
2003 Объявляет — constexpr bool bForceCommitToRevisionControl = false;
2004 Если (!InternalSaveCollection(Guard, *CollectionRefPtr, OutError, bForceCommitToRevisionControl))
2006   Возвращает false
2009 Вызывает CollectionFileCaches[ShareType]->IgnoreFileModification((*CollectionRefPtr)->GetSourceFilename())
2011 Вызывает CollectionCache->HandleCollectionChanged(Guard)
2015 Вызывает CollectionUpdatedEvent.Broadcast(*this, CollectionKey)
2016 Возвращает true
```

<a id="sym-938514"></a>

## FCollectionContainer::GetCollectionStorageMode

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2019 · function

```
bool FCollectionContainer::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError) const
```

AST · строки 2019–2048

```
2021 Если (!ensure(ShareType < ECollectionShareType::CST_All))
2024   Если (OutError)
2026     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
2028   Возвращает false
2031 Объявляет — FCollectionScopeLock_Read Guard(Lock);
2032 Объявляет — const FCollectionNameType CollectionKey(CollectionName, ShareType);
2033 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey);
2034 Если (CollectionRefPtr)
2036   Записывает в OutStorageMode значение (*CollectionRefPtr)->GetStorageMode()
2037   Возвращает true
2039 Иначе
2041   Если (OutError)
2043     Записывает в *OutError значение LOCTEXT("Error_DoesntExist", "The collection doesn't exist.")
2047 Возвращает false
```

<a id="sym-938515"></a>

## FCollectionContainer::IsObjectInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2050 · function

```
bool FCollectionContainer::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode,FText * OutError) const
```

AST · строки 2050–2079

```
2052 Если (!ensure(ShareType < ECollectionShareType::CST_All))
2055   Если (OutError)
2057     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
2059   Возвращает false
2062 Объявляет — FCollectionScopeLock_RW Guard(Lock);
2063 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker)
2064 Объявляет — bool bFoundObject = false;
2066 Объявляет — auto IsObjectInCollectionWorker = [AvailableCollections=&AvailableCollections, ObjectPath, &bFoundObject](const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey); if (CollectionRefPtr) { bFoundObject = (*CollectionRefPtr)->IsObjectInCollection(ObjectPath); } return (bFoundObject) ? FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop : FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
2076 Вызывает CollectionCache->RecursionHelper_DoWork(Guard, FCollectionNameType(CollectionName, ShareType), RecursionMode, IsObjectInCollectionWorker)
2078 Возвращает bFoundObject
```

<a id="sym-938516"></a>

## FCollectionContainer::IsObjectInCollection::__anon97360bba0802

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2067 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::IsObjectInCollection::__anon97360bba0802(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 2067–2074

```
2066 Захват лямбды — [AvailableCollections=&AvailableCollections, ObjectPath, &bFoundObject]
2068 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
2069 Если (CollectionRefPtr)
2071   Записывает в bFoundObject значение (*CollectionRefPtr)->IsObjectInCollection(ObjectPath)
2073 Возвращает (bFoundObject) ? FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop : FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938517"></a>

## FCollectionContainer::IsValidParentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2081 · function

```
bool FCollectionContainer::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

AST · строки 2081–2086

```
2083 Объявляет — FCollectionScopeLock_RW Guard(Lock);
2084 Вызывает CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::RecursionWorker)
2085 Возвращает IsValidParentCollection_Locked(Guard, CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError)
```

<a id="sym-938518"></a>

## FCollectionContainer::IsValidParentCollection_Locked

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2088 · function

```
bool FCollectionContainer::IsValidParentCollection_Locked(FCollectionScopeLock & InGuard,FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

AST · строки 2088–2155

```
2090 Если (!ensure(ShareType < ECollectionShareType::CST_All) || (!ParentCollectionName.IsNone() && !ensure(ParentShareType < ECollectionShareType::CST_All)))
2093   Если (OutError)
2095     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
2097   Возвращает false
2100 Если (ParentCollectionName.IsNone())
2103   Возвращает true
2106 Объявляет — bool bValidParent = true;
2107 Объявляет — auto IsValidParentCollectionWorker = [OutError, CollectionName, ShareType, &bValidParent, AvailableCollections=&AvailableCollections] (const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason) -> FCollectionContainerCache::ERecursiveWorkerFlowControl { const bool bMatchesCollectionBeingReparented = (CollectionName == InCollectionKey.Name && ShareType == InCollectionKey.Type); if (bMatchesCollectionBeingReparented) { bValidParent = false; if (OutError) { *OutError = (InReason == ECollectionRecursionFlags::Self) ? LOCTEXT("InvalidParent_CannotParentToSelf", "A collection cannot be parented to itself") : LOCTEXT("InvalidParent_CannotParentToChildren", "A collection cannot be parented to its children"); } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop; } const bool bIsValidChildType = ECollectionShareType::IsValidChildType(InCollectionKey.Type, ShareType); if (!bIsValidChildType) { bValidParent = false; if (OutError) { *OutError = FText::Format(LOCTEXT("InvalidParent_InvalidChildType", "A {0} collection cannot contain a {1} collection"), ECollectionShareType::ToText(InCollectionKey.Type), ECollectionShareType::ToText(ShareType)); } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop; } const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey); if (CollectionRefPtr) { const ECollectionStorageMode::Type StorageMode = (*CollectionRefPtr)->GetStorageMode(); if (StorageMode == ECollectionStorageMode::Dynamic) { bValidParent = false; if (OutError) { *OutError = LOCTEXT("InvalidParent_InvalidParentStorageType", "A dynamic collection cannot contain child collections"); } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop; } } return FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue; };
2152 Вызывает CollectionCache->RecursionHelper_DoWork(InGuard, FCollectionNameType(ParentCollectionName, ParentShareType), ECollectionRecursionFlags::SelfAndParents, IsValidParentCollectionWorker)
2154 Возвращает bValidParent
```

<a id="sym-938519"></a>

## FCollectionContainer::IsValidParentCollection_Locked::__anon97360bba0902

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2109 · function

```
FCollectionContainerCache::ERecursiveWorkerFlowControl FCollectionContainer::IsValidParentCollection_Locked::__anon97360bba0902(const FCollectionNameType& InCollectionKey, ECollectionRecursionFlags::Flag InReason)
```

Лямбда AST · строки 2109–2150

```
2107 Захват лямбды — [OutError, CollectionName, ShareType, &bValidParent, AvailableCollections=&AvailableCollections]
2110 Объявляет — const bool bMatchesCollectionBeingReparented = (CollectionName == InCollectionKey.Name && ShareType == InCollectionKey.Type);
2111 Если (bMatchesCollectionBeingReparented)
2113   Записывает в bValidParent значение false
2114   Если (OutError)
2116     Записывает в *OutError значение (InReason == ECollectionRecursionFlags::Self) ? LOCTEXT("InvalidParent_CannotParentToSelf", "A collection cannot be parented to itself") : LOCTEXT("InvalidParent_CannotParentToChildren", "A collection cannot be parented to its children")
2120   Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop
2123 Объявляет — const bool bIsValidChildType = ECollectionShareType::IsValidChildType(InCollectionKey.Type, ShareType);
2124 Если (!bIsValidChildType)
2126   Записывает в bValidParent значение false
2127   Если (OutError)
2129     Записывает в *OutError значение FText::Format(LOCTEXT("InvalidParent_InvalidChildType", "A {0} collection cannot contain a {1} collection"), ECollectionShareType::ToText(InCollectionKey.Type), ECollectionShareType::ToText(ShareType))
2131   Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop
2134 Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections->Find(InCollectionKey);
2135 Если (CollectionRefPtr)
2137   Объявляет — const ECollectionStorageMode::Type StorageMode = (*CollectionRefPtr)->GetStorageMode();
2138   Если (StorageMode == ECollectionStorageMode::Dynamic)
2140     Записывает в bValidParent значение false
2141     Если (OutError)
2143       Записывает в *OutError значение LOCTEXT("InvalidParent_InvalidParentStorageType", "A dynamic collection cannot contain child collections")
2145     Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Stop
2149 Возвращает FCollectionContainerCache::ERecursiveWorkerFlowControl::Continue
```

<a id="sym-938520"></a>

## FCollectionContainer::UpdateCaches

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2157 · function

```
bool FCollectionContainer::UpdateCaches(ECollectionCacheFlags ToUpdate)
```

AST · строки 2157–2162

```
2159 Объявляет — FCollectionScopeLock_RW Guard(Lock);
2161 Возвращает CollectionCache->UpdateCaches(Guard, ToUpdate)
```

<a id="sym-938521"></a>

## FCollectionContainer::HandleFixupRedirectors

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2164 · function

```
void FCollectionContainer::HandleFixupRedirectors(ICollectionRedirectorFollower & InRedirectorFollower)
```

AST · строки 2164–2221

```
2166 Объявляет — TArray<FCollectionNameType> UpdatedCollections;
2167 Объявляет — TArray<FSoftObjectPath> AddedObjects;
2168 Объявляет — TArray<FSoftObjectPath> RemovedObjects;
2170 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2172 Вызывает verifyf(CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects), TEXT("UpdateCaches must be called within a write lock to guarantee subsequent usage to function as expected"))
2174 Объявляет — const double LoadStartTime = FPlatformTime::Seconds();
2176 Объявляет — TArray<TPair<FSoftObjectPath, FSoftObjectPath>> ObjectsToRename;
2180 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
2181 Перебор — for (const TPair<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjectInfo : CachedObjects)
2183   Объявляет — FSoftObjectPath NewObjectPath;
2184   Если (InRedirectorFollower.FixupObject(CachedObjectInfo.Key, NewObjectPath))
2186     Вызывает ObjectsToRename.Emplace(CachedObjectInfo.Key, NewObjectPath)
2191 Вызывает AddedObjects.Reserve(ObjectsToRename.Num())
2192 Вызывает RemovedObjects.Reserve(ObjectsToRename.Num())
2195 Перебор — for (const TPair<FSoftObjectPath, FSoftObjectPath>& ObjectToRename : ObjectsToRename)
2197   Вызывает AddedObjects.Add(ObjectToRename.Value)
2198   Вызывает RemovedObjects.Add(ObjectToRename.Key)
2200   Вызывает ReplaceObjectInCollections(Guard, ObjectToRename.Key, ObjectToRename.Value, UpdatedCollections)
2203 Вызывает UE_LOGF(LogCollectionManager, Log, "Fixed up redirectors for %d collections in %0.6f seconds (updated %d objects)", AvailableCollections.Num(), FPlatformTime::Seconds() - LoadStartTime, ObjectsToRename.Num())
2205 Перебор — for (const TPair<FSoftObjectPath, FSoftObjectPath>& ObjectToRename : ObjectsToRename)
2207   Вызывает UE_LOGF(LogCollectionManager, Verbose, "\tRedirected '%ls' to '%ls'", *ObjectToRename.Key.ToString(), *ObjectToRename.Value.ToString())
2209 Если (UpdatedCollections.Num() > 0)
2211   Вызывает CollectionCache->HandleCollectionChanged(Guard)
2216 Перебор — for (const FCollectionNameType& UpdatedCollection : UpdatedCollections)
2218   Вызывает AssetsRemovedFromCollectionDelegate.Broadcast(*this, UpdatedCollection, RemovedObjects)
2219   Вызывает AssetsAddedToCollectionDelegate.Broadcast(*this, UpdatedCollection, AddedObjects)
```

<a id="sym-938522"></a>

## FCollectionContainer::HandleRedirectorsDeleted

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2223 · function

```
bool FCollectionContainer::HandleRedirectorsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths,FText * OutError)
```

AST · строки 2223–2283

```
2225 Объявляет — bool bSavedAllCollections = true;
2226 Объявляет — TArray<FCollectionNameType> UpdatedCollections;
2228 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2229 Объявляет — TSet<FCollectionNameType> CollectionsToSave;
2230 Объявляет — FTextBuilder ErrorBuilder;
2232 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
2235   Перебор — for (const TPair<FCollectionNameType, TSharedRef<FCollection>>& AvailableCollection : AvailableCollections)
2237     Объявляет — const FCollectionNameType& CollectionKey = AvailableCollection.Key;
2238     Объявляет — const TSharedRef<FCollection>& Collection = AvailableCollection.Value;
2240     Если (Collection->IsRedirectorInCollection(ObjectPath) && !Collection->IsAutoGenerated())
2242       Вызывает CollectionsToSave.Add(CollectionKey)
2247 Перебор — for (const FCollectionNameType& CollectionKey : CollectionsToSave)
2249   Если (TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(CollectionKey))
2251     Объявляет — const TSharedRef<FCollection>& Collection = *CollectionRefPtr;
2253     Объявляет — FText SaveError;
2254     Объявляет — constexpr bool bForceCommitToRevisionControl = false;
2255     Если (InternalSaveCollection(Guard, Collection, &SaveError, bForceCommitToRevisionControl))
2257       Вызывает CollectionFileCaches[CollectionKey.Type]->IgnoreFileModification(Collection->GetSourceFilename())
2259       Вызывает UpdatedCollections.Add(CollectionKey)
2261     Иначе
2263       Вызывает UE_LOGF(LogCollectionManager, Error, "Error saving collection on redirector deletion: %ls", *SaveError.ToString())
2264       Вызывает ErrorBuilder.AppendLine(SaveError)
2265       Записывает в bSavedAllCollections значение false
2270 Если (OutError)
2272   Записывает в *OutError значение ErrorBuilder.ToText()
2277 Перебор — for (const FCollectionNameType& UpdatedCollection : UpdatedCollections)
2279   Вызывает AssetsRemovedFromCollectionDelegate.Broadcast(*this, UpdatedCollection, ObjectPaths)
2282 Возвращает bSavedAllCollections
```

<a id="sym-938523"></a>

## FCollectionContainer::HandleObjectRenamed

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2285 · function

```
void FCollectionContainer::HandleObjectRenamed(const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath)
```

AST · строки 2285–2310

```
2287 Объявляет — TArray<FCollectionNameType> UpdatedCollections;
2288 Объявляет — TArray<FSoftObjectPath> AddedObjects;
2289 Объявляет — TArray<FSoftObjectPath> RemovedObjects;
2291 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2293 Вызывает ReplaceObjectInCollections(Guard, OldObjectPath, NewObjectPath, UpdatedCollections)
2295 Вызывает AddedObjects.Add(NewObjectPath)
2296 Вызывает RemovedObjects.Add(OldObjectPath)
2298 Если (UpdatedCollections.Num() > 0)
2300   Вызывает CollectionCache->HandleCollectionChanged(Guard)
2305 Перебор — for (const FCollectionNameType& UpdatedCollection : UpdatedCollections)
2307   Вызывает AssetsRemovedFromCollectionDelegate.Broadcast(*this, UpdatedCollection, RemovedObjects)
2308   Вызывает AssetsAddedToCollectionDelegate.Broadcast(*this, UpdatedCollection, AddedObjects)
```

<a id="sym-938524"></a>

## FCollectionContainer::HandleObjectsDeleted

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2312 · function

```
void FCollectionContainer::HandleObjectsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

AST · строки 2312–2336

```
2314 Объявляет — TArray<FCollectionNameType> UpdatedCollections;
2316 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2318 Вызывает verifyf(CollectionCache->UpdateCaches(Guard, ECollectionCacheFlags::Objects), TEXT("UpdateCaches must be called within a write lock to guarantee subsequent usage to function as expected"))
2320 Перебор — for (const FSoftObjectPath& ObjectPath : ObjectPaths)
2322   Вызывает RemoveObjectFromCollections(Guard, ObjectPath, UpdatedCollections)
2325 Если (UpdatedCollections.Num() > 0)
2327   Вызывает CollectionCache->HandleCollectionChanged(Guard)
2332 Перебор — for (const FCollectionNameType& UpdatedCollection : UpdatedCollections)
2334   Вызывает AssetsRemovedFromCollectionDelegate.Broadcast(*this, UpdatedCollection, ObjectPaths)
```

<a id="sym-938525"></a>

## FCollectionContainer::OnRemovedFromCollectionManager

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2338 · function

```
void FCollectionContainer::OnRemovedFromCollectionManager()
```

AST · строки 2338–2343

```
2340 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2342 Записывает в CollectionManager значение nullptr
```

<a id="sym-938526"></a>

## FCollectionContainer::TickFileCache

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2345 · function

```
void FCollectionContainer::TickFileCache()
```

AST · строки 2345–2488

```
2347 Операция — enum class ECollectionFileAction : uint8 { None, AddCollection, MergeCollection, RemoveCollection, }
2356 Объявляет — TArray<TTuple<ECollectionFileAction, FCollectionNameType>> Events;
2359 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2362 Цикл — for (int32 CacheIdx = 0; CacheIdx < ECollectionShareType::CST_All; ++CacheIdx)
2364   Объявляет — const ECollectionShareType::Type ShareType = ECollectionShareType::Type(CacheIdx);
2366   Объявляет — TSharedPtr<DirectoryWatcher::FFileCache>& FileCache = CollectionFileCaches[CacheIdx];
2367   Если (!FileCache.IsValid())
2369     Переходит к следующей итерации — continue;
2372   Вызывает FileCache->Tick()
2374   Объявляет — const TArray<DirectoryWatcher::FUpdateCacheTransaction> FileCacheChanges = FileCache->GetOutstandingChanges();
2375   Перебор — for (const DirectoryWatcher::FUpdateCacheTransaction& FileCacheChange : FileCacheChanges)
2377     Объявляет — const FString CollectionFilename = FileCacheChange.Filename.Get();
2378     Если (FPaths::GetExtension(CollectionFilename) != CollectionExtension)
2380       Переходит к следующей итерации — continue;
2383     Объявляет — const FName CollectionName = *FPaths::GetBaseFilename(CollectionFilename);
2385     Объявляет — ECollectionFileAction CollectionFileAction = ECollectionFileAction::None;
2386     Выбор ветви — switch (FileCacheChange.Action)
2388       Ветка DirectoryWatcher::EFileAction::Added
2389       Ветка DirectoryWatcher::EFileAction::Modified
2391         Записывает в CollectionFileAction значение (AvailableCollections.Contains(FCollectionNameType(CollectionName, ShareType))) ? ECollectionFileAction::MergeCollection : ECollectionFileAction::AddCollection
2394         Выходит из ближайшего цикла или switch — break;
2396       Ветка DirectoryWatcher::EFileAction::Removed
2398         Записывает в CollectionFileAction значение (AvailableCollections.Contains(FCollectionNameType(CollectionName, ShareType))) ? ECollectionFileAction::RemoveCollection : ECollectionFileAction::None
2401         Выходит из ближайшего цикла или switch — break;
2403       Ветка default
2404         Выходит из ближайшего цикла или switch — break;
2407     Выбор ветви — switch (CollectionFileAction)
2409       Ветка ECollectionFileAction::AddCollection
2411         Объявляет — const bool bUseSCC = ShouldUseSCC(ShareType);
2413         Объявляет — FText LoadErrorText;
2414         Объявляет — TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(GetCollectionFilename(CollectionName, ShareType), bUseSCC, ECollectionStorageMode::Static));
2415         Если (NewCollection->Load(LoadErrorText))
2417           Если (AddCollection(Guard, NewCollection, ShareType))
2419             Вызывает Events.Emplace(CollectionFileAction, FCollectionNameType(CollectionName, ShareType))
2422         Иначе
2424           Вызывает UE_LOGF(LogCollectionManager, Warning, "%ls", *LoadErrorText.ToString())
2427         Выходит из ближайшего цикла или switch — break;
2429       Ветка ECollectionFileAction::MergeCollection
2431         Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(FCollectionNameType(CollectionName, ShareType));
2432         Вызывает check(CollectionRefPtr)
2434         Объявляет — FText LoadErrorText;
2435         Объявляет — FCollection TempCollection(GetCollectionFilename(CollectionName, ShareType), /*bUseSCC*/false, ECollectionStorageMode::Static);
2436         Если (TempCollection.Load(LoadErrorText))
2438           Если ((*CollectionRefPtr)->Merge(TempCollection))
2440             Вызывает Events.Emplace(CollectionFileAction, FCollectionNameType(CollectionName, ShareType))
2443         Иначе
2445           Вызывает UE_LOGF(LogCollectionManager, Warning, "%ls", *LoadErrorText.ToString())
2448         Выходит из ближайшего цикла или switch — break;
2450       Ветка ECollectionFileAction::RemoveCollection
2452         Объявляет — TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(FCollectionNameType(CollectionName, ShareType));
2453         Вызывает check(CollectionRefPtr)
2455         Вызывает RemoveCollection(Guard, *CollectionRefPtr, ShareType)
2456         Вызывает Events.Emplace(CollectionFileAction, FCollectionNameType(CollectionName, ShareType))
2458         Выходит из ближайшего цикла или switch — break;
2460       Ветка default
2461         Выходит из ближайшего цикла или switch — break;
2466 Если (Events.Num() > 0)
2468   Вызывает CollectionCache->HandleCollectionChanged(Guard)
2473 Перебор — for (const TTuple<ECollectionFileAction, FCollectionNameType>& Event : Events)
2475   Выбор ветви — switch(Event.Key)
2477     Ветка ECollectionFileAction::AddCollection
2478       Вызывает CollectionCreatedEvent.Broadcast(*this, Event.Value)
2479       Выходит из ближайшего цикла или switch — break;
2480     Ветка ECollectionFileAction::MergeCollection
2481       Вызывает CollectionUpdatedEvent.Broadcast(*this, Event.Value)
2482       Выходит из ближайшего цикла или switch — break;
2483     Ветка ECollectionFileAction::RemoveCollection
2484       Вызывает CollectionDestroyedEvent.Broadcast(*this, Event.Value)
2485       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-938527"></a>

## FCollectionContainer::LoadCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2490 · function

```
void FCollectionContainer::LoadCollections()
```

AST с фрагментами · строки 2490–2543

```
2492 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FCollectionContainer::LoadCollections) const
2494 Объявляет — double LoadStartTime = FPlatformTime::Seconds();
2495 Объявляет — const int32 PrevNumCollections = AvailableCollections.Num();
2496 Вызывает LLM_SCOPE_BYNAME(TEXT("CollectionManager"))
2499 Вызывает ParallelFor( TEXT("LoadCollections.PF"), ECollectionShareType::CST_All,1, [this](int32 CacheIdx) { const ECollectionShareType::Type ShareType = ECollectionShareType::Type(CacheIdx); const bool bUseSCC = ShouldUseSCC(ShareType); const FString& CollectionFolder = CollectionSource->GetCollectionFolder(static_cast<ECollectionShareType::Type>(CacheIdx)); TStringBuilder<256> WildCard{InPlace, CollectionFolder, TEXTVIEW("/*."), CollectionExtension}; TArray<FString> Filenames; IFileManager::Get().FindFiles(Filenames, *WildCard, true, false); ParallelFor( TEXT("LoadCollections.PF"), Filenames.Num(),1, [this, &Filenames, &CollectionFolder, bUseSCC, ShareType](int32 FilenameIdx) { const FString& BaseFilename = Filenames[FilenameIdx]; const FString Filename = CollectionFolder / BaseFilename; FText LoadErrorText; TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(Filename, bUseSCC, ECollectionStorageMode::Static)); if (NewCollection->Load(LoadErrorText)) { FCollectionScopeLock_Write Guard(Lock); AddCollection(Guard, NewCollection, ShareType); } else { UE_LOGF(LogCollectionManager, Warning, "%ls", *LoadErrorText.ToString()); } }, EParallelForFlags::Unbalanced ); }, EParallelForFlags::Unbalanced )
2539 Объявляет — FCollectionScopeLock_Write Guard(Lock);
2540 Вызывает CollectionCache->HandleCollectionChanged(Guard)
2542 Вызывает UE_LOGF(LogCollectionManager, Log, "Loaded %d collections in %0.6f seconds", AvailableCollections.Num() - PrevNumCollections, FPlatformTime::Seconds() - LoadStartTime)
```

<a id="sym-938528"></a>

## FCollectionContainer::LoadCollections::__anon97360bba0a02

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2503 · function

```
FCollectionContainer::LoadCollections::__anon97360bba0a02(int32 CacheIdx)
```

Лямбда AST · строки 2503–2534

```
2502 Захват лямбды — [this]
2504 Объявляет — const ECollectionShareType::Type ShareType = ECollectionShareType::Type(CacheIdx);
2505 Объявляет — const bool bUseSCC = ShouldUseSCC(ShareType);
2506 Объявляет — const FString& CollectionFolder = CollectionSource->GetCollectionFolder(static_cast<ECollectionShareType::Type>(CacheIdx));
2507 Объявляет — TStringBuilder<256> WildCard{InPlace, CollectionFolder, TEXTVIEW("/*."), CollectionExtension};
2509 Объявляет — TArray<FString> Filenames;
2510 Вызывает IFileManager::Get().FindFiles(Filenames, *WildCard, true, false)
2512 Вызывает ParallelFor( TEXT("LoadCollections.PF"), Filenames.Num(),1, [this, &Filenames, &CollectionFolder, bUseSCC, ShareType](int32 FilenameIdx) { const FString& BaseFilename = Filenames[FilenameIdx]; const FString Filename = CollectionFolder / BaseFilename; FText LoadErrorText; TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(Filename, bUseSCC, ECollectionStorageMode::Static)); if (NewCollection->Load(LoadErrorText)) { FCollectionScopeLock_Write Guard(Lock); AddCollection(Guard, NewCollection, ShareType); } else { UE_LOGF(LogCollectionManager, Warning, "%ls", *LoadErrorText.ToString()); } }, EParallelForFlags::Unbalanced )
```

<a id="sym-938529"></a>

## FCollectionContainer::LoadCollections::__anon97360bba0a02::__anon97360bba0b02

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2516 · function

```
FCollectionContainer::LoadCollections::__anon97360bba0a02::__anon97360bba0b02(int32 FilenameIdx)
```

Лямбда AST · строки 2516–2531

```
2515 Захват лямбды — [this, &Filenames, &CollectionFolder, bUseSCC, ShareType]
2517 Объявляет — const FString& BaseFilename = Filenames[FilenameIdx];
2518 Объявляет — const FString Filename = CollectionFolder / BaseFilename;
2520 Объявляет — FText LoadErrorText;
2521 Объявляет — TSharedRef<FCollection> NewCollection = MakeShareable(new FCollection(Filename, bUseSCC, ECollectionStorageMode::Static));
2522 Если (NewCollection->Load(LoadErrorText))
2524   Объявляет — FCollectionScopeLock_Write Guard(Lock);
2525   Вызывает AddCollection(Guard, NewCollection, ShareType)
2527 Иначе
2529   Вызывает UE_LOGF(LogCollectionManager, Warning, "%ls", *LoadErrorText.ToString())
```

<a id="sym-938530"></a>

## FCollectionContainer::ShouldUseSCC

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2545 · function

```
bool FCollectionContainer::ShouldUseSCC(ECollectionShareType::Type ShareType) const
```

AST · строки 2545–2548

```
2547 Возвращает ShareType != ECollectionShareType::CST_Local && ShareType != ECollectionShareType::CST_System
```

<a id="sym-938531"></a>

## FCollectionContainer::GetCollectionFilename

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2550 · function

```
FString FCollectionContainer::GetCollectionFilename(const FName & InCollectionName,const ECollectionShareType::Type InCollectionShareType) const
```

AST · строки 2550–2555

```
2552 Объявляет — FString CollectionFilename = CollectionSource->GetCollectionFolder(InCollectionShareType) / InCollectionName.ToString() + TEXT(".") + CollectionExtension;
2553 Вызывает FPaths::NormalizeFilename(CollectionFilename)
2554 Возвращает CollectionFilename
```

<a id="sym-938532"></a>

## FCollectionContainer::GetReadOnlyMask

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2557 · function

```
uint8 FCollectionContainer::GetReadOnlyMask(ECollectionShareType::Type ShareType)
```

AST · строки 2557–2576

```
2559 Вызывает check(ShareType <= ECollectionShareType::CST_All)
2561 Объявляет — uint8 Mask = 0;
2563 Если (ShareType == ECollectionShareType::CST_All)
2565   Цикл — for (std::underlying_type_t<ECollectionShareType::Type> Value = 0; Value < ECollectionShareType::CST_All; ++Value)
2567     Обновляет Mask операцией |= с static_cast<uint8>(1 << Value)
2570 Иначе
2572   Записывает в Mask значение static_cast<uint8>(1 << ShareType)
2575 Возвращает Mask
```

<a id="sym-938533"></a>

## FCollectionContainer::IsReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2578 · function

```
bool FCollectionContainer::IsReadOnly(FCollectionScopeLock & InGuard,ECollectionShareType::Type ShareType) const
```

AST · строки 2578–2582

```
2580 Объявляет — const uint8 ReadOnlyMask = GetReadOnlyMask(ShareType);
2581 Возвращает (ReadOnlyFlags & ReadOnlyMask) == ReadOnlyMask
```

<a id="sym-938534"></a>

## FCollectionContainer::ValidateWritable

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2584 · function

```
bool FCollectionContainer::ValidateWritable(FCollectionScopeLock & InGuard,ECollectionShareType::Type ShareType,FText * OutError) const
```

AST · строки 2584–2614

```
2586 Если (!ensure(ShareType < ECollectionShareType::CST_All))
2588   Если (OutError)
2590     Записывает в *OutError значение LOCTEXT("Error_Internal", "There was an internal error.")
2592   Возвращает false
2595 Если (IsReadOnly(InGuard, ShareType))
2597   Если (OutError)
2599     Записывает в *OutError значение LOCTEXT("Error_ReadOnly", "The collection container is read-only.")
2601   Возвращает false
2604 Если (CollectionManager == nullptr)
2606   Если (OutError)
2608     Записывает в *OutError значение LOCTEXT("Error_HasBeenRemoved", "The collection container has been removed.")
2610   Возвращает false
2613 Возвращает true
```

<a id="sym-938535"></a>

## FCollectionContainer::AddCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2616 · function

```
bool FCollectionContainer::AddCollection(FCollectionScopeLock_Write & Guard,const TSharedRef<FCollection> & CollectionRef,ECollectionShareType::Type ShareType)
```

AST · строки 2616–2634

```
2618 Если (!ensure(ShareType < ECollectionShareType::CST_All))
2621   Возвращает false
2624 Объявляет — const FCollectionNameType CollectionKey(CollectionRef->GetCollectionName(), ShareType);
2625 Если (AvailableCollections.Contains(CollectionKey))
2627   Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to add collection '%ls' because it already exists.", *CollectionRef->GetCollectionName().ToString())
2628   Возвращает false
2631 Вызывает AvailableCollections.Add(CollectionKey, CollectionRef)
2632 Вызывает CollectionCache->HandleCollectionAdded(Guard)
2633 Возвращает true
```

<a id="sym-938536"></a>

## FCollectionContainer::RemoveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2636 · function

```
bool FCollectionContainer::RemoveCollection(FCollectionScopeLock_Write & Guard,const TSharedRef<FCollection> & CollectionRef,ECollectionShareType::Type ShareType)
```

AST · строки 2636–2652

```
2638 Если (!ensure(ShareType < ECollectionShareType::CST_All))
2641   Возвращает false
2644 Объявляет — const FCollectionNameType CollectionKey(CollectionRef->GetCollectionName(), ShareType);
2645 Если (AvailableCollections.Remove(CollectionKey) > 0)
2647   Вызывает CollectionCache->HandleCollectionRemoved(Guard)
2648   Возвращает true
2651 Возвращает false
```

<a id="sym-938537"></a>

## FCollectionContainer::RemoveObjectFromCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2654 · function

```
void FCollectionContainer::RemoveObjectFromCollections(FCollectionScopeLock_Write & Guard,const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutUpdatedCollections)
```

AST · строки 2654–2679

```
2656 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(Guard);
2658 Объявляет — const TArray<FObjectCollectionInfo>* ObjectCollectionInfosPtr = CachedObjects.Find(ObjectPath);
2659 Если (!ObjectCollectionInfosPtr)
2661   Завершает вызов без значения
2665 Перебор — for (const FObjectCollectionInfo& ObjectCollectionInfo : *ObjectCollectionInfosPtr)
2667   Если ((ObjectCollectionInfo.Reason & ECollectionRecursionFlags::Self) != 0)
2670     Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(ObjectCollectionInfo.CollectionKey);
2671     Если (CollectionRefPtr)
2673       Вызывает OutUpdatedCollections.AddUnique(ObjectCollectionInfo.CollectionKey)
2675       Вызывает (*CollectionRefPtr)->RemoveObjectFromCollection(ObjectPath)
```

<a id="sym-938538"></a>

## FCollectionContainer::ReplaceObjectInCollections

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2681 · function

```
void FCollectionContainer::ReplaceObjectInCollections(FCollectionScopeLock_Write & InGuard,const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath,TArray<FCollectionNameType> & OutUpdatedCollections)
```

AST · строки 2681–2708

```
2683 Вызывает verifyf(CollectionCache->UpdateCaches(InGuard, ECollectionCacheFlags::Objects), TEXT("UpdateCaches must be called within a write lock to guarantee subsequent usage to function as expected"))
2684 Объявляет — const TMap<FSoftObjectPath, TArray<FObjectCollectionInfo>>& CachedObjects = CollectionCache->GetCachedObjects(InGuard);
2686 Объявляет — const TArray<FObjectCollectionInfo>* OldObjectCollectionInfosPtr = CachedObjects.Find(OldObjectPath);
2687 Если (!OldObjectCollectionInfosPtr)
2689   Завершает вызов без значения
2693 Перебор — for (const FObjectCollectionInfo& OldObjectCollectionInfo : *OldObjectCollectionInfosPtr)
2695   Если ((OldObjectCollectionInfo.Reason & ECollectionRecursionFlags::Self) != 0)
2698     Объявляет — const TSharedRef<FCollection>* const CollectionRefPtr = AvailableCollections.Find(OldObjectCollectionInfo.CollectionKey);
2699     Если (CollectionRefPtr)
2701       Вызывает OutUpdatedCollections.AddUnique(OldObjectCollectionInfo.CollectionKey)
2703       Вызывает (*CollectionRefPtr)->RemoveObjectFromCollection(OldObjectPath)
2704       Вызывает (*CollectionRefPtr)->AddObjectToCollection(NewObjectPath)
```

<a id="sym-938539"></a>

## FCollectionContainer::InternalSaveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.cpp, строка 2710 · function

```
bool FCollectionContainer::InternalSaveCollection(FCollectionScopeLock_Write & InGuard,const TSharedRef<FCollection> & CollectionRef,FText * OutError,bool bForceCommitToRevisionControl)
```

AST · строки 2710–2728

```
2712 Если (!ensure(CollectionManager != nullptr))
2714   Возвращает false
2717 Объявляет — TArray<FText> AdditionalChangelistText;
2720 Вызывает CollectionManager->OnAddToCollectionCheckinDescriptionEvent().Broadcast(CollectionRef->GetCollectionName(), AdditionalChangelistText)
2723 Вызывает AdditionalChangelistText.Append(CollectionSource->GetSourceControlCheckInDescription(CollectionRef->GetCollectionName()))
2726 Объявляет — FText UnusedError;
2727 Возвращает CollectionRef->Save(AdditionalChangelistText, OutError ? *OutError : UnusedError, bForceCommitToRevisionControl)
```

<a id="sym-938540"></a>

## FCollectionRecursiveRwLock::FThreadLockDepths::FThreadLockDepths

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 23 · prototype

```
FCollectionRecursiveRwLock::FThreadLockDepths::FThreadLockDepths(void * TlsSlotValue)
```

[Разбор связанной реализации](symbols-0939.md#sym-938421)

<a id="sym-938541"></a>

## FCollectionRecursiveRwLock::FThreadLockDepths::GetTlsSlotValue

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 25 · prototype

```
void * FCollectionRecursiveRwLock::FThreadLockDepths::GetTlsSlotValue()
```

[Разбор связанной реализации](symbols-0939.md#sym-938422)

<a id="sym-938542"></a>

## FCollectionRecursiveRwLock::FCollectionRecursiveRwLock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 34 · prototype

```
FCollectionRecursiveRwLock::FCollectionRecursiveRwLock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938423)

<a id="sym-938543"></a>

## FCollectionRecursiveRwLock::~FCollectionRecursiveRwLock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 35 · prototype

```
FCollectionRecursiveRwLock::~FCollectionRecursiveRwLock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938424)

<a id="sym-938544"></a>

## FCollectionRecursiveRwLock::ReadLock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 37 · prototype

```
void FCollectionRecursiveRwLock::ReadLock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938425)

<a id="sym-938545"></a>

## FCollectionRecursiveRwLock::WriteLock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 38 · prototype

```
void FCollectionRecursiveRwLock::WriteLock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938426)

<a id="sym-938546"></a>

## FCollectionRecursiveRwLock::ReadUnlock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 40 · prototype

```
void FCollectionRecursiveRwLock::ReadUnlock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938427)

<a id="sym-938547"></a>

## FCollectionRecursiveRwLock::WriteUnlock

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 41 · prototype

```
void FCollectionRecursiveRwLock::WriteUnlock()
```

[Разбор связанной реализации](symbols-0939.md#sym-938428)

<a id="sym-938548"></a>

## FCollectionRecursiveRwLock::PromoteInterruptible

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 46 · prototype

```
bool FCollectionRecursiveRwLock::PromoteInterruptible()
```

[Разбор связанной реализации](symbols-0939.md#sym-938429)

Комментарий исходника

```
Promote the lock from read to write, possibly being interrupted by another writer in between.
Returns false if the lock cannot be promoted, which can happen if the thread already holds a read
lock then reenters and tries to promote to a write lock.
```

<a id="sym-938549"></a>

## FCollectionContainer::FCollectionContainer

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 67 · prototype

```
FCollectionContainer::FCollectionContainer(FCollectionManager & InCollectionManager,const TSharedRef<ICollectionSource> & InCollectionSource)
```

[Разбор связанной реализации](symbols-0939.md#sym-938465)

<a id="sym-938550"></a>

## FCollectionContainer::~FCollectionContainer

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 68 · prototype

```
FCollectionContainer::~FCollectionContainer()
```

[Разбор связанной реализации](symbols-0939.md#sym-938466)

<a id="sym-938551"></a>

## FCollectionContainer::GetCollectionSource

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 70 · function

```
const TSharedRef<ICollectionSource> & FCollectionContainer::GetCollectionSource() const
```

Границы Ctags · строки 70–73

```
72 Возвращает CollectionSource
```

<a id="sym-938552"></a>

## FCollectionContainer::IsReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 75 · prototype

```
bool FCollectionContainer::IsReadOnly(ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938467)

<a id="sym-938553"></a>

## FCollectionContainer::SetReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 76 · prototype

```
void FCollectionContainer::SetReadOnly(ECollectionShareType::Type ShareType,bool bReadOnly)
```

[Разбор связанной реализации](symbols-0939.md#sym-938468)

<a id="sym-938554"></a>

## FCollectionContainer::IsHidden

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 77 · prototype

```
bool FCollectionContainer::IsHidden() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938469)

<a id="sym-938555"></a>

## FCollectionContainer::SetHidden

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 78 · prototype

```
void FCollectionContainer::SetHidden(bool bHidden)
```

[Разбор связанной реализации](symbols-0939.md#sym-938470)

<a id="sym-938556"></a>

## FCollectionContainer::HasCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 79 · prototype

```
bool FCollectionContainer::HasCollections() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938471)

<a id="sym-938557"></a>

## FCollectionContainer::GetCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 80 · prototype

```
void FCollectionContainer::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938472)

<a id="sym-938558"></a>

## FCollectionContainer::GetCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 81 · prototype

```
void FCollectionContainer::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938473)

<a id="sym-938559"></a>

## FCollectionContainer::GetCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 82 · prototype

```
void FCollectionContainer::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938474)

<a id="sym-938560"></a>

## FCollectionContainer::GetRootCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 83 · prototype

```
void FCollectionContainer::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938475)

<a id="sym-938561"></a>

## FCollectionContainer::GetRootCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 84 · prototype

```
void FCollectionContainer::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938476)

<a id="sym-938562"></a>

## FCollectionContainer::GetChildCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 85 · prototype

```
void FCollectionContainer::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938477)

<a id="sym-938563"></a>

## FCollectionContainer::GetChildCollectionNames

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 86 · prototype

```
void FCollectionContainer::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938478)

<a id="sym-938564"></a>

## FCollectionContainer::GetParentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 87 · prototype

```
TOptional<FCollectionNameType> FCollectionContainer::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938479)

<a id="sym-938565"></a>

## FCollectionContainer::CollectionExists

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 88 · prototype

```
bool FCollectionContainer::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938480)

<a id="sym-938566"></a>

## FCollectionContainer::GetAssetsInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 89 · prototype

```
bool FCollectionContainer::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & AssetPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938482)

<a id="sym-938567"></a>

## FCollectionContainer::GetObjectsInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 90 · prototype

```
bool FCollectionContainer::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938486)

<a id="sym-938568"></a>

## FCollectionContainer::GetClassesInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 91 · prototype

```
bool FCollectionContainer::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938484)

<a id="sym-938569"></a>

## FCollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 92 · prototype

```
void FCollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938488)

<a id="sym-938570"></a>

## FCollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 93 · prototype

```
void FCollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938489)

<a id="sym-938571"></a>

## FCollectionContainer::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 94 · prototype

```
void FCollectionContainer::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938490)

<a id="sym-938572"></a>

## FCollectionContainer::GetCollectionsStringForObject

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 95 · prototype

```
FString FCollectionContainer::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,bool bFullPaths=true) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938491)

<a id="sym-938573"></a>

## FCollectionContainer::MakeCollectionPath

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 96 · prototype

```
FString FCollectionContainer::MakeCollectionPath(FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938493)

<a id="sym-938574"></a>

## FCollectionContainer::CreateUniqueCollectionName

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 97 · prototype

```
void FCollectionContainer::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938494)

<a id="sym-938575"></a>

## FCollectionContainer::IsValidCollectionName

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 98 · prototype

```
bool FCollectionContainer::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938495)

<a id="sym-938576"></a>

## FCollectionContainer::CreateCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 99 · prototype

```
bool FCollectionContainer::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938496)

<a id="sym-938577"></a>

## FCollectionContainer::RenameCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 100 · prototype

```
bool FCollectionContainer::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938497)

<a id="sym-938578"></a>

## FCollectionContainer::ReparentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 101 · prototype

```
bool FCollectionContainer::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938498)

<a id="sym-938579"></a>

## FCollectionContainer::DestroyCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 102 · prototype

```
bool FCollectionContainer::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938499)

<a id="sym-938580"></a>

## FCollectionContainer::AddToCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 103 · prototype

```
bool FCollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938500)

<a id="sym-938581"></a>

## FCollectionContainer::AddToCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 104 · prototype

```
bool FCollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded=nullptr,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938501)

<a id="sym-938582"></a>

## FCollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 105 · prototype

```
bool FCollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938502)

<a id="sym-938583"></a>

## FCollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 106 · prototype

```
bool FCollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved=nullptr,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938503)

<a id="sym-938584"></a>

## FCollectionContainer::SetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 107 · prototype

```
bool FCollectionContainer::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938504)

<a id="sym-938585"></a>

## FCollectionContainer::GetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 108 · prototype

```
bool FCollectionContainer::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938505)

<a id="sym-938586"></a>

## FCollectionContainer::TestDynamicQuery

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 109 · prototype

```
bool FCollectionContainer::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938506)

<a id="sym-938587"></a>

## FCollectionContainer::EmptyCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 110 · prototype

```
bool FCollectionContainer::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938507)

<a id="sym-938588"></a>

## FCollectionContainer::SaveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 111 · prototype

```
bool FCollectionContainer::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938508)

<a id="sym-938589"></a>

## FCollectionContainer::UpdateCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 112 · prototype

```
bool FCollectionContainer::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938509)

<a id="sym-938590"></a>

## FCollectionContainer::GetCollectionStatusInfo

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 113 · prototype

```
bool FCollectionContainer::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938510)

<a id="sym-938591"></a>

## FCollectionContainer::HasCollectionColors

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 114 · prototype

```
bool FCollectionContainer::HasCollectionColors(TArray<FLinearColor> * OutColors=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938511)

<a id="sym-938592"></a>

## FCollectionContainer::GetCollectionColor

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 115 · prototype

```
bool FCollectionContainer::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938512)

<a id="sym-938593"></a>

## FCollectionContainer::SetCollectionColor

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 116 · prototype

```
bool FCollectionContainer::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938513)

<a id="sym-938594"></a>

## FCollectionContainer::GetCollectionStorageMode

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 117 · prototype

```
bool FCollectionContainer::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938514)

<a id="sym-938595"></a>

## FCollectionContainer::IsObjectInCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 118 · prototype

```
bool FCollectionContainer::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938515)

<a id="sym-938596"></a>

## FCollectionContainer::IsValidParentCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 119 · prototype

```
bool FCollectionContainer::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938517)

<a id="sym-938597"></a>

## FCollectionContainer::UpdateCaches

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 125 · prototype

```
bool FCollectionContainer::UpdateCaches(ECollectionCacheFlags ToUpdate)
```

[Разбор связанной реализации](symbols-0939.md#sym-938520)

Комментарий исходника

```
Returns false if the collection container's internal lock cannot be promoted preventing the cache from updating,
which can happen if the thread already holds a read lock then reenters and tries to promote to a write lock.
```

<a id="sym-938598"></a>

## FCollectionContainer::HandleFixupRedirectors

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 127 · prototype

```
void FCollectionContainer::HandleFixupRedirectors(ICollectionRedirectorFollower & InRedirectorFollower)
```

[Разбор связанной реализации](symbols-0939.md#sym-938521)

<a id="sym-938599"></a>

## FCollectionContainer::HandleRedirectorsDeleted

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 128 · prototype

```
bool FCollectionContainer::HandleRedirectorsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths,FText * OutError)
```

[Разбор связанной реализации](symbols-0939.md#sym-938522)

<a id="sym-938600"></a>

## FCollectionContainer::HandleObjectRenamed

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 129 · prototype

```
void FCollectionContainer::HandleObjectRenamed(const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath)
```

[Разбор связанной реализации](symbols-0939.md#sym-938523)

<a id="sym-938601"></a>

## FCollectionContainer::HandleObjectsDeleted

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 130 · prototype

```
void FCollectionContainer::HandleObjectsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

[Разбор связанной реализации](symbols-0939.md#sym-938524)

<a id="sym-938602"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 133 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FIsHiddenChangedEvent,FIsHiddenChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when the collection container's hidden state changes
```

<a id="sym-938603"></a>

## FCollectionContainer::OnIsHiddenChanged

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 134 · function

```
FIsHiddenChangedEvent & FCollectionContainer::OnIsHiddenChanged()
```

Границы Ctags · строки 134–134

```
134 Возвращает IsHiddenChangedEvent
```

<a id="sym-938604"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 137 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FCollectionCreatedEvent,FCollectionCreatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are created
```

<a id="sym-938605"></a>

## FCollectionContainer::OnCollectionCreated

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 138 · function

```
FCollectionCreatedEvent & FCollectionContainer::OnCollectionCreated()
```

Границы Ctags · строки 138–138

```
138 Возвращает CollectionCreatedEvent
```

<a id="sym-938606"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 141 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FCollectionDestroyedEvent,FCollectionDestroyedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are destroyed
```

<a id="sym-938607"></a>

## FCollectionContainer::OnCollectionDestroyed

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 142 · function

```
FCollectionDestroyedEvent & FCollectionContainer::OnCollectionDestroyed()
```

Границы Ctags · строки 142–142

```
142 Возвращает CollectionDestroyedEvent
```

<a id="sym-938608"></a>

## FCollectionContainer::OnAssetsAddedToCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 145 · function

```
FOnAssetsAddedToCollection & FCollectionContainer::OnAssetsAddedToCollection()
```

Границы Ctags · строки 145–145

```
145 Возвращает AssetsAddedToCollectionDelegate
```

<a id="sym-938609"></a>

## FCollectionContainer::OnAssetsRemovedFromCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 148 · function

```
FOnAssetsRemovedFromCollection & FCollectionContainer::OnAssetsRemovedFromCollection()
```

Границы Ctags · строки 148–148

```
148 Возвращает AssetsRemovedFromCollectionDelegate
```

<a id="sym-938610"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 151 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FCollectionRenamedEvent,FCollectionRenamedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are renamed
```

<a id="sym-938611"></a>

## FCollectionContainer::OnCollectionRenamed

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 152 · function

```
FCollectionRenamedEvent & FCollectionContainer::OnCollectionRenamed()
```

Границы Ctags · строки 152–152

```
152 Возвращает CollectionRenamedEvent
```

<a id="sym-938612"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 155 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FCollectionReparentedEvent,FCollectionReparentedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are re-parented
```

<a id="sym-938613"></a>

## FCollectionContainer::OnCollectionReparented

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 156 · function

```
FCollectionReparentedEvent & FCollectionContainer::OnCollectionReparented()
```

Границы Ctags · строки 156–156

```
156 Возвращает CollectionReparentedEvent
```

<a id="sym-938614"></a>

## FCollectionContainer::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 159 · prototype

```
FCollectionContainer::DECLARE_DERIVED_EVENT(FCollectionContainer,ICollectionContainer::FCollectionUpdatedEvent,FCollectionUpdatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections is updated, or otherwise changed and we can't tell exactly how (eg, after updating from source control and merging)
```

<a id="sym-938615"></a>

## FCollectionContainer::OnCollectionUpdated

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 160 · function

```
FCollectionUpdatedEvent & FCollectionContainer::OnCollectionUpdated()
```

Границы Ctags · строки 160–160

```
160 Возвращает CollectionUpdatedEvent
```

<a id="sym-938616"></a>

## FCollectionContainer::OnRemovedFromCollectionManager

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 162 · prototype

```
void FCollectionContainer::OnRemovedFromCollectionManager()
```

[Разбор связанной реализации](symbols-0939.md#sym-938525)

<a id="sym-938617"></a>

## FCollectionContainer::TickFileCache

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 165 · prototype

```
void FCollectionContainer::TickFileCache()
```

[Разбор связанной реализации](symbols-0939.md#sym-938526)

Комментарий исходника

```
Tick this collection container so it can process any file cache events
```

<a id="sym-938618"></a>

## FCollectionContainer::LoadCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 169 · prototype

```
void FCollectionContainer::LoadCollections()
```

[Разбор связанной реализации](symbols-0939.md#sym-938527)

Комментарий исходника

```
Loads all collection files from disk. Must only be called from constructor as it does not lock for the full duration.
```

<a id="sym-938619"></a>

## FCollectionContainer::ShouldUseSCC

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 172 · prototype

```
bool FCollectionContainer::ShouldUseSCC(ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938530)

Комментарий исходника

```
Returns true if the specified share type requires source control
```

<a id="sym-938620"></a>

## FCollectionContainer::GetCollectionFilename

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 175 · prototype

```
FString FCollectionContainer::GetCollectionFilename(const FName & InCollectionName,const ECollectionShareType::Type InCollectionShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938531)

Комментарий исходника

```
Given a collection name and share type, work out the full filename for the collection to use on disk
```

<a id="sym-938621"></a>

## FCollectionContainer::GetReadOnlyMask

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 178 · prototype

```
uint8 FCollectionContainer::GetReadOnlyMask(ECollectionShareType::Type ShareType)
```

[Разбор связанной реализации](symbols-0939.md#sym-938532)

Комментарий исходника

```
Returns the read-only bit mask for the specified share type.
```

<a id="sym-938622"></a>

## FCollectionContainer::IsReadOnly

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 180 · prototype

```
bool FCollectionContainer::IsReadOnly(FCollectionScopeLock & InGuard,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938533)

<a id="sym-938623"></a>

## FCollectionContainer::ValidateWritable

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 183 · prototype

```
bool FCollectionContainer::ValidateWritable(FCollectionScopeLock & InGuard,ECollectionShareType::Type ShareType,FText * OutError) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938534)

Комментарий исходника

```
Returns whether the collection container is in a valid state for writing
```

<a id="sym-938624"></a>

## FCollectionContainer::AddCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 186 · prototype

```
bool FCollectionContainer::AddCollection(FCollectionScopeLock_Write & InGuard,const TSharedRef<FCollection> & CollectionRef,ECollectionShareType::Type ShareType)
```

[Разбор связанной реализации](symbols-0939.md#sym-938535)

Комментарий исходника

```
Adds a collection to the lookup maps
```

<a id="sym-938625"></a>

## FCollectionContainer::RemoveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 189 · prototype

```
bool FCollectionContainer::RemoveCollection(FCollectionScopeLock_Write & InGuard,const TSharedRef<FCollection> & CollectionRef,ECollectionShareType::Type ShareType)
```

[Разбор связанной реализации](symbols-0939.md#sym-938536)

Комментарий исходника

```
Removes a collection from the lookup maps
```

<a id="sym-938626"></a>

## FCollectionContainer::RemoveObjectFromCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 192 · prototype

```
void FCollectionContainer::RemoveObjectFromCollections(FCollectionScopeLock_Write & InGuard,const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutUpdatedCollections)
```

[Разбор связанной реализации](symbols-0939.md#sym-938537)

Комментарий исходника

```
Removes an object from any collections that contain it
```

<a id="sym-938627"></a>

## FCollectionContainer::ReplaceObjectInCollections

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 195 · prototype

```
void FCollectionContainer::ReplaceObjectInCollections(FCollectionScopeLock_Write & InGuard,const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath,TArray<FCollectionNameType> & OutUpdatedCollections)
```

[Разбор связанной реализации](symbols-0939.md#sym-938538)

Комментарий исходника

```
Replaces an object with another in any collections that contain it
```

<a id="sym-938628"></a>

## FCollectionContainer::InternalSaveCollection

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 204 · prototype

```
bool FCollectionContainer::InternalSaveCollection(FCollectionScopeLock_Write &,const TSharedRef<FCollection> & CollectionRef,FText * OutError,bool bForceCommitToRevisionControl)
```

[Разбор связанной реализации](symbols-0939.md#sym-938539)

Комментарий исходника

```
Internal common functionality for saving a collection
bForceCommitToRevisionControl - If the collection's storage mode will save it to source control, then
bForceCommitToRevisionControl will ensure that it is committed after save.  If this is false, then the collection
will be left as a modified file which can be advantageous for slow source control servers.
```

<a id="sym-938629"></a>

## FCollectionContainer::IsValidParentCollection_Locked

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 210 · prototype

```
bool FCollectionContainer::IsValidParentCollection_Locked(FCollectionScopeLock & InGuard,FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938518)

Комментарий исходника

```
Internal version of IsValidParentCollection to avoid taking lock recursively.
Cache must be updated for recursion before calling.
```

<a id="sym-938630"></a>

## FCollectionContainer::CollectionExists_Locked

Source/Developer/CollectionManager/Private/CollectionContainer.h, строка 216 · prototype

```
bool FCollectionContainer::CollectionExists_Locked(FCollectionScopeLock & InGuard,FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938481)

Комментарий исходника

```
Check if the given collection exists.
Using the public API function risks acquiring the lock recursively.
```

<a id="sym-938631"></a>

## FCollectionManager::FCollectionManager

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 15 · function

```
FCollectionManager::FCollectionManager()
```

AST · строки 15–33

```
16 Инициализирует — : ProjectCollectionContainer(MakeShared<FCollectionContainer>(*this, MakeShared<FProjectCollectionSource>()))
18 Записывает в bNoFixupRedirectors значение FParse::Param(FCommandLine::Get(), TEXT("NoFixupRedirectorsInCollections"))
20 Вызывает CollectionContainers.Emplace(StaticCastSharedRef<FCollectionContainer>(ProjectCollectionContainer))
22 Вызывает ProjectCollectionContainer->OnCollectionCreated().AddRaw(this, &FCollectionManager::CollectionCreated)
23 Вызывает ProjectCollectionContainer->OnCollectionDestroyed().AddRaw(this, &FCollectionManager::CollectionDestroyed)
24 Вызывает ProjectCollectionContainer->OnAssetsAddedToCollection().AddRaw(this, &FCollectionManager::AssetsAddedToCollection)
25 Вызывает ProjectCollectionContainer->OnAssetsRemovedFromCollection().AddRaw(this, &FCollectionManager::AssetsRemovedFromCollection)
26 Вызывает ProjectCollectionContainer->OnCollectionRenamed().AddRaw(this, &FCollectionManager::CollectionRenamed)
27 Вызывает ProjectCollectionContainer->OnCollectionReparented().AddRaw(this, &FCollectionManager::CollectionReparented)
28 Вызывает ProjectCollectionContainer->OnCollectionUpdated().AddRaw(this, &FCollectionManager::CollectionUpdated)
30 Вызывает InitializeCollectionContainer(StaticCastSharedRef<FCollectionContainer>(ProjectCollectionContainer))
32 Записывает в TickFileCacheDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FCollectionManager::TickFileCache), 1.0f)
```

<a id="sym-938632"></a>

## FCollectionManager::~FCollectionManager

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 35 · function

```
FCollectionManager::~FCollectionManager()
```

AST · строки 35–52

```
37 Вызывает FTSTicker::RemoveTicker(TickFileCacheDelegateHandle)
39 Вызывает ProjectCollectionContainer->OnCollectionCreated().RemoveAll(this)
40 Вызывает ProjectCollectionContainer->OnCollectionDestroyed().RemoveAll(this)
41 Вызывает ProjectCollectionContainer->OnAssetsAddedToCollection().RemoveAll(this)
42 Вызывает ProjectCollectionContainer->OnAssetsRemovedFromCollection().RemoveAll(this)
43 Вызывает ProjectCollectionContainer->OnCollectionRenamed().RemoveAll(this)
44 Вызывает ProjectCollectionContainer->OnCollectionReparented().RemoveAll(this)
45 Вызывает ProjectCollectionContainer->OnCollectionUpdated().RemoveAll(this)
48 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
50   Вызывает CollectionContainer->OnRemovedFromCollectionManager()
```

<a id="sym-938633"></a>

## FCollectionManager::GetProjectCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 54 · function

```
const TSharedRef<ICollectionContainer> & FCollectionManager::GetProjectCollectionContainer() const
```

Границы Ctags · строки 54–57

```
56 Возвращает ProjectCollectionContainer
```

<a id="sym-938634"></a>

## FCollectionManager::AddCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 59 · function

```
TSharedPtr<ICollectionContainer> FCollectionManager::AddCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource)
```

AST · строки 59–89

```
61 Вызывает check(CollectionSource->GetName() != NAME_None)
63 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
66   Если (CollectionContainer->GetCollectionSource() == CollectionSource)
68     Вызывает UE_LOGF(LogCollectionManager, Warning, "Collection source '%ls' already added.", *CollectionSource->GetName().ToString())
69     Возвращает nullptr
73   Если (CollectionContainer->GetCollectionSource()->GetName() == CollectionSource->GetName())
75     Вызывает UE_LOGF(LogCollectionManager, Warning, "Collection source shares the same name with existing collection container '%ls'.", *CollectionSource->GetName().ToString())
76     Возвращает nullptr
80 Объявляет — TSharedRef<FCollectionContainer> CollectionContainer = MakeShared<FCollectionContainer>(*this, CollectionSource);
82 Вызывает CollectionContainers.Emplace(CollectionContainer)
84 Вызывает InitializeCollectionContainer(CollectionContainer)
86 Вызывает OnCollectionContainerCreated().Broadcast(CollectionContainer)
88 Возвращает CollectionContainer
```

<a id="sym-938635"></a>

## FCollectionManager::RemoveCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 91 · function

```
bool FCollectionManager::RemoveCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

AST · строки 91–112

```
94 Если (ProjectCollectionContainer != CollectionContainer)
96   Цикл — for (auto It = CollectionContainers.CreateIterator(); It; ++It)
98     Если ((*It).Get() == &CollectionContainer.Get())
101       Вызывает (*It)->OnRemovedFromCollectionManager()
103       Вызывает It.RemoveCurrent()
105       Вызывает OnCollectionContainerDestroyed().Broadcast(CollectionContainer)
106       Возвращает true
111 Возвращает false
```

<a id="sym-938636"></a>

## FCollectionManager::HasCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 114 · function

```
bool FCollectionManager::HasCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer) const
```

Возвращает результат CollectionContainers.Contains с аргументами CollectionContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает CollectionContainers.Contains(CollectionContainer)
```

<a id="sym-938637"></a>

## FCollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 119 · function

```
TSharedPtr<ICollectionContainer> FCollectionManager::FindCollectionContainer(FName CollectionSourceName) const
```

AST · строки 119–131

```
121 Если (CollectionSourceName.IsNone())
123   Возвращает nullptr
126 Объявляет — const TSharedPtr<FCollectionContainer>* Match = CollectionContainers.FindByPredicate([&CollectionSourceName](const TSharedPtr<FCollectionContainer>& CollectionContainer) { return CollectionSourceName == CollectionContainer->GetCollectionSource()->GetName(); });
130 Возвращает Match != nullptr ? *Match : nullptr
```

<a id="sym-938638"></a>

## FCollectionManager::FindCollectionContainer::__anondcd822520102

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 127 · function

```
FCollectionManager::FindCollectionContainer::__anondcd822520102(const TSharedPtr<FCollectionContainer>& CollectionContainer)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [&CollectionSourceName]
128 Возвращает CollectionSourceName == CollectionContainer->GetCollectionSource()->GetName()
```

<a id="sym-938639"></a>

## FCollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 133 · function

```
TSharedPtr<ICollectionContainer> FCollectionManager::FindCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource) const
```

AST · строки 133–140

```
135 Объявляет — const TSharedPtr<FCollectionContainer>* Match = CollectionContainers.FindByPredicate([&CollectionSource](const TSharedPtr<FCollectionContainer>& CollectionContainer) { return CollectionSource == CollectionContainer->GetCollectionSource(); });
139 Возвращает Match != nullptr ? *Match : nullptr
```

<a id="sym-938640"></a>

## FCollectionManager::FindCollectionContainer::__anondcd822520202

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 136 · function

```
FCollectionManager::FindCollectionContainer::__anondcd822520202(const TSharedPtr<FCollectionContainer>& CollectionContainer)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&CollectionSource]
137 Возвращает CollectionSource == CollectionContainer->GetCollectionSource()
```

<a id="sym-938641"></a>

## FCollectionManager::GetCollectionContainers

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 142 · function

```
void FCollectionManager::GetCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

AST · строки 142–149

```
144 Вызывает OutCollectionContainers.Reset(CollectionContainers.Num())
145 Вызывает Algo::Transform(CollectionContainers, OutCollectionContainers, [](const TSharedPtr<FCollectionContainer>& CollectionContainer) { return CollectionContainer; })
```

<a id="sym-938642"></a>

## FCollectionManager::GetCollectionContainers::__anondcd822520302

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 146 · function

```
FCollectionManager::GetCollectionContainers::__anondcd822520302(const TSharedPtr<FCollectionContainer>& CollectionContainer)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — []
147 Возвращает CollectionContainer
```

<a id="sym-938643"></a>

## FCollectionManager::GetVisibleCollectionContainers

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 151 · function

```
void FCollectionManager::GetVisibleCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

AST · строки 151–165

```
153 Вызывает OutCollectionContainers.Reset(CollectionContainers.Num())
154 Вызывает Algo::TransformIf( CollectionContainers, OutCollectionContainers, [](const TSharedPtr<FCollectionContainer>& CollectionContainer) { return !CollectionContainer->IsHidden(); }, [](const TSharedPtr<FCollectionContainer>& CollectionContainer) { return CollectionContainer; })
```

<a id="sym-938644"></a>

## FCollectionManager::GetVisibleCollectionContainers::__anondcd822520402

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 158 · function

```
FCollectionManager::GetVisibleCollectionContainers::__anondcd822520402(const TSharedPtr<FCollectionContainer>& CollectionContainer)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Возвращает !CollectionContainer->IsHidden()
```

<a id="sym-938645"></a>

## FCollectionManager::GetVisibleCollectionContainers::__anondcd822520502

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 162 · function

```
FCollectionManager::GetVisibleCollectionContainers::__anondcd822520502(const TSharedPtr<FCollectionContainer>& CollectionContainer)
```

Лямбда AST · строки 162–164

```
161 Захват лямбды — []
163 Возвращает CollectionContainer
```

<a id="sym-938646"></a>

## FCollectionManager::TryParseCollectionPath

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 167 · function

```
bool FCollectionManager::TryParseCollectionPath(const FString & CollectionPath,TSharedPtr<ICollectionContainer> * OutCollectionContainer,FName * OutCollectionName,ECollectionShareType::Type * OutShareType) const
```

AST · строки 167–256

```
169 Если (CollectionPath.IsEmpty())
171   Возвращает false
175 Если (CollectionPath[0] != TEXT('/'))
177   Если (OutCollectionContainer != nullptr)
179     Записывает в *OutCollectionContainer значение GetProjectCollectionContainer()
182   Если (OutCollectionName != nullptr)
184     Записывает в *OutCollectionName значение FName(CollectionPath)
187   Если (OutShareType != nullptr)
189     Записывает в *OutShareType значение ECollectionShareType::CST_All
192   Возвращает true
195 Объявляет — TArray<FString> CollectionPathParts;
196 Вызывает CollectionPath.ParseIntoArray(CollectionPathParts, TEXT("/"))
199 Если (CollectionPathParts.Num() == 2)
201   Если (OutCollectionContainer)
203     Записывает в *OutCollectionContainer значение FindCollectionContainer(FName(CollectionPathParts[0], FNAME_Find))
205     Если (!OutCollectionContainer->IsValid())
207       Возвращает false
211   Если (OutCollectionName != nullptr)
213     Записывает в *OutCollectionName значение FName(CollectionPathParts[1])
216   Если (OutShareType != nullptr)
218     Записывает в *OutShareType значение ECollectionShareType::CST_All
221   Возвращает true
225 Если (CollectionPathParts.Num() == 3)
227   Если (OutCollectionContainer)
229     Записывает в *OutCollectionContainer значение FindCollectionContainer(FName(CollectionPathParts[0], FNAME_Find))
231     Если (!OutCollectionContainer->IsValid())
233       Возвращает false
237   Если (OutCollectionName != nullptr)
239     Записывает в *OutCollectionName значение FName(CollectionPathParts[2])
242   Если (OutShareType != nullptr)
244     Записывает в *OutShareType значение ECollectionShareType::FromString(*CollectionPathParts[1])
246     Если (*OutShareType == ECollectionShareType::CST_All)
248       Возвращает false
252   Возвращает true
255 Возвращает false
```

<a id="sym-938647"></a>

## FCollectionManager::HasCollections

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 258 · function

```
bool FCollectionManager::HasCollections() const
```

Возвращает результат ProjectCollectionContainer->HasCollections без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ProjectCollectionContainer->HasCollections()
```

<a id="sym-938648"></a>

## FCollectionManager::GetCollections

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 263 · function

```
void FCollectionManager::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

Передаёт управление ProjectCollectionContainer->GetCollections с аргументами OutCollections. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает ProjectCollectionContainer->GetCollections(OutCollections)
```

<a id="sym-938649"></a>

## FCollectionManager::GetCollections

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 268 · function

```
void FCollectionManager::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

Передаёт управление ProjectCollectionContainer->GetCollections с аргументами CollectionName, OutCollections. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает ProjectCollectionContainer->GetCollections(CollectionName, OutCollections)
```

<a id="sym-938650"></a>

## FCollectionManager::GetCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 273 · function

```
void FCollectionManager::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Передаёт управление ProjectCollectionContainer->GetCollectionNames с аргументами ShareType, CollectionNames. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает ProjectCollectionContainer->GetCollectionNames(ShareType, CollectionNames)
```

<a id="sym-938651"></a>

## FCollectionManager::GetRootCollections

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 278 · function

```
void FCollectionManager::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

Передаёт управление ProjectCollectionContainer->GetRootCollections с аргументами OutCollections. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает ProjectCollectionContainer->GetRootCollections(OutCollections)
```

<a id="sym-938652"></a>

## FCollectionManager::GetRootCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 283 · function

```
void FCollectionManager::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Передаёт управление ProjectCollectionContainer->GetRootCollectionNames с аргументами ShareType, CollectionNames. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает ProjectCollectionContainer->GetRootCollectionNames(ShareType, CollectionNames)
```

<a id="sym-938653"></a>

## FCollectionManager::GetChildCollections

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 288 · function

```
void FCollectionManager::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

Передаёт управление ProjectCollectionContainer->GetChildCollections с аргументами CollectionName, ShareType, OutCollections. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает ProjectCollectionContainer->GetChildCollections(CollectionName, ShareType, OutCollections)
```

<a id="sym-938654"></a>

## FCollectionManager::GetChildCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 293 · function

```
void FCollectionManager::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

Передаёт управление ProjectCollectionContainer->GetChildCollectionNames с аргументами CollectionName, ShareType, ChildShareType, CollectionNames. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает ProjectCollectionContainer->GetChildCollectionNames(CollectionName, ShareType, ChildShareType, CollectionNames)
```

<a id="sym-938655"></a>

## FCollectionManager::GetParentCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 298 · function

```
TOptional<FCollectionNameType> FCollectionManager::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Возвращает результат ProjectCollectionContainer->GetParentCollection с аргументами CollectionName, ShareType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает ProjectCollectionContainer->GetParentCollection(CollectionName, ShareType)
```

<a id="sym-938656"></a>

## FCollectionManager::CollectionExists

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 303 · function

```
bool FCollectionManager::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Возвращает результат ProjectCollectionContainer->CollectionExists с аргументами CollectionName, ShareType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает ProjectCollectionContainer->CollectionExists(CollectionName, ShareType)
```

<a id="sym-938657"></a>

## FCollectionManager::GetAssetsInCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 308 · function

```
bool FCollectionManager::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & AssetsPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

Возвращает результат ProjectCollectionContainer->GetAssetsInCollection с аргументами CollectionName, ShareType, AssetsPaths, RecursionMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает ProjectCollectionContainer->GetAssetsInCollection(CollectionName, ShareType, AssetsPaths, RecursionMode)
```

<a id="sym-938658"></a>

## FCollectionManager::GetClassesInCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 313 · function

```
bool FCollectionManager::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

Возвращает результат ProjectCollectionContainer->GetClassesInCollection с аргументами CollectionName, ShareType, ClassPaths, RecursionMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает ProjectCollectionContainer->GetClassesInCollection(CollectionName, ShareType, ClassPaths, RecursionMode)
```

<a id="sym-938659"></a>

## FCollectionManager::GetObjectsInCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 318 · function

```
bool FCollectionManager::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode) const
```

Возвращает результат ProjectCollectionContainer->GetObjectsInCollection с аргументами CollectionName, ShareType, ObjectPaths, RecursionMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает ProjectCollectionContainer->GetObjectsInCollection(CollectionName, ShareType, ObjectPaths, RecursionMode)
```

<a id="sym-938660"></a>

## FCollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 323 · function

```
void FCollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode) const
```

Передаёт управление ProjectCollectionContainer->GetCollectionsContainingObject с аргументами ObjectPath, ShareType, OutCollectionNames, RecursionMode. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает ProjectCollectionContainer->GetCollectionsContainingObject(ObjectPath, ShareType, OutCollectionNames, RecursionMode)
```

<a id="sym-938661"></a>

## FCollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 328 · function

```
void FCollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode) const
```

Передаёт управление ProjectCollectionContainer->GetCollectionsContainingObject с аргументами ObjectPath, OutCollections, RecursionMode. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает ProjectCollectionContainer->GetCollectionsContainingObject(ObjectPath, OutCollections, RecursionMode)
```

<a id="sym-938662"></a>

## FCollectionManager::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 333 · function

```
void FCollectionManager::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode) const
```

Передаёт управление ProjectCollectionContainer->GetCollectionsContainingObjects с аргументами ObjectPaths, OutCollectionsAndMatchedObjects, RecursionMode. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает ProjectCollectionContainer->GetCollectionsContainingObjects(ObjectPaths, OutCollectionsAndMatchedObjects, RecursionMode)
```

<a id="sym-938663"></a>

## FCollectionManager::GetCollectionsStringForObject

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 338 · function

```
FString FCollectionManager::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode,bool bFullPaths) const
```

Возвращает результат ProjectCollectionContainer->GetCollectionsStringForObject с аргументами ObjectPath, ShareType, RecursionMode, bFullPaths. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает ProjectCollectionContainer->GetCollectionsStringForObject(ObjectPath, ShareType, RecursionMode, bFullPaths)
```

<a id="sym-938664"></a>

## FCollectionManager::CreateUniqueCollectionName

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 343 · function

```
void FCollectionManager::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

Передаёт управление ProjectCollectionContainer->CreateUniqueCollectionName с аргументами BaseName, ShareType, OutCollectionName. Сам вызов записан как отдельная инструкция.

AST · строки 343–346

```
345 Вызывает ProjectCollectionContainer->CreateUniqueCollectionName(BaseName, ShareType, OutCollectionName)
```

<a id="sym-938665"></a>

## FCollectionManager::IsValidCollectionName

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 348 · function

```
bool FCollectionManager::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->IsValidCollectionName с аргументами CollectionName, ShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает ProjectCollectionContainer->IsValidCollectionName(CollectionName, ShareType, OutError)
```

<a id="sym-938666"></a>

## FCollectionManager::CreateCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 353 · function

```
bool FCollectionManager::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->CreateCollection с аргументами CollectionName, ShareType, StorageMode, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает ProjectCollectionContainer->CreateCollection(CollectionName, ShareType, StorageMode, OutError)
```

<a id="sym-938667"></a>

## FCollectionManager::RenameCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 358 · function

```
bool FCollectionManager::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->RenameCollection с аргументами CurrentCollectionName, CurrentShareType, NewCollectionName, NewShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает ProjectCollectionContainer->RenameCollection(CurrentCollectionName, CurrentShareType, NewCollectionName, NewShareType, OutError)
```

<a id="sym-938668"></a>

## FCollectionManager::ReparentCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 363 · function

```
bool FCollectionManager::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->ReparentCollection с аргументами CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–366

```
365 Возвращает ProjectCollectionContainer->ReparentCollection(CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError)
```

<a id="sym-938669"></a>

## FCollectionManager::DestroyCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 368 · function

```
bool FCollectionManager::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->DestroyCollection с аргументами CollectionName, ShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает ProjectCollectionContainer->DestroyCollection(CollectionName, ShareType, OutError)
```

<a id="sym-938670"></a>

## FCollectionManager::AddToCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 373 · function

```
bool FCollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError)
```

AST · строки 373–376

```
375 Возвращает AddToCollection(CollectionName, ShareType, MakeArrayView(&ObjectPath, 1))
```

<a id="sym-938671"></a>

## FCollectionManager::AddToCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 378 · function

```
bool FCollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->AddToCollection с аргументами CollectionName, ShareType, ObjectPaths, OutNumAdded, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает ProjectCollectionContainer->AddToCollection(CollectionName, ShareType, ObjectPaths, OutNumAdded, OutError)
```

<a id="sym-938672"></a>

## FCollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 383 · function

```
bool FCollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError)
```

AST · строки 383–386

```
385 Возвращает RemoveFromCollection(CollectionName, ShareType, MakeArrayView(&ObjectPath, 1), nullptr, OutError)
```

<a id="sym-938673"></a>

## FCollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 388 · function

```
bool FCollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->RemoveFromCollection с аргументами CollectionName, ShareType, ObjectPaths, OutNumRemoved, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 388–391

```
390 Возвращает ProjectCollectionContainer->RemoveFromCollection(CollectionName, ShareType, ObjectPaths, OutNumRemoved, OutError)
```

<a id="sym-938674"></a>

## FCollectionManager::SetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 393 · function

```
bool FCollectionManager::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->SetDynamicQueryText с аргументами CollectionName, ShareType, InQueryText, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает ProjectCollectionContainer->SetDynamicQueryText(CollectionName, ShareType, InQueryText, OutError)
```

<a id="sym-938675"></a>

## FCollectionManager::GetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 398 · function

```
bool FCollectionManager::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->GetDynamicQueryText с аргументами CollectionName, ShareType, OutQueryText, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает ProjectCollectionContainer->GetDynamicQueryText(CollectionName, ShareType, OutQueryText, OutError)
```

<a id="sym-938676"></a>

## FCollectionManager::TestDynamicQuery

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 403 · function

```
bool FCollectionManager::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->TestDynamicQuery с аргументами CollectionName, ShareType, InContext, OutResult, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает ProjectCollectionContainer->TestDynamicQuery(CollectionName, ShareType, InContext, OutResult, OutError)
```

<a id="sym-938677"></a>

## FCollectionManager::EmptyCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 408 · function

```
bool FCollectionManager::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->EmptyCollection с аргументами CollectionName, ShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает ProjectCollectionContainer->EmptyCollection(CollectionName, ShareType, OutError)
```

<a id="sym-938678"></a>

## FCollectionManager::SaveCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 413 · function

```
bool FCollectionManager::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

AST · строки 413–416

```
415 Возвращает ProjectCollectionContainer->SaveCollection(CollectionName, ShareType, OutError)
415 Операция — ;
```

<a id="sym-938679"></a>

## FCollectionManager::UpdateCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 418 · function

```
bool FCollectionManager::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->UpdateCollection с аргументами CollectionName, ShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает ProjectCollectionContainer->UpdateCollection(CollectionName, ShareType, OutError)
```

<a id="sym-938680"></a>

## FCollectionManager::GetCollectionStatusInfo

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 423 · function

```
bool FCollectionManager::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->GetCollectionStatusInfo с аргументами CollectionName, ShareType, OutStatusInfo, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает ProjectCollectionContainer->GetCollectionStatusInfo(CollectionName, ShareType, OutStatusInfo, OutError)
```

<a id="sym-938681"></a>

## FCollectionManager::HasCollectionColors

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 428 · function

```
bool FCollectionManager::HasCollectionColors(TArray<FLinearColor> * OutColors) const
```

Возвращает результат ProjectCollectionContainer->HasCollectionColors с аргументами OutColors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает ProjectCollectionContainer->HasCollectionColors(OutColors)
```

<a id="sym-938682"></a>

## FCollectionManager::GetCollectionColor

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 433 · function

```
bool FCollectionManager::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->GetCollectionColor с аргументами CollectionName, ShareType, OutColor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает ProjectCollectionContainer->GetCollectionColor(CollectionName, ShareType, OutColor, OutError)
```

<a id="sym-938683"></a>

## FCollectionManager::SetCollectionColor

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 438 · function

```
bool FCollectionManager::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError)
```

Возвращает результат ProjectCollectionContainer->SetCollectionColor с аргументами CollectionName, ShareType, NewColor, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–441

```
440 Возвращает ProjectCollectionContainer->SetCollectionColor(CollectionName, ShareType, NewColor, OutError)
```

<a id="sym-938684"></a>

## FCollectionManager::GetCollectionStorageMode

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 443 · function

```
bool FCollectionManager::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->GetCollectionStorageMode с аргументами CollectionName, ShareType, OutStorageMode, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает ProjectCollectionContainer->GetCollectionStorageMode(CollectionName, ShareType, OutStorageMode, OutError)
```

<a id="sym-938685"></a>

## FCollectionManager::IsObjectInCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 448 · function

```
bool FCollectionManager::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->IsObjectInCollection с аргументами ObjectPath, CollectionName, ShareType, RecursionMode, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает ProjectCollectionContainer->IsObjectInCollection(ObjectPath, CollectionName, ShareType, RecursionMode, OutError)
```

<a id="sym-938686"></a>

## FCollectionManager::IsValidParentCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 453 · function

```
bool FCollectionManager::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

Возвращает результат ProjectCollectionContainer->IsValidParentCollection с аргументами CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает ProjectCollectionContainer->IsValidParentCollection(CollectionName, ShareType, ParentCollectionName, ParentShareType, OutError)
```

<a id="sym-938687"></a>

## FCollectionManager::HandleFixupRedirectors

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 458 · function

```
void FCollectionManager::HandleFixupRedirectors(ICollectionRedirectorFollower & InRedirectorFollower)
```

AST · строки 458–469

```
460 Если (bNoFixupRedirectors)
462   Завершает вызов без значения
465 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
467   Вызывает CollectionContainer->HandleFixupRedirectors(InRedirectorFollower)
```

<a id="sym-938688"></a>

## FCollectionManager::HandleRedirectorsDeleted

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 471 · function

```
bool FCollectionManager::HandleRedirectorsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths,FText * OutError)
```

AST · строки 471–496

```
473 Если (ObjectPaths.IsEmpty())
475   Возвращает true
478 Объявляет — bool bResult = true;
479 Объявляет — FTextBuilder ErrorBuilder;
480 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
482   Объявляет — FText Error;
483   Если (!CollectionContainer->HandleRedirectorsDeleted(ObjectPaths, &Error))
485     Записывает в bResult значение false
486     Вызывает ErrorBuilder.AppendLine(Error)
490 Если (OutError)
492   Записывает в *OutError значение ErrorBuilder.ToText()
495 Возвращает bResult
```

<a id="sym-938689"></a>

## FCollectionManager::HandleRedirectorDeleted

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 498 · function

```
bool FCollectionManager::HandleRedirectorDeleted(const FSoftObjectPath & ObjectPath,FText * Error)
```

AST · строки 498–501

```
500 Возвращает HandleRedirectorsDeleted(MakeArrayView(&ObjectPath, 1), Error)
```

<a id="sym-938690"></a>

## FCollectionManager::HandleObjectRenamed

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 503 · function

```
void FCollectionManager::HandleObjectRenamed(const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath)
```

AST · строки 503–509

```
505 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
507   Вызывает CollectionContainer->HandleObjectRenamed(OldObjectPath, NewObjectPath)
```

<a id="sym-938691"></a>

## FCollectionManager::HandleObjectsDeleted

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 511 · function

```
void FCollectionManager::HandleObjectsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

AST · строки 511–530

```
513 Вызывает check(IsInGameThread())
515 Если (ObjectPaths.IsEmpty())
517   Завершает вызов без значения
520 Если (SuppressObjectDeletionRefCount > 0)
522   Вызывает DeferredDeletedObjects.Append(ObjectPaths)
523   Завершает вызов без значения
526 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
528   Вызывает CollectionContainer->HandleObjectsDeleted(ObjectPaths)
```

<a id="sym-938692"></a>

## FCollectionManager::HandleObjectDeleted

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 532 · function

```
void FCollectionManager::HandleObjectDeleted(const FSoftObjectPath & ObjectPath)
```

AST · строки 532–535

```
534 Вызывает HandleObjectsDeleted(MakeArrayView(&ObjectPath, 1))
```

<a id="sym-938693"></a>

## FCollectionManager::SuppressObjectDeletionHandling

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 537 · function

```
void FCollectionManager::SuppressObjectDeletionHandling()
```

AST · строки 537–542

```
539 Вызывает check(IsInGameThread())
541 Операция — SuppressObjectDeletionRefCount++
```

<a id="sym-938694"></a>

## FCollectionManager::ResumeObjectDeletionHandling

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 544 · function

```
void FCollectionManager::ResumeObjectDeletionHandling()
```

AST · строки 544–560

```
546 Вызывает check(IsInGameThread())
548 Объявляет — int32 PrevRefCount = SuppressObjectDeletionRefCount--;
549 Вызывает ensure(PrevRefCount >= 1)
551 Если (PrevRefCount == 1 && !DeferredDeletedObjects.IsEmpty())
553   Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
555     Вызывает CollectionContainer->HandleObjectsDeleted(DeferredDeletedObjects)
558   Вызывает DeferredDeletedObjects.Empty()
```

<a id="sym-938695"></a>

## FCollectionManager::InitializeCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 562 · function

```
void FCollectionManager::InitializeCollectionContainer(const TSharedRef<FCollectionContainer> & CollectionContainer)
```

AST · строки 562–572

```
565 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [CollectionContainerWeakPtr = CollectionContainer.ToWeakPtr()]() { if (TSharedPtr<FCollectionContainer> CollectionContainerSharedPtr = CollectionContainerWeakPtr.Pin()) { CollectionContainerSharedPtr->UpdateCaches(ECollectionCacheFlags::All); } })
```

<a id="sym-938696"></a>

## FCollectionManager::InitializeCollectionContainer::__anondcd822520602

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 566 · function

```
FCollectionManager::InitializeCollectionContainer::__anondcd822520602()
```

Лямбда AST · строки 566–571

```
565 Захват лямбды — [CollectionContainerWeakPtr = CollectionContainer.ToWeakPtr()]
567 Если (TSharedPtr<FCollectionContainer> CollectionContainerSharedPtr = CollectionContainerWeakPtr.Pin())
569   Вызывает CollectionContainerSharedPtr->UpdateCaches(ECollectionCacheFlags::All)
```

<a id="sym-938697"></a>

## FCollectionManager::TickFileCache

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 574 · function

```
bool FCollectionManager::TickFileCache(float InDeltaTime)
```

AST · строки 574–584

```
576 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FCollectionManager_TickFileCache)
578 Перебор — for (const TSharedPtr<FCollectionContainer>& CollectionContainer : CollectionContainers)
580   Вызывает CollectionContainer->TickFileCache()
583 Возвращает true
```

<a id="sym-938698"></a>

## FCollectionManager::CollectionCreated

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 586 · function

```
void FCollectionManager::CollectionCreated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 586–589

```
588 Вызывает OnCollectionCreated().Broadcast(Collection)
```

<a id="sym-938699"></a>

## FCollectionManager::CollectionDestroyed

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 591 · function

```
void FCollectionManager::CollectionDestroyed(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 591–594

```
593 Вызывает OnCollectionDestroyed().Broadcast(Collection)
```

<a id="sym-938700"></a>

## FCollectionManager::AssetsAddedToCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 596 · function

```
void FCollectionManager::AssetsAddedToCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

AST · строки 596–599

```
598 Вызывает OnAssetsAddedToCollection().Broadcast(Collection, AssetsAdded)
```

<a id="sym-938701"></a>

## FCollectionManager::AssetsRemovedFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 601 · function

```
void FCollectionManager::AssetsRemovedFromCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

AST · строки 601–604

```
603 Вызывает OnAssetsRemovedFromCollection().Broadcast(Collection, AssetsRemoved)
```

<a id="sym-938702"></a>

## FCollectionManager::CollectionRenamed

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 606 · function

```
void FCollectionManager::CollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

AST · строки 606–609

```
608 Вызывает OnCollectionRenamed().Broadcast(OriginalCollection, NewCollection)
```

<a id="sym-938703"></a>

## FCollectionManager::CollectionReparented

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 611 · function

```
void FCollectionManager::CollectionReparented(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,const TOptional<FCollectionNameType> & OldParent,const TOptional<FCollectionNameType> & NewParent)
```

AST · строки 611–614

```
613 Вызывает OnCollectionReparented().Broadcast(Collection, OldParent, NewParent)
```

<a id="sym-938704"></a>

## FCollectionManager::CollectionUpdated

Source/Developer/CollectionManager/Private/CollectionManager.cpp, строка 616 · function

```
void FCollectionManager::CollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

AST · строки 616–619

```
618 Вызывает OnCollectionUpdated().Broadcast(Collection)
```

<a id="sym-938705"></a>

## FObjectCollectionInfo::FObjectCollectionInfo

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 19 · function

```
FObjectCollectionInfo::FObjectCollectionInfo(const FCollectionNameType & InCollectionKey)
```

AST · строки 19–23

```
20 Инициализирует — : CollectionKey(InCollectionKey) , Reason(0)
22 Пустое тело функции.
```

<a id="sym-938706"></a>

## FObjectCollectionInfo::FObjectCollectionInfo

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 25 · function

```
FObjectCollectionInfo::FObjectCollectionInfo(const FCollectionNameType & InCollectionKey,const ECollectionRecursionFlags::Flags InReason)
```

AST · строки 25–29

```
26 Инициализирует — : CollectionKey(InCollectionKey) , Reason(InReason)
28 Пустое тело функции.
```

<a id="sym-938707"></a>

## ENUM_CLASS_FLAGS

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 49 · prototype

```
ENUM_CLASS_FLAGS(ECollectionCacheFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-938708"></a>

## FCollectionManager::FCollectionManager

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 66 · prototype

```
FCollectionManager::FCollectionManager()
```

[Разбор связанной реализации](symbols-0939.md#sym-938631)

<a id="sym-938709"></a>

## FCollectionManager::~FCollectionManager

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 67 · prototype

```
FCollectionManager::~FCollectionManager()
```

[Разбор связанной реализации](symbols-0939.md#sym-938632)

<a id="sym-938710"></a>

## FCollectionManager::GetProjectCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 69 · prototype

```
const TSharedRef<ICollectionContainer> & FCollectionManager::GetProjectCollectionContainer() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938633)

<a id="sym-938711"></a>

## FCollectionManager::AddCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 70 · prototype

```
TSharedPtr<ICollectionContainer> FCollectionManager::AddCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource)
```

[Разбор связанной реализации](symbols-0939.md#sym-938634)

<a id="sym-938712"></a>

## FCollectionManager::RemoveCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 71 · prototype

```
bool FCollectionManager::RemoveCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-0939.md#sym-938635)

<a id="sym-938713"></a>

## FCollectionManager::HasCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 72 · prototype

```
bool FCollectionManager::HasCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938636)

<a id="sym-938714"></a>

## FCollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 73 · prototype

```
TSharedPtr<ICollectionContainer> FCollectionManager::FindCollectionContainer(FName CollectionSourceName) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938637)

<a id="sym-938715"></a>

## FCollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 74 · prototype

```
TSharedPtr<ICollectionContainer> FCollectionManager::FindCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938639)

<a id="sym-938716"></a>

## FCollectionManager::GetCollectionContainers

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 75 · prototype

```
void FCollectionManager::GetCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938641)

<a id="sym-938717"></a>

## FCollectionManager::GetVisibleCollectionContainers

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 76 · prototype

```
void FCollectionManager::GetVisibleCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938643)

<a id="sym-938718"></a>

## FCollectionManager::TryParseCollectionPath

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 77 · prototype

```
bool FCollectionManager::TryParseCollectionPath(const FString & CollectionPath,TSharedPtr<ICollectionContainer> * OutCollectionContainer,FName * OutCollectionName,ECollectionShareType::Type * OutShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938646)

<a id="sym-938719"></a>

## FCollectionManager::HasCollections

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 79 · prototype

```
bool FCollectionManager::HasCollections() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938647)

<a id="sym-938720"></a>

## FCollectionManager::GetCollections

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 80 · prototype

```
void FCollectionManager::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938648)

<a id="sym-938721"></a>

## FCollectionManager::GetCollections

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 81 · prototype

```
void FCollectionManager::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938649)

<a id="sym-938722"></a>

## FCollectionManager::GetCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 82 · prototype

```
void FCollectionManager::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938650)

<a id="sym-938723"></a>

## FCollectionManager::GetRootCollections

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 83 · prototype

```
void FCollectionManager::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938651)

<a id="sym-938724"></a>

## FCollectionManager::GetRootCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 84 · prototype

```
void FCollectionManager::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938652)

<a id="sym-938725"></a>

## FCollectionManager::GetChildCollections

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 85 · prototype

```
void FCollectionManager::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938653)

<a id="sym-938726"></a>

## FCollectionManager::GetChildCollectionNames

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 86 · prototype

```
void FCollectionManager::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938654)

<a id="sym-938727"></a>

## FCollectionManager::GetParentCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 87 · prototype

```
TOptional<FCollectionNameType> FCollectionManager::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938655)

<a id="sym-938728"></a>

## FCollectionManager::CollectionExists

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 88 · prototype

```
bool FCollectionManager::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938656)

<a id="sym-938729"></a>

## FCollectionManager::GetAssetsInCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 89 · prototype

```
bool FCollectionManager::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & AssetPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938657)

<a id="sym-938730"></a>

## FCollectionManager::GetObjectsInCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 90 · prototype

```
bool FCollectionManager::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938659)

<a id="sym-938731"></a>

## FCollectionManager::GetClassesInCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 91 · prototype

```
bool FCollectionManager::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938658)

<a id="sym-938732"></a>

## FCollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 92 · prototype

```
void FCollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938660)

<a id="sym-938733"></a>

## FCollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 93 · prototype

```
void FCollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938661)

<a id="sym-938734"></a>

## FCollectionManager::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 94 · prototype

```
void FCollectionManager::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938662)

<a id="sym-938735"></a>

## FCollectionManager::GetCollectionsStringForObject

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 95 · prototype

```
FString FCollectionManager::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,bool bFullPaths=true) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938663)

<a id="sym-938736"></a>

## FCollectionManager::CreateUniqueCollectionName

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 96 · prototype

```
void FCollectionManager::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938664)

<a id="sym-938737"></a>

## FCollectionManager::IsValidCollectionName

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 97 · prototype

```
bool FCollectionManager::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938665)

<a id="sym-938738"></a>

## FCollectionManager::CreateCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 98 · prototype

```
bool FCollectionManager::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938666)

<a id="sym-938739"></a>

## FCollectionManager::RenameCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 99 · prototype

```
bool FCollectionManager::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938667)

<a id="sym-938740"></a>

## FCollectionManager::ReparentCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 100 · prototype

```
bool FCollectionManager::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938668)

<a id="sym-938741"></a>

## FCollectionManager::DestroyCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 101 · prototype

```
bool FCollectionManager::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938669)

<a id="sym-938742"></a>

## FCollectionManager::AddToCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 102 · prototype

```
bool FCollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938670)

<a id="sym-938743"></a>

## FCollectionManager::AddToCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 103 · prototype

```
bool FCollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded=nullptr,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938671)

<a id="sym-938744"></a>

## FCollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 104 · prototype

```
bool FCollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938672)

<a id="sym-938745"></a>

## FCollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 105 · prototype

```
bool FCollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved=nullptr,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938673)

<a id="sym-938746"></a>

## FCollectionManager::SetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 106 · prototype

```
bool FCollectionManager::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938674)

<a id="sym-938747"></a>

## FCollectionManager::GetDynamicQueryText

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 107 · prototype

```
bool FCollectionManager::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938675)

<a id="sym-938748"></a>

## FCollectionManager::TestDynamicQuery

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 108 · prototype

```
bool FCollectionManager::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938676)

<a id="sym-938749"></a>

## FCollectionManager::EmptyCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 109 · prototype

```
bool FCollectionManager::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938677)

<a id="sym-938750"></a>

## FCollectionManager::SaveCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 110 · prototype

```
bool FCollectionManager::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938678)

<a id="sym-938751"></a>

## FCollectionManager::UpdateCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 111 · prototype

```
bool FCollectionManager::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938679)

<a id="sym-938752"></a>

## FCollectionManager::GetCollectionStatusInfo

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 112 · prototype

```
bool FCollectionManager::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938680)

<a id="sym-938753"></a>

## FCollectionManager::HasCollectionColors

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 113 · prototype

```
bool FCollectionManager::HasCollectionColors(TArray<FLinearColor> * OutColors=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938681)

<a id="sym-938754"></a>

## FCollectionManager::GetCollectionColor

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 114 · prototype

```
bool FCollectionManager::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938682)

<a id="sym-938755"></a>

## FCollectionManager::SetCollectionColor

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 115 · prototype

```
bool FCollectionManager::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938683)

<a id="sym-938756"></a>

## FCollectionManager::GetCollectionStorageMode

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 116 · prototype

```
bool FCollectionManager::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938684)

<a id="sym-938757"></a>

## FCollectionManager::IsObjectInCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 117 · prototype

```
bool FCollectionManager::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,FText * OutError=nullptr) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938685)

<a id="sym-938758"></a>

## FCollectionManager::IsValidParentCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 118 · prototype

```
bool FCollectionManager::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938686)

<a id="sym-938759"></a>

## FCollectionManager::GetLastError

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 120 · function

```
FText FCollectionManager::GetLastError() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает FText::GetEmpty()
```

<a id="sym-938760"></a>

## FCollectionManager::HandleFixupRedirectors

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 121 · prototype

```
void FCollectionManager::HandleFixupRedirectors(ICollectionRedirectorFollower & InRedirectorFollower)
```

[Разбор связанной реализации](symbols-0939.md#sym-938687)

<a id="sym-938761"></a>

## FCollectionManager::HandleRedirectorDeleted

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 122 · prototype

```
bool FCollectionManager::HandleRedirectorDeleted(const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938689)

<a id="sym-938762"></a>

## FCollectionManager::HandleRedirectorsDeleted

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 123 · prototype

```
bool FCollectionManager::HandleRedirectorsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths,FText * OutError=nullptr)
```

[Разбор связанной реализации](symbols-0939.md#sym-938688)

<a id="sym-938763"></a>

## FCollectionManager::HandleObjectRenamed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 124 · prototype

```
void FCollectionManager::HandleObjectRenamed(const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath)
```

[Разбор связанной реализации](symbols-0939.md#sym-938690)

<a id="sym-938764"></a>

## FCollectionManager::HandleObjectDeleted

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 125 · prototype

```
void FCollectionManager::HandleObjectDeleted(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-0939.md#sym-938692)

<a id="sym-938765"></a>

## FCollectionManager::HandleObjectsDeleted

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 126 · prototype

```
void FCollectionManager::HandleObjectsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

[Разбор связанной реализации](symbols-0939.md#sym-938691)

<a id="sym-938766"></a>

## FCollectionManager::SuppressObjectDeletionHandling

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 128 · prototype

```
void FCollectionManager::SuppressObjectDeletionHandling()
```

[Разбор связанной реализации](symbols-0939.md#sym-938693)

<a id="sym-938767"></a>

## FCollectionManager::ResumeObjectDeletionHandling

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 129 · prototype

```
void FCollectionManager::ResumeObjectDeletionHandling()
```

[Разбор связанной реализации](symbols-0939.md#sym-938694)

<a id="sym-938768"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 132 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionContainerCreatedEvent,FCollectionContainerCreatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collection containers are created
```

<a id="sym-938769"></a>

## FCollectionManager::OnCollectionContainerCreated

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 133 · function

```
FCollectionContainerCreatedEvent & FCollectionManager::OnCollectionContainerCreated()
```

Границы Ctags · строки 133–133

```
133 Возвращает CollectionContainerCreatedEvent
```

<a id="sym-938770"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 136 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionContainerDestroyedEvent,FCollectionContainerDestroyedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collection containers are destroyed
```

<a id="sym-938771"></a>

## FCollectionManager::OnCollectionContainerDestroyed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 137 · function

```
FCollectionContainerDestroyedEvent & FCollectionManager::OnCollectionContainerDestroyed()
```

Границы Ctags · строки 137–137

```
137 Возвращает CollectionContainerDestroyedEvent
```

<a id="sym-938772"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 140 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionCreatedEvent,FCollectionCreatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are created
```

<a id="sym-938773"></a>

## FCollectionManager::OnCollectionCreated

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 141 · function

```
FCollectionCreatedEvent & FCollectionManager::OnCollectionCreated()
```

Границы Ctags · строки 141–141

```
141 Возвращает CollectionCreatedEvent
```

<a id="sym-938774"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 144 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionDestroyedEvent,FCollectionDestroyedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are destroyed
```

<a id="sym-938775"></a>

## FCollectionManager::OnCollectionDestroyed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 145 · function

```
FCollectionDestroyedEvent & FCollectionManager::OnCollectionDestroyed()
```

Границы Ctags · строки 145–145

```
145 Возвращает CollectionDestroyedEvent
```

<a id="sym-938776"></a>

## FCollectionManager::OnAssetsAddedToCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 148 · function

```
FOnAssetsAddedToCollection & FCollectionManager::OnAssetsAddedToCollection()
```

Границы Ctags · строки 148–148

```
148 Возвращает AssetsAddedToCollectionDelegate
```

<a id="sym-938777"></a>

## FCollectionManager::OnAssetsRemovedFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 151 · function

```
FOnAssetsRemovedFromCollection & FCollectionManager::OnAssetsRemovedFromCollection()
```

Границы Ctags · строки 151–151

```
151 Возвращает AssetsRemovedFromCollectionDelegate
```

<a id="sym-938778"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 154 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionRenamedEvent,FCollectionRenamedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are renamed
```

<a id="sym-938779"></a>

## FCollectionManager::OnCollectionRenamed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 155 · function

```
FCollectionRenamedEvent & FCollectionManager::OnCollectionRenamed()
```

Границы Ctags · строки 155–155

```
155 Возвращает CollectionRenamedEvent
```

<a id="sym-938780"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 158 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionReparentedEvent,FCollectionReparentedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections are re-parented
```

<a id="sym-938781"></a>

## FCollectionManager::OnCollectionReparented

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 159 · function

```
FCollectionReparentedEvent & FCollectionManager::OnCollectionReparented()
```

Границы Ctags · строки 159–159

```
159 Возвращает CollectionReparentedEvent
```

<a id="sym-938782"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 162 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FCollectionUpdatedEvent,FCollectionUpdatedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections is updated, or otherwise changed and we can't tell exactly how (eg, after updating from source control and merging)
```

<a id="sym-938783"></a>

## FCollectionManager::OnCollectionUpdated

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 163 · function

```
FCollectionUpdatedEvent & FCollectionManager::OnCollectionUpdated()
```

Границы Ctags · строки 163–163

```
163 Возвращает CollectionUpdatedEvent
```

<a id="sym-938784"></a>

## FCollectionManager::DECLARE_DERIVED_EVENT

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 166 · prototype

```
FCollectionManager::DECLARE_DERIVED_EVENT(FCollectionManager,ICollectionManager::FAddToCollectionCheckinDescriptionEvent,FAddToCollectionCheckinDescriptionEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
Event for when collections is updated, or otherwise changed and we can't tell exactly how (eg, after updating from source control and merging)
```

<a id="sym-938785"></a>

## FCollectionManager::OnAddToCollectionCheckinDescriptionEvent

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 167 · function

```
FAddToCollectionCheckinDescriptionEvent & FCollectionManager::OnAddToCollectionCheckinDescriptionEvent()
```

Границы Ctags · строки 167–167

```
167 Возвращает AddToCollectionCheckinDescriptionEvent
```

<a id="sym-938786"></a>

## FCollectionManager::InitializeCollectionContainer

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 170 · prototype

```
void FCollectionManager::InitializeCollectionContainer(const TSharedRef<class FCollectionContainer> & CollectionContainer)
```

[Разбор связанной реализации](symbols-0939.md#sym-938695)

<a id="sym-938787"></a>

## FCollectionManager::TickFileCache

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 173 · prototype

```
bool FCollectionManager::TickFileCache(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0939.md#sym-938697)

Комментарий исходника

```
Tick this collection manager so it can process any file cache events
```

<a id="sym-938788"></a>

## FCollectionManager::CollectionCreated

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 175 · prototype

```
void FCollectionManager::CollectionCreated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-0939.md#sym-938698)

<a id="sym-938789"></a>

## FCollectionManager::CollectionDestroyed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 176 · prototype

```
void FCollectionManager::CollectionDestroyed(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-0939.md#sym-938699)

<a id="sym-938790"></a>

## FCollectionManager::AssetsAddedToCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 177 · prototype

```
void FCollectionManager::AssetsAddedToCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsAdded)
```

[Разбор связанной реализации](symbols-0939.md#sym-938700)

<a id="sym-938791"></a>

## FCollectionManager::AssetsRemovedFromCollection

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 178 · prototype

```
void FCollectionManager::AssetsRemovedFromCollection(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,TConstArrayView<FSoftObjectPath> AssetsRemoved)
```

[Разбор связанной реализации](symbols-0939.md#sym-938701)

<a id="sym-938792"></a>

## FCollectionManager::CollectionRenamed

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 179 · prototype

```
void FCollectionManager::CollectionRenamed(ICollectionContainer & CollectionContainer,const FCollectionNameType & OriginalCollection,const FCollectionNameType & NewCollection)
```

[Разбор связанной реализации](symbols-0939.md#sym-938702)

<a id="sym-938793"></a>

## FCollectionManager::CollectionReparented

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 180 · prototype

```
void FCollectionManager::CollectionReparented(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection,const TOptional<FCollectionNameType> & OldParent,const TOptional<FCollectionNameType> & NewParent)
```

[Разбор связанной реализации](symbols-0939.md#sym-938703)

<a id="sym-938794"></a>

## FCollectionManager::CollectionUpdated

Source/Developer/CollectionManager/Private/CollectionManager.h, строка 181 · prototype

```
void FCollectionManager::CollectionUpdated(ICollectionContainer & CollectionContainer,const FCollectionNameType & Collection)
```

[Разбор связанной реализации](symbols-0939.md#sym-938704)

<a id="sym-938795"></a>

## FCollectionManagerConsoleCommands::FCollectionManagerConsoleCommands

Source/Developer/CollectionManager/Private/CollectionManagerConsoleCommands.h, строка 25 · function

```
FCollectionManagerConsoleCommands::FCollectionManagerConsoleCommands(const FCollectionManagerModule & InModule)
```

AST · строки 25–43

```
26 Инициализирует — : Module(InModule) , CreateCommand( TEXT( "CollectionManager.Create" ), *LOCTEXT("CommandText_Create", "Creates a collection of the specified name and type").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FCollectionManagerConsoleCommands::Create ) ) , DestroyCommand( TEXT( "CollectionManager.Destroy" ), *LOCTEXT("CommandText_Destroy", "Deletes a collection of the specified name and type").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FCollectionManagerConsoleCommands::Destroy ) ) , AddCommand( TEXT( "CollectionManager.Add" ), *LOCTEXT("CommandText_Add", "Adds the specified object path to the specified collection").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FCollectionManagerConsoleCommands::Add ) ) , RemoveCommand( TEXT( "CollectionManager.Remove" ), *LOCTEXT("CommandText_Remove", "Removes the specified object path from the specified collection").ToString(), FConsoleCommandWithArgsDelegate::CreateRaw( this, &FCollectionManagerConsoleCommands::Remove ) )
43 Пустое тело функции.
```

<a id="sym-938796"></a>

## FCollectionManagerConsoleCommands::Create

Source/Developer/CollectionManager/Private/CollectionManagerConsoleCommands.h, строка 45 · function

```
void FCollectionManagerConsoleCommands::Create(const TArray<FString> & Args)
```

AST · строки 45–124

```
47 Если ( Args.Num() < 2 )
49   Вызывает UE_LOGF(LogCollectionManager, Log, "Usage: CollectionManager.Create [CollectionContainer] CollectionName CollectionType [CollectionStorageMode]")
50   Завершает вызов без значения
54 Объявляет — const ECollectionStorageMode::Type InvalidStorageMode = ECollectionStorageMode::Type(-1);
55 Объявляет — ECollectionStorageMode::Type StorageMode = InvalidStorageMode;
56 Если (Args.Num() >= 3)
58   Объявляет — const FString& StorageModeStr = Args[Args.Num() - 1];
59   Записывает в StorageMode значение ECollectionStorageMode::FromString(*StorageModeStr, InvalidStorageMode)
63   Если (Args.Num() >= 4 && StorageMode == InvalidStorageMode)
65     Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection storage mode: %ls", *StorageModeStr)
66     Завершает вызов без значения
70 Объявляет — int32 ArgIndex = 0;
71 Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
73 Если (Args.Num() >= 4 || (Args.Num() == 3 && StorageMode == InvalidStorageMode))
75   Объявляет — const FString& CollectionSourceName = Args[ArgIndex++];
76   Записывает в CollectionContainer значение Module.Get().FindCollectionContainer(FName(CollectionSourceName, FNAME_Find))
77   Если (!CollectionContainer)
79     Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection container: %ls", *CollectionSourceName)
80     Завершает вызов без значения
83 Иначе
85   Записывает в CollectionContainer значение Module.Get().GetProjectCollectionContainer()
88 Объявляет — FName CollectionName = FName(*Args[ArgIndex++]);
90 Объявляет — FString ShareStr = Args[ArgIndex++];
91 Объявляет — ECollectionShareType::Type ShareType;
93 Если ( ShareStr == TEXT("LOCAL") )
95   Записывает в ShareType значение ECollectionShareType::CST_Local
97 Иначе
97   Если ( ShareStr == TEXT("PRIVATE") )
99     Записывает в ShareType значение ECollectionShareType::CST_Private
101   Иначе
101     Если ( ShareStr == TEXT("SHARED") )
103       Записывает в ShareType значение ECollectionShareType::CST_Shared
105     Иначе
107       Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection share type: %ls", *ShareStr)
108       Завершает вызов без значения
111 Если (StorageMode == InvalidStorageMode)
113   Записывает в StorageMode значение ECollectionStorageMode::Static
116 Если (CollectionContainer->CreateCollection(CollectionName, ShareType, StorageMode) )
118   Вызывает UE_LOGF(LogCollectionManager, Log, "Collection created: %ls", *CollectionName.ToString())
120 Иначе
122   Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to create collection: %ls", *CollectionName.ToString())
```

<a id="sym-938797"></a>

## FCollectionManagerConsoleCommands::Destroy

Source/Developer/CollectionManager/Private/CollectionManagerConsoleCommands.h, строка 126 · function

```
void FCollectionManagerConsoleCommands::Destroy(const TArray<FString> & Args)
```

AST · строки 126–181

```
128 Если ( Args.Num() < 2 )
130   Вызывает UE_LOGF(LogCollectionManager, Log, "Usage: CollectionManager.Destroy [CollectionContainer] CollectionName CollectionType")
131   Завершает вызов без значения
134 Объявляет — int32 ArgIndex = 0;
135 Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
136 Если (Args.Num() >= 3)
138   Объявляет — const FString& CollectionSourceName = Args[ArgIndex++];
139   Записывает в CollectionContainer значение Module.Get().FindCollectionContainer(FName(CollectionSourceName, FNAME_Find))
140   Если (!CollectionContainer)
142     Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection container: %ls", *CollectionSourceName)
143     Завершает вызов без значения
146 Иначе
148   Записывает в CollectionContainer значение Module.Get().GetProjectCollectionContainer()
151 Объявляет — FName CollectionName = FName(*Args[ArgIndex++]);
152 Объявляет — const FString& ShareStr = Args[ArgIndex++];
153 Объявляет — ECollectionShareType::Type Type;
155 Если ( ShareStr == TEXT("LOCAL") )
157   Записывает в Type значение ECollectionShareType::CST_Local
159 Иначе
159   Если ( ShareStr == TEXT("PRIVATE") )
161     Записывает в Type значение ECollectionShareType::CST_Private
163   Иначе
163     Если ( ShareStr == TEXT("SHARED") )
165       Записывает в Type значение ECollectionShareType::CST_Shared
167     Иначе
169       Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection share type: %ls", *ShareStr)
170       Завершает вызов без значения
173 Если ( CollectionContainer->DestroyCollection(CollectionName, Type) )
175   Вызывает UE_LOGF(LogCollectionManager, Log, "Collection destroyed: %ls", *CollectionName.ToString())
177 Иначе
179   Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to destroyed collection: %ls", *CollectionName.ToString())
```

<a id="sym-938798"></a>

## FCollectionManagerConsoleCommands::Add

Source/Developer/CollectionManager/Private/CollectionManagerConsoleCommands.h, строка 183 · function

```
void FCollectionManagerConsoleCommands::Add(const TArray<FString> & Args)
```

AST · строки 183–239

```
185 Если ( Args.Num() < 3 )
187   Вызывает UE_LOGF(LogCollectionManager, Log, "Usage: CollectionManager.Add [CollectionContainer] CollectionName CollectionType ObjectPath")
188   Завершает вызов без значения
191 Объявляет — int32 ArgIndex = 0;
192 Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
193 Если (Args.Num() >= 4)
195   Объявляет — const FString& CollectionSourceName = Args[ArgIndex++];
196   Записывает в CollectionContainer значение Module.Get().FindCollectionContainer(FName(CollectionSourceName, FNAME_Find))
197   Если (!CollectionContainer)
199     Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection container: %ls", *CollectionSourceName)
200     Завершает вызов без значения
203 Иначе
205   Записывает в CollectionContainer значение Module.Get().GetProjectCollectionContainer()
208 Объявляет — FName CollectionName = FName(*Args[ArgIndex++]);
209 Объявляет — const FString& ShareStr = Args[ArgIndex++];
210 Объявляет — FSoftObjectPath ObjectPath(Args[ArgIndex++]);
211 Объявляет — ECollectionShareType::Type Type;
213 Если ( ShareStr == TEXT("LOCAL") )
215   Записывает в Type значение ECollectionShareType::CST_Local
217 Иначе
217   Если ( ShareStr == TEXT("PRIVATE") )
219     Записывает в Type значение ECollectionShareType::CST_Private
221   Иначе
221     Если ( ShareStr == TEXT("SHARED") )
223       Записывает в Type значение ECollectionShareType::CST_Shared
225     Иначе
227       Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection share type: %ls", *ShareStr)
228       Завершает вызов без значения
231 Если ( CollectionContainer->AddToCollection(CollectionName, Type, ObjectPath) )
233   Вызывает UE_LOGF(LogCollectionManager, Log, "%ls added to collection %ls", *ObjectPath.ToString(), *CollectionName.ToString())
235 Иначе
237   Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to add %ls to collection %ls", *ObjectPath.ToString(), *CollectionName.ToString())
```

<a id="sym-938799"></a>

## FCollectionManagerConsoleCommands::Remove

Source/Developer/CollectionManager/Private/CollectionManagerConsoleCommands.h, строка 241 · function

```
void FCollectionManagerConsoleCommands::Remove(const TArray<FString> & Args)
```

AST · строки 241–298

```
243 Если ( Args.Num() < 3 )
245   Вызывает UE_LOGF(LogCollectionManager, Log, "Usage: CollectionManager.Remove [CollectionContainer] CollectionName CollectionType ObjectPath")
246   Завершает вызов без значения
249 Объявляет — int32 ArgIndex = 0;
250 Объявляет — TSharedPtr<ICollectionContainer> CollectionContainer;
251 Если (Args.Num() >= 4)
253   Объявляет — const FString& CollectionSourceName = Args[ArgIndex++];
254   Записывает в CollectionContainer значение Module.Get().FindCollectionContainer(FName(CollectionSourceName, FNAME_Find))
255   Если (!CollectionContainer)
257     Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection container: %ls", *CollectionSourceName)
258     Завершает вызов без значения
261 Иначе
263   Записывает в CollectionContainer значение Module.Get().GetProjectCollectionContainer()
266 Объявляет — FName CollectionName = FName(*Args[ArgIndex++]);
267 Объявляет — const FString& ShareStr = Args[ArgIndex++];
268 Объявляет — FSoftObjectPath ObjectPath(Args[ArgIndex++]);
270 Объявляет — ECollectionShareType::Type Type;
272 Если ( ShareStr == TEXT("LOCAL") )
274   Записывает в Type значение ECollectionShareType::CST_Local
276 Иначе
276   Если ( ShareStr == TEXT("PRIVATE") )
278     Записывает в Type значение ECollectionShareType::CST_Private
280   Иначе
280     Если ( ShareStr == TEXT("SHARED") )
282       Записывает в Type значение ECollectionShareType::CST_Shared
284     Иначе
286       Вызывает UE_LOGF(LogCollectionManager, Warning, "Invalid collection share type: %ls", *ShareStr)
287       Завершает вызов без значения
290 Если ( CollectionContainer->RemoveFromCollection(CollectionName, Type, ObjectPath) )
292   Вызывает UE_LOGF(LogCollectionManager, Log, "%ls removed from collection %ls", *ObjectPath.ToString(), *CollectionName.ToString())
294 Иначе
296   Вызывает UE_LOGF(LogCollectionManager, Warning, "Failed to remove %ls from collection %ls", *ObjectPath.ToString(), *CollectionName.ToString())
```

<a id="sym-938800"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/CollectionManager/Private/CollectionManagerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCollectionManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-938801"></a>

## IMPLEMENT_MODULE

Source/Developer/CollectionManager/Private/CollectionManagerModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FCollectionManagerModule,CollectionManager)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-938802"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/CollectionManager/Private/CollectionManagerModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogCollectionManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-938803"></a>

## FCollectionManagerModule::StartupModule

Source/Developer/CollectionManager/Private/CollectionManagerModule.cpp, строка 10 · function

```
void FCollectionManagerModule::StartupModule()
```

AST · строки 10–14

```
12 Записывает в CollectionManager значение new FCollectionManager()
13 Записывает в ConsoleCommands значение new FCollectionManagerConsoleCommands(*this)
```

<a id="sym-938804"></a>

## FCollectionManagerModule::ShutdownModule

Source/Developer/CollectionManager/Private/CollectionManagerModule.cpp, строка 16 · function

```
void FCollectionManagerModule::ShutdownModule()
```

AST · строки 16–29

```
18 Если (CollectionManager != NULL)
20   Операция — delete CollectionManager
21   Записывает в CollectionManager значение NULL
24 Если (ConsoleCommands != NULL)
26   Операция — delete ConsoleCommands
27   Записывает в ConsoleCommands значение NULL
```

<a id="sym-938805"></a>

## FCollectionManagerModule::Get

Source/Developer/CollectionManager/Private/CollectionManagerModule.cpp, строка 31 · function

```
ICollectionManager & FCollectionManagerModule::Get() const
```

Границы Ctags · строки 31–35

```
33 Вызывает check(CollectionManager)
34 Возвращает *CollectionManager
```

<a id="sym-938806"></a>

## UCollectionSettings::GetSectionText

Source/Developer/CollectionManager/Private/CollectionSettings.cpp, строка 9 · function

```
FText UCollectionSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "Collections", "CollectionsSettingsSection", "Collections". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает NSLOCTEXT("Collections", "CollectionsSettingsSection", "Collections")
```

<a id="sym-938807"></a>

## UCollectionSettings::GetSectionDescription

Source/Developer/CollectionManager/Private/CollectionSettings.cpp, строка 14 · function

```
FText UCollectionSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "Collections", "CollectionsSettingsDescription", "Settings affecting Asset Collections in Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает NSLOCTEXT("Collections", "CollectionsSettingsDescription", "Settings affecting Asset Collections in Editor")
```

<a id="sym-938808"></a>

## FProjectCollectionSource::FProjectCollectionSource

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 10 · function

```
FProjectCollectionSource::FProjectCollectionSource()
```

AST · строки 10–15

```
12 Записывает в CollectionFolders[ECollectionShareType::CST_Local] значение FPaths::ProjectSavedDir() / TEXT("Collections")
13 Записывает в CollectionFolders[ECollectionShareType::CST_Private] значение FPaths::GameUserDeveloperDir() / TEXT("Collections")
14 Записывает в CollectionFolders[ECollectionShareType::CST_Shared] значение FPaths::ProjectContentDir() / TEXT("Collections")
```

<a id="sym-938809"></a>

## FProjectCollectionSource::GetName

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 17 · function

```
FName FProjectCollectionSource::GetName() const
```

AST · строки 17–20

```
19 Возвращает NAME_Game
```

<a id="sym-938810"></a>

## FProjectCollectionSource::GetTitle

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 22 · function

```
FText FProjectCollectionSource::GetTitle() const
```

Возвращает результат LOCTEXT с аргументами "ProjectCollectionSource_Name", "Collections". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("ProjectCollectionSource_Name", "Collections")
```

<a id="sym-938811"></a>

## FProjectCollectionSource::GetCollectionFolder

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 27 · function

```
const FString & FProjectCollectionSource::GetCollectionFolder(const ECollectionShareType::Type InCollectionShareType) const
```

Возвращает результат индексирования CollectionFolders значением InCollectionShareType. Проверка допустимости индекса внутри оператора [] зависит от типа CollectionFolders.

Границы Ctags · строки 27–30

```
29 Возвращает CollectionFolders[InCollectionShareType]
```

<a id="sym-938812"></a>

## FProjectCollectionSource::GetEditorPerProjectIni

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 32 · function

```
FString FProjectCollectionSource::GetEditorPerProjectIni() const
```

AST · строки 32–35

```
34 Возвращает GEditorPerProjectIni
```

<a id="sym-938813"></a>

## FProjectCollectionSource::GetSourceControlStatusHintFilename

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 37 · function

```
FString FProjectCollectionSource::GetSourceControlStatusHintFilename() const
```

Возвращает результат FPaths::GetProjectFilePath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FPaths::GetProjectFilePath()
```

<a id="sym-938814"></a>

## FProjectCollectionSource::GetSourceControlCheckInDescription

Source/Developer/CollectionManager/Private/ProjectCollectionSource.cpp, строка 42 · function

```
TArray<FText> FProjectCollectionSource::GetSourceControlCheckInDescription(FName CollectionName) const
```

AST · строки 42–61

```
44 Объявляет — TArray<FString> SettingsLines;
46 Объявляет — const USourceControlPreferences* Settings = GetDefault<USourceControlPreferences>();
47 Если (const FString* SpecificMatch = Settings->SpecificCollectionChangelistTags.Find(CollectionName))
50   Вызывает SpecificMatch->ParseIntoArrayLines(SettingsLines, /*bCullEmpty=*/ false)
52 Вызывает SettingsLines.Append(Settings->CollectionChangelistTags)
54 Объявляет — TArray<FText> CheckInDescription;
55 Вызывает CheckInDescription.Reserve(SettingsLines.Num())
56 Перебор — for (const FString& OneSettingLine : SettingsLines)
58   Вызывает CheckInDescription.Add(FText::FromString(*OneSettingLine))
60 Возвращает CheckInDescription
```

<a id="sym-938815"></a>

## FProjectCollectionSource::FProjectCollectionSource

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 10 · prototype

```
FProjectCollectionSource::FProjectCollectionSource()
```

[Разбор связанной реализации](symbols-0939.md#sym-938808)

<a id="sym-938816"></a>

## FProjectCollectionSource::GetName

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 12 · prototype

```
FName FProjectCollectionSource::GetName() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938809)

<a id="sym-938817"></a>

## FProjectCollectionSource::GetTitle

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 14 · prototype

```
FText FProjectCollectionSource::GetTitle() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938810)

<a id="sym-938818"></a>

## FProjectCollectionSource::GetCollectionFolder

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 16 · prototype

```
const FString & FProjectCollectionSource::GetCollectionFolder(const ECollectionShareType::Type InCollectionShareType) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938811)

<a id="sym-938819"></a>

## FProjectCollectionSource::GetEditorPerProjectIni

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 18 · prototype

```
FString FProjectCollectionSource::GetEditorPerProjectIni() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938812)

<a id="sym-938820"></a>

## FProjectCollectionSource::GetSourceControlStatusHintFilename

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 20 · prototype

```
FString FProjectCollectionSource::GetSourceControlStatusHintFilename() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938813)

<a id="sym-938821"></a>

## FProjectCollectionSource::GetSourceControlCheckInDescription

Source/Developer/CollectionManager/Private/ProjectCollectionSource.h, строка 22 · prototype

```
TArray<FText> FProjectCollectionSource::GetSourceControlCheckInDescription(FName CollectionName) const
```

[Разбор связанной реализации](symbols-0939.md#sym-938814)

<a id="sym-938822"></a>

## FCollectionManagerModule::StartupModule

Source/Developer/CollectionManager/Public/CollectionManagerModule.h, строка 15 · prototype

```
void FCollectionManagerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0939.md#sym-938803)

<a id="sym-938823"></a>

## FCollectionManagerModule::ShutdownModule

Source/Developer/CollectionManager/Public/CollectionManagerModule.h, строка 16 · prototype

```
void FCollectionManagerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0939.md#sym-938804)

<a id="sym-938824"></a>

## FCollectionManagerModule::Get

Source/Developer/CollectionManager/Public/CollectionManagerModule.h, строка 18 · prototype

```
ICollectionManager & FCollectionManagerModule::Get() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938805)

<a id="sym-938825"></a>

## FCollectionManagerModule::GetModule

Source/Developer/CollectionManager/Public/CollectionManagerModule.h, строка 26 · function

```
FCollectionManagerModule & FCollectionManagerModule::GetModule()
```

Границы Ctags · строки 26–38

```
28 Объявляет — static const FName CollectionManagerModuleName("CollectionManager");
29 Объявляет — FCollectionManagerModule* Module = FModuleManager::GetModulePtr<FCollectionManagerModule>(CollectionManagerModuleName);
30 Если (Module == nullptr)
32   Возвращает FModuleManager::LoadModuleChecked<FCollectionManagerModule>(CollectionManagerModuleName)
34 Иначе
36   Возвращает *Module
```

<a id="sym-938826"></a>

## FCollectionManagerModule::IsModuleAvailable

Source/Developer/CollectionManager/Public/CollectionManagerModule.h, строка 45 · function

```
bool FCollectionManagerModule::IsModuleAvailable()
```

AST · строки 45–49

```
47 Объявляет — static const FName CollectionManagerModuleName("CollectionManager");
48 Возвращает FModuleManager::Get().IsModuleLoaded(CollectionManagerModuleName)
```

<a id="sym-938827"></a>

## ECollectionStorageMode::FromString

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 22 · function

```
Type ECollectionStorageMode::FromString(const TCHAR * InString,const Type ReturnIfConversionFails=Static)
```

AST · строки 22–27

```
24 Если (FPlatformString::Stricmp(InString, TEXT("Static")) == 0)
24   Возвращает Static
25 Если (FPlatformString::Stricmp(InString, TEXT("Dynamic")) == 0)
25   Возвращает Dynamic
26 Возвращает ReturnIfConversionFails
```

<a id="sym-938828"></a>

## ECollectionStorageMode::ToString

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 29 · function

```
const TCHAR * ECollectionStorageMode::ToString(const Type InType)
```

AST · строки 29–41

```
31 Выбор ветви — switch(InType)
33   Ветка Static
34     Возвращает TEXT("Static")
35   Ветка Dynamic
36     Возвращает TEXT("Dynamic")
37   Ветка default
38     Выходит из ближайшего цикла или switch — break;
40 Возвращает TEXT("")
```

<a id="sym-938829"></a>

## ECollectionStorageMode::ToText

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 43 · function

```
FText ECollectionStorageMode::ToText(const Type InType)
```

AST · строки 43–55

```
45 Выбор ветви — switch(InType)
47   Ветка Static
48     Возвращает NSLOCTEXT("ECollectionStorageMode", "Static", "Static")
49   Ветка Dynamic
50     Возвращает NSLOCTEXT("ECollectionStorageMode", "Dynamic", "Dynamic")
51   Ветка default
52     Выходит из ближайшего цикла или switch — break;
54 Возвращает FText::GetEmpty()
```

<a id="sym-938830"></a>

## ECollectionStorageMode::GetDescription

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 57 · function

```
FText ECollectionStorageMode::GetDescription(const Type InType)
```

AST · строки 57–69

```
59 Выбор ветви — switch (InType)
61   Ветка Static
62     Возвращает NSLOCTEXT("ECollectionStorageMode", "Static_Description", "Static. This collection stores a list of contained objects.")
63   Ветка Dynamic
64     Возвращает NSLOCTEXT("ECollectionStorageMode", "Dynamic_Description", "Dynamic. This collection stores a query that can be run against the Content Browser.")
65   Ветка default
66     Выходит из ближайшего цикла или switch — break;
68 Возвращает FText::GetEmpty()
```

<a id="sym-938831"></a>

## ECollectionShareType::FromString

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 84 · function

```
Type ECollectionShareType::FromString(const TCHAR * InString,const Type ReturnIfConversionFails=CST_All)
```

AST · строки 84–92

```
86 Если (FPlatformString::Stricmp(InString, TEXT("System")) == 0)
86   Возвращает CST_System
87 Если (FPlatformString::Stricmp(InString, TEXT("Local")) == 0)
87   Возвращает CST_Local
88 Если (FPlatformString::Stricmp(InString, TEXT("Private")) == 0)
88   Возвращает CST_Private
89 Если (FPlatformString::Stricmp(InString, TEXT("Shared")) == 0)
89   Возвращает CST_Shared
90 Если (FPlatformString::Stricmp(InString, TEXT("All")) == 0)
90   Возвращает CST_All
91 Возвращает ReturnIfConversionFails
```

<a id="sym-938832"></a>

## ECollectionShareType::ToString

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 94 · function

```
const TCHAR * ECollectionShareType::ToString(const Type InType)
```

AST · строки 94–112

```
96 Выбор ветви — switch(InType)
98   Ветка CST_System
99     Возвращает TEXT("System")
100   Ветка CST_Local
101     Возвращает TEXT("Local")
102   Ветка CST_Private
103     Возвращает TEXT("Private")
104   Ветка CST_Shared
105     Возвращает TEXT("Shared")
106   Ветка CST_All
107     Возвращает TEXT("All")
108   Ветка default
109     Выходит из ближайшего цикла или switch — break;
111 Возвращает TEXT("")
```

<a id="sym-938833"></a>

## ECollectionShareType::ToText

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 114 · function

```
FText ECollectionShareType::ToText(const Type InType)
```

AST · строки 114–132

```
116 Выбор ветви — switch(InType)
118   Ветка CST_System
119     Возвращает NSLOCTEXT("ECollectionShareType", "CST_System", "System")
120   Ветка CST_Local
121     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Local", "Local")
122   Ветка CST_Private
123     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Private", "Private")
124   Ветка CST_Shared
125     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Shared", "Shared")
126   Ветка CST_All
127     Возвращает NSLOCTEXT("ECollectionShareType", "CST_All", "All")
128   Ветка default
129     Выходит из ближайшего цикла или switch — break;
131 Возвращает FText::GetEmpty()
```

<a id="sym-938834"></a>

## ECollectionShareType::GetDescription

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 134 · function

```
FText ECollectionShareType::GetDescription(const Type InType)
```

AST · строки 134–150

```
136 Выбор ветви — switch (InType)
138   Ветка CST_Local
139     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Local_Description", "Local. This collection is only visible to you and is not in revision control.")
140   Ветка CST_Private
141     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Private_Description", "Private. This collection is only visible to you.")
142   Ветка CST_Shared
143     Возвращает NSLOCTEXT("ECollectionShareType", "CST_Shared_Description", "Shared. This collection is visible to everyone.")
144   Ветка CST_System
145   Ветка CST_All
146   Ветка default
147     Выходит из ближайшего цикла или switch — break;
149 Возвращает FText::GetEmpty()
```

<a id="sym-938835"></a>

## ECollectionShareType::GetIconStyleName

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 152 · function

```
FName ECollectionShareType::GetIconStyleName(const Type InType,const TCHAR * InSizeSuffix=TEXT (".Small"))
```

AST · строки 152–168

```
154 Выбор ветви — switch (InType)
156   Ветка CST_Local
157     Возвращает FName(*FString::Printf(TEXT("ContentBrowser.Local%s"), InSizeSuffix))
158   Ветка CST_Private
159     Возвращает FName(*FString::Printf(TEXT("ContentBrowser.Private%s"), InSizeSuffix))
160   Ветка CST_Shared
161     Возвращает FName(*FString::Printf(TEXT("ContentBrowser.Shared%s"), InSizeSuffix))
162   Ветка CST_System
163   Ветка CST_All
164   Ветка default
165     Выходит из ближайшего цикла или switch — break;
167 Возвращает NAME_None
```

<a id="sym-938836"></a>

## ECollectionShareType::IsValidChildType

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 170 · function

```
bool ECollectionShareType::IsValidChildType(const Type InParentType,const Type InChildType)
```

AST · строки 170–191

```
172 Если (InParentType == CST_Local)
175   Возвращает InChildType == CST_Local
178 Если (InParentType == CST_Private)
181   Возвращает InChildType == CST_Local || InChildType == CST_Private
184 Если (InParentType == CST_Shared)
187   Возвращает InChildType == CST_Local || InChildType == CST_Private || InChildType == CST_Shared
190 Возвращает false
```

<a id="sym-938837"></a>

## ENUM_RANGE_BY_COUNT

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 194 · prototype

```
ENUM_RANGE_BY_COUNT(ECollectionShareType::Type,ECollectionShareType::CST_All)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-938838"></a>

## FCollectionNameType::FCollectionNameType

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 221 · function

```
FCollectionNameType::FCollectionNameType(FName InName,ECollectionShareType::Type InType)
```

AST · строки 221–224

```
222 Инициализирует — : Name(InName) , Type(InType)
224 Пустое тело функции.
```

<a id="sym-938839"></a>

## FCollectionNameType::operator ==

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 226 · function

```
bool FCollectionNameType::operator ==(const FCollectionNameType & Other) const
```

AST · строки 226–229

```
228 Возвращает Name == Other.Name && Type == Other.Type
```

<a id="sym-938840"></a>

## FCollectionNameType::operator !=

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 231 · function

```
bool FCollectionNameType::operator !=(const FCollectionNameType & Other) const
```

AST · строки 231–234

```
233 Возвращает !(*this == Other)
```

<a id="sym-938841"></a>

## GetTypeHash

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 236 · function

```
uint32 GetTypeHash(const FCollectionNameType & Key)
```

AST · строки 236–242

```
238 Объявляет — uint32 Hash = 0;
239 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Name))
240 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Type))
241 Возвращает Hash
```

<a id="sym-938842"></a>

## FCollectionRef::FCollectionRef

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 251 · function

```
FCollectionRef::FCollectionRef(const TSharedPtr<ICollectionContainer> & InContainer,const FCollectionNameType & InCollection)
```

AST · строки 251–256

```
252 Инициализирует — : Container(InContainer) , Name(InCollection.Name) , Type(InCollection.Type)
255 Пустое тело функции.
```

<a id="sym-938843"></a>

## FCollectionRef::FCollectionRef

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 258 · function

```
FCollectionRef::FCollectionRef(const TSharedPtr<ICollectionContainer> & InContainer,FName InName,ECollectionShareType::Type InType)
```

AST · строки 258–263

```
259 Инициализирует — : Container(InContainer) , Name(InName) , Type(InType)
262 Пустое тело функции.
```

<a id="sym-938844"></a>

## FCollectionRef::operator ==

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 265 · function

```
bool FCollectionRef::operator ==(const FCollectionRef & Other) const
```

AST · строки 265–268

```
267 Возвращает Container == Other.Container && Name == Other.Name && Type == Other.Type
```

<a id="sym-938845"></a>

## FCollectionRef::operator !=

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 270 · function

```
bool FCollectionRef::operator !=(const FCollectionRef & Other) const
```

AST · строки 270–273

```
272 Возвращает !(*this == Other)
```

<a id="sym-938846"></a>

## GetTypeHash

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 275 · function

```
uint32 GetTypeHash(const FCollectionRef & Key)
```

AST · строки 275–282

```
277 Объявляет — uint32 Hash = 0;
278 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Container))
279 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Name))
280 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.Type))
281 Возвращает Hash
```

<a id="sym-938847"></a>

## FCollectionRef::IsValid

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 284 · function

```
bool FCollectionRef::IsValid() const
```

AST · строки 284–287

```
286 Возвращает Container.IsValid() && Name != NAME_None && Type < ECollectionShareType::CST_All
```

<a id="sym-938848"></a>

## ICollectionRedirectorFollower::~ICollectionRedirectorFollower

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 316 · prototype

```
ICollectionRedirectorFollower::~ICollectionRedirectorFollower()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938849"></a>

## ICollectionRedirectorFollower::FixupObject

Source/Developer/CollectionManager/Public/CollectionManagerTypes.h, строка 319 · prototype

```
bool ICollectionRedirectorFollower::FixupObject(const FSoftObjectPath & InObjectPath,FSoftObjectPath & OutNewObjectPath)
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938850"></a>

## UCollectionSettings::GetSectionText

Source/Developer/CollectionManager/Public/CollectionSettings.h, строка 15 · prototype

```
FText UCollectionSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938806)

<a id="sym-938851"></a>

## UCollectionSettings::GetSectionDescription

Source/Developer/CollectionManager/Public/CollectionSettings.h, строка 16 · prototype

```
FText UCollectionSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0939.md#sym-938807)

<a id="sym-938852"></a>

## ICollectionContainer::ICollectionContainer

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 14 · prototype

```
ICollectionContainer::ICollectionContainer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938853"></a>

## ICollectionContainer::ICollectionContainer

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 15 · prototype

```
ICollectionContainer::ICollectionContainer(const ICollectionContainer &)
```

Явное объявление · строки 15–15

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-938854"></a>

## ICollectionContainer::~ICollectionContainer

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 16 · prototype

```
ICollectionContainer::~ICollectionContainer()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938855"></a>

## ICollectionContainer::operator =

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 18 · prototype

```
ICollectionContainer & ICollectionContainer::operator =(const ICollectionContainer &)
```

Явное объявление · строки 18–18

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-938856"></a>

## ICollectionContainer::GetCollectionSource

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 21 · prototype

```
const TSharedRef<ICollectionSource> & ICollectionContainer::GetCollectionSource() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938857"></a>

## ICollectionContainer::IsReadOnly

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 24 · prototype

```
bool ICollectionContainer::IsReadOnly(ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938858"></a>

## ICollectionContainer::SetReadOnly

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 27 · prototype

```
void ICollectionContainer::SetReadOnly(ECollectionShareType::Type ShareType,bool bReadOnly)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938859"></a>

## ICollectionContainer::IsHidden

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 30 · prototype

```
bool ICollectionContainer::IsHidden() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938860"></a>

## ICollectionContainer::SetHidden

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 33 · prototype

```
void ICollectionContainer::SetHidden(bool bHidden)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938861"></a>

## ICollectionContainer::HasCollections

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 36 · prototype

```
bool ICollectionContainer::HasCollections() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938862"></a>

## ICollectionContainer::GetCollections

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 39 · prototype

```
void ICollectionContainer::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938863"></a>

## ICollectionContainer::GetCollections

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 42 · prototype

```
void ICollectionContainer::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938864"></a>

## ICollectionContainer::GetCollectionNames

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 45 · prototype

```
void ICollectionContainer::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938865"></a>

## ICollectionContainer::GetRootCollections

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 48 · prototype

```
void ICollectionContainer::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938866"></a>

## ICollectionContainer::GetRootCollectionNames

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 51 · prototype

```
void ICollectionContainer::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938867"></a>

## ICollectionContainer::GetChildCollections

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 54 · prototype

```
void ICollectionContainer::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938868"></a>

## ICollectionContainer::GetChildCollectionNames

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 57 · prototype

```
void ICollectionContainer::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938869"></a>

## ICollectionContainer::GetParentCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 60 · prototype

```
TOptional<FCollectionNameType> ICollectionContainer::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938870"></a>

## ICollectionContainer::CollectionExists

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 63 · prototype

```
bool ICollectionContainer::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938871"></a>

## ICollectionContainer::GetAssetsInCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 70 · prototype

```
bool ICollectionContainer::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & OutAssetPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938872"></a>

## ICollectionContainer::GetClassesInCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 77 · prototype

```
bool ICollectionContainer::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938873"></a>

## ICollectionContainer::GetObjectsInCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 84 · prototype

```
bool ICollectionContainer::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938874"></a>

## ICollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 87 · prototype

```
void ICollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938875"></a>

## ICollectionContainer::GetCollectionsContainingObject

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 90 · prototype

```
void ICollectionContainer::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938876"></a>

## ICollectionContainer::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 93 · prototype

```
void ICollectionContainer::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938877"></a>

## ICollectionContainer::GetCollectionsStringForObject

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 96 · prototype

```
FString ICollectionContainer::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,bool bFullPaths=true) const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938878"></a>

## ICollectionContainer::MakeCollectionPath

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 99 · prototype

```
FString ICollectionContainer::MakeCollectionPath(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938879"></a>

## ICollectionContainer::CreateUniqueCollectionName

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 106 · prototype

```
void ICollectionContainer::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938880"></a>

## ICollectionContainer::IsValidCollectionName

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 117 · prototype

```
bool ICollectionContainer::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr) const
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938881"></a>

## ICollectionContainer::CreateCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 129 · prototype

```
bool ICollectionContainer::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError=nullptr)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938882"></a>

## ICollectionContainer::RenameCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 143 · prototype

```
bool ICollectionContainer::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError=nullptr)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938883"></a>

## ICollectionContainer::ReparentCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 158 · prototype

```
bool ICollectionContainer::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938884"></a>

## ICollectionContainer::DestroyCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 170 · prototype

```
bool ICollectionContainer::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938885"></a>

## ICollectionContainer::AddToCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 182 · prototype

```
bool ICollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938886"></a>

## ICollectionContainer::AddToCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 185 · prototype

```
bool ICollectionContainer::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded=nullptr,FText * OutError=nullptr)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938887"></a>

## ICollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 199 · prototype

```
bool ICollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938888"></a>

## ICollectionContainer::RemoveFromCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 202 · prototype

```
bool ICollectionContainer::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved=nullptr,FText * OutError=nullptr)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938889"></a>

## ICollectionContainer::SetDynamicQueryText

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 215 · prototype

```
bool ICollectionContainer::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError=nullptr)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938890"></a>

## ICollectionContainer::GetDynamicQueryText

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 228 · prototype

```
bool ICollectionContainer::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError=nullptr) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938891"></a>

## ICollectionContainer::TestDynamicQuery

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 242 · prototype

```
bool ICollectionContainer::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError=nullptr) const
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938892"></a>

## ICollectionContainer::EmptyCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 254 · prototype

```
bool ICollectionContainer::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938893"></a>

## ICollectionContainer::SaveCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 269 · prototype

```
bool ICollectionContainer::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938894"></a>

## ICollectionContainer::UpdateCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 283 · prototype

```
bool ICollectionContainer::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938895"></a>

## ICollectionContainer::GetCollectionStatusInfo

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 294 · prototype

```
bool ICollectionContainer::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError=nullptr) const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938896"></a>

## ICollectionContainer::HasCollectionColors

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 304 · prototype

```
bool ICollectionContainer::HasCollectionColors(TArray<FLinearColor> * OutColors=nullptr) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938897"></a>

## ICollectionContainer::GetCollectionColor

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 315 · prototype

```
bool ICollectionContainer::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError=nullptr) const
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938898"></a>

## ICollectionContainer::SetCollectionColor

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 328 · prototype

```
bool ICollectionContainer::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError=nullptr)
```

Явное объявление · строки 328–328

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938899"></a>

## ICollectionContainer::GetCollectionStorageMode

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 341 · prototype

```
bool ICollectionContainer::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError=nullptr) const
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938900"></a>

## ICollectionContainer::IsObjectInCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 354 · prototype

```
bool ICollectionContainer::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,FText * OutError=nullptr) const
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938901"></a>

## ICollectionContainer::IsValidParentCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 370 · prototype

```
bool ICollectionContainer::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr) const
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938902"></a>

## ICollectionContainer::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 375 · prototype

```
ICollectionContainer::DECLARE_EVENT_TwoParams(ICollectionContainer,FIsHiddenChangedEvent,ICollectionContainer &,bool)
```

Явное объявление · строки 375–375

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FIsHiddenChangedEvent,ICollectionContainer &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938903"></a>

## ICollectionContainer::OnIsHiddenChanged

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 376 · prototype

```
FIsHiddenChangedEvent & ICollectionContainer::OnIsHiddenChanged()
```

Явное объявление · строки 376–376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938904"></a>

## ICollectionContainer::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 379 · prototype

```
ICollectionContainer::DECLARE_EVENT_TwoParams(ICollectionContainer,FCollectionCreatedEvent,ICollectionContainer &,const FCollectionNameType &)
```

Явное объявление · строки 379–379

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FCollectionCreatedEvent,ICollectionContainer &,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938905"></a>

## ICollectionContainer::OnCollectionCreated

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 380 · prototype

```
FCollectionCreatedEvent & ICollectionContainer::OnCollectionCreated()
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938906"></a>

## ICollectionContainer::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 383 · prototype

```
ICollectionContainer::DECLARE_EVENT_TwoParams(ICollectionContainer,FCollectionDestroyedEvent,ICollectionContainer &,const FCollectionNameType &)
```

Явное объявление · строки 383–383

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FCollectionDestroyedEvent,ICollectionContainer &,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938907"></a>

## ICollectionContainer::OnCollectionDestroyed

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 384 · prototype

```
FCollectionDestroyedEvent & ICollectionContainer::OnCollectionDestroyed()
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938908"></a>

## ICollectionContainer::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 387 · prototype

```
ICollectionContainer::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAssetsAddedToCollection,ICollectionContainer &,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>)
```

Явное объявление · строки 387–387

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsAddedToCollection,ICollectionContainer &,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-938909"></a>

## ICollectionContainer::OnAssetsAddedToCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 388 · prototype

```
FOnAssetsAddedToCollection & ICollectionContainer::OnAssetsAddedToCollection()
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938910"></a>

## ICollectionContainer::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 391 · prototype

```
ICollectionContainer::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnAssetsRemovedFromCollection,ICollectionContainer &,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>)
```

Явное объявление · строки 391–391

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsRemovedFromCollection,ICollectionContainer &,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-938911"></a>

## ICollectionContainer::OnAssetsRemovedFromCollection

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 392 · prototype

```
FOnAssetsRemovedFromCollection & ICollectionContainer::OnAssetsRemovedFromCollection()
```

Явное объявление · строки 392–392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938912"></a>

## ICollectionContainer::DECLARE_EVENT_ThreeParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 395 · prototype

```
ICollectionContainer::DECLARE_EVENT_ThreeParams(ICollectionContainer,FCollectionRenamedEvent,ICollectionContainer &,const FCollectionNameType &,const FCollectionNameType &)
```

Явное объявление · строки 395–395

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FCollectionRenamedEvent,ICollectionContainer &,const FCollectionNameType &,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-938913"></a>

## ICollectionContainer::OnCollectionRenamed

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 396 · prototype

```
FCollectionRenamedEvent & ICollectionContainer::OnCollectionRenamed()
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938914"></a>

## ICollectionContainer::DECLARE_EVENT_FourParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 399 · prototype

```
ICollectionContainer::DECLARE_EVENT_FourParams(ICollectionContainer,FCollectionReparentedEvent,ICollectionContainer &,const FCollectionNameType &,const TOptional<FCollectionNameType> &,const TOptional<FCollectionNameType> &)
```

Явное объявление · строки 399–399

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FCollectionReparentedEvent,ICollectionContainer &,const FCollectionNameType &,const TOptional<FCollectionNameType> &,const TOptional<FCollectionNameType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-938915"></a>

## ICollectionContainer::OnCollectionReparented

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 400 · prototype

```
FCollectionReparentedEvent & ICollectionContainer::OnCollectionReparented()
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938916"></a>

## ICollectionContainer::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 403 · prototype

```
ICollectionContainer::DECLARE_EVENT_TwoParams(ICollectionContainer,FCollectionUpdatedEvent,ICollectionContainer &,const FCollectionNameType &)
```

Явное объявление · строки 403–403

```
Объявляет событие. Аргументы объявления — (ICollectionContainer,FCollectionUpdatedEvent,ICollectionContainer &,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938917"></a>

## ICollectionContainer::OnCollectionUpdated

Source/Developer/CollectionManager/Public/ICollectionContainer.h, строка 404 · prototype

```
FCollectionUpdatedEvent & ICollectionContainer::OnCollectionUpdated()
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938918"></a>

## ICollectionManager::ICollectionManager

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 15 · prototype

```
ICollectionManager::ICollectionManager()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938919"></a>

## ICollectionManager::ICollectionManager

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 16 · prototype

```
ICollectionManager::ICollectionManager(const ICollectionManager &)
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-938920"></a>

## ICollectionManager::~ICollectionManager

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 17 · prototype

```
ICollectionManager::~ICollectionManager()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-938921"></a>

## ICollectionManager::operator =

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 19 · prototype

```
ICollectionManager & ICollectionManager::operator =(const ICollectionManager &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-938922"></a>

## ICollectionManager::GetProjectCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 22 · prototype

```
const TSharedRef<ICollectionContainer> & ICollectionManager::GetProjectCollectionContainer() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938923"></a>

## ICollectionManager::AddCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 25 · prototype

```
TSharedPtr<ICollectionContainer> ICollectionManager::AddCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938924"></a>

## ICollectionManager::RemoveCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 28 · prototype

```
bool ICollectionManager::RemoveCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938925"></a>

## ICollectionManager::HasCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 31 · prototype

```
bool ICollectionManager::HasCollectionContainer(const TSharedRef<ICollectionContainer> & CollectionContainer) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938926"></a>

## ICollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 34 · prototype

```
TSharedPtr<ICollectionContainer> ICollectionManager::FindCollectionContainer(FName CollectionSourceName) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938927"></a>

## ICollectionManager::FindCollectionContainer

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 37 · prototype

```
TSharedPtr<ICollectionContainer> ICollectionManager::FindCollectionContainer(const TSharedRef<ICollectionSource> & CollectionSource) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938928"></a>

## ICollectionManager::GetCollectionContainers

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 40 · prototype

```
void ICollectionManager::GetCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938929"></a>

## ICollectionManager::GetVisibleCollectionContainers

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 43 · prototype

```
void ICollectionManager::GetVisibleCollectionContainers(TArray<TSharedPtr<ICollectionContainer>> & OutCollectionContainers) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938930"></a>

## ICollectionManager::TryParseCollectionPath

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 46 · prototype

```
bool ICollectionManager::TryParseCollectionPath(const FString & CollectionPath,TSharedPtr<ICollectionContainer> * OutCollectionContainer,FName * OutCollectionName,ECollectionShareType::Type * OutShareType) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938931"></a>

## ICollectionManager::HasCollections

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 50 · prototype

```
bool ICollectionManager::HasCollections() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938932"></a>

## ICollectionManager::GetCollections

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 54 · prototype

```
void ICollectionManager::GetCollections(TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938933"></a>

## ICollectionManager::GetCollections

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 58 · prototype

```
void ICollectionManager::GetCollections(FName CollectionName,TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938934"></a>

## ICollectionManager::GetCollectionNames

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 62 · prototype

```
void ICollectionManager::GetCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938935"></a>

## ICollectionManager::GetRootCollections

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 66 · prototype

```
void ICollectionManager::GetRootCollections(TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938936"></a>

## ICollectionManager::GetRootCollectionNames

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 70 · prototype

```
void ICollectionManager::GetRootCollectionNames(ECollectionShareType::Type ShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938937"></a>

## ICollectionManager::GetChildCollections

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 74 · prototype

```
void ICollectionManager::GetChildCollections(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FCollectionNameType> & OutCollections) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938938"></a>

## ICollectionManager::GetChildCollectionNames

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 78 · prototype

```
void ICollectionManager::GetChildCollectionNames(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionShareType::Type ChildShareType,TArray<FName> & CollectionNames) const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938939"></a>

## ICollectionManager::GetParentCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 82 · prototype

```
TOptional<FCollectionNameType> ICollectionManager::GetParentCollection(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938940"></a>

## ICollectionManager::CollectionExists

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 86 · prototype

```
bool ICollectionManager::CollectionExists(FName CollectionName,ECollectionShareType::Type ShareType) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938941"></a>

## ICollectionManager::GetAssetsInCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 94 · prototype

```
bool ICollectionManager::GetAssetsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & OutAssetPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938942"></a>

## ICollectionManager::GetClassesInCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 102 · prototype

```
bool ICollectionManager::GetClassesInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FTopLevelAssetPath> & ClassPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938943"></a>

## ICollectionManager::GetObjectsInCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 110 · prototype

```
bool ICollectionManager::GetObjectsInCollection(FName CollectionName,ECollectionShareType::Type ShareType,TArray<FSoftObjectPath> & ObjectPaths,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938944"></a>

## ICollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 114 · prototype

```
void ICollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,TArray<FName> & OutCollectionNames,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938945"></a>

## ICollectionManager::GetCollectionsContainingObject

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 118 · prototype

```
void ICollectionManager::GetCollectionsContainingObject(const FSoftObjectPath & ObjectPath,TArray<FCollectionNameType> & OutCollections,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938946"></a>

## ICollectionManager::GetCollectionsContainingObjects

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 122 · prototype

```
void ICollectionManager::GetCollectionsContainingObjects(const TArray<FSoftObjectPath> & ObjectPaths,TMap<FCollectionNameType,TArray<FSoftObjectPath>> & OutCollectionsAndMatchedObjects,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938947"></a>

## ICollectionManager::GetCollectionsStringForObject

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 126 · prototype

```
FString ICollectionManager::GetCollectionsStringForObject(const FSoftObjectPath & ObjectPath,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,bool bFullPaths=true) const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938948"></a>

## ICollectionManager::CreateUniqueCollectionName

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 134 · prototype

```
void ICollectionManager::CreateUniqueCollectionName(FName BaseName,ECollectionShareType::Type ShareType,FName & OutCollectionName) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938949"></a>

## ICollectionManager::IsValidCollectionName

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 146 · prototype

```
bool ICollectionManager::IsValidCollectionName(const FString & CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr) const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938950"></a>

## ICollectionManager::CreateCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 159 · prototype

```
bool ICollectionManager::CreateCollection(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type StorageMode,FText * OutError=nullptr)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938951"></a>

## ICollectionManager::RenameCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 174 · prototype

```
bool ICollectionManager::RenameCollection(FName CurrentCollectionName,ECollectionShareType::Type CurrentShareType,FName NewCollectionName,ECollectionShareType::Type NewShareType,FText * OutError=nullptr)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938952"></a>

## ICollectionManager::ReparentCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 190 · prototype

```
bool ICollectionManager::ReparentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938953"></a>

## ICollectionManager::DestroyCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 203 · prototype

```
bool ICollectionManager::DestroyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938954"></a>

## ICollectionManager::AddToCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 216 · prototype

```
bool ICollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938955"></a>

## ICollectionManager::AddToCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 220 · prototype

```
bool ICollectionManager::AddToCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumAdded=nullptr,FText * OutError=nullptr)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938956"></a>

## ICollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 235 · prototype

```
bool ICollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938957"></a>

## ICollectionManager::RemoveFromCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 239 · prototype

```
bool ICollectionManager::RemoveFromCollection(FName CollectionName,ECollectionShareType::Type ShareType,TConstArrayView<FSoftObjectPath> ObjectPaths,int32 * OutNumRemoved=nullptr,FText * OutError=nullptr)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938958"></a>

## ICollectionManager::SetDynamicQueryText

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 253 · prototype

```
bool ICollectionManager::SetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,const FString & InQueryText,FText * OutError=nullptr)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938959"></a>

## ICollectionManager::GetDynamicQueryText

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 267 · prototype

```
bool ICollectionManager::GetDynamicQueryText(FName CollectionName,ECollectionShareType::Type ShareType,FString & OutQueryText,FText * OutError=nullptr) const
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938960"></a>

## ICollectionManager::TestDynamicQuery

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 282 · prototype

```
bool ICollectionManager::TestDynamicQuery(FName CollectionName,ECollectionShareType::Type ShareType,const ITextFilterExpressionContext & InContext,bool & OutResult,FText * OutError=nullptr) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938961"></a>

## ICollectionManager::EmptyCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 295 · prototype

```
bool ICollectionManager::EmptyCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938962"></a>

## ICollectionManager::SaveCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 311 · prototype

```
bool ICollectionManager::SaveCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938963"></a>

## ICollectionManager::UpdateCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 326 · prototype

```
bool ICollectionManager::UpdateCollection(FName CollectionName,ECollectionShareType::Type ShareType,FText * OutError=nullptr)
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938964"></a>

## ICollectionManager::GetCollectionStatusInfo

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 338 · prototype

```
bool ICollectionManager::GetCollectionStatusInfo(FName CollectionName,ECollectionShareType::Type ShareType,FCollectionStatusInfo & OutStatusInfo,FText * OutError=nullptr) const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938965"></a>

## ICollectionManager::HasCollectionColors

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 349 · prototype

```
bool ICollectionManager::HasCollectionColors(TArray<FLinearColor> * OutColors=nullptr) const
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938966"></a>

## ICollectionManager::GetCollectionColor

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 361 · prototype

```
bool ICollectionManager::GetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,TOptional<FLinearColor> & OutColor,FText * OutError=nullptr) const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938967"></a>

## ICollectionManager::SetCollectionColor

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 375 · prototype

```
bool ICollectionManager::SetCollectionColor(FName CollectionName,ECollectionShareType::Type ShareType,const TOptional<FLinearColor> & NewColor,FText * OutError=nullptr)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938968"></a>

## ICollectionManager::GetCollectionStorageMode

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 389 · prototype

```
bool ICollectionManager::GetCollectionStorageMode(FName CollectionName,ECollectionShareType::Type ShareType,ECollectionStorageMode::Type & OutStorageMode,FText * OutError=nullptr) const
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938969"></a>

## ICollectionManager::IsObjectInCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 403 · prototype

```
bool ICollectionManager::IsObjectInCollection(const FSoftObjectPath & ObjectPath,FName CollectionName,ECollectionShareType::Type ShareType,ECollectionRecursionFlags::Flags RecursionMode=ECollectionRecursionFlags::Self,FText * OutError=nullptr) const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938970"></a>

## ICollectionManager::IsValidParentCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 420 · prototype

```
bool ICollectionManager::IsValidParentCollection(FName CollectionName,ECollectionShareType::Type ShareType,FName ParentCollectionName,ECollectionShareType::Type ParentShareType,FText * OutError=nullptr) const
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938971"></a>

## ICollectionManager::GetLastError

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 426 · prototype

```
FText ICollectionManager::GetLastError() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938972"></a>

## ICollectionManager::HandleFixupRedirectors

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 432 · prototype

```
void ICollectionManager::HandleFixupRedirectors(ICollectionRedirectorFollower & InRedirectorFollower)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938973"></a>

## ICollectionManager::HandleRedirectorDeleted

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 438 · prototype

```
bool ICollectionManager::HandleRedirectorDeleted(const FSoftObjectPath & ObjectPath,FText * OutError=nullptr)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938974"></a>

## ICollectionManager::HandleRedirectorsDeleted

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 444 · prototype

```
bool ICollectionManager::HandleRedirectorsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths,FText * OutError=nullptr)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938975"></a>

## ICollectionManager::HandleObjectRenamed

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 447 · prototype

```
void ICollectionManager::HandleObjectRenamed(const FSoftObjectPath & OldObjectPath,const FSoftObjectPath & NewObjectPath)
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938976"></a>

## ICollectionManager::HandleObjectDeleted

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 450 · prototype

```
void ICollectionManager::HandleObjectDeleted(const FSoftObjectPath & ObjectPath)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938977"></a>

## ICollectionManager::HandleObjectsDeleted

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 453 · prototype

```
void ICollectionManager::HandleObjectsDeleted(TConstArrayView<FSoftObjectPath> ObjectPaths)
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938978"></a>

## ICollectionManager::DECLARE_EVENT_OneParam

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 456 · prototype

```
ICollectionManager::DECLARE_EVENT_OneParam(ICollectionManager,FCollectionContainerCreatedEvent,const TSharedRef<ICollectionContainer> &)
```

Явное объявление · строки 456–456

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionContainerCreatedEvent,const TSharedRef<ICollectionContainer> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-938979"></a>

## ICollectionManager::OnCollectionContainerCreated

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 457 · prototype

```
FCollectionContainerCreatedEvent & ICollectionManager::OnCollectionContainerCreated()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938980"></a>

## ICollectionManager::DECLARE_EVENT_OneParam

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 460 · prototype

```
ICollectionManager::DECLARE_EVENT_OneParam(ICollectionManager,FCollectionContainerDestroyedEvent,const TSharedRef<ICollectionContainer> &)
```

Явное объявление · строки 460–460

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionContainerDestroyedEvent,const TSharedRef<ICollectionContainer> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-938981"></a>

## ICollectionManager::OnCollectionContainerDestroyed

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 461 · prototype

```
FCollectionContainerDestroyedEvent & ICollectionManager::OnCollectionContainerDestroyed()
```

Явное объявление · строки 461–461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938982"></a>

## ICollectionManager::DECLARE_EVENT_OneParam

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 464 · prototype

```
ICollectionManager::DECLARE_EVENT_OneParam(ICollectionManager,FCollectionCreatedEvent,const FCollectionNameType &)
```

Явное объявление · строки 464–464

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionCreatedEvent,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-938983"></a>

## ICollectionManager::OnCollectionCreated

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 466 · prototype

```
FCollectionCreatedEvent & ICollectionManager::OnCollectionCreated()
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938984"></a>

## ICollectionManager::DECLARE_EVENT_OneParam

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 469 · prototype

```
ICollectionManager::DECLARE_EVENT_OneParam(ICollectionManager,FCollectionDestroyedEvent,const FCollectionNameType &)
```

Явное объявление · строки 469–469

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionDestroyedEvent,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-938985"></a>

## ICollectionManager::OnCollectionDestroyed

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 471 · prototype

```
FCollectionDestroyedEvent & ICollectionManager::OnCollectionDestroyed()
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938986"></a>

## ICollectionManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 474 · prototype

```
ICollectionManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetsAddedToCollection,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>)
```

Явное объявление · строки 474–474

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsAddedToCollection,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-938987"></a>

## ICollectionManager::OnAssetsAddedToCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 476 · prototype

```
FOnAssetsAddedToCollection & ICollectionManager::OnAssetsAddedToCollection()
```

Явное объявление · строки 476–476

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938988"></a>

## ICollectionManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 479 · prototype

```
ICollectionManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAssetsRemovedFromCollection,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>)
```

Явное объявление · строки 479–479

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAssetsRemovedFromCollection,const FCollectionNameType &,TConstArrayView<FSoftObjectPath>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-938989"></a>

## ICollectionManager::OnAssetsRemovedFromCollection

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 481 · prototype

```
FOnAssetsRemovedFromCollection & ICollectionManager::OnAssetsRemovedFromCollection()
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938990"></a>

## ICollectionManager::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 484 · prototype

```
ICollectionManager::DECLARE_EVENT_TwoParams(ICollectionManager,FCollectionRenamedEvent,const FCollectionNameType &,const FCollectionNameType &)
```

Явное объявление · строки 484–484

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionRenamedEvent,const FCollectionNameType &,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938991"></a>

## ICollectionManager::OnCollectionRenamed

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 486 · prototype

```
FCollectionRenamedEvent & ICollectionManager::OnCollectionRenamed()
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938992"></a>

## ICollectionManager::DECLARE_EVENT_ThreeParams

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 489 · prototype

```
ICollectionManager::DECLARE_EVENT_ThreeParams(ICollectionManager,FCollectionReparentedEvent,const FCollectionNameType &,const TOptional<FCollectionNameType> &,const TOptional<FCollectionNameType> &)
```

Явное объявление · строки 489–489

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionReparentedEvent,const FCollectionNameType &,const TOptional<FCollectionNameType> &,const TOptional<FCollectionNameType> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-938993"></a>

## ICollectionManager::OnCollectionReparented

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 491 · prototype

```
FCollectionReparentedEvent & ICollectionManager::OnCollectionReparented()
```

Явное объявление · строки 491–491

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938994"></a>

## ICollectionManager::DECLARE_EVENT_OneParam

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 494 · prototype

```
ICollectionManager::DECLARE_EVENT_OneParam(ICollectionManager,FCollectionUpdatedEvent,const FCollectionNameType &)
```

Явное объявление · строки 494–494

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FCollectionUpdatedEvent,const FCollectionNameType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-938995"></a>

## ICollectionManager::OnCollectionUpdated

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 496 · prototype

```
FCollectionUpdatedEvent & ICollectionManager::OnCollectionUpdated()
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938996"></a>

## ICollectionManager::DECLARE_EVENT_TwoParams

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 502 · prototype

```
ICollectionManager::DECLARE_EVENT_TwoParams(ICollectionManager,FAddToCollectionCheckinDescriptionEvent,const FName &,TArray<FText> &)
```

Явное объявление · строки 502–502

```
Объявляет событие. Аргументы объявления — (ICollectionManager,FAddToCollectionCheckinDescriptionEvent,const FName &,TArray<FText> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-938997"></a>

## ICollectionManager::OnAddToCollectionCheckinDescriptionEvent

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 503 · prototype

```
FAddToCollectionCheckinDescriptionEvent & ICollectionManager::OnAddToCollectionCheckinDescriptionEvent()
```

Явное объявление · строки 503–503

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938998"></a>

## ICollectionManager::SuppressObjectDeletionHandling

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 506 · prototype

```
UE_INTERNAL void ICollectionManager::SuppressObjectDeletionHandling()
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-938999"></a>

## ICollectionManager::ResumeObjectDeletionHandling

Source/Developer/CollectionManager/Public/ICollectionManager.h, строка 507 · prototype

```
UE_INTERNAL void ICollectionManager::ResumeObjectDeletionHandling()
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-939000"></a>

## ICollectionSource::ICollectionSource

Source/Developer/CollectionManager/Public/ICollectionSource.h, строка 11 · prototype

```
ICollectionSource::ICollectionSource()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

