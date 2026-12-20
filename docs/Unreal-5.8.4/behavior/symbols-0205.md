# Записи 204001–205000

[По модулям](README.md) · [Предыдущий том](symbols-0204.md) · [Следующий том](symbols-0206.md)

<a id="sym-204001"></a>

## FAIAssistantEnumTestGetEnumValueFromDescriptionIgnoringCase::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 135 · function

```
bool FAIAssistantEnumTestGetEnumValueFromDescriptionIgnoringCase::RunTest(const FString & UnusedParameters)
```

AST · строки 135–146

```
137 Операция — (void)TestEqual( TEXT("Adjective::Bish"), *GetEnumValueFromDescription(AdjectiveDescriptions, TEXT("wHaCk"), ESearchCase::IgnoreCase), EAdjective::Bish)
141 Операция — (void)TestEqual( TEXT("Adjective::Bosh"), *GetEnumValueFromDescription(AdjectiveDescriptions, TEXT("kaPOW"), ESearchCase::IgnoreCase), EAdjective::Bosh)
145 Возвращает true
```

<a id="sym-204002"></a>

## UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 148 · prototype

```
UE_ENUM_METADATA_DECLARE(EAdjective,ADJECTIVE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-204003"></a>

## UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 149 · prototype

```
UE_ENUM_METADATA_DEFINE(EAdjective,ADJECTIVE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-204004"></a>

## FAIAssistantEnumTestMetadataMacro::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantEnumTest.cpp, строка 157 · function

```
bool FAIAssistantEnumTestMetadataMacro::RunTest(const FString & UnusedParameters)
```

AST · строки 157–175

```
159 Операция — (void)TestEqual( TEXT("AdjectivesCount"), EAdjectiveCount, AdjectivesCount)
163 Операция — (void)TestEqual( TEXT("Adjective::Bish"), LexToString(EAdjective::Bish), **GetEnumValueDescription(EAdjectiveDescriptions, EAdjective::Bish))
168 Объявляет — EAdjective AdjectiveFromString;
169 Вызывает LexFromString(AdjectiveFromString, TEXT("Kapow"))
170 Операция — (void)TestEqual( TEXT("Adjective::Bosh"), AdjectiveFromString, EAdjective::Bosh)
174 Возвращает true
```

<a id="sym-204005"></a>

## GeneralFakeExecuteWhenReadyTestFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 14 · function

```
void GeneralFakeExecuteWhenReadyTestFunction(FAutomationTestBase & AutomationTest,const FFakeExecuteWhenReady::ETestMode TestMode)
```

AST · строки 14–73

```
16 Объявляет — static const FString TestStringWhenWaiting = TEXT("Waiting");
17 Объявляет — static const FString TestStringWhenExecuted = TEXT("Executed");
19 Объявляет — FString TestStringCurrent = TestStringWhenWaiting;
22 Объявляет — FFakeExecuteWhenReady FakeExecuteWhenReady(TestMode);
24 Вызывает FakeExecuteWhenReady.ExecuteWhenReady([&TestStringCurrent]() { TestStringCurrent = TestStringWhenExecuted; })
29 Вызывает FakeExecuteWhenReady.ExecuteWhenReady([] { // Empty function added, to test function count. })
35 Цикл — for (int32 I = 0; I <= FakeExecuteWhenReady.FakeStateTransitionCount + 10; I++)
37   Вызывает FakeExecuteWhenReady.SetFakeStateCount(I)
39   Вызывает FakeExecuteWhenReady.UpdateExecuteWhenReady()
41   Если (TestMode == FFakeExecuteWhenReady::ExecuteWhenStateHitsValue)
43     Если (I >= FFakeExecuteWhenReady::FakeStateTransitionCount)
45       Вызывает AutomationTest.TestEqual("TestString", TestStringCurrent, TestStringWhenExecuted)
46       Вызывает AutomationTest.TestEqual("DeferredExecutionFunctionCount", FakeExecuteWhenReady.GetNumDeferredExecutionFunctions(), 0)
48     Иначе
50       Вызывает AutomationTest.TestEqual("TestString", TestStringCurrent, TestStringWhenWaiting)
51       Вызывает AutomationTest.TestEqual("DeferredExecutionFunctionCount", FakeExecuteWhenReady.GetNumDeferredExecutionFunctions(), 2)
54   Иначе
54     Если (TestMode == FFakeExecuteWhenReady::RejectWhenStateHitsValue)
56       Если (I >= FFakeExecuteWhenReady::FakeStateTransitionCount)
58         Вызывает AutomationTest.TestEqual("TestString", TestStringCurrent, TestStringWhenWaiting)
59         Вызывает AutomationTest.TestEqual("DeferredExecutionFunctionCount", FakeExecuteWhenReady.GetNumDeferredExecutionFunctions(), 0)
61       Иначе
63         Вызывает AutomationTest.TestEqual("TestString", TestStringCurrent, TestStringWhenWaiting)
64         Вызывает AutomationTest.TestEqual("DeferredExecutionFunctionCount", FakeExecuteWhenReady.GetNumDeferredExecutionFunctions(), 2)
67     Иначе
67       Если (TestMode == FFakeExecuteWhenReady::IgnoreWhenStateHitsValue)
69         Вызывает AutomationTest.TestEqual("TestString", TestStringCurrent, TestStringWhenWaiting)
70         Вызывает AutomationTest.TestEqual("DeferredExecutionFunctionCount", FakeExecuteWhenReady.GetNumDeferredExecutionFunctions(), 2)
```

<a id="sym-204006"></a>

## GeneralFakeExecuteWhenReadyTestFunction::__anonebc4d3940102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 25 · function

```
GeneralFakeExecuteWhenReadyTestFunction::__anonebc4d3940102()
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&TestStringCurrent]
26 Записывает в TestStringCurrent значение TestStringWhenExecuted
```

<a id="sym-204007"></a>

## GeneralFakeExecuteWhenReadyTestFunction::__anonebc4d3940202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 30 · function

```
GeneralFakeExecuteWhenReadyTestFunction::__anonebc4d3940202
```

Лямбда AST · строки 30–32

```
29 Захват лямбды — []
30 Пустое тело функции.
```

<a id="sym-204008"></a>

## AIAssistantExecuteWhenReadyTestExecute::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 83 · function

```
bool AIAssistantExecuteWhenReadyTestExecute::RunTest(const FString & UnusedParameters)
```

AST · строки 83–88

```
85 Вызывает GeneralFakeExecuteWhenReadyTestFunction(*this, FFakeExecuteWhenReady::ExecuteWhenStateHitsValue)
87 Возвращает true
```

<a id="sym-204009"></a>

## AIAssistantExecuteWhenReadyTestReject::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 98 · function

```
bool AIAssistantExecuteWhenReadyTestReject::RunTest(const FString & UnusedParameters)
```

AST · строки 98–103

```
100 Вызывает GeneralFakeExecuteWhenReadyTestFunction(*this, FFakeExecuteWhenReady::RejectWhenStateHitsValue)
102 Возвращает true
```

<a id="sym-204010"></a>

## AIAssistantExecuteWhenReadyTestIgnore::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantExecuteWhenReadyTest.cpp, строка 113 · function

```
bool AIAssistantExecuteWhenReadyTestIgnore::RunTest(const FString & UnusedParameters)
```

AST · строки 113–118

```
115 Вызывает GeneralFakeExecuteWhenReadyTestFunction(*this, FFakeExecuteWhenReady::IgnoreWhenStateHitsValue)
117 Возвращает true
```

<a id="sym-204011"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::FFakeExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.cpp, строка 9 · function

```
UE::AIAssistant::FFakeExecuteWhenReady::FFakeExecuteWhenReady(ETestMode InTestMode)
```

Границы Ctags · строки 9–12

```
11 Пустое тело функции.
```

<a id="sym-204012"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::SetFakeStateCount

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.cpp, строка 15 · function

```
void UE::AIAssistant::FFakeExecuteWhenReady::SetFakeStateCount(const int32 InFakeStateCount)
```

Выполняет присваивание FakeStateCount из InFakeStateCount. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 15–18

```
17 Записывает в FakeStateCount значение InFakeStateCount
```

<a id="sym-204013"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::GetExecuteWhenReadyState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.cpp, строка 21 · function

```
UE::AIAssistant::FExecuteWhenReady::EExecuteWhenReadyState UE::AIAssistant::FFakeExecuteWhenReady::GetExecuteWhenReadyState()
```

Границы Ctags · строки 21–35

```
23 Если (TestMode == ExecuteWhenStateHitsValue)
25   Возвращает (FakeStateCount == FakeStateTransitionCount ? EExecuteWhenReadyState::Execute : EExecuteWhenReadyState::Wait)
27 Иначе
27   Если (TestMode == RejectWhenStateHitsValue)
29     Возвращает (FakeStateCount == FakeStateTransitionCount ? EExecuteWhenReadyState::Reject : EExecuteWhenReadyState::Wait)
31   Иначе
33     Возвращает EExecuteWhenReadyState::Wait
```

<a id="sym-204014"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::FFakeExecuteWhenReady

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.h, строка 24 · prototype

```
UE::AIAssistant::FFakeExecuteWhenReady::FFakeExecuteWhenReady(ETestMode InTestMode)
```

[Разбор связанной реализации](symbols-0205.md#sym-204011)

<a id="sym-204015"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::SetFakeStateCount

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.h, строка 29 · prototype

```
void UE::AIAssistant::FFakeExecuteWhenReady::SetFakeStateCount(const int32 InFakeStateCount)
```

[Разбор связанной реализации](symbols-0205.md#sym-204012)

<a id="sym-204016"></a>

## UE::AIAssistant::FFakeExecuteWhenReady::GetExecuteWhenReadyState

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeExecuteWhenReady.h, строка 32 · prototype

```
EExecuteWhenReadyState UE::AIAssistant::FFakeExecuteWhenReady::GetExecuteWhenReadyState()
```

[Разбор связанной реализации](symbols-0205.md#sym-204013)

<a id="sym-204017"></a>

## UE::AIAssistant::FFakeToolset::FFakeToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 11 · function

```
UE::AIAssistant::FFakeToolset::FFakeToolset(const FString & Name)
```

AST · строки 11–14

```
11 Инициализирует — : Name(Name)
13 Пустое тело функции.
```

<a id="sym-204018"></a>

## UE::AIAssistant::FFakeToolset::~FFakeToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 16 · prototype

```
UE::AIAssistant::FFakeToolset::~FFakeToolset()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204019"></a>

## UE::AIAssistant::FFakeToolset::ExecuteToolInternal

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 18 · function

```
TFuture<TValueOrError<FString,FString>> UE::AIAssistant::FFakeToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

AST · строки 18–36

```
21 Объявляет — TSharedPtr<TPromise<TValueOrError<FString, FString>>> Promise;
22 Если (!ToolPromises.RemoveAndCopyValue(ToolName, Promise) || !Promise)
24   Записывает в Promise значение MakeShared<TPromise<TValueOrError<FString, FString>>>( MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(FString(TEXT("Tool not found")))))
29 Возвращает Promise->GetFuture().Next( [this, ToolName = ToolName](const TValueOrError<FString, FString>& Result) -> TValueOrError<FString, FString> { ToolResultsByName.FindOrAdd(ToolName).Add(Result); return Result; })
```

<a id="sym-204020"></a>

## UE::AIAssistant::FFakeToolset::ExecuteToolInternal::__anon9b353d5b0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 32 · function

```
TValueOrError<FString,FString> UE::AIAssistant::FFakeToolset::ExecuteToolInternal::__anon9b353d5b0102(const TValueOrError<FString, FString>& Result)
```

Лямбда AST · строки 32–35

```
30 Захват лямбды — [this, ToolName = ToolName]
33 Вызывает ToolResultsByName.FindOrAdd(ToolName).Add(Result)
34 Возвращает Result
```

<a id="sym-204021"></a>

## UE::AIAssistant::FFakeToolset::GetJsonSchemaInternal

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 38 · function

```
FString UE::AIAssistant::FFakeToolset::GetJsonSchemaInternal() const
```

AST · строки 38–53

```
42 Объявляет — FString Tools;
43 Объявляет — bool bFirst = true;
44 Перебор — for (const auto& [ToolName, ToolPromise] : ToolPromises)
46   Если (!bFirst)
46     Обновляет Tools операцией += с ","
47   Записывает в bFirst значение false
48   Обновляет Tools операцией += с FString::Printf(TEXT(R"json("%s.%s")json"), *GetToolsetName(), *ToolName)
50 Объявляет — FString ToolsetSchema = FString::Printf(TEXT( R"json({"name":"%s","tools":[%s]})json"), *GetToolsetName(), *Tools);
52 Возвращает ToolsetSchema
```

<a id="sym-204022"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 55 · function

```
FString UE::AIAssistant::FFakeToolset::GetToolsetName() const
```

AST · строки 55–58

```
57 Возвращает Name
```

<a id="sym-204023"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetVersion

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 60 · function

```
FString UE::AIAssistant::FFakeToolset::GetToolsetVersion() const
```

Возвращает результат TEXT с аргументами "1.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("1.0")
```

<a id="sym-204024"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetDescription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 65 · function

```
FString UE::AIAssistant::FFakeToolset::GetToolsetDescription() const
```

Возвращает результат TEXT с аргументами "Fake Toolset for testing.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает TEXT("Fake Toolset for testing.")
```

<a id="sym-204025"></a>

## UE::AIAssistant::FFakeToolset::AddFakeToolCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.cpp, строка 70 · function

```
TSharedPtr<TPromise<TValueOrError<FString,FString>>> UE::AIAssistant::FFakeToolset::AddFakeToolCall(const FString & ToolName,TPromise<TValueOrError<FString,FString>> && Promise)
```

AST · строки 70–76

```
74 Возвращает ToolPromises.Add( ToolName, MakeShared<TPromise<TValueOrError<FString, FString>>>(MoveTemp(Promise)))
```

<a id="sym-204026"></a>

## UE::AIAssistant::FFakeToolset::FFakeToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 25 · prototype

```
UE::AIAssistant::FFakeToolset::FFakeToolset(const FString & Name)
```

[Разбор связанной реализации](symbols-0205.md#sym-204017)

<a id="sym-204027"></a>

## UE::AIAssistant::FFakeToolset::~FFakeToolset

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 26 · prototype

```
UE::AIAssistant::FFakeToolset::~FFakeToolset()
```

[Разбор связанной реализации](symbols-0205.md#sym-204018)

<a id="sym-204028"></a>

## UE::AIAssistant::FFakeToolset::ExecuteToolInternal

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 28 · prototype

```
TFuture<TValueOrError<FString,FString>> UE::AIAssistant::FFakeToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0205.md#sym-204019)

<a id="sym-204029"></a>

## UE::AIAssistant::FFakeToolset::GetJsonSchemaInternal

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 31 · prototype

```
FString UE::AIAssistant::FFakeToolset::GetJsonSchemaInternal() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204021)

<a id="sym-204030"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 33 · prototype

```
FString UE::AIAssistant::FFakeToolset::GetToolsetName() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204022)

<a id="sym-204031"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetVersion

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 35 · prototype

```
FString UE::AIAssistant::FFakeToolset::GetToolsetVersion() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204023)

<a id="sym-204032"></a>

## UE::AIAssistant::FFakeToolset::GetToolsetDescription

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeToolset.h, строка 36 · prototype

```
FString UE::AIAssistant::FFakeToolset::GetToolsetDescription() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204024)

<a id="sym-204033"></a>

## UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 9 · function

```
TUniquePtr<FFakeWebApi::FExecutedAsyncFunction> UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCall(FAutomationTestBase & TestCase,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments) const
```

AST · строки 9–30

```
15 Объявляет — TUniquePtr<FExecutedAsyncFunction> ReturnFunction;
16 Объявляет — auto FoundFunctions = FindExecutedAsyncFunctions(InstanceName, FunctionName);
17 Если (TestCase.TestEqual(FunctionName, 1, FoundFunctions.Num()))
19   Объявляет — const auto& FoundFunction = FoundFunctions[0];
20   Объявляет — bool bCalled;
21   Записывает в bCalled значение TestCase.TestEqual( FString::Printf(TEXT("%s_Called"), FunctionName), FoundFunction.FunctionName, FunctionName)
24   Записывает в bCalled значение TestCase.TestEqual( FString::Printf(TEXT("%s_Args"), FunctionName), FoundFunction.Arguments, Arguments) && bCalled
27   Записывает в ReturnFunction значение MakeUnique<FExecutedAsyncFunction>(FoundFunction)
29 Возвращает ReturnFunction
```

<a id="sym-204034"></a>

## UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 32 · function

```
bool UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete(FAutomationTestBase & TestCase,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * ResultJson,bool bResultJsonIsError)
```

AST · строки 32–46

```
40 Объявляет — auto FoundFunction = TestExpectAsyncFunctionCall(TestCase, InstanceName, FunctionName, Arguments);
42 Если (!FoundFunction.IsValid())
42   Возвращает false
44 Вызывает CompleteAsyncFunction(*FoundFunction, ResultJson, bResultJsonIsError)
45 Возвращает true
```

<a id="sym-204035"></a>

## UE::AIAssistant::FFakeWebApi::FindExecutedAsyncFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 48 · function

```
TArray<FFakeWebApi::FExecutedAsyncFunction> UE::AIAssistant::FFakeWebApi::FindExecutedAsyncFunctions(const TCHAR * InstanceName,const FString & FunctionName) const
```

AST · строки 48–63

```
51 Объявляет — TArray<FExecutedAsyncFunction> FoundFunctions;
52 Объявляет — const TCHAR* ExpectedInstanceName = InstanceName ? InstanceName : *FWebApi::WebApiObjectName;
54 Перебор — for (const auto& Function : ExecutedAsyncFunctions)
56   Если (Function.InstanceName == ExpectedInstanceName && Function.FunctionName == FunctionName)
59     Вызывает FoundFunctions.Add(Function)
62 Возвращает FoundFunctions
```

<a id="sym-204036"></a>

## UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 65 · function

```
void UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions(const FString & FunctionName)
```

AST · строки 65–72

```
67 Вызывает ExecutedAsyncFunctions.RemoveAll( [&FunctionName](FExecutedAsyncFunction& Function) { return Function.FunctionName == FunctionName; })
```

<a id="sym-204037"></a>

## UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions::__anonaec279c90102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 69 · function

```
UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions::__anonaec279c90102(FExecutedAsyncFunction& Function)
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [&FunctionName]
70 Возвращает Function.FunctionName == FunctionName
```

<a id="sym-204038"></a>

## UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 74 · function

```
void UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction(const FExecutedAsyncFunction & ExecutedAsyncFunction,const FString & ResultJson,bool bResultJsonIsError)
```

AST · строки 74–89

```
78 Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *WebJavaScriptResultDelegate, ExecutedAsyncFunction.HandlerId, ResultJson, bResultJsonIsError)
84 Вызывает ExecutedAsyncFunctions.RemoveAll( [&ExecutedAsyncFunction](const FExecutedAsyncFunction& Other) { return Other.HandlerId == ExecutedAsyncFunction.HandlerId; })
```

<a id="sym-204039"></a>

## UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction::__anonaec279c90202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 86 · function

```
UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction::__anonaec279c90202(const FExecutedAsyncFunction& Other)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&ExecutedAsyncFunction]
87 Возвращает Other.HandlerId == ExecutedAsyncFunction.HandlerId
```

<a id="sym-204040"></a>

## UE::AIAssistant::FFakeWebApi::InvokeCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 91 · function

```
void UE::AIAssistant::FFakeWebApi::InvokeCallback(const FString & HandlerId,const FString & ResultJson,bool bResultJsonIsError)
```

Передаёт управление FWebJavaScriptResultDelegateAccessor::CallHandleResult с аргументами  *WebJavaScriptResultDelegate, HandlerId, ResultJson, bResultJsonIsError. Сам вызов записан как отдельная инструкция.

AST · строки 91–96

```
94 Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *WebJavaScriptResultDelegate, HandlerId, ResultJson, bResultJsonIsError)
```

<a id="sym-204041"></a>

## UE::AIAssistant::FFakeWebApi::RegisterCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 98 · function

```
FString UE::AIAssistant::FFakeWebApi::RegisterCallback(TFunction<UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus (UAIAssistantWebJavaScriptResultDelegate::FResult)> Callback)
```

AST · строки 98–104

```
102 Вызывает RegisteredCallbackHandlerIds.Add(FWebApi::RegisterCallback(MoveTemp(Callback)))
103 Возвращает RegisteredCallbackHandlerIds.Last()
```

<a id="sym-204042"></a>

## UE::AIAssistant::FFakeWebApi::ExecuteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.cpp, строка 106 · function

```
void UE::AIAssistant::FFakeWebApi::ExecuteAsyncFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * HandlerId)
```

AST · строки 106–116

```
110 Вызывает FWebApi::ExecuteAsyncFunction(InstanceName, FunctionName, Arguments, HandlerId)
111 Вызывает ExecutedAsyncFunctions.Emplace( FExecutedAsyncFunction{ InstanceName ? InstanceName : TEXT(""), FunctionName, Arguments, HandlerId })
```

<a id="sym-204043"></a>

## UE::AIAssistant::FFakeWebApi::~FFakeWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 37 · prototype

```
UE::AIAssistant::FFakeWebApi::~FFakeWebApi()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204044"></a>

## UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 41 · prototype

```
TUniquePtr<FExecutedAsyncFunction> UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCall(FAutomationTestBase & TestCase,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments=TEXT ("")) const
```

Комментарий исходника

```
Ensure a JavaScript function was called with the specified arguments.
If InstanceName is null, the default object instance WebApiObjectName is expected.
```

<a id="sym-204045"></a>

## UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 50 · prototype

```
bool UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete(FAutomationTestBase & TestCase,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * ResultJson,bool bResultJsonIsError)
```

[Разбор связанной реализации](symbols-0205.md#sym-204034)

Комментарий исходника

```
Ensure a JavaScript function was called with the specified arguments and complete it
with ResultJson as a result of error if bResultJsonIsError is true.
If InstanceName is null, the default object instance WebApiObjectName is expected.
```

<a id="sym-204046"></a>

## UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 63 · function

```
bool UE::AIAssistant::FFakeWebApi::TestExpectAsyncFunctionCallAndComplete(FAutomationTestBase & TestCase,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,ResultFutureType & ResultFuture,const TCHAR * ResultJson,bool bResultJsonIsError)
```

AST · строки 63–95

```
72 Вызывает check(FunctionName)
73 Если (!(TestCase.TestFalse( FString::Printf(TEXT("%s_CompleteBeforeHandler"), FunctionName), ResultFuture.IsReady()) && TestExpectAsyncFunctionCallAndComplete( TestCase, InstanceName, FunctionName, Arguments, ResultJson, bResultJsonIsError) && TestCase.TestTrue( FString::Printf(TEXT("%s_CompleteAfterHandler"), FunctionName), ResultFuture.IsReady())))
83   Возвращает false
85 Объявляет — const auto& Result = ResultFuture.Get();
86 Объявляет — bool bCompletedAsExpected;
87 Записывает в bCompletedAsExpected значение TestCase.TestEqual( FString::Printf(TEXT("%s_ResultHasError"), FunctionName), Result.HasError(), bResultJsonIsError)
90 Записывает в bCompletedAsExpected значение TestCase.TestEqual( FString::Printf(TEXT("%s_HasExpectedResult"), FunctionName), bResultJsonIsError ? Result.GetError() : GetValueOrEmptyString(Result), ResultJson) && bCompletedAsExpected
94 Возвращает bCompletedAsExpected
```

<a id="sym-204047"></a>

## UE::AIAssistant::FFakeWebApi::FindExecutedAsyncFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 100 · prototype

```
TArray<FExecutedAsyncFunction> UE::AIAssistant::FFakeWebApi::FindExecutedAsyncFunctions(const TCHAR * InstanceName,const FString & FunctionName) const
```

Комментарий исходника

```
Find executed functions by name.
If InstanceName is null, the default object instance WebApiObjectName is used in the
search.
```

<a id="sym-204048"></a>

## UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 104 · prototype

```
void UE::AIAssistant::FFakeWebApi::RemoveAsyncFunctions(const FString & FunctionName)
```

[Разбор связанной реализации](symbols-0205.md#sym-204036)

Комментарий исходника

```
Remove executed functions by name.
```

<a id="sym-204049"></a>

## UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 107 · prototype

```
void UE::AIAssistant::FFakeWebApi::CompleteAsyncFunction(const FExecutedAsyncFunction & ExecutedAsyncFunction,const FString & ResultJson,bool bResultJsonIsError)
```

[Разбор связанной реализации](symbols-0205.md#sym-204038)

Комментарий исходника

```
Complete an executed function.
```

<a id="sym-204050"></a>

## UE::AIAssistant::FFakeWebApi::InvokeCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 112 · prototype

```
void UE::AIAssistant::FFakeWebApi::InvokeCallback(const FString & HandlerId,const FString & ResultJson,bool bResultJsonIsError)
```

[Разбор связанной реализации](symbols-0205.md#sym-204040)

Комментарий исходника

```
Invoke a registered callback.
```

<a id="sym-204051"></a>

## UE::AIAssistant::FFakeWebApi::ExecuteAsyncFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 116 · prototype

```
void UE::AIAssistant::FFakeWebApi::ExecuteAsyncFunction(const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments,const TCHAR * HandlerId)
```

[Разбор связанной реализации](symbols-0205.md#sym-204042)

<a id="sym-204052"></a>

## UE::AIAssistant::FFakeWebApi::RegisterCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 120 · prototype

```
FString UE::AIAssistant::FFakeWebApi::RegisterCallback(TFunction<UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus (UAIAssistantWebJavaScriptResultDelegate::FResult)> Callback)
```

[Разбор связанной реализации](symbols-0205.md#sym-204041)

<a id="sym-204053"></a>

## UE::AIAssistant::FFakeWebApi::GetValueOrEmptyString

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 127 · function

```
FString UE::AIAssistant::FFakeWebApi::GetValueOrEmptyString(const TValueOrError<ValueType,FString> & ValueOrError)
```

AST · строки 127–131

```
129 Вызывает check(!ValueOrError.HasError())
130 Возвращает ValueOrError.GetValue().ToJson(false)
```

<a id="sym-204054"></a>

## UE::AIAssistant::FFakeWebApi::GetValueOrEmptyString

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 135 · function

```
FString UE::AIAssistant::FFakeWebApi::GetValueOrEmptyString(const TValueOrError<void,FString> & ValueOrError)
```

AST · строки 135–139

```
137 Вызывает check(!ValueOrError.HasError())
138 Возвращает FString()
```

<a id="sym-204055"></a>

## UE::AIAssistant::FFakeWebApi::GetWebApiAvailableFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebApi.h, строка 147 · function

```
FString UE::AIAssistant::FFakeWebApi::GetWebApiAvailableFunction()
```

AST · строки 147–147

```
147 Возвращает WebApiAvailableFunction
```

<a id="sym-204056"></a>

## UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::~FFakeWebJavaScriptDelegateBinder

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebJavaScriptDelegateBinder.h, строка 23 · prototype

```
UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::~FFakeWebJavaScriptDelegateBinder()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204057"></a>

## UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::BindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebJavaScriptDelegateBinder.h, строка 25 · function

```
void UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

AST · строки 25–36

```
27 Если (BoundObjects.Find(Name))
29   Вызывает UE_LOGF( LogAIAssistant, Error, "Unable to bind object %ls as JavaScript delegate as it is already bound", *Name)
33   Завершает вызов без значения
35 Вызывает BoundObjects.Emplace(Name, BoundObject{ TStrongObjectPtr<UObject>(Object), bIsPermanent })
```

<a id="sym-204058"></a>

## UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::UnbindUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebJavaScriptDelegateBinder.h, строка 38 · function

```
void UE::AIAssistant::FFakeWebJavaScriptDelegateBinder::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

AST · строки 38–57

```
40 Объявляет — auto* BoundObject = BoundObjects.Find(Name);
41 Если (!BoundObject)
43   Вызывает UE_LOGF( LogAIAssistant, Error, "Object %ls was not bound as a JavaScript delegate", *Name)
46   Завершает вызов без значения
48 Если (BoundObject->bIsPermanent != bIsPermanent)
50   Вызывает UE_LOGF( LogAIAssistant, Error, "Unable to unbind object %ls due to bIsPermanent mismatch %d vs %d", *Name, bIsPermanent ? 1 : 0, BoundObject->bIsPermanent ? 1 : 0)
54   Завершает вызов без значения
56 Вызывает BoundObjects.Remove(Name)
```

<a id="sym-204059"></a>

## UE::AIAssistant::FFakeWebJavaScriptExecutor::~FFakeWebJavaScriptExecutor

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebJavaScriptExecutor.h, строка 14 · prototype

```
UE::AIAssistant::FFakeWebJavaScriptExecutor::~FFakeWebJavaScriptExecutor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204060"></a>

## UE::AIAssistant::FFakeWebJavaScriptExecutor::ExecuteJavaScript

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFakeWebJavaScriptExecutor.h, строка 16 · function

```
void UE::AIAssistant::FFakeWebJavaScriptExecutor::ExecuteJavaScript(const FString & JavaScriptText)
```

Передаёт управление ExecutedJavaScriptText.Add с аргументами JavaScriptText. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ExecutedJavaScriptText.Add(JavaScriptText)
```

<a id="sym-204061"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 13 · function

```
FAIAssistantFileLockManagerTest,"AI.Assistant.FileLockManager",AIAssistantTest::Flags END_DEFINE_SPEC(FAIAssistantFileLockManagerTest)
```

Границы Ctags · строки 13–175

```
17 Объявляет — using namespace UE::AIAssistant;
19 Вызывает AfterEach([this] { FFileLockManager::ClearLockedFiles(); })
24 Вызывает Describe("AddLockedFile", [this] { It("returns true when adding a new file", [this] { const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue(TEXT("Should return true for new file"), bResult); }); It("returns false when adding a duplicate file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestFalse(TEXT("Should return false for duplicate"), bResult); }); It("returns false for empty path", [this] { const bool bResult = FFileLockManager::AddLockedFile(TEXT("")); TestFalse(TEXT("Should return false for empty path"), bResult); }); It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("Game/MyAsset")); TestTrue( TEXT("Should be findable with leading slash"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); It("treats paths with and without leading slash as the same", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::AddLockedFile(TEXT("Game/MyAsset")); TestFalse(TEXT("Should detect duplicate after normalization"), bResult); }); })
61 Вызывает Describe("RemoveLockedFile", [this] { It("returns true when removing an existing file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestTrue(TEXT("Should return true for existing file"), bResult); }); It("returns false when removing a non-existent file", [this] { const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestFalse(TEXT("Should return false for non-existent file"), bResult); }); It("file is no longer locked after removal", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestFalse( TEXT("File should not be locked after removal"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("Game/MyAsset")); TestTrue(TEXT("Should remove via normalized path"), bResult); }); })
93 Вызывает Describe("IsFileLocked", [this] { It("returns false for unlocked file", [this] { TestFalse( TEXT("Should return false for unlocked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); It("returns true for locked file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Should return true for locked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); It("matches sub-assets via dot prefix", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Sub-asset should be locked"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset.SubObject"))); }); It("does not match unrelated paths that share a prefix", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/My")); TestFalse( TEXT("Should not match path that merely starts with the locked prefix"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Should find locked file without leading slash"), FFileLockManager::IsFileLocked(TEXT("Game/MyAsset"))); }); })
135 Вызывает Describe("GetLockedFiles", [this] { It("returns empty set when no files are locked", [this] { const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles(); TestEqual(TEXT("Should have no locked files"), LockedFiles.Num(), 0); }); It("returns all locked files", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/AssetA")); FFileLockManager::AddLockedFile(TEXT("/Game/AssetB")); const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles(); TestEqual(TEXT("Should have two locked files"), LockedFiles.Num(), 2); TestTrue(TEXT("Should contain AssetA"), LockedFiles.Contains(TEXT("/Game/AssetA"))); TestTrue(TEXT("Should contain AssetB"), LockedFiles.Contains(TEXT("/Game/AssetB"))); }); })
154 Вызывает Describe("ClearLockedFiles", [this] { It("removes all locked files", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/AssetA")); FFileLockManager::AddLockedFile(TEXT("/Game/AssetB")); FFileLockManager::ClearLockedFiles(); TestEqual( TEXT("Should have no locked files after clear"), FFileLockManager::GetLockedFiles().Num(), 0); }); It("previously locked files are no longer locked", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); FFileLockManager::ClearLockedFiles(); TestFalse( TEXT("File should not be locked after clear"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); }); })
```

<a id="sym-204062"></a>

## END_DEFINE_SPEC::__anon060f8cde0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 20 · function

```
END_DEFINE_SPEC::__anon060f8cde0102
```

Лямбда AST · строки 20–22

```
19 Захват лямбды — [this]
21 Вызывает FFileLockManager::ClearLockedFiles()
```

<a id="sym-204063"></a>

## END_DEFINE_SPEC::__anon060f8cde0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon060f8cde0202
```

Лямбда AST · строки 25–59

```
24 Захват лямбды — [this]
26 Вызывает It("returns true when adding a new file", [this] { const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue(TEXT("Should return true for new file"), bResult); })
32 Вызывает It("returns false when adding a duplicate file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestFalse(TEXT("Should return false for duplicate"), bResult); })
39 Вызывает It("returns false for empty path", [this] { const bool bResult = FFileLockManager::AddLockedFile(TEXT("")); TestFalse(TEXT("Should return false for empty path"), bResult); })
45 Вызывает It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("Game/MyAsset")); TestTrue( TEXT("Should be findable with leading slash"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
53 Вызывает It("treats paths with and without leading slash as the same", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::AddLockedFile(TEXT("Game/MyAsset")); TestFalse(TEXT("Should detect duplicate after normalization"), bResult); })
```

<a id="sym-204064"></a>

## END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0302
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [this]
28 Объявляет — const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"));
29 Вызывает TestTrue(TEXT("Should return true for new file"), bResult)
```

<a id="sym-204065"></a>

## END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0402
```

Лямбда AST · строки 33–37

```
32 Захват лямбды — [this]
34 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
35 Объявляет — const bool bResult = FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"));
36 Вызывает TestFalse(TEXT("Should return false for duplicate"), bResult)
```

<a id="sym-204066"></a>

## END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0502
```

Лямбда AST · строки 40–43

```
39 Захват лямбды — [this]
41 Объявляет — const bool bResult = FFileLockManager::AddLockedFile(TEXT(""));
42 Вызывает TestFalse(TEXT("Should return false for empty path"), bResult)
```

<a id="sym-204067"></a>

## END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 46 · function

```
END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0602
```

Лямбда AST · строки 46–51

```
45 Захват лямбды — [this]
47 Вызывает FFileLockManager::AddLockedFile(TEXT("Game/MyAsset"))
48 Вызывает TestTrue( TEXT("Should be findable with leading slash"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204068"></a>

## END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anon060f8cde0202::__anon060f8cde0702
```

Лямбда AST · строки 54–58

```
53 Захват лямбды — [this]
55 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
56 Объявляет — const bool bResult = FFileLockManager::AddLockedFile(TEXT("Game/MyAsset"));
57 Вызывает TestFalse(TEXT("Should detect duplicate after normalization"), bResult)
```

<a id="sym-204069"></a>

## END_DEFINE_SPEC::__anon060f8cde0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anon060f8cde0802
```

Лямбда AST · строки 62–91

```
61 Захват лямбды — [this]
63 Вызывает It("returns true when removing an existing file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestTrue(TEXT("Should return true for existing file"), bResult); })
70 Вызывает It("returns false when removing a non-existent file", [this] { const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestFalse(TEXT("Should return false for non-existent file"), bResult); })
76 Вызывает It("file is no longer locked after removal", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset")); TestFalse( TEXT("File should not be locked after removal"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
85 Вызывает It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("Game/MyAsset")); TestTrue(TEXT("Should remove via normalized path"), bResult); })
```

<a id="sym-204070"></a>

## END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 64 · function

```
END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0902
```

Лямбда AST · строки 64–68

```
63 Захват лямбды — [this]
65 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
66 Объявляет — const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset"));
67 Вызывает TestTrue(TEXT("Should return true for existing file"), bResult)
```

<a id="sym-204071"></a>

## END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 71 · function

```
END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0a02
```

Лямбда AST · строки 71–74

```
70 Захват лямбды — [this]
72 Объявляет — const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset"));
73 Вызывает TestFalse(TEXT("Should return false for non-existent file"), bResult)
```

<a id="sym-204072"></a>

## END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 77 · function

```
END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0b02
```

Лямбда AST · строки 77–83

```
76 Захват лямбды — [this]
78 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
79 Вызывает FFileLockManager::RemoveLockedFile(TEXT("/Game/MyAsset"))
80 Вызывает TestFalse( TEXT("File should not be locked after removal"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204073"></a>

## END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anon060f8cde0802::__anon060f8cde0c02
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this]
87 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
88 Объявляет — const bool bResult = FFileLockManager::RemoveLockedFile(TEXT("Game/MyAsset"));
89 Вызывает TestTrue(TEXT("Should remove via normalized path"), bResult)
```

<a id="sym-204074"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02
```

Лямбда AST · строки 94–133

```
93 Захват лямбды — [this]
95 Вызывает It("returns false for unlocked file", [this] { TestFalse( TEXT("Should return false for unlocked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
102 Вызывает It("returns true for locked file", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Should return true for locked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
110 Вызывает It("matches sub-assets via dot prefix", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Sub-asset should be locked"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset.SubObject"))); })
118 Вызывает It("does not match unrelated paths that share a prefix", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/My")); TestFalse( TEXT("Should not match path that merely starts with the locked prefix"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
126 Вызывает It("normalizes paths without leading slash", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); TestTrue( TEXT("Should find locked file without leading slash"), FFileLockManager::IsFileLocked(TEXT("Game/MyAsset"))); })
```

<a id="sym-204075"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde0e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 96 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde0e02
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [this]
97 Вызывает TestFalse( TEXT("Should return false for unlocked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204076"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde0f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 103 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde0f02
```

Лямбда AST · строки 103–108

```
102 Захват лямбды — [this]
104 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
105 Вызывает TestTrue( TEXT("Should return true for locked file"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204077"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 111 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1002
```

Лямбда AST · строки 111–116

```
110 Захват лямбды — [this]
112 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
113 Вызывает TestTrue( TEXT("Sub-asset should be locked"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset.SubObject")))
```

<a id="sym-204078"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1102
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [this]
120 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/My"))
121 Вызывает TestFalse( TEXT("Should not match path that merely starts with the locked prefix"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204079"></a>

## END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anon060f8cde0d02::__anon060f8cde1202
```

Лямбда AST · строки 127–132

```
126 Захват лямбды — [this]
128 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
129 Вызывает TestTrue( TEXT("Should find locked file without leading slash"), FFileLockManager::IsFileLocked(TEXT("Game/MyAsset")))
```

<a id="sym-204080"></a>

## END_DEFINE_SPEC::__anon060f8cde1302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 136 · function

```
END_DEFINE_SPEC::__anon060f8cde1302
```

Лямбда AST · строки 136–152

```
135 Захват лямбды — [this]
137 Вызывает It("returns empty set when no files are locked", [this] { const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles(); TestEqual(TEXT("Should have no locked files"), LockedFiles.Num(), 0); })
143 Вызывает It("returns all locked files", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/AssetA")); FFileLockManager::AddLockedFile(TEXT("/Game/AssetB")); const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles(); TestEqual(TEXT("Should have two locked files"), LockedFiles.Num(), 2); TestTrue(TEXT("Should contain AssetA"), LockedFiles.Contains(TEXT("/Game/AssetA"))); TestTrue(TEXT("Should contain AssetB"), LockedFiles.Contains(TEXT("/Game/AssetB"))); })
```

<a id="sym-204081"></a>

## END_DEFINE_SPEC::__anon060f8cde1302::__anon060f8cde1402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 138 · function

```
END_DEFINE_SPEC::__anon060f8cde1302::__anon060f8cde1402
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [this]
139 Объявляет — const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles();
140 Вызывает TestEqual(TEXT("Should have no locked files"), LockedFiles.Num(), 0)
```

<a id="sym-204082"></a>

## END_DEFINE_SPEC::__anon060f8cde1302::__anon060f8cde1502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon060f8cde1302::__anon060f8cde1502
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [this]
145 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/AssetA"))
146 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/AssetB"))
147 Объявляет — const TSet<FString> LockedFiles = FFileLockManager::GetLockedFiles();
148 Вызывает TestEqual(TEXT("Should have two locked files"), LockedFiles.Num(), 2)
149 Вызывает TestTrue(TEXT("Should contain AssetA"), LockedFiles.Contains(TEXT("/Game/AssetA")))
150 Вызывает TestTrue(TEXT("Should contain AssetB"), LockedFiles.Contains(TEXT("/Game/AssetB")))
```

<a id="sym-204083"></a>

## END_DEFINE_SPEC::__anon060f8cde1602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 155 · function

```
END_DEFINE_SPEC::__anon060f8cde1602
```

Лямбда AST · строки 155–174

```
154 Захват лямбды — [this]
156 Вызывает It("removes all locked files", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/AssetA")); FFileLockManager::AddLockedFile(TEXT("/Game/AssetB")); FFileLockManager::ClearLockedFiles(); TestEqual( TEXT("Should have no locked files after clear"), FFileLockManager::GetLockedFiles().Num(), 0); })
166 Вызывает It("previously locked files are no longer locked", [this] { FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset")); FFileLockManager::ClearLockedFiles(); TestFalse( TEXT("File should not be locked after clear"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset"))); })
```

<a id="sym-204084"></a>

## END_DEFINE_SPEC::__anon060f8cde1602::__anon060f8cde1702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 157 · function

```
END_DEFINE_SPEC::__anon060f8cde1602::__anon060f8cde1702
```

Лямбда AST · строки 157–164

```
156 Захват лямбды — [this]
158 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/AssetA"))
159 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/AssetB"))
160 Вызывает FFileLockManager::ClearLockedFiles()
161 Вызывает TestEqual( TEXT("Should have no locked files after clear"), FFileLockManager::GetLockedFiles().Num(), 0)
```

<a id="sym-204085"></a>

## END_DEFINE_SPEC::__anon060f8cde1602::__anon060f8cde1802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantFileLockManagerTest.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anon060f8cde1602::__anon060f8cde1802
```

Лямбда AST · строки 167–173

```
166 Захват лямбды — [this]
168 Вызывает FFileLockManager::AddLockedFile(TEXT("/Game/MyAsset"))
169 Вызывает FFileLockManager::ClearLockedFiles()
170 Вызывает TestFalse( TEXT("File should not be locked after clear"), FFileLockManager::IsFileLocked(TEXT("/Game/MyAsset")))
```

<a id="sym-204086"></a>

## UE_ENUM_METADATA_DECLARE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 27 · prototype

```
UE_ENUM_METADATA_DECLARE(ESpellType,UE_AI_ASSISTANT_SPELL_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1937)

<a id="sym-204087"></a>

## UE_ENUM_METADATA_DEFINE

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 28 · prototype

```
UE_ENUM_METADATA_DEFINE(ESpellType,UE_AI_ASSISTANT_SPELL_TYPE_ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1938)

<a id="sym-204088"></a>

## FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 55 · prototype

```
FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT(ESpellType::Shrink,FShrinkSpell)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-204089"></a>

## FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 56 · prototype

```
FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT(ESpellType::Vanish,FVanishSpell)
```

[Одноимённые определения макроса](macros.md#macro-1946)

<a id="sym-204090"></a>

## FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT_END

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 57 · prototype

```
FSpell::UE_JSON_SERIALIZE_ENUM_VARIANT_END()
```

[Одноимённые определения макроса](macros.md#macro-1947)

<a id="sym-204091"></a>

## FAIAssistantJsonVariantSerializerTestSave::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 66 · function

```
bool FAIAssistantJsonVariantSerializerTestSave::RunTest(const FString & UnusedParameters)
```

AST · строки 66–76

```
68 Объявляет — FSpell Spell;
69 Записывает в Spell.SpellType значение ESpellType::Vanish
70 Вызывает Spell.Spell.Emplace<FVanishSpell>()
71 Записывает в Spell.Spell.Get<FVanishSpell>().Duration значение 42
72 Возвращает TestEqual( TEXT("Spell"), Spell.ToJson(false), TEXT(R"json({"spellType":"vanish","spell":{"duration":42}})json"))
```

<a id="sym-204092"></a>

## FAIAssistantJsonVariantSerializerTestLoad::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantJsonVariantSerializerTest.cpp, строка 83 · function

```
bool FAIAssistantJsonVariantSerializerTestLoad::RunTest(const FString & UnusedParameters)
```

AST · строки 83–100

```
85 Объявляет — FSpell Spell;
86 Если (TestTrue( TEXT("Spell.FromJson"), Spell.FromJson(TEXT(R"json({"spellType":"shrink","spell":{"size":"ant"}})json"))))
90   Операция — (void)TestEqual(TEXT("Spell.SpellType"), Spell.SpellType, ESpellType::Shrink)
91   Если (TestTrue(TEXT("Spell.Spell"), Spell.Spell.IsType<FShrinkSpell>()))
93     Операция — (void)TestEqual( TEXT("Spell.Spell.Size"), Spell.Spell.Get<FShrinkSpell>().Size, TEXT("ant"))
99 Возвращает true
```

<a id="sym-204093"></a>

## UE::AIAssistant::MakeMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 16 · function

```
FMessage UE::AIAssistant::MakeMessage(int Index,EMessageRole MessageRole)
```

AST · строки 16–22

```
18 Объявляет — FMessage Message;
19 Записывает в Message.MessageId значение MakeMessageId(Index)
20 Записывает в Message.MessageRole значение MessageRole
21 Возвращает Message
```

<a id="sym-204094"></a>

## UE::AIAssistant::MakeTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 24 · function

```
FMessage UE::AIAssistant::MakeTextMessage(int Index,EMessageRole MessageRole,const FString & Text)
```

AST · строки 24–33

```
26 Объявляет — FMessage Message = MakeMessage(Index, MessageRole);
27 Объявляет — FMessageContent& MessageContent = Message.MessageContent.Emplace_GetRef();
28 Записывает в MessageContent.ContentType значение EMessageContentType::Text
29 Записывает в MessageContent.bVisibleToUser значение true
30 Вызывает MessageContent.Content.Emplace<FTextMessageContent>()
31 Записывает в MessageContent.Content.Get<FTextMessageContent>().Text значение Text
32 Возвращает Message
```

<a id="sym-204095"></a>

## UE::AIAssistant::MakeConversationId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 35 · function

```
FConversationId UE::AIAssistant::MakeConversationId(int Index)
```

AST · строки 35–41

```
37 Объявляет — FConversationId ConversationId;
38 Записывает в ConversationId.Id значение FString::Printf(TEXT("Conversation%i"), Index)
39 Записывает в ConversationId.Type значение TEXT("ConversationId")
40 Возвращает ConversationId
```

<a id="sym-204096"></a>

## UE::AIAssistant::MakeMessageId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 43 · function

```
FMessageId UE::AIAssistant::MakeMessageId(int Index)
```

AST · строки 43–49

```
45 Объявляет — FMessageId MessageId;
46 Записывает в MessageId.Id значение FString::Printf(TEXT("Message%i"), Index)
47 Записывает в MessageId.Type значение TEXT("Message")
48 Возвращает MessageId
```

<a id="sym-204097"></a>

## UE::AIAssistant::MakeAgentTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 51 · function

```
FMessage UE::AIAssistant::MakeAgentTextMessage(int Index,const FString & Text)
```

Возвращает результат MakeTextMessage с аргументами Index, EMessageRole::Agent, Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает MakeTextMessage(Index, EMessageRole::Agent, Text)
```

<a id="sym-204098"></a>

## UE::AIAssistant::MakeToolCallId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 56 · function

```
FString UE::AIAssistant::MakeToolCallId(int MessageIndex,int ToolCallIndex)
```

AST · строки 56–59

```
58 Возвращает FString::Printf(TEXT("ToolCall%i-%i"), MessageIndex, ToolCallIndex)
```

<a id="sym-204099"></a>

## UE::AIAssistant::MakeToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 61 · function

```
FToolCallContent UE::AIAssistant::MakeToolCallContent(FString Name,FString ArgumentsRawJson,TOptional<TTuple<int,int>> MessageAndToolCallIndex)
```

AST · строки 61–76

```
66 Объявляет — FToolCallContent ToolCallContent;
67 Записывает в ToolCallContent.Name значение Name
68 Записывает в ToolCallContent.ArgumentsRawJson значение ArgumentsRawJson
69 Если (MessageAndToolCallIndex.IsSet())
71   Объявляет — const auto& [MessageIndex, ToolCallIndex] = MessageAndToolCallIndex.GetValue();
72   Записывает в ToolCallContent.ToolCallId значение MakeToolCallId(MessageIndex, ToolCallIndex)
73   Записывает в ToolCallContent.ResponseRequired значение true
75 Возвращает ToolCallContent
```

<a id="sym-204100"></a>

## UE::AIAssistant::MakeAgentToolCallMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 78 · function

```
FMessage UE::AIAssistant::MakeAgentToolCallMessage(int Index,const TArray<FToolCallContent> & ToolCalls)
```

AST · строки 78–91

```
80 Объявляет — FMessage Message;
81 Записывает в Message.MessageRole значение EMessageRole::Agent
82 Записывает в Message.MessageId значение MakeMessageId(Index)
83 Перебор — for (const auto& ToolCallContent : ToolCalls)
85   Объявляет — FMessageContent& MessageContent = Message.MessageContent.Emplace_GetRef();
86   Записывает в MessageContent.ContentType значение EMessageContentType::ToolCall
87   Записывает в MessageContent.bVisibleToUser значение false
88   Вызывает MessageContent.Content.Emplace<FToolCallContent>(ToolCallContent)
90 Возвращает Message
```

<a id="sym-204101"></a>

## UE::AIAssistant::MakeUserTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 93 · function

```
FMessage UE::AIAssistant::MakeUserTextMessage(int Index,const FString & Text)
```

Возвращает результат MakeTextMessage с аргументами Index, EMessageRole::User, Text. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает MakeTextMessage(Index, EMessageRole::User, Text)
```

<a id="sym-204102"></a>

## UE::AIAssistant::MakeToolResponseContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 98 · function

```
FToolResponseContent UE::AIAssistant::MakeToolResponseContent(FString ToolCallId,FString Name,FString ResponseRawJson,TOptional<bool> Success,TOptional<FString> ErrorMessage)
```

AST · строки 98–112

```
105 Объявляет — FToolResponseContent Response;
106 Записывает в Response.ToolCallId значение ToolCallId
107 Записывает в Response.Name значение Name
108 Записывает в Response.ResponseRawJson значение ResponseRawJson
109 Записывает в Response.Success значение Success
110 Записывает в Response.ErrorMessage значение ErrorMessage
111 Возвращает Response
```

<a id="sym-204103"></a>

## UE::AIAssistant::MakeUserToolResponseMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 114 · function

```
FMessage UE::AIAssistant::MakeUserToolResponseMessage(int Index,const TArray<FToolResponseContent> & ToolResponses)
```

AST · строки 114–125

```
117 Объявляет — FMessage Message = MakeMessage(Index, EMessageRole::User);
118 Перебор — for (const FToolResponseContent& ToolResponse : ToolResponses)
120   Объявляет — FMessageContent& MessageContent = Message.MessageContent.Emplace_GetRef();
121   Записывает в MessageContent.ContentType значение EMessageContentType::ToolResponse
122   Вызывает MessageContent.Content.Emplace<FToolResponseContent>(ToolResponse)
124 Возвращает Message
```

<a id="sym-204104"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 127 · function

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId)
```

Возвращает результат MakeConversationUpdateEventJson с аргументами  ConversationId, EConversationUpdateType::MessagesUpdated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–131

```
129 Возвращает MakeConversationUpdateEventJson( ConversationId, EConversationUpdateType::MessagesUpdated)
```

<a id="sym-204105"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 133 · function

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId,EConversationUpdateType UpdateType)
```

AST · строки 133–138

```
137 Возвращает MakeConversationUpdateEventJson(ConversationId, *LexToString(UpdateType))
```

<a id="sym-204106"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.cpp, строка 140 · function

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId,const TCHAR * UpdateTypeString)
```

AST · строки 140–147

```
144 Возвращает FString::Printf( TEXT(R"js({"conversationId":{"id":"%s","type":"ConversationId"},"updateType":"%s"})js"), ConversationId, UpdateTypeString)
```

<a id="sym-204107"></a>

## UE::AIAssistant::MakeTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 9 · prototype

```
FMessage UE::AIAssistant::MakeTextMessage(int Index,EMessageRole MessageRole,const FString & Text)
```

[Разбор связанной реализации](symbols-0205.md#sym-204094)

<a id="sym-204108"></a>

## UE::AIAssistant::MakeConversationId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 11 · prototype

```
FConversationId UE::AIAssistant::MakeConversationId(int Index)
```

[Разбор связанной реализации](symbols-0205.md#sym-204095)

<a id="sym-204109"></a>

## UE::AIAssistant::MakeMessageId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 13 · prototype

```
FMessageId UE::AIAssistant::MakeMessageId(int Index)
```

[Разбор связанной реализации](symbols-0205.md#sym-204096)

<a id="sym-204110"></a>

## UE::AIAssistant::MakeMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 15 · prototype

```
FMessage UE::AIAssistant::MakeMessage(int Index,EMessageRole MessageRole)
```

[Разбор связанной реализации](symbols-0205.md#sym-204093)

<a id="sym-204111"></a>

## UE::AIAssistant::MakeAgentTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 17 · prototype

```
FMessage UE::AIAssistant::MakeAgentTextMessage(int Index,const FString & Text)
```

[Разбор связанной реализации](symbols-0205.md#sym-204097)

<a id="sym-204112"></a>

## UE::AIAssistant::MakeToolCallId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 19 · prototype

```
FString UE::AIAssistant::MakeToolCallId(int MessageIndex,int ToolCallIndex)
```

[Разбор связанной реализации](symbols-0205.md#sym-204098)

<a id="sym-204113"></a>

## UE::AIAssistant::MakeToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 21 · prototype

```
FToolCallContent UE::AIAssistant::MakeToolCallContent(FString Name,FString ArgumentsRawJson,TOptional<TTuple<int,int>> MessageAndToolCallIndex)
```

[Разбор связанной реализации](symbols-0205.md#sym-204099)

<a id="sym-204114"></a>

## UE::AIAssistant::MakeAgentToolCallMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 26 · prototype

```
FMessage UE::AIAssistant::MakeAgentToolCallMessage(int Index,const TArray<FToolCallContent> & ToolCalls)
```

[Разбор связанной реализации](symbols-0205.md#sym-204100)

<a id="sym-204115"></a>

## UE::AIAssistant::MakeUserTextMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 28 · prototype

```
FMessage UE::AIAssistant::MakeUserTextMessage(int Index,const FString & Text)
```

[Разбор связанной реализации](symbols-0205.md#sym-204101)

<a id="sym-204116"></a>

## UE::AIAssistant::MakeToolResponseContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 30 · prototype

```
FToolResponseContent UE::AIAssistant::MakeToolResponseContent(FString ToolCallId,FString Name,FString ResponseRawJson,TOptional<bool> Success,TOptional<FString> ErrorMessage)
```

[Разбор связанной реализации](symbols-0205.md#sym-204102)

<a id="sym-204117"></a>

## UE::AIAssistant::MakeUserToolResponseMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 37 · prototype

```
FMessage UE::AIAssistant::MakeUserToolResponseMessage(int Index,const TArray<FToolResponseContent> & ToolResponses)
```

[Разбор связанной реализации](symbols-0205.md#sym-204103)

<a id="sym-204118"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 43 · prototype

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId)
```

[Разбор связанной реализации](symbols-0205.md#sym-204104)

Комментарий исходника

```
Build the JSON payload sent by the frontend for a conversation update event.
The enum overload is preferred for known update types; the string overload
is for tests that deliberately send an unrecognized type string.
```

<a id="sym-204119"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 44 · prototype

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId,EConversationUpdateType UpdateType)
```

[Разбор связанной реализации](symbols-0205.md#sym-204105)

<a id="sym-204120"></a>

## UE::AIAssistant::MakeConversationUpdateEventJson

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantMessageUtils.h, строка 48 · prototype

```
FString UE::AIAssistant::MakeConversationUpdateEventJson(const TCHAR * ConversationId,const TCHAR * UpdateTypeString)
```

[Разбор связанной реализации](symbols-0205.md#sym-204106)

<a id="sym-204121"></a>

## FAIAssistantWebApplicationRunSequentialSuccess::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantRunSequentialTest.cpp, строка 19 · function

```
bool FAIAssistantWebApplicationRunSequentialSuccess::RunTest(const FString & UnusedParameters)
```

AST · строки 19–47

```
22 Объявляет — TArray<int32> TestInputs = { 1, 2, 3, 4, 5 };
23 Объявляет — TArray<int32> ProcessedValues;
24 Объявляет — auto Result = RunSequential( TestInputs, [&ProcessedValues](int32 Value) -> TFuture<void> { ProcessedValues.Add(Value); return MakeFulfilledPromise<void>().GetFuture(); });
32 Вызывает Result.Get()
33 Если (!TestEqual(TEXT("All inputs should be processed"), ProcessedValues.Num(), TestInputs.Num()))
35   Возвращает false
39 Цикл — for (int32 i = 0; i < TestInputs.Num(); ++i)
41   Вызывает TestEqual( FString::Printf(TEXT("Input %d should be processed in order"), i), ProcessedValues[i], TestInputs[i])
46 Возвращает true
```

<a id="sym-204122"></a>

## FAIAssistantWebApplicationRunSequentialSuccess::RunTest::__anonfa5dd1ea0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantRunSequentialTest.cpp, строка 27 · function

```
TFuture<void> FAIAssistantWebApplicationRunSequentialSuccess::RunTest::__anonfa5dd1ea0102(int32 Value)
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [&ProcessedValues]
28 Вызывает ProcessedValues.Add(Value)
29 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-204123"></a>

## FAIAssistantWebApplicationRunSequentialFailure::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantRunSequentialTest.cpp, строка 53 · function

```
bool FAIAssistantWebApplicationRunSequentialFailure::RunTest(const FString & UnusedParameters)
```

AST · строки 53–95

```
58 Объявляет — TArray<int32> TestInputs = { 1, 2, 3, 4, 5 };
59 Объявляет — TArray<int32> SucceededValues;
60 Объявляет — TArray<int32> FailedValues;
61 Объявляет — auto Result = RunSequential( TestInputs, [&SucceededValues, &FailedValues](int32 Value) -> TFuture<void> { if (Value == 3) { FailedValues.Add(Value); return MakeFulfilledPromise<void>().GetFuture(); } SucceededValues.Add(Value); return MakeFulfilledPromise<void>().GetFuture(); });
74 Вызывает Result.Get()
77 Если (!TestEqual( TEXT("All successful values should be processed"), SucceededValues.Num(), 4))
81   Возвращает false
83 Вызывает TestEqual(TEXT("Value 1 should succeed"), SucceededValues[0], 1)
84 Вызывает TestEqual(TEXT("Value 2 should succeed"), SucceededValues[1], 2)
85 Вызывает TestEqual(TEXT("Value 4 should succeed"), SucceededValues[2], 4)
86 Вызывает TestEqual(TEXT("Value 5 should succeed"), SucceededValues[3], 5)
88 Если (!TestEqual(TEXT("Only one value should fail"), FailedValues.Num(), 1))
90   Возвращает false
92 Вызывает TestEqual(TEXT("Value 3 should fail"), FailedValues[0], 3)
94 Возвращает true
```

<a id="sym-204124"></a>

## FAIAssistantWebApplicationRunSequentialFailure::RunTest::__anonfa5dd1ea0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantRunSequentialTest.cpp, строка 64 · function

```
TFuture<void> FAIAssistantWebApplicationRunSequentialFailure::RunTest::__anonfa5dd1ea0202(int32 Value)
```

Лямбда AST · строки 64–72

```
63 Захват лямбды — [&SucceededValues, &FailedValues]
65 Если (Value == 3)
67   Вызывает FailedValues.Add(Value)
68   Возвращает MakeFulfilledPromise<void>().GetFuture()
70 Вызывает SucceededValues.Add(Value)
71 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-204125"></a>

## FToolCallProcessorSpyWebApplication::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 27 · function

```
void FToolCallProcessorSpyWebApplication::AddUserMessageToConversation(FAddMessageToConversationOptions && Options)
```

AST · строки 27–31

```
30 Вызывает AddMessageCalls.Add(MoveTemp(Options))
```

<a id="sym-204126"></a>

## FToolCallProcessorSpyWebApplication::ProcessToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 33 · function

```
TFuture<TValueOrError<void,FString>> FToolCallProcessorSpyWebApplication::ProcessToolCallContent(const FToolCallContent & ToolCall,const FString & ConversationId)
```

AST · строки 33–43

```
36 Вызывает ProcessedToolCalls.Add(ToolCall)
37 Объявляет — TSharedPtr<TPromise<TValueOrError<void, FString>>> ResultPromise;
38 Если (FakeResults.Dequeue(ResultPromise))
40   Возвращает ResultPromise->GetFuture()
42 Возвращает MakeFulfilledPromise<TValueOrError<void, FString>>(MakeValue()).GetFuture()
```

<a id="sym-204127"></a>

## CreateSpy

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 50 · function

```
TSharedPtr<FToolCallProcessorSpyWebApplication> CreateSpy()
```

AST · строки 50–54

```
52 Объявляет — auto Factory = []() -> TSharedPtr<FWebApi> { return nullptr; };
53 Возвращает MakeShared<FToolCallProcessorSpyWebApplication>(MoveTemp(Factory))
```

<a id="sym-204128"></a>

## CreateSpy::__anond78369af0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 52 · function

```
TSharedPtr<FWebApi> CreateSpy::__anond78369af0102()
```

Лямбда AST · строки 52–52

```
52 Захват лямбды — []
52 Возвращает nullptr
```

<a id="sym-204129"></a>

## EnqueueSuccess

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 56 · function

```
void EnqueueSuccess(TSharedPtr<FToolCallProcessorSpyWebApplication> & Spy)
```

AST · строки 56–61

```
58 Вызывает Spy->FakeResults.Enqueue( MakeShared<TPromise<TValueOrError<void, FString>>>( MakeFulfilledPromise<TValueOrError<void, FString>>(MakeValue())))
```

<a id="sym-204130"></a>

## EnqueuePending

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 63 · function

```
TSharedPtr<TPromise<TValueOrError<void,FString>>> EnqueuePending(TSharedPtr<FToolCallProcessorSpyWebApplication> & Spy)
```

AST · строки 63–69

```
66 Объявляет — auto Promise = MakeShared<TPromise<TValueOrError<void, FString>>>();
67 Вызывает Spy->FakeResults.Enqueue(Promise)
68 Возвращает Promise
```

<a id="sym-204131"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 79 · function

```
FAIAssistantSequentialToolCallProcessorTest,"AI.Assistant.SequentialToolCallProcessor",AIAssistantTest::Flags END_DEFINE_SPEC(FAIAssistantSequentialToolCallProcessorTest)
```

Границы Ctags · строки 79–346

```
83 Вызывает Describe(TEXT("when all tool calls succeed"), [this] { It(TEXT("should process every tool call in order"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); EnqueueSuccess(Spy); Spy->ProcessMessage(Message, TEXT("conv")); if (!TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 3)) { return; } (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondTool"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); (void)TestEqual(TEXT("ThirdTool"), Spy->ProcessedToolCalls[2].Name, TEXT("ToolC")); (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0); }); })
118 Вызывает Describe(TEXT("when a tool call fails"), [this] { It(TEXT("should abort remaining tool calls after the failure"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A succeeds, B fails. EnqueueSuccess(Spy); auto FailPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); FailPromise->SetValue(MakeError(TEXT("ToolB exploded"))); // Only A and B should have been processed. C should be aborted. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); // C should receive an abort response message. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1)) { return; } FString CToolCallId = MakeToolCallId(1, 3); auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); }); It(TEXT("should abort all tool calls after the first failure"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A fails immediately. auto FailPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); FailPromise->SetValue(MakeError(TEXT("ToolA exploded"))); // Only A should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 1); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); // B and C should both receive abort responses. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 2)) { return; } FAddMessageToConversationOptions ExpectedAbortB = CreateToolResponseMessage( B.Name, MakeToolCallId(1, 2), MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("BAbortContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbortB.ToJson(true)); FAddMessageToConversationOptions ExpectedAbortC = CreateToolResponseMessage( C.Name, MakeToolCallId(1, 3), MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("CAbortContent"), Spy->AddMessageCalls[1].ToJson(true), ExpectedAbortC.ToJson(true)); }); })
205 Вызывает Describe(TEXT("when the WebApplication is destroyed"), [this] { It(TEXT("should complete gracefully without processing remaining calls"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FMessage Message = MakeAgentToolCallMessage(1, { A, B }); // Leave A's promise unfulfilled so we can destroy the spy first. auto PendingPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); // Destroy the WebApplication before fulfilling the promise. Spy.Reset(); // Fulfilling after destruction should not crash. PendingPromise->SetValue(MakeValue()); // If we reach here without crashing, the test passes. (void)TestTrue(TEXT("CompletedWithoutCrash"), true); }); })
232 Вызывает Describe(TEXT("when user stops generation"), [this] { It(TEXT("should abort all tool calls with user cancellation message"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); EnqueueSuccess(Spy); // Cancel the conversation before processing. FConversationId StopConversationId; StopConversationId.Id = TEXT("conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); Spy->ProcessMessage(Message, TEXT("conv")); // No tool calls should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 0); // All three should receive user cancellation abort responses. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 3)) { return; } FString AToolCallId = MakeToolCallId(1, 1); auto ExpectedAbort = CreateToolResponseMessage( A.Name, AToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); }); It(TEXT("should abort subsequent tool calls after mid-flight cancellation"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent(TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent(TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent(TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A succeeds immediately, B is pending. EnqueueSuccess(Spy); auto PendingPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); // Cancel the conversation while B is pending. FConversationId StopConversationId; StopConversationId.Id = TEXT("conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); // Complete B successfully. PendingPromise->SetValue(MakeValue()); // A and B should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual( TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); // C should receive user cancellation abort response. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1)) { return; } FString CToolCallId = MakeToolCallId(1, 3); auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); }); It(TEXT("should not affect tool calls for a different conversation"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FMessage Message = MakeAgentToolCallMessage(1, { A, B }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); // Cancel a different conversation. FConversationId StopConversationId; StopConversationId.Id = TEXT("other-conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); Spy->ProcessMessage(Message, TEXT("conv")); // Both tool calls for "conv" should have been processed normally. (void)TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondTool"),Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0); }); })
```

<a id="sym-204132"></a>

## END_DEFINE_SPEC::__anond78369af0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 84 · function

```
END_DEFINE_SPEC::__anond78369af0202
```

Лямбда AST · строки 84–116

```
83 Захват лямбды — [this]
85 Вызывает It(TEXT("should process every tool call in order"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); EnqueueSuccess(Spy); Spy->ProcessMessage(Message, TEXT("conv")); if (!TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 3)) { return; } (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondTool"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); (void)TestEqual(TEXT("ThirdTool"), Spy->ProcessedToolCalls[2].Name, TEXT("ToolC")); (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0); })
```

<a id="sym-204133"></a>

## END_DEFINE_SPEC::__anond78369af0202::__anond78369af0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anond78369af0202::__anond78369af0302
```

Лямбда AST · строки 86–115

```
85 Захват лямбды — [this]
87 Объявляет — auto Spy = CreateSpy();
88 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
90 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
92 Объявляет — FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3));
94 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B, C });
96 Вызывает EnqueueSuccess(Spy)
97 Вызывает EnqueueSuccess(Spy)
98 Вызывает EnqueueSuccess(Spy)
100 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
102 Если (!TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 3))
105   Завершает вызов без значения
107 Операция — (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA"))
109 Операция — (void)TestEqual(TEXT("SecondTool"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB"))
111 Операция — (void)TestEqual(TEXT("ThirdTool"), Spy->ProcessedToolCalls[2].Name, TEXT("ToolC"))
113 Операция — (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0)
```

<a id="sym-204134"></a>

## END_DEFINE_SPEC::__anond78369af0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anond78369af0402
```

Лямбда AST · строки 119–203

```
118 Захват лямбды — [this]
120 Вызывает It(TEXT("should abort remaining tool calls after the failure"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A succeeds, B fails. EnqueueSuccess(Spy); auto FailPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); FailPromise->SetValue(MakeError(TEXT("ToolB exploded"))); // Only A and B should have been processed. C should be aborted. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); // C should receive an abort response message. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1)) { return; } FString CToolCallId = MakeToolCallId(1, 3); auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); })
161 Вызывает It(TEXT("should abort all tool calls after the first failure"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A fails immediately. auto FailPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); FailPromise->SetValue(MakeError(TEXT("ToolA exploded"))); // Only A should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 1); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); // B and C should both receive abort responses. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 2)) { return; } FAddMessageToConversationOptions ExpectedAbortB = CreateToolResponseMessage( B.Name, MakeToolCallId(1, 2), MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("BAbortContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbortB.ToJson(true)); FAddMessageToConversationOptions ExpectedAbortC = CreateToolResponseMessage( C.Name, MakeToolCallId(1, 3), MakeError(FString(TEXT("Tool call aborted due to previous failure")))); (void)TestEqual(TEXT("CAbortContent"), Spy->AddMessageCalls[1].ToJson(true), ExpectedAbortC.ToJson(true)); })
```

<a id="sym-204135"></a>

## END_DEFINE_SPEC::__anond78369af0402::__anond78369af0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anond78369af0402::__anond78369af0502
```

Лямбда AST · строки 121–159

```
120 Захват лямбды — [this]
122 Объявляет — auto Spy = CreateSpy();
123 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
125 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
127 Объявляет — FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3));
129 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B, C });
132 Вызывает EnqueueSuccess(Spy)
133 Объявляет — auto FailPromise = EnqueuePending(Spy);
135 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
136 Вызывает FailPromise->SetValue(MakeError(TEXT("ToolB exploded")))
139 Операция — (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2)
141 Операция — (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA"))
143 Операция — (void)TestEqual(TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB"))
147 Если (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1))
150   Завершает вызов без значения
152 Объявляет — FString CToolCallId = MakeToolCallId(1, 3);
153 Объявляет — auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted due to previous failure"))));
156 Операция — (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true))
```

<a id="sym-204136"></a>

## END_DEFINE_SPEC::__anond78369af0402::__anond78369af0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anond78369af0402::__anond78369af0602
```

Лямбда AST · строки 162–202

```
161 Захват лямбды — [this]
163 Объявляет — auto Spy = CreateSpy();
164 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
166 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
168 Объявляет — FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3));
170 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B, C });
173 Объявляет — auto FailPromise = EnqueuePending(Spy);
175 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
176 Вызывает FailPromise->SetValue(MakeError(TEXT("ToolA exploded")))
179 Операция — (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 1)
181 Операция — (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA"))
185 Если (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 2))
188   Завершает вызов без значения
190 Объявляет — FAddMessageToConversationOptions ExpectedAbortB = CreateToolResponseMessage( B.Name, MakeToolCallId(1, 2), MakeError(FString(TEXT("Tool call aborted due to previous failure"))));
193 Операция — (void)TestEqual(TEXT("BAbortContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbortB.ToJson(true))
196 Объявляет — FAddMessageToConversationOptions ExpectedAbortC = CreateToolResponseMessage( C.Name, MakeToolCallId(1, 3), MakeError(FString(TEXT("Tool call aborted due to previous failure"))));
199 Операция — (void)TestEqual(TEXT("CAbortContent"), Spy->AddMessageCalls[1].ToJson(true), ExpectedAbortC.ToJson(true))
```

<a id="sym-204137"></a>

## END_DEFINE_SPEC::__anond78369af0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 206 · function

```
END_DEFINE_SPEC::__anond78369af0702
```

Лямбда AST · строки 206–230

```
205 Захват лямбды — [this]
207 Вызывает It(TEXT("should complete gracefully without processing remaining calls"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FMessage Message = MakeAgentToolCallMessage(1, { A, B }); // Leave A's promise unfulfilled so we can destroy the spy first. auto PendingPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); // Destroy the WebApplication before fulfilling the promise. Spy.Reset(); // Fulfilling after destruction should not crash. PendingPromise->SetValue(MakeValue()); // If we reach here without crashing, the test passes. (void)TestTrue(TEXT("CompletedWithoutCrash"), true); })
```

<a id="sym-204138"></a>

## END_DEFINE_SPEC::__anond78369af0702::__anond78369af0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anond78369af0702::__anond78369af0802
```

Лямбда AST · строки 208–229

```
207 Захват лямбды — [this]
209 Объявляет — auto Spy = CreateSpy();
210 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
212 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
214 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B });
217 Объявляет — auto PendingPromise = EnqueuePending(Spy);
219 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
222 Вызывает Spy.Reset()
225 Вызывает PendingPromise->SetValue(MakeValue())
228 Операция — (void)TestTrue(TEXT("CompletedWithoutCrash"), true)
```

<a id="sym-204139"></a>

## END_DEFINE_SPEC::__anond78369af0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 233 · function

```
END_DEFINE_SPEC::__anond78369af0902
```

Лямбда AST · строки 233–345

```
232 Захват лямбды — [this]
234 Вызывает It(TEXT("should abort all tool calls with user cancellation message"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); EnqueueSuccess(Spy); // Cancel the conversation before processing. FConversationId StopConversationId; StopConversationId.Id = TEXT("conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); Spy->ProcessMessage(Message, TEXT("conv")); // No tool calls should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 0); // All three should receive user cancellation abort responses. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 3)) { return; } FString AToolCallId = MakeToolCallId(1, 1); auto ExpectedAbort = CreateToolResponseMessage( A.Name, AToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); })
276 Вызывает It(TEXT("should abort subsequent tool calls after mid-flight cancellation"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent(TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent(TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FToolCallContent C = MakeToolCallContent(TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3)); FMessage Message = MakeAgentToolCallMessage(1, { A, B, C }); // A succeeds immediately, B is pending. EnqueueSuccess(Spy); auto PendingPromise = EnqueuePending(Spy); Spy->ProcessMessage(Message, TEXT("conv")); // Cancel the conversation while B is pending. FConversationId StopConversationId; StopConversationId.Id = TEXT("conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); // Complete B successfully. PendingPromise->SetValue(MakeValue()); // A and B should have been processed. (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual( TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); // C should receive user cancellation abort response. if (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1)) { return; } FString CToolCallId = MakeToolCallId(1, 3); auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation")))); (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true)); })
319 Вызывает It(TEXT("should not affect tool calls for a different conversation"), [this] { auto Spy = CreateSpy(); FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1)); FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2)); FMessage Message = MakeAgentToolCallMessage(1, { A, B }); EnqueueSuccess(Spy); EnqueueSuccess(Spy); // Cancel a different conversation. FConversationId StopConversationId; StopConversationId.Id = TEXT("other-conv"); StopConversationId.Type = TEXT("ConversationId"); Spy->OnStopGenerating(StopConversationId); Spy->ProcessMessage(Message, TEXT("conv")); // Both tool calls for "conv" should have been processed normally. (void)TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 2); (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA")); (void)TestEqual(TEXT("SecondTool"),Spy->ProcessedToolCalls[1].Name, TEXT("ToolB")); (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0); })
```

<a id="sym-204140"></a>

## END_DEFINE_SPEC::__anond78369af0902::__anond78369af0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 235 · function

```
END_DEFINE_SPEC::__anond78369af0902::__anond78369af0a02
```

Лямбда AST · строки 235–274

```
234 Захват лямбды — [this]
236 Объявляет — auto Spy = CreateSpy();
237 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
239 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
241 Объявляет — FToolCallContent C = MakeToolCallContent( TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3));
243 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B, C });
245 Вызывает EnqueueSuccess(Spy)
246 Вызывает EnqueueSuccess(Spy)
247 Вызывает EnqueueSuccess(Spy)
250 Объявляет — FConversationId StopConversationId;
251 Записывает в StopConversationId.Id значение TEXT("conv")
252 Записывает в StopConversationId.Type значение TEXT("ConversationId")
253 Вызывает Spy->OnStopGenerating(StopConversationId)
255 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
258 Операция — (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 0)
262 Если (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 3))
265   Завершает вызов без значения
267 Объявляет — FString AToolCallId = MakeToolCallId(1, 1);
268 Объявляет — auto ExpectedAbort = CreateToolResponseMessage( A.Name, AToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation"))));
271 Операция — (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true))
```

<a id="sym-204141"></a>

## END_DEFINE_SPEC::__anond78369af0902::__anond78369af0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anond78369af0902::__anond78369af0b02
```

Лямбда AST · строки 277–317

```
276 Захват лямбды — [this]
278 Объявляет — auto Spy = CreateSpy();
279 Объявляет — FToolCallContent A = MakeToolCallContent(TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
280 Объявляет — FToolCallContent B = MakeToolCallContent(TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
281 Объявляет — FToolCallContent C = MakeToolCallContent(TEXT("ToolC"), TEXT("{}"), MakeTuple(1, 3));
282 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B, C });
285 Вызывает EnqueueSuccess(Spy)
286 Объявляет — auto PendingPromise = EnqueuePending(Spy);
288 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
291 Объявляет — FConversationId StopConversationId;
292 Записывает в StopConversationId.Id значение TEXT("conv")
293 Записывает в StopConversationId.Type значение TEXT("ConversationId")
294 Вызывает Spy->OnStopGenerating(StopConversationId)
297 Вызывает PendingPromise->SetValue(MakeValue())
300 Операция — (void)TestEqual(TEXT("ProcessedCount"), Spy->ProcessedToolCalls.Num(), 2)
301 Операция — (void)TestEqual(TEXT("FirstProcessed"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA"))
302 Операция — (void)TestEqual( TEXT("SecondProcessed"), Spy->ProcessedToolCalls[1].Name, TEXT("ToolB"))
306 Если (!TestEqual(TEXT("AbortMessageCount"), Spy->AddMessageCalls.Num(), 1))
308   Завершает вызов без значения
310 Объявляет — FString CToolCallId = MakeToolCallId(1, 3);
311 Объявляет — auto ExpectedAbort = CreateToolResponseMessage( C.Name, CToolCallId, MakeError(FString(TEXT("Tool call aborted: user stopped generation"))));
314 Операция — (void)TestEqual(TEXT("AbortResponseContent"), Spy->AddMessageCalls[0].ToJson(true), ExpectedAbort.ToJson(true))
```

<a id="sym-204142"></a>

## END_DEFINE_SPEC::__anond78369af0902::__anond78369af0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSequentialToolCallProcessorTest.cpp, строка 320 · function

```
END_DEFINE_SPEC::__anond78369af0902::__anond78369af0c02
```

Лямбда AST · строки 320–344

```
319 Захват лямбды — [this]
321 Объявляет — auto Spy = CreateSpy();
322 Объявляет — FToolCallContent A = MakeToolCallContent( TEXT("ToolA"), TEXT("{}"), MakeTuple(1, 1));
324 Объявляет — FToolCallContent B = MakeToolCallContent( TEXT("ToolB"), TEXT("{}"), MakeTuple(1, 2));
326 Объявляет — FMessage Message = MakeAgentToolCallMessage(1, { A, B });
328 Вызывает EnqueueSuccess(Spy)
329 Вызывает EnqueueSuccess(Spy)
332 Объявляет — FConversationId StopConversationId;
333 Записывает в StopConversationId.Id значение TEXT("other-conv")
334 Записывает в StopConversationId.Type значение TEXT("ConversationId")
335 Вызывает Spy->OnStopGenerating(StopConversationId)
337 Вызывает Spy->ProcessMessage(Message, TEXT("conv"))
340 Операция — (void)TestEqual(TEXT("AllProcessed"), Spy->ProcessedToolCalls.Num(), 2)
341 Операция — (void)TestEqual(TEXT("FirstTool"), Spy->ProcessedToolCalls[0].Name, TEXT("ToolA"))
342 Операция — (void)TestEqual(TEXT("SecondTool"),Spy->ProcessedToolCalls[1].Name, TEXT("ToolB"))
343 Операция — (void)TestEqual(TEXT("NoAbortMessages"), Spy->AddMessageCalls.Num(), 0)
```

<a id="sym-204143"></a>

## SlateQuerierTestWidget::Construct

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTest.cpp, строка 17 · function

```
void SlateQuerierTestWidget::Construct(const FArguments & InArgs)
```

AST · строки 17–61

```
20 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(OuterHBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(InnerHBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(TextBlock, STextBlock) .Text(FText::FromString(TEXT("Hello, Slate!"))) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CheckBoxButton, SCheckBox) .Type(ESlateCheckBoxType::ToggleButton) [ SNew(STextBlock) .Text(FText::FromString(TEXT("CheckBox Name"))) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SimpleButton, SButton) .Text(FText::FromString(TEXT("Button Name"))) ] ] ] ]
```

<a id="sym-204144"></a>

## FAIAssistantSlateQuerierTestCreateWidgetPath::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTest.cpp, строка 70 · function

```
bool FAIAssistantSlateQuerierTestCreateWidgetPath::RunTest(const FString & UnusedParameters)
```

AST · строки 70–78

```
72 Объявляет — FSlateTestHarness TestHarness(SNew(SlateQuerierTestWidget));
74 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget)
75 Вызывает TestTrue(TEXT("WidgetPath is valid"), TestHarness.WidgetPath.IsValid())
77 Возвращает true
```

<a id="sym-204145"></a>

## FAIAssistantSlateQuerierTestItemIsButton::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTest.cpp, строка 85 · function

```
bool FAIAssistantSlateQuerierTestItemIsButton::RunTest(const FString & UnusedParameters)
```

AST · строки 85–97

```
87 Объявляет — FSlateTestHarness TestHarness(SNew(SlateQuerierTestWidget));
89 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->SimpleButton)
90 Вызывает TestTrue(TEXT("Identify SimpleButton"), TestHarness.SlateQuerier->TestItemIsButton())
91 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->CheckBoxButton)
92 Вызывает TestTrue(TEXT("Identify CheckBox"), TestHarness.SlateQuerier->TestItemIsButton())
93 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->TextBlock)
94 Вызывает TestFalse(TEXT("Text is not Button"), TestHarness.SlateQuerier->TestItemIsButton())
96 Возвращает true
```

<a id="sym-204146"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::FSlateTestHarness

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.cpp, строка 16 · function

```
UE::AIAssistant::SlateQuerier::FSlateTestHarness::FSlateTestHarness(TSharedRef<STestWidget> InWidget)
```

Границы Ctags · строки 16–26

```
18 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(FText::FromString(TEXT("Test Slate Window"))) .ClientSize(FVector2D(400, 200));
22 Вызывает FSlateApplication::Get().AddWindow(Window)
23 Вызывает Window->SetContent(InWidget)
24 Записывает в TestWidget значение InWidget.ToSharedPtr()
25 Записывает в ThisWindow значение Window.ToSharedPtr()
```

<a id="sym-204147"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::~FSlateTestHarness

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.cpp, строка 28 · function

```
UE::AIAssistant::SlateQuerier::FSlateTestHarness::~FSlateTestHarness()
```

Границы Ctags · строки 28–34

```
30 Если (ThisWindow)
32   Вызывает FSlateApplication::Get().RequestDestroyWindow(ThisWindow.ToSharedRef())
```

<a id="sym-204148"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::GenerateWidgetPathTo

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.cpp, строка 36 · function

```
void UE::AIAssistant::SlateQuerier::FSlateTestHarness::GenerateWidgetPathTo(const TSharedPtr<SWidget> InWidget)
```

Границы Ctags · строки 36–41

```
38 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(InWidget.ToSharedRef(), WidgetPath)
39 Объявляет — FTestSlateQuerier* Querier = new FTestSlateQuerier(WidgetPath);
40 Записывает в SlateQuerier значение TSharedPtr<FTestSlateQuerier>(Querier)
```

<a id="sym-204149"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::LogWidgetPath

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.cpp, строка 43 · function

```
void UE::AIAssistant::SlateQuerier::FSlateTestHarness::LogWidgetPath()
```

Границы Ctags · строки 43–53

```
45 Цикл — for (int32 WidgetIndex = 0; WidgetIndex < WidgetPath.Widgets.Num(); WidgetIndex++)
47   Объявляет — const FArrangedWidget* ArrangedWidget = &WidgetPath.Widgets[WidgetIndex];
48   Объявляет — TSharedPtr<SWidget> ThisWidget = ArrangedWidget->Widget.ToSharedPtr();
49   Объявляет — FName WidgetTypeName = ThisWidget->GetType();
50   Вызывает UE_LOGF(LogAIAssistant, Display, "Widget %d: %ls: %p", WidgetIndex, *(WidgetTypeName.ToString()), ThisWidget.Get())
```

<a id="sym-204150"></a>

## UE::AIAssistant::SlateQuerier::STestWidget::Construct

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.cpp, строка 55 · function

```
void UE::AIAssistant::SlateQuerier::STestWidget::Construct(const FArguments & InArgs)
```

Границы Ctags · строки 55–98

```
57 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(OuterHBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(InnerHBox, SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(TextBlock, STextBlock) .Text(FText::FromString(TEXT("Hello, Slate!"))) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(CheckBoxButton, SCheckBox) .Type(ESlateCheckBoxType::ToggleButton) [ SNew(STextBlock) .Text(FText::FromString(TEXT("CheckBox Name"))) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(SimpleButton, SButton) .Text(FText::FromString(TEXT("Button Name"))) ] ] ] ]
```

<a id="sym-204151"></a>

## UE::AIAssistant::SlateQuerier::STestWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 23 · function

```
UE::AIAssistant::SlateQuerier::STestWidget::SLATE_BEGIN_ARGS(STestWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-204152"></a>

## UE::AIAssistant::SlateQuerier::STestWidget::SLATE_END_ARGS

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 24 · prototype

```
UE::AIAssistant::SlateQuerier::STestWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-204153"></a>

## UE::AIAssistant::SlateQuerier::FTestSlateQuerier::TestItemIsButton

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 39 · function

```
bool UE::AIAssistant::SlateQuerier::FTestSlateQuerier::TestItemIsButton()
```

Возвращает результат ItemIsButton без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ItemIsButton()
```

<a id="sym-204154"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::FSlateTestHarness

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 49 · prototype

```
UE::AIAssistant::SlateQuerier::FSlateTestHarness::FSlateTestHarness(TSharedRef<STestWidget> InWidget)
```

[Разбор связанной реализации](symbols-0205.md#sym-204146)

<a id="sym-204155"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::~FSlateTestHarness

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 50 · prototype

```
UE::AIAssistant::SlateQuerier::FSlateTestHarness::~FSlateTestHarness()
```

[Разбор связанной реализации](symbols-0205.md#sym-204147)

<a id="sym-204156"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::GenerateWidgetPathTo

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 51 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateTestHarness::GenerateWidgetPathTo(const TSharedPtr<SWidget> InWidget)
```

[Разбор связанной реализации](symbols-0205.md#sym-204148)

<a id="sym-204157"></a>

## UE::AIAssistant::SlateQuerier::FSlateTestHarness::LogWidgetPath

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierTestHarness.h, строка 52 · prototype

```
void UE::AIAssistant::SlateQuerier::FSlateTestHarness::LogWidgetPath()
```

[Разбор связанной реализации](symbols-0205.md#sym-204149)

<a id="sym-204158"></a>

## FAIAssistantSlateQuerierTestFindChildText::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTest.cpp, строка 18 · function

```
bool FAIAssistantSlateQuerierTestFindChildText::RunTest(const FString & UnusedParameters)
```

AST · строки 18–27

```
20 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
22 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget)
23 Объявляет — FText FoundText = Utility::FindChildWidgetWithText(TestHarness.TestWidget);
24 Вызывает TestFalse(TEXT("Find non-empty child text in widget"), FoundText.IsEmpty())
26 Возвращает true
```

<a id="sym-204159"></a>

## FAIAssistantSlateQuerierTestItemIsText::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTest.cpp, строка 34 · function

```
bool FAIAssistantSlateQuerierTestItemIsText::RunTest(const FString & UnusedParameters)
```

AST · строки 34–43

```
36 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
38 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->TextBlock)
39 Объявляет — FText FoundText = Utility::FindTextUnderCursor(TestHarness.WidgetPath);
40 Вызывает TestFalse(TEXT("Identify text block under cursor"), FoundText.IsEmpty())
42 Возвращает true
```

<a id="sym-204160"></a>

## FAIAssistantSlateQuerierTestFindChildWidget::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTypeSearchTest.cpp, строка 22 · function

```
bool FAIAssistantSlateQuerierTestFindChildWidget::RunTest(const FString & UnusedParameters)
```

AST · строки 22–35

```
24 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
26 Объявляет — TSharedPtr<SWidget> ChildWidget = Utility::FindChildWidgetOfType( TestHarness.TestWidget->SimpleButton, "STextBlock");
28 Вызывает TestTrue(TEXT("Button's child text widget found"), ChildWidget.IsValid())
29 Вызывает TestTrue(TEXT("Button's child text is text"), ChildWidget->GetType() == "STextBlock")
31 Записывает в ChildWidget значение Utility::FindChildWidgetOfType(TestHarness.TestWidget->TextBlock, "SButton")
32 Вызывает TestFalse(TEXT("Text does not have child Button widget"), ChildWidget.IsValid())
34 Возвращает true
```

<a id="sym-204161"></a>

## FAIAssistantSlateQuerierTestFindChildWidgets::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTypeSearchTest.cpp, строка 42 · function

```
bool FAIAssistantSlateQuerierTestFindChildWidgets::RunTest(const FString & UnusedParameters)
```

AST · строки 42–60

```
44 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
46 Объявляет — TArray<TSharedRef<SWidget>> FoundWidgets;
48 Вызывает Utility::FindChildWidgetsOfType(FoundWidgets, TestHarness.TestWidget, "STextBlock")
49 Вызывает TestTrue(TEXT("Find multiple text widgets"), FoundWidgets.Num() > 1)
51 Вызывает FoundWidgets.Empty()
52 Вызывает Utility::FindChildWidgetsOfType(FoundWidgets, TestHarness.TestWidget, "SCheckBox")
53 Вызывает TestTrue(TEXT("Find single checkbox widget"), FoundWidgets.Num() == 1)
55 Вызывает FoundWidgets.Empty()
56 Вызывает Utility::FindChildWidgetsOfType(FoundWidgets, TestHarness.TestWidget, "SNonExistent")
57 Вызывает TestTrue(TEXT("Find zero nonexistent widget"), FoundWidgets.Num() == 0)
59 Возвращает true
```

<a id="sym-204162"></a>

## FAIAssistantSlateQuerierTestFindClosestWidget::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTypeSearchTest.cpp, строка 67 · function

```
bool FAIAssistantSlateQuerierTestFindClosestWidget::RunTest(const FString & UnusedParameters)
```

AST · строки 67–81

```
69 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
71 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->CheckBoxButton)
73 Объявляет — TSharedPtr<SWidget> FoundWidget = Utility::FindClosestWidgetPtrOfType( TestHarness.WidgetPath, "SHorizontalBox");
75 Вызывает TestTrue(TEXT("Closest widget test finds inner widget"), FoundWidget == TestHarness.TestWidget->InnerHBox)
77 Вызывает TestFalse(TEXT("Closest widget test does not find outer widget"), FoundWidget == TestHarness.TestWidget->OuterHBox)
80 Возвращает true
```

<a id="sym-204163"></a>

## FAIAssistantSlateQuerierTestFindFirstWidget::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantSlateQuerierUtilsTypeSearchTest.cpp, строка 88 · function

```
bool FAIAssistantSlateQuerierTestFindFirstWidget::RunTest(const FString & UnusedParameters)
```

AST · строки 88–102

```
90 Объявляет — FSlateTestHarness TestHarness(SNew(STestWidget));
92 Вызывает TestHarness.GenerateWidgetPathTo(TestHarness.TestWidget->CheckBoxButton)
94 Объявляет — TSharedPtr<SWidget> FoundWidget = Utility::FindFirstWidgetPtrOfType( TestHarness.WidgetPath, "SHorizontalBox");
96 Вызывает TestTrue(TEXT("First widget test finds outer widget"), FoundWidget == TestHarness.TestWidget->OuterHBox)
98 Вызывает TestFalse(TEXT("First widget test does not find inner widget"), FoundWidget == TestHarness.TestWidget->InnerHBox)
101 Возвращает true
```

<a id="sym-204164"></a>

## UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.cpp, строка 14 · function

```
UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory()
```

AST · строки 14–23

```
14 Инициализирует — : // NOTE: This uses a similar path to ContentCommandlets as there doesn't seem to be functionality
		// to get the platform's temporary directory. Directory( FPaths::Combine( FPaths::ProjectSavedDir(), TEXT("Temp"), FGuid::NewGuid().ToString())), FileManager(IFileManager::Get())
22 Вызывает verify(FileManager.MakeDirectory(*Directory, true))
```

<a id="sym-204165"></a>

## UE::AIAssistant::FTemporaryDirectory::~FTemporaryDirectory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.cpp, строка 26 · function

```
UE::AIAssistant::FTemporaryDirectory::~FTemporaryDirectory()
```

Передаёт управление FileManager.DeleteDirectory с аргументами *Directory, /* Exists */ false, /* Tree */ true. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает FileManager.DeleteDirectory(*Directory, /* Exists */ false, /* Tree */ true)
```

<a id="sym-204166"></a>

## UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.h, строка 16 · prototype

```
UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory()
```

[Разбор связанной реализации](symbols-0205.md#sym-204164)

Комментарий исходника

```
Create a temporary directory.
```

<a id="sym-204167"></a>

## UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.h, строка 19 · prototype

```
UE::AIAssistant::FTemporaryDirectory::FTemporaryDirectory(const FTemporaryDirectory &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204168"></a>

## UE::AIAssistant::FTemporaryDirectory::operator =

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.h, строка 20 · prototype

```
FTemporaryDirectory & UE::AIAssistant::FTemporaryDirectory::operator =(const FTemporaryDirectory &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-204169"></a>

## UE::AIAssistant::FTemporaryDirectory::~FTemporaryDirectory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.h, строка 23 · prototype

```
UE::AIAssistant::FTemporaryDirectory::~FTemporaryDirectory()
```

[Разбор связанной реализации](symbols-0205.md#sym-204165)

Комментарий исходника

```
Delete a temporary directory.
```

<a id="sym-204170"></a>

## UE::AIAssistant::FTemporaryDirectory::operator *

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTemporaryDirectory.h, строка 26 · function

```
const FString & UE::AIAssistant::FTemporaryDirectory::operator *() const
```

Границы Ctags · строки 26–26

```
26 Возвращает Directory
```

<a id="sym-204171"></a>

## UAIAssistantTestObject::SetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTestObject.h, строка 17 · function

```
void UAIAssistantTestObject::SetName(const FString & InstanceName)
```

Выполняет присваивание Name из InstanceName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Name значение InstanceName
```

<a id="sym-204172"></a>

## UAIAssistantTestObject::GetName

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTestObject.h, строка 22 · function

```
const FString & UAIAssistantTestObject::GetName() const
```

Границы Ctags · строки 22–25

```
24 Возвращает Name
```

<a id="sym-204173"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 14 · function

```
END_DEFINE_SPEC(FAssistantToolsetSpec)
```

Границы Ctags · строки 14–72

```
18 Вызывает BeforeEach([this]() { const UAIAssistantContextProject* ProjectSettings = GetDefault<UAIAssistantContextProject>(); if (ProjectSettings) { ProjectPrompt = ProjectSettings->Prompt; } const UAIAssistantContextUser* UserSettings = GetDefault<UAIAssistantContextUser>(); if (UserSettings) { UserPrompt = UserSettings->Prompt; } })
32 Вызывает AfterEach([this]() { UAIAssistantContextProject* ProjectSettings = GetMutableDefault<UAIAssistantContextProject>(); if (ProjectSettings) { ProjectSettings->Prompt = ProjectPrompt; } ProjectPrompt.Empty(); UAIAssistantContextUser* UserSettings = GetMutableDefault<UAIAssistantContextUser>(); if (UserSettings) { UserSettings->Prompt = UserPrompt; } UserPrompt.Empty(); })
48 Вызывает It("Returns engine context.", [this]() { FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext(); TestTrue(TEXT("Context"), Context.UnrealContext.Contains(TEXT("100 units is 1 meter"))); })
55 Вызывает It("Returns project context.", [this]() { UAIAssistantContextProject* ProjectSettings = GetMutableDefault<UAIAssistantContextProject>(); ProjectSettings->Prompt = FString(TEXT("Foo bar")); FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext(); TestEqual(TEXT("Context"), Context.ProjectContext, FString(TEXT("Foo bar"))); })
64 Вызывает It("Returns user context.", [this]() { UAIAssistantContextUser* UserSettings = GetMutableDefault<UAIAssistantContextUser>(); UserSettings->Prompt = FString(TEXT("Bish bosh")); FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext(); TestEqual(TEXT("Context"), Context.UserContext, FString(TEXT("Bish bosh"))); })
```

<a id="sym-204174"></a>

## END_DEFINE_SPEC::__anon63cf86240102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 19 · function

```
END_DEFINE_SPEC::__anon63cf86240102()
```

Лямбда AST · строки 19–30

```
18 Захват лямбды — [this]
20 Объявляет — const UAIAssistantContextProject* ProjectSettings = GetDefault<UAIAssistantContextProject>();
21 Если (ProjectSettings)
23   Записывает в ProjectPrompt значение ProjectSettings->Prompt
25 Объявляет — const UAIAssistantContextUser* UserSettings = GetDefault<UAIAssistantContextUser>();
26 Если (UserSettings)
28   Записывает в UserPrompt значение UserSettings->Prompt
```

<a id="sym-204175"></a>

## END_DEFINE_SPEC::__anon63cf86240202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon63cf86240202()
```

Лямбда AST · строки 33–46

```
32 Захват лямбды — [this]
34 Объявляет — UAIAssistantContextProject* ProjectSettings = GetMutableDefault<UAIAssistantContextProject>();
35 Если (ProjectSettings)
37   Записывает в ProjectSettings->Prompt значение ProjectPrompt
39 Вызывает ProjectPrompt.Empty()
40 Объявляет — UAIAssistantContextUser* UserSettings = GetMutableDefault<UAIAssistantContextUser>();
41 Если (UserSettings)
43   Записывает в UserSettings->Prompt значение UserPrompt
45 Вызывает UserPrompt.Empty()
```

<a id="sym-204176"></a>

## END_DEFINE_SPEC::__anon63cf86240302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 49 · function

```
END_DEFINE_SPEC::__anon63cf86240302()
```

Лямбда AST · строки 49–53

```
48 Захват лямбды — [this]
50 Объявляет — FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext();
52 Вызывает TestTrue(TEXT("Context"), Context.UnrealContext.Contains(TEXT("100 units is 1 meter")))
```

<a id="sym-204177"></a>

## END_DEFINE_SPEC::__anon63cf86240402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon63cf86240402()
```

Лямбда AST · строки 56–62

```
55 Захват лямбды — [this]
57 Объявляет — UAIAssistantContextProject* ProjectSettings = GetMutableDefault<UAIAssistantContextProject>();
58 Записывает в ProjectSettings->Prompt значение FString(TEXT("Foo bar"))
60 Объявляет — FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext();
61 Вызывает TestEqual(TEXT("Context"), Context.ProjectContext, FString(TEXT("Foo bar")))
```

<a id="sym-204178"></a>

## END_DEFINE_SPEC::__anon63cf86240502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantToolsetTest.cpp, строка 65 · function

```
END_DEFINE_SPEC::__anon63cf86240502()
```

Лямбда AST · строки 65–71

```
64 Захват лямбды — [this]
66 Объявляет — UAIAssistantContextUser* UserSettings = GetMutableDefault<UAIAssistantContextUser>();
67 Записывает в UserSettings->Prompt значение FString(TEXT("Bish bosh"))
69 Объявляет — FAIAssistantContext Context = UAIAssistantToolset::GetProjectContext();
70 Вызывает TestEqual(TEXT("Context"), Context.UserContext, FString(TEXT("Bish bosh")))
```

<a id="sym-204179"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 22 · function

```
END_DEFINE_SPEC(FAIAssistantTransactionBufferManagerTest)
```

Границы Ctags · строки 22–363

```
26 Если (!GEditor)
28   Вызывает AddInfo(TEXT("Test skipped: No GEditor available."))
29   Завершает вызов без значения
32 Вызывает BeforeEach([this] { TestBufferName = TEXT("TestBuffer"); TestBufferName2 = TEXT("TestBuffer2"); })
38 Вызывает AfterEach([this] { // Clean up any buffers created during tests FTransactionBufferManager::Shutdown(); })
44 Вызывает Describe("GetTransactionBuffer", [this] { It("returns nullptr when buffer doesn't exist", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNull(TEXT("Buffer should be nullptr for non-existent name"), Buffer.Get()); }); It("returns existing buffer after creation", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNotNull(TEXT("Buffer should be returned after creation"), Buffer.Get()); }); It("returns the same buffer for the same name", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get()); }); })
73 Вызывает Describe("GetOrCreateTransactionBuffer", [this] { It("creates a new buffer when one doesn't exist", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestNotNull(TEXT("Buffer should be created"), Buffer.Get()); }); It("returns the same buffer for the same name", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get()); }); It("returns different buffers for different names", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); TestTrue( TEXT("Different buffers should be returned for different names"), Buffer1.Get() != Buffer2.Get()); }); })
105 Вызывает Describe("DestroyTransactionBuffer", [this] { It("returns false when buffer doesn't exist", [this] { const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer( TEXT("NonExistentBuffer")); TestFalse(TEXT("Should return false for non-existent buffer"), bResult); }); It("returns true when buffer is destroyed successfully", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TestTrue(TEXT("Should return true when buffer is destroyed"), bResult); }); It("removes buffer from registry after destruction", [this] { TObjectPtr<UTransBuffer> OriginalBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> NewBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("New buffer should be created after destruction"), OriginalBuffer.Get() != NewBuffer.Get()); }); It("cannot destroy buffer that is currently active as override", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TestFalse( TEXT("Should return false when trying to destroy active override buffer"), bResult); FTransactionBufferManager::RestoreGlobalBuffer(); }); })
150 Вызывает Describe("SetOverrideBuffer", [this] { It("returns false when OverrideBuffer is null", [this] { const bool bResult = FTransactionBufferManager::SetOverrideBuffer(nullptr); TestFalse(TEXT("Should return false for null buffer"), bResult); }); It("returns true when override is set successfully", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); const bool bResult = FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue(TEXT("Should return true when override is set"), bResult); }); It("sets the override as the active editor transaction buffer", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue( TEXT("Editor Trans should be the override buffer"), GEditor->Trans.Get() == Buffer.Get()); }); It("returns false when an override is already active", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); const bool bFirstResult = FTransactionBufferManager::SetOverrideBuffer(Buffer1); TestTrue(TEXT("First override should succeed"), bFirstResult); const bool bSecondResult = FTransactionBufferManager::SetOverrideBuffer(Buffer2); TestFalse( TEXT("Second override should fail while first is active"), bSecondResult); // Verify the first override is still active TestTrue( TEXT("First override buffer should still be active"), GEditor->Trans.Get() == Buffer1.Get()); }); })
198 Вызывает Describe("RestoreGlobalBuffer", [this] { It("restores the original global buffer after override", [this] { UTransactor* OriginalTrans = GEditor->Trans.Get(); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestTrue( TEXT("Editor Trans should be restored to original"), GEditor->Trans.Get() == OriginalTrans); }); It("clears the override state after restoration", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestFalse( TEXT("Override should not be active after restoration"), FTransactionBufferManager::IsOverrideActive()); }); })
224 Вызывает Describe("IsOverrideActive", [this] { It("returns false when no override is set", [this] { TestFalse( TEXT("Should return false when no override is active"), FTransactionBufferManager::IsOverrideActive()); }); It("returns true when override is set", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue( TEXT("Should return true when override is active"), FTransactionBufferManager::IsOverrideActive()); }); It("returns false after override is restored", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestFalse( TEXT("Should return false after override is restored"), FTransactionBufferManager::IsOverrideActive()); }); })
255 Вызывает Describe("Shutdown", [this] { It("clears all registered buffers", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); FTransactionBufferManager::Shutdown(); // After shutdown, getting a buffer should return nullptr TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNull( TEXT("Buffer should be cleared after shutdown"), Buffer.Get()); }); It("restores global buffer if override was active", [this] { UTransactor* OriginalTrans = GEditor->Trans.Get(); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::Shutdown(); TestTrue( TEXT("Global buffer should be restored after shutdown"), GEditor->Trans.Get() == OriginalTrans); TestFalse( TEXT("Override should not be active after shutdown"), FTransactionBufferManager::IsOverrideActive()); }); })
288 Вызывает Describe("GetFilenamesFromUndoStack", [this] { It("returns empty set when UndoStack is nullptr", [this] { TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(nullptr); TestEqual( TEXT("Should return empty set for nullptr"), Filenames.Num(), 0); }); It("returns empty set when UndoStack has no transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestEqual( TEXT("Should return empty set for empty buffer"), Filenames.Num(), 0); }); It("returns filenames from active transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); // Create a test object and record a transaction UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantTestPackage"), RF_Transient); UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional); // Begin a transaction on the buffer Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty()); TestObject->Modify(); TestObject->TestValue = 1; Buffer->End(); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestTrue( TEXT("Should contain the test package path"), Filenames.Contains(TEXT("/Temp/AIAssistantTestPackage"))); }); It("does not return filenames from undone transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); // Create a test object and record a transaction UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantUndoTestPackage"), RF_Transient); UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional); // Record a transaction Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty()); TestObject->Modify(); TestObject->TestValue = 1; Buffer->End(); // Undo the transaction Buffer->Undo(); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestFalse( TEXT("Should not contain the undone package path"), Filenames.Contains(TEXT("/Temp/AIAssistantUndoTestPackage"))); }); })
```

<a id="sym-204180"></a>

## END_DEFINE_SPEC::__anonc10e8a750102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anonc10e8a750102
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [this]
34 Записывает в TestBufferName значение TEXT("TestBuffer")
35 Записывает в TestBufferName2 значение TEXT("TestBuffer2")
```

<a id="sym-204181"></a>

## END_DEFINE_SPEC::__anonc10e8a750202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anonc10e8a750202
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [this]
41 Вызывает FTransactionBufferManager::Shutdown()
```

<a id="sym-204182"></a>

## END_DEFINE_SPEC::__anonc10e8a750302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 45 · function

```
END_DEFINE_SPEC::__anonc10e8a750302
```

Лямбда AST · строки 45–71

```
44 Захват лямбды — [this]
46 Вызывает It("returns nullptr when buffer doesn't exist", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNull(TEXT("Buffer should be nullptr for non-existent name"), Buffer.Get()); })
53 Вызывает It("returns existing buffer after creation", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNotNull(TEXT("Buffer should be returned after creation"), Buffer.Get()); })
61 Вызывает It("returns the same buffer for the same name", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get()); })
```

<a id="sym-204183"></a>

## END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 47 · function

```
END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750402
```

Лямбда AST · строки 47–51

```
46 Захват лямбды — [this]
48 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName);
50 Вызывает TestNull(TEXT("Buffer should be nullptr for non-existent name"), Buffer.Get())
```

<a id="sym-204184"></a>

## END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750502
```

Лямбда AST · строки 54–59

```
53 Захват лямбды — [this]
55 Вызывает FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName)
56 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName);
58 Вызывает TestNotNull(TEXT("Buffer should be returned after creation"), Buffer.Get())
```

<a id="sym-204185"></a>

## END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anonc10e8a750302::__anonc10e8a750602
```

Лямбда AST · строки 62–70

```
61 Захват лямбды — [this]
63 Объявляет — TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
65 Объявляет — TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
67 Вызывает TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get())
```

<a id="sym-204186"></a>

## END_DEFINE_SPEC::__anonc10e8a750702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 74 · function

```
END_DEFINE_SPEC::__anonc10e8a750702
```

Лямбда AST · строки 74–103

```
73 Захват лямбды — [this]
75 Вызывает It("creates a new buffer when one doesn't exist", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestNotNull(TEXT("Buffer should be created"), Buffer.Get()); })
82 Вызывает It("returns the same buffer for the same name", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get()); })
93 Вызывает It("returns different buffers for different names", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); TestTrue( TEXT("Different buffers should be returned for different names"), Buffer1.Get() != Buffer2.Get()); })
```

<a id="sym-204187"></a>

## END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750802
```

Лямбда AST · строки 76–80

```
75 Захват лямбды — [this]
77 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
79 Вызывает TestNotNull(TEXT("Buffer should be created"), Buffer.Get())
```

<a id="sym-204188"></a>

## END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 83 · function

```
END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750902
```

Лямбда AST · строки 83–91

```
82 Захват лямбды — [this]
84 Объявляет — TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
86 Объявляет — TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
88 Вызывает TestTrue( TEXT("Same buffer should be returned"), Buffer1.Get() == Buffer2.Get())
```

<a id="sym-204189"></a>

## END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anonc10e8a750702::__anonc10e8a750a02
```

Лямбда AST · строки 94–102

```
93 Захват лямбды — [this]
95 Объявляет — TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
97 Объявляет — TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2);
99 Вызывает TestTrue( TEXT("Different buffers should be returned for different names"), Buffer1.Get() != Buffer2.Get())
```

<a id="sym-204190"></a>

## END_DEFINE_SPEC::__anonc10e8a750b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anonc10e8a750b02
```

Лямбда AST · строки 106–148

```
105 Захват лямбды — [this]
107 Вызывает It("returns false when buffer doesn't exist", [this] { const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer( TEXT("NonExistentBuffer")); TestFalse(TEXT("Should return false for non-existent buffer"), bResult); })
114 Вызывает It("returns true when buffer is destroyed successfully", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TestTrue(TEXT("Should return true when buffer is destroyed"), bResult); })
122 Вызывает It("removes buffer from registry after destruction", [this] { TObjectPtr<UTransBuffer> OriginalBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> NewBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TestTrue( TEXT("New buffer should be created after destruction"), OriginalBuffer.Get() != NewBuffer.Get()); })
134 Вызывает It("cannot destroy buffer that is currently active as override", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName); TestFalse( TEXT("Should return false when trying to destroy active override buffer"), bResult); FTransactionBufferManager::RestoreGlobalBuffer(); })
```

<a id="sym-204191"></a>

## END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 108 · function

```
END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750c02
```

Лямбда AST · строки 108–112

```
107 Захват лямбды — [this]
109 Объявляет — const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer( TEXT("NonExistentBuffer"));
111 Вызывает TestFalse(TEXT("Should return false for non-existent buffer"), bResult)
```

<a id="sym-204192"></a>

## END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 115 · function

```
END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750d02
```

Лямбда AST · строки 115–120

```
114 Захват лямбды — [this]
116 Вызывает FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName)
117 Объявляет — const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName);
119 Вызывает TestTrue(TEXT("Should return true when buffer is destroyed"), bResult)
```

<a id="sym-204193"></a>

## END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750e02
```

Лямбда AST · строки 123–132

```
122 Захват лямбды — [this]
124 Объявляет — TObjectPtr<UTransBuffer> OriginalBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
126 Вызывает FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName)
127 Объявляет — TObjectPtr<UTransBuffer> NewBuffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
129 Вызывает TestTrue( TEXT("New buffer should be created after destruction"), OriginalBuffer.Get() != NewBuffer.Get())
```

<a id="sym-204194"></a>

## END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 135 · function

```
END_DEFINE_SPEC::__anonc10e8a750b02::__anonc10e8a750f02
```

Лямбда AST · строки 135–147

```
134 Захват лямбды — [this]
136 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
138 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
140 Объявляет — const bool bResult = FTransactionBufferManager::DestroyTransactionBuffer(TestBufferName);
142 Вызывает TestFalse( TEXT("Should return false when trying to destroy active override buffer"), bResult)
146 Вызывает FTransactionBufferManager::RestoreGlobalBuffer()
```

<a id="sym-204195"></a>

## END_DEFINE_SPEC::__anonc10e8a751002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 151 · function

```
END_DEFINE_SPEC::__anonc10e8a751002
```

Лямбда AST · строки 151–196

```
150 Захват лямбды — [this]
152 Вызывает It("returns false when OverrideBuffer is null", [this] { const bool bResult = FTransactionBufferManager::SetOverrideBuffer(nullptr); TestFalse(TEXT("Should return false for null buffer"), bResult); })
158 Вызывает It("returns true when override is set successfully", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); const bool bResult = FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue(TEXT("Should return true when override is set"), bResult); })
166 Вызывает It("sets the override as the active editor transaction buffer", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue( TEXT("Editor Trans should be the override buffer"), GEditor->Trans.Get() == Buffer.Get()); })
176 Вызывает It("returns false when an override is already active", [this] { TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); const bool bFirstResult = FTransactionBufferManager::SetOverrideBuffer(Buffer1); TestTrue(TEXT("First override should succeed"), bFirstResult); const bool bSecondResult = FTransactionBufferManager::SetOverrideBuffer(Buffer2); TestFalse( TEXT("Second override should fail while first is active"), bSecondResult); // Verify the first override is still active TestTrue( TEXT("First override buffer should still be active"), GEditor->Trans.Get() == Buffer1.Get()); })
```

<a id="sym-204196"></a>

## END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 153 · function

```
END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751102
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [this]
154 Объявляет — const bool bResult = FTransactionBufferManager::SetOverrideBuffer(nullptr);
155 Вызывает TestFalse(TEXT("Should return false for null buffer"), bResult)
```

<a id="sym-204197"></a>

## END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 159 · function

```
END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751202
```

Лямбда AST · строки 159–164

```
158 Захват лямбды — [this]
160 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
162 Объявляет — const bool bResult = FTransactionBufferManager::SetOverrideBuffer(Buffer);
163 Вызывает TestTrue(TEXT("Should return true when override is set"), bResult)
```

<a id="sym-204198"></a>

## END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 167 · function

```
END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751302
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [this]
168 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
170 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
171 Вызывает TestTrue( TEXT("Editor Trans should be the override buffer"), GEditor->Trans.Get() == Buffer.Get())
```

<a id="sym-204199"></a>

## END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 177 · function

```
END_DEFINE_SPEC::__anonc10e8a751002::__anonc10e8a751402
```

Лямбда AST · строки 177–195

```
176 Захват лямбды — [this]
178 Объявляет — TObjectPtr<UTransBuffer> Buffer1 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
180 Объявляет — TObjectPtr<UTransBuffer> Buffer2 = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2);
183 Объявляет — const bool bFirstResult = FTransactionBufferManager::SetOverrideBuffer(Buffer1);
184 Вызывает TestTrue(TEXT("First override should succeed"), bFirstResult)
186 Объявляет — const bool bSecondResult = FTransactionBufferManager::SetOverrideBuffer(Buffer2);
187 Вызывает TestFalse( TEXT("Second override should fail while first is active"), bSecondResult)
192 Вызывает TestTrue( TEXT("First override buffer should still be active"), GEditor->Trans.Get() == Buffer1.Get())
```

<a id="sym-204200"></a>

## END_DEFINE_SPEC::__anonc10e8a751502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 199 · function

```
END_DEFINE_SPEC::__anonc10e8a751502
```

Лямбда AST · строки 199–222

```
198 Захват лямбды — [this]
200 Вызывает It("restores the original global buffer after override", [this] { UTransactor* OriginalTrans = GEditor->Trans.Get(); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestTrue( TEXT("Editor Trans should be restored to original"), GEditor->Trans.Get() == OriginalTrans); })
212 Вызывает It("clears the override state after restoration", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestFalse( TEXT("Override should not be active after restoration"), FTransactionBufferManager::IsOverrideActive()); })
```

<a id="sym-204201"></a>

## END_DEFINE_SPEC::__anonc10e8a751502::__anonc10e8a751602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 201 · function

```
END_DEFINE_SPEC::__anonc10e8a751502::__anonc10e8a751602
```

Лямбда AST · строки 201–210

```
200 Захват лямбды — [this]
202 Объявляет — UTransactor* OriginalTrans = GEditor->Trans.Get();
203 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
205 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
206 Вызывает FTransactionBufferManager::RestoreGlobalBuffer()
207 Вызывает TestTrue( TEXT("Editor Trans should be restored to original"), GEditor->Trans.Get() == OriginalTrans)
```

<a id="sym-204202"></a>

## END_DEFINE_SPEC::__anonc10e8a751502::__anonc10e8a751702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anonc10e8a751502::__anonc10e8a751702
```

Лямбда AST · строки 213–221

```
212 Захват лямбды — [this]
214 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
216 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
217 Вызывает FTransactionBufferManager::RestoreGlobalBuffer()
218 Вызывает TestFalse( TEXT("Override should not be active after restoration"), FTransactionBufferManager::IsOverrideActive())
```

<a id="sym-204203"></a>

## END_DEFINE_SPEC::__anonc10e8a751802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 225 · function

```
END_DEFINE_SPEC::__anonc10e8a751802
```

Лямбда AST · строки 225–253

```
224 Захват лямбды — [this]
226 Вызывает It("returns false when no override is set", [this] { TestFalse( TEXT("Should return false when no override is active"), FTransactionBufferManager::IsOverrideActive()); })
233 Вызывает It("returns true when override is set", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); TestTrue( TEXT("Should return true when override is active"), FTransactionBufferManager::IsOverrideActive()); })
243 Вызывает It("returns false after override is restored", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::RestoreGlobalBuffer(); TestFalse( TEXT("Should return false after override is restored"), FTransactionBufferManager::IsOverrideActive()); })
```

<a id="sym-204204"></a>

## END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 227 · function

```
END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751902
```

Лямбда AST · строки 227–231

```
226 Захват лямбды — [this]
228 Вызывает TestFalse( TEXT("Should return false when no override is active"), FTransactionBufferManager::IsOverrideActive())
```

<a id="sym-204205"></a>

## END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 234 · function

```
END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751a02
```

Лямбда AST · строки 234–241

```
233 Захват лямбды — [this]
235 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
237 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
238 Вызывает TestTrue( TEXT("Should return true when override is active"), FTransactionBufferManager::IsOverrideActive())
```

<a id="sym-204206"></a>

## END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 244 · function

```
END_DEFINE_SPEC::__anonc10e8a751802::__anonc10e8a751b02
```

Лямбда AST · строки 244–252

```
243 Захват лямбды — [this]
245 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
247 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
248 Вызывает FTransactionBufferManager::RestoreGlobalBuffer()
249 Вызывает TestFalse( TEXT("Should return false after override is restored"), FTransactionBufferManager::IsOverrideActive())
```

<a id="sym-204207"></a>

## END_DEFINE_SPEC::__anonc10e8a751c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 256 · function

```
END_DEFINE_SPEC::__anonc10e8a751c02
```

Лямбда AST · строки 256–286

```
255 Захват лямбды — [this]
257 Вызывает It("clears all registered buffers", [this] { FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2); FTransactionBufferManager::Shutdown(); // After shutdown, getting a buffer should return nullptr TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName); TestNull( TEXT("Buffer should be cleared after shutdown"), Buffer.Get()); })
271 Вызывает It("restores global buffer if override was active", [this] { UTransactor* OriginalTrans = GEditor->Trans.Get(); TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); FTransactionBufferManager::SetOverrideBuffer(Buffer); FTransactionBufferManager::Shutdown(); TestTrue( TEXT("Global buffer should be restored after shutdown"), GEditor->Trans.Get() == OriginalTrans); TestFalse( TEXT("Override should not be active after shutdown"), FTransactionBufferManager::IsOverrideActive()); })
```

<a id="sym-204208"></a>

## END_DEFINE_SPEC::__anonc10e8a751c02::__anonc10e8a751d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 258 · function

```
END_DEFINE_SPEC::__anonc10e8a751c02::__anonc10e8a751d02
```

Лямбда AST · строки 258–269

```
257 Захват лямбды — [this]
259 Вызывает FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName)
260 Вызывает FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName2)
261 Вызывает FTransactionBufferManager::Shutdown()
264 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetTransactionBuffer(TestBufferName);
266 Вызывает TestNull( TEXT("Buffer should be cleared after shutdown"), Buffer.Get())
```

<a id="sym-204209"></a>

## END_DEFINE_SPEC::__anonc10e8a751c02::__anonc10e8a751e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 272 · function

```
END_DEFINE_SPEC::__anonc10e8a751c02::__anonc10e8a751e02
```

Лямбда AST · строки 272–285

```
271 Захват лямбды — [this]
273 Объявляет — UTransactor* OriginalTrans = GEditor->Trans.Get();
274 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
276 Вызывает FTransactionBufferManager::SetOverrideBuffer(Buffer)
277 Вызывает FTransactionBufferManager::Shutdown()
279 Вызывает TestTrue( TEXT("Global buffer should be restored after shutdown"), GEditor->Trans.Get() == OriginalTrans)
282 Вызывает TestFalse( TEXT("Override should not be active after shutdown"), FTransactionBufferManager::IsOverrideActive())
```

<a id="sym-204210"></a>

## END_DEFINE_SPEC::__anonc10e8a751f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 289 · function

```
END_DEFINE_SPEC::__anonc10e8a751f02
```

Лямбда AST · строки 289–362

```
288 Захват лямбды — [this]
290 Вызывает It("returns empty set when UndoStack is nullptr", [this] { TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(nullptr); TestEqual( TEXT("Should return empty set for nullptr"), Filenames.Num(), 0); })
299 Вызывает It("returns empty set when UndoStack has no transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestEqual( TEXT("Should return empty set for empty buffer"), Filenames.Num(), 0); })
310 Вызывает It("returns filenames from active transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); // Create a test object and record a transaction UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantTestPackage"), RF_Transient); UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional); // Begin a transaction on the buffer Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty()); TestObject->Modify(); TestObject->TestValue = 1; Buffer->End(); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestTrue( TEXT("Should contain the test package path"), Filenames.Contains(TEXT("/Temp/AIAssistantTestPackage"))); })
335 Вызывает It("does not return filenames from undone transactions", [this] { TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName); // Create a test object and record a transaction UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantUndoTestPackage"), RF_Transient); UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional); // Record a transaction Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty()); TestObject->Modify(); TestObject->TestValue = 1; Buffer->End(); // Undo the transaction Buffer->Undo(); TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer); TestFalse( TEXT("Should not contain the undone package path"), Filenames.Contains(TEXT("/Temp/AIAssistantUndoTestPackage"))); })
```

<a id="sym-204211"></a>

## END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 291 · function

```
END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752002
```

Лямбда AST · строки 291–297

```
290 Захват лямбды — [this]
292 Объявляет — TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(nullptr);
294 Вызывает TestEqual( TEXT("Should return empty set for nullptr"), Filenames.Num(), 0)
```

<a id="sym-204212"></a>

## END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 300 · function

```
END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752102
```

Лямбда AST · строки 300–308

```
299 Захват лямбды — [this]
301 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
303 Объявляет — TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer);
305 Вызывает TestEqual( TEXT("Should return empty set for empty buffer"), Filenames.Num(), 0)
```

<a id="sym-204213"></a>

## END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 311 · function

```
END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752202
```

Лямбда AST · строки 311–333

```
310 Захват лямбды — [this]
312 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
316 Объявляет — UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantTestPackage"), RF_Transient);
318 Объявляет — UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional);
322 Вызывает Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty())
323 Вызывает TestObject->Modify()
324 Записывает в TestObject->TestValue значение 1
325 Вызывает Buffer->End()
327 Объявляет — TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer);
330 Вызывает TestTrue( TEXT("Should contain the test package path"), Filenames.Contains(TEXT("/Temp/AIAssistantTestPackage")))
```

<a id="sym-204214"></a>

## END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTransactionBufferManagerTest.cpp, строка 336 · function

```
END_DEFINE_SPEC::__anonc10e8a751f02::__anonc10e8a752302
```

Лямбда AST · строки 336–361

```
335 Захват лямбды — [this]
337 Объявляет — TObjectPtr<UTransBuffer> Buffer = FTransactionBufferManager::GetOrCreateTransactionBuffer(TestBufferName);
341 Объявляет — UPackage* TestPackage = NewObject<UPackage>( nullptr, TEXT("/Temp/AIAssistantUndoTestPackage"), RF_Transient);
343 Объявляет — UAIAssistantTestObject* TestObject = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional);
347 Вызывает Buffer->Begin(TEXT("Test Transaction"), FText::GetEmpty())
348 Вызывает TestObject->Modify()
349 Записывает в TestObject->TestValue значение 1
350 Вызывает Buffer->End()
353 Вызывает Buffer->Undo()
355 Объявляет — TSet<FString> Filenames = FTransactionBufferManager::GetFilenamesFromUndoStack(Buffer);
358 Вызывает TestFalse( TEXT("Should not contain the undone package path"), Filenames.Contains(TEXT("/Temp/AIAssistantUndoTestPackage")))
```

<a id="sym-204215"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 20 · function

```
END_DEFINE_SPEC(AIAssistantTypesToolCallContent)
```

Границы Ctags · строки 20–84

```
24 Вызывает BeforeEach([this] { ToolCall.Name = TEXT("agent_status"); ToolCall.ArgumentsRawJson = TEXT(R"json({"foo": 1})json"); ToolCall.ToolCallId.Reset(); ToolCall.ResponseRequired.Reset(); WithIdAndResponse.Name = TEXT("agent_status"); WithIdAndResponse.ArgumentsRawJson = TEXT(R"json({"foo": 1})json"); WithIdAndResponse.ToolCallId = TEXT("ToolCall1-0"); WithIdAndResponse.ResponseRequired = true; })
37 Вызывает Describe("JSON Serialization", [this] { It("parses arguments as a JSON object and stores it as a raw json string", [this] { const FString Input = TEXT(R"json(
			{
				"name": "agent_status",
				"arguments": {"foo":1,"bar":true,"nested":{"x":"y"}}
			})json"); FToolCallContent Content; const bool bParsedOk = Content.FromJson(Input); TestTrue(TEXT("FromJson should succeed"), bParsedOk); TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status"))); TestEqual( TEXT("ArgumentsRawJson preserved as-is"), Content.ArgumentsRawJson, TEXT(R"json({"foo":1,"bar":true,"nested":{"x":"y"}})json")); }); It("emits arguments as a raw json string", [this] { // Now serialize it back and verify the JSON type is Object, not String. const FString Json = ToolCall.ToJson(); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonValue> Arguments = Object->TryGetField(TEXT("arguments")); if (!TestTrue(TEXT("'arguments' field should exist"), Arguments.IsValid())) { return; } TestEqual( TEXT("'arguments' should be a JSON object (not a string)"), Arguments->Type, EJson::Object); const TSharedPtr<FJsonObject> ArgumentsObject = Arguments->AsObject(); if (!TestTrue(TEXT("'arguments' object should be valid"), ArgumentsObject.IsValid())) { return; } TestEqual(TEXT("foo == 1"), ArgumentsObject->GetIntegerField(TEXT("foo")), 1); }); })
```

<a id="sym-204216"></a>

## END_DEFINE_SPEC::__anonb905cc4f0102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anonb905cc4f0102
```

Лямбда AST · строки 25–35

```
24 Захват лямбды — [this]
26 Записывает в ToolCall.Name значение TEXT("agent_status")
27 Записывает в ToolCall.ArgumentsRawJson значение TEXT(R"json({"foo": 1})json")
28 Вызывает ToolCall.ToolCallId.Reset()
29 Вызывает ToolCall.ResponseRequired.Reset()
31 Записывает в WithIdAndResponse.Name значение TEXT("agent_status")
32 Записывает в WithIdAndResponse.ArgumentsRawJson значение TEXT(R"json({"foo": 1})json")
33 Записывает в WithIdAndResponse.ToolCallId значение TEXT("ToolCall1-0")
34 Записывает в WithIdAndResponse.ResponseRequired значение true
```

<a id="sym-204217"></a>

## END_DEFINE_SPEC::__anonb905cc4f0202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anonb905cc4f0202
```

Лямбда AST · строки 38–83

```
37 Захват лямбды — [this]
39 Вызывает It("parses arguments as a JSON object and stores it as a raw json string", [this] { const FString Input = TEXT(R"json(
			{
				"name": "agent_status",
				"arguments": {"foo":1,"bar":true,"nested":{"x":"y"}}
			})json"); FToolCallContent Content; const bool bParsedOk = Content.FromJson(Input); TestTrue(TEXT("FromJson should succeed"), bParsedOk); TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status"))); TestEqual( TEXT("ArgumentsRawJson preserved as-is"), Content.ArgumentsRawJson, TEXT(R"json({"foo":1,"bar":true,"nested":{"x":"y"}})json")); })
56 Вызывает It("emits arguments as a raw json string", [this] { // Now serialize it back and verify the JSON type is Object, not String. const FString Json = ToolCall.ToJson(); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonValue> Arguments = Object->TryGetField(TEXT("arguments")); if (!TestTrue(TEXT("'arguments' field should exist"), Arguments.IsValid())) { return; } TestEqual( TEXT("'arguments' should be a JSON object (not a string)"), Arguments->Type, EJson::Object); const TSharedPtr<FJsonObject> ArgumentsObject = Arguments->AsObject(); if (!TestTrue(TEXT("'arguments' object should be valid"), ArgumentsObject.IsValid())) { return; } TestEqual(TEXT("foo == 1"), ArgumentsObject->GetIntegerField(TEXT("foo")), 1); })
```

<a id="sym-204218"></a>

## END_DEFINE_SPEC::__anonb905cc4f0202::__anonb905cc4f0302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 40 · function

```
END_DEFINE_SPEC::__anonb905cc4f0202::__anonb905cc4f0302
```

Лямбда AST · строки 40–54

```
39 Захват лямбды — [this]
41 Объявляет — const FString Input = TEXT(R"json(
			{
				"name": "agent_status",
				"arguments": {"foo":1,"bar":true,"nested":{"x":"y"}}
			})json");
46 Объявляет — FToolCallContent Content;
47 Объявляет — const bool bParsedOk = Content.FromJson(Input);
48 Вызывает TestTrue(TEXT("FromJson should succeed"), bParsedOk)
49 Вызывает TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status")))
50 Вызывает TestEqual( TEXT("ArgumentsRawJson preserved as-is"), Content.ArgumentsRawJson, TEXT(R"json({"foo":1,"bar":true,"nested":{"x":"y"}})json"))
```

<a id="sym-204219"></a>

## END_DEFINE_SPEC::__anonb905cc4f0202::__anonb905cc4f0402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 57 · function

```
END_DEFINE_SPEC::__anonb905cc4f0202::__anonb905cc4f0402
```

Лямбда AST · строки 57–82

```
56 Захват лямбды — [this]
59 Объявляет — const FString Json = ToolCall.ToJson();
60 Объявляет — TSharedPtr<FJsonObject> Object;
61 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json);
62 Если (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
66   Завершает вызов без значения
68 Объявляет — const TSharedPtr<FJsonValue> Arguments = Object->TryGetField(TEXT("arguments"));
69 Если (!TestTrue(TEXT("'arguments' field should exist"), Arguments.IsValid()))
71   Завершает вызов без значения
73 Вызывает TestEqual( TEXT("'arguments' should be a JSON object (not a string)"), Arguments->Type, EJson::Object)
76 Объявляет — const TSharedPtr<FJsonObject> ArgumentsObject = Arguments->AsObject();
77 Если (!TestTrue(TEXT("'arguments' object should be valid"), ArgumentsObject.IsValid()))
79   Завершает вызов без значения
81 Вызывает TestEqual(TEXT("foo == 1"), ArgumentsObject->GetIntegerField(TEXT("foo")), 1)
```

<a id="sym-204220"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 90 · function

```
END_DEFINE_SPEC(AIAssistantTypesToolResponseContent)
```

Границы Ctags · строки 90–155

```
94 Вызывает BeforeEach([this] { Response.ToolCallId = TEXT("ToolCall1-0"); Response.Name = TEXT("agent_status"); Response.ResponseRawJson = TEXT(R"json({"ok": true})json"); Response.Success.Reset(); Response.ErrorMessage.Reset(); })
103 Вызывает Describe("JSON Serialization", [this] { It("parses response as a JSON object and stores it as a raw json string", [this] { const FString Input = TEXT(R"json(
			{
				"toolCallId": "ToolCall1-0",
				"name": "agent_status",
				"response": {"ok":true}
			})json"); FToolResponseContent Content; const bool bParsedOk = Content.FromJson(Input); TestTrue(TEXT("FromJson should succeed"), bParsedOk); TestEqual(TEXT("ToolCallId parsed"), Content.ToolCallId, FString(TEXT("ToolCall1-0"))); TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status"))); // Raw field should be stored as JSON text (object), not a quoted JSON string. TestEqual( TEXT("ResponseRawJson preserved as-is"), Content.ResponseRawJson, TEXT(R"json({"ok":true})json")); }); It("emits response as a raw json string", [this] { // Now serialize it back and verify the JSON type is Object, not String. const FString Output = Response.ToJson(); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Output); if (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonValue> ResponseField = Object->TryGetField(TEXT("response")); if (!TestTrue(TEXT("'response' field should exist"), ResponseField.IsValid())) { return; } TestEqual(TEXT("'response' should be a JSON object (not a string)"), ResponseField->Type, EJson::Object); const TSharedPtr<FJsonObject> ResponseObject = ResponseField->AsObject(); if (!TestTrue(TEXT("'response' object should be valid"), ResponseObject.IsValid())) { return; } TestTrue(TEXT("ok == true"), ResponseObject->GetBoolField(TEXT("ok"))); }); })
```

<a id="sym-204221"></a>

## END_DEFINE_SPEC::__anonb905cc4f0502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 95 · function

```
END_DEFINE_SPEC::__anonb905cc4f0502
```

Лямбда AST · строки 95–101

```
94 Захват лямбды — [this]
96 Записывает в Response.ToolCallId значение TEXT("ToolCall1-0")
97 Записывает в Response.Name значение TEXT("agent_status")
98 Записывает в Response.ResponseRawJson значение TEXT(R"json({"ok": true})json")
99 Вызывает Response.Success.Reset()
100 Вызывает Response.ErrorMessage.Reset()
```

<a id="sym-204222"></a>

## END_DEFINE_SPEC::__anonb905cc4f0602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anonb905cc4f0602
```

Лямбда AST · строки 104–154

```
103 Захват лямбды — [this]
105 Вызывает It("parses response as a JSON object and stores it as a raw json string", [this] { const FString Input = TEXT(R"json(
			{
				"toolCallId": "ToolCall1-0",
				"name": "agent_status",
				"response": {"ok":true}
			})json"); FToolResponseContent Content; const bool bParsedOk = Content.FromJson(Input); TestTrue(TEXT("FromJson should succeed"), bParsedOk); TestEqual(TEXT("ToolCallId parsed"), Content.ToolCallId, FString(TEXT("ToolCall1-0"))); TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status"))); // Raw field should be stored as JSON text (object), not a quoted JSON string. TestEqual( TEXT("ResponseRawJson preserved as-is"), Content.ResponseRawJson, TEXT(R"json({"ok":true})json")); })
128 Вызывает It("emits response as a raw json string", [this] { // Now serialize it back and verify the JSON type is Object, not String. const FString Output = Response.ToJson(); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Output); if (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonValue> ResponseField = Object->TryGetField(TEXT("response")); if (!TestTrue(TEXT("'response' field should exist"), ResponseField.IsValid())) { return; } TestEqual(TEXT("'response' should be a JSON object (not a string)"), ResponseField->Type, EJson::Object); const TSharedPtr<FJsonObject> ResponseObject = ResponseField->AsObject(); if (!TestTrue(TEXT("'response' object should be valid"), ResponseObject.IsValid())) { return; } TestTrue(TEXT("ok == true"), ResponseObject->GetBoolField(TEXT("ok"))); })
```

<a id="sym-204223"></a>

## END_DEFINE_SPEC::__anonb905cc4f0602::__anonb905cc4f0702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anonb905cc4f0602::__anonb905cc4f0702
```

Лямбда AST · строки 106–126

```
105 Захват лямбды — [this]
107 Объявляет — const FString Input = TEXT(R"json(
			{
				"toolCallId": "ToolCall1-0",
				"name": "agent_status",
				"response": {"ok":true}
			})json");
114 Объявляет — FToolResponseContent Content;
115 Объявляет — const bool bParsedOk = Content.FromJson(Input);
116 Вызывает TestTrue(TEXT("FromJson should succeed"), bParsedOk)
118 Вызывает TestEqual(TEXT("ToolCallId parsed"), Content.ToolCallId, FString(TEXT("ToolCall1-0")))
119 Вызывает TestEqual(TEXT("Name parsed"), Content.Name, FString(TEXT("agent_status")))
122 Вызывает TestEqual( TEXT("ResponseRawJson preserved as-is"), Content.ResponseRawJson, TEXT(R"json({"ok":true})json"))
```

<a id="sym-204224"></a>

## END_DEFINE_SPEC::__anonb905cc4f0602::__anonb905cc4f0802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 129 · function

```
END_DEFINE_SPEC::__anonb905cc4f0602::__anonb905cc4f0802
```

Лямбда AST · строки 129–153

```
128 Захват лямбды — [this]
131 Объявляет — const FString Output = Response.ToJson();
132 Объявляет — TSharedPtr<FJsonObject> Object;
133 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Output);
134 Если (!TestTrue( TEXT("Serialized output should be valid JSON object"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
138   Завершает вызов без значения
140 Объявляет — const TSharedPtr<FJsonValue> ResponseField = Object->TryGetField(TEXT("response"));
141 Если (!TestTrue(TEXT("'response' field should exist"), ResponseField.IsValid()))
143   Завершает вызов без значения
145 Вызывает TestEqual(TEXT("'response' should be a JSON object (not a string)"), ResponseField->Type, EJson::Object)
147 Объявляет — const TSharedPtr<FJsonObject> ResponseObject = ResponseField->AsObject();
148 Если (!TestTrue(TEXT("'response' object should be valid"), ResponseObject.IsValid()))
150   Завершает вызов без значения
152 Вызывает TestTrue(TEXT("ok == true"), ResponseObject->GetBoolField(TEXT("ok")))
```

<a id="sym-204225"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 160 · function

```
END_DEFINE_SPEC(AIAssistantTypesMessageId)
```

Границы Ctags · строки 160–214

```
164 Вызывает BeforeEach([this] { MessageId = MakeMessageId(1); })
169 Вызывает Describe("Equality operator", [this] { It("returns true when the object is identical", [this] { FMessageId MessageIdSame = MakeMessageId(1); TestTrue(TEXT("MessageIds created with same index should be equal"), MessageId == MessageIdSame); }); It("returns false when the Id is different", [this] { FMessageId MessageIdDifferentIndex = MakeMessageId(2); TestFalse(TEXT("MessageIds with different Id should not be equal"), MessageId == MessageIdDifferentIndex); }); It("returns false when the Type is different", [this] { FMessageId MessageIdDifferentType = MakeMessageId(1); MessageIdDifferentType.Type = TEXT("OtherType"); TestFalse(TEXT("MessageIds with different Type should not be equal"), MessageId == MessageIdDifferentType); }); })
192 Вызывает Describe("hash function", [this] { It("produces same hash for same MessageId", [this] { FMessageId MessageIdSame = MakeMessageId(1); const uint32 Hash = GetTypeHash(MessageId); const uint32 HashSame = GetTypeHash(MessageIdSame); TestEqual(TEXT("Same MessageId value should produce same hash"), Hash, HashSame); }); It("produces different hash for different MessageId", [this] { FMessageId MessageIdDifferent = MakeMessageId(2); const uint32 Hash = GetTypeHash(MessageId); const uint32 HashDifferent = GetTypeHash(MessageIdDifferent); TestNotEqual(TEXT("Different MessageId value should produce different hash"), Hash, HashDifferent); }); })
```

<a id="sym-204226"></a>

## END_DEFINE_SPEC::__anonb905cc4f0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anonb905cc4f0902
```

Лямбда AST · строки 165–167

```
164 Захват лямбды — [this]
166 Записывает в MessageId значение MakeMessageId(1)
```

<a id="sym-204227"></a>

## END_DEFINE_SPEC::__anonb905cc4f0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 170 · function

```
END_DEFINE_SPEC::__anonb905cc4f0a02
```

Лямбда AST · строки 170–190

```
169 Захват лямбды — [this]
171 Вызывает It("returns true when the object is identical", [this] { FMessageId MessageIdSame = MakeMessageId(1); TestTrue(TEXT("MessageIds created with same index should be equal"), MessageId == MessageIdSame); })
177 Вызывает It("returns false when the Id is different", [this] { FMessageId MessageIdDifferentIndex = MakeMessageId(2); TestFalse(TEXT("MessageIds with different Id should not be equal"), MessageId == MessageIdDifferentIndex); })
183 Вызывает It("returns false when the Type is different", [this] { FMessageId MessageIdDifferentType = MakeMessageId(1); MessageIdDifferentType.Type = TEXT("OtherType"); TestFalse(TEXT("MessageIds with different Type should not be equal"), MessageId == MessageIdDifferentType); })
```

<a id="sym-204228"></a>

## END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 172 · function

```
END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0b02
```

Лямбда AST · строки 172–176

```
171 Захват лямбды — [this]
173 Объявляет — FMessageId MessageIdSame = MakeMessageId(1);
174 Вызывает TestTrue(TEXT("MessageIds created with same index should be equal"), MessageId == MessageIdSame)
```

<a id="sym-204229"></a>

## END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 178 · function

```
END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0c02
```

Лямбда AST · строки 178–182

```
177 Захват лямбды — [this]
179 Объявляет — FMessageId MessageIdDifferentIndex = MakeMessageId(2);
180 Вызывает TestFalse(TEXT("MessageIds with different Id should not be equal"), MessageId == MessageIdDifferentIndex)
```

<a id="sym-204230"></a>

## END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 184 · function

```
END_DEFINE_SPEC::__anonb905cc4f0a02::__anonb905cc4f0d02
```

Лямбда AST · строки 184–189

```
183 Захват лямбды — [this]
185 Объявляет — FMessageId MessageIdDifferentType = MakeMessageId(1);
186 Записывает в MessageIdDifferentType.Type значение TEXT("OtherType")
187 Вызывает TestFalse(TEXT("MessageIds with different Type should not be equal"), MessageId == MessageIdDifferentType)
```

<a id="sym-204231"></a>

## END_DEFINE_SPEC::__anonb905cc4f0e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 193 · function

```
END_DEFINE_SPEC::__anonb905cc4f0e02
```

Лямбда AST · строки 193–213

```
192 Захват лямбды — [this]
194 Вызывает It("produces same hash for same MessageId", [this] { FMessageId MessageIdSame = MakeMessageId(1); const uint32 Hash = GetTypeHash(MessageId); const uint32 HashSame = GetTypeHash(MessageIdSame); TestEqual(TEXT("Same MessageId value should produce same hash"), Hash, HashSame); })
203 Вызывает It("produces different hash for different MessageId", [this] { FMessageId MessageIdDifferent = MakeMessageId(2); const uint32 Hash = GetTypeHash(MessageId); const uint32 HashDifferent = GetTypeHash(MessageIdDifferent); TestNotEqual(TEXT("Different MessageId value should produce different hash"), Hash, HashDifferent); })
```

<a id="sym-204232"></a>

## END_DEFINE_SPEC::__anonb905cc4f0e02::__anonb905cc4f0f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 195 · function

```
END_DEFINE_SPEC::__anonb905cc4f0e02::__anonb905cc4f0f02
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — [this]
196 Объявляет — FMessageId MessageIdSame = MakeMessageId(1);
198 Объявляет — const uint32 Hash = GetTypeHash(MessageId);
199 Объявляет — const uint32 HashSame = GetTypeHash(MessageIdSame);
201 Вызывает TestEqual(TEXT("Same MessageId value should produce same hash"), Hash, HashSame)
```

<a id="sym-204233"></a>

## END_DEFINE_SPEC::__anonb905cc4f0e02::__anonb905cc4f1002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 204 · function

```
END_DEFINE_SPEC::__anonb905cc4f0e02::__anonb905cc4f1002
```

Лямбда AST · строки 204–212

```
203 Захват лямбды — [this]
205 Объявляет — FMessageId MessageIdDifferent = MakeMessageId(2);
207 Объявляет — const uint32 Hash = GetTypeHash(MessageId);
208 Объявляет — const uint32 HashDifferent = GetTypeHash(MessageIdDifferent);
210 Вызывает TestNotEqual(TEXT("Different MessageId value should produce different hash"), Hash, HashDifferent)
```

<a id="sym-204234"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 219 · function

```
END_DEFINE_SPEC(AIAssistantTypesConversationId)
```

Границы Ctags · строки 219–268

```
223 Вызывает BeforeEach([this] { ConversationId = MakeConversationId(1); })
228 Вызывает Describe("Equality operator", [this] { It("returns true when the object is identical", [this] { FConversationId ConversationIdSame = MakeConversationId(1); TestTrue(TEXT("ConversationIds with same Id should be equal"), ConversationId == ConversationIdSame); }); It("returns false when the Id is different", [this] { FConversationId ConversationIdDifferent = MakeConversationId(2); TestFalse(TEXT("ConversationIds with different Id should not be equal"), ConversationId == ConversationIdDifferent); }); })
245 Вызывает Describe("hash function", [this] { It("produces same hash for same ConversationId", [this] { FConversationId ConversationIdSame = MakeConversationId(1); const uint32 Hash = GetTypeHash(ConversationId); const uint32 HashSame = GetTypeHash(ConversationIdSame); TestEqual(TEXT("Same ConversationId value should produce same hash"), Hash, HashSame); }); It("produces different hash for different ConversationId", [this] { FConversationId ConversationIdDifferent = MakeConversationId(2); const uint32 Hash = GetTypeHash(ConversationId); const uint32 HashDifferent = GetTypeHash(ConversationIdDifferent); TestNotEqual(TEXT("Different ConversationId value should produce different hash"), Hash, HashDifferent); }); })
```

<a id="sym-204235"></a>

## END_DEFINE_SPEC::__anonb905cc4f1102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 224 · function

```
END_DEFINE_SPEC::__anonb905cc4f1102
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — [this]
225 Записывает в ConversationId значение MakeConversationId(1)
```

<a id="sym-204236"></a>

## END_DEFINE_SPEC::__anonb905cc4f1202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 229 · function

```
END_DEFINE_SPEC::__anonb905cc4f1202
```

Лямбда AST · строки 229–243

```
228 Захват лямбды — [this]
230 Вызывает It("returns true when the object is identical", [this] { FConversationId ConversationIdSame = MakeConversationId(1); TestTrue(TEXT("ConversationIds with same Id should be equal"), ConversationId == ConversationIdSame); })
237 Вызывает It("returns false when the Id is different", [this] { FConversationId ConversationIdDifferent = MakeConversationId(2); TestFalse(TEXT("ConversationIds with different Id should not be equal"), ConversationId == ConversationIdDifferent); })
```

<a id="sym-204237"></a>

## END_DEFINE_SPEC::__anonb905cc4f1202::__anonb905cc4f1302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 231 · function

```
END_DEFINE_SPEC::__anonb905cc4f1202::__anonb905cc4f1302
```

Лямбда AST · строки 231–235

```
230 Захват лямбды — [this]
232 Объявляет — FConversationId ConversationIdSame = MakeConversationId(1);
233 Вызывает TestTrue(TEXT("ConversationIds with same Id should be equal"), ConversationId == ConversationIdSame)
```

<a id="sym-204238"></a>

## END_DEFINE_SPEC::__anonb905cc4f1202::__anonb905cc4f1402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 238 · function

```
END_DEFINE_SPEC::__anonb905cc4f1202::__anonb905cc4f1402
```

Лямбда AST · строки 238–242

```
237 Захват лямбды — [this]
239 Объявляет — FConversationId ConversationIdDifferent = MakeConversationId(2);
240 Вызывает TestFalse(TEXT("ConversationIds with different Id should not be equal"), ConversationId == ConversationIdDifferent)
```

<a id="sym-204239"></a>

## END_DEFINE_SPEC::__anonb905cc4f1502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 246 · function

```
END_DEFINE_SPEC::__anonb905cc4f1502
```

Лямбда AST · строки 246–267

```
245 Захват лямбды — [this]
247 Вызывает It("produces same hash for same ConversationId", [this] { FConversationId ConversationIdSame = MakeConversationId(1); const uint32 Hash = GetTypeHash(ConversationId); const uint32 HashSame = GetTypeHash(ConversationIdSame); TestEqual(TEXT("Same ConversationId value should produce same hash"), Hash, HashSame); })
257 Вызывает It("produces different hash for different ConversationId", [this] { FConversationId ConversationIdDifferent = MakeConversationId(2); const uint32 Hash = GetTypeHash(ConversationId); const uint32 HashDifferent = GetTypeHash(ConversationIdDifferent); TestNotEqual(TEXT("Different ConversationId value should produce different hash"), Hash, HashDifferent); })
```

<a id="sym-204240"></a>

## END_DEFINE_SPEC::__anonb905cc4f1502::__anonb905cc4f1602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 248 · function

```
END_DEFINE_SPEC::__anonb905cc4f1502::__anonb905cc4f1602
```

Лямбда AST · строки 248–255

```
247 Захват лямбды — [this]
249 Объявляет — FConversationId ConversationIdSame = MakeConversationId(1);
251 Объявляет — const uint32 Hash = GetTypeHash(ConversationId);
252 Объявляет — const uint32 HashSame = GetTypeHash(ConversationIdSame);
254 Вызывает TestEqual(TEXT("Same ConversationId value should produce same hash"), Hash, HashSame)
```

<a id="sym-204241"></a>

## END_DEFINE_SPEC::__anonb905cc4f1502::__anonb905cc4f1702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 258 · function

```
END_DEFINE_SPEC::__anonb905cc4f1502::__anonb905cc4f1702
```

Лямбда AST · строки 258–266

```
257 Захват лямбды — [this]
259 Объявляет — FConversationId ConversationIdDifferent = MakeConversationId(2);
261 Объявляет — const uint32 Hash = GetTypeHash(ConversationId);
262 Объявляет — const uint32 HashDifferent = GetTypeHash(ConversationIdDifferent);
264 Вызывает TestNotEqual(TEXT("Different ConversationId value should produce different hash"), Hash, HashDifferent)
```

<a id="sym-204242"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 272 · function

```
AIAssistantTypesMessage,"AI.Assistant.Types.Message",AIAssistantTest::Flags END_DEFINE_SPEC(AIAssistantTypesMessage)
```

Границы Ctags · строки 272–333

```
276 Вызывает Describe(TEXT("messageRole deserialization"), [this] { It(TEXT("maps 'unknown' to EMessageRole::Unknown"), [this] { FMessage Message; const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"unknown","messageContent":[]})json")); (void)TestTrue(TEXT("FromJson succeeds"), bOk); (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown); }); It(TEXT("maps an unrecognized role string to EMessageRole::Unknown"), [this] { FMessage Message; const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"system","messageContent":[]})json")); (void)TestTrue(TEXT("FromJson succeeds"), bOk); (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown); }); })
297 Вызывает Describe(TEXT("messageContent contentType deserialization"), [this] { It(TEXT("maps 'unknown' contentType to EMessageContentType::Unknown"), [this] { FMessage Message; const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"unknown","content":{}}]})json"); const bool bOk = Message.FromJson(Json); (void)TestTrue(TEXT("FromJson succeeds"), bOk); if (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1)) { return; } (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown); (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>()); }); It(TEXT("maps an unrecognized contentType string to EMessageContentType::Unknown"), [this] { FMessage Message; const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"image","content":{}}]})json"); const bool bOk = Message.FromJson(Json); (void)TestTrue(TEXT("FromJson succeeds"), bOk); if (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1)) { return; } (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown); (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>()); }); })
```

<a id="sym-204243"></a>

## END_DEFINE_SPEC::__anonb905cc4f1802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 277 · function

```
END_DEFINE_SPEC::__anonb905cc4f1802
```

Лямбда AST · строки 277–295

```
276 Захват лямбды — [this]
278 Вызывает It(TEXT("maps 'unknown' to EMessageRole::Unknown"), [this] { FMessage Message; const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"unknown","messageContent":[]})json")); (void)TestTrue(TEXT("FromJson succeeds"), bOk); (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown); })
287 Вызывает It(TEXT("maps an unrecognized role string to EMessageRole::Unknown"), [this] { FMessage Message; const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"system","messageContent":[]})json")); (void)TestTrue(TEXT("FromJson succeeds"), bOk); (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown); })
```

<a id="sym-204244"></a>

## END_DEFINE_SPEC::__anonb905cc4f1802::__anonb905cc4f1902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 279 · function

```
END_DEFINE_SPEC::__anonb905cc4f1802::__anonb905cc4f1902
```

Лямбда AST · строки 279–285

```
278 Захват лямбды — [this]
280 Объявляет — FMessage Message;
281 Объявляет — const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"unknown","messageContent":[]})json"));
283 Операция — (void)TestTrue(TEXT("FromJson succeeds"), bOk)
284 Операция — (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown)
```

<a id="sym-204245"></a>

## END_DEFINE_SPEC::__anonb905cc4f1802::__anonb905cc4f1a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 288 · function

```
END_DEFINE_SPEC::__anonb905cc4f1802::__anonb905cc4f1a02
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [this]
289 Объявляет — FMessage Message;
290 Объявляет — const bool bOk = Message.FromJson( TEXT(R"json({"messageRole":"system","messageContent":[]})json"));
292 Операция — (void)TestTrue(TEXT("FromJson succeeds"), bOk)
293 Операция — (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::Unknown)
```

<a id="sym-204246"></a>

## END_DEFINE_SPEC::__anonb905cc4f1b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 298 · function

```
END_DEFINE_SPEC::__anonb905cc4f1b02
```

Лямбда AST · строки 298–332

```
297 Захват лямбды — [this]
299 Вызывает It(TEXT("maps 'unknown' contentType to EMessageContentType::Unknown"), [this] { FMessage Message; const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"unknown","content":{}}]})json"); const bool bOk = Message.FromJson(Json); (void)TestTrue(TEXT("FromJson succeeds"), bOk); if (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1)) { return; } (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown); (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>()); })
316 Вызывает It(TEXT("maps an unrecognized contentType string to EMessageContentType::Unknown"), [this] { FMessage Message; const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"image","content":{}}]})json"); const bool bOk = Message.FromJson(Json); (void)TestTrue(TEXT("FromJson succeeds"), bOk); if (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1)) { return; } (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown); (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>()); })
```

<a id="sym-204247"></a>

## END_DEFINE_SPEC::__anonb905cc4f1b02::__anonb905cc4f1c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 300 · function

```
END_DEFINE_SPEC::__anonb905cc4f1b02::__anonb905cc4f1c02
```

Лямбда AST · строки 300–314

```
299 Захват лямбды — [this]
301 Объявляет — FMessage Message;
302 Объявляет — const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"unknown","content":{}}]})json");
304 Объявляет — const bool bOk = Message.FromJson(Json);
305 Операция — (void)TestTrue(TEXT("FromJson succeeds"), bOk)
306 Если (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1))
308   Завершает вызов без значения
310 Операция — (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown)
312 Операция — (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>())
```

<a id="sym-204248"></a>

## END_DEFINE_SPEC::__anonb905cc4f1b02::__anonb905cc4f1d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 317 · function

```
END_DEFINE_SPEC::__anonb905cc4f1b02::__anonb905cc4f1d02
```

Лямбда AST · строки 317–331

```
316 Захват лямбды — [this]
318 Объявляет — FMessage Message;
319 Объявляет — const TCHAR* Json = TEXT( R"json({"messageRole":"user","messageContent":[{"contentType":"image","content":{}}]})json");
321 Объявляет — const bool bOk = Message.FromJson(Json);
322 Операция — (void)TestTrue(TEXT("FromJson succeeds"), bOk)
323 Если (!TestEqual(TEXT("ContentCount"), Message.MessageContent.Num(), 1))
325   Завершает вызов без значения
327 Операция — (void)TestEqual(TEXT("ContentType"), Message.MessageContent[0].ContentType, EMessageContentType::Unknown)
329 Операция — (void)TestTrue(TEXT("HoldsUnknownContent"), Message.MessageContent[0].Content.IsType<FUnknownMessageContent>())
```

<a id="sym-204249"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 337 · function

```
AIAssistantTypesPendingFileMetadata,"AI.Assistant.Types.PendingFileMetadata",AIAssistantTest::Flags END_DEFINE_SPEC(AIAssistantTypesPendingFileMetadata)
```

Границы Ctags · строки 337–424

```
341 Вызывает Describe("JSON Serialization", [this] { It("serializes all fields correctly", [this] { FPendingFileMetadata Metadata; Metadata.DisplayName = TEXT("main.cpp"); Metadata.FullPath = TEXT("/src/main.cpp"); Metadata.Status = EPendingFileStatus::Modified; const FString Json = Metadata.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } FString DisplayName, FullPath, Status; if (!TestTrue(TEXT("displayName exists"), Object->TryGetStringField(TEXT("displayName"), DisplayName)) || !TestTrue(TEXT("fullPath exists"), Object->TryGetStringField(TEXT("fullPath"), FullPath)) || !TestTrue(TEXT("status exists"), Object->TryGetStringField(TEXT("status"), Status))) { return; } TestEqual(TEXT("displayName"), DisplayName, TEXT("main.cpp")); TestEqual(TEXT("fullPath"), FullPath, TEXT("/src/main.cpp")); TestEqual(TEXT("status"), Status, TEXT("modified")); }); It("serializes optional originalPath when set", [this] { FPendingFileMetadata Metadata; Metadata.DisplayName = TEXT("config.json"); Metadata.FullPath = TEXT("/new/config.json"); Metadata.Status = EPendingFileStatus::Moved; Metadata.OriginalPath = TEXT("/old/config.json"); const FString Json = Metadata.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } TestEqual(TEXT("status"), Object->GetStringField(TEXT("status")), TEXT("moved")); FString OriginalPath; if (!TestTrue(TEXT("originalPath exists"), Object->TryGetStringField(TEXT("originalPath"), OriginalPath))) { return; } TestEqual(TEXT("originalPath"), OriginalPath, TEXT("/old/config.json")); }); It("parses all status values correctly", [this] { auto TestStatus = [this](const TCHAR* StatusStr, EPendingFileStatus ExpectedStatus) { const FString Input = FString::Printf( TEXT(R"json({"displayName":"test","fullPath":"/test","status":"%s"})json"), StatusStr); FPendingFileMetadata Metadata; if (!TestTrue(FString::Printf(TEXT("FromJson should succeed for %s"), StatusStr), Metadata.FromJson(Input))) { return; } TestEqual(FString::Printf(TEXT("Status should be %s"), StatusStr), Metadata.Status, ExpectedStatus); }; TestStatus(TEXT("added"), EPendingFileStatus::Added); TestStatus(TEXT("removed"), EPendingFileStatus::Removed); TestStatus(TEXT("modified"), EPendingFileStatus::Modified); TestStatus(TEXT("moved"), EPendingFileStatus::Moved); }); })
```

<a id="sym-204250"></a>

## END_DEFINE_SPEC::__anonb905cc4f1e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 342 · function

```
END_DEFINE_SPEC::__anonb905cc4f1e02
```

Лямбда AST · строки 342–423

```
341 Захват лямбды — [this]
343 Вызывает It("serializes all fields correctly", [this] { FPendingFileMetadata Metadata; Metadata.DisplayName = TEXT("main.cpp"); Metadata.FullPath = TEXT("/src/main.cpp"); Metadata.Status = EPendingFileStatus::Modified; const FString Json = Metadata.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } FString DisplayName, FullPath, Status; if (!TestTrue(TEXT("displayName exists"), Object->TryGetStringField(TEXT("displayName"), DisplayName)) || !TestTrue(TEXT("fullPath exists"), Object->TryGetStringField(TEXT("fullPath"), FullPath)) || !TestTrue(TEXT("status exists"), Object->TryGetStringField(TEXT("status"), Status))) { return; } TestEqual(TEXT("displayName"), DisplayName, TEXT("main.cpp")); TestEqual(TEXT("fullPath"), FullPath, TEXT("/src/main.cpp")); TestEqual(TEXT("status"), Status, TEXT("modified")); })
374 Вызывает It("serializes optional originalPath when set", [this] { FPendingFileMetadata Metadata; Metadata.DisplayName = TEXT("config.json"); Metadata.FullPath = TEXT("/new/config.json"); Metadata.Status = EPendingFileStatus::Moved; Metadata.OriginalPath = TEXT("/old/config.json"); const FString Json = Metadata.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } TestEqual(TEXT("status"), Object->GetStringField(TEXT("status")), TEXT("moved")); FString OriginalPath; if (!TestTrue(TEXT("originalPath exists"), Object->TryGetStringField(TEXT("originalPath"), OriginalPath))) { return; } TestEqual(TEXT("originalPath"), OriginalPath, TEXT("/old/config.json")); })
401 Вызывает It("parses all status values correctly", [this] { auto TestStatus = [this](const TCHAR* StatusStr, EPendingFileStatus ExpectedStatus) { const FString Input = FString::Printf( TEXT(R"json({"displayName":"test","fullPath":"/test","status":"%s"})json"), StatusStr); FPendingFileMetadata Metadata; if (!TestTrue(FString::Printf(TEXT("FromJson should succeed for %s"), StatusStr), Metadata.FromJson(Input))) { return; } TestEqual(FString::Printf(TEXT("Status should be %s"), StatusStr), Metadata.Status, ExpectedStatus); }; TestStatus(TEXT("added"), EPendingFileStatus::Added); TestStatus(TEXT("removed"), EPendingFileStatus::Removed); TestStatus(TEXT("modified"), EPendingFileStatus::Modified); TestStatus(TEXT("moved"), EPendingFileStatus::Moved); })
```

<a id="sym-204251"></a>

## END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f1f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 344 · function

```
END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f1f02
```

Лямбда AST · строки 344–372

```
343 Захват лямбды — [this]
345 Объявляет — FPendingFileMetadata Metadata;
346 Записывает в Metadata.DisplayName значение TEXT("main.cpp")
347 Записывает в Metadata.FullPath значение TEXT("/src/main.cpp")
348 Записывает в Metadata.Status значение EPendingFileStatus::Modified
350 Объявляет — const FString Json = Metadata.ToJson(false);
351 Объявляет — TSharedPtr<FJsonObject> Object;
352 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json);
353 Если (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
356   Завершает вызов без значения
359 Объявляет — FString DisplayName, FullPath, Status;
360 Если (!TestTrue(TEXT("displayName exists"), Object->TryGetStringField(TEXT("displayName"), DisplayName)) || !TestTrue(TEXT("fullPath exists"), Object->TryGetStringField(TEXT("fullPath"), FullPath)) || !TestTrue(TEXT("status exists"), Object->TryGetStringField(TEXT("status"), Status)))
367   Завершает вызов без значения
369 Вызывает TestEqual(TEXT("displayName"), DisplayName, TEXT("main.cpp"))
370 Вызывает TestEqual(TEXT("fullPath"), FullPath, TEXT("/src/main.cpp"))
371 Вызывает TestEqual(TEXT("status"), Status, TEXT("modified"))
```

<a id="sym-204252"></a>

## END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 375 · function

```
END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2002
```

Лямбда AST · строки 375–399

```
374 Захват лямбды — [this]
376 Объявляет — FPendingFileMetadata Metadata;
377 Записывает в Metadata.DisplayName значение TEXT("config.json")
378 Записывает в Metadata.FullPath значение TEXT("/new/config.json")
379 Записывает в Metadata.Status значение EPendingFileStatus::Moved
380 Записывает в Metadata.OriginalPath значение TEXT("/old/config.json")
382 Объявляет — const FString Json = Metadata.ToJson(false);
383 Объявляет — TSharedPtr<FJsonObject> Object;
384 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json);
385 Если (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
388   Завершает вызов без значения
391 Вызывает TestEqual(TEXT("status"), Object->GetStringField(TEXT("status")), TEXT("moved"))
392 Объявляет — FString OriginalPath;
393 Если (!TestTrue(TEXT("originalPath exists"), Object->TryGetStringField(TEXT("originalPath"), OriginalPath)))
396   Завершает вызов без значения
398 Вызывает TestEqual(TEXT("originalPath"), OriginalPath, TEXT("/old/config.json"))
```

<a id="sym-204253"></a>

## END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 402 · function

```
END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2102
```

Лямбда AST · строки 402–422

```
401 Захват лямбды — [this]
403 Объявляет — auto TestStatus = [this](const TCHAR* StatusStr, EPendingFileStatus ExpectedStatus) { const FString Input = FString::Printf( TEXT(R"json({"displayName":"test","fullPath":"/test","status":"%s"})json"), StatusStr); FPendingFileMetadata Metadata; if (!TestTrue(FString::Printf(TEXT("FromJson should succeed for %s"), StatusStr), Metadata.FromJson(Input))) { return; } TestEqual(FString::Printf(TEXT("Status should be %s"), StatusStr), Metadata.Status, ExpectedStatus); };
418 Вызывает TestStatus(TEXT("added"), EPendingFileStatus::Added)
419 Вызывает TestStatus(TEXT("removed"), EPendingFileStatus::Removed)
420 Вызывает TestStatus(TEXT("modified"), EPendingFileStatus::Modified)
421 Вызывает TestStatus(TEXT("moved"), EPendingFileStatus::Moved)
```

<a id="sym-204254"></a>

## END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2102::__anonb905cc4f2202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 404 · function

```
END_DEFINE_SPEC::__anonb905cc4f1e02::__anonb905cc4f2102::__anonb905cc4f2202(const TCHAR* StatusStr, EPendingFileStatus ExpectedStatus)
```

Лямбда AST · строки 404–416

```
403 Захват лямбды — [this]
405 Объявляет — const FString Input = FString::Printf( TEXT(R"json({"displayName":"test","fullPath":"/test","status":"%s"})json"), StatusStr);
408 Объявляет — FPendingFileMetadata Metadata;
409 Если (!TestTrue(FString::Printf(TEXT("FromJson should succeed for %s"), StatusStr), Metadata.FromJson(Input)))
412   Завершает вызов без значения
414 Вызывает TestEqual(FString::Printf(TEXT("Status should be %s"), StatusStr), Metadata.Status, ExpectedStatus)
```

<a id="sym-204255"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 428 · function

```
AIAssistantTypesUpdatePendingFileListOptions,"AI.Assistant.Types.UpdatePendingFileListOptions",AIAssistantTest::Flags END_DEFINE_SPEC(AIAssistantTypesUpdatePendingFileListOptions)
```

Границы Ctags · строки 428–500

```
432 Вызывает Describe("JSON Serialization", [this] { It("serializes with conversationId when set", [this] { FUpdatePendingFileListOptions Options; Options.ConversationId.Emplace(); Options.ConversationId->Id = TEXT("conv-123"); Options.ConversationId->Type = TEXT("ConversationId"); FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("test.cpp"); File.FullPath = TEXT("/src/test.cpp"); File.Status = EPendingFileStatus::Added; const FString Json = Options.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonObject>* ConvIdObj; if (!TestTrue(TEXT("conversationId exists"), Object->TryGetObjectField(TEXT("conversationId"), ConvIdObj))) { return; } TestEqual(TEXT("conversationId.id"), (*ConvIdObj)->GetStringField(TEXT("id")), TEXT("conv-123")); const TArray<TSharedPtr<FJsonValue>>* FilesArray; if (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray))) { return; } TestEqual(TEXT("files count"), FilesArray->Num(), 1); }); It("serializes without conversationId when not set", [this] { FUpdatePendingFileListOptions Options; // ConversationId not set FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("test.cpp"); File.FullPath = TEXT("/src/test.cpp"); File.Status = EPendingFileStatus::Removed; const FString Json = Options.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } TestFalse(TEXT("conversationId should not exist"), Object->HasField(TEXT("conversationId"))); const TArray<TSharedPtr<FJsonValue>>* FilesArray; if (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray))) { return; } TestEqual(TEXT("files count"), FilesArray->Num(), 1); }); })
```

<a id="sym-204256"></a>

## END_DEFINE_SPEC::__anonb905cc4f2302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 433 · function

```
END_DEFINE_SPEC::__anonb905cc4f2302
```

Лямбда AST · строки 433–499

```
432 Захват лямбды — [this]
434 Вызывает It("serializes with conversationId when set", [this] { FUpdatePendingFileListOptions Options; Options.ConversationId.Emplace(); Options.ConversationId->Id = TEXT("conv-123"); Options.ConversationId->Type = TEXT("ConversationId"); FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("test.cpp"); File.FullPath = TEXT("/src/test.cpp"); File.Status = EPendingFileStatus::Added; const FString Json = Options.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } const TSharedPtr<FJsonObject>* ConvIdObj; if (!TestTrue(TEXT("conversationId exists"), Object->TryGetObjectField(TEXT("conversationId"), ConvIdObj))) { return; } TestEqual(TEXT("conversationId.id"), (*ConvIdObj)->GetStringField(TEXT("id")), TEXT("conv-123")); const TArray<TSharedPtr<FJsonValue>>* FilesArray; if (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray))) { return; } TestEqual(TEXT("files count"), FilesArray->Num(), 1); })
471 Вызывает It("serializes without conversationId when not set", [this] { FUpdatePendingFileListOptions Options; // ConversationId not set FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("test.cpp"); File.FullPath = TEXT("/src/test.cpp"); File.Status = EPendingFileStatus::Removed; const FString Json = Options.ToJson(false); TSharedPtr<FJsonObject> Object; const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json); if (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid())) { return; } TestFalse(TEXT("conversationId should not exist"), Object->HasField(TEXT("conversationId"))); const TArray<TSharedPtr<FJsonValue>>* FilesArray; if (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray))) { return; } TestEqual(TEXT("files count"), FilesArray->Num(), 1); })
```

<a id="sym-204257"></a>

## END_DEFINE_SPEC::__anonb905cc4f2302::__anonb905cc4f2402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 435 · function

```
END_DEFINE_SPEC::__anonb905cc4f2302::__anonb905cc4f2402
```

Лямбда AST · строки 435–469

```
434 Захват лямбды — [this]
436 Объявляет — FUpdatePendingFileListOptions Options;
437 Вызывает Options.ConversationId.Emplace()
438 Записывает в Options.ConversationId->Id значение TEXT("conv-123")
439 Записывает в Options.ConversationId->Type значение TEXT("ConversationId")
441 Объявляет — FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef();
442 Записывает в File.DisplayName значение TEXT("test.cpp")
443 Записывает в File.FullPath значение TEXT("/src/test.cpp")
444 Записывает в File.Status значение EPendingFileStatus::Added
446 Объявляет — const FString Json = Options.ToJson(false);
447 Объявляет — TSharedPtr<FJsonObject> Object;
448 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json);
449 Если (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
452   Завершает вызов без значения
455 Объявляет — const TSharedPtr<FJsonObject>* ConvIdObj;
456 Если (!TestTrue(TEXT("conversationId exists"), Object->TryGetObjectField(TEXT("conversationId"), ConvIdObj)))
459   Завершает вызов без значения
461 Вызывает TestEqual(TEXT("conversationId.id"), (*ConvIdObj)->GetStringField(TEXT("id")), TEXT("conv-123"))
463 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FilesArray;
464 Если (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray)))
466   Завершает вызов без значения
468 Вызывает TestEqual(TEXT("files count"), FilesArray->Num(), 1)
```

<a id="sym-204258"></a>

## END_DEFINE_SPEC::__anonb905cc4f2302::__anonb905cc4f2502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantTypesTest.cpp, строка 472 · function

```
END_DEFINE_SPEC::__anonb905cc4f2302::__anonb905cc4f2502
```

Лямбда AST · строки 472–498

```
471 Захват лямбды — [this]
473 Объявляет — FUpdatePendingFileListOptions Options;
476 Объявляет — FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef();
477 Записывает в File.DisplayName значение TEXT("test.cpp")
478 Записывает в File.FullPath значение TEXT("/src/test.cpp")
479 Записывает в File.Status значение EPendingFileStatus::Removed
481 Объявляет — const FString Json = Options.ToJson(false);
482 Объявляет — TSharedPtr<FJsonObject> Object;
483 Объявляет — const TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Json);
484 Если (!TestTrue(TEXT("Should parse as valid JSON"), FJsonSerializer::Deserialize(Reader, Object) && Object.IsValid()))
487   Завершает вызов без значения
490 Вызывает TestFalse(TEXT("conversationId should not exist"), Object->HasField(TEXT("conversationId")))
492 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FilesArray;
493 Если (!TestTrue(TEXT("files array exists"), Object->TryGetArrayField(TEXT("files"), FilesArray)))
495   Завершает вызов без значения
497 Вызывает TestEqual(TEXT("files count"), FilesArray->Num(), 1)
```

<a id="sym-204259"></a>

## UE::AIAssistant::FindUefnModeConsoleVariable

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.cpp, строка 9 · function

```
IConsoleVariable * UE::AIAssistant::FindUefnModeConsoleVariable()
```

AST · строки 9–12

```
11 Возвращает IConsoleManager::Get().FindConsoleVariable(*UefnModeConsoleVariableName)
```

<a id="sym-204260"></a>

## UE::AIAssistant::IsUefnMode

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.cpp, строка 14 · function

```
bool UE::AIAssistant::IsUefnMode()
```

AST · строки 14–18

```
16 Объявляет — auto* UefnModeConsoleVariable = FindUefnModeConsoleVariable();
17 Возвращает UefnModeConsoleVariable ? UefnModeConsoleVariable->GetBool() : false
```

<a id="sym-204261"></a>

## UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::ScopedUefnModeConsoleVariableRestorer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.cpp, строка 20 · function

```
UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::ScopedUefnModeConsoleVariableRestorer()
```

AST · строки 20–27

```
22 Объявляет — auto* UefnModeConsoleVariable = FindUefnModeConsoleVariable();
23 Если (UefnModeConsoleVariable)
25   Вызывает bPreviousValue.Emplace(UefnModeConsoleVariable->GetBool())
```

<a id="sym-204262"></a>

## UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::~ScopedUefnModeConsoleVariableRestorer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.cpp, строка 29 · function

```
UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::~ScopedUefnModeConsoleVariableRestorer()
```

AST · строки 29–35

```
31 Если (bPreviousValue.IsSet())
33   Вызывает FindUefnModeConsoleVariable()->Set(bPreviousValue.GetValue())
```

<a id="sym-204263"></a>

## UE::AIAssistant::FindUefnModeConsoleVariable

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.h, строка 13 · prototype

```
IConsoleVariable * UE::AIAssistant::FindUefnModeConsoleVariable()
```

[Разбор связанной реализации](symbols-0205.md#sym-204259)

Комментарий исходника

```
Find the console variable that configures the UE/UEFN mode.
```

<a id="sym-204264"></a>

## UE::AIAssistant::IsUefnMode

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.h, строка 16 · prototype

```
bool UE::AIAssistant::IsUefnMode()
```

[Разбор связанной реализации](symbols-0205.md#sym-204260)

Комментарий исходника

```
Get whether UEFN mode is enabled.
```

<a id="sym-204265"></a>

## UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::ScopedUefnModeConsoleVariableRestorer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.h, строка 25 · prototype

```
UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::ScopedUefnModeConsoleVariableRestorer()
```

[Разбор связанной реализации](symbols-0205.md#sym-204261)

<a id="sym-204266"></a>

## UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::~ScopedUefnModeConsoleVariableRestorer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantUefnModeConsoleVar.h, строка 26 · prototype

```
UE::AIAssistant::ScopedUefnModeConsoleVariableRestorer::~ScopedUefnModeConsoleVariableRestorer()
```

[Разбор связанной реализации](symbols-0205.md#sym-204262)

<a id="sym-204267"></a>

## UE::AIAssistant::FFakeWebApiContainer::FFakeWebApiContainer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 25 · function

```
UE::AIAssistant::FFakeWebApiContainer::FFakeWebApiContainer()
```

AST · строки 25–26

```
25 Инициализирует — : WebApi(WebJavaScriptExecutor, WebJavaScriptDelegateBinder, UnbindDelegate)
26 Пустое тело функции.
```

<a id="sym-204268"></a>

## UE::AIAssistant::FFakeWebApiContainer::operator *

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 33 · function

```
FFakeWebApi & UE::AIAssistant::FFakeWebApiContainer::operator *()
```

Границы Ctags · строки 33–33

```
33 Возвращает WebApi
```

<a id="sym-204269"></a>

## UE::AIAssistant::FFakeWebApiContainer::operator ->

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 34 · function

```
FFakeWebApi * UE::AIAssistant::FFakeWebApiContainer::operator ->()
```

Применяет унарный оператор & к WebApi и возвращает результат.

AST · строки 34–34

```
34 Возвращает &WebApi
```

<a id="sym-204270"></a>

## UE::AIAssistant::FWebApiAccessor::FormatFunctionCall

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 40 · function

```
FString UE::AIAssistant::FWebApiAccessor::FormatFunctionCall(FWebApi & WebApi,const TCHAR * InstanceName,const TCHAR * FunctionName,const TCHAR * Arguments=TEXT (""),const FString & HandlerId=FString ())
```

Возвращает результат WebApi.FormatFunctionCall с аргументами InstanceName, FunctionName, Arguments, HandlerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–46

```
45 Возвращает WebApi.FormatFunctionCall(InstanceName, FunctionName, Arguments, HandlerId)
```

<a id="sym-204271"></a>

## UE::AIAssistant::FWebApiAccessor::FormatFunctionCallback

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 48 · function

```
FString UE::AIAssistant::FWebApiAccessor::FormatFunctionCallback(FWebApi & WebApi,const FString & HandlerId)
```

Возвращает результат WebApi.FormatFunctionCallback с аргументами HandlerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает WebApi.FormatFunctionCallback(HandlerId)
```

<a id="sym-204272"></a>

## UE::AIAssistant::FWebApiAccessor::FormatResultAndErrorHandlers

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 53 · function

```
TPair<FString,FString> UE::AIAssistant::FWebApiAccessor::FormatResultAndErrorHandlers(FWebApi & WebApi,const FString & HandlerId)
```

Возвращает результат WebApi.FormatResultAndErrorHandlers с аргументами HandlerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–57

```
56 Возвращает WebApi.FormatResultAndErrorHandlers(HandlerId)
```

<a id="sym-204273"></a>

## UE::AIAssistant::FWebApiAccessor::GetJavaScriptResultDelegate

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 59 · function

```
UAIAssistantWebJavaScriptResultDelegate & UE::AIAssistant::FWebApiAccessor::GetJavaScriptResultDelegate(FWebApi & WebApi)
```

Границы Ctags · строки 59–63

```
62 Возвращает *WebApi.WebJavaScriptResultDelegate
```

<a id="sym-204274"></a>

## UE::AIAssistant::FWebApiAccessor::GetConvertErrorToString

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 65 · function

```
const FString & UE::AIAssistant::FWebApiAccessor::GetConvertErrorToString()
```

Границы Ctags · строки 65–68

```
67 Возвращает FWebApi::ConvertErrorToString
```

<a id="sym-204275"></a>

## UE::AIAssistant::FWebApiAccessor::GetWebApiAvailableFunction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 70 · function

```
const FString & UE::AIAssistant::FWebApiAccessor::GetWebApiAvailableFunction()
```

Границы Ctags · строки 70–73

```
72 Возвращает FWebApi::WebApiAvailableFunction
```

<a id="sym-204276"></a>

## FAIAssistantWebApiTestFormatFunctionCallGlobalNoArgs::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 82 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallGlobalNoArgs::RunTest(const FString & UnusedParameters)
```

AST · строки 82–101

```
84 Объявляет — FFakeWebApiContainer WebApi;
85 Возвращает TestEqual( TEXT("FormatFunctionCallGlobalNoArgs"), FWebApiAccessor::FormatFunctionCall(*WebApi, nullptr, TEXT("test"), TEXT("")), TEXT(R"js(
try {
  Promise.resolve(test()).then(
    (result) => {
      
    },
    (error) => {
      
    });
} catch (error) {
  
}
)js"))
```

<a id="sym-204277"></a>

## FAIAssistantWebApiTestFormatFunctionCallNoArgs::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 108 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallNoArgs::RunTest(const FString & UnusedParameters)
```

AST · строки 108–127

```
110 Объявляет — FFakeWebApiContainer WebApi;
111 Возвращает TestEqual( TEXT("FormatFunctionCallNoArgs"), FWebApiAccessor::FormatFunctionCall(*WebApi, TEXT("window.eda"), TEXT("test"), TEXT("")), TEXT(R"js(
try {
  Promise.resolve(window.eda.test()).then(
    (result) => {
      
    },
    (error) => {
      
    });
} catch (error) {
  
}
)js"))
```

<a id="sym-204278"></a>

## FAIAssistantWebApiTestFormatFunctionCallWithArgs::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 134 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallWithArgs::RunTest(const FString & UnusedParameters)
```

AST · строки 134–154

```
136 Объявляет — FFakeWebApiContainer WebApi;
137 Возвращает TestEqual( TEXT("FormatFunctionCallWithArgs"), FWebApiAccessor::FormatFunctionCall( *WebApi, TEXT("window.eda"), TEXT("test"), TEXT("{foo: 'bar'}")), TEXT(R"js(
try {
  Promise.resolve(window.eda.test({foo: 'bar'})).then(
    (result) => {
      
    },
    (error) => {
      
    });
} catch (error) {
  
}
)js"))
```

<a id="sym-204279"></a>

## FAIAssistantWebApiTestFormatResultAndErrorHandlers::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 161 · function

```
bool FAIAssistantWebApiTestFormatResultAndErrorHandlers::RunTest(const FString & UnusedParameters)
```

AST · строки 161–181

```
164 Объявляет — FFakeWebApiContainer WebApi;
165 Объявляет — const FString FakeHandlerId = TEXT("foobar");
166 Объявляет — const auto Handlers = FWebApiAccessor::FormatResultAndErrorHandlers(*WebApi, FakeHandlerId);
167 Объявляет — const auto& JavaScriptResultDelegate = FWebApiAccessor::GetJavaScriptResultDelegate(*WebApi);
168 Операция — (void)TestEqual( TEXT("ResultHandler"), Handlers.Key, FString::Format( *JavaScriptResultDelegate.FormatJavaScriptHandler(FakeHandlerId), { TEXT("result"), TEXT("false") }))
174 Операция — (void)TestEqual( TEXT("ErrorHandler"), Handlers.Value, FString::Format( *JavaScriptResultDelegate.FormatJavaScriptHandler(FakeHandlerId), { *FWebApiAccessor::GetConvertErrorToString(), TEXT("true")}))
180 Возвращает true
```

<a id="sym-204280"></a>

## FAIAssistantWebApiTestFormatFunctionCallWithResultHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 188 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallWithResultHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 188–216

```
191 Объявляет — FFakeWebApiContainer WebApi;
192 Объявляет — const FString FakeHandlerId = TEXT("foobar");
193 Объявляет — const auto Handlers = FWebApiAccessor::FormatResultAndErrorHandlers(*WebApi, FakeHandlerId);
194 Возвращает TestEqual( TEXT("FormatFunctionCallWithResultHandler"), FWebApiAccessor::FormatFunctionCall( *WebApi, TEXT("window.eda"), TEXT("test"), TEXT(""), FakeHandlerId), FString::Format( TEXT(R"js(
try {
  Promise.resolve(window.eda.test()).then(
    (result) => {
      {HandleResult}
    },
    (error) => {
      {HandleError}
    });
} catch (error) {
  {HandleError}
}
)js"), { { TEXT("HandleResult"), *Handlers.Key }, { TEXT("HandleError"), *Handlers.Value }, }))
```

<a id="sym-204281"></a>

## FAIAssistantWebApiTestFormatFunctionCallback::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 223 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallback::RunTest(const FString & UnusedParameters)
```

AST · строки 223–234

```
225 Объявляет — FFakeWebApiContainer WebApi;
226 Возвращает TestEqual( TEXT("FormatFunctionCallback"), FWebApiAccessor::FormatFunctionCallback(*WebApi, TEXT("")), TEXT(R"js(
(result) => {
  
}
)js"))
```

<a id="sym-204282"></a>

## FAIAssistantWebApiTestFormatFunctionCallbackWithResultHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 242 · function

```
bool FAIAssistantWebApiTestFormatFunctionCallbackWithResultHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 242–261

```
245 Объявляет — FFakeWebApiContainer WebApi;
246 Объявляет — const FString FakeHandlerId = TEXT("foobar");
247 Объявляет — const auto Handlers = FWebApiAccessor::FormatResultAndErrorHandlers(*WebApi, FakeHandlerId);
248 Возвращает TestEqual( TEXT("FormatFunctionCallWithResultHandler"), FWebApiAccessor::FormatFunctionCallback(*WebApi, FakeHandlerId), FString::Format( TEXT(R"js(
(result) => {
  {HandleResult}
}
)js"), { { TEXT("HandleResult"), *Handlers.Key }, { TEXT("HandleError"), *Handlers.Value }, }))
```

<a id="sym-204283"></a>

## FAIAssistantWebApiTestIsAvailable::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 268 · function

```
bool FAIAssistantWebApiTestIsAvailable::RunTest(const FString & UnusedParameters)
```

AST · строки 268–278

```
270 Объявляет — FFakeWebApiContainer WebApi;
271 Объявляет — auto Result = WebApi->IsAvailable();
272 Объявляет — FWebApiBoolResult ExpectedResult;
273 Записывает в ExpectedResult.bValue значение true
274 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, TEXT(""), *FWebApiAccessor::GetWebApiAvailableFunction(), TEXT(""), Result, *ExpectedResult.ToJson(false), false)
```

<a id="sym-204284"></a>

## FAIAssistantWebApiTestCreateConversation::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 285 · function

```
bool FAIAssistantWebApiTestCreateConversation::RunTest(const FString & UnusedParameters)
```

AST · строки 285–291

```
287 Объявляет — FFakeWebApiContainer WebApi;
288 Объявляет — auto Result = WebApi->CreateConversation();
289 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("createConversation"), TEXT(""), Result, TEXT(""), false)
```

<a id="sym-204285"></a>

## END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 295 · function

```
END_DEFINE_SPEC(FAIAssistantWebApiTest)
```

Границы Ctags · строки 295–500

```
299 Вызывает Describe("GetConversation", [this] { It("passes the ConversationId to getConversation when supplied", [this] { FFakeWebApiContainer WebApi; TOptional<FConversationId> ConversationId = MakeConversationId(123); auto Result = WebApi->GetConversation(ConversationId); return WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json({"id":"Conversation123","type":"ConversationId"})json"), Result, *Conversation.ToJson(false), false); }); It("passes null to getConversation when the optional is a nullopt", [this] { FFakeWebApiContainer WebApi; TOptional<FConversationId> ConversationId; auto Result = WebApi->GetConversation(ConversationId); return WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json(null)json"), Result, *Conversation.ToJson(false), false); }); })
322 Вызывает Describe(TEXT("UnbindDelegate"), [this] { It(TEXT("Should cancel callbacks on broadcast"), [this] { FFakeWebApiContainer WebApi; auto Result = WebApi->CreateConversation(); WebApi.UnbindDelegate.Broadcast(); auto NothingOrError = Result.Consume(); if (!TestTrue(TEXT("HasError"), NothingOrError.HasError())) return; (void)TestEqual( TEXT("Canceled"), NothingOrError.GetError(), UAIAssistantWebJavaScriptResultDelegate::CanceledError); }); } )
338 Вызывает Describe("UpdatePendingFileList", [this] { It("calls updatePendingFileList with options", [this] { FFakeWebApiContainer WebApi; FUpdatePendingFileListOptions Options; Options.ConversationId.Emplace(); Options.ConversationId->Id = TEXT("conv-1"); Options.ConversationId->Type = TEXT("ConversationId"); FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("main.cpp"); File.FullPath = TEXT("/src/main.cpp"); File.Status = EPendingFileStatus::Modified; WebApi->UpdatePendingFileList(Options); TestTrue(TEXT("Expected updatePendingFileList call"), WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("updatePendingFileList"), *Options.ToJson(false)).IsValid()); }); })
360 Вызывает Describe("RegisterOnPendingFileDecision", [this] { It("registers callback without invoking", [this] { FFakeWebApiContainer WebApi; int CallCount = 0; auto Future = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false); TestEqual(TEXT("RegisterOnPendingFileDecision_NoCalls"), CallCount, 0); }); It("invokes callback with accepted decision", [this] { FFakeWebApiContainer WebApi; FString ActualConversationId; bool bActualAccepted = false; int CallCount = 0; auto Result = WebApi->RegisterOnPendingFileDecision( [&ActualConversationId, &bActualAccepted, &CallCount](FOnPendingFileDecisionOptions Options) { ActualConversationId = Options.ConversationId.Id; bActualAccepted = Options.bAccepted; CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } FString ExpectedConversationId = TEXT("conv-123"); WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-123", "type": "ConversationId" }, "accepted": true })js"), false); TestEqual( TEXT("RegisterOnPendingFileDecision_ConversationId"), ActualConversationId, ExpectedConversationId); TestTrue(TEXT("RegisterOnPendingFileDecision_Accepted"), bActualAccepted); TestEqual(TEXT("RegisterOnPendingFileDecision_CallCount"), CallCount, 1); }); It("invokes callback with rejected decision", [this] { FFakeWebApiContainer WebApi; bool bActualAccepted = true; auto Result = WebApi->RegisterOnPendingFileDecision( [&bActualAccepted](FOnPendingFileDecisionOptions Options) { bActualAccepted = Options.bAccepted; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": false })js"), false); TestFalse(TEXT("RegisterOnPendingFileDecision_Rejected"), bActualAccepted); }); It("unregisters via UnregisterOnPendingFileDecision", [this] { FFakeWebApiContainer WebApi; // Register a callback. int CallCount = 0; auto Result = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } auto& Registration = Result.Get().GetValue(); auto& CallbackHandle = Registration.Get<1>(); // Invoke callback once. WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": true })js"), false); // Unregister the callback. WebApi->UnregisterOnPendingFileDecision(Registration); if (!WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("unregisterOnPendingFileDecision"), *FString::Printf(TEXT("%s"), *CallbackHandle)).IsValid()) { return; } // Try to invoke callback again. WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-2", "type": "ConversationId" }, "accepted": false })js"), false); // Ensure callback was only called the first time. TestEqual(TEXT("UnregisterOnPendingFileDecision_CallCount"), CallCount, 1); }); })
```

<a id="sym-204286"></a>

## END_DEFINE_SPEC::__anon88420c720102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 300 · function

```
END_DEFINE_SPEC::__anon88420c720102
```

Лямбда AST · строки 300–320

```
299 Захват лямбды — [this]
301 Вызывает It("passes the ConversationId to getConversation when supplied", [this] { FFakeWebApiContainer WebApi; TOptional<FConversationId> ConversationId = MakeConversationId(123); auto Result = WebApi->GetConversation(ConversationId); return WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json({"id":"Conversation123","type":"ConversationId"})json"), Result, *Conversation.ToJson(false), false); })
311 Вызывает It("passes null to getConversation when the optional is a nullopt", [this] { FFakeWebApiContainer WebApi; TOptional<FConversationId> ConversationId; auto Result = WebApi->GetConversation(ConversationId); return WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json(null)json"), Result, *Conversation.ToJson(false), false); })
```

<a id="sym-204287"></a>

## END_DEFINE_SPEC::__anon88420c720102::__anon88420c720202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 302 · function

```
END_DEFINE_SPEC::__anon88420c720102::__anon88420c720202
```

Лямбда AST · строки 302–310

```
301 Захват лямбды — [this]
303 Объявляет — FFakeWebApiContainer WebApi;
304 Объявляет — TOptional<FConversationId> ConversationId = MakeConversationId(123);
305 Объявляет — auto Result = WebApi->GetConversation(ConversationId);
306 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json({"id":"Conversation123","type":"ConversationId"})json"), Result, *Conversation.ToJson(false), false)
```

<a id="sym-204288"></a>

## END_DEFINE_SPEC::__anon88420c720102::__anon88420c720302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 312 · function

```
END_DEFINE_SPEC::__anon88420c720102::__anon88420c720302
```

Лямбда AST · строки 312–319

```
311 Захват лямбды — [this]
313 Объявляет — FFakeWebApiContainer WebApi;
314 Объявляет — TOptional<FConversationId> ConversationId;
315 Объявляет — auto Result = WebApi->GetConversation(ConversationId);
316 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), TEXT(R"json(null)json"), Result, *Conversation.ToJson(false), false)
```

<a id="sym-204289"></a>

## END_DEFINE_SPEC::__anon88420c720402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 323 · function

```
END_DEFINE_SPEC::__anon88420c720402
```

Лямбда AST · строки 323–335

```
322 Захват лямбды — [this]
324 Вызывает It(TEXT("Should cancel callbacks on broadcast"), [this] { FFakeWebApiContainer WebApi; auto Result = WebApi->CreateConversation(); WebApi.UnbindDelegate.Broadcast(); auto NothingOrError = Result.Consume(); if (!TestTrue(TEXT("HasError"), NothingOrError.HasError())) return; (void)TestEqual( TEXT("Canceled"), NothingOrError.GetError(), UAIAssistantWebJavaScriptResultDelegate::CanceledError); })
```

<a id="sym-204290"></a>

## END_DEFINE_SPEC::__anon88420c720402::__anon88420c720502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 325 · function

```
END_DEFINE_SPEC::__anon88420c720402::__anon88420c720502
```

Лямбда AST · строки 325–334

```
324 Захват лямбды — [this]
326 Объявляет — FFakeWebApiContainer WebApi;
327 Объявляет — auto Result = WebApi->CreateConversation();
328 Вызывает WebApi.UnbindDelegate.Broadcast()
329 Объявляет — auto NothingOrError = Result.Consume();
330 Если (!TestTrue(TEXT("HasError"), NothingOrError.HasError()))
330   Завершает вызов без значения
331 Операция — (void)TestEqual( TEXT("Canceled"), NothingOrError.GetError(), UAIAssistantWebJavaScriptResultDelegate::CanceledError)
```

<a id="sym-204291"></a>

## END_DEFINE_SPEC::__anon88420c720602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 339 · function

```
END_DEFINE_SPEC::__anon88420c720602
```

Лямбда AST · строки 339–358

```
338 Захват лямбды — [this]
340 Вызывает It("calls updatePendingFileList with options", [this] { FFakeWebApiContainer WebApi; FUpdatePendingFileListOptions Options; Options.ConversationId.Emplace(); Options.ConversationId->Id = TEXT("conv-1"); Options.ConversationId->Type = TEXT("ConversationId"); FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef(); File.DisplayName = TEXT("main.cpp"); File.FullPath = TEXT("/src/main.cpp"); File.Status = EPendingFileStatus::Modified; WebApi->UpdatePendingFileList(Options); TestTrue(TEXT("Expected updatePendingFileList call"), WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("updatePendingFileList"), *Options.ToJson(false)).IsValid()); })
```

<a id="sym-204292"></a>

## END_DEFINE_SPEC::__anon88420c720602::__anon88420c720702

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 341 · function

```
END_DEFINE_SPEC::__anon88420c720602::__anon88420c720702
```

Лямбда AST · строки 341–357

```
340 Захват лямбды — [this]
342 Объявляет — FFakeWebApiContainer WebApi;
343 Объявляет — FUpdatePendingFileListOptions Options;
344 Вызывает Options.ConversationId.Emplace()
345 Записывает в Options.ConversationId->Id значение TEXT("conv-1")
346 Записывает в Options.ConversationId->Type значение TEXT("ConversationId")
348 Объявляет — FPendingFileMetadata& File = Options.Files.AddDefaulted_GetRef();
349 Записывает в File.DisplayName значение TEXT("main.cpp")
350 Записывает в File.FullPath значение TEXT("/src/main.cpp")
351 Записывает в File.Status значение EPendingFileStatus::Modified
353 Вызывает WebApi->UpdatePendingFileList(Options)
354 Вызывает TestTrue(TEXT("Expected updatePendingFileList call"), WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("updatePendingFileList"), *Options.ToJson(false)).IsValid())
```

<a id="sym-204293"></a>

## END_DEFINE_SPEC::__anon88420c720802

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 361 · function

```
END_DEFINE_SPEC::__anon88420c720802
```

Лямбда AST · строки 361–499

```
360 Захват лямбды — [this]
362 Вызывает It("registers callback without invoking", [this] { FFakeWebApiContainer WebApi; int CallCount = 0; auto Future = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false); TestEqual(TEXT("RegisterOnPendingFileDecision_NoCalls"), CallCount, 0); })
383 Вызывает It("invokes callback with accepted decision", [this] { FFakeWebApiContainer WebApi; FString ActualConversationId; bool bActualAccepted = false; int CallCount = 0; auto Result = WebApi->RegisterOnPendingFileDecision( [&ActualConversationId, &bActualAccepted, &CallCount](FOnPendingFileDecisionOptions Options) { ActualConversationId = Options.ConversationId.Id; bActualAccepted = Options.bAccepted; CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } FString ExpectedConversationId = TEXT("conv-123"); WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-123", "type": "ConversationId" }, "accepted": true })js"), false); TestEqual( TEXT("RegisterOnPendingFileDecision_ConversationId"), ActualConversationId, ExpectedConversationId); TestTrue(TEXT("RegisterOnPendingFileDecision_Accepted"), bActualAccepted); TestEqual(TEXT("RegisterOnPendingFileDecision_CallCount"), CallCount, 1); })
421 Вызывает It("invokes callback with rejected decision", [this] { FFakeWebApiContainer WebApi; bool bActualAccepted = true; auto Result = WebApi->RegisterOnPendingFileDecision( [&bActualAccepted](FOnPendingFileDecisionOptions Options) { bActualAccepted = Options.bAccepted; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": false })js"), false); TestFalse(TEXT("RegisterOnPendingFileDecision_Rejected"), bActualAccepted); })
449 Вызывает It("unregisters via UnregisterOnPendingFileDecision", [this] { FFakeWebApiContainer WebApi; // Register a callback. int CallCount = 0; auto Result = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; }); const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last(); if (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)) { return; } auto& Registration = Result.Get().GetValue(); auto& CallbackHandle = Registration.Get<1>(); // Invoke callback once. WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": true })js"), false); // Unregister the callback. WebApi->UnregisterOnPendingFileDecision(Registration); if (!WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("unregisterOnPendingFileDecision"), *FString::Printf(TEXT("%s"), *CallbackHandle)).IsValid()) { return; } // Try to invoke callback again. WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-2", "type": "ConversationId" }, "accepted": false })js"), false); // Ensure callback was only called the first time. TestEqual(TEXT("UnregisterOnPendingFileDecision_CallCount"), CallCount, 1); })
```

<a id="sym-204294"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 363 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720902
```

Лямбда AST · строки 363–381

```
362 Захват лямбды — [this]
364 Объявляет — FFakeWebApiContainer WebApi;
365 Объявляет — int CallCount = 0;
366 Объявляет — auto Future = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; });
372 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
373 Вызывает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false)
380 Вызывает TestEqual(TEXT("RegisterOnPendingFileDecision_NoCalls"), CallCount, 0)
```

<a id="sym-204295"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720902::__anon88420c720a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 369 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720902::__anon88420c720a02(FOnPendingFileDecisionOptions Options)
```

Лямбда AST · строки 369–371

```
368 Захват лямбды — [&CallCount]
370 Обновляет CallCount операцией += с 1
```

<a id="sym-204296"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 384 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720b02
```

Лямбда AST · строки 384–419

```
383 Захват лямбды — [this]
385 Объявляет — FFakeWebApiContainer WebApi;
386 Объявляет — FString ActualConversationId;
387 Объявляет — bool bActualAccepted = false;
388 Объявляет — int CallCount = 0;
389 Объявляет — auto Result = WebApi->RegisterOnPendingFileDecision( [&ActualConversationId, &bActualAccepted, &CallCount](FOnPendingFileDecisionOptions Options) { ActualConversationId = Options.ConversationId.Id; bActualAccepted = Options.bAccepted; CallCount += 1; });
396 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
397 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
405   Завершает вызов без значения
408 Объявляет — FString ExpectedConversationId = TEXT("conv-123");
409 Вызывает WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-123", "type": "ConversationId" }, "accepted": true })js"), false)
413 Вызывает TestEqual( TEXT("RegisterOnPendingFileDecision_ConversationId"), ActualConversationId, ExpectedConversationId)
417 Вызывает TestTrue(TEXT("RegisterOnPendingFileDecision_Accepted"), bActualAccepted)
418 Вызывает TestEqual(TEXT("RegisterOnPendingFileDecision_CallCount"), CallCount, 1)
```

<a id="sym-204297"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720b02::__anon88420c720c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 391 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720b02::__anon88420c720c02(FOnPendingFileDecisionOptions Options)
```

Лямбда AST · строки 391–395

```
390 Захват лямбды — [&ActualConversationId, &bActualAccepted, &CallCount]
392 Записывает в ActualConversationId значение Options.ConversationId.Id
393 Записывает в bActualAccepted значение Options.bAccepted
394 Обновляет CallCount операцией += с 1
```

<a id="sym-204298"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 422 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720d02
```

Лямбда AST · строки 422–447

```
421 Захват лямбды — [this]
423 Объявляет — FFakeWebApiContainer WebApi;
424 Объявляет — bool bActualAccepted = true;
425 Объявляет — auto Result = WebApi->RegisterOnPendingFileDecision( [&bActualAccepted](FOnPendingFileDecisionOptions Options) { bActualAccepted = Options.bAccepted; });
430 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
431 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
439   Завершает вызов без значения
442 Вызывает WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": false })js"), false)
446 Вызывает TestFalse(TEXT("RegisterOnPendingFileDecision_Rejected"), bActualAccepted)
```

<a id="sym-204299"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720d02::__anon88420c720e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 427 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720d02::__anon88420c720e02(FOnPendingFileDecisionOptions Options)
```

Лямбда AST · строки 427–429

```
426 Захват лямбды — [&bActualAccepted]
428 Записывает в bActualAccepted значение Options.bAccepted
```

<a id="sym-204300"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 450 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720f02
```

Лямбда AST · строки 450–498

```
449 Захват лямбды — [this]
451 Объявляет — FFakeWebApiContainer WebApi;
454 Объявляет — int CallCount = 0;
455 Объявляет — auto Result = WebApi->RegisterOnPendingFileDecision( [&CallCount](FOnPendingFileDecisionOptions Options) { CallCount += 1; });
460 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
461 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnPendingFileDecision"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
469   Завершает вызов без значения
472 Объявляет — auto& Registration = Result.Get().GetValue();
473 Объявляет — auto& CallbackHandle = Registration.Get<1>();
476 Вызывает WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-1", "type": "ConversationId" }, "accepted": true })js"), false)
482 Вызывает WebApi->UnregisterOnPendingFileDecision(Registration)
483 Если (!WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("unregisterOnPendingFileDecision"), *FString::Printf(TEXT("%s"), *CallbackHandle)).IsValid())
487   Завершает вызов без значения
491 Вызывает WebApi->InvokeCallback( HandlerId, TEXT(R"js({ "conversationId": { "id": "conv-2", "type": "ConversationId" }, "accepted": false })js"), false)
497 Вызывает TestEqual(TEXT("UnregisterOnPendingFileDecision_CallCount"), CallCount, 1)
```

<a id="sym-204301"></a>

## END_DEFINE_SPEC::__anon88420c720802::__anon88420c720f02::__anon88420c721002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 457 · function

```
END_DEFINE_SPEC::__anon88420c720802::__anon88420c720f02::__anon88420c721002(FOnPendingFileDecisionOptions Options)
```

Лямбда AST · строки 457–459

```
456 Захват лямбды — [&CallCount]
458 Обновляет CallCount операцией += с 1
```

<a id="sym-204302"></a>

## FAIAssistantWebApiTestAddMessageToConversation::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 508 · function

```
bool FAIAssistantWebApiTestAddMessageToConversation::RunTest(const FString & UnusedParameters)
```

AST · строки 508–521

```
510 Объявляет — FFakeWebApiContainer WebApi;
511 Объявляет — FAddMessageToConversationOptions Options;
512 Записывает в Options.ConversationId.Emplace().Id значение TEXT("convo")
513 Записывает в Options.Message.MessageRole значение EMessageRole::User
514 Объявляет — FMessageContent& MessageContent = Options.Message.MessageContent.AddDefaulted_GetRef();
515 Записывает в MessageContent.ContentType значение EMessageContentType::Text
516 Вызывает MessageContent.Content.Emplace<FTextMessageContent>()
517 Записывает в MessageContent.Content.Get<FTextMessageContent>().Text значение TEXT("Hello")
518 Вызывает WebApi->AddMessageToConversation(Options)
519 Возвращает WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("addMessageToConversation"), *Options.ToJson(false)).IsValid()
```

<a id="sym-204303"></a>

## FAIAssistantWebApiTestAddAgentEnvironment::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 528 · function

```
bool FAIAssistantWebApiTestAddAgentEnvironment::RunTest(const FString & UnusedParameters)
```

AST · строки 528–543

```
530 Объявляет — FFakeWebApiContainer WebApi;
531 Объявляет — FAgentEnvironment AgentEnvironment;
532 Записывает в AgentEnvironment.Descriptor.EnvironmentName значение TEXT("UE")
533 Записывает в AgentEnvironment.Descriptor.EnvironmentVersion значение TEXT("5.7.0")
534 Объявляет — auto Result = WebApi->AddAgentEnvironment(AgentEnvironment);
536 Объявляет — FAgentEnvironmentHandle AgentEnvironmentHandle;
537 Записывает в AgentEnvironmentHandle.Id.Id значение TEXT("fakeId")
538 Записывает в AgentEnvironmentHandle.Hash.Hash значение TEXT("fakeHash")
540 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("addAgentEnvironment"), *AgentEnvironment.ToJson(false), Result, *AgentEnvironmentHandle.ToJson(false), false)
```

<a id="sym-204304"></a>

## FAIAssistantWebApiTestAddAgentEnvironmentFailed::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 550 · function

```
bool FAIAssistantWebApiTestAddAgentEnvironmentFailed::RunTest(const FString & UnusedParameters)
```

AST · строки 550–559

```
552 Объявляет — FFakeWebApiContainer WebApi;
553 Объявляет — FAgentEnvironment AgentEnvironment;
554 Объявляет — auto Result = WebApi->AddAgentEnvironment(AgentEnvironment);
556 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("addAgentEnvironment"), *AgentEnvironment.ToJson(false), Result, TEXT("failed"), true)
```

<a id="sym-204305"></a>

## FAIAssistantWebApiTestSetAgentEnvironment::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 566 · function

```
bool FAIAssistantWebApiTestSetAgentEnvironment::RunTest(const FString & UnusedParameters)
```

AST · строки 566–574

```
568 Объявляет — FFakeWebApiContainer WebApi;
569 Объявляет — FAgentEnvironmentId Id;
570 Записывает в Id.Id значение TEXT("fakeId")
571 Вызывает WebApi->SetAgentEnvironment(Id)
572 Возвращает WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("setAgentEnvironment"), *Id.ToJson(false)).IsValid()
```

<a id="sym-204306"></a>

## FAIAssistantWebApiTestUpdateGlobalLocale::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 581 · function

```
bool FAIAssistantWebApiTestUpdateGlobalLocale::RunTest(const FString & UnusedParameters)
```

AST · строки 581–589

```
583 Объявляет — FFakeWebApiContainer WebApi;
584 Объявляет — FString LocaleFromSetting = TEXT("fr");
585 Вызывает WebApi->UpdateGlobalLocale(LocaleFromSetting)
586 Возвращает WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("updateGlobalLocale"), *FString::Printf(TEXT("\"%s\""), *LocaleFromSetting)).IsValid()
```

<a id="sym-204307"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdate::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 597 · function

```
bool FAIAssistantWebApiTestRegisterOnConversationUpdate::RunTest(const FString & UnusedParameters)
```

AST · строки 597–617

```
599 Объявляет — FFakeWebApiContainer WebApi;
600 Объявляет — int CallCount = 0;
601 Объявляет — auto Future = WebApi->RegisterOnConversationUpdate([&CallCount](FConversationUpdateEvent Event) { CallCount += 1; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
607 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
608 Возвращает WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnConversationUpdate"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false) && TestEqual(TEXT("RegisterOnConversationUpdate_NoCalls"), CallCount, 0)
```

<a id="sym-204308"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdate::RunTest::__anon88420c721102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 603 · function

```
FAIAssistantWebApiTestRegisterOnConversationUpdate::RunTest::__anon88420c721102(FConversationUpdateEvent Event)
```

Лямбда AST · строки 603–606

```
602 Захват лямбды — [&CallCount]
604 Обновляет CallCount операцией += с 1
605 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204309"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvoke::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 624 · function

```
bool FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvoke::RunTest(const FString & UnusedParameters)
```

AST · строки 624–663

```
627 Объявляет — FFakeWebApiContainer WebApi;
628 Объявляет — FString ActualConversationId;
629 Объявляет — int CallCount = 0;
630 Объявляет — auto Result = WebApi->RegisterOnConversationUpdate( [&ActualConversationId, &CallCount](FConversationUpdateEvent Event) { ActualConversationId = Event.ConversationId.Id; CallCount += 1; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
637 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
638 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnConversationUpdate"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
646   Возвращает false
649 Объявляет — auto& Registration = Result.Get().GetValue();
650 Объявляет — auto& CallbackHandle = Registration.Get<1>();
652 Объявляет — FString ExpectedConversationId = TEXT("foobar");
653 Вызывает WebApi->InvokeCallback( HandlerId, *MakeConversationUpdateEventJson(*ExpectedConversationId), false)
657 Возвращает TestEqual( TEXT("RegisterOnConversationUpdate_ConversationId"), ActualConversationId, ExpectedConversationId) && TestEqual(TEXT("RegisterOnConversationUpdate_CallCount"), CallCount, 1)
```

<a id="sym-204310"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvoke::RunTest::__anon88420c721202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 632 · function

```
FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvoke::RunTest::__anon88420c721202(FConversationUpdateEvent Event)
```

Лямбда AST · строки 632–636

```
631 Захват лямбды — [&ActualConversationId, &CallCount]
633 Записывает в ActualConversationId значение Event.ConversationId.Id
634 Обновляет CallCount операцией += с 1
635 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204311"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvokeTwice::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 670 · function

```
bool FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvokeTwice::RunTest(const FString & UnusedParameters)
```

AST · строки 670–714

```
673 Объявляет — FFakeWebApiContainer WebApi;
674 Объявляет — TArray<FString> ActualConversationIds;
675 Объявляет — int CallCount = 0;
676 Объявляет — auto Result = WebApi->RegisterOnConversationUpdate( [&ActualConversationIds, &CallCount](FConversationUpdateEvent Event) { ActualConversationIds.Push(Event.ConversationId.Id); CallCount += 1; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
684 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
686 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnConversationUpdate"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
694   Возвращает false
697 Объявляет — auto& Registration = Result.Get().GetValue();
698 Объявляет — auto& CallbackHandle = Registration.Get<1>();
700 Объявляет — TArray<FString> ExpectedConversationIds = { TEXT("foo"), TEXT("bar") };
701 Перебор — for (const auto& ConversationId : ExpectedConversationIds)
703   Вызывает WebApi->InvokeCallback( HandlerId, *MakeConversationUpdateEventJson(*ConversationId), false)
708 Возвращает TestEqual( TEXT("RegisterOnConversationUpdateTwice_ConversationIds"), ActualConversationIds, ExpectedConversationIds) && TestEqual(TEXT("RegisterOnConversationUpdateTwice_CallCount"), CallCount, 2)
```

<a id="sym-204312"></a>

## FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvokeTwice::RunTest::__anon88420c721302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 678 · function

```
FAIAssistantWebApiTestRegisterOnConversationUpdateAndInvokeTwice::RunTest::__anon88420c721302(FConversationUpdateEvent Event)
```

Лямбда AST · строки 678–682

```
677 Захват лямбды — [&ActualConversationIds, &CallCount]
679 Вызывает ActualConversationIds.Push(Event.ConversationId.Id)
680 Обновляет CallCount операцией += с 1
681 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204313"></a>

## FAIAssistantWebApiTestUnegisterOnConversationUpdateViaReturnValue::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 722 · function

```
bool FAIAssistantWebApiTestUnegisterOnConversationUpdateViaReturnValue::RunTest(const FString & UnusedParameters)
```

AST · строки 722–764

```
725 Объявляет — FFakeWebApiContainer WebApi;
726 Объявляет — TArray<FString> ActualConversationIds;
727 Объявляет — int CallCount = 0;
728 Объявляет — auto Result = WebApi->RegisterOnConversationUpdate( [&ActualConversationIds, &CallCount](FConversationUpdateEvent Event) { ActualConversationIds.Push(Event.ConversationId.Id); CallCount += 1; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; });
735 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
736 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnConversationUpdate"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
744   Возвращает false
747 Объявляет — auto& Registration = Result.Get().GetValue();
748 Объявляет — auto& CallbackHandle = Registration.Get<1>();
750 Объявляет — TArray<FString> ExpectedConversationIds = { TEXT("foo") };
751 Перебор — for (const auto& ConversationId : ExpectedConversationIds)
753   Вызывает WebApi->InvokeCallback( *HandlerId, *MakeConversationUpdateEventJson(*ConversationId), false)
758 Возвращает TestEqual( TEXT("RegisterOnConversationUpdateTwice_ConversationIds"), ActualConversationIds, ExpectedConversationIds) && TestEqual(TEXT("RegisterOnConversationUpdateTwice_CallCount"), CallCount, 1)
```

<a id="sym-204314"></a>

## FAIAssistantWebApiTestUnegisterOnConversationUpdateViaReturnValue::RunTest::__anon88420c721402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 730 · function

```
FAIAssistantWebApiTestUnegisterOnConversationUpdateViaReturnValue::RunTest::__anon88420c721402(FConversationUpdateEvent Event)
```

Лямбда AST · строки 730–734

```
729 Захват лямбды — [&ActualConversationIds, &CallCount]
731 Вызывает ActualConversationIds.Push(Event.ConversationId.Id)
732 Обновляет CallCount операцией += с 1
733 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
```

<a id="sym-204315"></a>

## FAIAssistantWebApiTestUnregisterOnConversationUpdate::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 770 · function

```
bool FAIAssistantWebApiTestUnregisterOnConversationUpdate::RunTest(const FString & UnusedParameters)
```

AST · строки 770–828

```
772 Объявляет — FFakeWebApiContainer WebApi;
775 Объявляет — TArray<FString> ActualConversationIds;
776 Объявляет — int CallCount = 0;
777 Объявляет — auto Result = WebApi->RegisterOnConversationUpdate( [&ActualConversationIds, &CallCount](FConversationUpdateEvent Event) { ActualConversationIds.Push(Event.ConversationId.Id); CallCount += 1; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
784 Объявляет — const FString& HandlerId = WebApi->RegisteredCallbackHandlerIds.Last();
785 Если (!WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("registerOnConversationUpdate"), *FWebApiAccessor::FormatFunctionCallback(*WebApi, *HandlerId), TEXT(""), false))
793   Возвращает false
796 Объявляет — auto& Registration = Result.Get().GetValue();
797 Объявляет — auto& CallbackHandle = Registration.Get<1>();
800 Вызывает WebApi->InvokeCallback( HandlerId, *MakeConversationUpdateEventJson(TEXT("foo")), false)
806 Вызывает WebApi->UnregisterOnConversationUpdate(Registration)
807 Если (!WebApi->TestExpectAsyncFunctionCall( *this, nullptr, TEXT("unregisterOnConversationUpdate"), *FString::Printf(TEXT("%s"), *CallbackHandle)).IsValid())
811   Возвращает false
815 Вызывает WebApi->InvokeCallback( HandlerId, *MakeConversationUpdateEventJson(TEXT("bar")), false)
821 Объявляет — TArray<FString> ExpectedConversationIds = { TEXT("foo") };
822 Возвращает TestEqual( TEXT("UnregisterOnConversationUpdate_IdsMatch"), ActualConversationIds, ExpectedConversationIds) && TestEqual(TEXT("UnregisterOnConversationUpdate_CallCount"), CallCount, 1)
```

<a id="sym-204316"></a>

## FAIAssistantWebApiTestUnregisterOnConversationUpdate::RunTest::__anon88420c721502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApiTest.cpp, строка 779 · function

```
FAIAssistantWebApiTestUnregisterOnConversationUpdate::RunTest::__anon88420c721502(FConversationUpdateEvent Event)
```

Лямбда AST · строки 779–783

```
778 Захват лямбды — [&ActualConversationIds, &CallCount]
780 Вызывает ActualConversationIds.Push(Event.ConversationId.Id)
781 Обновляет CallCount операцией += с 1
782 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204317"></a>

## UE::AIAssistant::CreateUserMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 40 · function

```
FAddMessageToConversationOptions UE::AIAssistant::CreateUserMessage()
```

AST · строки 40–51

```
42 Объявляет — FAddMessageToConversationOptions Options;
43 Объявляет — auto& Message = Options.Message;
44 Записывает в Message.MessageRole значение EMessageRole::User
45 Объявляет — auto& MessageContentItem = Message.MessageContent.Emplace_GetRef();
46 Записывает в MessageContentItem.bVisibleToUser значение true
47 Записывает в MessageContentItem.ContentType значение EMessageContentType::Text
48 Вызывает MessageContentItem.Content.Emplace<FTextMessageContent>()
49 Записывает в MessageContentItem.Content.Get<FTextMessageContent>().Text значение TEXT("hello")
50 Возвращает Options
```

<a id="sym-204318"></a>

## UE::AIAssistant::CreateWebNavigationRequestForLink

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 54 · function

```
FWebNavigationRequest UE::AIAssistant::CreateWebNavigationRequestForLink()
```

AST · строки 54–63

```
56 Объявляет — FWebNavigationRequest Request;
57 Записывает в Request.bIsRedirect значение false
58 Записывает в Request.bIsMainFrame значение true
59 Записывает в Request.bIsExplicitTransition значение false
60 Записывает в Request.TransitionSource значение EWebTransitionSource::Link
61 Записывает в Request.TransitionSourceQualifier значение EWebTransitionSourceQualifier::Unknown
62 Возвращает Request
```

<a id="sym-204319"></a>

## UE::AIAssistant::FFakeWebApiWithFakeJavaScriptEnvironment::FFakeWebApiWithFakeJavaScriptEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 68 · function

```
UE::AIAssistant::FFakeWebApiWithFakeJavaScriptEnvironment::FFakeWebApiWithFakeJavaScriptEnvironment()
```

AST · строки 68–72

```
68 Инициализирует — : WebApi(MakeShared<FFakeWebApi>( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate))
71 Пустое тело функции.
```

<a id="sym-204320"></a>

## UE::AIAssistant::FFakeWebApiTracker::CreateFactory

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 85 · function

```
TFunction<TSharedPtr<FWebApi> ()> UE::AIAssistant::FFakeWebApiTracker::CreateFactory()
```

AST · строки 85–93

```
87 Возвращает [this]() -> TSharedPtr<FWebApi> { auto WebApiContainer = MakeShared<FFakeWebApiWithFakeJavaScriptEnvironment>(); WebApis.Add(WebApiContainer); return WebApiContainer->WebApi; }
```

<a id="sym-204321"></a>

## UE::AIAssistant::FFakeWebApiTracker::CreateFactory::__anon0b8cf10c0902

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 88 · function

```
TSharedPtr<FWebApi> UE::AIAssistant::FFakeWebApiTracker::CreateFactory::__anon0b8cf10c0902()
```

Лямбда AST · строки 88–92

```
87 Захват лямбды — [this]
89 Объявляет — auto WebApiContainer = MakeShared<FFakeWebApiWithFakeJavaScriptEnvironment>();
90 Вызывает WebApis.Add(WebApiContainer)
91 Возвращает WebApiContainer->WebApi
```

<a id="sym-204322"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TWebApplicationWithTracker

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 100 · function

```
UE::AIAssistant::TWebApplicationWithTracker::TWebApplicationWithTracker(FAutomationTestBase & InTestBase,const FString & DevOptionsRawJson=FString ())
```

AST · строки 100–107

```
101 Инициализирует — : Config(FConfig::Load()), WebApplication( MakeShared<FWebApplicationType>(WebApiTracker.CreateFactory(), DevOptionsRawJson)), TestBase(InTestBase)
106 Пустое тело функции.
```

<a id="sym-204323"></a>

## UE::AIAssistant::TWebApplicationWithTracker::NavigateToMainUrl

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 110 · function

```
void UE::AIAssistant::TWebApplicationWithTracker::NavigateToMainUrl()
```

AST · строки 110–119

```
112 Записывает в WebApiCountBeforeNavigation значение WebApiTracker.WebApis.Num()
113 Вызывает WebApplication->OnBeforeNavigation( Config.MainUrl, CreateWebNavigationRequestForLink())
115 Вызывает WebApplication->OnPageLoadComplete()
116 Операция — (void)TestBase.TestEqual( TEXT("NotLoaded"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
```

<a id="sym-204324"></a>

## UE::AIAssistant::TWebApplicationWithTracker::GetWebApi

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 122 · function

```
TSharedPtr<FFakeWebApi> UE::AIAssistant::TWebApplicationWithTracker::GetWebApi() const
```

AST · строки 122–132

```
124 Объявляет — TSharedPtr<FFakeWebApi> WebApi;
125 Объявляет — int32 NumberOfWebApis = WebApiTracker.WebApis.Num();
126 Если (NumberOfWebApis > 0)
128   Записывает в WebApi значение WebApiTracker.WebApis[NumberOfWebApis - 1]->WebApi
130 Операция — (void)TestBase.TestTrue(TEXT("HasWebApi"), WebApi ? true : false)
131 Возвращает WebApi
```

<a id="sym-204325"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestExpectIsInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 135 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::TestExpectIsInitialized()
```

AST · строки 135–143

```
137 Объявляет — auto FakeWebApi = GetWebApi();
138 Объявляет — FWebApiBoolResult Result;
139 Записывает в Result.bValue значение true
140 Возвращает FakeWebApi && FakeWebApi->TestExpectAsyncFunctionCallAndComplete( TestBase, TEXT(""), *FFakeWebApi::GetWebApiAvailableFunction(), TEXT(""), *Result.ToJson(false), false)
```

<a id="sym-204326"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestExpectUpdateGlobalLocale

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 146 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::TestExpectUpdateGlobalLocale()
```

AST · строки 146–154

```
148 Объявляет — auto FakeWebApi = GetWebApi();
149 Возвращает FakeWebApi && FakeWebApi->TestExpectAsyncFunctionCallAndComplete( TestBase, nullptr, TEXT("updateGlobalLocale"), *FString::Printf( TEXT("\"%s\""), *FInternationalization::Get().GetCurrentLanguage()->GetName()), TEXT(""), false)
```

<a id="sym-204327"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestExpectAddAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 158 · function

```
TUniquePtr<FAgentEnvironmentHandle> UE::AIAssistant::TWebApplicationWithTracker::TestExpectAddAgentEnvironment(TOptional<bool> ExpectedUefnMode=TOptional<bool> ())
```

AST · строки 158–173

```
161 Объявляет — auto AgentEnvironmentHandle = MakeUnique<FAgentEnvironmentHandle>();
162 Записывает в AgentEnvironmentHandle->Hash.Hash значение TEXT("fake_hash")
163 Записывает в AgentEnvironmentHandle->Id.Id значение TEXT("fake_id")
164 Объявляет — auto FakeWebApi = GetWebApi();
165 Объявляет — bool bExpectedUefnMode = ExpectedUefnMode.IsSet() ? ExpectedUefnMode.GetValue() : IsUefnMode();
167 Возвращает FakeWebApi && FakeWebApi->TestExpectAsyncFunctionCallAndComplete( TestBase, nullptr, TEXT("addAgentEnvironment"), *WebApplication->GetAgentEnvironment(bExpectedUefnMode)->ToJson(false), *AgentEnvironmentHandle->ToJson(false), false) ? MoveTemp(AgentEnvironmentHandle) : TUniquePtr<FAgentEnvironmentHandle>()
```

<a id="sym-204328"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestExpectSetAgentEnvironment

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 176 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::TestExpectSetAgentEnvironment(const FAgentEnvironmentId & AgentEnvironmentId)
```

AST · строки 176–182

```
178 Объявляет — auto FakeWebApi = GetWebApi();
179 Возвращает FakeWebApi && FakeWebApi->TestExpectAsyncFunctionCallAndComplete( TestBase, nullptr, TEXT("setAgentEnvironment"), *AgentEnvironmentId.ToJson(false), TEXT(""), false)
```

<a id="sym-204329"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 185 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::TestInitialized()
```

AST · строки 185–204

```
187 Объявляет — bool bIsInitialized = TestBase.TestEqual(TEXT("CreatedOneWebApi"), WebApiTracker.WebApis.Num(), WebApiCountBeforeNavigation + 1);
189 Записывает в bIsInitialized значение TestExpectIsInitialized() && bIsInitialized
190 Записывает в bIsInitialized значение TestExpectUpdateGlobalLocale() && bIsInitialized
191 Записывает в bIsInitialized значение TestBase.TestEqual( TEXT("StillNotLoaded"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded) && bIsInitialized
195 Объявляет — auto AgentEnvironmentHandle = TestExpectAddAgentEnvironment();
196 Записывает в bIsInitialized значение AgentEnvironmentHandle.IsValid() && TestExpectSetAgentEnvironment(AgentEnvironmentHandle->Id) && bIsInitialized
200 Записывает в bIsInitialized значение TestBase.TestEqual( TEXT("Loaded"), WebApplication->GetLoadState(), FWebApplication::ELoadState::Complete) && bIsInitialized
203 Возвращает bIsInitialized
```

<a id="sym-204330"></a>

## UE::AIAssistant::TWebApplicationWithTracker::EnsureInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 208 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::EnsureInitialized()
```

AST · строки 208–212

```
210 Вызывает NavigateToMainUrl()
211 Возвращает TestInitialized()
```

<a id="sym-204331"></a>

## UE::AIAssistant::TWebApplicationWithTracker::TestExpectCreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 215 · function

```
bool UE::AIAssistant::TWebApplicationWithTracker::TestExpectCreateConversation()
```

AST · строки 215–220

```
217 Объявляет — auto WebApi = GetWebApi();
218 Возвращает WebApi && WebApi->TestExpectAsyncFunctionCallAndComplete( TestBase, nullptr, TEXT("createConversation"), TEXT(""), TEXT("{}"), false)
```

<a id="sym-204332"></a>

## UE::AIAssistant::TWebApplicationWithTracker::ExpectJavaScriptError

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 223 · function

```
const TCHAR * UE::AIAssistant::TWebApplicationWithTracker::ExpectJavaScriptError(FAutomationTestBase & TestBase)
```

AST · строки 223–229

```
225 Объявляет — static const TCHAR* ErrorJson = TEXT(R"json({"error": "fake error"})json");
226 Вызывает TestBase.AddExpectedMessage( ErrorJson, EAutomationExpectedMessageFlags::MatchType::Contains, 1, false)
228 Возвращает ErrorJson
```

<a id="sym-204333"></a>

## UE::AIAssistant::FSpyWebApplication::FSpyWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 241 · function

```
UE::AIAssistant::FSpyWebApplication::FSpyWebApplication(TFunction<TSharedPtr<FWebApi> ()> InWebApiFactory,const FString & DevOptionsRawJson=FString ())
```

AST · строки 241–246

```
243 Инициализирует — : FWebApplication(MoveTemp(InWebApiFactory), DevOptionsRawJson)
245 Пустое тело функции.
```

<a id="sym-204334"></a>

## UE::AIAssistant::FSpyWebApplication::~FSpyWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 248 · prototype

```
UE::AIAssistant::FSpyWebApplication::~FSpyWebApplication()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204335"></a>

## UE::AIAssistant::FSpyWebApplication::SetRegistry

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 250 · function

```
void UE::AIAssistant::FSpyWebApplication::SetRegistry(TSharedPtr<UE::ToolsetRegistry::FToolsetRegistry> InRegistry)
```

Выполняет присваивание Registry из InRegistry. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в Registry значение InRegistry
```

<a id="sym-204336"></a>

## UE::AIAssistant::FSpyWebApplication::GetToolsetRegistry

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 255 · function

```
UE::ToolsetRegistry::FToolsetRegistry & UE::AIAssistant::FSpyWebApplication::GetToolsetRegistry()
```

Границы Ctags · строки 255–259

```
257 Вызывает check(Registry)
258 Возвращает *Registry
```

<a id="sym-204337"></a>

## UE::AIAssistant::FSpyWebApplication::AddUserMessageToConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 266 · function

```
void UE::AIAssistant::FSpyWebApplication::AddUserMessageToConversation(FAddMessageToConversationOptions && Options)
```

AST · строки 266–273

```
268 Вызывает AddUserMessageToConversationCalls.Add(Options)
269 Если (bCallBaseAddUserMessageToConversation)
271   Вызывает FWebApplication::AddUserMessageToConversation(MoveTemp(Options))
```

<a id="sym-204338"></a>

## UE::AIAssistant::FSpyWebApplication::ProcessMessage

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 275 · function

```
bool UE::AIAssistant::FSpyWebApplication::ProcessMessage(const FMessage & Message,const FString & ConversationId)
```

AST · строки 275–284

```
277 Объявляет — bool bProcessedMessage = true;
278 Если (bCallBaseProcessMessage)
280   Записывает в bProcessedMessage значение FWebApplication::ProcessMessage(Message, ConversationId)
282 Если (bProcessedMessage)
282   Вызывает ProcessMessageCalls.Add(Message)
283 Возвращает bProcessedMessage
```

<a id="sym-204339"></a>

## UE::AIAssistant::FSpyWebApplication::ProcessToolCallContent

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 286 · function

```
TFuture<TValueOrError<void,FString>> UE::AIAssistant::FSpyWebApplication::ProcessToolCallContent(const FToolCallContent & ToolCall,const FString & ConversationId)
```

AST · строки 286–298

```
289 Вызывает ProcessToolCallContentCalls.Add(ToolCall)
290 Если (bCallBaseProcessToolCallContent || ProcessToolCallContentFakeResults.IsEmpty())
292   Возвращает FWebApplication::ProcessToolCallContent(ToolCall, ConversationId)
294 Объявляет — TSharedPtr<TPromise<TValueOrError<void, FString>>> ResultPromise;
295 Объявляет — bool Successful = ProcessToolCallContentFakeResults.Dequeue(ResultPromise);
296 Вызывает check(Successful)
297 Возвращает ResultPromise->GetFuture()
```

<a id="sym-204340"></a>

## UE::AIAssistant::FInitializedSpyWebApplication::FInitializedSpyWebApplication

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 324 · function

```
UE::AIAssistant::FInitializedSpyWebApplication::FInitializedSpyWebApplication(FAutomationTestBase & TestBase,const FString & DevOptionsRawJson=FString ())
```

AST · строки 324–331

```
326 Инициализирует — : Registry(MakeShared<UE::ToolsetRegistry::FToolsetRegistry>()), Tracker(TestBase, DevOptionsRawJson)
329 Вызывает Tracker.WebApplication->SetRegistry(Registry)
330 Записывает в WebApplication значение Tracker.WebApplication
```

<a id="sym-204341"></a>

## UE::AIAssistant::FInitializedSpyWebApplication::EnsureInitialized

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 333 · function

```
bool UE::AIAssistant::FInitializedSpyWebApplication::EnsureInitialized()
```

Возвращает результат Tracker.EnsureInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает Tracker.EnsureInitialized()
```

<a id="sym-204342"></a>

## UE::AIAssistant::FScopedTransactionBuffer::FScopedTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 345 · function

```
UE::AIAssistant::FScopedTransactionBuffer::FScopedTransactionBuffer(const FString & InBufferName)
```

AST · строки 345–350

```
346 Инициализирует — : BufferName(InBufferName), Buffer(FTransactionBufferManager::GetOrCreateTransactionBuffer( InBufferName))
349 Пустое тело функции.
```

<a id="sym-204343"></a>

## UE::AIAssistant::FScopedTransactionBuffer::~FScopedTransactionBuffer

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 352 · function

```
UE::AIAssistant::FScopedTransactionBuffer::~FScopedTransactionBuffer()
```

Передаёт управление FTransactionBufferManager::DestroyTransactionBuffer с аргументами BufferName. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает FTransactionBufferManager::DestroyTransactionBuffer(BufferName)
```

<a id="sym-204344"></a>

## UE::AIAssistant::TestConversationId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 359 · function

```
bool UE::AIAssistant::TestConversationId(FAutomationTestBase & TestBase,const TOptional<FConversationId> & ConversationId,const FString & ExpectedId)
```

AST · строки 359–376

```
364 Если (!TestBase.TestTrue( TEXT("ConversationId_IsSet"), ConversationId.IsSet()))
367   Возвращает false
369 Операция — (void)TestBase.TestEqual( TEXT("ConversationId_Id"), ConversationId->Id, ExpectedId)
372 Операция — (void)TestBase.TestEqual( TEXT("ConversationId_Type"), ConversationId->Type, TEXT("ConversationId"))
375 Возвращает true
```

<a id="sym-204345"></a>

## UE::AIAssistant::RecordTestTransaction

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 379 · function

```
void UE::AIAssistant::RecordTestTransaction(const TCHAR * PackageName)
```

AST · строки 379–389

```
381 Объявляет — UPackage* TestPackage = CreatePackage(PackageName);
382 Объявляет — UAIAssistantTestObject* TestObj = NewObject<UAIAssistantTestObject>( TestPackage, TEXT("TestObject"), RF_Transactional);
384 Вызывает GEditor->BeginTransaction( FText::FromString(TEXT("Test Transaction")))
386 Вызывает TestObj->Modify()
387 Записывает в TestObj->TestValue значение 1
388 Вызывает GEditor->EndTransaction()
```

<a id="sym-204346"></a>

## UE::AIAssistant::END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 395 · function

```
FAIAssistantWebApplicationTestCreateWebApiFactory,"AI.Assistant.WebApplication.CreateWebApiFactory",AIAssistantTest::Flags UE::AIAssistant::END_DEFINE_SPEC(FAIAssistantWebApplicationTestCreateWebApiFactory)
```

Границы Ctags · строки 395–459

```
399 Вызывает It(TEXT("should create a WebApi"), [this] { FFakeWebJavaScriptExecutor JavaScriptExecutor; FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder; FSimpleMulticastDelegate UnbindDelegate; auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate); if (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet())) return; auto WebApi = Factory(); if (!TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid())) return; // Ensure the web API is bound to the JavaScript environment. (void)TestEqual( TEXT("BoundApiToJavaScriptEnvironment"), JavaScriptDelegateBinder.BoundObjects.Num(), 1); // Make sure the web API is using the supplied executor. WebApi->UpdateGlobalLocale(TEXT("us-en")); (void)TestNotEqual( TEXT("ExecutedFunction"), JavaScriptExecutor.ExecutedJavaScriptText.Num(), 0); })
421 Вызывает It(TEXT("should create a unique WebApi"), [this] { FFakeWebJavaScriptExecutor JavaScriptExecutor; FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder; FSimpleMulticastDelegate UnbindDelegate; auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate); if (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet())) return; auto WebApi = Factory(); (void)TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid()); auto AnotherWebApi = Factory(); (void)TestTrue(TEXT("FactoryCreatedNewWebApi"), AnotherWebApi.IsValid()); (void)TestNotEqual(TEXT("FactoryCreatesNewWebApis"), WebApi, AnotherWebApi); })
438 Вызывает It(TEXT("should create a WebApi with callbacks that can be canceled"), [this] { FFakeWebJavaScriptExecutor JavaScriptExecutor; FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder; FSimpleMulticastDelegate UnbindDelegate; auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate); if (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet())) return; auto WebApi = Factory(); if (!TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid())) return; auto Result = WebApi->CreateConversation(); UnbindDelegate.Broadcast(); auto NothingOrError = Result.Consume(); if (!TestTrue(TEXT("HasError"), NothingOrError.HasError())) return; (void)TestEqual( TEXT("Canceled"), NothingOrError.GetError(), UAIAssistantWebJavaScriptResultDelegate::CanceledError); })
```

<a id="sym-204347"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0a02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 400 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0a02
```

Лямбда AST · строки 400–419

```
399 Захват лямбды — [this]
401 Объявляет — FFakeWebJavaScriptExecutor JavaScriptExecutor;
402 Объявляет — FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder;
403 Объявляет — FSimpleMulticastDelegate UnbindDelegate;
404 Объявляет — auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate);
406 Если (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet()))
406   Завершает вызов без значения
408 Объявляет — auto WebApi = Factory();
409 Если (!TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid()))
409   Завершает вызов без значения
412 Операция — (void)TestEqual( TEXT("BoundApiToJavaScriptEnvironment"), JavaScriptDelegateBinder.BoundObjects.Num(), 1)
416 Вызывает WebApi->UpdateGlobalLocale(TEXT("us-en"))
417 Операция — (void)TestNotEqual( TEXT("ExecutedFunction"), JavaScriptExecutor.ExecutedJavaScriptText.Num(), 0)
```

<a id="sym-204348"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0b02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 422 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0b02
```

Лямбда AST · строки 422–436

```
421 Захват лямбды — [this]
423 Объявляет — FFakeWebJavaScriptExecutor JavaScriptExecutor;
424 Объявляет — FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder;
425 Объявляет — FSimpleMulticastDelegate UnbindDelegate;
426 Объявляет — auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate);
428 Если (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet()))
428   Завершает вызов без значения
430 Объявляет — auto WebApi = Factory();
431 Операция — (void)TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid())
433 Объявляет — auto AnotherWebApi = Factory();
434 Операция — (void)TestTrue(TEXT("FactoryCreatedNewWebApi"), AnotherWebApi.IsValid())
435 Операция — (void)TestNotEqual(TEXT("FactoryCreatesNewWebApis"), WebApi, AnotherWebApi)
```

<a id="sym-204349"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0c02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 439 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0c02
```

Лямбда AST · строки 439–458

```
438 Захват лямбды — [this]
440 Объявляет — FFakeWebJavaScriptExecutor JavaScriptExecutor;
441 Объявляет — FFakeWebJavaScriptDelegateBinder JavaScriptDelegateBinder;
442 Объявляет — FSimpleMulticastDelegate UnbindDelegate;
443 Объявляет — auto Factory = FWebApplication::CreateWebApiFactory( JavaScriptExecutor, JavaScriptDelegateBinder, UnbindDelegate);
445 Если (!TestTrue(TEXT("FactoryIsSet"), Factory.IsSet()))
445   Завершает вызов без значения
447 Объявляет — auto WebApi = Factory();
448 Если (!TestTrue(TEXT("FactoryCreatedWebApi"), WebApi.IsValid()))
448   Завершает вызов без значения
450 Объявляет — auto Result = WebApi->CreateConversation();
451 Вызывает UnbindDelegate.Broadcast()
453 Объявляет — auto NothingOrError = Result.Consume();
454 Если (!TestTrue(TEXT("HasError"), NothingOrError.HasError()))
454   Завершает вызов без значения
455 Операция — (void)TestEqual( TEXT("Canceled"), NothingOrError.GetError(), UAIAssistantWebJavaScriptResultDelegate::CanceledError)
```

<a id="sym-204350"></a>

## UE::AIAssistant::END_DEFINE_SPEC

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 465 · function

```
FAIAssistantWebApplicationTestGetAgentEnvironment,"AI.Assistant.WebApplication.GetAgentEnvironment",AIAssistantTest::Flags UE::AIAssistant::END_DEFINE_SPEC(FAIAssistantWebApplicationTestGetAgentEnvironment)
```

Границы Ctags · строки 465–521

```
469 Вызывает It(TEXT("should return UEFN environment name when bUseUefnMode is true"), [this] { FWebApplicationWithTracker WebApplicationWithTracker(*this); auto WebApplication = WebApplicationWithTracker.WebApplication; auto AgentEnvironment = WebApplication->GetAgentEnvironment(true); (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UEFN")); (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString()); })
483 Вызывает It(TEXT("should return UE environment name when bUseUefnMode is false"), [this] { FWebApplicationWithTracker WebApplicationWithTracker(*this); auto WebApplication = WebApplicationWithTracker.WebApplication; auto AgentEnvironment = WebApplication->GetAgentEnvironment(false); (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UE")); (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString()); })
497 Вызывает It(TEXT("should handle devOptions"), [this] { // Create web application with devOptions. FString DevOptionsRawJson = TEXT(R"json({"testOption":"testValue","anotherOption":42})json"); FFakeWebApiTracker WebApiTracker; auto WebApplication = MakeShared<FWebApplication>( WebApiTracker.CreateFactory(), DevOptionsRawJson); // Verify the agent environment. auto AgentEnvironment = WebApplication->GetAgentEnvironment(false); (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UE")); (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString()); (void)TestEqual( TEXT("DevOptions"), AgentEnvironment->Descriptor.DevOptionsRawJson, DevOptionsRawJson); })
```

<a id="sym-204351"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0d02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 470 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0d02
```

Лямбда AST · строки 470–481

```
469 Захват лямбды — [this]
471 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
472 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
473 Объявляет — auto AgentEnvironment = WebApplication->GetAgentEnvironment(true);
474 Операция — (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UEFN"))
477 Операция — (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString())
```

<a id="sym-204352"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0e02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 484 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0e02
```

Лямбда AST · строки 484–495

```
483 Захват лямбды — [this]
485 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
486 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
487 Объявляет — auto AgentEnvironment = WebApplication->GetAgentEnvironment(false);
488 Операция — (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UE"))
491 Операция — (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString())
```

<a id="sym-204353"></a>

## UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0f02

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 498 · function

```
UE::AIAssistant::END_DEFINE_SPEC::__anon0b8cf10c0f02
```

Лямбда AST · строки 498–520

```
497 Захват лямбды — [this]
500 Объявляет — FString DevOptionsRawJson = TEXT(R"json({"testOption":"testValue","anotherOption":42})json");
502 Объявляет — FFakeWebApiTracker WebApiTracker;
503 Объявляет — auto WebApplication = MakeShared<FWebApplication>( WebApiTracker.CreateFactory(), DevOptionsRawJson);
508 Объявляет — auto AgentEnvironment = WebApplication->GetAgentEnvironment(false);
509 Операция — (void)TestEqual( TEXT("EnvironmentName"), AgentEnvironment->Descriptor.EnvironmentName, TEXT("UE"))
512 Операция — (void)TestEqual( TEXT("EnvironmentVersion"), AgentEnvironment->Descriptor.EnvironmentVersion, FEngineVersion::Current().ToString())
516 Операция — (void)TestEqual( TEXT("DevOptions"), AgentEnvironment->Descriptor.DevOptionsRawJson, DevOptionsRawJson)
```

<a id="sym-204354"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCreateUserMessageNoHiddenContext::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 528 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCreateUserMessageNoHiddenContext::RunTest(const FString & UnusedParameters)
```

AST · строки 528–548

```
531 Объявляет — const TCHAR* VisibleMessage = TEXT("hello");
532 Объявляет — auto MessageOptions = CreateUserMessage(VisibleMessage, TEXT(""));
533 Операция — (void)TestFalse(TEXT("ConversationId"), MessageOptions.ConversationId.IsSet())
534 Объявляет — auto& Message = MessageOptions.Message;
535 Операция — (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::User)
536 Если (!TestEqual(TEXT("MessageContentNum"), Message.MessageContent.Num(), 1))
536   Возвращает false
538 Объявляет — auto& MessageContent = Message.MessageContent[0];
539 Если (!(TestEqual(TEXT("ContentType"), MessageContent.ContentType, EMessageContentType::Text) && TestTrue(TEXT("VisibleToUser"), MessageContent.bVisibleToUser)))
543   Возвращает false
545 Объявляет — auto& TextMessageContent = MessageContent.Content.Get<FTextMessageContent>();
546 Операция — (void)TestEqual(TEXT("VisibleText"), TextMessageContent.Text, VisibleMessage)
547 Возвращает true
```

<a id="sym-204355"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCreateUserMessageHiddenContext::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 555 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCreateUserMessageHiddenContext::RunTest(const FString & UnusedParameters)
```

AST · строки 555–586

```
558 Объявляет — const TCHAR* VisibleMessage = TEXT("hello");
559 Объявляет — const TCHAR* HiddenContext = TEXT("hidden context");
560 Объявляет — auto MessageOptions = CreateUserMessage(VisibleMessage, HiddenContext);
561 Операция — (void)TestFalse(TEXT("ConversationId"), MessageOptions.ConversationId.IsSet())
562 Объявляет — auto& Message = MessageOptions.Message;
563 Операция — (void)TestEqual(TEXT("MessageRole"), Message.MessageRole, EMessageRole::User)
564 Если (!TestEqual(TEXT("MessageContentNum"), Message.MessageContent.Num(), 2))
564   Возвращает false
566 Объявляет — auto& VisibleMessageContent = Message.MessageContent[0];
567 Объявляет — auto& HiddenMessageContent = Message.MessageContent[1];
568 Если (!( TestEqual( TEXT("VisibleContentType"), VisibleMessageContent.ContentType, EMessageContentType::Text) && TestTrue(TEXT("VisibleContentVisibleToUser"), VisibleMessageContent.bVisibleToUser) && TestEqual( TEXT("HiddenContentType"), HiddenMessageContent.ContentType, EMessageContentType::Text) && TestFalse(TEXT("HiddenContentVisibleToUser"), HiddenMessageContent.bVisibleToUser)))
578   Возвращает false
580 Объявляет — auto& VisibleTextMessageContent = VisibleMessageContent.Content.Get<FTextMessageContent>();
581 Операция — (void)TestEqual(TEXT("VisibleText"), VisibleTextMessageContent.Text, VisibleMessage)
583 Объявляет — auto& HiddenTextMessageContent = HiddenMessageContent.Content.Get<FTextMessageContent>();
584 Операция — (void)TestEqual(TEXT("HiddenText"), HiddenTextMessageContent.Text, HiddenContext)
585 Возвращает true
```

<a id="sym-204356"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestConstruct::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 593 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestConstruct::RunTest(const FString & UnusedParameters)
```

AST · строки 593–605

```
595 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
596 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
597 Операция — (void)TestEqual( TEXT("LoadState"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
601 Возвращает TestEqual( TEXT("NoWebApis"), WebApplicationWithTracker.WebApiTracker.WebApis.Num(), 0)
```

<a id="sym-204357"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestOnBeforeNavigation::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 612 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestOnBeforeNavigation::RunTest(const FString & UnusedParameters)
```

AST · строки 612–628

```
614 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
615 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
616 Вызывает WebApplication->OnBeforeNavigation( WebApplicationWithTracker.Config.MainUrl, CreateWebNavigationRequestForLink())
618 Операция — (void)TestEqual( TEXT("StillLoading"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
622 Вызывает WebApplication->OnBeforeNavigation( TEXT("https://not.assistant.url"), CreateWebNavigationRequestForLink())
624 Операция — (void)TestEqual( TEXT("StillLoading"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
627 Возвращает true
```

<a id="sym-204358"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestAgentEnvironmentRestoredAfterReload::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 635 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestAgentEnvironmentRestoredAfterReload::RunTest(const FString & UnusedParameters)
```

AST · строки 635–652

```
638 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
639 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
642 Если (!WebApplicationWithTracker.EnsureInitialized())
642   Возвращает false
645 Вызывает WebApplication->OnBeforeNavigation( WebApplicationWithTracker.Config.MainUrl, CreateWebNavigationRequestForLink())
649 Если (!WebApplicationWithTracker.EnsureInitialized())
649   Возвращает false
651 Возвращает true
```

<a id="sym-204359"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestOnPageLoadError::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 659 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestOnPageLoadError::RunTest(const FString & UnusedParameters)
```

AST · строки 659–670

```
661 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
662 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
663 Операция — (void)WebApplication->OnBeforeNavigation( WebApplicationWithTracker.Config.MainUrl, CreateWebNavigationRequestForLink())
665 Вызывает WebApplication->OnPageLoadError()
666 Операция — (void)TestEqual( TEXT("ErrorOccurred"), WebApplication->GetLoadState(), FWebApplication::ELoadState::Error)
669 Возвращает true
```

<a id="sym-204360"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadNonMainPage::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 677 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadNonMainPage::RunTest(const FString & UnusedParameters)
```

AST · строки 677–690

```
680 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
681 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
682 Объявляет — const TCHAR* NonAssistantPage = TEXT("https://unrealengine.com");
683 Операция — (void)WebApplication->OnBeforeNavigation( NonAssistantPage, CreateWebNavigationRequestForLink())
685 Вызывает WebApplication->OnPageLoadComplete()
686 Операция — (void)TestEqual( TEXT("NotLoaded"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
689 Возвращает true
```

<a id="sym-204361"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPage::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 697 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPage::RunTest(const FString & UnusedParameters)
```

AST · строки 697–702

```
699 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
700 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
701 Возвращает WebApplicationWithTracker.EnsureInitialized()
```

<a id="sym-204362"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageIsInitializedFails::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 709 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageIsInitializedFails::RunTest(const FString & UnusedParameters)
```

AST · строки 709–729

```
712 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
713 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
714 Вызывает WebApplicationWithTracker.NavigateToMainUrl()
716 Объявляет — auto FakeWebApi = WebApplicationWithTracker.GetWebApi();
717 Если (!FakeWebApi)
717   Возвращает false
719 Объявляет — FWebApiBoolResult Result;
720 Операция — (void)FakeWebApi->TestExpectAsyncFunctionCallAndComplete( *this, TEXT(""), *FFakeWebApi::GetWebApiAvailableFunction(), TEXT(""), *Result.ToJson(false), false)
724 Операция — (void)TestEqual( TEXT("NotLoaded"), WebApplication->GetLoadState(), FWebApplication::ELoadState::NotLoaded)
728 Возвращает true
```

<a id="sym-204363"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageIsInitializedFailsWithError::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 736 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageIsInitializedFailsWithError::RunTest(const FString & UnusedParameters)
```

AST · строки 736–756

```
739 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
740 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
741 Вызывает WebApplicationWithTracker.NavigateToMainUrl()
743 Объявляет — const TCHAR* ErrorJson = FWebApplicationWithTracker::ExpectJavaScriptError(*this);
744 Объявляет — auto FakeWebApi = WebApplicationWithTracker.GetWebApi();
745 Если (!FakeWebApi)
745   Возвращает false
747 Операция — (void)FakeWebApi->TestExpectAsyncFunctionCallAndComplete( *this, TEXT(""), *FFakeWebApi::GetWebApiAvailableFunction(), TEXT(""), ErrorJson, true)
751 Операция — (void)TestEqual( TEXT("FailedToLoad"), WebApplication->GetLoadState(), FWebApplication::ELoadState::Error)
755 Возвращает true
```

<a id="sym-204364"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageUpdateEnvironmentFails::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 763 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestPageLoadMainPageUpdateEnvironmentFails::RunTest(const FString & UnusedParameters)
```

AST · строки 763–790

```
766 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
767 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
768 Вызывает WebApplicationWithTracker.NavigateToMainUrl()
770 Операция — (void)WebApplicationWithTracker.TestExpectIsInitialized()
771 Операция — (void)WebApplicationWithTracker.TestExpectUpdateGlobalLocale()
773 Объявляет — const TCHAR* ErrorJson = FWebApplicationWithTracker::ExpectJavaScriptError(*this);
774 Объявляет — auto FakeWebApi = WebApplicationWithTracker.GetWebApi();
775 Если (!FakeWebApi)
775   Возвращает false
777 Операция — (void)FakeWebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("addAgentEnvironment"), *WebApplication->GetAgentEnvironment(IsUefnMode())->ToJson(false), ErrorJson, true)
782 Операция — (void)TestEqual( TEXT("SetAgentEnvironmentNotCalled"), FakeWebApi->FindExecutedAsyncFunctions(nullptr, TEXT("setAgentEnvironment")).Num(), 0)
786 Операция — (void)TestEqual( TEXT("FailedToLoad"), WebApplication->GetLoadState(), FWebApplication::ELoadState::Error)
789 Возвращает true
```

<a id="sym-204365"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestChangeUefnMode::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 797 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestChangeUefnMode::RunTest(const FString & UnusedParameters)
```

AST · строки 797–833

```
799 Объявляет — auto UefnModeConsoleVariableRestorer = MakeShared<ScopedUefnModeConsoleVariableRestorer>();
800 Объявляет — auto WebApplicationWithTracker = MakeShared<FWebApplicationWithTracker>(*this);
801 Если (!WebApplicationWithTracker->EnsureInitialized())
801   Возвращает false
804 Объявляет — auto FakeWebApi = WebApplicationWithTracker->GetWebApi();
805 Если (!FakeWebApi)
805   Возвращает false
806 Вызывает FakeWebApi->ExecutedAsyncFunctions.Empty()
809 Объявляет — bool bExpectedUefnMode = !IsUefnMode();
810 Объявляет — auto* UefnModeVariable = FindUefnModeConsoleVariable();
811 Если (!TestTrue(TEXT("UEFNVar"), UefnModeVariable ? true : false))
811   Возвращает false
812 Вызывает UefnModeVariable->Set(bExpectedUefnMode)
815 Вызывает AddCommand( new FDelayedFunctionLatentCommand( [this, UefnModeConsoleVariableRestorer, WebApplicationWithTracker, bExpectedUefnMode] { auto AgentEnvironmentHandle = WebApplicationWithTracker->TestExpectAddAgentEnvironment( TOptional<bool>(bExpectedUefnMode)); return AgentEnvironmentHandle.IsValid() && WebApplicationWithTracker->TestExpectSetAgentEnvironment( AgentEnvironmentHandle->Id) && TestEqual( TEXT("Loaded"), WebApplicationWithTracker->WebApplication->GetLoadState(), FWebApplication::ELoadState::Complete); }, ConsoleVariableUpdateDelayInSeconds))
832 Возвращает true
```

<a id="sym-204366"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestChangeUefnMode::RunTest::__anon0b8cf10c1002

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 819 · function

```
UE::AIAssistant::FAIAssistantWebApplicationTestChangeUefnMode::RunTest::__anon0b8cf10c1002
```

Лямбда AST · строки 819–830

```
817 Захват лямбды — [this, UefnModeConsoleVariableRestorer, WebApplicationWithTracker, bExpectedUefnMode]
820 Объявляет — auto AgentEnvironmentHandle = WebApplicationWithTracker->TestExpectAddAgentEnvironment( TOptional<bool>(bExpectedUefnMode));
823 Возвращает AgentEnvironmentHandle.IsValid() && WebApplicationWithTracker->TestExpectSetAgentEnvironment( AgentEnvironmentHandle->Id) && TestEqual( TEXT("Loaded"), WebApplicationWithTracker->WebApplication->GetLoadState(), FWebApplication::ELoadState::Complete)
```

<a id="sym-204367"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCultureChanged::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 840 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCultureChanged::RunTest(const FString & UnusedParameters)
```

AST · строки 840–852

```
842 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
843 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
844 Если (!WebApplicationWithTracker.EnsureInitialized())
844   Возвращает false
846 Объявляет — auto WebApi = WebApplicationWithTracker.GetWebApi();
847 Если (!WebApi)
847   Возвращает false
848 Вызывает WebApi->ExecutedAsyncFunctions.Empty()
850 Вызывает FInternationalization::Get().OnCultureChanged().Broadcast()
851 Возвращает WebApplicationWithTracker.TestExpectUpdateGlobalLocale()
```

<a id="sym-204368"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationNotLoaded::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 859 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationNotLoaded::RunTest(const FString & UnusedParameters)
```

AST · строки 859–870

```
862 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
863 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
865 Вызывает WebApplication->CreateConversation()
867 Операция — (void)TestEqual( TEXT("NoWebApis"), WebApplicationWithTracker.WebApiTracker.WebApis.Num(), 0)
869 Возвращает true
```

<a id="sym-204369"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationSuccessful::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 877 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationSuccessful::RunTest(const FString & UnusedParameters)
```

AST · строки 877–890

```
880 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
881 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
882 Если (!WebApplicationWithTracker.EnsureInitialized())
882   Возвращает false
884 Вызывает WebApplication->CreateConversation()
885 Объявляет — auto WebApi = WebApplicationWithTracker.GetWebApi();
886 Если (!WebApi)
886   Возвращает false
888 Операция — (void)WebApplicationWithTracker.TestExpectCreateConversation()
889 Возвращает true
```

<a id="sym-204370"></a>

## UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationFailure::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 897 · function

```
bool UE::AIAssistant::FAIAssistantWebApplicationTestCreateConversationFailure::RunTest(const FString & UnusedParameters)
```

AST · строки 897–912

```
900 Объявляет — FWebApplicationWithTracker WebApplicationWithTracker(*this);
901 Объявляет — auto WebApplication = WebApplicationWithTracker.WebApplication;
902 Если (!WebApplicationWithTracker.EnsureInitialized())
902   Возвращает false
904 Вызывает WebApplication->CreateConversation()
905 Объявляет — auto WebApi = WebApplicationWithTracker.GetWebApi();
906 Если (!WebApi)
906   Возвращает false
908 Объявляет — const TCHAR* ErrorJson = FWebApplicationWithTracker::ExpectJavaScriptError(*this);
909 Операция — (void)WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("createConversation"), TEXT(""), ErrorJson, true)
911 Возвращает true
```

<a id="sym-204371"></a>

## UE::AIAssistant::CreateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 920 · function

```
UE::AIAssistant::CreateConversation(bool bAddToolResponse)
```

AST · строки 920–941

```
922 Объявляет — FConversation Conversation;
923 Записывает в Conversation.Descriptor.ConversationId значение MakeConversationId(1)
924 Вызывает Conversation.Messages.Add(MakeAgentTextMessage(0, TEXT("How are you today?")))
925 Объявляет — FToolCallContent ToolCallContent = MakeToolCallContent( FString(ToolsetName) + TEXT(".") + ToolName, TEXT("{}"), MakeTuple(1, 0));
929 Вызывает Conversation.Messages.Add(MakeAgentToolCallMessage(1, { ToolCallContent }))
930 Если (bAddToolResponse)
932   Вызывает Conversation.Messages.Add(MakeUserToolResponseMessage( 2, { MakeToolResponseContent( ToolCallContent.ToolCallId.GetValue(), ToolCallContent.Name, TEXT(R"json({"value":"hey"})json"), TOptional(true), TOptional<FString>()) }))
939 Вызывает Conversation.Messages.Add(MakeUserTextMessage(3, TEXT("I'm fine, and you?")))
940 Возвращает Conversation
```

<a id="sym-204372"></a>

## UE::AIAssistant::UpdateConversation

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 944 · function

```
bool UE::AIAssistant::UpdateConversation(const FConversation & Conversation)
```

AST · строки 944–956

```
946 Объявляет — auto& MaybeConversationId = Conversation.Descriptor.ConversationId;
947 Если (!TestTrue(TEXT("Has Conversation ID"), MaybeConversationId.IsSet()))
947   Возвращает false
948 Объявляет — const FConversationId& Id = Conversation.Descriptor.ConversationId.GetValue();
950 Если (!(WebApplication && WebApi))
950   Возвращает false
951 Объявляет — auto Future = WebApplication->OnConversationUpdate(Id);
952 Операция — (void)WebApi->TestExpectAsyncFunctionCallAndComplete( *this, nullptr, TEXT("getConversation"), *Id.ToJson(false), *Conversation.ToJson(false), false)
955 Возвращает TestTrue(TEXT("OnConversationUpdate_Success"), Future.Get().HasValue())
```

<a id="sym-204373"></a>

## UE::AIAssistant::EnsureToolCalled

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 958 · function

```
void UE::AIAssistant::EnsureToolCalled()
```

AST · строки 958–963

```
960 Если (!FakeToolset)
960   Завершает вызов без значения
961 Объявляет — const auto& Results = FakeToolset->ToolResultsByName.Find(ToolName);
962 Вызывает TestTrue(TEXT("Tool called"), Results && Results->Num() == 1)
```

<a id="sym-204374"></a>

## UE::AIAssistant::EnsureToolNotCalled

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebApplicationTest.cpp, строка 965 · function

```
void UE::AIAssistant::EnsureToolNotCalled()
```

AST · строки 965–970

```
967 Если (!FakeToolset)
967   Завершает вызов без значения
968 Объявляет — const auto& Results = FakeToolset->ToolResultsByName.Find(ToolName);
969 Вызывает TestTrue(TEXT("Tool not called"), !Results || Results->Num() == 0)
```

<a id="sym-204375"></a>

## FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 37 · function

```
FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester(FAutomationTestBase & InAutomationTestBase,const EFakeWebPageLoadState InFakeWebPageLoadState)
```

AST · строки 37–73

```
37 Инициализирует — : AutomationTestBase(InAutomationTestBase), FakeWebPageLoadState(InFakeWebPageLoadState)
41 Вызывает SAssignNew(AIAssistantWebConnectionWidget, SAIAssistantWebConnectionWidget) .bUseReconnectingTicker(false) // ..we can't use the ticker during these tests .OnRequestConnectionState([this]() -> SAIAssistantWebConnectionWidget::EConnectionState { // This lambda simulates how SAIAssistantWebBrowser would react to being told to reconnect. // We have a fake state that simulates whether connection is possible. if (FakeWebPageLoadState == EFakeWebPageLoadState::LoadError) { return SAIAssistantWebConnectionWidget::EConnectionState::Disconnected; } else if (FakeWebPageLoadState == EFakeWebPageLoadState::LoadComplete) { return SAIAssistantWebConnectionWidget::EConnectionState::Connected; } else { return SAIAssistantWebConnectionWidget::EConnectionState::Reconnecting; } }) .OnConnected_Lambda([this]() -> void { ++ConnectedEventCount; }) .OnDisconnected_Lambda([this]() -> void { ++DisconnectedEventCount; }) .OnReconnect_Lambda([this]() -> void { ++ReconnectEventCount; })
```

<a id="sym-204376"></a>

## FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 44 · function

```
SAIAssistantWebConnectionWidget::EConnectionState FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80102()
```

Лямбда AST · строки 44–60

```
43 Захват лямбды — [this]
48 Если (FakeWebPageLoadState == EFakeWebPageLoadState::LoadError)
50   Возвращает SAIAssistantWebConnectionWidget::EConnectionState::Disconnected
52 Иначе
52   Если (FakeWebPageLoadState == EFakeWebPageLoadState::LoadComplete)
54     Возвращает SAIAssistantWebConnectionWidget::EConnectionState::Connected
56   Иначе
58     Возвращает SAIAssistantWebConnectionWidget::EConnectionState::Reconnecting
```

<a id="sym-204377"></a>

## FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 62 · function

```
void FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80202()
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Операция — ++ConnectedEventCount
```

<a id="sym-204378"></a>

## FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 66 · function

```
void FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80302()
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [this]
67 Операция — ++DisconnectedEventCount
```

<a id="sym-204379"></a>

## FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 70 · function

```
void FAIAssistantFakeWebConnectionWidgetTester::FAIAssistantFakeWebConnectionWidgetTester::__anon7af3aea80402()
```

Лямбда AST · строки 70–72

```
69 Захват лямбды — [this]
71 Операция — ++ReconnectEventCount
```

<a id="sym-204380"></a>

## FAIAssistantFakeWebConnectionWidgetTester::GetAIAssistantWebConnectionWidget

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 79 · function

```
TSharedPtr<SAIAssistantWebConnectionWidget> FAIAssistantFakeWebConnectionWidgetTester::GetAIAssistantWebConnectionWidget() const
```

AST · строки 79–82

```
81 Возвращает AIAssistantWebConnectionWidget
```

<a id="sym-204381"></a>

## FAIAssistantFakeWebConnectionWidgetTester::GetTestStep

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 88 · function

```
unsigned int FAIAssistantFakeWebConnectionWidgetTester::GetTestStep() const
```

AST · строки 88–91

```
90 Возвращает TestStep
```

<a id="sym-204382"></a>

## FAIAssistantFakeWebConnectionWidgetTester::UpdateReconnectingAndAdvanceTestStep

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 96 · function

```
void FAIAssistantFakeWebConnectionWidgetTester::UpdateReconnectingAndAdvanceTestStep()
```

AST · строки 96–101

```
98 Вызывает AIAssistantWebConnectionWidget->UpdateReconnecting()
100 Операция — TestStep++
```

<a id="sym-204383"></a>

## FAIAssistantFakeWebConnectionWidgetTester::TestConnectionEventCounts

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 111 · function

```
bool FAIAssistantFakeWebConnectionWidgetTester::TestConnectionEventCounts(const unsigned int ExpectedConnectedEventCount,const unsigned int ExpectedDisconnectedEventCount,const unsigned int ExpectedReconnectEventCount) const
```

AST · строки 111–127

```
116 Объявляет — auto GetTestWhat = [&](const FString& ValueName) -> FString { return FString::Printf(TEXT("Test_%d_%s"), TestStep, *ValueName); };
121 Объявляет — bool bOk = true;
122 Обновляет bOk операцией &= с AutomationTestBase.TestEqual(GetTestWhat("ConnectedEventCount"), ConnectedEventCount, ExpectedConnectedEventCount)
123 Обновляет bOk операцией &= с AutomationTestBase.TestEqual(GetTestWhat("DisconnectedEventCount"), DisconnectedEventCount, ExpectedDisconnectedEventCount)
124 Обновляет bOk операцией &= с AutomationTestBase.TestEqual(GetTestWhat("ReconnectEventCount"), ReconnectEventCount, ExpectedReconnectEventCount)
126 Возвращает bOk
```

<a id="sym-204384"></a>

## FAIAssistantFakeWebConnectionWidgetTester::TestConnectionEventCounts::__anon7af3aea80502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 117 · function

```
FString FAIAssistantFakeWebConnectionWidgetTester::TestConnectionEventCounts::__anon7af3aea80502(const FString& ValueName)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&]
118 Возвращает FString::Printf(TEXT("Test_%d_%s"), TestStep, *ValueName)
```

<a id="sym-204385"></a>

## AIAssistantWebConnectionTestDisconnectTwice::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 151 · function

```
bool AIAssistantWebConnectionTestDisconnectTwice::RunTest(const FString & Parameters)
```

AST · строки 151–187

```
155 Объявляет — FAIAssistantFakeWebConnectionWidgetTester Tester(*this, FAIAssistantFakeWebConnectionWidgetTester::EFakeWebPageLoadState::LoadComplete/*but doesn't matter here*/);
157 Цикл с условием — while (true)
159   Если (Tester.GetTestStep() == 0)
161     Операция — (void) Tester.TestConnectionEventCounts(0, 0, 0)
163     Вызывает Tester.GetAIAssistantWebConnectionWidget()->Disconnect()
164     Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
166   Иначе
166     Если (Tester.GetTestStep() == 1)
168       Операция — (void) Tester.TestConnectionEventCounts(0, 1, 0)
170       Вызывает Tester.GetAIAssistantWebConnectionWidget()->Disconnect()
171       Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
173     Иначе
173       Если (Tester.GetTestStep() == 2)
175         Операция — (void) Tester.TestConnectionEventCounts(0, 1, 0)
177         Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
179       Иначе
181         Выходит из ближайшего цикла или switch — break;
186 Возвращает true
```

<a id="sym-204386"></a>

## AIAssistantWebConnectionTestReconnectTwiceWhenLoadComplete::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 200 · function

```
bool AIAssistantWebConnectionTestReconnectTwiceWhenLoadComplete::RunTest(const FString & Parameters)
```

AST · строки 200–243

```
204 Объявляет — FAIAssistantFakeWebConnectionWidgetTester Tester(*this, FAIAssistantFakeWebConnectionWidgetTester::EFakeWebPageLoadState::LoadComplete);
206 Цикл с условием — while (true)
208   Если (Tester.GetTestStep() == 0)
210     Операция — (void) Tester.TestConnectionEventCounts(0, 0, 0)
212     Вызывает Tester.GetAIAssistantWebConnectionWidget()->Disconnect()
213     Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
215   Иначе
215     Если (Tester.GetTestStep() == 1)
217       Операция — (void) Tester.TestConnectionEventCounts(0, 1, 0)
219       Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
220       Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
222     Иначе
222       Если (Tester.GetTestStep() == 2)
224         Операция — (void) Tester.TestConnectionEventCounts(1, 1, 1)
226         Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
227         Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
229       Иначе
229         Если (Tester.GetTestStep() == 3)
231           Операция — (void) Tester.TestConnectionEventCounts(1, 1, 1)
233           Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
235         Иначе
237           Выходит из ближайшего цикла или switch — break;
242 Возвращает true
```

<a id="sym-204387"></a>

## AIAssistantWebConnectionTestReconnectTwiceWhenLoadError::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 256 · function

```
bool AIAssistantWebConnectionTestReconnectTwiceWhenLoadError::RunTest(const FString & Parameters)
```

AST · строки 256–299

```
260 Объявляет — FAIAssistantFakeWebConnectionWidgetTester Tester(*this, FAIAssistantFakeWebConnectionWidgetTester::EFakeWebPageLoadState::LoadError);
262 Цикл с условием — while (true)
264   Если (Tester.GetTestStep() == 0)
266     Операция — (void) Tester.TestConnectionEventCounts(0, 0, 0)
268     Вызывает Tester.GetAIAssistantWebConnectionWidget()->Disconnect()
269     Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
271   Иначе
271     Если (Tester.GetTestStep() == 1)
273       Операция — (void) Tester.TestConnectionEventCounts(0, 1, 0)
275       Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
276       Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
278     Иначе
278       Если (Tester.GetTestStep() == 2)
280         Операция — (void) Tester.TestConnectionEventCounts(0, 2, 1)
282         Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
283         Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
285       Иначе
285         Если (Tester.GetTestStep() == 3)
287           Операция — (void) Tester.TestConnectionEventCounts(0, 3, 2)
289           Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
291         Иначе
293           Выходит из ближайшего цикла или switch — break;
298 Возвращает true
```

<a id="sym-204388"></a>

## AIAssistantWebConnectionTestReconnectTwiceWhenLoadPending::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebConnectionTest.cpp, строка 312 · function

```
bool AIAssistantWebConnectionTestReconnectTwiceWhenLoadPending::RunTest(const FString & Parameters)
```

AST · строки 312–355

```
316 Объявляет — FAIAssistantFakeWebConnectionWidgetTester Tester(*this, FAIAssistantFakeWebConnectionWidgetTester::EFakeWebPageLoadState::LoadPending);
318 Цикл с условием — while (true)
320   Если (Tester.GetTestStep() == 0)
322     Операция — (void) Tester.TestConnectionEventCounts(0, 0, 0)
324     Вызывает Tester.GetAIAssistantWebConnectionWidget()->Disconnect()
325     Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
327   Иначе
327     Если (Tester.GetTestStep() == 1)
329       Операция — (void) Tester.TestConnectionEventCounts(0, 1, 0)
331       Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
332       Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
334     Иначе
334       Если (Tester.GetTestStep() == 2)
336         Операция — (void) Tester.TestConnectionEventCounts(0, 1, 1)
338         Вызывает Tester.GetAIAssistantWebConnectionWidget()->StartReconnecting()
339         Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
341       Иначе
341         Если (Tester.GetTestStep() == 3)
343           Операция — (void) Tester.TestConnectionEventCounts(0, 1, 1)
345           Вызывает Tester.UpdateReconnectingAndAdvanceTestStep()
347         Иначе
349           Выходит из ближайшего цикла или switch — break;
354 Возвращает true
```

<a id="sym-204389"></a>

## CreateUObject

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptDelegateBinderTest.cpp, строка 18 · function

```
TStrongObjectPtr<UAIAssistantTestObject> CreateUObject()
```

AST · строки 18–21

```
20 Возвращает TStrongObjectPtr<UAIAssistantTestObject>(NewObject<UAIAssistantTestObject>())
```

<a id="sym-204390"></a>

## FAIAssistantWebJavaScriptDelegateBinderTestBindUnbind::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptDelegateBinderTest.cpp, строка 30 · function

```
bool FAIAssistantWebJavaScriptDelegateBinderTestBindUnbind::RunTest(const FString & UnusedParameters)
```

AST · строки 30–40

```
33 Объявляет — auto Object = CreateUObject();
34 Объявляет — FFakeWebJavaScriptDelegateBinder Binder;
35 Вызывает Binder.BindUObject(ObjectName, Object.Get())
36 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 1, Binder.BoundObjects.Num())
37 Вызывает Binder.UnbindUObject(ObjectName, Object.Get())
38 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 0, Binder.BoundObjects.Num())
39 Возвращает true
```

<a id="sym-204391"></a>

## FAIAssistantScopedWebJavaScriptDelegateBinderTestBindUnbind::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptDelegateBinderTest.cpp, строка 47 · function

```
bool FAIAssistantScopedWebJavaScriptDelegateBinderTestBindUnbind::RunTest(const FString & UnusedParameters)
```

AST · строки 47–58

```
50 Объявляет — auto Object = CreateUObject();
51 Объявляет — FFakeWebJavaScriptDelegateBinder Binder;
53 Объявляет — FScopedWebJavaScriptDelegateBinder ScopedBinder(Binder, ObjectName, Object.Get());
54 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 1, Binder.BoundObjects.Num())
56 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 0, Binder.BoundObjects.Num())
57 Возвращает true
```

<a id="sym-204392"></a>

## UE::AIAssistant::FWebJavaScriptResultDelegateAccessor::CallHandleResult

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateAccessor.h, строка 16 · function

```
void UE::AIAssistant::FWebJavaScriptResultDelegateAccessor::CallHandleResult(UAIAssistantWebJavaScriptResultDelegate & Delegate,const FString & HandlerId,const FString & ResultJson,bool bResultJsonIsError)
```

Передаёт управление Delegate.HandleResult с аргументами HandlerId, ResultJson, bResultJsonIsError. Сам вызов записан как отдельная инструкция.

AST · строки 16–21

```
20 Вызывает Delegate.HandleResult(HandlerId, ResultJson, bResultJsonIsError)
```

<a id="sym-204393"></a>

## UE::AIAssistant::FWebJavaScriptResultDelegateAccessor::GetResultHandlersById

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateAccessor.h, строка 25 · function

```
const TMap<FString,TSharedPtr<UAIAssistantWebJavaScriptResultDelegate::FResultHandler>> & UE::AIAssistant::FWebJavaScriptResultDelegateAccessor::GetResultHandlersById(UAIAssistantWebJavaScriptResultDelegate & Delegate)
```

AST · строки 25–28

```
27 Возвращает Delegate.ResultHandlersById
```

<a id="sym-204394"></a>

## FAIAssistantWebJavaScriptResultDelegateTestGetName::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 26 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestGetName::RunTest(const FString & UnusedParameters)
```

AST · строки 26–46

```
29 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
31 Объявляет — FString Name = ResultDelegate->GetName();
32 Операция — (void)TestEqual( TEXT("NameStartsWithBaseName"), Name.Left(UAIAssistantWebJavaScriptResultDelegate::BaseName.Len()), UAIAssistantWebJavaScriptResultDelegate::BaseName)
36 Операция — (void)TestNotEqual( TEXT("NameHasUniqueTail"), Name.Right( Name.Len() - Name.Left(UAIAssistantWebJavaScriptResultDelegate::BaseName.Len()).Len()), TEXT(""))
43 Объявляет — const FString& AnotherName = ResultDelegate->GetName();
44 Операция — (void)TestEqual(TEXT("NameDoesNotChange"), Name, AnotherName)
45 Возвращает true
```

<a id="sym-204395"></a>

## FAIAssistantWebJavaScriptResultDelegateTestBindUnbind::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 53 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestBindUnbind::RunTest(const FString & UnusedParameters)
```

AST · строки 53–64

```
56 Объявляет — FFakeWebJavaScriptDelegateBinder Binder;
57 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
59 Вызывает ResultDelegate->Bind(Binder)
60 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 1, Binder.BoundObjects.Num())
61 Вызывает ResultDelegate->Unbind()
62 Операция — (void)TestEqual(TEXT("NumberOfBoundObjects"), 0, Binder.BoundObjects.Num())
63 Возвращает true
```

<a id="sym-204396"></a>

## FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 71 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 71–85

```
74 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
77 Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandler( [](UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; });
83 Операция — (void)TestNotEqual(TEXT("HandlerId"), TEXT(""), HandlerId)
84 Возвращает true
```

<a id="sym-204397"></a>

## FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandler::RunTest::__anonb357aa290102

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 80 · function

```
UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandler::RunTest::__anonb357aa290102(UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&)
```

Лямбда AST · строки 80–82

```
78 Захват лямбды — []
81 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
```

<a id="sym-204398"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 92 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestCallResultHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 92–122

```
95 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
98 Перебор — for (bool bExpectedJsonResultIsError : TStaticArray<bool, 2>{ true, false })
100   Объявляет — const FString ExpectedJsonResult = TEXT("{'answer': 42}");
101   Объявляет — bool bCalledHandler = false;
102   Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandler( [this, &ExpectedJsonResult, bExpectedJsonResultIsError, &bCalledHandler]( UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&& ResultHandlerContext) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { (void)TestEqual( TEXT("JsonResult"), ExpectedJsonResult, ResultHandlerContext.Json); (void)TestEqual( TEXT("bJsonResultIsError"), bExpectedJsonResultIsError, ResultHandlerContext.bJsonIsError); bCalledHandler = true; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; });
117   Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, HandlerId, ExpectedJsonResult, bExpectedJsonResultIsError)
119   Операция — (void)TestTrue(TEXT("CalledHandler"), bCalledHandler)
121 Возвращает true
```

<a id="sym-204399"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandler::RunTest::__anonb357aa290202

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 106 · function

```
UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus FAIAssistantWebJavaScriptResultDelegateTestCallResultHandler::RunTest::__anonb357aa290202( UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&& ResultHandlerContext)
```

Лямбда AST · строки 106–115

```
103 Захват лямбды — [this, &ExpectedJsonResult, bExpectedJsonResultIsError, &bCalledHandler]
107 Операция — (void)TestEqual( TEXT("JsonResult"), ExpectedJsonResult, ResultHandlerContext.Json)
110 Операция — (void)TestEqual( TEXT("bJsonResultIsError"), bExpectedJsonResultIsError, ResultHandlerContext.bJsonIsError)
113 Записывает в bCalledHandler значение true
114 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
```

<a id="sym-204400"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerOnce::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 129 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerOnce::RunTest(const FString & UnusedParameters)
```

AST · строки 129–156

```
132 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
135 Объявляет — bool bWasCalled = false;
136 Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandler( [&bWasCalled](UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { bWasCalled = true; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; });
143 Операция — (void)TestEqual( TEXT("NumberOfHandlers"), 1, FWebJavaScriptResultDelegateAccessor::GetResultHandlersById( *ResultDelegate).Num())
148 Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, HandlerId, TEXT(""), false)
150 Операция — (void)TestTrue(TEXT("HandlerCalled"), bWasCalled)
151 Операция — (void)TestEqual( TEXT("NumberOfHandlers"), 0, FWebJavaScriptResultDelegateAccessor::GetResultHandlersById( *ResultDelegate).Num())
155 Возвращает true
```

<a id="sym-204401"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerOnce::RunTest::__anonb357aa290302

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 139 · function

```
UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerOnce::RunTest::__anonb357aa290302(UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&)
```

Лямбда AST · строки 139–142

```
137 Захват лямбды — [&bWasCalled]
140 Записывает в bWasCalled значение true
141 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
```

<a id="sym-204402"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerMultiple::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 163 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerMultiple::RunTest(const FString & UnusedParameters)
```

AST · строки 163–193

```
166 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
169 Объявляет — int NumberOfCalls = 0;
170 Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandler( [&NumberOfCalls]( UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&) mutable -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { NumberOfCalls++; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
179 Цикл — for (int i = 0; i < 2; ++i)
181   Операция — (void)TestEqual(TEXT("ExpectedNumberOfCallsBefore"), i, NumberOfCalls)
182   Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, HandlerId, TEXT(""), false)
185   Операция — (void)TestEqual(TEXT("ExpectedNumberOfCallsAfter"), i + 1, NumberOfCalls)
188 Операция — (void)TestEqual( TEXT("NumberOfHandlers"), 1, FWebJavaScriptResultDelegateAccessor::GetResultHandlersById( *ResultDelegate).Num())
192 Возвращает true
```

<a id="sym-204403"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerMultiple::RunTest::__anonb357aa290402

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 174 · function

```
FAIAssistantWebJavaScriptResultDelegateTestCallResultHandlerMultiple::RunTest::__anonb357aa290402( UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&)
```

Лямбда AST · строки 174–177

```
171 Захват лямбды — [&NumberOfCalls]
175 Операция — NumberOfCalls++
176 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204404"></a>

## FAIAssistantWebJavaScriptResultDelegateTestFormatJavaScriptHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 200 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestFormatJavaScriptHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 200–215

```
203 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
205 Объявляет — FString HandlerId = TEXT("fake_handler_id");
206 Операция — (void)TestEqual( TEXT("JavaScript"), ResultDelegate->FormatJavaScriptHandler(HandlerId), FString::Printf( TEXT( R"js(window.ue.%s.handleresult)js" R"js(("fake_handler_id", JSON.stringify({0}), {1});)js"), *ResultDelegate->GetName()))
214 Возвращает true
```

<a id="sym-204405"></a>

## FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForFuture::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 222 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForFuture::RunTest(const FString & UnusedParameters)
```

AST · строки 222–242

```
225 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
227 Объявляет — TPair<FString, TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>> ResultHandle = ResultDelegate->RegisterResultHandlerForFuture();
229 Операция — (void)TestNotEqual(TEXT("HandlerId"), TEXT(""), ResultHandle.Key)
230 Операция — (void)TestFalse(TEXT("FutureNotReady"), ResultHandle.Value.IsReady())
232 Объявляет — const FString FakeResultJson(TEXT("result"));
233 Объявляет — const bool bResultJsonIsError = false;
234 Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, ResultHandle.Key, FakeResultJson, bResultJsonIsError)
237 Операция — (void)TestTrue(TEXT("FutureIsReady"), ResultHandle.Value.IsReady())
238 Объявляет — auto Result = ResultHandle.Value.Consume();
239 Операция — (void)TestEqual(TEXT("ResultJson"), FakeResultJson, Result.Json)
240 Операция — (void)TestEqual(TEXT("ResultJsonIsError"), bResultJsonIsError, Result.bJsonIsError)
241 Возвращает true
```

<a id="sym-204406"></a>

## FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForCallback::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 249 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForCallback::RunTest(const FString & UnusedParameters)
```

AST · строки 249–271

```
252 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
254 Объявляет — int CallCount = 0;
255 Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandlerForCallback( [&CallCount](UAIAssistantWebJavaScriptResultDelegate::FResult) mutable -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { CallCount++; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue; });
262 Объявляет — const int ExpectedCalls = 3;
263 Цикл — for (int i = 0; i < ExpectedCalls; ++i)
265   Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, HandlerId, TEXT(""), false)
267   Операция — (void)TestEqual( TEXT("ExpectedNumberOfCalls"), i + 1, CallCount)
270 Возвращает true
```

<a id="sym-204407"></a>

## FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForCallback::RunTest::__anonb357aa290502

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 258 · function

```
FAIAssistantWebJavaScriptResultDelegateTestRegisterResultHandlerForCallback::RunTest::__anonb357aa290502(UAIAssistantWebJavaScriptResultDelegate::FResult)
```

Лямбда AST · строки 258–261

```
256 Захват лямбды — [&CallCount]
259 Операция — CallCount++
260 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Continue
```

<a id="sym-204408"></a>

## FAIAssistantWebJavaScriptResultDelegateTestUnregisterResultHandler::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 278 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestUnregisterResultHandler::RunTest(const FString & UnusedParameters)
```

AST · строки 278–300

```
281 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
283 Объявляет — bool bWasCalled = false;
284 Объявляет — FString HandlerId = ResultDelegate->RegisterResultHandler( [&bWasCalled](UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&) -> UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus { bWasCalled = true; return UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister; });
291 Вызывает ResultDelegate->UnregisterResultHandler(HandlerId)
292 Операция — (void)TestEqual( TEXT("NumberOfHandlers"), 0, FWebJavaScriptResultDelegateAccessor::GetResultHandlersById( *ResultDelegate).Num())
296 Вызывает FWebJavaScriptResultDelegateAccessor::CallHandleResult( *ResultDelegate, HandlerId, TEXT(""), false)
298 Операция — (void)TestFalse(TEXT("HandlerNotCalled"), bWasCalled)
299 Возвращает true
```

<a id="sym-204409"></a>

## FAIAssistantWebJavaScriptResultDelegateTestUnregisterResultHandler::RunTest::__anonb357aa290602

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 287 · function

```
UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus FAIAssistantWebJavaScriptResultDelegateTestUnregisterResultHandler::RunTest::__anonb357aa290602(UAIAssistantWebJavaScriptResultDelegate::FResultHandlerContext&&)
```

Лямбда AST · строки 287–290

```
285 Захват лямбды — [&bWasCalled]
288 Записывает в bWasCalled значение true
289 Возвращает UAIAssistantWebJavaScriptResultDelegate::EHandlerStatus::Unregister
```

<a id="sym-204410"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCompleteAllPendingPromises::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 307 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestCompleteAllPendingPromises::RunTest(const FString & UnusedParameters)
```

AST · строки 307–329

```
310 Объявляет — FFakeWebJavaScriptDelegateBinder Binder;
311 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
313 Вызывает ResultDelegate->Bind(Binder)
314 Объявляет — TPair<FString, TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>> ResultHandle = ResultDelegate->RegisterResultHandlerForFuture();
319 Вызывает ResultDelegate->Unbind()
321 Операция — (void)TestTrue(TEXT("FutureIsReady"), ResultHandle.Value.IsReady())
322 Объявляет — auto Result = ResultHandle.Value.Consume();
323 Операция — (void)TestEqual( TEXT("FutureIsCanceled"), UAIAssistantWebJavaScriptResultDelegate::CanceledError, Result.Json)
327 Операция — (void)TestTrue(TEXT("FutureHasError"), Result.bJsonIsError)
328 Возвращает true
```

<a id="sym-204411"></a>

## FAIAssistantWebJavaScriptResultDelegateTestCompleteAllPendingPromisesOnPreExit::RunTest

Plugins/Experimental/AIAssistant/Source/AIAssistant/Private/Tests/AIAssistantWebJavaScriptResultDelegateTest.cpp, строка 338 · function

```
bool FAIAssistantWebJavaScriptResultDelegateTestCompleteAllPendingPromisesOnPreExit::RunTest(const FString & UnusedParameters)
```

AST · строки 338–360

```
341 Объявляет — FAIAssistantTestOnPreExit OnPreExit;
342 Объявляет — FFakeWebJavaScriptDelegateBinder Binder;
343 Объявляет — TStrongObjectPtr<UAIAssistantWebJavaScriptResultDelegate> ResultDelegate( NewObject<UAIAssistantWebJavaScriptResultDelegate>());
345 Вызывает ResultDelegate->Bind(Binder, OnPreExit)
346 Объявляет — TPair<FString, TFuture<UAIAssistantWebJavaScriptResultDelegate::FResult>> ResultHandle = ResultDelegate->RegisterResultHandlerForFuture();
350 Вызывает OnPreExit.Broadcast()
352 Операция — (void)TestTrue(TEXT("FutureIsReady"), ResultHandle.Value.IsReady())
353 Объявляет — auto Result = ResultHandle.Value.Consume();
354 Операция — (void)TestEqual( TEXT("FutureIsCanceled"), UAIAssistantWebJavaScriptResultDelegate::CanceledError, Result.Json)
358 Операция — (void)TestTrue(TEXT("FutureHasError"), Result.bJsonIsError)
359 Возвращает true
```

<a id="sym-204412"></a>

## UE::AIAssistant::FConversationId::operator ==

Plugins/Experimental/AIAssistant/Source/AIAssistant/Public/AIAssistantConversationId.h, строка 20 · function

```
bool UE::AIAssistant::FConversationId::operator ==(const FConversationId & Other) const
```

AST · строки 20–23

```
22 Возвращает Id == Other.Id && Type == Other.Type
```

<a id="sym-204413"></a>

## UE::AIAssistant::MakeConversationId

Plugins/Experimental/AIAssistant/Source/AIAssistant/Public/AIAssistantConversationId.h, строка 36 · function

```
FConversationId UE::AIAssistant::MakeConversationId(FString Id)
```

AST · строки 36–42

```
38 Объявляет — FConversationId ConvId;
39 Записывает в ConvId.Id значение MoveTemp(Id)
40 Записывает в ConvId.Type значение TEXT("ConversationId")
41 Возвращает ConvId
```

<a id="sym-204414"></a>

## GetTypeHash

Plugins/Experimental/AIAssistant/Source/AIAssistant/Public/AIAssistantConversationId.h, строка 45 · function

```
uint32 GetTypeHash(const UE::AIAssistant::FConversationId & Id)
```

AST · строки 45–48

```
47 Возвращает HashCombine(GetTypeHash(Id.Id), GetTypeHash(Id.Type))
```

<a id="sym-204415"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMF.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FAMF)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204416"></a>

## FAMF::FAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMF.cpp, строка 9 · function

```
FAMF::FAMF()
```

AST · строки 9–43

```
11 Ветка препроцессора — #if PLATFORM_WINDOWS
13   Если (!FPlatformMisc::VerifyWindowsVersion(6, 2))
15     Завершает вызов без значения
19 Ветка препроцессора — #ifdef AMF_DLL_NAMEA
21   Ветка препроцессора — #if PLATFORM_LINUX && PLATFORM_DESKTOP
22     Записывает в DllHandle значение dlopen( AMF_DLL_NAMEA, RTLD_LAZY | RTLD_NOLOAD | RTLD_GLOBAL )
23     Ветка препроцессора — #else
24       Записывает в DllHandle значение FPlatformProcess::GetDllHandle(TEXT(AMF_DLL_NAMEA))
28 Если (DllHandle)
30   Объявляет — AMFInit_Fn AmfInitFn = (AMFInit_Fn)FPlatformProcess::GetDllExport(DllHandle, TEXT(AMF_INIT_FUNCTION_NAME));
32   Если (AmfInitFn != nullptr)
34     Объявляет — AMF_RESULT const Result = AmfInitFn(AMF_FULL_VERSION, &Factory);
35     Если (Result == AMF_OK || Result == AMF_ALREADY_INITIALIZED)
37       Завершает вызов без значения
41   Записывает в DllHandle значение nullptr
```

<a id="sym-204417"></a>

## FAMF::IsValid

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMF.cpp, строка 45 · function

```
bool FAMF::IsValid() const
```

AST · строки 45–48

```
47 Возвращает DllHandle != nullptr && bHasCompatibleGPU
```

<a id="sym-204418"></a>

## FAMFCodecModule::StartupModule

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMFCodecsModule.cpp, строка 22 · function

```
void FAMFCodecModule::StartupModule()
```

AST · строки 22–71

```
24 Ветка препроцессора — #if PLATFORM_WINDOWS
26   Вызывает FVideoEncoder::RegisterPermutationsOf<TVideoEncoderAMF<FVideoResourceD3D11>> ::With<FVideoResourceD3D11> ::And<FVideoEncoderConfigAMF, FVideoEncoderConfigH264>([](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FAMF>().IsValid(); })
33   Вызывает FVideoEncoder::RegisterPermutationsOf<TVideoEncoderAMF<FVideoResourceD3D12>> ::With<FVideoResourceD3D12> ::And<FVideoEncoderConfigAMF, FVideoEncoderConfigH264>([](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAPI::Get<FAMF>().IsValid(); })
```

<a id="sym-204419"></a>

## FAMFCodecModule::StartupModule::__anonb1a502380102

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMFCodecsModule.cpp, строка 29 · function

```
FAMFCodecModule::StartupModule::__anonb1a502380102(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 29–31

```
28 Захват лямбды — []
30 Возвращает FAPI::Get<FAMF>().IsValid()
```

<a id="sym-204420"></a>

## FAMFCodecModule::StartupModule::__anonb1a502380202

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMFCodecsModule.cpp, строка 36 · function

```
FAMFCodecModule::StartupModule::__anonb1a502380202(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — []
37 Возвращает FAPI::Get<FAMF>().IsValid()
```

<a id="sym-204421"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/AMFCodecsModule.cpp, строка 74 · prototype

```
IMPLEMENT_MODULE(FAMFCodecModule,AMFCodecs)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-204422"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 10 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigAMF)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204423"></a>

## FVideoDecoderConfigAMF::Parse

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 15 · function

```
FAVResult FVideoDecoderConfigAMF::Parse(TSharedRef<FAVInstance> const & Instance,FVideoPacket const & Packet,TArray<FParsedPicture> & OutPictures)
```

AST · строки 15–40

```
17 Если (CodecType == CodecTypeH264)
21 Иначе
21   Если (CodecType == CodecTypeH265)
23     Объявляет — using namespace UE::AVCodecCore::H265;
25     Объявляет — FVideoDecoderConfigH265& H265 = Instance->Edit<FVideoDecoderConfigH265>();
36     Возвращает EAVResult::Success
39 Возвращает FAVResult(EAVResult::ErrorMapping, FString::Printf(TEXT("Unsupported codec type %s"), *CodecType.ToString()), TEXT("AMF"))
```

<a id="sym-204424"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 43 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,FVideoDecoderConfig const & InConfig)
```

AST · строки 43–49

```
45 Записывает в OutConfig.Preset значение InConfig.Preset
46 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
48 Возвращает EAVResult::Success
```

<a id="sym-204425"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 52 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfig & OutConfig,FVideoDecoderConfigAMF const & InConfig)
```

AST · строки 52–58

```
54 Записывает в OutConfig.Preset значение InConfig.Preset
55 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
57 Возвращает EAVResult::Success
```

<a id="sym-204426"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 61 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,FVideoDecoderConfigH264 const & InConfig)
```

AST · строки 61–66

```
63 Записывает в OutConfig.CodecType значение FVideoDecoderConfigAMF::CodecTypeH264
65 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigAMF, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-204427"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/Configs/VideoDecoderConfigAMF.cpp, строка 69 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,FVideoDecoderConfigH265 const & InConfig)
```

AST · строки 69–74

```
71 Записывает в OutConfig.CodecType значение FVideoDecoderConfigAMF::CodecTypeH265
73 Возвращает FAVExtension::TransformConfig<FVideoDecoderConfigAMF, FVideoDecoderConfig>(OutConfig, InConfig)
```

<a id="sym-204428"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 14 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<FVideoResourceD3D11> & This)
```

Границы Ctags · строки 14–27

```
16 Объявляет — TSharedPtr<FVideoContextD3D11> const& D3D11Context = This.GetDevice()->GetContext<FVideoContextD3D11>();
17 Если (D3D11Context.IsValid())
19   Объявляет — AMF_RESULT const Result = This.Context->InitDX11(D3D11Context->Device);
20   Если (Result != AMF_OK)
22     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the D3D11 decoder context"), TEXT("AMF"), Result)
26 Возвращает EAVResult::Success
```

<a id="sym-204429"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 30 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceD3D11> & This,TSharedPtr<FVideoResourceD3D11> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Границы Ctags · строки 30–46

```
32 Если (OutResource->GetDevice()->HasContext<FVideoContextD3D11>())
34   Объявляет — ID3D11DeviceContext* DeviceContext = nullptr;
35   Вызывает OutResource->GetDevice()->GetContext<FVideoContextD3D11>()->Device->GetImmediateContext(&DeviceContext)
37   Вызывает DeviceContext->CopySubresourceRegion(OutResource->GetRaw(), 0, 0, 0, 0, static_cast<ID3D11Resource*>(InSurface->GetPlaneAt(0)->GetNative()), 0, nullptr)
38   Вызывает DeviceContext->Flush()
40   Вызывает DeviceContext->Release()
42   Возвращает EAVResult::Success
45 Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("No D3D11 context found"), TEXT("AMF"))
```

<a id="sym-204430"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 49 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<FVideoResourceD3D12> & This)
```

Границы Ctags · строки 49–62

```
51 Объявляет — TSharedPtr<FVideoContextD3D12> const& D3D12Context = This.GetDevice()->GetContext<FVideoContextD3D12>();
52 Если (D3D12Context.IsValid())
54   Объявляет — AMF_RESULT const Result = amf::AMFContext2Ptr(This.Context)->InitDX12(D3D12Context->Device);
55   Если (Result != AMF_OK)
57     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the D3D12 decoder context"), TEXT("AMF"), Result)
61 Возвращает EAVResult::Success
```

<a id="sym-204431"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 65 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceD3D12> & This,TSharedPtr<FVideoResourceD3D12> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Границы Ctags · строки 65–68

```
67 Возвращает EAVResult::FatalUnsupported
```

<a id="sym-204432"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 73 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<FVideoResourceVulkan> & This)
```

Границы Ctags · строки 73–92

```
75 Объявляет — TSharedPtr<FVideoContextVulkan> const& VulkanContext = This.GetDevice()->GetContext<FVideoContextVulkan>();
76 Если (VulkanContext.IsValid())
78   Объявляет — amf::AMFVulkanDevice AMFDevice = {};
79   Записывает в AMFDevice.cbSizeof значение sizeof(amf::AMFVulkanDevice)
80   Записывает в AMFDevice.hInstance значение VulkanContext->Instance
81   Записывает в AMFDevice.hPhysicalDevice значение VulkanContext->PhysicalDevice
82   Записывает в AMFDevice.hDevice значение VulkanContext->Device
84   Объявляет — AMF_RESULT const Result = amf::AMFContext1Ptr(This.Context)->InitVulkan(&AMFDevice);
85   Если (Result != AMF_OK)
87     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the vulkan decoder context"), TEXT("AMF"), Result)
91 Возвращает EAVResult::Success
```

<a id="sym-204433"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Decoders/VideoDecoderAMF.cpp, строка 95 · function

```
DLLEXPORT FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceVulkan> & This,TSharedPtr<FVideoResourceVulkan> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Границы Ctags · строки 95–98

```
97 Возвращает EAVResult::FatalUnsupported
```

<a id="sym-204434"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 11 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigAMF)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204435"></a>

## FVideoEncoderConfigAMF::ConvertRateControlMode

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 16 · function

```
TAVResult<AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM> FVideoEncoderConfigAMF::ConvertRateControlMode(ERateControlMode Mode)
```

AST · строки 16–29

```
18 Выбор ветви — switch (Mode)
20   Ветка ERateControlMode::ConstQP
21     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CONSTANT_QP
22   Ветка ERateControlMode::VBR
23     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_QUALITY_VBR
24   Ветка ERateControlMode::CBR
25     Возвращает AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CBR
26   Ветка default
27     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Rate control mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("AMF"))
```

<a id="sym-204436"></a>

## FVideoEncoderConfigAMF::ConvertRateControlMode

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 31 · function

```
TAVResult<ERateControlMode> FVideoEncoderConfigAMF::ConvertRateControlMode(AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM Mode)
```

AST · строки 31–44

```
33 Выбор ветви — switch (Mode)
35   Ветка AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CONSTANT_QP
36     Возвращает ERateControlMode::ConstQP
37   Ветка AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_QUALITY_VBR
38     Возвращает ERateControlMode::VBR
39   Ветка AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM::AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_CBR
40     Возвращает ERateControlMode::CBR
41   Ветка default
42     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("Rate control mode %d is not supported"), EnumToUnderlyingType(Mode)), TEXT("AMF"))
```

<a id="sym-204437"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 50 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigAMF & OutConfig,FVideoEncoderConfig const & InConfig)
```

AST · строки 50–96

```
52 Записывает в OutConfig.Preset значение InConfig.Preset
53 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
55 Записывает в OutConfig.Width значение InConfig.Width
56 Записывает в OutConfig.Height значение InConfig.Height
58 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_USAGE, AMF_VIDEO_ENCODER_USAGE_LOW_LATENCY)
60 Объявляет — AMFRate const FrameRate = { InConfig.TargetFramerate, 1 };
61 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_FRAMERATE, FrameRate)
63 Ветка препроцессора — #if PLATFORM_WINDOWS
64   Объявляет — TAVResult<AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM> const ConvertedRateControlMode = FVideoEncoderConfigAMF::ConvertRateControlMode(InConfig.RateControlMode);
65   Если (ConvertedRateControlMode.IsNotSuccess())
67     Возвращает ConvertedRateControlMode
70   Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD, ConvertedRateControlMode.ReturnValue)
72   Если (InConfig.RateControlMode == ERateControlMode::CBR)
74     Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_FILLER_DATA_ENABLE, InConfig.bFillData)
77   Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_PEAK_BITRATE, InConfig.MaxBitrate > -1 ? InConfig.MaxBitrate : DEFAULT_BITRATE_MAX)
80 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_TARGET_BITRATE, InConfig.TargetBitrate > -1 ? InConfig.TargetBitrate : DEFAULT_BITRATE_TARGET)
82 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_QUALITY_PRESET, AMF_VIDEO_ENCODER_QUALITY_PRESET_QUALITY)
83 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_B_PIC_PATTERN, 0)
85 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_MIN_QP, FMath::Floor<amf_int64>((1.0f - (InConfig.MaxQuality / 100.0f)) * 51.0f))
86 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_MAX_QP, FMath::Floor<amf_int64>((1.0f - (InConfig.MinQuality / 100.0f)) * 51.0f))
88 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_QUERY_TIMEOUT, 16)
92 Объявляет — uint32 KeyframeInterval = InConfig.KeyframeInterval == 0xffffffff ? 0 : InConfig.KeyframeInterval;
93 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_IDR_PERIOD, KeyframeInterval)
95 Возвращает EAVResult::Success
```

<a id="sym-204438"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 99 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfig & OutConfig,FVideoEncoderConfigAMF const & InConfig)
```

AST · строки 99–148

```
101 Записывает в OutConfig.Preset значение InConfig.Preset
102 Записывает в OutConfig.LatencyMode значение InConfig.LatencyMode
104 Записывает в OutConfig.Width значение InConfig.Width
105 Записывает в OutConfig.Height значение InConfig.Height
107 Объявляет — AMFRate FrameRate;
108 Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_FRAMERATE, &FrameRate)
110 Записывает в OutConfig.TargetFramerate значение FrameRate.num
112 Ветка препроцессора — #if PLATFORM_WINDOWS
113   Объявляет — int32 RateControlMode;
114   Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD, &RateControlMode)
116   Объявляет — TAVResult<ERateControlMode> const ConvertedRateControlMode = FVideoEncoderConfigAMF::ConvertRateControlMode(static_cast<AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM>(RateControlMode));
117   Если (ConvertedRateControlMode.IsNotSuccess())
119     Возвращает ConvertedRateControlMode
122   Записывает в OutConfig.RateControlMode значение ConvertedRateControlMode
124   Объявляет — bool FillData;
125   Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_FILLER_DATA_ENABLE, &FillData)
127   Записывает в OutConfig.bFillData значение FillData
129   Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_PEAK_BITRATE, &OutConfig.MaxBitrate)
132 Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_TARGET_BITRATE, &OutConfig.TargetBitrate)
134 Объявляет — amf_int64 OutMinQpValue;
135 Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_MIN_QP, &OutMinQpValue)
136 Записывает в OutConfig.MaxQuality значение (1.0f - (OutMinQpValue / 51.0f)) * 100.0f
138 Объявляет — amf_int64 OutMaxQpValue;
139 Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_MAX_QP, &OutMaxQpValue)
140 Записывает в OutConfig.MinQuality значение (1.0f - (OutMaxQpValue / 51.0f)) * 100.0f
144 Вызывает InConfig.GetProperty(AMF_VIDEO_ENCODER_IDR_PERIOD, &OutConfig.KeyframeInterval)
145 Записывает в OutConfig.KeyframeInterval значение OutConfig.KeyframeInterval > 0 ? OutConfig.KeyframeInterval : 0xffffffff
147 Возвращает EAVResult::Success
```

<a id="sym-204439"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 151 · function

```
DLLEXPORT FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigAMF & OutConfig,FVideoEncoderConfigH264 const & InConfig)
```

AST · строки 151–191

```
161 Объявляет — static auto const ConvertProfile = [](EH264Profile Profile) -> TAVResult<AMF_VIDEO_ENCODER_PROFILE_ENUM> { switch (Profile) { case EH264Profile::Baseline: return AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_BASELINE; case EH264Profile::Main: return AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_MAIN; case EH264Profile::High: return AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_HIGH; case EH264Profile::ConstrainedHigh: return AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_HIGH; default: return FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("AMF")); } };
178 Записывает в OutConfig.CodecType значение FVideoEncoderConfigAMF::CodecTypeH264
179 Записывает в OutConfig.RepeatSPSPPS значение InConfig.RepeatSPSPPS
181 Объявляет — TAVResult<AMF_VIDEO_ENCODER_PROFILE_ENUM> const ConvertedProfile = ConvertProfile(InConfig.Profile);
182 Если (ConvertedProfile.IsNotSuccess())
184   Возвращает ConvertedProfile
187 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_PROFILE, ConvertedProfile.ReturnValue)
188 Вызывает OutConfig.SetProperty(AMF_VIDEO_ENCODER_PROFILE_LEVEL, 51)
190 Возвращает FAVExtension::TransformConfig<FVideoEncoderConfigAMF, FVideoEncoderConfig>(OutConfig, InConfig)
```

<a id="sym-204440"></a>

## FAVExtension::TransformConfig::__anon9caf5d8e0102

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/Configs/VideoEncoderConfigAMF.cpp, строка 162 · function

```
TAVResult<AMF_VIDEO_ENCODER_PROFILE_ENUM> FAVExtension::TransformConfig::__anon9caf5d8e0102(EH264Profile Profile)
```

Лямбда AST · строки 162–176

```
161 Захват лямбды — []
163 Выбор ветви — switch (Profile)
165   Ветка EH264Profile::Baseline
166     Возвращает AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_BASELINE
167   Ветка EH264Profile::Main
168     Возвращает AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_MAIN
169   Ветка EH264Profile::High
170     Возвращает AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_HIGH
171   Ветка EH264Profile::ConstrainedHigh
172     Возвращает AMF_VIDEO_ENCODER_PROFILE_ENUM::AMF_VIDEO_ENCODER_PROFILE_CONSTRAINED_HIGH
173   Ветка default
174     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("H264 profile %d is not supported"), EnumToUnderlyingType(Profile)), TEXT("AMF"))
```

<a id="sym-204441"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 11 · prototype

```
REGISTER_TYPEID(amf::AMFSurfacePtr)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204442"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 16 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<FVideoResourceD3D11> & This)
```

Границы Ctags · строки 16–29

```
18 Объявляет — TSharedPtr<FVideoContextD3D11> const& D3D11Context = This.GetDevice()->GetContext<FVideoContextD3D11>();
19 Если (D3D11Context.IsValid())
21   Объявляет — AMF_RESULT const Result = This.Context->InitDX11(D3D11Context->Device);
22   Если (Result != AMF_OK)
24     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the D3D11 encoder context"), TEXT("AMF"), Result)
28 Возвращает EAVResult::Success
```

<a id="sym-204443"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 32 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<FVideoResourceD3D11> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<FVideoResourceD3D11> const & InResource)
```

Границы Ctags · строки 32–45

```
34 Объявляет — amf::AMFSurface* ResourceSurface = nullptr;
36 Объявляет — AMF_RESULT const Result = This.Context->CreateSurfaceFromDX11Native(InResource->GetRaw(), &ResourceSurface, nullptr);
37 Если (Result != AMF_OK)
39   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to create surface from D3D11 resource"), TEXT("AMF"), Result)
42 Записывает в OutSurface значение MakeShared<amf::AMFSurfacePtr>(ResourceSurface)
44 Возвращает EAVResult::Success
```

<a id="sym-204444"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 48 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<FVideoResourceD3D12> & This)
```

Границы Ctags · строки 48–61

```
50 Объявляет — TSharedPtr<FVideoContextD3D12> const& D3D12Context = This.GetDevice()->GetContext<FVideoContextD3D12>();
51 Если (D3D12Context.IsValid())
53   Объявляет — AMF_RESULT const Result = amf::AMFContext2Ptr(This.Context)->InitDX12(D3D12Context->Device);
54   Если (Result != AMF_OK)
56     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the D3D12 encoder context"), TEXT("AMF"), Result)
60 Возвращает EAVResult::Success
```

<a id="sym-204445"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 64 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<FVideoResourceD3D12> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<FVideoResourceD3D12> const & InResource)
```

Границы Ctags · строки 64–77

```
66 Объявляет — amf::AMFSurface* ResourceSurface = nullptr;
68 Объявляет — AMF_RESULT const Result = amf::AMFContext2Ptr(This.Context)->CreateSurfaceFromDX12Native(InResource->GetResource(), &ResourceSurface, nullptr);
69 Если (Result != AMF_OK)
71   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to create surface from D3D12 resource"), TEXT("AMF"), Result)
74 Записывает в OutSurface значение MakeShared<amf::AMFSurfacePtr>(ResourceSurface)
76 Возвращает EAVResult::Success
```

<a id="sym-204446"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 82 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<FVideoResourceVulkan> & This)
```

Границы Ctags · строки 82–101

```
84 Объявляет — TSharedPtr<FVideoContextVulkan> const& VulkanContext = This.GetDevice()->GetContext<FVideoContextVulkan>();
85 Если (VulkanContext.IsValid())
87   Объявляет — amf::AMFVulkanDevice AMFDevice = {};
88   Записывает в AMFDevice.cbSizeof значение sizeof(amf::AMFVulkanDevice)
89   Записывает в AMFDevice.hInstance значение VulkanContext->Instance
90   Записывает в AMFDevice.hPhysicalDevice значение VulkanContext->PhysicalDevice
91   Записывает в AMFDevice.hDevice значение VulkanContext->Device
93   Объявляет — AMF_RESULT const Result = amf::AMFContext1Ptr(This.Context)->InitVulkan(&AMFDevice);
94   Если (Result != AMF_OK)
96     Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize the vulkan encoder context"), TEXT("AMF"), Result)
100 Возвращает EAVResult::Success
```

<a id="sym-204447"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Private/Video/Encoders/VideoEncoderAMF.cpp, строка 104 · function

```
DLLEXPORT FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<FVideoResourceVulkan> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<FVideoResourceVulkan> const & InResource)
```

Границы Ctags · строки 104–117

```
106 Объявляет — amf::AMFSurface* ResourceSurface = nullptr;
108 Объявляет — AMF_RESULT const Result = amf::AMFContext1Ptr(This.Context)->CreateSurfaceFromVulkanNative(static_cast<void*>(InResource->GetRaw()), &ResourceSurface, nullptr);
109 Если (Result != AMF_OK)
111   Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to create surface from vulkan resource"), TEXT("AMF"), Result)
114 Записывает в OutSurface значение MakeShared<amf::AMFSurfacePtr>(ResourceSurface)
116 Возвращает EAVResult::Success
```

<a id="sym-204448"></a>

## FAMF::FAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/AMF.h, строка 38 · prototype

```
FAMF::FAMF()
```

[Разбор связанной реализации](symbols-0205.md#sym-204416)

<a id="sym-204449"></a>

## FAMF::IsValid

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/AMF.h, строка 40 · prototype

```
bool FAMF::IsValid() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204417)

<a id="sym-204450"></a>

## FAMF::GetFactory

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/AMF.h, строка 42 · function

```
amf::AMFFactory * FAMF::GetFactory() const
```

AST · строки 42–42

```
42 Возвращает Factory
```

<a id="sym-204451"></a>

## FVideoDecoderConfigAMF::FVideoDecoderConfigAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 32 · function

```
FVideoDecoderConfigAMF::FVideoDecoderConfigAMF(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 32–35

```
33 Инициализирует — : FAVConfig(Preset)
34 Пустое тело функции.
```

<a id="sym-204452"></a>

## FVideoDecoderConfigAMF::operator ==

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 37 · function

```
bool FVideoDecoderConfigAMF::operator ==(FVideoDecoderConfigAMF const & Other) const
```

AST · строки 37–65

```
39 Если (CodecType == Other.CodecType && Width == Other.Width && Height == Other.Height)
41   Если (Variants.Num() != Other.Variants.Num())
43     Возвращает false
46   Перебор — for (TPair<wchar_t const*, amf::AMFVariantStruct> const& Variant : Variants)
48     Объявляет — amf::AMFVariantStruct const* OtherVariantValue = Other.Variants.Find(Variant.Key);
49     Если (OtherVariantValue == nullptr)
51       Возвращает false
54     Объявляет — bool IsEqual = false;
55     Вызывает AMFVariantCompare(&Variant.Value, OtherVariantValue, &IsEqual)
57     Если (!IsEqual)
59       Возвращает false
64 Возвращает false
```

<a id="sym-204453"></a>

## FVideoDecoderConfigAMF::operator !=

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 67 · function

```
bool FVideoDecoderConfigAMF::operator !=(FVideoDecoderConfigAMF const & Other) const
```

AST · строки 67–70

```
69 Возвращает !(*this == Other)
```

<a id="sym-204454"></a>

## FVideoDecoderConfigAMF::SetProperty

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 73 · function

```
void FVideoDecoderConfigAMF::SetProperty(wchar_t const * Name,TVariant const & Variant)
```

AST · строки 73–76

```
75 Вызывает Variants.Add(Name, static_cast<const amf::AMFVariantStruct&>(amf::AMFVariant(Variant)))
```

<a id="sym-204455"></a>

## FVideoDecoderConfigAMF::GetProperty

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 79 · function

```
bool FVideoDecoderConfigAMF::GetProperty(wchar_t const * Name,TVariant * OutVariant) const
```

AST · строки 79–89

```
81 Если (amf::AMFVariant const* const Variant = static_cast<amf::AMFVariant const*>(Variants.Find(Name)))
83   Записывает в *OutVariant значение static_cast<TVariant>(*Variant)
85   Возвращает true
88 Возвращает false
```

<a id="sym-204456"></a>

## FVideoDecoderConfigAMF::CopyTo

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 91 · function

```
void FVideoDecoderConfigAMF::CopyTo(amf::AMFPropertyStorage * Other) const
```

AST · строки 91–97

```
93 Перебор — for (TPair<wchar_t const*, amf::AMFVariantStruct> const& Variant : Variants)
95   Вызывает Other->SetProperty(Variant.Key, Variant.Value)
```

<a id="sym-204457"></a>

## FVideoDecoderConfigAMF::CopyFrom

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 99 · function

```
void FVideoDecoderConfigAMF::CopyFrom(amf::AMFPropertyStorage const * Other)
```

AST · строки 99–111

```
101 Объявляет — int32 const VariantCount = Other->GetPropertyCount();
102 Цикл — for (int i = 0; i < VariantCount; ++i)
104   Объявляет — wchar_t VariantName[128];
105   Объявляет — amf::AMFVariantStruct VariantValue;
106   Если (Other->GetPropertyAt(i, VariantName, sizeof(VariantName), &VariantValue) == AMF_OK)
108     Вызывает Variants.Add(VariantName, VariantValue)
```

<a id="sym-204458"></a>

## FVideoDecoderConfigAMF::Parse

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 113 · prototype

```
UE_API FAVResult FVideoDecoderConfigAMF::Parse(TSharedRef<FAVInstance> const & Instance,FVideoPacket const & Packet,TArray<FParsedPicture> & OutPictures)
```

[Разбор связанной реализации](symbols-0205.md#sym-204423)

<a id="sym-204459"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 117 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,struct FVideoDecoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204460"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 120 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoDecoderConfig & OutConfig,FVideoDecoderConfigAMF const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204461"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 123 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,struct FVideoDecoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204462"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/Configs/VideoDecoderConfigAMF.h, строка 126 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoDecoderConfigAMF & OutConfig,struct FVideoDecoderConfigH265 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204463"></a>

## TVideoDecoderAMF::TVideoDecoderAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 30 · prototype

```
TVideoDecoderAMF::TVideoDecoderAMF()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204464"></a>

## TVideoDecoderAMF::IsOpen

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 33 · prototype

```
bool TVideoDecoderAMF::IsOpen() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204480)

<a id="sym-204465"></a>

## TVideoDecoderAMF::Open

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 34 · prototype

```
FAVResult TVideoDecoderAMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0205.md#sym-204481)

<a id="sym-204466"></a>

## TVideoDecoderAMF::Close

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 35 · prototype

```
void TVideoDecoderAMF::Close()
```

[Разбор связанной реализации](symbols-0205.md#sym-204482)

<a id="sym-204467"></a>

## TVideoDecoderAMF::IsInitialized

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 37 · prototype

```
bool TVideoDecoderAMF::IsInitialized() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204483)

<a id="sym-204468"></a>

## TVideoDecoderAMF::ApplyConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 39 · prototype

```
FAVResult TVideoDecoderAMF::ApplyConfig()
```

[Разбор связанной реализации](symbols-0205.md#sym-204484)

<a id="sym-204469"></a>

## TVideoDecoderAMF::SendPacket

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 43 · prototype

```
FAVResult TVideoDecoderAMF::SendPacket(FVideoPacket const & Packet)
```

[Разбор связанной реализации](symbols-0205.md#sym-204485)

<a id="sym-204470"></a>

## TVideoDecoderAMF::ReceiveFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 45 · prototype

```
FAVResult TVideoDecoderAMF::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

[Разбор связанной реализации](symbols-0205.md#sym-204486)

<a id="sym-204471"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 52 · prototype

```
FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<TResource> & This)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204472"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 55 · prototype

```
FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<TResource> & This,TSharedPtr<TResource> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204473"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 63 · prototype

```
FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<class FVideoResourceD3D11> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204474"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 66 · prototype

```
FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceD3D11> & This,TSharedPtr<FVideoResourceD3D11> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-204475"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 69 · prototype

```
FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<class FVideoResourceD3D12> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204476"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 72 · prototype

```
FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceD3D12> & This,TSharedPtr<FVideoResourceD3D12> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-204477"></a>

## FVideoDecoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 77 · prototype

```
FAVResult FVideoDecoderAMF::SetupContext(TVideoDecoderAMF<class FVideoResourceVulkan> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204478"></a>

## FVideoDecoderAMF::CopySurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.h, строка 80 · prototype

```
FAVResult FVideoDecoderAMF::CopySurface(TVideoDecoderAMF<FVideoResourceVulkan> & This,TSharedPtr<FVideoResourceVulkan> & OutResource,amf::AMFSurfacePtr const & InSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-204479"></a>

## TVideoDecoderAMF::~TVideoDecoderAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 8 · function

```
TVideoDecoderAMF::~TVideoDecoderAMF()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает Close()
```

<a id="sym-204480"></a>

## TVideoDecoderAMF::IsOpen

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 14 · function

```
bool TVideoDecoderAMF::IsOpen() const
```

Результат определяет оператор != для левого операнда Context и правого операнда nullptr.

AST · строки 14–17

```
16 Возвращает Context != nullptr
```

<a id="sym-204481"></a>

## TVideoDecoderAMF::Open

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 20 · function

```
FAVResult TVideoDecoderAMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 20–39

```
22 Вызывает Close()
24 Вызывает TVideoDecoder<TResource, FVideoDecoderConfigAMF>::Open(NewDevice, NewInstance)
26 Объявляет — AMF_RESULT const Result = FAPI::Get<FAMF>().GetFactory()->CreateContext(&Context);
27 Если (Result != AMF_OK)
29   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create decoder context"), TEXT("AMF"), Result)
32 Объявляет — FAVResult const AVResult = FVideoDecoderAMF::template SetupContext<TResource>(*this);
33 Если (AVResult.IsNotSuccess())
35   Возвращает AVResult
38 Возвращает EAVResult::Success
```

<a id="sym-204482"></a>

## TVideoDecoderAMF::Close

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 42 · function

```
void TVideoDecoderAMF::Close()
```

AST · строки 42–68

```
44 Если (IsOpen())
46   Если (Decoder != nullptr)
48     Объявляет — AMF_RESULT const Result = Decoder->Terminate();
49     Если (Result != AMF_OK)
51       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy decoder component"), TEXT("AMF"), Result)
54     Записывает в Decoder значение nullptr
57   Если (Context != nullptr)
59     Объявляет — AMF_RESULT const Result = Context->Terminate();
60     Если (Result != AMF_OK)
62       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy decoder context"), TEXT("AMF"), Result)
65     Записывает в Context значение nullptr
```

<a id="sym-204483"></a>

## TVideoDecoderAMF::IsInitialized

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 71 · function

```
bool TVideoDecoderAMF::IsInitialized() const
```

Результат определяет оператор != для левого операнда Decoder и правого операнда nullptr.

AST · строки 71–74

```
73 Возвращает Decoder != nullptr
```

<a id="sym-204484"></a>

## TVideoDecoderAMF::ApplyConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 77 · function

```
FAVResult TVideoDecoderAMF::ApplyConfig()
```

AST · строки 77–113

```
79 Если (IsOpen())
81   Объявляет — FVideoDecoderConfigAMF const& PendingConfig = this->GetPendingConfig();
82   Если (this->AppliedConfig != PendingConfig)
84     Если (IsInitialized())
86       Вызывает PendingConfig.CopyTo(Decoder)
89     Если (!IsInitialized())
91       Объявляет — AMF_RESULT Result = FAPI::Get<FAMF>().GetFactory()->CreateComponent(Context, TCHAR_TO_WCHAR(*PendingConfig.CodecType.ToString()), &Decoder);
92       Если (Result != AMF_OK)
94         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create decoder component"), TEXT("AMF"), Result)
97       Вызывает PendingConfig.CopyTo(Decoder)
99       Записывает в Result значение Decoder->Init(amf::AMF_SURFACE_BGRA, PendingConfig.Width, PendingConfig.Height)
100       Если (Result != AMF_OK)
102         Вызывает Close()
104         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize decoder"), TEXT("AMF"), Result)
109   Возвращает TVideoDecoder<TResource, FVideoDecoderConfigAMF>::ApplyConfig()
112 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("AMF"))
```

<a id="sym-204485"></a>

## TVideoDecoderAMF::SendPacket

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 140 · function

```
FAVResult TVideoDecoderAMF::SendPacket(FVideoPacket const & Packet)
```

AST · строки 140–191

```
142 Если (IsOpen())
144   Объявляет — FVideoDecoderConfigAMF& PendingConfig = this->EditPendingConfig();
146   Объявляет — TArray<FVideoDecoderConfigAMF::FParsedPicture> Pictures;
148   Объявляет — FAVResult const AVResult = PendingConfig.Parse(this->GetInstance().ToSharedRef(), Packet, Pictures);
149   Если (AVResult.IsNotSuccess())
151     Возвращает AVResult
154   Перебор — for (auto& Picture : Pictures)
156     Объявляет — amf::AMFBufferPtr PacketBuffer;
157     Вызывает Context->AllocBuffer(amf::AMF_MEMORY_HOST, Picture.ExtraData.Num(), &PacketBuffer)
159     Вызывает FMemory::Memcpy(PacketBuffer->GetNative(), Picture.ExtraData.GetData(), Picture.ExtraData.Num())
160     Вызывает Decoder->SetProperty(AMF_VIDEO_DECODER_EXTRADATA, amf::AMFVariant(PacketBuffer))
162     Вызывает ApplyConfig()
165     Объявляет — amf::AMFBufferPtr PacketData;
166     Вызывает Context->AllocBuffer(amf::AMF_MEMORY_HOST, Packet.DataSize, &PacketData)
168     Вызывает FMemory::Memcpy(PacketData->GetNative(), Packet.DataPtr.Get(), Packet.DataSize)
170     Объявляет — AMF_RESULT const Result = Decoder->SubmitInput(PacketData);
171     Если (Result != AMF_OK)
173       Если (Result == AMF_NEED_MORE_INPUT)
175         Возвращает EAVResult::PendingInput
178       Если (Result == AMF_INPUT_FULL || Result == AMF_DECODER_NO_FREE_SURFACES)
180         Возвращает EAVResult::PendingOutput
183       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to decode frame"), TEXT("AMF"), Result)
187   Возвращает EAVResult::Success
190 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("AMF"))
```

<a id="sym-204486"></a>

## TVideoDecoderAMF::ReceiveFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Decoders/VideoDecoderAMF.hpp, строка 194 · function

```
FAVResult TVideoDecoderAMF::ReceiveFrame(TResolvableVideoResource<TResource> & InOutResource)
```

AST · строки 194–234

```
196 Если (IsOpen())
198   Если (IsInitialized())
200     Объявляет — amf::AMFDataPtr FrameData;
201     Объявляет — AMF_RESULT const Result = Decoder->QueryOutput(&FrameData);
202     Если (Result != AMF_OK)
204       Если (Result == AMF_NEED_MORE_INPUT)
206         Возвращает EAVResult::PendingInput
209       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to decode frame"), TEXT("AMF"), Result)
212     Если (FrameData == nullptr)
214       Возвращает EAVResult::PendingInput
217     Объявляет — amf::AMFSurfacePtr const FrameSurface(FrameData);
218     Объявляет — amf::AMFPlanePtr const FramePlane = FrameSurface->GetPlaneAt(0);
220     Если (!InOutResource.Resolve(this->GetDevice(), FVideoDescriptor(EVideoFormat::NV12, FramePlane->GetWidth(), FramePlane->GetHeight())))
222       Возвращает FAVResult(EAVResult::ErrorResolving, TEXT("Failed to resolve frame resource"), TEXT("AMF"))
225     Объявляет — FScopeLock const ResourceLock = InOutResource->LockScope();
227     Возвращает FVideoDecoderAMF::CopySurface<TResource>(*this, InOutResource, FrameSurface)
230   Возвращает EAVResult::PendingInput
233 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"), TEXT("AMF"))
```

<a id="sym-204487"></a>

## FVideoEncoderConfigAMF::ConvertRateControlMode

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 18 · prototype

```
UE_API TAVResult<AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM> FVideoEncoderConfigAMF::ConvertRateControlMode(ERateControlMode Mode)
```

[Разбор связанной реализации](symbols-0205.md#sym-204435)

<a id="sym-204488"></a>

## FVideoEncoderConfigAMF::ConvertRateControlMode

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 19 · prototype

```
UE_API TAVResult<ERateControlMode> FVideoEncoderConfigAMF::ConvertRateControlMode(AMF_VIDEO_ENCODER_RATE_CONTROL_METHOD_ENUM Mode)
```

[Разбор связанной реализации](symbols-0205.md#sym-204436)

<a id="sym-204489"></a>

## FVideoEncoderConfigAMF::FVideoEncoderConfigAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 31 · function

```
FVideoEncoderConfigAMF::FVideoEncoderConfigAMF(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 31–34

```
32 Инициализирует — : FAVConfig(Preset)
33 Пустое тело функции.
```

<a id="sym-204490"></a>

## FVideoEncoderConfigAMF::operator ==

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 36 · function

```
bool FVideoEncoderConfigAMF::operator ==(FVideoEncoderConfigAMF const & Other) const
```

AST · строки 36–64

```
38 Если (CodecType == Other.CodecType && Width == Other.Width && Height == Other.Height)
40   Если (Variants.Num() != Other.Variants.Num())
42     Возвращает false
45   Перебор — for (TPair<wchar_t const*, amf::AMFVariantStruct> const& Variant : Variants)
47     Объявляет — amf::AMFVariantStruct const* OtherVariantValue = Other.Variants.Find(Variant.Key);
48     Если (OtherVariantValue == nullptr)
50       Возвращает false
53     Объявляет — bool IsEqual = false;
54     Вызывает AMFVariantCompare(&Variant.Value, OtherVariantValue, &IsEqual)
56     Если (!IsEqual)
58       Возвращает false
63 Возвращает false
```

<a id="sym-204491"></a>

## FVideoEncoderConfigAMF::operator !=

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 66 · function

```
bool FVideoEncoderConfigAMF::operator !=(FVideoEncoderConfigAMF const & Other) const
```

AST · строки 66–69

```
68 Возвращает !(*this == Other)
```

<a id="sym-204492"></a>

## FVideoEncoderConfigAMF::SetProperty

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 72 · function

```
void FVideoEncoderConfigAMF::SetProperty(wchar_t const * Name,TVariant const & Variant)
```

AST · строки 72–75

```
74 Вызывает Variants.Add(Name, static_cast<const amf::AMFVariantStruct&>(amf::AMFVariant(Variant)))
```

<a id="sym-204493"></a>

## FVideoEncoderConfigAMF::GetProperty

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 78 · function

```
bool FVideoEncoderConfigAMF::GetProperty(wchar_t const * Name,TVariant * OutVariant) const
```

AST · строки 78–88

```
80 Если (amf::AMFVariant const* const Variant = static_cast<amf::AMFVariant const*>(Variants.Find(Name)))
82   Записывает в *OutVariant значение static_cast<TVariant>(*Variant)
84   Возвращает true
87 Возвращает false
```

<a id="sym-204494"></a>

## FVideoEncoderConfigAMF::CompareProperty

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 90 · function

```
bool FVideoEncoderConfigAMF::CompareProperty(wchar_t const * Name,FVideoEncoderConfigAMF const & Other) const
```

AST · строки 90–113

```
92 Если (amf::AMFVariant const* const Variant = static_cast<amf::AMFVariant const*>(Variants.Find(Name)))
94   Объявляет — amf::AMFVariantStruct const* OtherVariant = Other.Variants.Find(Name);
95   Если (OtherVariant == nullptr)
97     Возвращает false
100   Объявляет — bool IsEqual = false;
101   Вызывает AMFVariantCompare(Variant, OtherVariant, &IsEqual)
103   Возвращает IsEqual
106 Если (amf::AMFVariantStruct const* OtherVariant = Other.Variants.Find(Name); OtherVariant == nullptr)
109   Возвращает true
112 Возвращает false
```

<a id="sym-204495"></a>

## FVideoEncoderConfigAMF::CopyTo

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 115 · function

```
void FVideoEncoderConfigAMF::CopyTo(amf::AMFPropertyStorage * Other) const
```

AST · строки 115–121

```
117 Перебор — for (TPair<wchar_t const*, amf::AMFVariantStruct> const& Variant : Variants)
119   Вызывает Other->SetProperty(Variant.Key, Variant.Value)
```

<a id="sym-204496"></a>

## FVideoEncoderConfigAMF::SetDifferencesOnly

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 123 · function

```
void FVideoEncoderConfigAMF::SetDifferencesOnly(FVideoEncoderConfigAMF const & NewConfig,amf::AMFPropertyStorage * Storage)
```

AST · строки 123–143

```
125 Перебор — for (TPair<wchar_t const*, amf::AMFVariantStruct> const& NewSetting : NewConfig.Variants)
127   Объявляет — amf::AMFVariant OldSetting;
128   Объявляет — bool bHasProperty = GetProperty<amf::AMFVariantStruct>(NewSetting.Key, &OldSetting);
129   Если (bHasProperty)
131     Объявляет — bool bIsSettingSame = false;
132     Вызывает AMFVariantCompare(&OldSetting, &NewSetting.Value, &bIsSettingSame)
133     Если (!bIsSettingSame)
135       Вызывает Storage->SetProperty(NewSetting.Key, NewSetting.Value)
138   Иначе
140     Вызывает Storage->SetProperty(NewSetting.Key, NewSetting.Value)
```

<a id="sym-204497"></a>

## FVideoEncoderConfigAMF::CopyFrom

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 145 · function

```
void FVideoEncoderConfigAMF::CopyFrom(amf::AMFPropertyStorage const * Other)
```

AST · строки 145–157

```
147 Объявляет — int32 const VariantCount = Other->GetPropertyCount();
148 Цикл — for (int i = 0; i < VariantCount; ++i)
150   Объявляет — wchar_t VariantName[128];
151   Объявляет — amf::AMFVariantStruct VariantValue;
152   Если (Other->GetPropertyAt(i, VariantName, sizeof(VariantName), &VariantValue) == AMF_OK)
154     Вызывает Variants.Add(VariantName, VariantValue)
```

<a id="sym-204498"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 161 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigAMF & OutConfig,struct FVideoEncoderConfig const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204499"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 164 · prototype

```
FAVResult FAVExtension::TransformConfig(struct FVideoEncoderConfig & OutConfig,FVideoEncoderConfigAMF const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204500"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/Configs/VideoEncoderConfigAMF.h, строка 167 · prototype

```
FAVResult FAVExtension::TransformConfig(FVideoEncoderConfigAMF & OutConfig,struct FVideoEncoderConfigH264 const & InConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-204501"></a>

## TVideoEncoderAMF::TVideoEncoderAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 27 · prototype

```
TVideoEncoderAMF::TVideoEncoderAMF()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204502"></a>

## TVideoEncoderAMF::IsOpen

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 30 · prototype

```
bool TVideoEncoderAMF::IsOpen() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204519)

<a id="sym-204503"></a>

## TVideoEncoderAMF::Open

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 31 · prototype

```
FAVResult TVideoEncoderAMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

[Разбор связанной реализации](symbols-0205.md#sym-204520)

<a id="sym-204504"></a>

## TVideoEncoderAMF::Close

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 32 · prototype

```
void TVideoEncoderAMF::Close()
```

[Разбор связанной реализации](symbols-0205.md#sym-204521)

<a id="sym-204505"></a>

## TVideoEncoderAMF::IsInitialized

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 34 · prototype

```
bool TVideoEncoderAMF::IsInitialized() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204522)

<a id="sym-204506"></a>

## TVideoEncoderAMF::ApplyConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 36 · prototype

```
FAVResult TVideoEncoderAMF::ApplyConfig()
```

[Разбор связанной реализации](symbols-0205.md#sym-204523)

<a id="sym-204507"></a>

## TVideoEncoderAMF::SendFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 40 · prototype

```
FAVResult TVideoEncoderAMF::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp,bool bForceKeyframe=false)
```

[Разбор связанной реализации](symbols-0205.md#sym-204524)

<a id="sym-204508"></a>

## TVideoEncoderAMF::SendFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 41 · prototype

```
FAVResult TVideoEncoderAMF::SendFrame(amf::AMFSurfacePtr Input,bool bShouldApplyConfig=true)
```

[Разбор связанной реализации](symbols-0205.md#sym-204525)

<a id="sym-204509"></a>

## TVideoEncoderAMF::ReceivePacket

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 43 · prototype

```
FAVResult TVideoEncoderAMF::ReceivePacket(FVideoPacket & OutPacket)
```

[Разбор связанной реализации](symbols-0205.md#sym-204526)

<a id="sym-204510"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 50 · prototype

```
FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<TResource> & This)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204511"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 53 · prototype

```
FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<TResource> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<TResource> const & InResource)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204512"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 61 · prototype

```
FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<class FVideoResourceD3D11> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204513"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 64 · prototype

```
FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<class FVideoResourceD3D11> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<class FVideoResourceD3D11> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-204514"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 67 · prototype

```
FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<class FVideoResourceD3D12> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204515"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 70 · prototype

```
FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<class FVideoResourceD3D12> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<class FVideoResourceD3D12> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-204516"></a>

## FVideoEncoderAMF::SetupContext

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 75 · prototype

```
FAVResult FVideoEncoderAMF::SetupContext(TVideoEncoderAMF<class FVideoResourceVulkan> & This)
```

Реализация для этой записи пока не установлена.

<a id="sym-204517"></a>

## FVideoEncoderAMF::MapSurface

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.h, строка 78 · prototype

```
FAVResult FVideoEncoderAMF::MapSurface(TVideoEncoderAMF<class FVideoResourceVulkan> & This,TSharedPtr<amf::AMFSurfacePtr> & OutSurface,TSharedPtr<class FVideoResourceVulkan> const & InResource)
```

Реализация для этой записи пока не установлена.

<a id="sym-204518"></a>

## TVideoEncoderAMF::~TVideoEncoderAMF

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 6 · function

```
TVideoEncoderAMF::~TVideoEncoderAMF()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает Close()
```

<a id="sym-204519"></a>

## TVideoEncoderAMF::IsOpen

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 12 · function

```
bool TVideoEncoderAMF::IsOpen() const
```

Результат определяет оператор != для левого операнда Context и правого операнда nullptr.

AST · строки 12–15

```
14 Возвращает Context != nullptr
```

<a id="sym-204520"></a>

## TVideoEncoderAMF::Open

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 18 · function

```
FAVResult TVideoEncoderAMF::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 18–39

```
20 Вызывает Close()
22 Вызывает TVideoEncoder<TResource, FVideoEncoderConfigAMF>::Open(NewDevice, NewInstance)
24 Записывает в FrameCount значение 0
26 Объявляет — AMF_RESULT const Result = FAPI::Get<FAMF>().GetFactory()->CreateContext(&Context);
27 Если (Result != AMF_OK)
29   Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create encoder context"), TEXT("AMF"), Result)
32 Объявляет — FAVResult const AVResult = FVideoEncoderAMF::template SetupContext<TResource>(*this);
33 Если (AVResult.IsNotSuccess())
35   Возвращает AVResult
38 Возвращает EAVResult::Success
```

<a id="sym-204521"></a>

## TVideoEncoderAMF::Close

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 42 · function

```
void TVideoEncoderAMF::Close()
```

AST · строки 42–70

```
44 Если (IsOpen())
46   Записывает в bInitialized значение false
48   Если (Encoder != nullptr)
50     Объявляет — AMF_RESULT const Result = Encoder->Terminate();
51     Если (Result != AMF_OK)
53       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder component"), TEXT("AMF"), Result)
56     Записывает в Encoder значение nullptr
59   Если (Context != nullptr)
61     Объявляет — AMF_RESULT const Result = Context->Terminate();
62     Если (Result != AMF_OK)
64       Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder context"), TEXT("AMF"), Result)
67     Записывает в Context значение nullptr
```

<a id="sym-204522"></a>

## TVideoEncoderAMF::IsInitialized

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 73 · function

```
bool TVideoEncoderAMF::IsInitialized() const
```

Результат определяет оператор != для левого операнда Encoder и правого операнда nullptr.

AST · строки 73–76

```
75 Возвращает Encoder != nullptr
```

<a id="sym-204523"></a>

## TVideoEncoderAMF::ApplyConfig

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 79 · function

```
FAVResult TVideoEncoderAMF::ApplyConfig()
```

AST · строки 79–131

```
81 Если (IsOpen())
83   Объявляет — FVideoEncoderConfigAMF const& PendingConfig = this->GetPendingConfig();
84   Если (this->AppliedConfig != PendingConfig)
86     Если (IsInitialized())
89       Если (this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_FRAMESIZE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_FRAMERATE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_EXTRADATA, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_USAGE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_PROFILE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_PROFILE_LEVEL, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_MAX_LTR_FRAMES, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_SCANTYPE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_MAX_NUM_REFRAMES, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_ASPECT_RATIO, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_FULL_RANGE_COLOR, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_LOWLATENCY_MODE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_PRE_ANALYSIS_ENABLE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_PREENCODE_ENABLE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_QUALITY_PRESET, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_COLOR_BIT_DEPTH, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_INPUT_COLOR_PROFILE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_INPUT_TRANSFER_CHARACTERISTIC, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_INPUT_COLOR_PRIMARIES, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_INPUT_HDR_METADATA, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_OUTPUT_COLOR_PROFILE, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_OUTPUT_TRANSFER_CHARACTERISTIC, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_OUTPUT_COLOR_PRIMARIES, PendingConfig) && this->AppliedConfig.CompareProperty(AMF_VIDEO_ENCODER_OUTPUT_HDR_METADATA, PendingConfig) && // If the height or width is different, we need to reconstruct the encoder this->AppliedConfig.Width == PendingConfig.Width && this->AppliedConfig.Height == PendingConfig.Height)
93         Вызывает this->AppliedConfig.SetDifferencesOnly(PendingConfig, Encoder)
95       Иначе
97         Объявляет — AMF_RESULT const Result = Encoder->Terminate();
98         Если (Result != AMF_OK)
100           Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to destroy encoder component"), TEXT("AMF"), Result)
103         Записывает в Encoder значение nullptr
107     Если (!IsInitialized())
109       Объявляет — AMF_RESULT Result = FAPI::Get<FAMF>().GetFactory()->CreateComponent(Context, TCHAR_TO_WCHAR(*PendingConfig.CodecType.ToString()), &Encoder);
110       Если (Result != AMF_OK)
112         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to create encoder component"), TEXT("AMF"), Result)
115       Вызывает PendingConfig.CopyTo(Encoder)
117       Записывает в Result значение Encoder->Init(amf::AMF_SURFACE_BGRA, PendingConfig.Width, PendingConfig.Height)
118       Если (Result != AMF_OK)
120         Вызывает Close()
122         Возвращает FAVResult(EAVResult::ErrorCreating, TEXT("Failed to initialize encoder"), TEXT("AMF"), Result)
127   Возвращает TVideoEncoder<TResource, FVideoEncoderConfigAMF>::ApplyConfig()
130 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("AMF"))
```

<a id="sym-204524"></a>

## TVideoEncoderAMF::SendFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 158 · function

```
FAVResult TVideoEncoderAMF::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp,bool bForceKeyframe)
```

AST · строки 158–219

```
160 Если (IsOpen())
162   Объявляет — FAVResult AVResult = ApplyConfig();
163   Если (AVResult.IsNotSuccess())
165     Возвращает AVResult
168   Если (Resource.IsValid())
170     Объявляет — TSharedPtr<amf::AMFSurfacePtr>& ResourceMapping = Resource->template PinMapping<amf::AMFSurfacePtr>();
171     Если (!ResourceMapping.IsValid())
173       Записывает в AVResult значение FVideoEncoderAMF::template MapSurface<TResource>(*this, ResourceMapping, Resource)
174       Если (AVResult.IsNotSuccess())
176         Возвращает AVResult
180     Вызывает ResourceMapping->GetPtr()->SetPts(Timestamp)
182     Ветка препроцессора — #if PLATFORM_WINDOWS
183       Вызывает ResourceMapping->GetPtr()->SetProperty(AMF_VIDEO_ENCODER_STATISTICS_FEEDBACK, true)
186     Если (bForceKeyframe)
188       Объявляет — AMF_RESULT Result = ResourceMapping->GetPtr()->SetProperty(AMF_VIDEO_ENCODER_FORCE_PICTURE_TYPE, AMF_VIDEO_ENCODER_PICTURE_TYPE_IDR);
189       Если (Result != AMF_OK)
191         Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to force keyframe"), TEXT("AMF"), Result)
194       Если (this->AppliedConfig.RepeatSPSPPS)
196         Записывает в Result значение ResourceMapping->GetPtr()->SetProperty(AMF_VIDEO_ENCODER_INSERT_SPS, true)
197         Если (Result != AMF_OK)
199           Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to force SPS"), TEXT("AMF"), Result)
202         Записывает в Result значение ResourceMapping->GetPtr()->SetProperty(AMF_VIDEO_ENCODER_INSERT_PPS, true)
203         Если (Result != AMF_OK)
205           Возвращает FAVResult(EAVResult::ErrorMapping, TEXT("Failed to force PPS"), TEXT("AMF"), Result)
210     Объявляет — FScopeLock const ResourceLock = Resource->LockScope();
212     Возвращает SendFrame(ResourceMapping->GetPtr(), false)
215   Возвращает SendFrame(nullptr, false)
218 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("AMF"))
```

<a id="sym-204525"></a>

## TVideoEncoderAMF::SendFrame

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 222 · function

```
FAVResult TVideoEncoderAMF::SendFrame(amf::AMFSurfacePtr Input,bool bShouldApplyConfig)
```

AST · строки 222–286

```
224 Если (IsOpen())
226   Если (bShouldApplyConfig)
228     Объявляет — FAVResult AVResult = ApplyConfig();
229     Если (AVResult.IsNotSuccess())
231       Возвращает AVResult
235   Если (Input != nullptr)
237     Объявляет — AMF_RESULT const Result = Encoder->SubmitInput(Input);
238     Если (Result != AMF_OK)
240       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to encode frame"), TEXT("AMF"), Result)
242     Иначе
244       Если (Result == AMF_NEED_MORE_INPUT)
246         Возвращает EAVResult::PendingInput
249       Объявляет — amf::AMFDataPtr PacketData;
250       Цикл с условием — while (Encoder->QueryOutput(&PacketData) != AMF_OK)
254       Объявляет — amf::AMFBufferPtr const PacketBuffer(PacketData);
256       Объявляет — TSharedPtr<uint8> const CopiedData = MakeShareable(new uint8[PacketBuffer->GetSize()]);
257       Вызывает FMemory::BigBlockMemcpy(CopiedData.Get(), PacketBuffer->GetNative(), PacketBuffer->GetSize())
259       Объявляет — int32 PacketQP = 0;
260       Объявляет — uint32 PacketType = 0;
263       Вызывает PacketData->GetProperty(AMF_VIDEO_ENCODER_STATISTIC_FRAME_QP, &PacketQP)
265       Вызывает PacketData->GetProperty(AMF_VIDEO_ENCODER_OUTPUT_DATA_TYPE, &PacketType)
267       Вызывает Packets.Enqueue( FVideoPacket( CopiedData, PacketBuffer->GetSize(), PacketBuffer->GetPts(), ++FrameCount, PacketQP, PacketType == AMF_VIDEO_ENCODER_OUTPUT_DATA_TYPE_IDR))
277   Иначе
279     Вызывает Encoder->Flush()
282   Возвращает EAVResult::Success
285 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("AMF"))
```

<a id="sym-204526"></a>

## TVideoEncoderAMF::ReceivePacket

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecs/Public/Video/Encoders/VideoEncoderAMF.hpp, строка 289 · function

```
FAVResult TVideoEncoderAMF::ReceivePacket(FVideoPacket & OutPacket)
```

AST · строки 289–302

```
291 Если (IsOpen())
293   Если (Packets.Dequeue(OutPacket))
295     Возвращает EAVResult::Success
298   Возвращает EAVResult::PendingInput
301 Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"), TEXT("AMF"))
```

<a id="sym-204527"></a>

## FAMFCodecRHI::StartupModule

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecsRHI/Private/AMFCodecsRHIModule.cpp, строка 20 · function

```
void FAMFCodecRHI::StartupModule()
```

AST · строки 20–66

```
22 Если (FApp::CanEverRender())
24   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden; if (RHIType == ERHIInterfaceType::D3D12 || RHIType == ERHIInterfaceType::D3D11) { const_cast<FAMF&>(FAPI::Get<FAMF>()).bHasCompatibleGPU = IsRHIDeviceAMD(); } else { // Vulkan is not supported with our AMF implementation yet. const_cast<FAMF&>(FAPI::Get<FAMF>()).bHasCompatibleGPU = false; } })
```

<a id="sym-204528"></a>

## FAMFCodecRHI::StartupModule::__anon6c8bbfde0102

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecsRHI/Private/AMFCodecsRHIModule.cpp, строка 25 · function

```
FAMFCodecRHI::StartupModule::__anon6c8bbfde0102()
```

Лямбда AST · строки 25–36

```
24 Захват лямбды — []
26 Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? RHIGetInterfaceType() : ERHIInterfaceType::Hidden;
27 Если (RHIType == ERHIInterfaceType::D3D12 || RHIType == ERHIInterfaceType::D3D11)
29   Записывает в const_cast<FAMF&>(FAPI::Get<FAMF>()).bHasCompatibleGPU значение IsRHIDeviceAMD()
31 Иначе
34   Записывает в const_cast<FAMF&>(FAPI::Get<FAMF>()).bHasCompatibleGPU значение false
```

<a id="sym-204529"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/AMFCodecs/Source/AMFCodecsRHI/Private/AMFCodecsRHIModule.cpp, строка 69 · prototype

```
IMPLEMENT_MODULE(FAMFCodecRHI,AMFCodecsRHI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-204530"></a>

## FAVCodecCoreModule::StartupModule

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVCodecsCoreModule.cpp, строка 12 · function

```
void FAVCodecCoreModule::StartupModule()
```

AST · строки 12–16

```
14 Вызывает FAVDevice::GetSoftwareDevice()->SetContext<FVideoContextCPU>( MakeShared<FVideoContextCPU>())
```

<a id="sym-204531"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVCodecsCoreModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FAVCodecCoreModule,AVCodecsCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-204532"></a>

## FAVDevice::GetHardwareDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVDevice.cpp, строка 5 · function

```
TSharedRef<FAVDevice> & FAVDevice::GetHardwareDevice(int32 Index)
```

Границы Ctags · строки 5–15

```
7 Объявляет — static TArray<TSharedRef<FAVDevice>> Devices;
9 Если (Devices.Num() <= Index)
11   Вызывает Devices.EmplaceAt(Index, MakeShared<FAVDevice>())
14 Возвращает Devices[Index]
```

<a id="sym-204533"></a>

## FAVDevice::GetSoftwareDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVDevice.cpp, строка 17 · function

```
TSharedRef<FAVDevice> & FAVDevice::GetSoftwareDevice()
```

Границы Ctags · строки 17–21

```
19 Объявляет — static TSharedRef<FAVDevice> Device = MakeShared<FAVDevice>();
20 Возвращает Device
```

<a id="sym-204534"></a>

## FAVResource::FAVResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResource.cpp, строка 5 · function

```
FAVResource::FAVResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout)
```

AST · строки 5–9

```
6 Инициализирует — : Device(Device) , Layout(Layout)
8 Пустое тело функции.
```

<a id="sym-204535"></a>

## FAVResource::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResource.cpp, строка 11 · function

```
FAVResult FAVResource::Validate() const
```

AST · строки 11–14

```
13 Возвращает EAVResult::Success
```

<a id="sym-204536"></a>

## FAVResource::Lock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResource.cpp, строка 16 · function

```
void FAVResource::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает Mutex.Lock()
```

<a id="sym-204537"></a>

## FAVResource::LockScope

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResource.cpp, строка 21 · function

```
FScopeLock FAVResource::LockScope()
```

Возвращает результат FScopeLock с аргументами &Mutex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FScopeLock(&Mutex)
```

<a id="sym-204538"></a>

## FAVResource::Unlock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResource.cpp, строка 26 · function

```
void FAVResource::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Mutex.Unlock()
```

<a id="sym-204539"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogAVCodecs)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-204540"></a>

## ToString

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 8 · function

```
FString ToString(EAVResult Result)
```

AST · строки 8–64

```
10 Объявляет — static auto constexpr Prettify = [](FString RawValue) -> FString { TStringBuilder<256> ResultString; ResultString.Append(RawValue); for (int i = 1; i < ResultString.Len(); ++i) { if (FChar::IsUpper(ResultString.GetData()[i])) { ResultString.InsertAt(i, TEXT(" ")); ++i; } } return FString(ResultString); };
29 Операция — #define CASE(Result) \ case EAVResult::Result: return Prettify(TEXT(#Result));
32 Выбор ветви — switch (Result)
34   Вызывает CASE(Unknown)
36   Вызывает CASE(Fatal)
37   Вызывает CASE(FatalUnsupported)
39   Вызывает CASE(Error)
40   Вызывает CASE(ErrorUnsupported)
41   Вызывает CASE(ErrorInvalidState)
42   Вызывает CASE(ErrorCreating)
43   Вызывает CASE(ErrorDestroying)
44   Вызывает CASE(ErrorResolving)
45   Вызывает CASE(ErrorMapping)
46   Вызывает CASE(ErrorUnmapping)
47   Вызывает CASE(ErrorLocking)
48   Вызывает CASE(ErrorUnlocking)
50   Вызывает CASE(Warning)
51   Вызывает CASE(WarningInvalidState)
53   Вызывает CASE(Pending)
54   Вызывает CASE(PendingInput)
55   Вызывает CASE(PendingOutput)
57   Вызывает CASE(Success)
59   Ветка default
60     Возвращает FString::Printf(TEXT("%d"), EnumToUnderlyingType(Result))
63 Операция — #undef CASE
```

<a id="sym-204541"></a>

## ToString::__anonaf14229b0102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 11 · function

```
FString ToString::__anonaf14229b0102(FString RawValue)
```

Лямбда AST · строки 11–26

```
10 Захват лямбды — []
12 Объявляет — TStringBuilder<256> ResultString;
13 Вызывает ResultString.Append(RawValue)
15 Цикл — for (int i = 1; i < ResultString.Len(); ++i)
17   Если (FChar::IsUpper(ResultString.GetData()[i]))
19     Вызывает ResultString.InsertAt(i, TEXT(" "))
21     Операция — ++i
25 Возвращает FString(ResultString)
```

<a id="sym-204542"></a>

## FAVResult::Handle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 66 · function

```
FAVResult & FAVResult::Handle()
```

Границы Ctags · строки 66–71

```
68 Записывает в bHandled значение true
70 Возвращает *this
```

<a id="sym-204543"></a>

## FAVResult::ToString

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 73 · function

```
FString FAVResult::ToString() const
```

AST · строки 73–103

```
75 Объявляет — TStringBuilder<256> ResultString;
76 Вызывает ResultString.Append(Message)
78 Если (!Vendor.IsEmpty())
80   Если (ResultString.Len() > 0)
82     Вызывает ResultString.Append(TEXT(" "))
85   Если (VendorValue != EMPTY_VENDOR_VALUE)
87     Вызывает ResultString.Appendf(TEXT("[%s %d]"), *Vendor, VendorValue)
89   Иначе
91     Вызывает ResultString.Appendf(TEXT("[%s]"), *Vendor)
95 Если (ResultString.Len() > 0)
97   Вызывает ResultString.InsertAt(0, TEXT(": "))
100 Вызывает ResultString.InsertAt(0, ::ToString(Value))
102 Возвращает FString(ResultString)
```

<a id="sym-204544"></a>

## FAVResult::Log

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 105 · function

```
void FAVResult::Log() const
```

AST · строки 105–141

```
107 Если (IsInGameThread())
109   Если (IsFatal())
111     Вызывает UE_LOGF(LogAVCodecs, Fatal, "%ls", *ToString())
113   Иначе
113     Если (IsError())
115       Вызывает UE_LOGF(LogAVCodecs, Error, "%ls", *ToString())
117     Иначе
117       Если (IsWarning())
119         Вызывает UE_LOGF(LogAVCodecs, Warning, "%ls", *ToString())
121       Иначе
121         Если (IsPending())
123           Вызывает UE_LOGF(LogAVCodecs, Verbose, "%ls", *ToString())
125         Иначе
125           Если (IsSuccess())
127             Вызывает UE_LOGF(LogAVCodecs, Verbose, "%ls", *ToString())
129           Иначе
131             Вызывает UE_LOGF(LogAVCodecs, Log, "%ls", *ToString())
134 Иначе
136   Вызывает AsyncTask(ENamedThreads::GameThread, [Self = *this]() { Self.Log(); })
```

<a id="sym-204545"></a>

## FAVResult::Log::__anonaf14229b0202

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/AVResult.cpp, строка 137 · function

```
FAVResult::Log::__anonaf14229b0202()
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [Self = *this]
138 Вызывает Self.Log()
```

<a id="sym-204546"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/AudioDecoder.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FAudioDecoder)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204547"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/AudioEncoder.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FAudioEncoder)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204548"></a>

## FAudioResource::FAudioResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/AudioResource.cpp, строка 5 · function

```
FAudioResource::FAudioResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FAudioDescriptor const & Descriptor)
```

AST · строки 5–9

```
6 Инициализирует — : FAVResource(Device, Layout) , Descriptor(Descriptor)
8 Пустое тело функции.
```

<a id="sym-204549"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Encoders/Configs/AudioEncoderConfigAAC.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FAudioEncoderConfigAAC)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204550"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Resources/AudioResourceCPU.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FAudioContextCPU)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204551"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Resources/AudioResourceCPU.cpp, строка 6 · prototype

```
REGISTER_TYPEID(FAudioResourceCPU)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204552"></a>

## FAudioContextCPU::FAudioContextCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Resources/AudioResourceCPU.cpp, строка 8 · function

```
FAudioContextCPU::FAudioContextCPU()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-204553"></a>

## FAudioResourceCPU::FAudioResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Resources/AudioResourceCPU.cpp, строка 12 · function

```
FAudioResourceCPU::FAudioResourceCPU(TSharedRef<FAVDevice> const & Device,TSharedPtr<float> const & Raw,FAVLayout const & Layout,FAudioDescriptor const & Descriptor)
```

AST · строки 12–16

```
13 Инициализирует — : TAudioResource(Device, Layout, Descriptor) , Raw(Raw)
15 Пустое тело функции.
```

<a id="sym-204554"></a>

## FAudioResourceCPU::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Audio/Resources/AudioResourceCPU.cpp, строка 18 · function

```
FAVResult FAudioResourceCPU::Validate() const
```

AST · строки 18–26

```
20 Если (!Raw.IsValid())
22   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("CPU"))
25 Возвращает EAVResult::Success
```

<a id="sym-204555"></a>

## UE::AVCodecCore::H264::FindNALUs

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 39 · function

```
FAVResult UE::AVCodecCore::H264::FindNALUs(FVideoPacket const & InPacket,TArray<FNaluH264> & FoundNalus)
```

AST · строки 39–113

```
41 Объявляет — FBitstreamReader Reader(InPacket.DataPtr.Get(), InPacket.DataSize);
42 Если (Reader.NumBytesRemaining() < 3)
44   Возвращает FAVResult(EAVResult::Warning, TEXT("Bitstream not long enough to hold a NALU"), TEXT("BitstreamParserH264"))
47 Объявляет — TArrayView64<uint8> const Data = InPacket.GetData();
50 Цикл — for (int64 i = 0; i < Data.Num() - 2;)
52   Если (Data[i + 2] > 1)
54     Обновляет i операцией += с 3
56   Иначе
56     Если (Data[i + 2] == 1)
58       Если (Data[i + 1] == 0 && Data[i] == 0)
61         Объявляет — FNaluH264 NalInfo = { (uint64)i, 0, 3, 0, ENaluType::Unspecified, nullptr };
62         Если (NalInfo.Start > 0 && Data[NalInfo.Start - 1] == 0)
64           Операция — ++NalInfo.StartCodeSize
65           Операция — --NalInfo.Start
68         Объявляет — FBitstreamReader Bitstream(&Data[NalInfo.Start + NalInfo.StartCodeSize], 1);
69         Вызывает verifyf(Bitstream.ReadBits(1) == 0, TEXT("Forbidden Zero bit not Zero in NAL Header"))
71         Записывает в NalInfo.RefIdc значение Bitstream.ReadBits(2)
72         Записывает в NalInfo.Type значение (ENaluType)Bitstream.ReadBits(5)
74         Записывает в NalInfo.Data значение &Data[NalInfo.Start + NalInfo.StartCodeSize + 1]
77         Если (FoundNalus.Num() > 0)
79           Записывает в FoundNalus.Last().Size значение NalInfo.Start - (FoundNalus.Last().Start + FoundNalus.Last().StartCodeSize)
82         Вызывает FoundNalus.Add(NalInfo)
85       Обновляет i операцией += с 3
87     Иначе
89       Операция — ++i
93 Если (FoundNalus.Num() == 0)
95   Возвращает FAVResult(EAVResult::PendingInput, TEXT("no NALUs found in BitDataStream"), TEXT("BitstreamParserH264"))
99 Записывает в FoundNalus.Last().Size значение Data.Num() - (FoundNalus.Last().Start + FoundNalus.Last().StartCodeSize)
101 Ветка препроцессора — #if !IS_PROGRAM
103   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("FAVExtension::TransformConfig found %d NALUs in bitdatastream"), FoundNalus.Num()))
105   Перебор — for (const FNaluH264& NalUInfo : FoundNalus)
107     Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("Found NALU at %llu size %llu with type %u"), NalUInfo.Start, NalUInfo.Size, (uint8)NalUInfo.Type))
112 Возвращает EAVResult::Success
```

<a id="sym-204556"></a>

## UE::AVCodecCore::H264::ParseSEI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 115 · function

```
FAVResult UE::AVCodecCore::H264::ParseSEI(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,SEI_t & OutSEI)
```

AST · строки 115–119

```
118 Возвращает FAVResult(EAVResult::Success, TEXT("SEI Unimplemented"))
```

<a id="sym-204557"></a>

## UE::AVCodecCore::H264::ParseScalingList

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 121 · function

```
void UE::AVCodecCore::H264::ParseScalingList(FBitstreamReader & Bitstream,const uint8 & chroma_format_idc,FNalu::U<1> scaling_list_present_flag[12],uint8 ScalingList4x4[6][16],uint8 ScalingList8x8[6][64])
```

AST · строки 121–180

```
123 Объявляет — auto scaling_list = [&Bitstream](uint8* scalingList, int32 sizeOfScalingList, bool& useDefaultScalingMatrixFlag) -> void { int32 lastScale = 8; int32 nextScale = 8; for (int32 j = 0; j < sizeOfScalingList; ++j) { if (nextScale) { FNalu::SE delta_scale; Bitstream.Read(delta_scale); nextScale = (lastScale + delta_scale + 256) % 256; useDefaultScalingMatrixFlag = (j == 0 && nextScale == 0); } scalingList[j] = (nextScale == 0) ? lastScale : nextScale; lastScale = scalingList[j]; } };
142 Объявляет — bool useDefaultScalingMatrixFlag = false;
143 Цикл — for (int32 i = 0, iMax = (chroma_format_idc != 3) ? 8 : 12; i < iMax; ++i)
145   Вызывает Bitstream.Read(scaling_list_present_flag[i])
146   Если (scaling_list_present_flag[i])
148     Если (i < 6)
150       Вызывает scaling_list(ScalingList4x4[i], 16, useDefaultScalingMatrixFlag)
151       Если (useDefaultScalingMatrixFlag)
153         Если (i < 3)
155           Вызывает FMemory::Memcpy(ScalingList4x4[i], Default_4x4_Intra, 16)
157         Иначе
159           Вызывает FMemory::Memcpy(ScalingList4x4[i], Default_4x4_Inter, 16)
163     Иначе
165       Вызывает scaling_list(ScalingList8x8[i - 6], 64, useDefaultScalingMatrixFlag)
166       Если (useDefaultScalingMatrixFlag)
168         Если (i % 2)
170           Вызывает FMemory::Memcpy(ScalingList8x8[i - 6], Default_8x8_Intra, 64)
172         Иначе
174           Вызывает FMemory::Memcpy(ScalingList8x8[i - 6], Default_8x8_Inter, 64)
```

<a id="sym-204558"></a>

## UE::AVCodecCore::H264::ParseScalingList::__anon34d6d3dc0102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 124 · function

```
void UE::AVCodecCore::H264::ParseScalingList::__anon34d6d3dc0102(uint8* scalingList, int32 sizeOfScalingList, bool& useDefaultScalingMatrixFlag)
```

Лямбда AST · строки 124–140

```
123 Захват лямбды — [&Bitstream]
125 Объявляет — int32 lastScale = 8;
126 Объявляет — int32 nextScale = 8;
127 Цикл — for (int32 j = 0; j < sizeOfScalingList; ++j)
129   Если (nextScale)
131     Объявляет — FNalu::SE delta_scale;
132     Вызывает Bitstream.Read(delta_scale)
134     Записывает в nextScale значение (lastScale + delta_scale + 256) % 256
135     Записывает в useDefaultScalingMatrixFlag значение (j == 0 && nextScale == 0)
137   Записывает в scalingList[j] значение (nextScale == 0) ? lastScale : nextScale
138   Записывает в lastScale значение scalingList[j]
```

<a id="sym-204559"></a>

## UE::AVCodecCore::H264::ParseSPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 182 · function

```
FAVResult UE::AVCodecCore::H264::ParseSPS(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> & OutMapSPS)
```

AST · строки 182–296

```
185 Объявляет — FNalu::U<8, EH264ProfileIDC> profile_idc;
186 Вызывает Bitstream.Read(profile_idc)
188 Объявляет — FNalu::U<8, EH264ConstraintFlag> constraint_flags;
189 Вызывает Bitstream.Read(constraint_flags)
191 Объявляет — FNalu::U<8> level_idc;
192 Вызывает Bitstream.Read(level_idc)
194 Объявляет — FNalu::UE seq_parameter_set_id;
195 Вызывает Bitstream.Read(seq_parameter_set_id)
198 Объявляет — SPS_t& OutSPS = OutMapSPS.FindOrAdd(seq_parameter_set_id);
200 Записывает в OutSPS.profile_idc значение profile_idc
201 Записывает в OutSPS.constraint_flags значение constraint_flags
202 Записывает в OutSPS.level_idc значение level_idc
203 Записывает в OutSPS.seq_parameter_set_id значение seq_parameter_set_id
205 Если (OutSPS.profile_idc == EH264ProfileIDC::High || OutSPS.profile_idc == EH264ProfileIDC::High10 || OutSPS.profile_idc == EH264ProfileIDC::High422 || OutSPS.profile_idc == EH264ProfileIDC::High444 || OutSPS.profile_idc == EH264ProfileIDC::CALVLC444Intra || OutSPS.profile_idc == EH264ProfileIDC::ScalableBaseline || OutSPS.profile_idc == EH264ProfileIDC::ScalableHigh || OutSPS.profile_idc == EH264ProfileIDC::MultiviewHigh || OutSPS.profile_idc == EH264ProfileIDC::StereoHigh || OutSPS.profile_idc == EH264ProfileIDC::MultiviewDepthHigh || OutSPS.profile_idc == EH264ProfileIDC::MultiresolutionFrameCompatibleHigh || OutSPS.profile_idc == EH264ProfileIDC::EnhancedMultiviewDepthHigh)
218   Вызывает Bitstream.Read(OutSPS.chroma_format_idc)
220   Если (OutSPS.chroma_format_idc == 3)
222     Вызывает Bitstream.Read(OutSPS.separate_colour_plane_flag)
225   Вызывает Bitstream.Read( OutSPS.bit_depth_luma_minus8, // ue(v) OutSPS.bit_depth_chroma_minus8, // ue(8) OutSPS.qpprime_y_zero_transform_bypass_flag, // u(1) OutSPS.seq_scaling_matrix_present_flag)
231   Если (OutSPS.seq_scaling_matrix_present_flag)
233     Вызывает ParseScalingList(Bitstream, OutSPS.chroma_format_idc, OutSPS.seq_scaling_list_present_flag, OutSPS.ScalingList4x4, OutSPS.ScalingList8x8)
237 Объявляет — const uint32_t MaxLog2Minus4 = 12;
238 Вызывает Bitstream.Read(OutSPS.log2_max_frame_num_minus4)
239 Если (OutSPS.log2_max_frame_num_minus4 > MaxLog2Minus4)
241   Возвращает FAVResult(EAVResult::Error, TEXT("log2_max_frame_num_minus4 > MaxLog2Minus4"), TEXT("H264"))
244 Вызывает Bitstream.Read(OutSPS.pic_order_cnt_type)
245 Если (OutSPS.pic_order_cnt_type == 0)
247   Вызывает Bitstream.Read(OutSPS.log2_max_pic_order_cnt_lsb_minus4)
248   Если (OutSPS.log2_max_pic_order_cnt_lsb_minus4 > MaxLog2Minus4)
250     Возвращает FAVResult(EAVResult::Error, TEXT("log2_max_pic_order_cnt_lsb_minus4 > MaxLog2Minus4"), TEXT("H264"))
253 Иначе
253   Если (OutSPS.pic_order_cnt_type == 1)
255     Вызывает Bitstream.Read( OutSPS.delta_pic_order_always_zero_flag, // u(1) OutSPS.offset_for_non_ref_pic, // se(v) OutSPS.offset_for_top_to_bottom_field, // se(v) OutSPS.num_ref_frames_in_pic_order_cnt_cycle)
261     Цикл — for (uint32 i = 0; i < OutSPS.num_ref_frames_in_pic_order_cnt_cycle; ++i)
263       Вызывает Bitstream.Read(OutSPS.offset_for_ref_frame[i])
267 Вызывает Bitstream.Read( OutSPS.max_num_ref_frames, // ue(v) OutSPS.gaps_in_frame_num_value_allowed_flag, // u(1) OutSPS.pic_width_in_mbs_minus1, // ue(v) OutSPS.pic_height_in_map_units_minus1)
273 Вызывает Bitstream.Read(OutSPS.frame_mbs_only_flag)
274 Если (!OutSPS.frame_mbs_only_flag)
276   Вызывает Bitstream.Read(OutSPS.mb_adaptive_frame_field_flag)
279 Вызывает Bitstream.Read(OutSPS.direct_8x8_inference_flag)
281 Вызывает Bitstream.Read(OutSPS.frame_cropping_flag)
282 Если (OutSPS.frame_cropping_flag)
284   Вызывает Bitstream.Read( OutSPS.frame_crop_left_offset, // ue(v) OutSPS.frame_crop_right_offset, // ue(v) OutSPS.frame_crop_top_offset, // ue(v) OutSPS.frame_crop_bottom_offset)
291 Вызывает Bitstream.Read(OutSPS.vui_parameters_present_flag)
295 Возвращает EAVResult::Success
```

<a id="sym-204560"></a>

## UE::AVCodecCore::H264::ParsePPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 298 · function

```
FAVResult UE::AVCodecCore::H264::ParsePPS(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> & OutMapPPS)
```

AST · строки 298–387

```
300 Объявляет — FNalu::UE pic_parameter_set_id;
301 Вызывает Bitstream.Read(pic_parameter_set_id)
303 Объявляет — PPS_t& OutPPS = OutMapPPS.FindOrAdd(pic_parameter_set_id);
304 Записывает в OutPPS.pic_parameter_set_id значение pic_parameter_set_id
306 Вызывает Bitstream.Read( OutPPS.seq_parameter_set_id, // ue(v) OutPPS.entropy_coding_mode_flag, // u(1) OutPPS.bottom_field_pic_order_in_frame_present_flag, // u(1) OutPPS.num_slice_groups_minus1)
312 Если ( OutPPS.num_slice_groups_minus1 > 0 )
314   Вызывает Bitstream.Read(OutPPS.slice_group_map_type)
315   Если ( OutPPS.slice_group_map_type == 0 )
317     Вызывает OutPPS.run_length_minus1.AddUninitialized(OutPPS.num_slice_groups_minus1 + 1)
318     Цикл — for (uint32 iGroup = 0; iGroup <= OutPPS.num_slice_groups_minus1; iGroup++ )
320       Вызывает Bitstream.Read(OutPPS.run_length_minus1[ iGroup ])
323   Иначе
323     Если ( OutPPS.slice_group_map_type == 1 )
328     Иначе
328       Если ( OutPPS.slice_group_map_type == 2 )
330         Вызывает OutPPS.top_left.AddUninitialized(OutPPS.num_slice_groups_minus1 + 1)
331         Вызывает OutPPS.bottom_right.AddUninitialized(OutPPS.num_slice_groups_minus1 + 1)
332         Цикл — for (uint32 iGroup = 0; iGroup < OutPPS.num_slice_groups_minus1; iGroup++ )
334           Вызывает Bitstream.Read( OutPPS.top_left[ iGroup ], // ue(v) OutPPS.bottom_right[ iGroup ])
339       Иначе
339         Если ( OutPPS.slice_group_map_type == 3 || OutPPS.slice_group_map_type == 4 || OutPPS.slice_group_map_type == 5 )
343           Вызывает Bitstream.Read( OutPPS.slice_group_change_direction_flag, // u(1) OutPPS.slice_group_change_rate_minus1)
347         Иначе
347           Если ( OutPPS.slice_group_map_type == 6 )
349             Вызывает Bitstream.Read(OutPPS.pic_size_in_map_units_minus1)
350             Объявляет — unsigned long numBits = 0;
351             Ветка препроцессора — #if defined(_MSC_VER)
352               Вызывает _BitScanForward(&numBits, OutPPS.pic_size_in_map_units_minus1 + 1)
353               Ветка препроцессора — #else
354                 Записывает в numBits значение __builtin_ctz(OutPPS.pic_size_in_map_units_minus1 + 1)
356             Цикл — for( uint32 i = 0; i <= OutPPS.pic_size_in_map_units_minus1; i++ )
358               Вызывает Bitstream.ReadBits(OutPPS.slice_group_id[i], numBits)
363 Вызывает Bitstream.Read(OutPPS.num_ref_idx_l0_default_active_minus1, // ue(v) OutPPS.num_ref_idx_l1_default_active_minus1, // ue(v) OutPPS.weighted_pred_flag, // u(1) OutPPS.weighted_bipred_idc, // u(2) OutPPS.pic_init_qp_minus26, // se(v) OutPPS.pic_init_qs_minus26, // se(v) OutPPS.chroma_qp_index_offset, // se(v) OutPPS.deblocking_filter_control_present_flag, // u(1) OutPPS.constrained_intra_pred_flag, // u(1) OutPPS.redundant_pic_cnt_present_flag)
374 Объявляет — auto more_rbsp_data = [&Bitstream]() -> bool { if(Bitstream.NumBitsRemaining() > 0) { return true; } return false; };
386 Возвращает EAVResult::Success
```

<a id="sym-204561"></a>

## UE::AVCodecCore::H264::ParsePPS::__anon34d6d3dc0202

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 375 · function

```
bool UE::AVCodecCore::H264::ParsePPS::__anon34d6d3dc0202()
```

Лямбда AST · строки 375–382

```
374 Захват лямбды — [&Bitstream]
376 Если (Bitstream.NumBitsRemaining() > 0)
378   Возвращает true
381 Возвращает false
```

<a id="sym-204562"></a>

## UE::AVCodecCore::H264::ParseSliceHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH264.cpp, строка 389 · function

```
FAVResult UE::AVCodecCore::H264::ParseSliceHeader(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> const & InMapPPS,Slice_t & OutSlice)
```

AST · строки 389–619

```
391 Вызывает Bitstream.Read(OutSlice.first_mb_in_slice, // ue(v) OutSlice.slice_type, // ue(v) OutSlice.pic_parameter_set_id)
395 Объявляет — const PPS_t& CurrentPPS = InMapPPS[OutSlice.pic_parameter_set_id];
396 Объявляет — const SPS_t& CurrentSPS = InMapSPS[CurrentPPS.seq_parameter_set_id];
398 Если (CurrentSPS.separate_colour_plane_flag)
400   Вызывает Bitstream.Read(OutSlice.colour_plane_id)
403 Вызывает Bitstream.ReadBits(OutSlice.frame_num, CurrentSPS.log2_max_frame_num_minus4 + 4)
405 Если (!CurrentSPS.frame_mbs_only_flag)
407   Вызывает Bitstream.Read(OutSlice.field_pic_flag)
408   Если (OutSlice.field_pic_flag)
410     Вызывает Bitstream.Read(OutSlice.bottom_field_flag)
414 Если (InNaluInfo.Type == ENaluType::SliceIdrPicture)
416   Вызывает Bitstream.Read(OutSlice.idr_pic_id)
419 Если (CurrentSPS.pic_order_cnt_type == 0)
421   Вызывает Bitstream.ReadBits(OutSlice.pic_order_cnt_lsb, CurrentSPS.log2_max_pic_order_cnt_lsb_minus4 + 4)
423   Если (CurrentPPS.bottom_field_pic_order_in_frame_present_flag && !OutSlice.field_pic_flag)
425     Вызывает Bitstream.Read(OutSlice.delta_pic_order_cnt_bottom)
429 Если (CurrentSPS.pic_order_cnt_type == 1 && !CurrentSPS.delta_pic_order_always_zero_flag)
431   Вызывает Bitstream.Read(OutSlice.delta_pic_order_cnt[0])
433   Если (CurrentPPS.bottom_field_pic_order_in_frame_present_flag && !OutSlice.field_pic_flag)
435     Вызывает Bitstream.Read(OutSlice.delta_pic_order_cnt[1])
439 Если (CurrentPPS.redundant_pic_cnt_present_flag)
441   Вызывает Bitstream.Read(OutSlice.redundant_pic_cnt)
444 Объявляет — const bool IsP = OutSlice.slice_type == 0 || OutSlice.slice_type == 5;
445 Объявляет — const bool IsB = OutSlice.slice_type == 1 || OutSlice.slice_type == 6;
446 Объявляет — const bool IsI = OutSlice.slice_type == 2 || OutSlice.slice_type == 7;
447 Объявляет — const bool IsSP = OutSlice.slice_type == 3 || OutSlice.slice_type == 8;
448 Объявляет — const bool IsSI = OutSlice.slice_type == 4 || OutSlice.slice_type == 9;
450 Если (IsB)
452   Вызывает Bitstream.Read(OutSlice.direct_spatial_mv_pred_flag)
455 Если ( IsP || IsSP || IsB )
457   Вызывает Bitstream.Read(OutSlice.num_ref_idx_active_override_flag)
459   Если (OutSlice.num_ref_idx_active_override_flag)
461     Вызывает Bitstream.Read(OutSlice.num_ref_idx_l0_active_minus1)
463     Если ( IsB )
465       Вызывает Bitstream.Read(OutSlice.num_ref_idx_l1_active_minus1)
471 Если (InNaluInfo.Type == ENaluType::SliceExtension || InNaluInfo.Type == ENaluType::SliceExtensionForDepthView)
475 Иначе
477   Если ( OutSlice.slice_type % 5 != 2 && OutSlice.slice_type % 5 != 4 )
479     Вызывает Bitstream.Read(OutSlice.ref_pic_list_modification_flag_l0)
480     Если (OutSlice.ref_pic_list_modification_flag_l0)
482       Объявляет — FNalu::UE modification_of_pic_nums_idc;
483       Тело цикла — do
485         Вызывает Bitstream.Read(modification_of_pic_nums_idc)
486         Если (modification_of_pic_nums_idc == 0 || modification_of_pic_nums_idc == 1)
488           Объявляет — FNalu::UE pic_num;
489           Вызывает Bitstream.Read(pic_num)
494         Иначе
494           Если (modification_of_pic_nums_idc == 2)
496             Объявляет — FNalu::UE pic_num;
497             Вызывает Bitstream.Read(pic_num)
483       Условие продолжения — (modification_of_pic_nums_idc != 3)
507   Если (OutSlice.slice_type % 5 == 1)
509     Вызывает Bitstream.Read(OutSlice.ref_pic_list_modification_flag_l1)
510     Если (OutSlice.ref_pic_list_modification_flag_l1)
512       Объявляет — FNalu::UE modification_of_pic_nums_idc;
513       Тело цикла — do
515         Вызывает Bitstream.Read(modification_of_pic_nums_idc)
516         Если (modification_of_pic_nums_idc == 0 || modification_of_pic_nums_idc == 1)
518           Объявляет — FNalu::UE pic_num;
519           Вызывает Bitstream.Read(pic_num)
524         Иначе
524           Если (modification_of_pic_nums_idc == 2)
526             Объявляет — FNalu::UE pic_num;
527             Вызывает Bitstream.Read(pic_num)
513       Условие продолжения — (modification_of_pic_nums_idc != 3)
538 Если ( (CurrentPPS.weighted_pred_flag && ( IsP || IsSP )) || (CurrentPPS.weighted_bipred_idc == 1 && IsB) )
543 Если (InNaluInfo.RefIdc != 0)
546   Если (InNaluInfo.Type == ENaluType::SliceIdrPicture)
548     Вызывает Bitstream.Read(OutSlice.no_output_of_prior_pic_flag, // u(1) OutSlice.long_term_reference_flag)
551   Иначе
553     Вызывает Bitstream.Read(OutSlice.adaptive_ref_pic_marking_mode_flag)
554     Если (OutSlice.adaptive_ref_pic_marking_mode_flag)
556       Объявляет — FNalu::UE memory_management_control_operation;
557       Тело цикла — do
559         Вызывает Bitstream.Read(memory_management_control_operation)
560         Если (memory_management_control_operation == 1 || memory_management_control_operation == 3)
562           Вызывает Bitstream.Read(OutSlice.difference_of_pic_nums_minus1)
564         Если (memory_management_control_operation == 2)
566           Вызывает Bitstream.Read(OutSlice.long_term_pic_num)
568         Если (memory_management_control_operation == 3 || memory_management_control_operation == 6)
570           Вызывает Bitstream.Read(OutSlice.long_term_frame_idx)
572         Если (memory_management_control_operation == 4)
574           Вызывает Bitstream.Read(OutSlice.max_long_term_frame_idx_plus1)
557       Условие продолжения — (memory_management_control_operation != 0)
582 Если (CurrentPPS.entropy_coding_mode_flag && !IsI && !IsSI)
584   Вызывает Bitstream.Read(OutSlice.cabac_init_idc)
587 Вызывает Bitstream.Read(OutSlice.slice_qp_delta)
589 Если ( IsSP || IsSI )
591   Если (IsSP)
593     Вызывает Bitstream.Read(OutSlice.sp_for_switch_flag)
596   Вызывает Bitstream.Read(OutSlice.slice_qs_delta)
599 Если (CurrentPPS.deblocking_filter_control_present_flag)
601   Вызывает Bitstream.Read(OutSlice.disable_deblocking_filter_idc)
603   Если (OutSlice.disable_deblocking_filter_idc != 1)
605     Вызывает Bitstream.Read(OutSlice.slice_alpha_c0_offset_div2)
606     Вызывает Bitstream.Read(OutSlice.slice_beta_offset_div2)
610 Если (CurrentPPS.num_slice_groups_minus1 > 0 && CurrentPPS.slice_group_map_type >=3 && CurrentPPS.slice_group_map_type <= 5)
614   Объявляет — const uint32 NumBits = FMath::CeilLogTwo((CurrentPPS.pic_size_in_map_units_minus1 + 1) / ( CurrentPPS.slice_group_change_rate_minus1 + 2) );
615   Вызывает Bitstream.ReadBits(OutSlice.slice_group_change_cycle, NumBits)
618 Возвращает EAVResult::Success
```

<a id="sym-204563"></a>

## UE::AVCodecCore::H265::FindNALUs

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 14 · function

```
FAVResult UE::AVCodecCore::H265::FindNALUs(FVideoPacket const & InPacket,TArray<FNaluH265> & FoundNalus)
```

AST · строки 14–89

```
16 Объявляет — FBitstreamReader Reader(InPacket.DataPtr.Get(), InPacket.DataSize);
17 Если (Reader.NumBytesRemaining() < 3)
19   Возвращает FAVResult(EAVResult::Warning, TEXT("Bitstream not long enough to hold a NALU"), TEXT("H265"))
22 Объявляет — const TArrayView64<uint8> Data = InPacket.GetData();
25 Цикл — for (int64 i = 0; i < Data.Num() - 2;)
27   Если (Data[i + 2] > 1)
29     Обновляет i операцией += с 3
31   Иначе
31     Если (Data[i + 2] == 1)
33       Если (Data[i + 1] == 0 && Data[i] == 0)
36         Объявляет — FNaluH265 NalInfo = { (uint64)i, 0, 3, ENaluType::UNSPECIFIED, 0, 0, nullptr };
37         Если (NalInfo.Start > 0 && Data[NalInfo.Start - 1] == 0)
39           Операция — ++NalInfo.StartCodeSize
40           Операция — --NalInfo.Start
43         Объявляет — FBitstreamReader Bitstream(&Data[NalInfo.Start + NalInfo.StartCodeSize], 1);
44         Вызывает verifyf(Bitstream.ReadBits(1) == 0, TEXT("Forbidden Zero bit not Zero in NAL Header"))
46         Записывает в NalInfo.Type значение (ENaluType)Bitstream.ReadBits(6)
47         Записывает в NalInfo.NuhLayerId значение Bitstream.ReadBits(6)
48         Записывает в NalInfo.NuhTemporalIdPlus1 значение Bitstream.ReadBits(3)
50         Записывает в NalInfo.Data значение &Data[NalInfo.Start + NalInfo.StartCodeSize + 2]
53         Если (FoundNalus.Num() > 0)
55           Записывает в FoundNalus.Last().Size значение NalInfo.Start - (FoundNalus.Last().Start + FoundNalus.Last().StartCodeSize)
58         Вызывает FoundNalus.Add(NalInfo)
61       Обновляет i операцией += с 3
63     Иначе
65       Операция — ++i
69 Если (FoundNalus.Num() == 0)
71   Возвращает FAVResult(EAVResult::PendingInput, TEXT("no NALUs found in BitDataStream"), TEXT("BitstreamParserH265"))
75 Записывает в FoundNalus.Last().Size значение Data.Num() - (FoundNalus.Last().Start + FoundNalus.Last().StartCodeSize)
77 Ветка препроцессора — #if !IS_PROGRAM
79   Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("FAVExtension::TransformConfig found %d NALUs in bitdatastream"), FoundNalus.Num()))
81   Перебор — for (const FNaluH265& NalUInfo : FoundNalus)
83     Вызывает FAVResult::Log(EAVResult::Success, FString::Printf(TEXT("Found NALU at %llu size %llu with type %u"), NalUInfo.Start, NalUInfo.Size, (uint8)NalUInfo.Type))
88 Возвращает EAVResult::Success
```

<a id="sym-204564"></a>

## UE::AVCodecCore::H265::ParseVPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 91 · function

```
FAVResult UE::AVCodecCore::H265::ParseVPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> & OutMapVPS)
```

AST · строки 91–176

```
93 Объявляет — FNalu::U<4> vps_video_parameter_set_id;
94 Вызывает Bitstream.Read(vps_video_parameter_set_id)
97 Объявляет — VPS_t& OutVPS = OutMapVPS.FindOrAdd(vps_video_parameter_set_id);
99 Записывает в OutVPS.vps_video_parameter_set_id значение vps_video_parameter_set_id
101 Вызывает Bitstream.Read(OutVPS.vps_base_layer_internal_flag, // u(1) OutVPS.vps_base_layer_available_flag, // u(1) OutVPS.vps_max_layers_minus1, // u(6) OutVPS.vps_max_sub_layers_minus1, // u(3) OutVPS.vps_temporal_id_nesting_flag)
107 Объявляет — FNalu::U<16> vps_reserved_0xffff_16bits;
108 Вызывает Bitstream.Read(vps_reserved_0xffff_16bits)
110 Вызывает OutVPS.profile_tier_level.Parse(1, OutVPS.vps_max_sub_layers_minus1, Bitstream)
112 Вызывает Bitstream.Read(OutVPS.vps_sub_layer_ordering_info_present_flag)
114 Вызывает OutVPS.vps_max_dec_pic_buffering_minus1.SetNumUninitialized(OutVPS.vps_max_sub_layers_minus1 + 1)
115 Вызывает OutVPS.vps_max_num_reorder_pics.SetNumUninitialized(OutVPS.vps_max_sub_layers_minus1 + 1)
116 Вызывает OutVPS.vps_max_latency_increase_plus1.SetNumUninitialized(OutVPS.vps_max_sub_layers_minus1 + 1)
117 Цикл — for (uint8 i = (OutVPS.vps_sub_layer_ordering_info_present_flag ? 0u : (uint8)OutVPS.vps_max_sub_layers_minus1); i <= OutVPS.vps_max_sub_layers_minus1; i++)
119   Вызывает Bitstream.Read( OutVPS.vps_max_dec_pic_buffering_minus1[i], // ue(v) OutVPS.vps_max_num_reorder_pics[i], // ue(v) OutVPS.vps_max_latency_increase_plus1[i])
125 Вызывает Bitstream.Read( OutVPS.vps_max_layer_id, // u(6) OutVPS.vps_num_layer_sets_minus1)
129 Вызывает OutVPS.layer_id_included_flag.SetNumZeroed(OutVPS.vps_num_layer_sets_minus1 + 1)
130 Цикл — for (uint8 i = 1; i <= OutVPS.vps_num_layer_sets_minus1; i++)
132   Вызывает OutVPS.layer_id_included_flag[i].SetNumUninitialized(OutVPS.vps_max_layer_id + 1)
133   Цикл — for (uint8 j = 0; j <= OutVPS.vps_max_layer_id; j++)
135     Вызывает Bitstream.Read(OutVPS.layer_id_included_flag[i][j])
139 Вызывает Bitstream.Read(OutVPS.vps_timing_info_present_flag)
141 Если (OutVPS.vps_timing_info_present_flag)
143   Вызывает Bitstream.Read( OutVPS.vps_num_units_in_tick, // u(32) OutVPS.vps_time_scale, // u(32) OutVPS.vps_poc_proportional_to_timing_flag)
148   Если (OutVPS.vps_poc_proportional_to_timing_flag)
150     Вызывает Bitstream.Read(OutVPS.vps_num_ticks_poc_diff_one_minus1)
153   Вызывает Bitstream.Read(OutVPS.vps_num_hrd_parameters)
155   Вызывает OutVPS.hrd_layer_set_idx.SetNumZeroed(OutVPS.vps_num_hrd_parameters)
156   Вызывает OutVPS.cprms_present_flag.SetNumZeroed(OutVPS.vps_num_hrd_parameters)
157   Вызывает OutVPS.hrd_parameters.SetNumZeroed(OutVPS.vps_num_hrd_parameters)
158   Цикл — for (uint32 i = 0; i < OutVPS.vps_num_hrd_parameters; i++)
160     Вызывает Bitstream.Read(OutVPS.hrd_layer_set_idx[i])
161     Если (i > 0)
163       Вызывает Bitstream.Read(OutVPS.cprms_present_flag[i])
165     Вызывает OutVPS.hrd_parameters[i].Parse(OutVPS.cprms_present_flag[i], OutVPS.vps_max_sub_layers_minus1, Bitstream)
169 Вызывает Bitstream.Read(OutVPS.vps_extension_flag)
170 Если (OutVPS.vps_extension_flag)
175 Возвращает EAVResult::Success
```

<a id="sym-204565"></a>

## UE::AVCodecCore::H265::profile_tier_level_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 178 · function

```
void UE::AVCodecCore::H265::profile_tier_level_t::Parse(uint8 const & profilePresentFlag,uint8 maxNumSubLayersMinus1,FBitstreamReader & Bitstream)
```

AST · строки 178–355

```
180 Если (profilePresentFlag)
182   Вызывает Bitstream.Read(general_profile_space, // u(2) general_tier_flag, // u(1) general_profile_idc)
186   Вызывает general_profile_compatibility_flag.SetNumUninitialized(32)
187   Цикл — for(size_t j = 0; j < 32; j++)
189     Вызывает Bitstream.Read(general_profile_compatibility_flag[j])
192   Вызывает Bitstream.Read(general_progressive_source_flag, // u(1) general_interlaced_source_flag, // u(1) general_non_packed_constraint_flag, // u(1) general_frame_only_constraint_flag)
196   Если (general_profile_idc == EH265ProfileIDC::FormatRangeExtensions || general_profile_compatibility_flag[(uint8)(uint8)EH265ProfileIDC::FormatRangeExtensions] || general_profile_idc == EH265ProfileIDC::HighThroughput || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || general_profile_idc == EH265ProfileIDC::MultiViewMain || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::MultiViewMain] || general_profile_idc == EH265ProfileIDC::ScalableMain || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableMain] || general_profile_idc == EH265ProfileIDC::ThreeDimensionalMain || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ThreeDimensionalMain] || general_profile_idc == EH265ProfileIDC::ScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || general_profile_idc == EH265ProfileIDC::ScalableRangeExtensions || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableRangeExtensions] || general_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
205     Вызывает Bitstream.Read(general_max_12bit_constraint_flag, // u(1) general_max_10bit_constraint_flag, // u(1) general_max_8bit_constraint_flag, // u(1) general_max_422chroma_constraint_flag, // u(1) general_max_420chroma_constraint_flag, // u(1) general_max_monochrome_constraint_flag, // u(1) general_intra_constraint_flag, // u(1) general_one_picture_only_constraint_flag, // u(1) general_lower_bit_rate_constraint_flag)
215     Если (general_profile_idc == EH265ProfileIDC::HighThroughput || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || general_profile_idc == EH265ProfileIDC::ScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || general_profile_idc == EH265ProfileIDC::ScalableRangeExtensions || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableRangeExtensions] || general_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
220       Вызывает Bitstream.Read(general_max_14bit_constraint_flag)
221       Вызывает Bitstream.SkipBits(33)
223     Иначе
225       Вызывает Bitstream.SkipBits(34)
228   Иначе
228     Если (general_profile_idc == EH265ProfileIDC::Main10 || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main10])
230       Вызывает Bitstream.SkipBits(7)
231       Вызывает Bitstream.Read(general_one_picture_only_constraint_flag)
232       Вызывает Bitstream.SkipBits(35)
234     Иначе
236       Вызывает Bitstream.SkipBits(43)
239   Если (general_profile_idc == EH265ProfileIDC::Main || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main] || general_profile_idc == EH265ProfileIDC::Main10 || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main10] || general_profile_idc == EH265ProfileIDC::MainStillPicture || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::MainStillPicture] || general_profile_idc == EH265ProfileIDC::FormatRangeExtensions || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::FormatRangeExtensions] || general_profile_idc == EH265ProfileIDC::HighThroughput || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || general_profile_idc == EH265ProfileIDC::ScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || general_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || general_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
247     Вызывает Bitstream.Read(general_inbld_flag)
249   Иначе
251     Вызывает Bitstream.SkipBits(1)
255 Вызывает Bitstream.Read(general_level_idc)
257 Вызывает sub_layers.SetNumZeroed(maxNumSubLayersMinus1 + 1)
258 Цикл — for (uint8 i = 0; i < maxNumSubLayersMinus1; i++)
260   Вызывает Bitstream.Read(sub_layers[i].sub_layer_profile_present_flag, // u(1) sub_layers[i].sub_layer_level_present_flag)
264 Если (maxNumSubLayersMinus1 > 0)
266   Цикл — for (uint8 i = maxNumSubLayersMinus1; i < 8; i++)
268     Вызывает Bitstream.SkipBits(2)
272 Цикл — for (uint8 i = 0; i < maxNumSubLayersMinus1; i++)
274   Если (sub_layers[i].sub_layer_profile_present_flag)
276     Вызывает Bitstream.Read(sub_layers[i].sub_layer_profile_space, // u(2) sub_layers[i].sub_layer_tier_flag, // u(1) sub_layers[i].sub_layer_profile_idc)
280     Вызывает sub_layers[i].sub_layer_profile_compatibility_flag.SetNumUninitialized(32)
281     Цикл — for(uint8 j = 0; j < 32; j++)
283       Вызывает Bitstream.Read(sub_layers[i].sub_layer_profile_compatibility_flag[j])
286     Вызывает Bitstream.Read(sub_layers[i].sub_layer_progressive_source_flag, // u(1) sub_layers[i].sub_layer_interlaced_source_flag, // u(1) sub_layers[i].sub_layer_non_packed_constraint_flag, // u(1) sub_layers[i].sub_layer_frame_only_constraint_flag)
291     Если (sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::FormatRangeExtensions || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::FormatRangeExtensions] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughput || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::MultiViewMain || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::MultiViewMain] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScalableMain || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableMain] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ThreeDimensionalMain || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ThreeDimensionalMain] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScalableRangeExtensions || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableRangeExtensions] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
300       Вызывает Bitstream.Read(sub_layers[i].sub_layer_max_12bit_constraint_flag, // u(1) sub_layers[i].sub_layer_max_10bit_constraint_flag, // u(1) sub_layers[i].sub_layer_max_8bit_constraint_flag, // u(1) sub_layers[i].sub_layer_max_422chroma_constraint_flag, // u(1) sub_layers[i].sub_layer_max_420chroma_constraint_flag, // u(1) sub_layers[i].sub_layer_max_monochrome_constraint_flag, // u(1) sub_layers[i].sub_layer_intra_constraint_flag, // u(1) sub_layers[i].sub_layer_one_picture_only_constraint_flag, // u(1) sub_layers[i].sub_layer_lower_bit_rate_constraint_flag)
310       Если (sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughput || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScalableRangeExtensions || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScalableRangeExtensions] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
315         Вызывает Bitstream.Read(sub_layers[i].sub_layer_max_14bit_constraint_flag)
316         Вызывает Bitstream.SkipBits(33)
318       Иначе
320         Вызывает Bitstream.SkipBits(34)
323     Иначе
323       Если (sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::Main10 || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main10])
325         Вызывает Bitstream.SkipBits(7)
326         Вызывает Bitstream.Read(sub_layers[i].sub_layer_one_picture_only_constraint_flag)
327         Вызывает Bitstream.SkipBits(35)
329       Иначе
331         Вызывает Bitstream.SkipBits(43)
334     Если (sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::Main || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::Main10 || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::Main10] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::MainStillPicture || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::MainStillPicture] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::FormatRangeExtensions || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::FormatRangeExtensions] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughput || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughput] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::ScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::ScreenContentCoding] || sub_layers[i].sub_layer_profile_idc == EH265ProfileIDC::HighThroughputScreenContentCoding || sub_layers[i].sub_layer_profile_compatibility_flag[(uint8)EH265ProfileIDC::HighThroughputScreenContentCoding])
342       Вызывает Bitstream.Read(sub_layers[i].sub_layer_inbld_flag)
344     Иначе
346       Вызывает Bitstream.SkipBits(1)
350   Если (sub_layers[i].sub_layer_level_present_flag)
352     Вызывает Bitstream.Read(sub_layers[i].sub_layer_level_idc)
```

<a id="sym-204566"></a>

## UE::AVCodecCore::H265::hrd_parameters_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 357 · function

```
void UE::AVCodecCore::H265::hrd_parameters_t::Parse(uint8 const & commonInfPresentFlag,uint8 const & maxNumSubLayersMinus1,FBitstreamReader & Bitstream)
```

AST · строки 357–427

```
359 Если (commonInfPresentFlag)
361   Вызывает Bitstream.Read( nal_hrd_parameters_present_flag, vcl_hrd_parameters_present_flag)
365   Если (nal_hrd_parameters_present_flag || vcl_hrd_parameters_present_flag)
367     Вызывает Bitstream.Read(sub_pic_hrd_params_present_flag)
368     Если (sub_pic_hrd_params_present_flag)
370       Вызывает Bitstream.Read( tick_divisor_minus2, du_cpb_removal_delay_increment_length_minus1, sub_pic_cpb_params_in_pic_timing_sei_flag, dpb_output_delay_du_length_minus1)
377     Вызывает Bitstream.Read( bit_rate_scale, cpb_size_scale)
381     Если (sub_pic_hrd_params_present_flag)
383       Вызывает Bitstream.Read(cpb_size_du_scale)
386     Вызывает Bitstream.Read( initial_cpb_removal_delay_length_minus1, au_cpb_removal_delay_length_minus1, dpb_output_delay_length_minus1)
393 Вызывает sub_layers.SetNumZeroed(maxNumSubLayersMinus1 + 1)
395 Цикл — for (uint8 i = 0; i <= maxNumSubLayersMinus1; i++)
397   Вызывает Bitstream.Read(sub_layers[i].fixed_pic_rate_general_flag)
398   Если (!sub_layers[i].fixed_pic_rate_general_flag)
400     Вызывает Bitstream.Read(sub_layers[i].fixed_pic_rate_within_cvs_flag)
403   Если (sub_layers[i].fixed_pic_rate_within_cvs_flag)
405     Вызывает Bitstream.Read(sub_layers[i].elemental_duration_in_tc_minus1)
407   Иначе
409     Вызывает Bitstream.Read(sub_layers[i].low_delay_hrd_flag)
412   Если (!sub_layers[i].low_delay_hrd_flag)
414     Вызывает Bitstream.Read(sub_layers[i].cpb_cnt_minus1)
417   Если (nal_hrd_parameters_present_flag)
419     Вызывает sub_layers[i].Parse(sub_pic_hrd_params_present_flag, sub_layers[i].cpb_cnt_minus1 + 1, Bitstream)
422   Если (vcl_hrd_parameters_present_flag)
424     Вызывает sub_layers[i].Parse(sub_pic_hrd_params_present_flag, sub_layers[i].cpb_cnt_minus1 + 1, Bitstream)
```

<a id="sym-204567"></a>

## UE::AVCodecCore::H265::hrd_parameters_t::sub_layer_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 430 · function

```
void UE::AVCodecCore::H265::hrd_parameters_t::sub_layer_t::Parse(uint8 const & in_sub_pic_hrd_params_present_flag,uint8 const & CpbCnt,FBitstreamReader & Bitstream)
```

Границы Ctags · строки 430–447

```
432 Вызывает sub_layer_hrd_parameters.SetNumZeroed(CpbCnt)
434 Цикл — for (uint8 i = 0; i < CpbCnt; i++)
436   Вызывает Bitstream.Read( sub_layer_hrd_parameters[i].bit_rate_value_minus1, sub_layer_hrd_parameters[i].cpb_size_value_minus1)
439   Если (in_sub_pic_hrd_params_present_flag)
441     Вызывает Bitstream.Read( sub_layer_hrd_parameters[i].cpb_size_du_value_minus1, sub_layer_hrd_parameters[i].bit_rate_du_value_minus1)
445   Вызывает Bitstream.Read(sub_layer_hrd_parameters[i].cbr_flag)
```

<a id="sym-204568"></a>

## UE::AVCodecCore::H265::ParseSPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 449 · function

```
FAVResult UE::AVCodecCore::H265::ParseSPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> & OutMapSPS)
```

AST · строки 449–607

```
451 Объявляет — FNalu::U<4> sps_video_parameter_set_id;
452 Вызывает Bitstream.Read(sps_video_parameter_set_id)
454 Объявляет — FNalu::U<3> sps_max_sub_layers_minus1;
455 Вызывает Bitstream.Read(sps_max_sub_layers_minus1)
457 Объявляет — FNalu::U<1> sps_temporal_id_nesting_flag;
458 Вызывает Bitstream.Read(sps_temporal_id_nesting_flag)
460 Объявляет — profile_tier_level_t profile_tier_level;
461 Вызывает profile_tier_level.Parse(1, sps_max_sub_layers_minus1, Bitstream)
463 Объявляет — FNalu::UE sps_seq_parameter_set_id;
464 Вызывает Bitstream.Read(sps_seq_parameter_set_id)
466 Объявляет — SPS_t& OutSPS = OutMapSPS.FindOrAdd(sps_seq_parameter_set_id);
468 Записывает в OutSPS.sps_video_parameter_set_id значение sps_video_parameter_set_id
469 Записывает в OutSPS.sps_max_sub_layers_minus1 значение sps_max_sub_layers_minus1
470 Записывает в OutSPS.sps_temporal_id_nesting_flag значение sps_temporal_id_nesting_flag
471 Записывает в OutSPS.profile_tier_level значение profile_tier_level
472 Записывает в OutSPS.sps_seq_parameter_set_id значение sps_seq_parameter_set_id
474 Вызывает Bitstream.Read(OutSPS.chroma_format_idc)
475 Если (OutSPS.chroma_format_idc == 3)
477   Вызывает Bitstream.Read(OutSPS.separate_colour_plane_flag)
480 Вызывает Bitstream.Read(OutSPS.pic_width_in_luma_samples, // ue(v) OutSPS.pic_height_in_luma_samples, // ue(v) OutSPS.conformance_window_flag)
484 Если (OutSPS.conformance_window_flag)
486   Вызывает Bitstream.Read(OutSPS.conf_win.left_offset, // ue(v) OutSPS.conf_win.right_offset, // ue(v) OutSPS.conf_win.top_offset, // ue(v) OutSPS.conf_win.bottom_offset)
492 Вызывает Bitstream.Read(OutSPS.bit_depth_luma_minus8, // ue(v) OutSPS.bit_depth_chroma_minus8, // ue(v) OutSPS.log2_max_pic_order_cnt_lsb_minus4, // ue(v) OutSPS.sps_sub_layer_ordering_info_present_flag)
497 Вызывает OutSPS.sub_layer_ordering_infos.SetNumUninitialized(OutSPS.sps_max_sub_layers_minus1 + 1)
498 Цикл — for (uint8 i = (OutSPS.sps_sub_layer_ordering_info_present_flag ? 0u : (uint8)OutSPS.sps_max_sub_layers_minus1); i <= OutSPS.sps_max_sub_layers_minus1; i++)
500   Вызывает Bitstream.Read( OutSPS.sub_layer_ordering_infos[i].sps_max_dec_pic_buffering_minus1, // ue(v) OutSPS.sub_layer_ordering_infos[i].sps_max_num_reorder_pics, // ue(v) OutSPS.sub_layer_ordering_infos[i].sps_max_latency_increase_plus1)
506 Вызывает Bitstream.Read(OutSPS.log2_min_luma_coding_block_size_minus3, // ue(v) OutSPS.log2_diff_max_min_luma_coding_block_size, // ue(v) OutSPS.log2_min_luma_transform_block_size_minus2, // ue(v) OutSPS.log2_diff_max_min_luma_transform_block_size, // ue(v) OutSPS.max_transform_hierarchy_depth_inter, // ue(v) OutSPS.max_transform_hierarchy_depth_intra, // ue(v) OutSPS.scaling_list_enabled_flag)
514 Если (OutSPS.scaling_list_enabled_flag)
516   Вызывает Bitstream.Read(OutSPS.sps_scaling_list_data_present_flag)
517   Если (OutSPS.sps_scaling_list_data_present_flag)
519     Вызывает OutSPS.scaling_list_data.Parse(Bitstream)
523 Вызывает Bitstream.Read(OutSPS.amp_enabled_flag, // u(1) OutSPS.sample_adaptive_offset_enabled_flag, // u(1) OutSPS.pcm_enabled_flag)
527 Если (OutSPS.pcm_enabled_flag)
529   Вызывает Bitstream.Read(OutSPS.pcm_sample_bit_depth_luma_minus1, // u(4) OutSPS.pcm_sample_bit_depth_chroma_minus1, // u(4) OutSPS.log2_min_pcm_luma_coding_block_size_minus3, // ue(v) OutSPS.log2_diff_max_min_pcm_luma_coding_block_size, // ue(v) OutSPS.pcm_loop_filter_disabled_flag)
536 Вызывает Bitstream.Read(OutSPS.num_short_term_ref_pic_sets)
537 Вызывает OutSPS.short_term_ref_pic_sets.SetNumZeroed(OutSPS.num_short_term_ref_pic_sets + 1)
538 Цикл — for (uint8 i = 0; i < OutSPS.num_short_term_ref_pic_sets; i++)
540   Вызывает OutSPS.short_term_ref_pic_sets[i].Parse(i, OutSPS.short_term_ref_pic_sets, Bitstream)
541   Вызывает OutSPS.short_term_ref_pic_sets[i].CalculateValues(i, OutSPS.short_term_ref_pic_sets)
544 Вызывает Bitstream.Read(OutSPS.long_term_ref_pics_present_flag)
545 Если (OutSPS.long_term_ref_pics_present_flag)
547   Вызывает Bitstream.Read(OutSPS.num_long_term_ref_pics_sps)
548   Вызывает OutSPS.lt_ref_pic_poc_lsb_sps.SetNumZeroed(OutSPS.num_long_term_ref_pics_sps)
549   Вызывает OutSPS.used_by_curr_pic_lt_sps_flag.SetNumZeroed(OutSPS.num_long_term_ref_pics_sps)
550   Цикл — for (uint8 i = 0; i < OutSPS.num_long_term_ref_pics_sps; i++)
552     Вызывает Bitstream.ReadBits(OutSPS.lt_ref_pic_poc_lsb_sps[i], OutSPS.log2_max_pic_order_cnt_lsb_minus4 + 4)
553     Вызывает Bitstream.Read(OutSPS.used_by_curr_pic_lt_sps_flag[i])
557 Вызывает Bitstream.Read( OutSPS.sps_temporal_mvp_enabled_flag, // u(1) OutSPS.strong_intra_smoothing_enabled_flag, // u(1) OutSPS.vui_parameters_present_flag)
562 Если (OutSPS.vui_parameters_present_flag)
564   Вызывает OutSPS.vui_parameters.Parse(Bitstream, OutSPS.sps_max_sub_layers_minus1)
567 Вызывает Bitstream.Read(OutSPS.sps_extension_present_flag)
569 Если (OutSPS.sps_extension_present_flag)
571   Вызывает Bitstream.Read( OutSPS.sps_range_extension_flag, // u(1) OutSPS.sps_multilayer_extension_flag, // u(1) OutSPS.sps_3d_extension_flag, // u(1) OutSPS.sps_scc_extension_flag, // u(1) OutSPS.sps_extension_4bits)
579 Если (OutSPS.sps_range_extension_flag)
581   Вызывает OutSPS.sps_range_extension.Parse(Bitstream)
584 Если (OutSPS.sps_multilayer_extension_flag)
586   Вызывает OutSPS.sps_multilayer_extension.Parse(Bitstream)
589 Если (OutSPS.sps_3d_extension_flag)
591   Вызывает OutSPS.sps_3d_extension.Parse(Bitstream)
594 Если (OutSPS.sps_scc_extension_flag)
596   Вызывает OutSPS.sps_scc_extension.Parse(OutSPS.chroma_format_idc, OutSPS.bit_depth_chroma_minus8, Bitstream)
599 Если (OutSPS.sps_extension_4bits)
606 Возвращает EAVResult::Success
```

<a id="sym-204569"></a>

## UE::AVCodecCore::H265::scaling_list_data_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 609 · function

```
void UE::AVCodecCore::H265::scaling_list_data_t::Parse(FBitstreamReader & Bitstream)
```

AST · строки 609–655

```
611 Объявляет — SE scaling_list_delta_coef;
612 Цикл — for (uint8 sizeId = 0; sizeId < 4; sizeId++)
614   Цикл — for (uint8 matrixId = 0; matrixId < 6; matrixId += (sizeId == 3) ? 3 : 1)
616     Вызывает Bitstream.Read(scaling_list_pred_mode_flag[sizeId][matrixId])
617     Если (!scaling_list_pred_mode_flag[sizeId][matrixId])
619       Вызывает Bitstream.Read(scaling_list_pred_matrix_id_delta[sizeId][matrixId])
621     Иначе
623       Объявляет — int16 nextCoef = 8;
624       Объявляет — uint8 coefNum = FMath::Min<uint8>(64u, (1 << (4 + (sizeId << 1))));
626       Если (sizeId > 1)
628         Вызывает Bitstream.Read(scaling_list_dc_coef_minus8[sizeId - 2][matrixId])
629         Записывает в nextCoef значение scaling_list_dc_coef_minus8[sizeId - 2][matrixId] + 8
632       Если (sizeId == 0)
634         Вызывает FMemory::Memset(ScalingList0[matrixId], 0, sizeof(ScalingList0[0]))
635         Цикл — for (uint8 i = 0; i < coefNum; i++)
637           Вызывает Bitstream.Read(scaling_list_delta_coef)
638           Записывает в nextCoef значение (nextCoef + scaling_list_delta_coef + 256) % 256
639           Записывает в ScalingList0[matrixId][i] значение nextCoef
642       Иначе
644         Вызывает FMemory::Memset(ScalingList1to3[sizeId - 1], 0, sizeof(ScalingList1to3[0]))
645         Цикл — for (uint8 i = 0; i < coefNum; i++)
647           Вызывает Bitstream.Read(scaling_list_delta_coef)
648           Записывает в nextCoef значение (nextCoef + scaling_list_delta_coef + 256) % 256
649           Записывает в ScalingList1to3[sizeId - 1][matrixId][i] значение nextCoef
```

<a id="sym-204570"></a>

## UE::AVCodecCore::H265::short_term_ref_pic_set_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 657 · function

```
void UE::AVCodecCore::H265::short_term_ref_pic_set_t::Parse(uint8 const & stRpsIdx,TArray<short_term_ref_pic_set_t> const & short_term_ref_pic_sets,FBitstreamReader & Bitstream)
```

AST · строки 657–729

```
659 Если (stRpsIdx != 0)
661   Вызывает Bitstream.Read(inter_ref_pic_set_prediction_flag)
664 Если (inter_ref_pic_set_prediction_flag == 1)
666   Если (stRpsIdx == short_term_ref_pic_sets.Num())
668     Вызывает Bitstream.Read(delta_idx_minus1)
671   Вызывает Bitstream.Read( delta_rps_sign, // u(1) abs_delta_rps_minus1)
675   Объявляет — uint32 RefRpsIdx = stRpsIdx - (delta_idx_minus1 + 1);
676   Объявляет — uint8 RefNumDeltaPocs = short_term_ref_pic_sets[RefRpsIdx].NumDeltaPocs;
678   Записывает в used_by_curr_pic_flags значение new FNalu::U<1>[RefNumDeltaPocs]
679   Записывает в use_delta_flags значение new FNalu::U<1>[RefNumDeltaPocs]
683   Цикл — for (uint8 j = 0; j < RefNumDeltaPocs; j++)
685     Вызывает Bitstream.Read(used_by_curr_pic_flags[j])
686     Если (!used_by_curr_pic_flags[j])
688       Вызывает Bitstream.Read(use_delta_flags[j])
690     Иначе
692       Записывает в use_delta_flags[j] значение 1
696 Иначе
700   Операция — #pragma warning(push)
701   Операция — #pragma warning(disable : 6385)
702   Вызывает Bitstream.Read( num_negative_pics, // ue(v) num_positive_pics)
706   Записывает в delta_poc_s0_minus1s значение new FNalu::UE[num_negative_pics]
707   Записывает в used_by_curr_pic_s0_flags значение new FNalu::U<1>[num_negative_pics]
710   Цикл — for (uint8 i = 0; i < num_negative_pics; i++)
712     Вызывает Bitstream.Read( delta_poc_s0_minus1s[i], // ue(v) used_by_curr_pic_s0_flags[i])
717   Записывает в delta_poc_s1_minus1s значение new FNalu::UE[num_positive_pics]
718   Записывает в used_by_curr_pic_s1_flags значение new FNalu::U<1>[num_positive_pics]
721   Цикл — for (uint8 i = 0; i < num_positive_pics; i++)
723     Вызывает Bitstream.Read( delta_poc_s1_minus1s[i], // ue(v) used_by_curr_pic_s1_flags[i])
727   Операция — #pragma warning(pop)
```

<a id="sym-204571"></a>

## UE::AVCodecCore::H265::short_term_ref_pic_set_t::CalculateValues

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 731 · function

```
void UE::AVCodecCore::H265::short_term_ref_pic_set_t::CalculateValues(uint8 const & stRpsIdx,TArray<short_term_ref_pic_set_t> & st_ref_pic_set)
```

AST · строки 731–815

```
733 Если (inter_ref_pic_set_prediction_flag)
735   Объявляет — uint8 RefRpsIdx = stRpsIdx - (delta_idx_minus1 + 1);
736   Объявляет — int16 deltaRps = (1 - 2 * delta_rps_sign) * (abs_delta_rps_minus1 + 1);
737   Объявляет — int16 dPoc;
739   Объявляет — uint8 i = 0;
740   Цикл — for (int16 j = st_ref_pic_set[RefRpsIdx].NumPositivePics - 1; j >= 0; j--)
742     Записывает в dPoc значение st_ref_pic_set[RefRpsIdx].DeltaPocS1[j] + deltaRps
743     Если (dPoc < 0 && use_delta_flags[st_ref_pic_set[RefRpsIdx].NumNegativePics + j])
745       Записывает в DeltaPocS0[i] значение dPoc
746       Записывает в UsedByCurrPicS0[i++] значение used_by_curr_pic_flags[st_ref_pic_set[RefRpsIdx].NumNegativePics + j]
750   Если (deltaRps < 0 && use_delta_flags[st_ref_pic_set[RefRpsIdx].NumDeltaPocs])
752     Записывает в DeltaPocS0[i] значение deltaRps
753     Записывает в UsedByCurrPicS0[i++] значение used_by_curr_pic_flags[st_ref_pic_set[RefRpsIdx].NumDeltaPocs]
756   Цикл — for (int16 j = 0; j < st_ref_pic_set[RefRpsIdx].NumNegativePics; j++)
758     Записывает в dPoc значение st_ref_pic_set[RefRpsIdx].DeltaPocS0[j] + deltaRps
759     Если (dPoc < 0 && use_delta_flags[j])
761       Записывает в DeltaPocS0[i] значение dPoc
762       Записывает в UsedByCurrPicS0[i++] значение used_by_curr_pic_flags[j]
765   Записывает в NumNegativePics значение i
767   Записывает в i значение 0
768   Цикл — for (int16 j = st_ref_pic_set[RefRpsIdx].NumNegativePics - 1; j >= 0; j--)
770     Записывает в dPoc значение st_ref_pic_set[RefRpsIdx].DeltaPocS0[j] + deltaRps
771     Если (dPoc > 0 && use_delta_flags[j])
773       Записывает в DeltaPocS1[i] значение dPoc
774       Записывает в UsedByCurrPicS1[i++] значение used_by_curr_pic_flags[j]
778   Если (deltaRps > 0 && use_delta_flags[st_ref_pic_set[RefRpsIdx].NumDeltaPocs])
780     Записывает в DeltaPocS1[i] значение deltaRps
781     Записывает в UsedByCurrPicS1[i++] значение used_by_curr_pic_flags[st_ref_pic_set[RefRpsIdx].NumDeltaPocs]
784   Цикл — for (int16 j = 0; j < st_ref_pic_set[RefRpsIdx].NumPositivePics; j++)
786     Записывает в dPoc значение st_ref_pic_set[RefRpsIdx].DeltaPocS1[j] + deltaRps
787     Если (dPoc > 0 && use_delta_flags[st_ref_pic_set[RefRpsIdx].NumNegativePics + j])
789       Записывает в DeltaPocS1[i] значение dPoc
790       Записывает в UsedByCurrPicS1[i++] значение used_by_curr_pic_flags[st_ref_pic_set[RefRpsIdx].NumNegativePics + j]
793   Записывает в NumPositivePics значение i
795 Иначе
797   Записывает в NumNegativePics значение num_negative_pics
798   Цикл — for (uint8 i = 0; i < NumNegativePics; i++)
800     Записывает в UsedByCurrPicS0[i] значение used_by_curr_pic_s0_flags[i]
801     Записывает в DeltaPocS0[i] значение i == 0 ? 0 : DeltaPocS0[i-1]
802     Обновляет DeltaPocS0[i] операцией -= с ( delta_poc_s0_minus1s[i] + 1)
805   Записывает в NumPositivePics значение num_positive_pics
806   Цикл — for (uint8 i = 0; i < NumPositivePics; i++)
808     Записывает в UsedByCurrPicS0[i] значение used_by_curr_pic_s1_flags[i]
809     Записывает в DeltaPocS1[i] значение i == 0 ? 0 : DeltaPocS1[i-1]
810     Обновляет DeltaPocS1[i] операцией += с ( delta_poc_s1_minus1s[i] + 1)
813   Записывает в NumDeltaPocs значение NumNegativePics + NumPositivePics
```

<a id="sym-204572"></a>

## UE::AVCodecCore::H265::SPS_t::vui_parameters_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 817 · function

```
void UE::AVCodecCore::H265::SPS_t::vui_parameters_t::Parse(FBitstreamReader & Bitstream,uint8 const & in_sps_max_sub_layers_minus1)
```

Границы Ctags · строки 817–910

```
819 Вызывает Bitstream.Read(aspect_ratio_info_present_flag)
820 Если (aspect_ratio_info_present_flag)
822   Вызывает Bitstream.Read(aspect_ratio_idc)
823   Если (aspect_ratio_idc == 255)
825     Вызывает Bitstream.Read( sar_width, // u(16) sar_height)
831 Вызывает Bitstream.Read(overscan_info_present_flag)
832 Если (overscan_info_present_flag)
834   Вызывает Bitstream.Read(overscan_appropriate_flag)
837 Вызывает Bitstream.Read(video_signal_type_present_flag)
838 Если (video_signal_type_present_flag)
840   Вызывает Bitstream.Read( video_format, // u(3) video_full_range_flag, // u(1) colour_description_present_flag)
845   Если (colour_description_present_flag)
847     Вызывает Bitstream.Read( colour_primaries, // u(8) transfer_characteristics, // u(8) matrix_coeffs)
854 Вызывает Bitstream.Read(chroma_loc_info_present_flag)
855 Если (chroma_loc_info_present_flag)
857   Вызывает Bitstream.Read( chroma_sample_loc_type_top_field, // ue(v) chroma_sample_loc_type_bottom_field)
862 Вызывает Bitstream.Read( neutral_chroma_indication_flag, // u(1) field_seq_flag, // u(1) frame_field_info_present_flag, // u(1) default_display_window_flag)
868 Если (default_display_window_flag)
870   Вызывает Bitstream.Read( def_disp_win_left_offset, // ue(v) def_disp_win_right_offset, // ue(v) def_disp_win_top_offset, // ue(v) def_disp_win_bottom_offset)
877 Вызывает Bitstream.Read(vui_timing_info_present_flag)
878 Если (vui_timing_info_present_flag)
880   Вызывает Bitstream.Read( vui_num_units_in_tick, // u(32) vui_time_scale, // u(32) vui_poc_proportional_to_timing_flag)
885   Если (vui_poc_proportional_to_timing_flag)
887     Вызывает Bitstream.Read(vui_num_ticks_poc_diff_one_minus1)
890   Вызывает Bitstream.Read(vui_hrd_parameters_present_flag)
891   Если (vui_hrd_parameters_present_flag)
893     Вызывает hrd_parameters.Parse( 1, in_sps_max_sub_layers_minus1, Bitstream )
897 Вызывает Bitstream.Read(bitstream_restriction_flag)
898 Если (bitstream_restriction_flag)
900   Вызывает Bitstream.Read( tiles_fixed_structure_flag, // u(1) motion_vectors_over_pic_boundaries_flag, // u(1) restricted_ref_pic_lists_flag, // u(1) min_spatial_segmentation_idc, // ue(v) max_bytes_per_pic_denom, // ue(v) max_bits_per_min_cu_denom, // ue(v) log2_max_mv_length_horizontal, // ue(v) log2_max_mv_length_vertical)
```

<a id="sym-204573"></a>

## UE::AVCodecCore::H265::SPS_t::sps_range_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 912 · function

```
void UE::AVCodecCore::H265::SPS_t::sps_range_extension_t::Parse(FBitstreamReader & Bitstream)
```

Границы Ctags · строки 912–924

```
914 Вызывает Bitstream.Read( transform_skip_rotation_enabled_flag, // u(1) transform_skip_context_enabled_flag, // u(1) implicit_rdpcm_enabled_flag, // u(1) explicit_rdpcm_enabled_flag, // u(1) extended_precision_processing_flag, // u(1) intra_smoothing_disabled_flag, // u(1) high_precision_offsets_enabled_flag, // u(1) persistent_rice_adaptation_enabled_flag, // u(1) cabac_bypass_alignment_enabled_flag)
```

<a id="sym-204574"></a>

## UE::AVCodecCore::H265::SPS_t::sps_scc_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 926 · function

```
void UE::AVCodecCore::H265::SPS_t::sps_scc_extension_t::Parse(uint32 const & in_chroma_format_idc,uint32 const & in_bit_depth_chroma_minus8,FBitstreamReader & Bitstream)
```

Границы Ctags · строки 926–958

```
928 Вызывает Bitstream.Read( sps_curr_pic_ref_enabled_flag, // u(1) palette_mode_enabled_flag)
932 Если (palette_mode_enabled_flag)
934   Вызывает Bitstream.Read( palette_max_size, // ue(v) delta_palette_max_predictor_size, // ue(v) sps_palette_predictor_initializers_present_flag)
939   Если (sps_palette_predictor_initializers_present_flag)
941     Вызывает Bitstream.Read(sps_num_palette_predictor_initializers_minus1)
942     Объявляет — const uint8 numComps = (in_chroma_format_idc == 0) ? 1u : 3u;
943     Вызывает sps_palette_predictor_initializers.SetNumZeroed(numComps)
944     Цикл — for (uint8 comp = 0; comp < numComps; comp++)
946       Вызывает sps_palette_predictor_initializers[comp].SetNumUninitialized(sps_num_palette_predictor_initializers_minus1 + 1)
947       Цикл — for (uint8 i = 0; i <= sps_num_palette_predictor_initializers_minus1; i++)
949         Вызывает Bitstream.ReadBits(sps_palette_predictor_initializers[comp][i], in_bit_depth_chroma_minus8 + 8)
955 Вызывает Bitstream.Read( motion_vector_resolution_control_idc, // u(2) intra_boundary_filtering_disabled_flag)
```

<a id="sym-204575"></a>

## UE::AVCodecCore::H265::ParsePPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 960 · function

```
FAVResult UE::AVCodecCore::H265::ParsePPS(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> & OutMapPPS)
```

AST · строки 960–1075

```
962 Объявляет — FNalu::UE pps_pic_parameter_set_id;
963 Вызывает Bitstream.Read(pps_pic_parameter_set_id)
965 Объявляет — PPS_t& OutPPS = OutMapPPS.FindOrAdd(pps_pic_parameter_set_id);
966 Записывает в OutPPS.pps_pic_parameter_set_id значение pps_pic_parameter_set_id
968 Вызывает Bitstream.Read(OutPPS.pps_seq_parameter_set_id, // ue(v) OutPPS.dependent_slice_segments_enabled_flag, // u(1) OutPPS.output_flag_present_flag, // u(1) OutPPS.num_extra_slice_header_bits, // u(3) OutPPS.sign_data_hiding_enabled_flag, // u(1) OutPPS.cabac_init_present_flag, // u(1) OutPPS.num_ref_idx_l0_default_active_minus1, // ue(v) OutPPS.num_ref_idx_l1_default_active_minus1, // ue(v) OutPPS.init_qp_minus26, // se(v) OutPPS.constrained_intra_pred_flag, // u(1) OutPPS.transform_skip_enabled_flag, // u(1) OutPPS.cu_qp_delta_enabled_flag)
981 Если (OutPPS.cu_qp_delta_enabled_flag)
983   Вызывает Bitstream.Read(OutPPS.diff_cu_qp_delta_depth)
986 Вызывает Bitstream.Read(OutPPS.pps_cb_qp_offset)
987 Вызывает Bitstream.Read(OutPPS.pps_cr_qp_offset)
988 Вызывает Bitstream.Read(OutPPS.pps_slice_chroma_qp_offsets_present_flag)
989 Вызывает Bitstream.Read(OutPPS.weighted_pred_flag)
990 Вызывает Bitstream.Read(OutPPS.weighted_bipred_flag)
991 Вызывает Bitstream.Read(OutPPS.transquant_bypass_enabled_flag)
992 Вызывает Bitstream.Read(OutPPS.tiles_enabled_flag)
993 Вызывает Bitstream.Read(OutPPS.entropy_coding_sync_enabled_flag)
995 Если (OutPPS.tiles_enabled_flag)
997   Вызывает Bitstream.Read(OutPPS.num_tile_columns_minus1, // ue(v) OutPPS.num_tile_rows_minus1, // ue(v) OutPPS.uniform_spacing_flag)
1001   Если (!OutPPS.uniform_spacing_flag)
1003     Вызывает OutPPS.column_width_minus1.SetNumUninitialized(OutPPS.num_tile_columns_minus1 + 1)
1004     Цикл — for(size_t i = 0; i < OutPPS.num_tile_columns_minus1; i++)
1006       Вызывает Bitstream.Read(OutPPS.column_width_minus1[i])
1009     Вызывает OutPPS.row_height_minus1.SetNumUninitialized(OutPPS.num_tile_rows_minus1 + 1)
1010     Цикл — for(size_t i = 0; i < OutPPS.num_tile_rows_minus1; i++)
1012       Вызывает Bitstream.Read(OutPPS.row_height_minus1[i])
1015     Вызывает Bitstream.Read(OutPPS.loop_filter_across_tiles_enabled_flag)
1019 Вызывает Bitstream.Read(OutPPS.pps_loop_filter_across_slices_enabled_flag, // u(1) OutPPS.deblocking_filter_control_present_flag)
1022 Если (OutPPS.deblocking_filter_control_present_flag)
1024   Вызывает Bitstream.Read(OutPPS.deblocking_filter_override_enabled_flag, // u(1) OutPPS.pps_deblocking_filter_disabled_flag)
1027   Если (!OutPPS.pps_deblocking_filter_disabled_flag)
1029     Вызывает Bitstream.Read(OutPPS.pps_beta_offset_div2, // se(v) OutPPS.pps_tc_offset_div2)
1034 Вызывает Bitstream.Read(OutPPS.pps_scaling_list_data_present_flag)
1035 Если (OutPPS.pps_scaling_list_data_present_flag)
1037   Вызывает OutPPS.scaling_list_data.Parse(Bitstream)
1040 Вызывает Bitstream.Read(OutPPS.lists_modification_present_flag, // u(1) OutPPS.log2_parallel_merge_level_minus2, // ue(v) OutPPS.slice_segment_header_extension_present_flag, // u(1) OutPPS.pps_extension_present_flag)
1045 Если (OutPPS.pps_extension_present_flag)
1047   Вызывает Bitstream.Read(OutPPS.pps_range_extension_flag, // u(1) OutPPS.pps_multilayer_extension_flag, // u(1) OutPPS.pps_3d_extension_flag, // u(1) OutPPS.pps_scc_extension_flag, // u(1) OutPPS.pps_extension_4bits)
1054 Если (OutPPS.pps_range_extension_flag)
1056   Вызывает OutPPS.pps_range_extension.Parse(OutPPS.transform_skip_enabled_flag, Bitstream)
1059 Если (OutPPS.pps_multilayer_extension_flag)
1061   Вызывает OutPPS.pps_multilayer_extension.Parse(Bitstream)
1064 Если (OutPPS.pps_3d_extension_flag)
1066   Вызывает OutPPS.pps_3d_extension.Parse(Bitstream)
1069 Если (OutPPS.pps_scc_extension_flag)
1071   Вызывает OutPPS.pps_scc_extension.Parse(Bitstream)
1074 Возвращает EAVResult::Success
```

<a id="sym-204576"></a>

## UE::AVCodecCore::H265::PPS_t::pps_range_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1077 · function

```
void UE::AVCodecCore::H265::PPS_t::pps_range_extension_t::Parse(uint8 const & in_transform_skip_enabled_flag,FBitstreamReader & Bitstream)
```

Границы Ctags · строки 1077–1107

```
1079 Если (in_transform_skip_enabled_flag)
1081   Вызывает Bitstream.Read(log2_max_transform_skip_block_size_minus2)
1084 Вызывает Bitstream.Read( cross_component_prediction_enabled_flag, chroma_qp_offset_list_enabled_flag)
1088 Если (chroma_qp_offset_list_enabled_flag)
1090   Вызывает Bitstream.Read( diff_cu_chroma_qp_offset_depth, chroma_qp_offset_list_len_minus1)
1094   Вызывает cb_qp_offset_list.SetNumUninitialized(chroma_qp_offset_list_len_minus1 + 1)
1095   Вызывает cr_qp_offset_list.SetNumUninitialized(chroma_qp_offset_list_len_minus1 + 1)
1096   Цикл — for (uint8 i = 0; i <= chroma_qp_offset_list_len_minus1; i++)
1098     Вызывает Bitstream.Read( cb_qp_offset_list[i], cr_qp_offset_list[i])
1104 Вызывает Bitstream.Read( log2_sao_offset_scale_luma, log2_sao_offset_scale_chroma)
```

<a id="sym-204577"></a>

## UE::AVCodecCore::H265::PPS_t::pps_scc_extension_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1109 · function

```
void UE::AVCodecCore::H265::PPS_t::pps_scc_extension_t::Parse(FBitstreamReader & Bitstream)
```

Границы Ctags · строки 1109–1151

```
1111 Вызывает Bitstream.Read( pps_curr_pic_ref_enabled_flag, residual_adaptive_colour_transform_enabled_flag)
1115 Если (residual_adaptive_colour_transform_enabled_flag)
1117   Вызывает Bitstream.Read( pps_slice_act_qp_offsets_present_flag, pps_act_y_qp_offset_plus5, pps_act_cb_qp_offset_plus5, pps_act_cr_qp_offset_plus3)
1124 Вызывает Bitstream.Read(pps_palette_predictor_initializers_present_flag)
1125 Если (pps_palette_predictor_initializers_present_flag)
1127   Вызывает Bitstream.Read(pps_num_palette_predictor_initializers)
1128   Если (pps_num_palette_predictor_initializers > 0)
1130     Вызывает Bitstream.Read( monochrome_palette_flag, luma_bit_depth_entry_minus8)
1134     Если (!monochrome_palette_flag)
1136       Вызывает Bitstream.Read(chroma_bit_depth_entry_minus8)
1139     Объявляет — uint8 numComps = monochrome_palette_flag ? 1 : 3;
1140     Вызывает pps_palette_predictor_initializer.SetNumZeroed(numComps)
1141     Цикл — for (uint8 comp = 0; comp < numComps; comp++)
1143       Вызывает pps_palette_predictor_initializer[comp].SetNumZeroed(pps_num_palette_predictor_initializers)
1144       Цикл — for (uint8 i = 0; i < pps_num_palette_predictor_initializers; i++)
1146         Вызывает Bitstream.ReadBits(pps_palette_predictor_initializer[comp][i], (i >= 1) ? chroma_bit_depth_entry_minus8 + 8 : luma_bit_depth_entry_minus8 + 8)
```

<a id="sym-204578"></a>

## UE::AVCodecCore::H265::ParseSliceHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1153 · function

```
FAVResult UE::AVCodecCore::H265::ParseSliceHeader(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,TMap<uint32,VPS_t> const & InMapVPS,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> const & InMapPPS,Slice_t & OutSlice)
```

AST · строки 1153–1500

```
1155 Вызывает Bitstream.Read(OutSlice.first_slice_segment_in_pic_flag)
1157 Если (InNaluInfo.Type >= ENaluType::BLA_W_LP && InNaluInfo.Type <= ENaluType::RSV_IRAP_VCL23)
1159   Вызывает Bitstream.Read(OutSlice.no_output_of_prior_pics_flag)
1162 Вызывает Bitstream.Read(OutSlice.slice_pic_parameter_set_id)
1164 Объявляет — const PPS_t* PPS = InMapPPS.Find(OutSlice.slice_pic_parameter_set_id);
1165 Если (PPS == nullptr)
1167   Возвращает FAVResult(EAVResult::Error, TEXT("Missing PPS (%d)"), TEXT("VT"), OutSlice.slice_pic_parameter_set_id)
1170 Объявляет — const SPS_t* SPS = InMapSPS.Find(PPS->pps_seq_parameter_set_id);
1171 Если (SPS == nullptr)
1173   Возвращает FAVResult(EAVResult::Error, TEXT("Missing SPS (%d)"), TEXT("VT"), PPS->pps_seq_parameter_set_id)
1176 Объявляет — const VPS_t* VPS = InMapVPS.Find(SPS->sps_video_parameter_set_id);
1177 Если (VPS == nullptr)
1179   Возвращает FAVResult(EAVResult::Error, TEXT("Missing VPS (%d)"), TEXT("VT"), SPS->sps_video_parameter_set_id)
1182 Объявляет — const PPS_t& CurrentPPS = InMapPPS[OutSlice.slice_pic_parameter_set_id];
1183 Объявляет — const SPS_t& CurrentSPS = InMapSPS[CurrentPPS.pps_seq_parameter_set_id];
1184 Объявляет — const VPS_t& CurrentVPS = InMapVPS[CurrentSPS.sps_video_parameter_set_id];
1187 Записывает в OutSlice.use_integer_mv_flag значение CurrentSPS.sps_scc_extension.motion_vector_resolution_control_idc
1188 Записывает в OutSlice.slice_deblocking_filter_disabled_flag значение CurrentPPS.pps_deblocking_filter_disabled_flag
1189 Записывает в OutSlice.slice_loop_filter_across_slices_enabled_flag значение CurrentPPS.pps_deblocking_filter_disabled_flag
1190 Записывает в OutSlice.num_long_term_pics значение 0
1192 Если (!OutSlice.first_slice_segment_in_pic_flag)
1194   Если (CurrentPPS.dependent_slice_segments_enabled_flag)
1196     Вызывает Bitstream.Read(OutSlice.dependent_slice_segment_flag)
1199   Объявляет — const uint32 MinCbLog2SizeY = CurrentSPS.log2_min_luma_coding_block_size_minus3 + 3;
1200   Объявляет — const uint32 CtbLog2SizeY = MinCbLog2SizeY + CurrentSPS.log2_diff_max_min_luma_coding_block_size;
1201   Объявляет — const uint32 CtbSizeY = 1u << CtbLog2SizeY;
1202   Объявляет — const uint32 PicWidthInCtbsY = FMath::DivideAndRoundUp<uint32>(CurrentSPS.pic_width_in_luma_samples, CtbSizeY);
1203   Объявляет — const uint32 PicHeightInCtbsY = FMath::DivideAndRoundUp<uint32>(CurrentSPS.pic_height_in_luma_samples, CtbSizeY);
1204   Объявляет — const uint32 PicSizeInCtbsY = PicWidthInCtbsY * PicHeightInCtbsY;
1206   Вызывает Bitstream.ReadBits(OutSlice.slice_segment_address, FMath::CeilLogTwo(PicSizeInCtbsY))
1209 Объявляет — uint32 CuQpDeltaVal = 0;
1210 Если (!OutSlice.dependent_slice_segment_flag)
1212   Вызывает Bitstream.SkipBits(CurrentPPS.num_extra_slice_header_bits)
1213   Вызывает Bitstream.Read(OutSlice.slice_type)
1215   Если (CurrentPPS.output_flag_present_flag)
1217     Вызывает Bitstream.Read(OutSlice.pic_output_flag)
1220   Если (CurrentSPS.separate_colour_plane_flag == 1)
1222     Вызывает Bitstream.Read(OutSlice.colour_plane_id)
1225   Если (InNaluInfo.Type != ENaluType::IDR_W_RADL && InNaluInfo.Type != ENaluType::IDR_N_LP)
1227     Вызывает Bitstream.ReadBits(OutSlice.slice_pic_order_cnt_lsb, CurrentSPS.log2_max_pic_order_cnt_lsb_minus4 + 4)
1228     Вызывает Bitstream.Read(OutSlice.short_term_ref_pic_set_sps_flag)
1230     Если (!OutSlice.short_term_ref_pic_set_sps_flag)
1232       Вызывает CurrentSPS.short_term_ref_pic_sets[CurrentSPS.num_short_term_ref_pic_sets].Parse(CurrentSPS.num_short_term_ref_pic_sets, CurrentSPS.short_term_ref_pic_sets, Bitstream)
1233       Вызывает CurrentSPS.short_term_ref_pic_sets[CurrentSPS.num_short_term_ref_pic_sets].CalculateValues(CurrentSPS.num_short_term_ref_pic_sets, CurrentSPS.short_term_ref_pic_sets)
1235     Иначе
1235       Если (CurrentSPS.num_short_term_ref_pic_sets > 1)
1237         Вызывает Bitstream.ReadBits(OutSlice.short_term_ref_pic_set_idx, FMath::CeilLogTwo(CurrentSPS.num_short_term_ref_pic_sets))
1240     Если (CurrentSPS.long_term_ref_pics_present_flag)
1242       Если (CurrentSPS.num_long_term_ref_pics_sps > 0)
1244         Вызывает Bitstream.Read(OutSlice.num_long_term_sps)
1247       Вызывает Bitstream.Read(OutSlice.num_long_term_pics)
1249       Записывает в OutSlice.lt_idx_sps значение new FNalu::U<>[OutSlice.num_long_term_sps]
1250       Цикл — for(uint16 i = 0; i < OutSlice.num_long_term_sps; i++)
1252         Записывает в OutSlice.lt_idx_sps[i] значение 0
1255       Записывает в OutSlice.poc_lsb_lt значение new FNalu::U<>[OutSlice.num_long_term_sps + OutSlice.num_long_term_pics]
1256       Записывает в OutSlice.used_by_curr_pic_lt_flag значение new FNalu::U<1>[OutSlice.num_long_term_sps + OutSlice.num_long_term_pics]
1257       Записывает в OutSlice.delta_poc_msb_present_flag значение new FNalu::U<1>[OutSlice.num_long_term_sps + OutSlice.num_long_term_pics]
1258       Записывает в OutSlice.delta_poc_msb_cycle_lt значение new FNalu::UE[OutSlice.num_long_term_sps + OutSlice.num_long_term_pics]
1259       Цикл — for(uint16 i = 0; i < (OutSlice.num_long_term_sps + OutSlice.num_long_term_pics); i++)
1261         Записывает в OutSlice.delta_poc_msb_cycle_lt[i] значение 0
1269       Цикл — for (uint16 i = 0; i < OutSlice.num_long_term_sps + OutSlice.num_long_term_pics; i++)
1271         Если (i < OutSlice.num_long_term_sps)
1273           Если (OutSlice.num_long_term_sps > 1)
1275             Вызывает Bitstream.ReadBits(OutSlice.lt_idx_sps[i], FMath::CeilLogTwo(CurrentSPS.num_long_term_ref_pics_sps))
1278         Иначе
1280           Вызывает Bitstream.ReadBits(OutSlice.poc_lsb_lt[i], CurrentSPS.log2_max_pic_order_cnt_lsb_minus4 + 4)
1281           Вызывает Bitstream.Read(OutSlice.used_by_curr_pic_lt_flag[i])
1284         Вызывает Bitstream.Read(OutSlice.delta_poc_msb_present_flag[i])
1285         Если (OutSlice.delta_poc_msb_present_flag[i])
1287           Вызывает Bitstream.Read(OutSlice.delta_poc_msb_cycle_lt[i])
1292     Если (CurrentSPS.sps_temporal_mvp_enabled_flag)
1294       Вызывает Bitstream.Read(OutSlice.slice_temporal_mvp_enabled_flag)
1298   Если (CurrentSPS.sample_adaptive_offset_enabled_flag)
1300     Вызывает Bitstream.Read(OutSlice.slice_sao_luma_flag)
1301     Если (CurrentSPS.ChromaArrayType != 0)
1303       Вызывает Bitstream.Read(OutSlice.slice_sao_chroma_flag)
1307   Если (OutSlice.slice_type == EH265SliceType::P || OutSlice.slice_type == EH265SliceType::B)
1310     Записывает в OutSlice.num_ref_idx_l0_active_minus1 значение CurrentPPS.num_ref_idx_l0_default_active_minus1
1311     Записывает в OutSlice.num_ref_idx_l1_active_minus1 значение CurrentPPS.num_ref_idx_l1_default_active_minus1
1312     Вызывает Bitstream.Read(OutSlice.num_ref_idx_active_override_flag)
1313     Если (OutSlice.num_ref_idx_active_override_flag)
1315       Вызывает Bitstream.Read(OutSlice.num_ref_idx_l0_active_minus1)
1316       Если (OutSlice.slice_type == EH265SliceType::B)
1318         Вызывает Bitstream.Read(OutSlice.num_ref_idx_l1_active_minus1)
1323     Записывает в OutSlice.CurrRpsIdx значение CurrentSPS.num_short_term_ref_pic_sets
1325     Если (OutSlice.short_term_ref_pic_set_sps_flag)
1327       Записывает в OutSlice.CurrRpsIdx значение OutSlice.short_term_ref_pic_set_idx
1331     Объявляет — uint32 NumPicTotalCurr = 0;
1333     Цикл — for (uint32 i = 0; i < CurrentSPS.short_term_ref_pic_sets[OutSlice.CurrRpsIdx].NumNegativePics; i++)
1335       Если (CurrentSPS.short_term_ref_pic_sets[OutSlice.CurrRpsIdx].UsedByCurrPicS0[i])
1337         Операция — NumPicTotalCurr++
1341     Цикл — for (uint32 i = 0; i < CurrentSPS.short_term_ref_pic_sets[OutSlice.CurrRpsIdx].NumPositivePics; i++)
1343       Если (CurrentSPS.short_term_ref_pic_sets[OutSlice.CurrRpsIdx].UsedByCurrPicS1[i])
1345         Операция — NumPicTotalCurr++
1349     Объявляет — TArray<uint32> UsedByCurrPicLt;
1350     Вызывает UsedByCurrPicLt.SetNumZeroed(OutSlice.num_long_term_sps + OutSlice.num_long_term_pics)
1351     Цикл — for (uint32 i = 0; i < OutSlice.num_long_term_sps + OutSlice.num_long_term_pics; i++)
1353       Если (i < OutSlice.num_long_term_sps)
1355         Записывает в UsedByCurrPicLt[i] значение CurrentSPS.used_by_curr_pic_lt_sps_flag[OutSlice.lt_idx_sps[i]]
1357       Иначе
1359         Записывает в UsedByCurrPicLt[i] значение OutSlice.used_by_curr_pic_lt_flag[i]
1362       Если (UsedByCurrPicLt[i])
1364         Операция — NumPicTotalCurr++
1368     Если (CurrentPPS.pps_scc_extension.pps_curr_pic_ref_enabled_flag)
1370       Операция — NumPicTotalCurr++
1374     Объявляет — uint32 MaxPicOrderCntLsb = 1u << (CurrentSPS.log2_max_pic_order_cnt_lsb_minus4 + 4);
1375     Объявляет — uint8 PicOrderCntMsb;
1376     Если ((OutSlice.slice_pic_order_cnt_lsb < CurrentVPS.prevPicOrderCntLsb) && ((CurrentVPS.prevPicOrderCntLsb - OutSlice.slice_pic_order_cnt_lsb) >= (MaxPicOrderCntLsb / 2)))
1378       Записывает в PicOrderCntMsb значение CurrentVPS.prevPicOrderCntMsb + MaxPicOrderCntLsb
1380     Иначе
1380       Если ((OutSlice.slice_pic_order_cnt_lsb > CurrentVPS.prevPicOrderCntLsb) && ((OutSlice.slice_pic_order_cnt_lsb - CurrentVPS.prevPicOrderCntLsb) > (MaxPicOrderCntLsb / 2)))
1382         Записывает в PicOrderCntMsb значение CurrentVPS.prevPicOrderCntMsb - MaxPicOrderCntLsb
1384       Иначе
1386         Записывает в PicOrderCntMsb значение CurrentVPS.prevPicOrderCntMsb
1389     Записывает в OutSlice.CurrPicOrderCntVal значение PicOrderCntMsb + OutSlice.slice_pic_order_cnt_lsb
1391     Если (CurrentPPS.lists_modification_present_flag && NumPicTotalCurr > 1)
1393       Вызывает OutSlice.ref_pic_list_modification.Parse(OutSlice.num_ref_idx_l0_active_minus1, OutSlice.num_ref_idx_l1_active_minus1, NumPicTotalCurr, OutSlice.slice_type, Bitstream)
1396     Если (OutSlice.slice_type == EH265SliceType::B)
1398       Вызывает Bitstream.Read(OutSlice.mvd_l1_zero_flag)
1401     Если (CurrentPPS.cabac_init_present_flag)
1403       Вызывает Bitstream.Read(OutSlice.cabac_init_flag)
1406     Если (OutSlice.slice_temporal_mvp_enabled_flag)
1408       Если (OutSlice.slice_type == EH265SliceType::B)
1410         Вызывает Bitstream.Read(OutSlice.collocated_from_l0_flag)
1413       Если ((OutSlice.collocated_from_l0_flag && OutSlice.num_ref_idx_l0_active_minus1 > 0) || (!OutSlice.collocated_from_l0_flag && OutSlice.num_ref_idx_l1_active_minus1 > 0))
1415         Вызывает Bitstream.Read(OutSlice.collocated_ref_idx)
1419     Если ((CurrentPPS.weighted_pred_flag && OutSlice.slice_type == EH265SliceType::P) || (CurrentPPS.weighted_bipred_flag && OutSlice.slice_type == EH265SliceType::B))
1421       Вызывает OutSlice.pred_weight_table.Parse(CurrentSPS.ChromaArrayType, InNaluInfo, OutSlice, Bitstream)
1424     Вызывает Bitstream.Read(OutSlice.five_minus_max_num_merge_cand)
1426     Если (CurrentSPS.sps_scc_extension.motion_vector_resolution_control_idc == 2)
1428       Вызывает Bitstream.Read(OutSlice.use_integer_mv_flag)
1432   Вызывает Bitstream.Read(OutSlice.slice_qp_delta)
1494 Если (CurrentPPS.slice_segment_header_extension_present_flag)
1499 Возвращает EAVResult::Success
```

<a id="sym-204579"></a>

## UE::AVCodecCore::H265::Slice_t::ref_pic_list_modification_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1502 · function

```
void UE::AVCodecCore::H265::Slice_t::ref_pic_list_modification_t::Parse(uint8 const & in_num_ref_idx_l0_active_minus1,uint8 const & in_num_ref_idx_l1_active_minus1,uint32 const & InNumPicTotalCurr,EH265SliceType const & SliceType,FBitstreamReader & Bitstream)
```

Границы Ctags · строки 1502–1536

```
1504 Вызывает Bitstream.Read(ref_pic_list_modification_flag_l0)
1505 Записывает в list_entry_l0 значение new U<>[in_num_ref_idx_l0_active_minus1]
1506 Цикл — for(uint8 i = 0; i < in_num_ref_idx_l0_active_minus1; i++)
1508   Записывает в list_entry_l0[i] значение 0
1511 Если (ref_pic_list_modification_flag_l0)
1513   Цикл — for(uint8 i = 0; i < in_num_ref_idx_l0_active_minus1; i++)
1515     Вызывает Bitstream.ReadBits(list_entry_l0[i], FMath::CeilLogTwo(InNumPicTotalCurr))
1519 Если (SliceType == EH265SliceType::B)
1521   Вызывает Bitstream.Read(ref_pic_list_modification_flag_l1)
1522   Записывает в list_entry_l1 значение new U<>[in_num_ref_idx_l1_active_minus1]
1523   Цикл — for(uint8 i = 0; i < in_num_ref_idx_l0_active_minus1; i++)
1525     Записывает в list_entry_l1[i] значение 0
1528   Если (ref_pic_list_modification_flag_l1)
1530     Цикл — for(uint8 i = 0; i < in_num_ref_idx_l1_active_minus1; i++)
1532       Вызывает Bitstream.ReadBits(list_entry_l1[i], FMath::CeilLogTwo(InNumPicTotalCurr))
```

<a id="sym-204580"></a>

## UE::AVCodecCore::H265::Slice_t::pred_weight_table_t::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1538 · function

```
void UE::AVCodecCore::H265::Slice_t::pred_weight_table_t::Parse(const uint8 & ChromaArrayType,FNaluH265 const & InNaluInfo,Slice_t const & CurrentSlice,FBitstreamReader & Bitstream)
```

Границы Ctags · строки 1538–1624

```
1539 Пустое тело функции.
```

<a id="sym-204581"></a>

## UE::AVCodecCore::H265::ParseSEI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsH265.cpp, строка 1626 · function

```
FAVResult UE::AVCodecCore::H265::ParseSEI(FBitstreamReader & Bitstream,FNaluH265 const & InNaluInfo,SEI_t & OutSEI)
```

AST · строки 1626–1629

```
1628 Возвращает FAVResult(EAVResult::Success, TEXT("SEI Unimplemented"))
```

<a id="sym-204582"></a>

## UE::AVCodecCore::VP9::ParseHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsVP9.cpp, строка 9 · function

```
FAVResult UE::AVCodecCore::VP9::ParseHeader(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

AST · строки 9–101

```
11 Вызывает Bitstream.Read(OutHeader.frame_marker)
12 Если (OutHeader.frame_marker != 2)
14   Возвращает FAVResult(EAVResult::Error, TEXT("frame_marker != 2"), TEXT("VP9"))
17 Вызывает Bitstream.Read(OutHeader.profile_low_bit, // u(1) OutHeader.profile_high_bit)
19 Записывает в OutHeader.Profile значение static_cast<EProfile>((OutHeader.profile_high_bit << 1) + OutHeader.profile_low_bit)
21 Если (OutHeader.Profile == EProfile::Profile3)
23   Если (Bitstream.ReadBits(1) != 0)
26     Возвращает FAVResult(EAVResult::Error, TEXT("Reserved zero bit was not zero!"), TEXT("VP9"))
30 Вызывает Bitstream.Read(OutHeader.show_existing_frame)
31 Если (OutHeader.show_existing_frame == 1)
33   Вызывает Bitstream.Read(OutHeader.frame_to_show_map_idx)
34   Возвращает EAVResult::Success
37 Вызывает Bitstream.Read(OutHeader.frame_type, // u(1) OutHeader.show_frame, // u(1) OutHeader.error_resilient_mode)
41 Если (OutHeader.frame_type == 0)
45   Если (ParseFrameSyncCode(Bitstream, OutHeader) != EAVResult::Success)
47     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse frame sync code"), TEXT("VP9"))
51   Если (ParseColorConfig(Bitstream, OutHeader) != EAVResult::Success)
53     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse color config"), TEXT("VP9"))
57   Если (ParseFrameSize(Bitstream, OutHeader) != EAVResult::Success)
59     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse frame size"), TEXT("VP9"))
62 Иначе
65   Если (OutHeader.show_frame == 0)
67     Вызывает Bitstream.Read(OutHeader.intra_only)
70   Если (OutHeader.error_resilient_mode == 0)
72     Вызывает Bitstream.Read(OutHeader.reset_frame_context)
75   Если (OutHeader.intra_only == 1)
77     Если (ParseFrameSyncCode(Bitstream, OutHeader) != EAVResult::Success)
79       Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse frame sync code"), TEXT("VP9"))
82     Если (((OutHeader.profile_high_bit << 1) + OutHeader.profile_low_bit) > 0)
85       Если (ParseColorConfig(Bitstream, OutHeader) != EAVResult::Success)
87         Возвращает FAVResult(EAVResult::Error, TEXT("Failed to parse color config"), TEXT("VP9"))
90     Иначе
92       Записывает в OutHeader.color_space значение EColorSpace::BT_601
93       Записывает в OutHeader.sub_sampling значение ESubSampling::k420
100 Возвращает EAVResult::Success
```

<a id="sym-204583"></a>

## UE::AVCodecCore::VP9::ParseFrameSyncCode

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsVP9.cpp, строка 103 · function

```
FAVResult UE::AVCodecCore::VP9::ParseFrameSyncCode(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

AST · строки 103–109

```
105 Вызывает Bitstream.Read(OutHeader.frame_sync_byte_0, // u(8) OutHeader.frame_sync_byte_1, // u(8) OutHeader.frame_sync_byte_2)
108 Возвращает ((OutHeader.frame_sync_byte_0 == 0x49) && (OutHeader.frame_sync_byte_1 == 0x83) && (OutHeader.frame_sync_byte_2 = 0x42)) ? EAVResult::Success : EAVResult::Error
```

<a id="sym-204584"></a>

## UE::AVCodecCore::VP9::ParseColorConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsVP9.cpp, строка 111 · function

```
FAVResult UE::AVCodecCore::VP9::ParseColorConfig(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

AST · строки 111–155

```
113 Если (OutHeader.Profile == EProfile::Profile2 || OutHeader.Profile == EProfile::Profile3)
115   Вызывает Bitstream.Read(OutHeader.ten_or_twelve_bit)
116   Записывает в OutHeader.bit_depth значение OutHeader.ten_or_twelve_bit ? EBitDepth::k12Bit : EBitDepth::k10Bit
118 Иначе
120   Записывает в OutHeader.bit_depth значение EBitDepth::k8Bit
123 Вызывает Bitstream.Read(OutHeader.color_space)
124 Если (OutHeader.color_space != EColorSpace::RGB)
126   Вызывает Bitstream.Read(OutHeader.color_range)
127   Если (OutHeader.Profile == EProfile::Profile1 || OutHeader.Profile == EProfile::Profile3)
129     Вызывает Bitstream.Read(OutHeader.sub_sampling)
130     Если (Bitstream.ReadBits(1) != 0)
133       Возвращает EAVResult::Error
136   Иначе
138     Записывает в OutHeader.sub_sampling значение ESubSampling::k420
141 Иначе
143   Записывает в OutHeader.color_range значение EColorRange::Full
144   Если (OutHeader.Profile == EProfile::Profile1 || OutHeader.Profile == EProfile::Profile3)
146     Записывает в OutHeader.sub_sampling значение ESubSampling::k444
147     Если (Bitstream.ReadBits(1) != 0)
150       Возвращает EAVResult::Error
154 Возвращает EAVResult::Success
```

<a id="sym-204585"></a>

## UE::AVCodecCore::VP9::ParseFrameSize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsVP9.cpp, строка 157 · function

```
FAVResult UE::AVCodecCore::VP9::ParseFrameSize(FBitstreamReader & Bitstream,Header_t & OutHeader)
```

AST · строки 157–166

```
159 Вызывает Bitstream.Read(OutHeader.frame_width_minus_1, // u(16) OutHeader.frame_height_minus_1)
162 Записывает в OutHeader.FrameWidth значение OutHeader.frame_width_minus_1 + 1
163 Записывает в OutHeader.FrameHeight значение OutHeader.frame_height_minus_1 + 1
165 Возвращает EAVResult::Success
```

<a id="sym-204586"></a>

## UE::AVCodecCore::VP9::ScalabilityModeToInterLayerPredMode

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/CodecUtils/CodecUtilsVP9.cpp, строка 168 · function

```
EInterLayerPrediction UE::AVCodecCore::VP9::ScalabilityModeToInterLayerPredMode(EScalabilityMode ScalabilityMode)
```

AST · строки 168–225

```
170 Выбор ветви — switch (ScalabilityMode)
172   Ветка EScalabilityMode::None
173   Ветка EScalabilityMode::L1T1
174   Ветка EScalabilityMode::L1T2
175   Ветка EScalabilityMode::L1T3
176   Ветка EScalabilityMode::L2T1
177   Ветка EScalabilityMode::L2T1h
178     Возвращает EInterLayerPrediction::On
179   Ветка EScalabilityMode::L2T1_KEY
180     Возвращает EInterLayerPrediction::OnKeyPicture
181   Ветка EScalabilityMode::L2T2
182   Ветка EScalabilityMode::L2T2h
183     Возвращает EInterLayerPrediction::On
184   Ветка EScalabilityMode::L2T2_KEY
185   Ветка EScalabilityMode::L2T2_KEY_SHIFT
186     Возвращает EInterLayerPrediction::OnKeyPicture
187   Ветка EScalabilityMode::L2T3
188   Ветка EScalabilityMode::L2T3h
189     Возвращает EInterLayerPrediction::On
190   Ветка EScalabilityMode::L2T3_KEY
191     Возвращает EInterLayerPrediction::OnKeyPicture
192   Ветка EScalabilityMode::L3T1
193   Ветка EScalabilityMode::L3T1h
194     Возвращает EInterLayerPrediction::On
195   Ветка EScalabilityMode::L3T1_KEY
196     Возвращает EInterLayerPrediction::OnKeyPicture
197   Ветка EScalabilityMode::L3T2
198   Ветка EScalabilityMode::L3T2h
199     Возвращает EInterLayerPrediction::On
200   Ветка EScalabilityMode::L3T2_KEY
201     Возвращает EInterLayerPrediction::OnKeyPicture
202   Ветка EScalabilityMode::L3T3
203   Ветка EScalabilityMode::L3T3h
204     Возвращает EInterLayerPrediction::On
205   Ветка EScalabilityMode::L3T3_KEY
206     Возвращает EInterLayerPrediction::OnKeyPicture
207   Ветка EScalabilityMode::S2T1
208   Ветка EScalabilityMode::S2T1h
209   Ветка EScalabilityMode::S2T2
210   Ветка EScalabilityMode::S2T2h
211   Ветка EScalabilityMode::S2T3
212   Ветка EScalabilityMode::S2T3h
213   Ветка EScalabilityMode::S3T1
214   Ветка EScalabilityMode::S3T1h
215   Ветка EScalabilityMode::S3T2
216   Ветка EScalabilityMode::S3T2h
217   Ветка EScalabilityMode::S3T3
218   Ветка EScalabilityMode::S3T3h
219     Возвращает EInterLayerPrediction::Off
223 Вызывает unimplemented()
224 Возвращает EInterLayerPrediction::Off
```

<a id="sym-204587"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigAV1.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigAV1)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204588"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH264.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigH264)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204589"></a>

## FVideoDecoderConfigH264::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH264.cpp, строка 9 · function

```
FAVResult FVideoDecoderConfigH264::Parse(FVideoPacket const & Packet,TArray<UE::AVCodecCore::H264::Slice_t> & OutSlices)
```

AST · строки 9–138

```
11 Объявляет — using namespace UE::AVCodecCore::H264;
13 Объявляет — TArray<FNaluH264> FoundNalus;
15 Объявляет — FAVResult Result;
16 Записывает в Result значение FindNALUs(Packet, FoundNalus)
18 Если (Result.IsNotSuccess())
20   Возвращает Result
23 Перебор — for (auto& NaluInfo : FoundNalus)
25   Записывает в Result значение EAVResult::Success
28   Объявляет — TArray64<uint8> RBSP;
29   Вызывает RBSP.AddUninitialized(NaluInfo.Size)
31   Объявляет — int32 RBSPsize = EBSPtoRBSP(RBSP.GetData(), NaluInfo.Data, NaluInfo.Size);
32   Объявляет — FBitstreamReader BitStream(RBSP.GetData(), RBSPsize);
34   Выбор ветви — switch (NaluInfo.Type)
36     Ветка ENaluType::Unspecified
37     Ветка default
38       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified"), TEXT("H264"))
39       Выходит из ближайшего цикла или switch — break;
40     Ветка ENaluType::SliceOfNonIdrPicture
41       Вызывает OutSlices.AddUninitialized()
42       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, SPS, PPS, OutSlices.Last())
43       Выходит из ближайшего цикла или switch — break;
44     Ветка ENaluType::SliceDataPartitionA
45       Вызывает OutSlices.AddUninitialized()
46       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, SPS, PPS, OutSlices.Last())
47       Выходит из ближайшего цикла или switch — break;
48     Ветка ENaluType::SliceDataPartitionB
49       Вызывает OutSlices.AddUninitialized()
50       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, SPS, PPS, OutSlices.Last())
51       Выходит из ближайшего цикла или switch — break;
52     Ветка ENaluType::SliceDataPartitionC
53       Вызывает OutSlices.AddUninitialized()
54       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, SPS, PPS, OutSlices.Last())
55       Выходит из ближайшего цикла или switch — break;
56     Ветка ENaluType::SliceIdrPicture
57       Вызывает OutSlices.AddUninitialized()
58       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, SPS, PPS, OutSlices.Last())
59       Выходит из ближайшего цикла или switch — break;
60     Ветка ENaluType::SupplementalEnhancementInformation
61       Вызывает SEI.AddUninitialized()
62       Записывает в Result значение ParseSEI(BitStream, NaluInfo, SEI.Last())
63       Выходит из ближайшего цикла или switch — break;
64     Ветка ENaluType::SequenceParameterSet
65       Записывает в Result значение ParseSPS(BitStream, NaluInfo, SPS)
66       Выходит из ближайшего цикла или switch — break;
67     Ветка ENaluType::PictureParameterSet
68       Записывает в Result значение ParsePPS(BitStream, NaluInfo, SPS, PPS)
69       Выходит из ближайшего цикла или switch — break;
70     Ветка ENaluType::AccessUnitDelimiter
71       Выходит из ближайшего цикла или switch — break;
72     Ветка ENaluType::EndOfSequence
73       Выходит из ближайшего цикла или switch — break;
74     Ветка ENaluType::EndOfStream
75       Выходит из ближайшего цикла или switch — break;
76     Ветка ENaluType::FillerData
77       Выходит из ближайшего цикла или switch — break;
78     Ветка ENaluType::SequenceParameterSetExtension
79       Выходит из ближайшего цикла или switch — break;
80     Ветка ENaluType::PrefixNalUnit
81       Выходит из ближайшего цикла или switch — break;
82     Ветка ENaluType::SubsetSequenceParameterSet
83       Выходит из ближайшего цикла или switch — break;
84     Ветка ENaluType::Reserved16
85       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Reserved16"), TEXT("H264"))
86       Выходит из ближайшего цикла или switch — break;
87     Ветка ENaluType::Reserved17
88       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Reserved17"), TEXT("H264"))
89       Выходит из ближайшего цикла или switch — break;
90     Ветка ENaluType::Reserved18
91       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Reserved18"), TEXT("H264"))
92       Выходит из ближайшего цикла или switch — break;
93     Ветка ENaluType::SliceOfAnAuxiliaryCoded
94       Выходит из ближайшего цикла или switch — break;
95     Ветка ENaluType::SliceExtension
96       Выходит из ближайшего цикла или switch — break;
97     Ветка ENaluType::SliceExtensionForDepthView
98       Выходит из ближайшего цикла или switch — break;
99     Ветка ENaluType::Reserved22
100       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Reserved22"), TEXT("H264"))
101       Выходит из ближайшего цикла или switch — break;
102     Ветка ENaluType::Reserved23
103       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Reserved23"), TEXT("H264"))
104       Выходит из ближайшего цикла или switch — break;
105     Ветка ENaluType::Unspecified24
106       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified24"), TEXT("H264"))
107       Выходит из ближайшего цикла или switch — break;
108     Ветка ENaluType::Unspecified25
109       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified25"), TEXT("H264"))
110       Выходит из ближайшего цикла или switch — break;
111     Ветка ENaluType::Unspecified26
112       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified26"), TEXT("H264"))
113       Выходит из ближайшего цикла или switch — break;
114     Ветка ENaluType::Unspecified27
115       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified27"), TEXT("H264"))
116       Выходит из ближайшего цикла или switch — break;
117     Ветка ENaluType::Unspecified28
118       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified28"), TEXT("H264"))
119       Выходит из ближайшего цикла или switch — break;
120     Ветка ENaluType::Unspecified29
121       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified29"), TEXT("H264"))
122       Выходит из ближайшего цикла или switch — break;
123     Ветка ENaluType::Unspecified30
124       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified30"), TEXT("H264"))
125       Выходит из ближайшего цикла или switch — break;
126     Ветка ENaluType::Unspecified31
127       Записывает в Result значение FAVResult(EAVResult::Error, TEXT("Unexpected ENaluType::Unspecified31"), TEXT("H264"))
128       Выходит из ближайшего цикла или switch — break;
131   Если (Result.IsNotSuccess())
133     Возвращает Result
137 Возвращает Result
```

<a id="sym-204590"></a>

## FVideoDecoderConfigH264::GetLastSliceQP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH264.cpp, строка 140 · function

```
TOptional<int> FVideoDecoderConfigH264::GetLastSliceQP(TArray<UE::AVCodecCore::H264::Slice_t> & Slices)
```

AST · строки 140–154

```
142 Объявляет — using namespace UE::AVCodecCore::H264;
144 Объявляет — Slice_t& LastSlice = Slices.Last();
145 Объявляет — PPS_t& LastSlicePPS = PPS[LastSlice.pic_parameter_set_id];
147 Объявляет — const int QP = 26 + LastSlicePPS.pic_init_qp_minus26 + LastSlice.slice_qp_delta;
148 Если (QP < 0 || QP > 51)
150   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("QP of %d was outside of range 0 to 51 inclusive. Defaulting to 0"), QP), TEXT("H264"))
151   Возвращает TOptional<int>()
153 Возвращает QP
```

<a id="sym-204591"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH265.cpp, строка 8 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigH265)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204592"></a>

## FVideoDecoderConfigH265::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH265.cpp, строка 10 · function

```
FAVResult FVideoDecoderConfigH265::Parse(FVideoPacket const & Packet,TArray<UE::AVCodecCore::H265::Slice_t> & OutSlices)
```

AST · строки 10–164

```
12 Объявляет — using namespace UE::AVCodecCore::H265;
14 Объявляет — TArray<FNaluH265> FoundNalus;
16 Объявляет — FAVResult Result;
17 Записывает в Result значение FindNALUs(Packet, FoundNalus)
19 Если (Result.IsNotSuccess())
21   Возвращает Result
24 Перебор — for (auto& NaluInfo : FoundNalus)
26   Записывает в Result значение EAVResult::Success
28   Объявляет — TArray64<uint8> RBSP;
29   Вызывает RBSP.AddUninitialized(NaluInfo.Size)
31   Объявляет — int32 RBSPsize = EBSPtoRBSP(RBSP.GetData(), NaluInfo.Data, NaluInfo.Size);
32   Объявляет — FBitstreamReader BitStream(RBSP.GetData(), RBSPsize);
34   Выбор ветви — switch (NaluInfo.Type)
36     Ветка ENaluType::TRAIL_N
37     Ветка ENaluType::TRAIL_R
38     Ветка ENaluType::TSA_N
39     Ветка ENaluType::TSA_R
40     Ветка ENaluType::STSA_N
41     Ветка ENaluType::STSA_R
42     Ветка ENaluType::RADL_N
43     Ветка ENaluType::RADL_R
44     Ветка ENaluType::RASL_N
45     Ветка ENaluType::RASL_R
46       Вызывает OutSlices.AddUninitialized()
47       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, VPS, SPS, PPS, OutSlices.Last())
48       Выходит из ближайшего цикла или switch — break;
49     Ветка ENaluType::RSV_VCL_N10
50       Вызывает checkNoEntry()
51       Выходит из ближайшего цикла или switch — break;
52     Ветка ENaluType::RSV_VCL_R11
53       Вызывает checkNoEntry()
54       Выходит из ближайшего цикла или switch — break;
55     Ветка ENaluType::RSV_VCL_N12
56       Вызывает checkNoEntry()
57       Выходит из ближайшего цикла или switch — break;
58     Ветка ENaluType::RSV_VCL_R13
59       Вызывает checkNoEntry()
60       Выходит из ближайшего цикла или switch — break;
61     Ветка ENaluType::RSV_VCL_N14
62       Вызывает checkNoEntry()
63       Выходит из ближайшего цикла или switch — break;
64     Ветка ENaluType::RSV_VCL_R15
65       Вызывает checkNoEntry()
66       Выходит из ближайшего цикла или switch — break;
67     Ветка ENaluType::IDR_W_RADL
68     Ветка ENaluType::IDR_N_LP
69       Вызывает UE_LOG(LogTemp, Verbose, TEXT("H256 Parsing: Recieved IDR"))
70     Ветка ENaluType::BLA_W_LP
71     Ветка ENaluType::BLA_W_RADL
72     Ветка ENaluType::BLA_N_LP
73     Ветка ENaluType::CRA_NUT
74       Вызывает OutSlices.AddUninitialized()
75       Записывает в Result значение ParseSliceHeader(BitStream, NaluInfo, VPS, SPS, PPS, OutSlices.Last())
76       Выходит из ближайшего цикла или switch — break;
77     Ветка ENaluType::RSV_IRAP_VCL22
78       Вызывает checkNoEntry()
79       Выходит из ближайшего цикла или switch — break;
80     Ветка ENaluType::RSV_IRAP_VCL23
81       Вызывает checkNoEntry()
82       Выходит из ближайшего цикла или switch — break;
83     Ветка ENaluType::RSV_VCL24
84       Вызывает checkNoEntry()
85       Выходит из ближайшего цикла или switch — break;
86     Ветка ENaluType::RSV_VCL25
87       Вызывает checkNoEntry()
88       Выходит из ближайшего цикла или switch — break;
89     Ветка ENaluType::RSV_VCL26
90       Вызывает checkNoEntry()
91       Выходит из ближайшего цикла или switch — break;
92     Ветка ENaluType::RSV_VCL27
93       Вызывает checkNoEntry()
94       Выходит из ближайшего цикла или switch — break;
95     Ветка ENaluType::RSV_VCL28
96       Вызывает checkNoEntry()
97       Выходит из ближайшего цикла или switch — break;
98     Ветка ENaluType::RSV_VCL29
99       Вызывает checkNoEntry()
100       Выходит из ближайшего цикла или switch — break;
101     Ветка ENaluType::RSV_VCL30
102       Вызывает checkNoEntry()
103       Выходит из ближайшего цикла или switch — break;
104     Ветка ENaluType::RSV_VCL31
105       Вызывает checkNoEntry()
106       Выходит из ближайшего цикла или switch — break;
107     Ветка ENaluType::VPS_NUT
108       Записывает в Result значение ParseVPS(BitStream, NaluInfo, VPS)
109       Выходит из ближайшего цикла или switch — break;
110     Ветка ENaluType::SPS_NUT
111       Записывает в Result значение ParseSPS(BitStream, NaluInfo, VPS, SPS)
112       Выходит из ближайшего цикла или switch — break;
113     Ветка ENaluType::PPS_NUT
114       Записывает в Result значение ParsePPS(BitStream, NaluInfo, VPS, SPS, PPS)
115     Ветка ENaluType::AUD_NUT
116       Выходит из ближайшего цикла или switch — break;
117     Ветка ENaluType::EOS_NUT
118       Выходит из ближайшего цикла или switch — break;
119     Ветка ENaluType::EOB_NUT
120       Выходит из ближайшего цикла или switch — break;
121     Ветка ENaluType::FD_NUT
122       Выходит из ближайшего цикла или switch — break;
123     Ветка ENaluType::PREFIX_SEI_NUT
124     Ветка ENaluType::SUFFIX_SEI_NUT
125       Вызывает SEI.AddUninitialized()
126       Записывает в Result значение ParseSEI(BitStream, NaluInfo, SEI.Last())
127       Выходит из ближайшего цикла или switch — break;
128     Ветка ENaluType::RSV_NVCL41
129       Вызывает checkNoEntry()
130       Выходит из ближайшего цикла или switch — break;
131     Ветка ENaluType::RSV_NVCL42
132       Вызывает checkNoEntry()
133       Выходит из ближайшего цикла или switch — break;
134     Ветка ENaluType::RSV_NVCL43
135       Вызывает checkNoEntry()
136       Выходит из ближайшего цикла или switch — break;
137     Ветка ENaluType::RSV_NVCL44
138       Вызывает checkNoEntry()
139       Выходит из ближайшего цикла или switch — break;
140     Ветка ENaluType::RSV_NVCL45
141       Вызывает checkNoEntry()
142       Выходит из ближайшего цикла или switch — break;
143     Ветка ENaluType::RSV_NVCL46
144       Вызывает checkNoEntry()
145       Выходит из ближайшего цикла или switch — break;
146     Ветка ENaluType::RSV_NVCL47
147       Вызывает checkNoEntry()
148       Выходит из ближайшего цикла или switch — break;
149     Ветка ENaluType::UNSPECIFIED
150       Вызывает checkNoEntry()
151       Выходит из ближайшего цикла или switch — break;
152     Ветка default
153       Вызывает checkNoEntry()
154       Выходит из ближайшего цикла или switch — break;
157   Если (Result.IsNotSuccess())
159     Возвращает Result
163 Возвращает Result
```

<a id="sym-204593"></a>

## FVideoDecoderConfigH265::GetLastSliceQP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigH265.cpp, строка 166 · function

```
TOptional<int> FVideoDecoderConfigH265::GetLastSliceQP(TArray<UE::AVCodecCore::H265::Slice_t> & Slices)
```

AST · строки 166–180

```
168 Объявляет — using namespace UE::AVCodecCore::H265;
170 Объявляет — Slice_t& LastSlice = Slices.Last();
171 Объявляет — PPS_t& LastSlicePPS = PPS[LastSlice.slice_pic_parameter_set_id];
173 Объявляет — const int QP = 26 + LastSlicePPS.init_qp_minus26 + LastSlice.slice_qp_delta;
174 Если (QP < 0 || QP > 51)
176   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("QP of %d was outside of range 0 to 51 inclusive. Defaulting to 0"), QP), TEXT("H265"))
177   Возвращает TOptional<int>()
179 Возвращает QP
```

<a id="sym-204594"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigVP8.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigVP8)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204595"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigVP9.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoDecoderConfigVP9)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204596"></a>

## FVideoDecoderConfigVP9::Parse

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Decoders/Configs/VideoDecoderConfigVP9.cpp, строка 9 · function

```
FAVResult FVideoDecoderConfigVP9::Parse(FVideoPacket const & Packet,UE::AVCodecCore::VP9::Header_t & OutHeader)
```

AST · строки 9–15

```
11 Объявляет — using namespace UE::AVCodecCore::VP9;
13 Объявляет — FBitstreamReader BitStream(Packet.DataPtr.Get(), Packet.DataSize);
14 Возвращает ParseHeader(BitStream, OutHeader)
```

<a id="sym-204597"></a>

## FFrameDependencyTemplate::SpatialLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/DependencyDescriptor.cpp, строка 6 · function

```
FFrameDependencyTemplate & FFrameDependencyTemplate::SpatialLayerId(int SpatialLayer)
```

Границы Ctags · строки 6–10

```
8 Записывает в SpatialId значение SpatialLayer
9 Возвращает *this
```

<a id="sym-204598"></a>

## FFrameDependencyTemplate::TemporalLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/DependencyDescriptor.cpp, строка 12 · function

```
FFrameDependencyTemplate & FFrameDependencyTemplate::TemporalLayerId(int TemporalLayer)
```

Границы Ctags · строки 12–16

```
14 Записывает в TemporalId значение TemporalLayer
15 Возвращает *this
```

<a id="sym-204599"></a>

## FFrameDependencyTemplate::Dtis

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/DependencyDescriptor.cpp, строка 18 · function

```
FFrameDependencyTemplate & FFrameDependencyTemplate::Dtis(const FString & DTIS)
```

Границы Ctags · строки 18–49

```
20 Вызывает DecodeTargetIndications.SetNum(DTIS.Len())
22 Цикл — for (int32 i = 0; i < DTIS.Len(); i++)
24   Объявляет — FString Symbol = DTIS.Mid(i, 1);
26   Объявляет — EDecodeTargetIndication Indication;
27   Если (Symbol.Contains(TEXT("D")))
29     Записывает в Indication значение EDecodeTargetIndication::Discardable
31   Иначе
31     Если (Symbol.Contains(TEXT("R")))
33       Записывает в Indication значение EDecodeTargetIndication::Required
35     Иначе
35       Если (Symbol.Contains(TEXT("S")))
37         Записывает в Indication значение EDecodeTargetIndication::Switch
39       Иначе
42         Записывает в Indication значение EDecodeTargetIndication::NotPresent
45   Записывает в DecodeTargetIndications[i] значение Indication
48 Возвращает *this
```

<a id="sym-204600"></a>

## FFrameDependencyTemplate::FrameDiff

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/DependencyDescriptor.cpp, строка 51 · function

```
FFrameDependencyTemplate & FFrameDependencyTemplate::FrameDiff(std::initializer_list<int32> Diffs)
```

Границы Ctags · строки 51–55

```
53 Вызывает FrameDiffs.Append(Diffs)
54 Возвращает *this
```

<a id="sym-204601"></a>

## FFrameDependencyTemplate::ChainDiff

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/DependencyDescriptor.cpp, строка 57 · function

```
FFrameDependencyTemplate & FFrameDependencyTemplate::ChainDiff(std::initializer_list<int32> Diffs)
```

Границы Ctags · строки 57–61

```
59 Вызывает ChainDiffs.Append(Diffs)
60 Возвращает *this
```

<a id="sym-204602"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/Configs/VideoEncoderConfigAV1.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigAV1)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204603"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/Configs/VideoEncoderConfigH264.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigH264)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204604"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/Configs/VideoEncoderConfigH265.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigH265)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204605"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/Configs/VideoEncoderConfigVP8.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigVP8)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204606"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/Configs/VideoEncoderConfigVP9.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoderConfigVP9)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204607"></a>

## FGenericFrameInfo::FGenericFrameInfo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/GenericFrameInfo.cpp, строка 5 · function

```
FGenericFrameInfo::FGenericFrameInfo()
```

Передаёт управление ActiveDecodeTargets.Init с аргументами true, 32. Сам вызов записан как отдельная инструкция.

AST · строки 5–8

```
7 Вызывает ActiveDecodeTargets.Init(true, 32)
```

<a id="sym-204608"></a>

## Create

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFactory.cpp, строка 15 · function

```
TUniquePtr<FScalableVideoController> Create()
```

AST · строки 15–18

```
17 Возвращает MakeUnique<T>()
```

<a id="sym-204609"></a>

## CreateH

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFactory.cpp, строка 21 · function

```
TUniquePtr<FScalableVideoController> CreateH()
```

AST · строки 21–28

```
24 Объявляет — typename FScalableVideoController::FIntFraction Factor;
25 Записывает в Factor.Num значение 2
26 Записывает в Factor.Den значение 3
27 Возвращает MakeUnique<T>(Factor)
```

<a id="sym-204610"></a>

## CreateScalabilityStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFactory.cpp, строка 250 · function

```
TUniquePtr<FScalableVideoController> CreateScalabilityStructure(EScalabilityMode Name)
```

AST · строки 250–260

```
252 Перебор — for (const auto& Entry : Factories)
254   Если (Entry.Name == Name)
256     Возвращает Entry.Factory()
259 Возвращает nullptr
```

<a id="sym-204611"></a>

## ScalabilityStructureConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFactory.cpp, строка 262 · function

```
TOptional<FScalableVideoController::FStreamLayersConfig> ScalabilityStructureConfig(EScalabilityMode Name)
```

AST · строки 262–272

```
264 Перебор — for (const auto& Entry : Factories)
266   Если (Entry.Name == Name)
268     Возвращает Entry.Config
271 Возвращает FNullOpt(0)
```

<a id="sym-204612"></a>

## FScalabilityStructureFullSvc::FScalabilityStructureFullSvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 18 · function

```
FScalabilityStructureFullSvc::FScalabilityStructureFullSvc(int NumSpatialLayers,int NumTemporalLayers,FIntFraction ResolutionFactor)
```

AST · строки 18–33

```
19 Инициализирует — : NumSpatialLayers(NumSpatialLayers) , NumTemporalLayers(NumTemporalLayers) , ResolutionFactor(ResolutionFactor) , CanReferenceT0FrameForSpatialId(false, MaxNumSpatialLayers) , CanReferenceT1FrameForSpatialId(false, MaxNumSpatialLayers)
25 Вызывает ActiveDecodeTargets.Init(false, 32)
27 Объявляет — uint32_t Val = (uint32_t{ 1 } << (NumSpatialLayers * NumTemporalLayers)) - 1;
29 Цикл — for (uint8_t i = 0; i < 32; i++)
31   Записывает в ActiveDecodeTargets[i] значение (Val >> i) & 1
```

<a id="sym-204613"></a>

## FScalabilityStructureFullSvc::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 35 · function

```
FScalabilityStructureFullSvc::FStreamLayersConfig FScalabilityStructureFullSvc::StreamConfig() const
```

AST · строки 35–50

```
37 Объявляет — FStreamLayersConfig Result;
38 Записывает в Result.NumSpatialLayers значение NumSpatialLayers
39 Записывает в Result.NumTemporalLayers значение NumTemporalLayers
40 Записывает в Result.ScalingFactors[NumSpatialLayers - 1].Num значение 1
41 Записывает в Result.ScalingFactors[NumSpatialLayers - 1].Den значение 1
42 Цикл — for (int Sid = NumSpatialLayers - 1; Sid > 0; --Sid)
44   Записывает в Result.ScalingFactors[Sid - 1].Num значение ResolutionFactor.Num * Result.ScalingFactors[Sid].Num
45   Записывает в Result.ScalingFactors[Sid - 1].Den значение ResolutionFactor.Den * Result.ScalingFactors[Sid].Den
47 Записывает в Result.bUsesReferenceScaling значение NumSpatialLayers > 1
49 Возвращает Result
```

<a id="sym-204614"></a>

## FScalabilityStructureFullSvc::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 52 · function

```
bool FScalabilityStructureFullSvc::TemporalLayerIsActive(int Tid) const
```

AST · строки 52–68

```
54 Если (Tid >= NumTemporalLayers)
56   Возвращает false
59 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
61   Если (DecodeTargetIsActive(Sid, Tid))
63     Возвращает true
67 Возвращает false
```

<a id="sym-204615"></a>

## FScalabilityStructureFullSvc::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 70 · function

```
EDecodeTargetIndication FScalabilityStructureFullSvc::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 70–99

```
72 Если (Sid < Config.GetSpatialId() || Tid < Config.GetTemporalId())
74   Возвращает EDecodeTargetIndication::NotPresent
77 Если (Sid == Config.GetSpatialId())
79   Если (Tid == 0)
81     Возвращает EDecodeTargetIndication::Switch
83   Если (Tid == Config.GetTemporalId())
85     Возвращает EDecodeTargetIndication::Discardable
87   Если (Tid > Config.GetTemporalId())
89     Возвращает EDecodeTargetIndication::Switch
93 Если (Config.GetIsKeyframe() || Config.GetId() == EFramePattern::Key)
95   Возвращает EDecodeTargetIndication::Switch
98 Возвращает EDecodeTargetIndication::Required
```

<a id="sym-204616"></a>

## FScalabilityStructureFullSvc::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 101 · function

```
FScalabilityStructureFullSvc::EFramePattern FScalabilityStructureFullSvc::NextPattern() const
```

AST · строки 101–136

```
103 Выбор ветви — switch (LastPattern)
105   Ветка EFramePattern::None
106     Возвращает EFramePattern::Key
107   Ветка EFramePattern::DeltaT2B
108     Возвращает EFramePattern::DeltaT0
109   Ветка EFramePattern::DeltaT2A
110     Если (TemporalLayerIsActive(1))
112       Возвращает EFramePattern::DeltaT1
114     Возвращает EFramePattern::DeltaT0
115   Ветка EFramePattern::DeltaT1
116     Если (TemporalLayerIsActive(2))
118       Возвращает EFramePattern::DeltaT2B
120     Возвращает EFramePattern::DeltaT0
121   Ветка EFramePattern::Key
122   Ветка EFramePattern::DeltaT0
123     Если (TemporalLayerIsActive(2))
125       Возвращает EFramePattern::DeltaT2A
127     Если (TemporalLayerIsActive(1))
129       Возвращает EFramePattern::DeltaT1
131     Возвращает EFramePattern::DeltaT0
134 Вызывает unimplemented()
135 Возвращает EFramePattern::None
```

<a id="sym-204617"></a>

## FScalabilityStructureFullSvc::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 138 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureFullSvc::NextFrameConfig(bool bRestart)
```

AST · строки 138–277

```
140 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
141 Если (ActiveDecodeTargets.Find(true) == INDEX_NONE)
143   Записывает в LastPattern значение EFramePattern::None
144   Возвращает Configs
147 Если (LastPattern == EFramePattern::None || bRestart)
149   Вызывает CanReferenceT0FrameForSpatialId.Init(false, MaxNumSpatialLayers)
150   Записывает в LastPattern значение EFramePattern::None
153 Объявляет — EFramePattern CurrentPattern = NextPattern();
155 Объявляет — TOptional<int> SpatialDependencyBufferId;
156 Выбор ветви — switch (CurrentPattern)
158   Ветка EFramePattern::DeltaT0
159   Ветка EFramePattern::Key
161     Вызывает CanReferenceT1FrameForSpatialId.Init(false, MaxNumSpatialLayers)
162     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
164       Если (!DecodeTargetIsActive(Sid, /*Tid=*/0))
168         Записывает в CanReferenceT0FrameForSpatialId[Sid] значение false
169         Переходит к следующей итерации — continue;
172       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
173       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(0)
175       Если (SpatialDependencyBufferId)
177         Вызывает Config.Reference(*SpatialDependencyBufferId)
179       Иначе
179         Если (CurrentPattern == EFramePattern::Key)
181           Вызывает Config.Keyframe()
184       Если (CanReferenceT0FrameForSpatialId[Sid])
186         Вызывает Config.ReferenceAndUpdate(BufferIndex(Sid, /*Tid=*/0))
188       Иначе
192         Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/0))
195       Записывает в SpatialDependencyBufferId значение BufferIndex(Sid, /*Tid=*/0)
197     Выходит из ближайшего цикла или switch — break;
198   Ветка EFramePattern::DeltaT1
199     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
201       Если (!DecodeTargetIsActive(Sid, /*Tid=*/1) || !CanReferenceT0FrameForSpatialId[Sid])
203         Переходит к следующей итерации — continue;
206       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
207       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(1)
209       Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/0))
211       Если (SpatialDependencyBufferId)
213         Вызывает Config.Reference(*SpatialDependencyBufferId)
216       Если (NumTemporalLayers > 2 || Sid < NumSpatialLayers - 1)
218         Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/1))
220       Записывает в SpatialDependencyBufferId значение BufferIndex(Sid, /*Tid=*/1)
222     Выходит из ближайшего цикла или switch — break;
223   Ветка EFramePattern::DeltaT2A
224   Ветка EFramePattern::DeltaT2B
225     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
227       Если (!DecodeTargetIsActive(Sid, /*Tid=*/2) || !CanReferenceT0FrameForSpatialId[Sid])
229         Переходит к следующей итерации — continue;
232       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
233       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(2)
235       Если (CurrentPattern == EFramePattern::DeltaT2B && CanReferenceT1FrameForSpatialId[Sid])
237         Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/1))
239       Иначе
241         Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/0))
244       Если (SpatialDependencyBufferId)
246         Вызывает Config.Reference(*SpatialDependencyBufferId)
249       Если (Sid < NumSpatialLayers - 1)
251         Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/2))
253       Записывает в SpatialDependencyBufferId значение BufferIndex(Sid, /*Tid=*/2)
255     Выходит из ближайшего цикла или switch — break;
256   Ветка EFramePattern::None
257     Вызывает checkNoEntry()
258     Выходит из ближайшего цикла или switch — break;
261 Если (Configs.Num() == 0 && !bRestart)
263   Объявляет — FString Contents;
264   Вызывает Contents.Empty(ActiveDecodeTargets.Num())
266   Цикл — for (int32 Index = ActiveDecodeTargets.Num() - 1; Index >= 0; --Index)
268     Обновляет Contents операцией += с ActiveDecodeTargets[Index] ? TEXT('1') : TEXT('0')
271   Вызывает FAVResult::Log(EAVResult::Warning, FString::Printf(TEXT("Failed to generate configuration for L%dT%d with active decode targets %s and transition from %s to %s. Resetting"), NumSpatialLayers, NumTemporalLayers, *Contents.Mid(ActiveDecodeTargets.Num() - NumSpatialLayers * NumTemporalLayers), *FramePatternNames[LastPattern], *FramePatternNames[CurrentPattern]), TEXT("ScalabilityStructureFullSvc"))
273   Возвращает NextFrameConfig(/*restart=*/true)
276 Возвращает Configs
```

<a id="sym-204618"></a>

## FScalabilityStructureFullSvc::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 279 · function

```
FGenericFrameInfo FScalabilityStructureFullSvc::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 279–325

```
285 Записывает в LastPattern значение static_cast<EFramePattern>(Config.GetId())
286 Если (Config.GetTemporalId() == 0)
288   Записывает в CanReferenceT0FrameForSpatialId[Config.GetSpatialId()] значение true
290 Если (Config.GetTemporalId() == 1)
292   Записывает в CanReferenceT1FrameForSpatialId[Config.GetSpatialId()] значение true
295 Объявляет — FGenericFrameInfo FrameInfo;
297 Записывает в FrameInfo.SpatialId значение Config.GetSpatialId()
298 Записывает в FrameInfo.TemporalId значение Config.GetTemporalId()
299 Записывает в FrameInfo.EncoderBuffers значение Config.GetBuffers()
300 Вызывает FrameInfo.DecodeTargetIndications.Reserve(NumSpatialLayers * NumTemporalLayers)
301 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
303   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
305     Вызывает FrameInfo.DecodeTargetIndications.Add(Dti(Sid, Tid, Config))
309 Если (Config.GetTemporalId() == 0)
311   Вызывает FrameInfo.PartOfChain.SetNum(NumSpatialLayers)
312   Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
314     Записывает в FrameInfo.PartOfChain[Sid] значение Config.GetSpatialId() <= Sid
317 Иначе
319   Вызывает FrameInfo.PartOfChain.Init(false, NumSpatialLayers)
322 Записывает в FrameInfo.ActiveDecodeTargets значение ActiveDecodeTargets
324 Возвращает FrameInfo
```

<a id="sym-204619"></a>

## FScalabilityStructureFullSvc::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 327 · function

```
void FScalabilityStructureFullSvc::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

AST · строки 327–340

```
329 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
332   Объявляет — bool bActive = true;
333   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
336     Записывает в bActive значение bActive && Bitrates.GetBitrate(Sid, Tid) > 0
337     Вызывает SetDecodeTargetIsActive(Sid, Tid, bActive)
```

<a id="sym-204620"></a>

## FScalabilityStructureL1T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 342 · function

```
FFrameDependencyStructure FScalabilityStructureL1T2::DependencyStructure() const
```

AST · строки 342–354

```
344 Объявляет — FFrameDependencyStructure Structure;
345 Записывает в Structure.NumDecodeTargets значение 2
346 Записывает в Structure.NumChains значение 1
347 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0 }
348 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
349 Вызывает Templates.SetNum(3)
350 Вызывает Templates[0].TemporalLayerId(0).Dtis(TEXT("SS")).ChainDiff({ 0 })
351 Вызывает Templates[1].TemporalLayerId(0).Dtis(TEXT("SS")).ChainDiff({ 2 }).FrameDiff({ 2 })
352 Вызывает Templates[2].TemporalLayerId(1).Dtis(TEXT("-D")).ChainDiff({ 1 }).FrameDiff({ 1 })
353 Возвращает Structure
```

<a id="sym-204621"></a>

## FScalabilityStructureL1T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 356 · function

```
FFrameDependencyStructure FScalabilityStructureL1T3::DependencyStructure() const
```

AST · строки 356–371

```
358 Объявляет — FFrameDependencyStructure Structure;
359 Записывает в Structure.NumDecodeTargets значение 3
360 Записывает в Structure.NumChains значение 1
361 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0 }
362 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
363 Вызывает Templates.SetNum(5)
364 Вызывает Templates[0].TemporalLayerId(0).Dtis(TEXT("SSS")).ChainDiff({ 0 })
365 Вызывает Templates[1].TemporalLayerId(0).Dtis(TEXT("SSS")).ChainDiff({ 4 }).FrameDiff({ 4 })
366 Вызывает Templates[2].TemporalLayerId(1).Dtis(TEXT("-DS")).ChainDiff({ 2 }).FrameDiff({ 2 })
367 Вызывает Templates[3].TemporalLayerId(2).Dtis(TEXT("-D")).ChainDiff({ 1 }).FrameDiff({ 1 })
368 Вызывает Templates[4].TemporalLayerId(2).Dtis(TEXT("--D")).ChainDiff({ 3 }).FrameDiff({ 1 })
370 Возвращает Structure
```

<a id="sym-204622"></a>

## FScalabilityStructureL2T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 373 · function

```
FFrameDependencyStructure FScalabilityStructureL2T1::DependencyStructure() const
```

AST · строки 373–387

```
375 Объявляет — FFrameDependencyStructure Structure;
376 Записывает в Structure.NumDecodeTargets значение 2
377 Записывает в Structure.NumChains значение 2
378 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1 }
379 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
380 Вызывает Templates.SetNum(4)
381 Вызывает Templates[0].SpatialLayerId(0).Dtis(TEXT("SR")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
382 Вызывает Templates[1].SpatialLayerId(0).Dtis(TEXT("SS")).ChainDiff({ 0, 0 })
383 Вызывает Templates[2].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 1 }).FrameDiff({ 2, 1 })
384 Вызывает Templates[3].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
386 Возвращает Structure
```

<a id="sym-204623"></a>

## FScalabilityStructureL2T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 389 · function

```
FFrameDependencyStructure FScalabilityStructureL2T2::DependencyStructure() const
```

AST · строки 389–405

```
391 Объявляет — FFrameDependencyStructure Structure;
392 Записывает в Structure.NumDecodeTargets значение 4
393 Записывает в Structure.NumChains значение 2
394 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1 }
395 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
396 Вызывает Templates.SetNum(6)
397 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSS")).ChainDiff({ 0, 0 })
398 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSRR")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
399 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D-R")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
400 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
401 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 1 }).FrameDiff({ 4, 1 })
402 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D")).ChainDiff({ 3, 2 }).FrameDiff({ 2, 1 })
404 Возвращает Structure
```

<a id="sym-204624"></a>

## FScalabilityStructureL2T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 407 · function

```
FFrameDependencyStructure FScalabilityStructureL2T3::DependencyStructure() const
```

AST · строки 407–427

```
409 Объявляет — FFrameDependencyStructure Structure;
410 Записывает в Structure.NumDecodeTargets значение 6
411 Записывает в Structure.NumChains значение 2
412 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1 }
413 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
414 Вызывает Templates.SetNum(10)
415 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSRRR")).ChainDiff({ 8, 7 }).FrameDiff({ 8 })
416 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSS")).ChainDiff({ 0, 0 })
417 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS-RR")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
418 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D--R")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
419 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D--R")).ChainDiff({ 6, 5 }).FrameDiff({ 2 })
420 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 1 }).FrameDiff({ 8, 1 })
421 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
422 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS")).ChainDiff({ 5, 4 }).FrameDiff({ 4, 1 })
423 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 3, 2 }).FrameDiff({ 2, 1 })
424 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 7, 6 }).FrameDiff({ 2, 1 })
426 Возвращает Structure
```

<a id="sym-204625"></a>

## FScalabilityStructureL3T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 429 · function

```
FFrameDependencyStructure FScalabilityStructureL3T1::DependencyStructure() const
```

AST · строки 429–445

```
431 Объявляет — FFrameDependencyStructure Structure;
432 Записывает в Structure.NumDecodeTargets значение 3
433 Записывает в Structure.NumChains значение 3
434 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1, 2 }
435 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
436 Вызывает Templates.SetNum(6)
437 Вызывает Templates[0].SpatialLayerId(0).Dtis(TEXT("SRR")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
438 Вызывает Templates[1].SpatialLayerId(0).Dtis(TEXT("SSS")).ChainDiff({ 0, 0, 0 })
439 Вызывает Templates[2].SpatialLayerId(1).Dtis(TEXT("-SR")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 3, 1 })
440 Вызывает Templates[3].SpatialLayerId(1).Dtis(TEXT("-SS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
441 Вызывает Templates[4].SpatialLayerId(2).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 3, 1 })
442 Вызывает Templates[5].SpatialLayerId(2).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
444 Возвращает Structure
```

<a id="sym-204626"></a>

## FScalabilityStructureL3T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 447 · function

```
FFrameDependencyStructure FScalabilityStructureL3T2::DependencyStructure() const
```

AST · строки 447–466

```
449 Объявляет — FFrameDependencyStructure Structure;
450 Записывает в Structure.NumDecodeTargets значение 6
451 Записывает в Structure.NumChains значение 3
452 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1, 2, 2 }
453 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
454 Вызывает Templates.SetNum(9)
455 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSRRRR")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
456 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSS")).ChainDiff({ 0, 0, 0 })
457 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D-R-R")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
458 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SSRR")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 6, 1 })
459 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SSSS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
460 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D-R")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3, 1 })
461 Вызывает Templates[6].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 6, 1 })
462 Вызывает Templates[7].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
463 Вызывает Templates[8].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-----D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3, 1 })
465 Возвращает Structure
```

<a id="sym-204627"></a>

## FScalabilityStructureL3T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureFull.cpp, строка 468 · function

```
FFrameDependencyStructure FScalabilityStructureL3T3::DependencyStructure() const
```

AST · строки 468–493

```
470 Объявляет — FFrameDependencyStructure Structure;
471 Записывает в Structure.NumDecodeTargets значение 9
472 Записывает в Structure.NumChains значение 3
473 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1, 2, 2, 2 }
474 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
475 Вызывает Templates.SetNum(15)
476 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSRRRRRR")).ChainDiff({ 12, 11, 10 }).FrameDiff({ 12 })
477 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSSSSS")).ChainDiff({ 0, 0, 0 })
478 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS-RR-RR")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
479 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D--R--R")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
480 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D--R--R")).ChainDiff({ 9, 8, 7 }).FrameDiff({ 3 })
481 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSSRRR")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 12, 1 })
482 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSSSSS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
483 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS-RR")).ChainDiff({ 7, 6, 5 }).FrameDiff({ 6, 1 })
484 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D--R")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3, 1 })
485 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D--R")).ChainDiff({ 10, 9, 8 }).FrameDiff({ 3, 1 })
486 Вызывает Templates[10].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 12, 1 })
487 Вызывает Templates[11].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
488 Вызывает Templates[12].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-------DS")).ChainDiff({ 8, 7, 6 }).FrameDiff({ 6, 1 })
489 Вызывает Templates[13].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3, 1 })
490 Вызывает Templates[14].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 11, 10, 9 }).FrameDiff({ 3, 1 })
492 Возвращает Structure
```

<a id="sym-204628"></a>

## FScalabilityStructureKeySvc::FScalabilityStructureKeySvc

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 8 · function

```
FScalabilityStructureKeySvc::FScalabilityStructureKeySvc(int NumSpatialLayers,int NumTemporalLayers)
```

AST · строки 8–22

```
9 Инициализирует — : NumSpatialLayers(NumSpatialLayers) , NumTemporalLayers(NumTemporalLayers) , SpatialIdIsEnabled(false, MaxNumSpatialLayers) , CanReferenceT1FrameForSpatialId(false, MaxNumSpatialLayers)
14 Вызывает ActiveDecodeTargets.Init(false, 32)
16 Объявляет — uint32_t Val = (uint32_t{ 1 } << (NumSpatialLayers * NumTemporalLayers)) - 1;
18 Цикл — for (uint8_t i = 0; i < 32; i++)
20   Записывает в ActiveDecodeTargets[i] значение (Val >> i) & 1
```

<a id="sym-204629"></a>

## FScalabilityStructureKeySvc::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 24 · function

```
FScalableVideoController::FStreamLayersConfig FScalabilityStructureKeySvc::StreamConfig() const
```

AST · строки 24–36

```
26 Объявляет — FStreamLayersConfig Result;
27 Записывает в Result.NumSpatialLayers значение NumSpatialLayers
28 Записывает в Result.NumTemporalLayers значение NumTemporalLayers
29 Записывает в Result.ScalingFactors[NumSpatialLayers - 1] значение { 1, 1 }
30 Цикл — for (int Sid = NumSpatialLayers - 1; Sid > 0; --Sid)
32   Записывает в Result.ScalingFactors[Sid - 1] значение { 1, 2 * Result.ScalingFactors[Sid].Den }
34 Записывает в Result.bUsesReferenceScaling значение true
35 Возвращает Result
```

<a id="sym-204630"></a>

## FScalabilityStructureKeySvc::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 38 · function

```
bool FScalabilityStructureKeySvc::TemporalLayerIsActive(int Tid) const
```

AST · строки 38–52

```
40 Если (Tid >= NumTemporalLayers)
42   Возвращает false
44 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
46   Если (DecodeTargetIsActive(Sid, Tid))
48     Возвращает true
51 Возвращает false
```

<a id="sym-204631"></a>

## FScalabilityStructureKeySvc::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 54 · function

```
EDecodeTargetIndication FScalabilityStructureKeySvc::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 54–70

```
56 Если (Config.GetIsKeyframe() || Config.GetId() == EFramePattern::Key)
58   Возвращает Sid < Config.GetSpatialId() ? EDecodeTargetIndication::NotPresent : EDecodeTargetIndication::Switch
61 Если (Sid != Config.GetSpatialId() || Tid < Config.GetTemporalId())
63   Возвращает EDecodeTargetIndication::NotPresent
65 Если (Tid == Config.GetTemporalId() && Tid > 0)
67   Возвращает EDecodeTargetIndication::Discardable
69 Возвращает EDecodeTargetIndication::Switch
```

<a id="sym-204632"></a>

## FScalabilityStructureKeySvc::KeyframeConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 72 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::KeyframeConfig()
```

AST · строки 72–103

```
74 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
75 Объявляет — TOptional<int> SpatialDependencyBufferId;
76 Вызывает SpatialIdIsEnabled.Init(false, MaxNumSpatialLayers)
78 Вызывает CanReferenceT1FrameForSpatialId.Init(false, MaxNumSpatialLayers)
79 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
81   Если (!DecodeTargetIsActive(Sid, /*Tid=*/0))
83     Переходит к следующей итерации — continue;
86   Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
87   Вызывает Config.Id(EFramePattern::Key).SpatialLayerId(Sid).TemporalLayerId(0)
89   Если (SpatialDependencyBufferId)
91     Вызывает Config.Reference(*SpatialDependencyBufferId)
93   Иначе
95     Вызывает Config.Keyframe()
97   Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/0))
99   Записывает в SpatialIdIsEnabled[Sid] значение true
100   Записывает в SpatialDependencyBufferId значение BufferIndex(Sid, /*Tid=*/0)
102 Возвращает Configs
```

<a id="sym-204633"></a>

## FScalabilityStructureKeySvc::T0Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 105 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T0Config()
```

AST · строки 105–121

```
107 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
109 Вызывает CanReferenceT1FrameForSpatialId.Init(false, MaxNumSpatialLayers)
110 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
112   Если (!DecodeTargetIsActive(Sid, /*Tid=*/0))
114     Записывает в SpatialIdIsEnabled[Sid] значение false
115     Переходит к следующей итерации — continue;
117   Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
118   Вызывает Config.Id(EFramePattern::DeltaT0).SpatialLayerId(Sid).TemporalLayerId(0).ReferenceAndUpdate(BufferIndex(Sid, /*Tid=*/0))
120 Возвращает Configs
```

<a id="sym-204634"></a>

## FScalabilityStructureKeySvc::T1Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 123 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T1Config()
```

AST · строки 123–140

```
125 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
126 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
128   Если (!DecodeTargetIsActive(Sid, /*Tid=*/1))
130     Переходит к следующей итерации — continue;
132   Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
133   Вызывает Config.Id(EFramePattern::DeltaT1).SpatialLayerId(Sid).TemporalLayerId(1).Reference(BufferIndex(Sid, /*Tid=*/0))
134   Если (NumTemporalLayers > 2)
136     Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/1))
139 Возвращает Configs
```

<a id="sym-204635"></a>

## FScalabilityStructureKeySvc::T2Config

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 142 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::T2Config(EFramePattern pattern)
```

AST · строки 142–163

```
144 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
145 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
147   Если (!DecodeTargetIsActive(Sid, /*Tid=*/2))
149     Переходит к следующей итерации — continue;
151   Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
152   Вызывает Config.Id(pattern).SpatialLayerId(Sid).TemporalLayerId(2)
153   Если (CanReferenceT1FrameForSpatialId[Sid])
155     Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/1))
157   Иначе
159     Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/0))
162 Возвращает Configs
```

<a id="sym-204636"></a>

## FScalabilityStructureKeySvc::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 165 · function

```
FScalabilityStructureKeySvc::EFramePattern FScalabilityStructureKeySvc::NextPattern(EFramePattern InLastPattern) const
```

AST · строки 165–200

```
167 Выбор ветви — switch (InLastPattern)
169   Ветка EFramePattern::None
170     Возвращает EFramePattern::Key
171   Ветка EFramePattern::DeltaT2B
172     Возвращает EFramePattern::DeltaT0
173   Ветка EFramePattern::DeltaT2A
174     Если (TemporalLayerIsActive(1))
176       Возвращает EFramePattern::DeltaT1
178     Возвращает EFramePattern::DeltaT0
179   Ветка EFramePattern::DeltaT1
180     Если (TemporalLayerIsActive(2))
182       Возвращает EFramePattern::DeltaT2B
184     Возвращает EFramePattern::DeltaT0
185   Ветка EFramePattern::DeltaT0
186   Ветка EFramePattern::Key
187     Если (TemporalLayerIsActive(2))
189       Возвращает EFramePattern::DeltaT2A
191     Если (TemporalLayerIsActive(1))
193       Возвращает EFramePattern::DeltaT1
195     Возвращает EFramePattern::DeltaT0
198 Вызывает unimplemented()
199 Возвращает EFramePattern::None
```

<a id="sym-204637"></a>

## FScalabilityStructureKeySvc::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 202 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureKeySvc::NextFrameConfig(bool bRestart)
```

AST · строки 202–233

```
204 Если (ActiveDecodeTargets.Find(true) == INDEX_NONE)
206   Записывает в LastPattern значение EFramePattern::None
207   Возвращает {}
210 Если (bRestart)
212   Записывает в LastPattern значение EFramePattern::None
215 Объявляет — EFramePattern CurrentPattern = NextPattern(LastPattern);
216 Выбор ветви — switch (CurrentPattern)
218   Ветка EFramePattern::Key
219     Возвращает KeyframeConfig()
220   Ветка EFramePattern::DeltaT0
221     Возвращает T0Config()
222   Ветка EFramePattern::DeltaT1
223     Возвращает T1Config()
224   Ветка EFramePattern::DeltaT2A
225   Ветка EFramePattern::DeltaT2B
226     Возвращает T2Config(CurrentPattern)
227   Ветка EFramePattern::None
228     Выходит из ближайшего цикла или switch — break;
231 Вызывает unimplemented()
232 Возвращает {}
```

<a id="sym-204638"></a>

## FScalabilityStructureKeySvc::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 235 · function

```
FGenericFrameInfo FScalabilityStructureKeySvc::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 235–277

```
241 Записывает в LastPattern значение static_cast<EFramePattern>(Config.GetId())
242 Если (Config.GetTemporalId() == 1)
244   Записывает в CanReferenceT1FrameForSpatialId[Config.GetSpatialId()] значение true
247 Объявляет — FGenericFrameInfo FrameInfo;
249 Записывает в FrameInfo.SpatialId значение Config.GetSpatialId()
250 Записывает в FrameInfo.TemporalId значение Config.GetTemporalId()
251 Записывает в FrameInfo.EncoderBuffers значение Config.GetBuffers()
252 Вызывает FrameInfo.DecodeTargetIndications.Reserve(NumSpatialLayers * NumTemporalLayers)
253 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
255   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
257     Вызывает FrameInfo.DecodeTargetIndications.Add(Dti(Sid, Tid, Config))
261 Вызывает FrameInfo.PartOfChain.Init(false, NumSpatialLayers)
262 Если (Config.GetIsKeyframe() || Config.GetId() == EFramePattern::Key)
264   Цикл — for (int Sid = Config.GetSpatialId(); Sid < NumSpatialLayers; ++Sid)
266     Записывает в FrameInfo.PartOfChain[Sid] значение true
269 Иначе
269   Если (Config.GetTemporalId() == 0)
271     Записывает в FrameInfo.PartOfChain[Config.GetSpatialId()] значение true
274 Записывает в FrameInfo.ActiveDecodeTargets значение ActiveDecodeTargets
276 Возвращает FrameInfo
```

<a id="sym-204639"></a>

## FScalabilityStructureKeySvc::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 279 · function

```
void FScalabilityStructureKeySvc::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

AST · строки 279–299

```
281 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
284   Объявляет — bool bActive = Bitrates.GetBitrate(Sid, /*Tid=*/0) > 0;
285   Вызывает SetDecodeTargetIsActive(Sid, /*Tid=*/0, bActive)
286   Если (!SpatialIdIsEnabled[Sid] && bActive)
289     Записывает в LastPattern значение EFramePattern::None
292   Цикл — for (int Tid = 1; Tid < NumTemporalLayers; ++Tid)
295     Записывает в bActive значение bActive && Bitrates.GetBitrate(Sid, Tid) > 0
296     Вызывает SetDecodeTargetIsActive(Sid, Tid, bActive)
```

<a id="sym-204640"></a>

## FScalabilityStructureL2T1Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 301 · function

```
FFrameDependencyStructure FScalabilityStructureL2T1Key::DependencyStructure() const
```

AST · строки 301–315

```
303 Объявляет — FFrameDependencyStructure Structure;
304 Записывает в Structure.NumDecodeTargets значение 2
305 Записывает в Structure.NumChains значение 2
306 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1 }
307 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
308 Вызывает Templates.SetNum(4)
309 Вызывает Templates[0].SpatialLayerId(0).Dtis(TEXT("S-")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
310 Вызывает Templates[1].SpatialLayerId(0).Dtis(TEXT("SS")).ChainDiff({ 0, 0 })
311 Вызывает Templates[2].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 2 }).FrameDiff({ 2 })
312 Вызывает Templates[3].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
314 Возвращает Structure
```

<a id="sym-204641"></a>

## FScalabilityStructureL2T2Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 317 · function

```
FFrameDependencyStructure FScalabilityStructureL2T2Key::DependencyStructure() const
```

AST · строки 317–333

```
319 Объявляет — FFrameDependencyStructure Structure;
320 Записывает в Structure.NumDecodeTargets значение 4
321 Записывает в Structure.NumChains значение 2
322 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1 }
323 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
324 Вызывает Templates.SetNum(6)
325 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSS")).ChainDiff({ 0, 0 })
326 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS--")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
327 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D--")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
328 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
329 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 4 }).FrameDiff({ 4 })
330 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D")).ChainDiff({ 3, 2 }).FrameDiff({ 2 })
332 Возвращает Structure
```

<a id="sym-204642"></a>

## FScalabilityStructureL2T3Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 335 · function

```
FFrameDependencyStructure FScalabilityStructureL2T3Key::DependencyStructure() const
```

AST · строки 335–355

```
337 Объявляет — FFrameDependencyStructure Structure;
338 Записывает в Structure.NumDecodeTargets значение 6
339 Записывает в Structure.NumChains значение 2
340 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1 }
341 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
342 Вызывает Templates.SetNum(10)
343 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSS")).ChainDiff({ 0, 0 })
344 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS---")).ChainDiff({ 8, 7 }).FrameDiff({ 8 })
345 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS---")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
346 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D---")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
347 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D---")).ChainDiff({ 6, 5 }).FrameDiff({ 2 })
348 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
349 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 8 }).FrameDiff({ 8 })
350 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS")).ChainDiff({ 5, 4 }).FrameDiff({ 4 })
351 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 3, 2 }).FrameDiff({ 2 })
352 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 7, 6 }).FrameDiff({ 2 })
354 Возвращает Structure
```

<a id="sym-204643"></a>

## FScalabilityStructureL3T1Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 357 · function

```
FFrameDependencyStructure FScalabilityStructureL3T1Key::DependencyStructure() const
```

AST · строки 357–373

```
359 Объявляет — FFrameDependencyStructure Structure;
360 Записывает в Structure.NumDecodeTargets значение 3
361 Записывает в Structure.NumChains значение 3
362 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1, 2 }
363 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
364 Вызывает Templates.SetNum(6)
365 Вызывает Templates[0].SpatialLayerId(0).Dtis(TEXT("S--")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
366 Вызывает Templates[1].SpatialLayerId(0).Dtis(TEXT("SSS")).ChainDiff({ 0, 0, 0 })
367 Вызывает Templates[2].SpatialLayerId(1).Dtis(TEXT("-S-")).ChainDiff({ 1, 3, 2 }).FrameDiff({ 3 })
368 Вызывает Templates[3].SpatialLayerId(1).Dtis(TEXT("-SS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
369 Вызывает Templates[4].SpatialLayerId(2).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 3 }).FrameDiff({ 3 })
370 Вызывает Templates[5].SpatialLayerId(2).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
372 Возвращает Structure
```

<a id="sym-204644"></a>

## FScalabilityStructureL3T2Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 375 · function

```
FFrameDependencyStructure FScalabilityStructureL3T2Key::DependencyStructure() const
```

AST · строки 375–394

```
377 Объявляет — FFrameDependencyStructure Structure;
378 Записывает в Structure.NumDecodeTargets значение 6
379 Записывает в Structure.NumChains значение 3
380 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1, 2, 2 }
381 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
382 Вызывает Templates.SetNum(9)
383 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS----")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
384 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSS")).ChainDiff({ 0, 0, 0 })
385 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D----")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
386 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS--")).ChainDiff({ 1, 6, 5 }).FrameDiff({ 6 })
387 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SSSS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
388 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D--")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3 })
389 Вызывает Templates[6].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 6 }).FrameDiff({ 6 })
390 Вызывает Templates[7].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
391 Вызывает Templates[8].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-----D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3 })
393 Возвращает Structure
```

<a id="sym-204645"></a>

## FScalabilityStructureL3T3Key::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureKey.cpp, строка 396 · function

```
FFrameDependencyStructure FScalabilityStructureL3T3Key::DependencyStructure() const
```

AST · строки 396–421

```
398 Объявляет — FFrameDependencyStructure Structure;
399 Записывает в Structure.NumDecodeTargets значение 9
400 Записывает в Structure.NumChains значение 3
401 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1, 2, 2, 2 }
402 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
403 Вызывает Templates.SetNum(15)
404 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSSSSSSS")).ChainDiff({ 0, 0, 0 })
405 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS------")).ChainDiff({ 12, 11, 10 }).FrameDiff({ 12 })
406 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS------")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
407 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D------")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
408 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D------")).ChainDiff({ 9, 8, 7 }).FrameDiff({ 3 })
409 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSSSSS")).ChainDiff({ 1, 1, 1 }).FrameDiff({ 1 })
410 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS---")).ChainDiff({ 1, 12, 11 }).FrameDiff({ 12 })
411 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS---")).ChainDiff({ 7, 6, 5 }).FrameDiff({ 6 })
412 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D---")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3 })
413 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D---")).ChainDiff({ 10, 9, 8 }).FrameDiff({ 3 })
414 Вызывает Templates[10].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 1 }).FrameDiff({ 1 })
415 Вызывает Templates[11].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 12 }).FrameDiff({ 12 })
416 Вызывает Templates[12].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-------DS")).ChainDiff({ 8, 7, 6 }).FrameDiff({ 6 })
417 Вызывает Templates[13].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3 })
418 Вызывает Templates[14].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 11, 10, 9 }).FrameDiff({ 3 })
420 Возвращает Structure
```

<a id="sym-204646"></a>

## FScalabilityStructureL2T2KeyShift::FScalabilityStructureL2T2KeyShift

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 8 · function

```
FScalabilityStructureL2T2KeyShift::FScalabilityStructureL2T2KeyShift()
```

AST · строки 8–16

```
10 Вызывает ActiveDecodeTargets.Init(false, 32)
12 Цикл — for (uint8_t i = 0; i < 3; i++)
14   Записывает в ActiveDecodeTargets[i] значение true
```

<a id="sym-204647"></a>

## FScalabilityStructureL2T2KeyShift::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 18 · function

```
FScalableVideoController::FStreamLayersConfig FScalabilityStructureL2T2KeyShift::StreamConfig() const
```

AST · строки 18–26

```
20 Объявляет — FStreamLayersConfig Result;
21 Записывает в Result.NumSpatialLayers значение 2
22 Записывает в Result.NumTemporalLayers значение 2
23 Записывает в Result.ScalingFactors[0] значение { 1, 2 }
24 Записывает в Result.bUsesReferenceScaling значение true
25 Возвращает Result
```

<a id="sym-204648"></a>

## FScalabilityStructureL2T2KeyShift::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 28 · function

```
FFrameDependencyStructure FScalabilityStructureL2T2KeyShift::DependencyStructure() const
```

AST · строки 28–45

```
30 Объявляет — FFrameDependencyStructure Structure;
31 Записывает в Structure.NumDecodeTargets значение 4
32 Записывает в Structure.NumChains значение 2
33 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1 }
34 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
35 Вызывает Templates.SetNum(7)
36 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSSS")).ChainDiff({ 0, 0 })
37 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS--")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
38 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS--")).ChainDiff({ 4, 1 }).FrameDiff({ 4 })
39 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D--")).ChainDiff({ 2, 3 }).FrameDiff({ 2 })
40 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 1 }).FrameDiff({ 1 })
41 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 3, 4 }).FrameDiff({ 4 })
42 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D")).ChainDiff({ 1, 2 }).FrameDiff({ 2 })
44 Возвращает Structure
```

<a id="sym-204649"></a>

## FScalabilityStructureL2T2KeyShift::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 47 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureL2T2KeyShift::NextFrameConfig(bool bRestart)
```

AST · строки 47–113

```
49 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
50 Вызывает Configs.Reserve(2)
51 Если (bRestart)
53   Записывает в NextPattern значение EFramePattern::Key
58 Выбор ветви — switch (NextPattern)
60   Ветка EFramePattern::Key
61     Если (DecodeTargetIsActive(/*Sid=*/0, /*Tid=*/0))
63       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(0).TemporalLayerId(0).Update(0).Keyframe()
65     Если (DecodeTargetIsActive(/*Sid=*/1, /*Tid=*/0))
67       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
68       Вызывает Config.SpatialLayerId(1).TemporalLayerId(0).Update(1)
69       Если (DecodeTargetIsActive(/*Sid=*/0, /*Tid=*/0))
71         Вызывает Config.Reference(0)
73       Иначе
75         Вызывает Config.Keyframe()
78     Записывает в NextPattern значение EFramePattern::Delta0
79     Выходит из ближайшего цикла или switch — break;
80   Ветка EFramePattern::Delta0
81     Если (DecodeTargetIsActive(/*Sid=*/0, /*Tid=*/0))
83       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(0).TemporalLayerId(0).ReferenceAndUpdate(0)
85     Если (DecodeTargetIsActive(/*Sid=*/1, /*Tid=*/1))
87       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(1).TemporalLayerId(1).Reference(1)
89     Если (Configs.Num() == 0 && DecodeTargetIsActive(/*Sid=*/1, /*Tid=*/0))
91       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(1).TemporalLayerId(0).ReferenceAndUpdate(1)
93     Записывает в NextPattern значение EFramePattern::Delta1
94     Выходит из ближайшего цикла или switch — break;
95   Ветка EFramePattern::Delta1
96     Если (DecodeTargetIsActive(/*Sid=*/0, /*Tid=*/1))
98       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(0).TemporalLayerId(1).Reference(0)
100     Если (DecodeTargetIsActive(/*Sid=*/1, /*Tid=*/0))
102       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(1).TemporalLayerId(0).ReferenceAndUpdate(1)
104     Если (Configs.Num() == 0 && DecodeTargetIsActive(/*Sid=*/0, /*Tid=*/0))
106       Вызывает Configs.AddDefaulted_GetRef().SpatialLayerId(0).TemporalLayerId(0).ReferenceAndUpdate(0)
108     Записывает в NextPattern значение EFramePattern::Delta0
109     Выходит из ближайшего цикла или switch — break;
112 Возвращает Configs
```

<a id="sym-204650"></a>

## FScalabilityStructureL2T2KeyShift::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 115 · function

```
FGenericFrameInfo FScalabilityStructureL2T2KeyShift::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 115–147

```
117 Объявляет — FGenericFrameInfo FrameInfo;
119 Записывает в FrameInfo.SpatialId значение Config.GetSpatialId()
120 Записывает в FrameInfo.TemporalId значение Config.GetTemporalId()
121 Записывает в FrameInfo.EncoderBuffers значение Config.GetBuffers()
123 Вызывает FrameInfo.DecodeTargetIndications.Reserve(NumSpatialLayers * NumTemporalLayers)
124 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
126   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
128     Вызывает FrameInfo.DecodeTargetIndications.Add(Dti(Sid, Tid, Config))
132 Если (Config.GetIsKeyframe())
134   Записывает в FrameInfo.PartOfChain значение { true, true }
136 Иначе
136   Если (Config.GetTemporalId() == 0)
139     Записывает в FrameInfo.PartOfChain значение { Config.GetSpatialId() == 0, Config.GetSpatialId() == 1 }
141   Иначе
143     Записывает в FrameInfo.PartOfChain значение { false, false }
146 Возвращает FrameInfo
```

<a id="sym-204651"></a>

## FScalabilityStructureL2T2KeyShift::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 149 · function

```
void FScalabilityStructureL2T2KeyShift::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

AST · строки 149–164

```
151 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
154   Объявляет — bool bActive = Bitrates.GetBitrate(Sid, /*Tid=*/0) > 0;
155   Если (!DecodeTargetIsActive(Sid, /*Tid=*/0) && bActive)
158     Записывает в NextPattern значение EFramePattern::Key
161   Вызывает SetDecodeTargetIsActive(Sid, /*Tid=*/0, bActive)
162   Вызывает SetDecodeTargetIsActive(Sid, /*Tid=*/1, bActive && Bitrates.GetBitrate(Sid, /*Tid=*/1) > 0)
```

<a id="sym-204652"></a>

## FScalabilityStructureL2T2KeyShift::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureL2T2KeyShift.cpp, строка 166 · function

```
EDecodeTargetIndication FScalabilityStructureL2T2KeyShift::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 166–182

```
168 Если (Config.GetIsKeyframe())
170   Возвращает Sid < Config.GetSpatialId() ? EDecodeTargetIndication::NotPresent : EDecodeTargetIndication::Switch
173 Если (Sid != Config.GetSpatialId() || Tid < Config.GetTemporalId())
175   Возвращает EDecodeTargetIndication::NotPresent
177 Если (Tid == Config.GetTemporalId() && Tid > 0)
179   Возвращает EDecodeTargetIndication::Discardable
181 Возвращает EDecodeTargetIndication::Switch
```

<a id="sym-204653"></a>

## FScalabilityStructureSimulcast::FScalabilityStructureSimulcast

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 8 · function

```
FScalabilityStructureSimulcast::FScalabilityStructureSimulcast(int NumSpatialLayers,int NumTemporalLayers,FIntFraction ResolutionFactor)
```

AST · строки 8–23

```
9 Инициализирует — : NumSpatialLayers(NumSpatialLayers) , NumTemporalLayers(NumTemporalLayers) , ResolutionFactor(ResolutionFactor) , CanReferenceT0FrameForSpatialId(false, MaxNumSpatialLayers) , CanReferenceT1FrameForSpatialId(false, MaxNumSpatialLayers)
15 Вызывает ActiveDecodeTargets.Init(false, 32)
17 Объявляет — uint32_t Val = (uint32_t{ 1 } << (NumSpatialLayers * NumTemporalLayers)) - 1;
19 Цикл — for (uint8_t i = 0; i < 32; i++)
21   Записывает в ActiveDecodeTargets[i] значение (Val >> i) & 1
```

<a id="sym-204654"></a>

## FScalabilityStructureSimulcast::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 25 · function

```
FScalableVideoController::FStreamLayersConfig FScalabilityStructureSimulcast::StreamConfig() const
```

AST · строки 25–37

```
27 Объявляет — FStreamLayersConfig Result;
28 Записывает в Result.NumSpatialLayers значение NumSpatialLayers
29 Записывает в Result.NumTemporalLayers значение NumTemporalLayers
30 Записывает в Result.ScalingFactors[NumSpatialLayers - 1] значение { 1, 1 }
31 Цикл — for (int Sid = NumSpatialLayers - 1; Sid > 0; --Sid)
33   Записывает в Result.ScalingFactors[Sid - 1] значение { ResolutionFactor.Num * Result.ScalingFactors[Sid].Num, ResolutionFactor.Den * Result.ScalingFactors[Sid].Den }
35 Записывает в Result.bUsesReferenceScaling значение false
36 Возвращает Result
```

<a id="sym-204655"></a>

## FScalabilityStructureSimulcast::TemporalLayerIsActive

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 39 · function

```
bool FScalabilityStructureSimulcast::TemporalLayerIsActive(int Tid) const
```

AST · строки 39–53

```
41 Если (Tid >= NumTemporalLayers)
43   Возвращает false
45 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
47   Если (DecodeTargetIsActive(Sid, Tid))
49     Возвращает true
52 Возвращает false
```

<a id="sym-204656"></a>

## FScalabilityStructureSimulcast::Dti

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 55 · function

```
EDecodeTargetIndication FScalabilityStructureSimulcast::Dti(int Sid,int Tid,const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 55–71

```
57 Если (Sid != Config.GetSpatialId() || Tid < Config.GetTemporalId())
59   Возвращает EDecodeTargetIndication::NotPresent
61 Если (Tid == 0)
63   Возвращает EDecodeTargetIndication::Switch
65 Если (Tid == Config.GetTemporalId())
67   Возвращает EDecodeTargetIndication::Discardable
70 Возвращает EDecodeTargetIndication::Switch
```

<a id="sym-204657"></a>

## FScalabilityStructureSimulcast::NextPattern

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 73 · function

```
FScalabilityStructureSimulcast::EFramePattern FScalabilityStructureSimulcast::NextPattern() const
```

AST · строки 73–106

```
75 Выбор ветви — switch (LastPattern)
77   Ветка EFramePattern::None
78   Ветка EFramePattern::DeltaT2B
79     Возвращает EFramePattern::DeltaT0
80   Ветка EFramePattern::DeltaT2A
81     Если (TemporalLayerIsActive(1))
83       Возвращает EFramePattern::DeltaT1
85     Возвращает EFramePattern::DeltaT0
86   Ветка EFramePattern::DeltaT1
87     Если (TemporalLayerIsActive(2))
89       Возвращает EFramePattern::DeltaT2B
91     Возвращает EFramePattern::DeltaT0
92   Ветка EFramePattern::DeltaT0
93     Если (TemporalLayerIsActive(2))
95       Возвращает EFramePattern::DeltaT2A
97     Если (TemporalLayerIsActive(1))
99       Возвращает EFramePattern::DeltaT1
101     Возвращает EFramePattern::DeltaT0
104 Вызывает unimplemented()
105 Возвращает EFramePattern::DeltaT0
```

<a id="sym-204658"></a>

## FScalabilityStructureSimulcast::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 108 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalabilityStructureSimulcast::NextFrameConfig(bool bRestart)
```

AST · строки 108–196

```
110 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Configs;
111 Если (ActiveDecodeTargets.Find(true) == INDEX_NONE)
113   Записывает в LastPattern значение EFramePattern::None
114   Возвращает Configs
116 Вызывает Configs.Reserve(NumSpatialLayers)
118 Если (LastPattern == EFramePattern::None || bRestart)
120   Вызывает CanReferenceT0FrameForSpatialId.Init(false, MaxNumSpatialLayers)
121   Записывает в LastPattern значение EFramePattern::None
123 Объявляет — EFramePattern CurrentPattern = NextPattern();
125 Выбор ветви — switch (CurrentPattern)
127   Ветка EFramePattern::DeltaT0
129     Вызывает CanReferenceT1FrameForSpatialId.Init(false, MaxNumSpatialLayers)
130     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
132       Если (!DecodeTargetIsActive(Sid, /*Tid=*/0))
136         Записывает в CanReferenceT0FrameForSpatialId[Sid] значение false
137         Переходит к следующей итерации — continue;
139       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
140       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(0)
142       Если (CanReferenceT0FrameForSpatialId[Sid])
144         Вызывает Config.ReferenceAndUpdate(BufferIndex(Sid, /*Tid=*/0))
146       Иначе
148         Вызывает Config.Keyframe().Update(BufferIndex(Sid, /*Tid=*/0))
150       Записывает в CanReferenceT0FrameForSpatialId[Sid] значение true
152     Выходит из ближайшего цикла или switch — break;
153   Ветка EFramePattern::DeltaT1
154     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
156       Если (!DecodeTargetIsActive(Sid, /*Tid=*/1) || !CanReferenceT0FrameForSpatialId[Sid])
158         Переходит к следующей итерации — continue;
161       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
162       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(1).Reference(BufferIndex(Sid, /*Tid=*/0))
164       Если (NumTemporalLayers > 2)
166         Вызывает Config.Update(BufferIndex(Sid, /*Tid=*/1))
169     Выходит из ближайшего цикла или switch — break;
170   Ветка EFramePattern::DeltaT2A
171   Ветка EFramePattern::DeltaT2B
172     Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
174       Если (!DecodeTargetIsActive(Sid, /*Tid=*/2) || !CanReferenceT0FrameForSpatialId[Sid])
176         Переходит к следующей итерации — continue;
178       Объявляет — FScalableVideoController::FLayerFrameConfig& Config = Configs.AddDefaulted_GetRef();
179       Вызывает Config.Id(CurrentPattern).SpatialLayerId(Sid).TemporalLayerId(2)
180       Если (CanReferenceT1FrameForSpatialId[Sid])
182         Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/1))
184       Иначе
186         Вызывает Config.Reference(BufferIndex(Sid, /*Tid=*/0))
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EFramePattern::None
191     Вызывает checkNoEntry()
192     Выходит из ближайшего цикла или switch — break;
195 Возвращает Configs
```

<a id="sym-204659"></a>

## FScalabilityStructureSimulcast::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 198 · function

```
FGenericFrameInfo FScalabilityStructureSimulcast::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 198–230

```
200 Записывает в LastPattern значение static_cast<EFramePattern>(Config.GetId())
201 Если (Config.GetTemporalId() == 1)
203   Записывает в CanReferenceT1FrameForSpatialId[Config.GetSpatialId()] значение true
206 Объявляет — FGenericFrameInfo FrameInfo;
208 Записывает в FrameInfo.SpatialId значение Config.GetSpatialId()
209 Записывает в FrameInfo.TemporalId значение Config.GetTemporalId()
210 Записывает в FrameInfo.EncoderBuffers значение Config.GetBuffers()
212 Вызывает FrameInfo.DecodeTargetIndications.Reserve(NumSpatialLayers * NumTemporalLayers)
213 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
215   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
217     Вызывает FrameInfo.DecodeTargetIndications.Add(Dti(Sid, Tid, Config))
221 Вызывает FrameInfo.PartOfChain.Init(false, NumSpatialLayers)
223 Если (Config.GetTemporalId() == 0)
225   Записывает в FrameInfo.PartOfChain[Config.GetSpatialId()] значение true
227 Записывает в FrameInfo.ActiveDecodeTargets значение ActiveDecodeTargets
229 Возвращает FrameInfo
```

<a id="sym-204660"></a>

## FScalabilityStructureSimulcast::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 232 · function

```
void FScalabilityStructureSimulcast::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

AST · строки 232–245

```
234 Цикл — for (int Sid = 0; Sid < NumSpatialLayers; ++Sid)
237   Объявляет — bool bActive = true;
238   Цикл — for (int Tid = 0; Tid < NumTemporalLayers; ++Tid)
241     Записывает в bActive значение bActive && Bitrates.GetBitrate(Sid, Tid) > 0
242     Вызывает SetDecodeTargetIsActive(Sid, Tid, bActive)
```

<a id="sym-204661"></a>

## FScalabilityStructureS2T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 247 · function

```
FFrameDependencyStructure FScalabilityStructureS2T1::DependencyStructure() const
```

AST · строки 247–261

```
249 Объявляет — FFrameDependencyStructure Structure;
250 Записывает в Structure.NumDecodeTargets значение 2
251 Записывает в Structure.NumChains значение 2
252 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1 }
253 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
254 Вызывает Templates.SetNum(4)
255 Вызывает Templates[0].SpatialLayerId(0).Dtis(TEXT("S-")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
256 Вызывает Templates[1].SpatialLayerId(0).Dtis(TEXT("S-")).ChainDiff({ 0, 0 })
257 Вызывает Templates[2].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 2 }).FrameDiff({ 2 })
258 Вызывает Templates[3].SpatialLayerId(1).Dtis(TEXT("-S")).ChainDiff({ 1, 0 })
260 Возвращает Structure
```

<a id="sym-204662"></a>

## FScalabilityStructureS2T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 263 · function

```
FFrameDependencyStructure FScalabilityStructureS2T2::DependencyStructure() const
```

AST · строки 263–279

```
265 Объявляет — FFrameDependencyStructure Structure;
266 Записывает в Structure.NumDecodeTargets значение 4
267 Записывает в Structure.NumChains значение 2
268 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1 }
269 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
270 Вызывает Templates.SetNum(6)
271 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS--")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
272 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS--")).ChainDiff({ 0, 0 })
273 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D--")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
274 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 4 }).FrameDiff({ 4 })
275 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS")).ChainDiff({ 1, 0 })
276 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D")).ChainDiff({ 3, 2 }).FrameDiff({ 2 })
278 Возвращает Structure
```

<a id="sym-204663"></a>

## FScalabilityStructureS2T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 281 · function

```
FFrameDependencyStructure FScalabilityStructureS2T3::DependencyStructure() const
```

AST · строки 281–301

```
283 Объявляет — FFrameDependencyStructure Structure;
284 Записывает в Structure.NumDecodeTargets значение 6
285 Записывает в Structure.NumChains значение 2
286 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1 }
287 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
288 Вызывает Templates.SetNum(10)
289 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS---")).ChainDiff({ 8, 7 }).FrameDiff({ 8 })
290 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS---")).ChainDiff({ 0, 0 })
291 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS---")).ChainDiff({ 4, 3 }).FrameDiff({ 4 })
292 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D---")).ChainDiff({ 2, 1 }).FrameDiff({ 2 })
293 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D---")).ChainDiff({ 6, 5 }).FrameDiff({ 2 })
294 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 8 }).FrameDiff({ 8 })
295 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS")).ChainDiff({ 1, 0 })
296 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS")).ChainDiff({ 5, 4 }).FrameDiff({ 4 })
297 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 3, 2 }).FrameDiff({ 2 })
298 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D")).ChainDiff({ 7, 6 }).FrameDiff({ 2 })
300 Возвращает Structure
```

<a id="sym-204664"></a>

## FScalabilityStructureS3T1::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 303 · function

```
FFrameDependencyStructure FScalabilityStructureS3T1::DependencyStructure() const
```

AST · строки 303–319

```
305 Объявляет — FFrameDependencyStructure Structure;
306 Записывает в Structure.NumDecodeTargets значение 3
307 Записывает в Structure.NumChains значение 3
308 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 1, 2 }
309 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
310 Вызывает Templates.SetNum(6)
311 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("S--")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
312 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("S--")).ChainDiff({ 0, 0, 0 })
313 Вызывает Templates[2].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("-S-")).ChainDiff({ 1, 3, 2 }).FrameDiff({ 3 })
314 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("-S-")).ChainDiff({ 1, 0, 0 })
315 Вызывает Templates[4].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 3 }).FrameDiff({ 3 })
316 Вызывает Templates[5].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("--S")).ChainDiff({ 2, 1, 0 })
318 Возвращает Structure
```

<a id="sym-204665"></a>

## FScalabilityStructureS3T2::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 321 · function

```
FFrameDependencyStructure FScalabilityStructureS3T2::DependencyStructure() const
```

AST · строки 321–340

```
323 Объявляет — FFrameDependencyStructure Structure;
324 Записывает в Structure.NumDecodeTargets значение 6
325 Записывает в Structure.NumChains значение 3
326 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 1, 1, 2, 2 }
327 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
328 Вызывает Templates.SetNum(9)
329 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS----")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
330 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SS----")).ChainDiff({ 0, 0, 0 })
331 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-D----")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
332 Вызывает Templates[3].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS--")).ChainDiff({ 1, 6, 5 }).FrameDiff({ 6 })
333 Вызывает Templates[4].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("--SS--")).ChainDiff({ 1, 0, 0 })
334 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("---D--")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3 })
335 Вызывает Templates[6].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 6 }).FrameDiff({ 6 })
336 Вызывает Templates[7].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("----SS")).ChainDiff({ 2, 1, 0 })
337 Вызывает Templates[8].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-----D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3 })
339 Возвращает Structure
```

<a id="sym-204666"></a>

## FScalabilityStructureS3T3::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalabilityStructureSimulcast.cpp, строка 342 · function

```
FFrameDependencyStructure FScalabilityStructureS3T3::DependencyStructure() const
```

AST · строки 342–367

```
344 Объявляет — FFrameDependencyStructure Structure;
345 Записывает в Structure.NumDecodeTargets значение 9
346 Записывает в Structure.NumChains значение 3
347 Записывает в Structure.DecodeTargetProtectedByChain значение { 0, 0, 0, 1, 1, 1, 2, 2, 2 }
348 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
349 Вызывает Templates.SetNum(15)
350 Вызывает Templates[0].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS------")).ChainDiff({ 12, 11, 10 }).FrameDiff({ 12 })
351 Вызывает Templates[1].SpatialLayerId(0).TemporalLayerId(0).Dtis(TEXT("SSS------")).ChainDiff({ 0, 0, 0 })
352 Вызывает Templates[2].SpatialLayerId(0).TemporalLayerId(1).Dtis(TEXT("-DS------")).ChainDiff({ 6, 5, 4 }).FrameDiff({ 6 })
353 Вызывает Templates[3].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D------")).ChainDiff({ 3, 2, 1 }).FrameDiff({ 3 })
354 Вызывает Templates[4].SpatialLayerId(0).TemporalLayerId(2).Dtis(TEXT("--D------")).ChainDiff({ 9, 8, 7 }).FrameDiff({ 3 })
355 Вызывает Templates[5].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS---")).ChainDiff({ 1, 12, 11 }).FrameDiff({ 12 })
356 Вызывает Templates[6].SpatialLayerId(1).TemporalLayerId(0).Dtis(TEXT("---SSS---")).ChainDiff({ 1, 0, 0 })
357 Вызывает Templates[7].SpatialLayerId(1).TemporalLayerId(1).Dtis(TEXT("----DS---")).ChainDiff({ 7, 6, 5 }).FrameDiff({ 6 })
358 Вызывает Templates[8].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D---")).ChainDiff({ 4, 3, 2 }).FrameDiff({ 3 })
359 Вызывает Templates[9].SpatialLayerId(1).TemporalLayerId(2).Dtis(TEXT("-----D---")).ChainDiff({ 10, 9, 8 }).FrameDiff({ 3 })
360 Вызывает Templates[10].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 12 }).FrameDiff({ 12 })
361 Вызывает Templates[11].SpatialLayerId(2).TemporalLayerId(0).Dtis(TEXT("------SSS")).ChainDiff({ 2, 1, 0 })
362 Вызывает Templates[12].SpatialLayerId(2).TemporalLayerId(1).Dtis(TEXT("-------DS")).ChainDiff({ 8, 7, 6 }).FrameDiff({ 6 })
363 Вызывает Templates[13].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 5, 4, 3 }).FrameDiff({ 3 })
364 Вызывает Templates[14].SpatialLayerId(2).TemporalLayerId(2).Dtis(TEXT("--------D")).ChainDiff({ 11, 10, 9 }).FrameDiff({ 3 })
366 Возвращает Structure
```

<a id="sym-204667"></a>

## FScalableVideoController::FLayerFrameConfig::Id

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 5 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Id(int Value)
```

Границы Ctags · строки 5–9

```
7 Записывает в LayerId значение Value
8 Возвращает *this
```

<a id="sym-204668"></a>

## FScalableVideoController::FLayerFrameConfig::Keyframe

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 11 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Keyframe()
```

Границы Ctags · строки 11–15

```
13 Записывает в bIsKeyFrame значение true
14 Возвращает *this
```

<a id="sym-204669"></a>

## FScalableVideoController::FLayerFrameConfig::SpatialLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 17 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::SpatialLayerId(int Value)
```

Границы Ctags · строки 17–21

```
19 Записывает в SpatialId значение Value
20 Возвращает *this
```

<a id="sym-204670"></a>

## FScalableVideoController::FLayerFrameConfig::TemporalLayerId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 23 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::TemporalLayerId(int Value)
```

Границы Ctags · строки 23–27

```
25 Записывает в TemporalId значение Value
26 Возвращает *this
```

<a id="sym-204671"></a>

## FScalableVideoController::FLayerFrameConfig::Reference

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 29 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Reference(int BufferId)
```

Границы Ctags · строки 29–33

```
31 Вызывает Buffers.Add({ BufferId, /*referenced=*/true, /*updated=*/false })
32 Возвращает *this
```

<a id="sym-204672"></a>

## FScalableVideoController::FLayerFrameConfig::Update

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 35 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::Update(int BufferId)
```

Границы Ctags · строки 35–39

```
37 Вызывает Buffers.Add({ BufferId, /*referenced=*/false, /*updated=*/true })
38 Возвращает *this
```

<a id="sym-204673"></a>

## FScalableVideoController::FLayerFrameConfig::ReferenceAndUpdate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 41 · function

```
FScalableVideoController::FLayerFrameConfig & FScalableVideoController::FLayerFrameConfig::ReferenceAndUpdate(int BufferId)
```

Границы Ctags · строки 41–45

```
43 Вызывает Buffers.Add(FCodecBufferUsage{ BufferId, /*referenced=*/true, /*updated=*/true })
44 Возвращает *this
```

<a id="sym-204674"></a>

## FScalableVideoController::FLayerFrameConfig::GetId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 47 · function

```
int FScalableVideoController::FLayerFrameConfig::GetId() const
```

Границы Ctags · строки 47–50

```
49 Возвращает LayerId
```

<a id="sym-204675"></a>

## FScalableVideoController::FLayerFrameConfig::GetIsKeyframe

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 52 · function

```
bool FScalableVideoController::FLayerFrameConfig::GetIsKeyframe() const
```

Границы Ctags · строки 52–55

```
54 Возвращает bIsKeyFrame
```

<a id="sym-204676"></a>

## FScalableVideoController::FLayerFrameConfig::GetSpatialId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 57 · function

```
int FScalableVideoController::FLayerFrameConfig::GetSpatialId() const
```

Границы Ctags · строки 57–60

```
59 Возвращает SpatialId
```

<a id="sym-204677"></a>

## FScalableVideoController::FLayerFrameConfig::GetTemporalId

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 62 · function

```
int FScalableVideoController::FLayerFrameConfig::GetTemporalId() const
```

Границы Ctags · строки 62–65

```
64 Возвращает TemporalId
```

<a id="sym-204678"></a>

## FScalableVideoController::FLayerFrameConfig::GetBuffers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoController.cpp, строка 67 · function

```
const TArray<FCodecBufferUsage> & FScalableVideoController::FLayerFrameConfig::GetBuffers() const
```

Границы Ctags · строки 67–70

```
69 Возвращает Buffers
```

<a id="sym-204679"></a>

## FScalableVideoControllerNoLayering::StreamConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoControllerNoLayering.cpp, строка 5 · function

```
FScalableVideoController::FStreamLayersConfig FScalableVideoControllerNoLayering::StreamConfig() const
```

AST · строки 5–12

```
7 Объявляет — FScalableVideoController::FStreamLayersConfig Result;
8 Записывает в Result.NumSpatialLayers значение 1
9 Записывает в Result.NumTemporalLayers значение 1
10 Записывает в Result.bUsesReferenceScaling значение false
11 Возвращает Result
```

<a id="sym-204680"></a>

## FScalableVideoControllerNoLayering::DependencyStructure

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoControllerNoLayering.cpp, строка 14 · function

```
FFrameDependencyStructure FScalableVideoControllerNoLayering::DependencyStructure() const
```

AST · строки 14–27

```
16 Объявляет — FFrameDependencyStructure Structure;
17 Записывает в Structure.NumDecodeTargets значение 1
18 Записывает в Structure.NumChains значение 1
19 Записывает в Structure.DecodeTargetProtectedByChain значение { 0 }
21 Объявляет — TArray<FFrameDependencyTemplate>& Templates = Structure.Templates;
22 Вызывает Templates.SetNum(2)
23 Вызывает Templates[0].Dtis(TEXT("S")).ChainDiff({ 0 })
24 Вызывает Templates[1].Dtis(TEXT("S")).ChainDiff({ 1 }).FrameDiff({ 1 })
26 Возвращает Structure
```

<a id="sym-204681"></a>

## FScalableVideoControllerNoLayering::NextFrameConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoControllerNoLayering.cpp, строка 29 · function

```
TArray<FScalableVideoController::FLayerFrameConfig> FScalableVideoControllerNoLayering::NextFrameConfig(bool bRestart)
```

AST · строки 29–48

```
31 Если (!bEnabled)
33   Возвращает {}
36 Объявляет — TArray<FScalableVideoController::FLayerFrameConfig> Result;
37 Вызывает Result.AddDefaulted(1)
38 Если (bRestart || bStart)
40   Вызывает Result[0].Id(0).Keyframe().Update(0)
42 Иначе
44   Вызывает Result[0].Id(0).ReferenceAndUpdate(0)
46 Записывает в bStart значение false
47 Возвращает Result
```

<a id="sym-204682"></a>

## FScalableVideoControllerNoLayering::OnEncodeDone

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoControllerNoLayering.cpp, строка 50 · function

```
FGenericFrameInfo FScalableVideoControllerNoLayering::OnEncodeDone(const FScalableVideoController::FLayerFrameConfig & Config)
```

AST · строки 50–66

```
52 Объявляет — FGenericFrameInfo FrameInfo;
54 Записывает в FrameInfo.EncoderBuffers значение Config.GetBuffers()
55 Если (Config.GetIsKeyframe())
57   Цикл — for (uint64_t i = 0; i < FrameInfo.EncoderBuffers.Num(); i++)
59     Записывает в FrameInfo.EncoderBuffers[i].bReferenced значение false
62 Записывает в FrameInfo.DecodeTargetIndications значение { EDecodeTargetIndication::Switch }
63 Записывает в FrameInfo.PartOfChain значение { true }
65 Возвращает FrameInfo
```

<a id="sym-204683"></a>

## FScalableVideoControllerNoLayering::OnRatesUpdated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/ScalableVideoControllerNoLayering.cpp, строка 68 · function

```
void FScalableVideoControllerNoLayering::OnRatesUpdated(const FVideoBitrateAllocation & Bitrates)
```

AST · строки 68–71

```
70 Записывает в bEnabled значение Bitrates.GetBitrate(0, 0) > 0
```

<a id="sym-204684"></a>

## GetActiveSpatialLayers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 17 · function

```
FActiveSpatialLayers GetActiveSpatialLayers(const FVideoEncoderConfig & Config,size_t NumSpatialLayers)
```

AST · строки 17–39

```
19 Объявляет — FActiveSpatialLayers Active;
20 Цикл — for (Active.First = 0; Active.First < NumSpatialLayers; ++Active.First)
22   Если (Config.SpatialLayers[Active.First].bActive)
24     Выходит из ближайшего цикла или switch — break;
28 Объявляет — size_t LastActiveLayer = Active.First;
29 Цикл — for (; LastActiveLayer < NumSpatialLayers; ++LastActiveLayer)
31   Если (!Config.SpatialLayers[LastActiveLayer].bActive)
33     Выходит из ближайшего цикла или switch — break;
36 Записывает в Active.Num значение LastActiveLayer - Active.First
38 Возвращает Active
```

<a id="sym-204685"></a>

## AdjustAndVerify

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 41 · function

```
TArray<uint32> AdjustAndVerify(const FVideoEncoderConfig & Config,size_t FirstActiveLayer,const TArray<uint32> & SpatialLayerRates)
```

AST · строки 41–77

```
43 Объявляет — TArray<uint32> AdjustedSpatialLayerRates;
46 Объявляет — uint32 ExcessRate = 0.f;
47 Цикл — for (size_t sl_idx = 0; sl_idx < SpatialLayerRates.Num(); ++sl_idx)
49   Объявляет — uint32 MinRate = Config.SpatialLayers[FirstActiveLayer + sl_idx].MinBitrate * 1000;
50   Объявляет — uint32 MaxRate = Config.SpatialLayers[FirstActiveLayer + sl_idx].MaxBitrate * 1000;
52   Объявляет — uint32 LayerRate = SpatialLayerRates[sl_idx] + ExcessRate;
53   Если (LayerRate < MinRate)
57     Если (SpatialLayerRates.Num() == 1)
59       Возвращает SpatialLayerRates
61     Возвращает AdjustedSpatialLayerRates
64   Если (LayerRate <= MaxRate)
66     Записывает в ExcessRate значение 0.f
67     Вызывает AdjustedSpatialLayerRates.Add(LayerRate)
69   Иначе
71     Записывает в ExcessRate значение LayerRate - MaxRate
72     Вызывает AdjustedSpatialLayerRates.Add(MaxRate)
76 Возвращает AdjustedSpatialLayerRates
```

<a id="sym-204686"></a>

## SplitBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 79 · function

```
TArray<uint32> SplitBitrate(size_t NumLayers,uint32 TotalBitrateBps,float RateScalingFactor)
```

AST · строки 79–110

```
81 Объявляет — TArray<uint32> Bitrates;
83 Объявляет — double Denominator = 0.0;
84 Цикл — for (size_t LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
86   Обновляет Denominator операцией += с FMath::Pow(RateScalingFactor, LayerIdx)
89 Объявляет — double Numerator = FMath::Pow(RateScalingFactor, NumLayers - 1);
90 Цикл — for (size_t LayerIdx = 0; LayerIdx < NumLayers; ++LayerIdx)
92   Вызывает Bitrates.Add(Numerator * TotalBitrateBps / Denominator)
93   Обновляет Numerator операцией /= с RateScalingFactor
96 Объявляет — const uint32 Sum = Algo::Accumulate(Bitrates, 0.f);
100 Если (TotalBitrateBps > Sum)
102   Обновляет Bitrates.Last() операцией += с TotalBitrateBps - Sum
104 Иначе
104   Если (TotalBitrateBps < Sum)
106     Обновляет Bitrates.Last() операцией -= с Sum - TotalBitrateBps
109 Возвращает Bitrates
```

<a id="sym-204687"></a>

## FindLayerTogglingThreshold

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 114 · function

```
uint32 FindLayerTogglingThreshold(const FVideoEncoderConfig & Config,size_t FirstActiveLayer,size_t NumActiveLayers)
```

AST · строки 114–149

```
116 Если (NumActiveLayers == 1)
118   Возвращает Config.SpatialLayers[0].MinBitrate * 1000
121 Объявляет — uint32 LowerBound = 0;
122 Объявляет — uint32 UpperBound = 0;
123 Если (NumActiveLayers > 1)
125   Цикл — for (size_t i = 0; i < NumActiveLayers - 1; ++i)
127     Обновляет LowerBound операцией += с Config.SpatialLayers[FirstActiveLayer + i].MinBitrate * 1000
128     Обновляет UpperBound операцией += с Config.SpatialLayers[FirstActiveLayer + i].MaxBitrate * 1000
131 Обновляет UpperBound операцией += с Config.SpatialLayers[FirstActiveLayer + NumActiveLayers - 1].MinBitrate * 1000
136 Цикл с условием — while (UpperBound - LowerBound > 1.f)
138   Объявляет — uint32 TryRate = (LowerBound + UpperBound) / 2;
139   Если (AdjustAndVerify(Config, FirstActiveLayer, SplitBitrate(NumActiveLayers, TryRate, SpatialLayeringRateScalingFactor)).Num() == NumActiveLayers)
141     Записывает в UpperBound значение TryRate
143   Иначе
145     Записывает в LowerBound значение TryRate
148 Возвращает UpperBound
```

<a id="sym-204688"></a>

## FVideoBitrateAllocatorSVC::GetNumLayers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 151 · function

```
FVideoBitrateAllocatorSVC::FNumLayers FVideoBitrateAllocatorSVC::GetNumLayers(const FVideoEncoderConfig & Config)
```

AST · строки 151–175

```
153 Объявляет — FNumLayers Layers;
154 Если (Config.ScalabilityMode != EScalabilityMode::None)
156   Если (TUniquePtr<FScalableVideoController> Structure = CreateScalabilityStructure(Config.ScalabilityMode))
158     Объявляет — FScalableVideoController::FStreamLayersConfig StreamConfig = Structure->StreamConfig();
159     Записывает в Layers.Spatial значение StreamConfig.NumSpatialLayers
160     Записывает в Layers.Temporal значение StreamConfig.NumTemporalLayers
161     Возвращает Layers
165 Если (Config.Codec == EVideoCodec::VP9)
167   Записывает в Layers.Spatial значение Config.NumberOfSpatialLayers
168   Записывает в Layers.Temporal значение Config.NumberOfTemporalLayers
169   Возвращает Layers
172 Записывает в Layers.Spatial значение 1
173 Записывает в Layers.Temporal значение 1
174 Возвращает Layers
```

<a id="sym-204689"></a>

## FVideoBitrateAllocatorSVC::FVideoBitrateAllocatorSVC

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 177 · function

```
FVideoBitrateAllocatorSVC::FVideoBitrateAllocatorSVC(const FVideoEncoderConfig & Config)
```

AST · строки 177–195

```
178 Инициализирует — : Config(Config), NumLayers(GetNumLayers(Config)), CumulativeLayerStartBitrates(GetLayerStartBitrates(Config)), LastActiveLayerCount(0)
180 Вызывает check(NumLayers.Spatial > 0)
181 Вызывает check(NumLayers.Spatial <= 5)
182 Вызывает check(NumLayers.Temporal > 0)
183 Вызывает check(NumLayers.Temporal <= 3)
184 Цикл — for (size_t LayerIdx = 0; LayerIdx < NumLayers.Spatial; ++LayerIdx)
187   Если (Config.SpatialLayers[LayerIdx].bActive)
189     Вызывает check(Config.SpatialLayers[LayerIdx].MaxBitrate > 0)
190     Вызывает check(Config.SpatialLayers[LayerIdx].MaxBitrate >= Config.SpatialLayers[LayerIdx].MinBitrate)
191     Вызывает check(Config.SpatialLayers[LayerIdx].TargetBitrate >= Config.SpatialLayers[LayerIdx].MinBitrate)
192     Вызывает check(Config.SpatialLayers[LayerIdx].MaxBitrate >= Config.SpatialLayers[LayerIdx].TargetBitrate)
```

<a id="sym-204690"></a>

## FVideoBitrateAllocatorSVC::Allocate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 197 · function

```
FVideoBitrateAllocation FVideoBitrateAllocatorSVC::Allocate(FVideoBitrateAllocationParameters Parameters)
```

AST · строки 197–223

```
199 Объявляет — uint32 TotalBitrateBps = Parameters.TotalBitrateBps;
200 Если (Config.MaxBitrate != 0)
202   Записывает в TotalBitrateBps значение FMath::Min<uint32>(TotalBitrateBps, Config.MaxBitrate * 1000)
205 Если (Config.SpatialLayers[0].TargetBitrate == 0)
209   Объявляет — FVideoBitrateAllocation BitrateAllocation;
210   Вызывает BitrateAllocation.SetBitrate(0, 0, TotalBitrateBps)
211   Возвращает BitrateAllocation
214 Объявляет — const FActiveSpatialLayers ActiveLayers = GetActiveSpatialLayers(Config, NumLayers.Spatial);
215 Объявляет — size_t NumSpatialLayers = ActiveLayers.Num;
217 Записывает в NumSpatialLayers значение FindNumEnabledLayers(Parameters.TotalBitrateBps)
218 Записывает в LastActiveLayerCount значение NumSpatialLayers
220 Объявляет — FVideoBitrateAllocation Allocation = GetAllocationNormalVideo(TotalBitrateBps, ActiveLayers.First, NumSpatialLayers);
221 Вызывает Allocation.SetBwLimited(NumSpatialLayers < ActiveLayers.Num)
222 Возвращает Allocation
```

<a id="sym-204691"></a>

## FVideoBitrateAllocatorSVC::GetAllocationNormalVideo

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 225 · function

```
FVideoBitrateAllocation FVideoBitrateAllocatorSVC::GetAllocationNormalVideo(uint32 TotalBitrateBps,size_t FirstActiveLayer,size_t NumSpatialLayers) const
```

AST · строки 225–274

```
227 Объявляет — TArray<uint32> SpatialLayerRates;
228 Если (NumSpatialLayers == 0)
232   Записывает в NumSpatialLayers значение 1
233   Вызывает SpatialLayerRates.Add(TotalBitrateBps)
235 Иначе
237   Записывает в SpatialLayerRates значение AdjustAndVerify(Config, FirstActiveLayer, SplitBitrate(NumSpatialLayers, TotalBitrateBps, SpatialLayeringRateScalingFactor))
238   Вызывает check(SpatialLayerRates.Num() == NumSpatialLayers)
241 Объявляет — FVideoBitrateAllocation BitrateAllocation;
243 Цикл — for (size_t sl_idx = 0; sl_idx < NumSpatialLayers; ++sl_idx)
245   Объявляет — TArray<uint32> TemporalLayerRates = SplitBitrate(NumLayers.Temporal, SpatialLayerRates[sl_idx], TemporalLayeringRateScalingFactor);
250   Если (NumLayers.Temporal == 1)
252     Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 0, TemporalLayerRates[0])
254   Иначе
254     Если (NumLayers.Temporal == 2)
256       Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 0, TemporalLayerRates[1])
257       Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 1, TemporalLayerRates[0])
259     Иначе
261       Вызывает check(NumLayers.Temporal == 3)
267       Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 0, TemporalLayerRates[2])
268       Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 1, TemporalLayerRates[0])
269       Вызывает BitrateAllocation.SetBitrate(sl_idx + FirstActiveLayer, 2, TemporalLayerRates[1])
273 Возвращает BitrateAllocation
```

<a id="sym-204692"></a>

## FVideoBitrateAllocatorSVC::FindNumEnabledLayers

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 276 · function

```
size_t FVideoBitrateAllocatorSVC::FindNumEnabledLayers(uint32 TargetRate) const
```

AST · строки 276–298

```
278 Если (CumulativeLayerStartBitrates.IsEmpty())
280   Возвращает 0
283 Объявляет — size_t NumEnabledLayers = 0;
284 Перебор — for (uint32 StartRate : CumulativeLayerStartBitrates)
287   Если (NumEnabledLayers == 0 || StartRate <= TargetRate)
289     Операция — ++NumEnabledLayers
291   Иначе
293     Выходит из ближайшего цикла или switch — break;
297 Возвращает NumEnabledLayers
```

<a id="sym-204693"></a>

## FVideoBitrateAllocatorSVC::GetMaxBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 300 · function

```
uint32 FVideoBitrateAllocatorSVC::GetMaxBitrate(const FVideoEncoderConfig & Config)
```

AST · строки 300–317

```
302 Объявляет — const FNumLayers NumLayers = GetNumLayers(Config);
303 Объявляет — const FActiveSpatialLayers ActiveLayers = GetActiveSpatialLayers(Config, NumLayers.Spatial);
305 Объявляет — uint32 MaxBitrate = 0.f;
306 Цикл — for (size_t sl_idx = 0; sl_idx < ActiveLayers.Num; ++sl_idx)
308   Обновляет MaxBitrate операцией += с Config.SpatialLayers[ActiveLayers.First + sl_idx].MaxBitrate * 1000
311 Если (Config.MaxBitrate != 0)
313   Записывает в MaxBitrate значение FMath::Min<uint32>(MaxBitrate, Config.MaxBitrate * 1000)
316 Возвращает MaxBitrate
```

<a id="sym-204694"></a>

## FVideoBitrateAllocatorSVC::GetPaddingBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 319 · function

```
uint32 FVideoBitrateAllocatorSVC::GetPaddingBitrate(const FVideoEncoderConfig & Config)
```

AST · строки 319–328

```
321 Объявляет — auto StartBitrate = GetLayerStartBitrates(Config);
322 Если (StartBitrate.IsEmpty())
324   Возвращает 0
327 Возвращает StartBitrate.Last()
```

<a id="sym-204695"></a>

## FVideoBitrateAllocatorSVC::GetLayerStartBitrates

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/SVC/VideoBitrateAllocatorSVC.cpp, строка 330 · function

```
TArray<uint32> FVideoBitrateAllocatorSVC::GetLayerStartBitrates(const FVideoEncoderConfig & Config)
```

AST · строки 330–344

```
332 Объявляет — TArray<uint32> StartBitrates;
333 Объявляет — const FNumLayers NumLayers = GetNumLayers(Config);
334 Объявляет — const FActiveSpatialLayers ActiveLayers = GetActiveSpatialLayers(Config, NumLayers.Spatial);
335 Объявляет — uint32 LastRate = 0.f;
336 Цикл — for (size_t i = 1; i <= ActiveLayers.Num; ++i)
338   Объявляет — uint32 LayerTogglingRate = FindLayerTogglingThreshold(Config, ActiveLayers.First, i);
339   Вызывает StartBitrates.Add(LayerTogglingRate)
340   Вызывает check(LastRate <= LayerTogglingRate)
341   Записывает в LastRate значение LayerTogglingRate
343 Возвращает StartBitrates
```

<a id="sym-204696"></a>

## FVideoBitrateAllocation::FVideoBitrateAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 5 · function

```
FVideoBitrateAllocation::FVideoBitrateAllocation()
```

AST · строки 5–9

```
6 Инициализирует — : SumBps(0) , bIsBwLimited(false)
8 Пустое тело функции.
```

<a id="sym-204697"></a>

## FVideoBitrateAllocation::HasBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 11 · function

```
bool FVideoBitrateAllocation::HasBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

AST · строки 11–14

```
13 Возвращает Bitrates[SpatialIndex][TemporalIndex].IsSet()
```

<a id="sym-204698"></a>

## FVideoBitrateAllocation::GetBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 16 · function

```
uint32 FVideoBitrateAllocation::GetBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

AST · строки 16–19

```
18 Возвращает Bitrates[SpatialIndex][TemporalIndex].Get(0)
```

<a id="sym-204699"></a>

## FVideoBitrateAllocation::IsSpatialLayerUsed

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 21 · function

```
bool FVideoBitrateAllocation::IsSpatialLayerUsed(uint64 SpatialIndex) const
```

AST · строки 21–31

```
23 Цикл — for (size_t i = 0; i < 4; ++i)
25   Если (Bitrates[SpatialIndex][i].IsSet())
27     Возвращает true
30 Возвращает false
```

<a id="sym-204700"></a>

## FVideoBitrateAllocation::GetSpatialLayerSumBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 33 · function

```
uint32 FVideoBitrateAllocation::GetSpatialLayerSumBitrate(uint64 SpatialIndex) const
```

Возвращает результат GetTemporalLayerSumBitrate с аргументами SpatialIndex, 3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает GetTemporalLayerSumBitrate(SpatialIndex, 3)
```

<a id="sym-204701"></a>

## FVideoBitrateAllocation::GetTemporalLayerSumBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 38 · function

```
uint32 FVideoBitrateAllocation::GetTemporalLayerSumBitrate(uint64 SpatialIndex,uint64 TemporalIndex) const
```

AST · строки 38–46

```
40 Объявляет — uint32 TemporalSum = 0;
41 Цикл — for (size_t i = 0; i <= TemporalIndex; ++i)
43   Обновляет TemporalSum операцией += с Bitrates[SpatialIndex][i].Get(0)
45 Возвращает TemporalSum
```

<a id="sym-204702"></a>

## FVideoBitrateAllocation::GetTemporalLayerAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 48 · function

```
TArray<uint32> FVideoBitrateAllocation::GetTemporalLayerAllocation(uint64 SpatialIndex) const
```

AST · строки 48–69

```
50 Объявляет — TArray<uint32> TemporalRates;
54 Цикл — for (size_t i = 4; i > 0; --i)
56   Если (Bitrates[SpatialIndex][i - 1].IsSet())
58     Вызывает TemporalRates.SetNum(i)
59     Выходит из ближайшего цикла или switch — break;
63 Цикл — for (size_t i = 0; i < TemporalRates.Num(); ++i)
65   Записывает в TemporalRates[i] значение Bitrates[SpatialIndex][i].Get(0)
68 Возвращает TemporalRates
```

<a id="sym-204703"></a>

## FVideoBitrateAllocation::GetSumBps

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 71 · function

```
uint32 FVideoBitrateAllocation::GetSumBps() const
```

AST · строки 71–74

```
73 Возвращает SumBps
```

<a id="sym-204704"></a>

## FVideoBitrateAllocation::IsBwLimited

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 76 · function

```
bool FVideoBitrateAllocation::IsBwLimited() const
```

AST · строки 76–79

```
78 Возвращает bIsBwLimited
```

<a id="sym-204705"></a>

## FVideoBitrateAllocation::SetBitrate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 81 · function

```
bool FVideoBitrateAllocation::SetBitrate(size_t SpatialIndex,size_t TemporalIndex,uint32 BitrateBps)
```

AST · строки 81–98

```
83 Объявляет — int64 NewBitrateSumBps = SumBps;
84 Объявляет — TOptional<uint32>& LayerBitrate = Bitrates[SpatialIndex][TemporalIndex];
85 Если (LayerBitrate)
87   Обновляет NewBitrateSumBps операцией -= с *LayerBitrate
89 Обновляет NewBitrateSumBps операцией += с BitrateBps
90 Если (NewBitrateSumBps > MaxBitrateBps)
92   Возвращает false
95 Записывает в LayerBitrate значение BitrateBps
96 Записывает в SumBps значение static_cast<uint32>(NewBitrateSumBps)
97 Возвращает true
```

<a id="sym-204706"></a>

## FVideoBitrateAllocation::SetBwLimited

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 100 · function

```
void FVideoBitrateAllocation::SetBwLimited(bool Limited)
```

Выполняет присваивание bIsBwLimited из Limited. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в bIsBwLimited значение Limited
```

<a id="sym-204707"></a>

## FVideoBitrateAllocation::GetSimulcastAllocations

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocation.cpp, строка 105 · function

```
TArray<TOptional<FVideoBitrateAllocation>> FVideoBitrateAllocation::GetSimulcastAllocations() const
```

AST · строки 105–125

```
107 Объявляет — TArray<TOptional<FVideoBitrateAllocation>> SimulcastBitrates;
108 Цикл — for (size_t si = 0; si < 5; ++si)
110   Объявляет — TOptional<FVideoBitrateAllocation> LayerBitrate;
111   Если (IsSpatialLayerUsed(si))
113     Записывает в LayerBitrate значение FVideoBitrateAllocation()
114     Цикл — for (int tl = 0; tl < 4; ++tl)
116       Если (HasBitrate(si, tl))
118         Вызывает LayerBitrate->SetBitrate(0, tl, GetBitrate(si, tl))
122   Вызывает SimulcastBitrates.Add(LayerBitrate)
124 Возвращает SimulcastBitrates
```

<a id="sym-204708"></a>

## FVideoBitrateAllocator::GetAllocation

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocator.cpp, строка 5 · function

```
FVideoBitrateAllocation FVideoBitrateAllocator::GetAllocation(uint32 TotalBitrateBps,FFrameRate Framerate)
```

Возвращает результат Allocate с аргументами { TotalBitrateBps, TotalBitrateBps, Framerate }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает Allocate({ TotalBitrateBps, TotalBitrateBps, Framerate })
```

<a id="sym-204709"></a>

## FVideoBitrateAllocator::Allocate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Encoders/VideoBitrateAllocator.cpp, строка 10 · function

```
FVideoBitrateAllocation FVideoBitrateAllocator::Allocate(FVideoBitrateAllocationParameters Parameters)
```

Возвращает результат GetAllocation с аргументами Parameters.TotalBitrateBps, Parameters.Framerate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает GetAllocation(Parameters.TotalBitrateBps, Parameters.Framerate)
```

<a id="sym-204710"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 9 · prototype

```
REGISTER_TYPEID(FVideoContextD3D11)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204711"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 10 · prototype

```
REGISTER_TYPEID(FVideoContextD3D12)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204712"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 11 · prototype

```
REGISTER_TYPEID(FVideoResourceD3D11)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204713"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 12 · prototype

```
REGISTER_TYPEID(FVideoResourceD3D12)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204714"></a>

## ConvertFormat

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 14 · function

```
TAVResult<EVideoFormat> ConvertFormat(DXGI_FORMAT Format)
```

AST · строки 14–30

```
16 Выбор ветви — switch (Format)
18   Ветка DXGI_FORMAT::DXGI_FORMAT_B8G8R8A8_UNORM
19     Возвращает EVideoFormat::BGRA
20   Ветка DXGI_FORMAT::DXGI_FORMAT_R10G10B10A2_UNORM
21     Возвращает EVideoFormat::ABGR10
22   Ветка DXGI_FORMAT::DXGI_FORMAT_NV12
23     Возвращает EVideoFormat::NV12
24   Ветка DXGI_FORMAT::DXGI_FORMAT_R8_UNORM
25   Ветка DXGI_FORMAT::DXGI_FORMAT_R8_UINT
26     Возвращает EVideoFormat::R8
27   Ветка default
28     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("D3D format %d is not supported"), Format), TEXT("D3D"))
```

<a id="sym-204715"></a>

## FVideoContextD3D11::FVideoContextD3D11

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 32 · function

```
FVideoContextD3D11::FVideoContextD3D11(TRefCountPtr<ID3D11Device> const & Device)
```

AST · строки 32–35

```
33 Инициализирует — : Device(Device)
34 Пустое тело функции.
```

<a id="sym-204716"></a>

## FVideoContextD3D12::FVideoContextD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 37 · function

```
FVideoContextD3D12::FVideoContextD3D12(TRefCountPtr<ID3D12Device> const & Device)
```

AST · строки 37–40

```
38 Инициализирует — : Device(Device)
39 Пустое тело функции.
```

<a id="sym-204717"></a>

## FVideoResourceD3D11::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 42 · function

```
FVideoDescriptor FVideoResourceD3D11::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,TRefCountPtr<ID3D11Texture2D> const & Raw)
```

AST · строки 42–48

```
44 Объявляет — D3D11_TEXTURE2D_DESC RawDesc;
45 Вызывает Raw->GetDesc(&RawDesc)
47 Возвращает FVideoDescriptor(ConvertFormat(RawDesc.Format), RawDesc.Width, RawDesc.Height)
```

<a id="sym-204718"></a>

## FVideoResourceD3D11::FVideoResourceD3D11

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 50 · function

```
FVideoResourceD3D11::FVideoResourceD3D11(TSharedRef<FAVDevice> const & Device,TRefCountPtr<ID3D11Texture2D> const & Raw,FAVLayout const & Layout)
```

AST · строки 50–71

```
51 Инициализирует — : TVideoResource(Device, Layout, GetDescriptorFrom(Device, Raw)) , Raw(Raw)
54 Объявляет — TRefCountPtr<IDXGIResource> DXGI = nullptr;
56 Объявляет — HRESULT Result = Raw->QueryInterface(DXGI.GetInitReference());
57 Если (FAILED(Result))
59   Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("D3D11 resource is not a DXGI resource"), TEXT("D3D11"), Result)
61   Завершает вызов без значения
64 Записывает в Result значение DXGI->GetSharedHandle(&SharedHandle)
65 Если (FAILED(Result) || SharedHandle == nullptr)
67   Вызывает FAVResult::Log(EAVResult::ErrorMapping, TEXT("Failed to share D3D11 resource (ensure it was created with the Shared flag)"), TEXT("D3D11"), Result)
69   Завершает вызов без значения
```

<a id="sym-204719"></a>

## FVideoResourceD3D11::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 73 · function

```
FAVResult FVideoResourceD3D11::Validate() const
```

AST · строки 73–81

```
75 Если (!Raw.IsValid())
77   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("D3D11"))
80 Возвращает EAVResult::Success
```

<a id="sym-204720"></a>

## FVideoResourceD3D12::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 83 · function

```
FVideoDescriptor FVideoResourceD3D12::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw)
```

AST · строки 83–88

```
85 Объявляет — D3D12_RESOURCE_DESC const& RawDesc = Raw.D3DResource->GetDesc();
87 Возвращает FVideoDescriptor(ConvertFormat(RawDesc.Format), RawDesc.Width, RawDesc.Height)
```

<a id="sym-204721"></a>

## FVideoResourceD3D12::FVideoResourceD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 90 · function

```
FVideoResourceD3D12::FVideoResourceD3D12(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw,FAVLayout const & Layout)
```

AST · строки 90–93

```
91 Инициализирует — : FVideoResourceD3D12(Device, Raw, Layout, GetDescriptorFrom(Device, Raw))
92 Пустое тело функции.
```

<a id="sym-204722"></a>

## FVideoResourceD3D12::FVideoResourceD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 95 · function

```
FVideoResourceD3D12::FVideoResourceD3D12(TSharedRef<FAVDevice> const & Device,FRawD3D12 const & Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST · строки 95–130

```
96 Инициализирует — : TVideoResource(Device, Layout, Descriptor) , Raw(Raw)
100 Если (Raw.D3DHeap.IsValid() && !this->Raw.D3DHeapShared)
102   Объявляет — HRESULT const Result = this->GetContext()->Device->CreateSharedHandle(Raw.D3DHeap, nullptr, GENERIC_ALL, nullptr, &this->Raw.D3DHeapShared);
103   Если (FAILED(Result) || this->Raw.D3DHeapShared == nullptr)
105     Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("Failed to share D3D12 Heap (ensure it was created with the Shared flag)"), TEXT("D3D12"), Result)
108 Иначе
108   Если (Raw.D3DResource.IsValid() && !this->Raw.D3DResourceShared)
110     Объявляет — HRESULT const Result = this->GetContext()->Device->CreateSharedHandle(Raw.D3DResource, nullptr, GENERIC_ALL, nullptr, &this->Raw.D3DResourceShared);
111     Если (FAILED(Result) || this->Raw.D3DResourceShared == nullptr)
113       Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("Failed to share D3D12 Resource ensure that it is a commited Resource"), TEXT("D3D12"), Result)
116   Иначе
118     Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("No shareable resource was passed into FVideoResourceD3D12"), TEXT("D3D12"))
122 Если (Raw.D3DFence.IsValid() && !this->Raw.D3DFenceShared)
124   Объявляет — HRESULT const Result = this->GetContext()->Device->CreateSharedHandle(Raw.D3DFence, nullptr, GENERIC_ALL, nullptr, &this->Raw.D3DFenceShared);
125   Если (FAILED(Result) || this->Raw.D3DFenceShared == nullptr)
127     Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("Failed to share D3D12 Fence (ensure it was created with the Shared flag)"), TEXT("D3D12"), Result)
```

<a id="sym-204723"></a>

## FVideoResourceD3D12::~FVideoResourceD3D12

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 132 · function

```
FVideoResourceD3D12::~FVideoResourceD3D12()
```

AST · строки 132–160

```
134 Если (Raw.D3DResource.IsValid() && Raw.D3DResourceShared)
136   Объявляет — BOOL const Result = CloseHandle(Raw.D3DResourceShared);
137   Если (!Result)
139     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to close shared D3D12 resource handle"), TEXT("D3D12"), Result)
143 Если (Raw.D3DHeap.IsValid() && Raw.D3DHeapShared)
145   Объявляет — BOOL const Result = CloseHandle(Raw.D3DHeapShared);
146   Если (!Result)
148     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to close shared D3D12 heap handle"), TEXT("D3D12"), Result)
152 Если (Raw.D3DFence.IsValid() && Raw.D3DFenceShared)
154   Объявляет — BOOL const Result = CloseHandle(Raw.D3DFenceShared);
155   Если (!Result)
157     Вызывает FAVResult::Log(EAVResult::ErrorDestroying, TEXT("Failed to close shared D3D12 fence handle"), TEXT("D3D12"), Result)
```

<a id="sym-204724"></a>

## FVideoResourceD3D12::GetSizeInBytes

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 162 · function

```
uint64 FVideoResourceD3D12::GetSizeInBytes()
```

AST · строки 162–172

```
164 Объявляет — const D3D12_RESOURCE_DESC Desc = Raw.D3DResource->GetDesc();
165 Объявляет — const D3D12_RESOURCE_ALLOCATION_INFO AllocationInfo = this->GetContext()->Device->GetResourceAllocationInfo(0, 1, &Desc);
166 Если (AllocationInfo.SizeInBytes == UINT64_MAX)
168   Вызывает FAVResult::Log(EAVResult::ErrorInvalidState, TEXT("D3D12 GetResourceAllocationInfo failed - likely a resource was requested that has invalid allocation info (e.g. is an invalid texture size)"), TEXT("D3D12"))
171 Возвращает static_cast<uint64>(AllocationInfo.SizeInBytes)
```

<a id="sym-204725"></a>

## FVideoResourceD3D12::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/D3D/VideoResourceD3D.cpp, строка 174 · function

```
FAVResult FVideoResourceD3D12::Validate() const
```

AST · строки 174–182

```
176 Если (!Raw.D3DResource.IsValid())
178   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("D3D12"))
181 Возвращает EAVResult::Success
```

<a id="sym-204726"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 12 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END REGISTER_TYPEID(FVideoContextMetal)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204727"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 13 · prototype

```
REGISTER_TYPEID(FVideoResourceMetal)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204728"></a>

## ConvertFormat

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 15 · function

```
TAVResult<EVideoFormat> ConvertFormat(MTL::PixelFormat Format)
```

AST · строки 15–27

```
17 Выбор ветви — switch (Format)
19   Ветка MTL::PixelFormatBGRA8Unorm
20   Ветка MTL::PixelFormatBGRA8Unorm_sRGB
21     Возвращает EVideoFormat::BGRA
22   Ветка MTL::PixelFormatBGR10A2Unorm
23     Возвращает EVideoFormat::ABGR10
24   Ветка default
25     Возвращает FAVResult(EAVResult::ErrorUnsupported, FString::Printf(TEXT("MTL::PixelFormat format %lld is not supported"), Format), TEXT("Metal"))
```

<a id="sym-204729"></a>

## GetBytesPerPixelFromOSType

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 29 · function

```
TAVResult<uint32> GetBytesPerPixelFromOSType(OSType Format)
```

AST · строки 29–72

```
31 Выбор ветви — switch (Format)
33   Ветка kCVPixelFormatType_OneComponent8
34   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange
35   Ветка kCVPixelFormatType_420YpCbCr8BiPlanarFullRange
36     Возвращает 1
37   Ветка kCVPixelFormatType_OneComponent16Half
38   Ветка kCVPixelFormatType_OneComponent16
39   Ветка kCVPixelFormatType_422YpCbCr8
40   Ветка kCVPixelFormatType_422YpCbCr8_yuvs
41   Ветка kCVPixelFormatType_422YpCbCr10
42   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarVideoRange
43   Ветка kCVPixelFormatType_420YpCbCr10BiPlanarFullRange
44   Ветка kCVPixelFormatType_DepthFloat16
45   Ветка kCVPixelFormatType_14Bayer_GRBG
46   Ветка kCVPixelFormatType_14Bayer_RGGB
47   Ветка kCVPixelFormatType_14Bayer_BGGR
48   Ветка kCVPixelFormatType_14Bayer_GBRG
49   Ветка kCVPixelFormatType_DisparityFloat16
50     Возвращает 2
51   Ветка kCVPixelFormatType_24RGB
52     Возвращает 3
53   Ветка kCVPixelFormatType_OneComponent32Float
54   Ветка kCVPixelFormatType_TwoComponent16Half
55   Ветка kCVPixelFormatType_TwoComponent16
56   Ветка kCVPixelFormatType_30RGB
57   Ветка kCVPixelFormatType_32RGBA
58   Ветка kCVPixelFormatType_32BGRA
59   Ветка kCVPixelFormatType_32ARGB
60   Ветка kCVPixelFormatType_32ABGR
61   Ветка kCVPixelFormatType_DepthFloat32
62   Ветка kCVPixelFormatType_DisparityFloat32
63     Возвращает 4
64   Ветка kCVPixelFormatType_48RGB
65     Возвращает 6
66   Ветка kCVPixelFormatType_TwoComponent32Float
67     Возвращает 8
68   Ветка default
69     Возвращает FAVResult(EAVResult::ErrorUnsupported, TEXT("PixelFormat format is not supported"), TEXT("Metal"))
```

<a id="sym-204730"></a>

## FVideoContextMetal::FVideoContextMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 74 · function

```
FVideoContextMetal::FVideoContextMetal(MTL::Device * Device)
```

AST · строки 74–77

```
75 Инициализирует — : Device(Device)
76 Пустое тело функции.
```

<a id="sym-204731"></a>

## FVideoResourceMetal::GetDescriptorFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 79 · function

```
FVideoDescriptor FVideoResourceMetal::GetDescriptorFrom(TSharedRef<FAVDevice> const & Device,MTL::Texture * Raw)
```

AST · строки 79–86

```
81 Объявляет — uint32_t Width = Raw->width();
82 Объявляет — uint32_t Height = Raw->height();
83 Объявляет — TAVResult<EVideoFormat> ConvertedFormat = ConvertFormat(Raw->pixelFormat());
85 Возвращает FVideoDescriptor(ConvertedFormat, Width, Height)
```

<a id="sym-204732"></a>

## FVideoResourceMetal::FVideoResourceMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 88 · function

```
FVideoResourceMetal::FVideoResourceMetal(TSharedRef<FAVDevice> const & Device,MTL::Texture * Raw,FAVLayout const & Layout)
```

AST · строки 88–93

```
89 Инициализирует — : TVideoResource(Device, Layout, GetDescriptorFrom(Device, Raw)) , Raw(Raw) , StagingBuffer(nullptr)
92 Пустое тело функции.
```

<a id="sym-204733"></a>

## FVideoResourceMetal::~FVideoResourceMetal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 95 · function

```
FVideoResourceMetal::~FVideoResourceMetal()
```

AST · строки 95–102

```
97 Если (StagingBuffer != nullptr)
99   Вызывает StagingBuffer->release()
100   Записывает в StagingBuffer значение nullptr
```

<a id="sym-204734"></a>

## FVideoResourceMetal::CopyFrom

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 104 · function

```
FAVResult FVideoResourceMetal::CopyFrom(CVPixelBufferRef Other)
```

AST · строки 104–168

```
107 Если (CVPixelBufferIsPlanar(Other))
109   Возвращает FAVResult(EAVResult::ErrorUnsupported, TEXT("Planar pixel buffers are not supported for copying to Metal resources"), TEXT("Metal"))
112 Объявляет — const size_t SrcHeight = CVPixelBufferGetHeight(Other);
113 Объявляет — const size_t SrcWidth = CVPixelBufferGetWidth(Other);
115 Если (SrcHeight != GetDescriptor().Height || SrcWidth != GetDescriptor().Width)
117   Возвращает FAVResult(EAVResult::Error, TEXT("PixelBuffer dimensions must match Metal resource dimensions!"), TEXT("Metal"))
120 Объявляет — TAVResult<uint32> BytesPerPixel = GetBytesPerPixelFromOSType(CVPixelBufferGetPixelFormatType(Other));
121 Если (BytesPerPixel.IsNotSuccess())
123   Возвращает BytesPerPixel
126 Объявляет — const size_t TightRowSize = static_cast<size_t>(BytesPerPixel) * SrcWidth;
127 Объявляет — const size_t BufferSize = TightRowSize * SrcHeight;
130 Если (StagingBuffer != nullptr && StagingBuffer->length() != BufferSize)
133   Вызывает StagingBuffer->release()
134   Записывает в StagingBuffer значение nullptr
137 Если (StagingBuffer == nullptr)
139   Записывает в StagingBuffer значение GetContext()->Device->newBuffer(BufferSize, MTL::ResourceStorageModeShared)
140   Если (StagingBuffer == nullptr)
142     Возвращает FAVResult(EAVResult::Error, TEXT("Failed to create staging buffer"), TEXT("Metal"))
146 Если (const CVReturn Result = CVPixelBufferLockBaseAddress(Other, 0); Result != kCVReturnSuccess)
148   Возвращает FAVResult(EAVResult::Error, TEXT("Failed to lock input pixel buffer!"), TEXT("Metal"))
151 Объявляет — const size_t SrcStride = CVPixelBufferGetBytesPerRow(Other);
152 Объявляет — const uint8* SrcPtr = static_cast<const uint8*>(CVPixelBufferGetBaseAddress(Other));
154 Объявляет — uint8* DstPtr = static_cast<uint8*>(StagingBuffer->contents());
155 Цикл — for (size_t Row = 0; Row < SrcHeight; Row++)
157   Объявляет — const uint8* SrcRow = SrcPtr + Row * SrcStride;
158   Объявляет — uint8* DstRow = DstPtr + Row * TightRowSize;
160   Вызывает FMemory::Memcpy(DstRow, SrcRow, TightRowSize)
163 Вызывает Raw->replaceRegion(MTL::Region(0, 0, SrcWidth, SrcHeight), 0, 0, StagingBuffer->contents(), TightRowSize, 0)
165 Вызывает CVPixelBufferUnlockBaseAddress(Other, 0)
167 Возвращает EAVResult::Success
```

<a id="sym-204735"></a>

## FVideoResourceMetal::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Metal/VideoResourceMetal.cpp, строка 170 · function

```
FAVResult FVideoResourceMetal::Validate() const
```

AST · строки 170–178

```
172 Если (!Raw)
174   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("Metal"))
177 Возвращает EAVResult::Success
```

<a id="sym-204736"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FVideoContextCPU)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204737"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 6 · prototype

```
REGISTER_TYPEID(FVideoResourceCPU)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204738"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FResolvableVideoResourceCPU)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204739"></a>

## FVideoContextCPU::FVideoContextCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 9 · function

```
FVideoContextCPU::FVideoContextCPU()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-204740"></a>

## FVideoResourceCPU::FVideoResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 13 · function

```
FVideoResourceCPU::FVideoResourceCPU(TSharedRef<FAVDevice> const & Device,TSharedPtr<uint8> const & Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST · строки 13–17

```
14 Инициализирует — : TVideoResource(Device, Layout, Descriptor) , Raw(Raw)
16 Пустое тело функции.
```

<a id="sym-204741"></a>

## FVideoResourceCPU::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 19 · function

```
FAVResult FVideoResourceCPU::Validate() const
```

AST · строки 19–27

```
21 Если (!Raw.IsValid())
23   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("CPU"))
26 Возвращает EAVResult::Success
```

<a id="sym-204742"></a>

## FResolvableVideoResourceCPU::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 29 · function

```
TSharedPtr<FVideoResourceCPU> FResolvableVideoResourceCPU::TryResolve(TSharedPtr<FAVDevice> const & Device,FVideoDescriptor const & Descriptor)
```

AST · строки 29–32

```
31 Возвращает MakeShared<FVideoResourceCPU>(Device.ToSharedRef(), nullptr, FAVLayout(GetStrideInterleavedOrLuma(Descriptor), 0, GetSize(Descriptor)), Descriptor)
```

<a id="sym-204743"></a>

## FResolvableVideoResourceCPU::GetStrideInterleavedOrLuma

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 34 · function

```
uint32 FResolvableVideoResourceCPU::GetStrideInterleavedOrLuma(FVideoDescriptor const & Descriptor)
```

AST · строки 34–56

```
36 Выбор ветви — switch (Descriptor.Format)
38   Ветка EVideoFormat::BGRA
39   Ветка EVideoFormat::ABGR10
40   Ветка EVideoFormat::YUV420
41   Ветка EVideoFormat::YUV444
42   Ветка EVideoFormat::NV12
43     Возвращает Descriptor.Width
44   Ветка EVideoFormat::YUV444_16
45   Ветка EVideoFormat::P010
46     Возвращает Descriptor.Width * 2
47   Ветка EVideoFormat::R8
49     Возвращает 0
50   Ветка EVideoFormat::G16
52     Возвращает 0
53   Ветка default
54     Возвращает 0
```

<a id="sym-204744"></a>

## FResolvableVideoResourceCPU::GetSize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/VideoResourceCPU.cpp, строка 58 · function

```
uint32 FResolvableVideoResourceCPU::GetSize(FVideoDescriptor const & Descriptor)
```

AST · строки 58–84

```
60 Выбор ветви — switch (Descriptor.Format)
62   Ветка EVideoFormat::BGRA
63   Ветка EVideoFormat::ABGR10
64     Возвращает Descriptor.Width * Descriptor.Height * 4
65   Ветка EVideoFormat::YUV420
66     Возвращает Descriptor.Width * Descriptor.Height + (2 * ((Descriptor.Width + 1) / 2) * ((Descriptor.Height + 1) / 2))
67   Ветка EVideoFormat::YUV444
68     Возвращает Descriptor.Width * Descriptor.Height * 3
69   Ветка EVideoFormat::YUV444_16
70     Возвращает Descriptor.Width * Descriptor.Height * 6
71   Ветка EVideoFormat::NV12
72     Возвращает Descriptor.Width * Descriptor.Height + (Descriptor.Width * ((Descriptor.Height + 1) / 2))
73   Ветка EVideoFormat::P010
74     Возвращает Descriptor.Width * Descriptor.Height + (2 * ((Descriptor.Width + 1) / 2) * ((Descriptor.Height + 1) / 2)) * 2
75   Ветка EVideoFormat::R8
77     Возвращает 0
78   Ветка EVideoFormat::G16
80     Возвращает 0
81   Ветка default
82     Возвращает 0
```

<a id="sym-204745"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Vulkan/VideoResourceVulkan.cpp, строка 14 · prototype

```
REGISTER_TYPEID(FVideoContextVulkan)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204746"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Vulkan/VideoResourceVulkan.cpp, строка 15 · prototype

```
REGISTER_TYPEID(FVideoResourceVulkan)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204747"></a>

## FVideoContextVulkan::FVideoContextVulkan

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Vulkan/VideoResourceVulkan.cpp, строка 17 · function

```
FVideoContextVulkan::FVideoContextVulkan(VkInstance const & Instance,VkDevice const & Device,VkPhysicalDevice const & PhysicalDevice,TFunction<PFN_vkVoidFunction (const char *)> const & GetDeviceProcAddrFunc)
```

AST · строки 17–23

```
18 Инициализирует — : Instance(Instance) , Device(Device) , PhysicalDevice(PhysicalDevice) , vkGetDeviceProcAddr(GetDeviceProcAddrFunc)
22 Пустое тело функции.
```

<a id="sym-204748"></a>

## FVideoResourceVulkan::FVideoResourceVulkan

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Vulkan/VideoResourceVulkan.cpp, строка 25 · function

```
FVideoResourceVulkan::FVideoResourceVulkan(TSharedRef<FAVDevice> const & Device,VkDeviceMemory Raw,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST с фрагментами · строки 25–62

```
26 Инициализирует — : TVideoResource(Device, Layout, Descriptor) , DeviceMemory(Raw)
29 Ветка препроцессора — #if PLATFORM_WINDOWS
30   Объявляет — VkMemoryGetWin32HandleInfoKHR MemoryGetHandleInfoKHR = {};
31   Записывает в MemoryGetHandleInfoKHR.sType значение VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
32   Записывает в MemoryGetHandleInfoKHR.pNext значение nullptr
33   Записывает в MemoryGetHandleInfoKHR.memory значение Raw
34   Записывает в MemoryGetHandleInfoKHR.handleType значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT
36   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS PFN_vkGetMemoryWin32HandleKHR const GetMemoryWin32HandleKHR = (PFN_vkGetMemoryWin32HandleKHR)GetContext()->vkGetDeviceProcAddr("vkGetMemoryWin32HandleKHR");
39   Объявляет — VkResult const Result = GetMemoryWin32HandleKHR(GetContext()->Device, &MemoryGetHandleInfoKHR, &DeviceMemorySharedHandle);
40   Операция — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
42   Ветка препроцессора — #else
43     Объявляет — VkMemoryGetFdInfoKHR MemoryGetFdInfoKHR = {};
44     Записывает в MemoryGetFdInfoKHR.sType значение VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR
45     Записывает в MemoryGetFdInfoKHR.pNext значение nullptr
46     Записывает в MemoryGetFdInfoKHR.memory значение Raw
47     Записывает в MemoryGetFdInfoKHR.handleType значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT_KHR
49     Объявляет — PFN_vkGetMemoryFdKHR const GetMemoryFdKHR = (PFN_vkGetMemoryFdKHR)GetContext()->vkGetDeviceProcAddr( "vkGetMemoryFdKHR" );
51     Объявляет — VkResult const Result = GetMemoryFdKHR(GetContext()->Device, &MemoryGetFdInfoKHR, &DeviceMemorySharedHandle);
54 Если (Result != VK_SUCCESS || !DeviceMemorySharedHandle)
56   Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("Failed to shared Vulkan resource (ensure it was created with the External flag)"), TEXT("Vulkan"), Result)
58   Завершает вызов без значения
```

<a id="sym-204749"></a>

## FVideoResourceVulkan::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/Resources/Vulkan/VideoResourceVulkan.cpp, строка 64 · function

```
FAVResult FVideoResourceVulkan::Validate() const
```

AST · строки 64–72

```
66 Если (DeviceMemory == nullptr)
68   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Raw resource is invalid"), TEXT("Vulkan"))
71 Возвращает EAVResult::Success
```

<a id="sym-204750"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/VideoDecoder.cpp, строка 5 · prototype

```
REGISTER_TYPEID(FVideoDecoder)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204751"></a>

## REGISTER_TYPEID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/VideoEncoder.cpp, строка 7 · prototype

```
REGISTER_TYPEID(FVideoEncoder)
```

[Одноимённые определения макроса](macros.md#macro-1725)

<a id="sym-204752"></a>

## FVideoResource::FVideoResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Private/Video/VideoResource.cpp, строка 5 · function

```
FVideoResource::FVideoResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FVideoDescriptor const & Descriptor)
```

AST · строки 5–9

```
6 Инициализирует — : FAVResource(Device, Layout) , Descriptor(Descriptor)
8 Пустое тело функции.
```

<a id="sym-204753"></a>

## IAVCoder::~IAVCoder

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 62 · prototype

```
IAVCoder::~IAVCoder()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204754"></a>

## IAVCoder::GetDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 67 · prototype

```
TSharedPtr<FAVDevice> const & IAVCoder::GetDevice() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204755"></a>

## IAVCoder::GetInstance

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 72 · prototype

```
TSharedPtr<FAVInstance> const & IAVCoder::GetInstance() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204756"></a>

## IAVCoder::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 79 · prototype

```
FAVResult IAVCoder::ApplyConfig()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204757"></a>

## IAVCoder::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 84 · prototype

```
bool IAVCoder::IsOpen() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204758"></a>

## IAVCoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 93 · prototype

```
FAVResult IAVCoder::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204759"></a>

## IAVCoder::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 98 · prototype

```
void IAVCoder::Close()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204760"></a>

## TAVCoder::TWrapper::TWrapper

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 127 · function

```
TAVCoder::TWrapper::TWrapper(TSharedRef<TDomain<TChildResource,TChildConfig>> const & Child)
```

AST · строки 127–136

```
128 Инициализирует — : Child(Child)
130 Если (Child->IsOpen())
132   Вызывает TDomain<TResource, TConfig>::Open(Child->GetDevice().ToSharedRef(), Child->GetInstance().ToSharedRef())
134   Вызывает FAVExtension::TransformConfig<TChildConfig, TConfig>(this->GetInstance()->template Edit<TChildConfig>(), this->GetPendingConfig())
```

<a id="sym-204761"></a>

## TAVCoder::TWrapper::IsOpen

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 138 · function

```
bool TAVCoder::TWrapper::IsOpen() const
```

Возвращает результат Child->IsOpen без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает Child->IsOpen()
```

<a id="sym-204762"></a>

## TAVCoder::TWrapper::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 143 · function

```
FAVResult TAVCoder::TWrapper::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 143–163

```
145 Если (this->IsOpen())
147   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Coder already open"))
150 Объявляет — FAVResult Result = TDomain<TResource, TConfig>::Open(NewDevice, NewInstance);
151 Если (Result.IsNotSuccess())
153   Возвращает Result
156 Записывает в Result значение FAVExtension::TransformConfig<TChildConfig, TConfig>(NewInstance->Edit<TChildConfig>(), this->GetPendingConfig())
157 Если (Result.IsNotSuccess())
159   Возвращает Result
162 Возвращает Child->Open(NewDevice, NewInstance)
```

<a id="sym-204763"></a>

## TAVCoder::TWrapper::Close

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 165 · function

```
void TAVCoder::TWrapper::Close()
```

AST · строки 165–171

```
167 Если (this->IsOpen())
169   Вызывает Child->Close()
```

<a id="sym-204764"></a>

## TAVCoder::TWrapper::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 173 · function

```
FAVResult TAVCoder::TWrapper::ApplyConfig()
```

AST · строки 173–187

```
175 Если (!this->IsOpen())
177   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Coder not open"))
180 Объявляет — FAVResult const Result = TDomain<TResource, TConfig>::ApplyConfig();
181 Если (Result.IsNotSuccess())
183   Возвращает Result
186 Возвращает FAVExtension::TransformConfig<TChildConfig, TConfig>(Child->EditPendingConfig(), this->GetAppliedConfig())
```

<a id="sym-204765"></a>

## TAVCoder::GetAppliedConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 200 · function

```
TConfig const & TAVCoder::GetAppliedConfig() const
```

Границы Ctags · строки 200–203

```
202 Возвращает AppliedConfig
```

<a id="sym-204766"></a>

## TAVCoder::GetPendingConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 208 · function

```
TConfig const & TAVCoder::GetPendingConfig() const
```

Границы Ctags · строки 208–211

```
210 Возвращает this->GetInstance()->template Get<TConfig>()
```

<a id="sym-204767"></a>

## TAVCoder::EditPendingConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 216 · function

```
TConfig & TAVCoder::EditPendingConfig() const
```

Границы Ctags · строки 216–219

```
218 Возвращает this->GetInstance()->template Edit<TConfig>()
```

<a id="sym-204768"></a>

## TAVCoder::SetPendingConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 226 · function

```
void TAVCoder::SetPendingConfig(TConfig const & NewPendingConfig) const
```

AST · строки 226–229

```
228 Записывает в this->EditPendingConfig() значение NewPendingConfig
```

<a id="sym-204769"></a>

## TAVCoder::ApplyConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 236 · function

```
FAVResult TAVCoder::ApplyConfig()
```

AST · строки 236–241

```
238 Записывает в AppliedConfig значение GetPendingConfig()
240 Возвращает EAVResult::Success
```

<a id="sym-204770"></a>

## TAVCoder::TFactory::TFactory

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 282 · function

```
TAVCoder::TFactory::TFactory(FIsCompatible const & IsCompatible,FCreate const & Create)
```

AST · строки 282–286

```
283 Инициализирует — : IsCompatible(IsCompatible) , Create(Create)
285 Пустое тело функции.
```

<a id="sym-204771"></a>

## TAVCoder::GetFactories

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 292 · function

```
TArray<TFactory<TResource,TConfig>> & TAVCoder::GetFactories()
```

Границы Ctags · строки 292–312

```
296 Объявляет — TSharedPtr<TArray<TFactory<TResource, TConfig>>>& Data = *(TSharedPtr<TArray<TFactory<TResource, TConfig>>>*)&Factories.FindOrAdd(FTypeID::Get<TDomain<>>()).FindOrAdd(FTypeID::Get<TResource>()).FindOrAdd(FTypeID::Get<TConfig>());
297 Если (!Data.IsValid())
299   Записывает в Data значение MakeShared<TArray<TFactory<TResource, TConfig>>>()
302 Возвращает *Data
```

<a id="sym-204772"></a>

## TAVCoder::Wrap

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 324 · function

```
TSharedPtr<TDomain<TResource,TConfig>> TAVCoder::Wrap(TSharedPtr<TCoder> const & Child)
```

AST · строки 324–340

```
326 Если (std::is_same_v<TResource, typename TCoder::ResourceType> && std::is_same_v<TConfig, typename TCoder::ConfigType>)
328   Возвращает Child
330 Иначе
332   Если (Child.IsValid())
334     Операция — typedef typename TDomain<TResource, TConfig>::template TWrapper<typename TCoder::ResourceType, typename TCoder::ConfigType> WrapperType;
335     Возвращает MakeShared<WrapperType>(Child.ToSharedRef())
338   Возвращает nullptr
```

<a id="sym-204773"></a>

## TAVCoder::Register

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 352 · function

```
TFactory<TResource,TConfig> & TAVCoder::Register(FIsCompatible const & IsCompatible=nullptr)
```

Границы Ctags · строки 352–363

```
354 Возвращает GetFactories<TResource, TConfig>().Emplace_GetRef( [IsCompatible](TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance) { return FAVExtension::IsCompatible<TCoder, TResource>(NewDevice) && FAVExtension::IsCompatible<TCoder, TConfig>(NewInstance) && (IsCompatible == nullptr || IsCompatible(NewDevice, NewInstance)); }, []() { return Wrap<TResource, TConfig, TCoder>(MakeShared<TCoder>()).ToSharedRef(); })
```

<a id="sym-204774"></a>

## TAVCoder::Register::__anon1d9f71920102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 356 · function

```
TAVCoder::Register::__anon1d9f71920102(TSharedRef<FAVDevice> const& NewDevice, TSharedRef<FAVInstance> const& NewInstance)
```

Лямбда AST · строки 356–358

```
355 Захват лямбды — [IsCompatible]
357 Возвращает FAVExtension::IsCompatible<TCoder, TResource>(NewDevice) && FAVExtension::IsCompatible<TCoder, TConfig>(NewInstance) && (IsCompatible == nullptr || IsCompatible(NewDevice, NewInstance))
```

<a id="sym-204775"></a>

## TAVCoder::Register::__anon1d9f71920202

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 360 · function

```
TAVCoder::Register::__anon1d9f71920202()
```

Лямбда AST · строки 360–362

```
359 Захват лямбды — []
361 Возвращает Wrap<TResource, TConfig, TCoder>(MakeShared<TCoder>()).ToSharedRef()
```

<a id="sym-204776"></a>

## TAVCoder::RegisterPermutationsOf::With::And::And

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 380 · function

```
TAVCoder::RegisterPermutationsOf::With::And::And(FIsCompatible const & IsCompatible=nullptr)
```

AST · строки 380–387

```
382 Вызывает Register<TCoder, TResource, TConfig>(IsCompatible)
384 Объявляет — typename With<TResources...>::template And<TConfig> const NextResource(IsCompatible);
386 Объявляет — And<TConfigs...> const NextConfig(IsCompatible);
```

<a id="sym-204777"></a>

## TAVCoder::RegisterPermutationsOf::With::With

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 390 · prototype

```
TAVCoder::RegisterPermutationsOf::With::With()
```

Явное объявление · строки 390–390

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204778"></a>

## TAVCoder::RegisterPermutationsOf::With::And::And

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 397 · function

```
TAVCoder::RegisterPermutationsOf::With::And::And(FIsCompatible const & IsCompatible=nullptr)
```

AST · строки 397–399

```
398 Пустое тело функции.
```

<a id="sym-204779"></a>

## TAVCoder::RegisterPermutationsOf::With::And::And

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 412 · function

```
TAVCoder::RegisterPermutationsOf::With::And::And(FIsCompatible const & IsCompatible=nullptr)
```

AST · строки 412–414

```
413 Пустое тело функции.
```

<a id="sym-204780"></a>

## TAVCoder::CountSupported

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 429 · function

```
int32 TAVCoder::CountSupported(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 429–441

```
431 Объявляет — int32 Result = 0;
432 Перебор — for (TFactory<TResource, TConfig> const& Factory : GetFactories<TResource, TConfig>())
434   Если (Factory.IsCompatible(NewDevice, NewInstance))
436     Операция — ++Result
440 Возвращает Result
```

<a id="sym-204781"></a>

## TAVCoder::IsSupported

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 452 · function

```
bool TAVCoder::IsSupported()
```

AST · строки 452–455

```
454 Возвращает GetFactories<TResource, TConfig>().Num() > 0
```

<a id="sym-204782"></a>

## TAVCoder::IsSupported

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 467 · function

```
bool TAVCoder::IsSupported(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 467–478

```
469 Перебор — for (TFactory<TResource, TConfig> const& Factory : GetFactories<TResource, TConfig>())
471   Если (Factory.IsCompatible(NewDevice, NewInstance))
473     Возвращает true
477 Возвращает false
```

<a id="sym-204783"></a>

## TAVCoder::Create

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 490 · function

```
TSharedPtr<TDomain<TResource,TConfig>> TAVCoder::Create(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 490–511

```
492 Объявляет — TArray<TFactory<TResource, TConfig>>& TypedFactories = GetFactories<TResource, TConfig>();
493 Если (TypedFactories.Num() <= 0)
495   Вызывает FAVResult::Log(EAVResult::ErrorCreating, TEXT("Factory list is empty, vendor plugins that provide coder implementations (such as NVCodec) are likely not enabled"))
498 Перебор — for (TFactory<TResource, TConfig> const& Factory : TypedFactories)
500   Если (Factory.IsCompatible(NewDevice, NewInstance))
502     Объявляет — TSharedPtr<TDomain<TResource, TConfig>> const Output = Factory.Create();
503     Если (Output.IsValid() && Output->Open(NewDevice, NewInstance))
505       Возвращает Output
510 Возвращает nullptr
```

<a id="sym-204784"></a>

## TAVCoder::Create

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 523 · function

```
TSharedPtr<TDomain<TResource,TConfig>> TAVCoder::Create(TSharedRef<FAVDevice> const & NewDevice,TConfig const & NewConfig)
```

AST · строки 523–529

```
525 Объявляет — TSharedRef<FAVInstance> const NewInstance = MakeShared<FAVInstance>();
526 Вызывает NewInstance->Set(NewConfig)
528 Возвращает Create<TResource, TConfig>(NewDevice, NewInstance)
```

<a id="sym-204785"></a>

## TAVCoder::CreateChecked

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 541 · function

```
TSharedRef<TDomain<TResource,TConfig>> TAVCoder::CreateChecked(TSharedRef<FAVDevice> const & NewDevice,TConfig const & NewConfig)
```

AST · строки 541–548

```
543 Объявляет — TSharedPtr<TDomain<TResource, TConfig>> const Output = Create<TResource, TConfig>(NewDevice, NewConfig);
545 Вызывает verifyf(Output.IsValid(), TEXT("No coder could be created"))
547 Возвращает Output.ToSharedRef()
```

<a id="sym-204786"></a>

## TAVCoder::CreateChecked

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 561 · function

```
TSharedRef<TDomain<TResource,TConfig>> TAVCoder::CreateChecked(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 561–568

```
563 Объявляет — TSharedPtr<TDomain<TResource, TConfig>> const Output = Create<TResource, TConfig>(NewDevice, NewInstance);
565 Вызывает verifyf(Output.IsValid(), TEXT("No coder could be created"))
567 Возвращает Output.ToSharedRef()
```

<a id="sym-204787"></a>

## TAVCoder::GetDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 585 · function

```
TSharedPtr<FAVDevice> const & TAVCoder::GetDevice() const
```

Границы Ctags · строки 585–588

```
587 Возвращает this->Device
```

<a id="sym-204788"></a>

## TAVCoder::GetInstance

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 593 · function

```
TSharedPtr<FAVInstance> const & TAVCoder::GetInstance() const
```

Границы Ctags · строки 593–596

```
595 Возвращает Instance
```

<a id="sym-204789"></a>

## TAVCoder::Open

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVCoder.h, строка 605 · function

```
FAVResult TAVCoder::Open(TSharedRef<FAVDevice> const & NewDevice,TSharedRef<FAVInstance> const & NewInstance)
```

AST · строки 605–611

```
607 Записывает в this->Device значение NewDevice
608 Записывает в this->Instance значение NewInstance
610 Возвращает EAVResult::Success
```

<a id="sym-204790"></a>

## FAVConfig::FAVConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVConfig.h, строка 42 · function

```
FAVConfig::FAVConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 42–46

```
43 Инициализирует — : Preset(Preset) , LatencyMode(EAVLatencyMode::Default)
45 Пустое тело функции.
```

<a id="sym-204791"></a>

## FAVContext::~FAVContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVContext.h, строка 11 · prototype

```
FAVContext::~FAVContext()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204792"></a>

## FAVDevice::GetHardwareDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 28 · prototype

```
UE_API TSharedRef<FAVDevice> & FAVDevice::GetHardwareDevice(int32 Index=0)
```

[Разбор связанной реализации](symbols-0205.md#sym-204532)

Комментарий исходника

```
Get the global hardware device.

@param Index Index of the device if there are multiple hardware devices present (multiple GPUs or external cards).
@return The global hardware device at Index.
```

<a id="sym-204793"></a>

## FAVDevice::GetSoftwareDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 35 · prototype

```
UE_API TSharedRef<FAVDevice> & FAVDevice::GetSoftwareDevice()
```

[Разбор связанной реализации](symbols-0205.md#sym-204533)

Комментарий исходника

```
Get the global software device.

@return The global software device.
```

<a id="sym-204794"></a>

## FAVDevice::HasContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 44 · function

```
bool FAVDevice::HasContext() const
```

AST · строки 44–47

```
46 Возвращает Contexts.Contains<TContext>()
```

<a id="sym-204795"></a>

## FAVDevice::GetContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 56 · function

```
TSharedPtr<TContext> const & FAVDevice::GetContext() const
```

Границы Ctags · строки 56–59

```
58 Возвращает Contexts.Get<TContext>()
```

<a id="sym-204796"></a>

## FAVDevice::SetContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 68 · function

```
void FAVDevice::SetContext(TSharedPtr<TContext> const & NewContext)
```

AST · строки 68–71

```
70 Вызывает Contexts.Set<TContext>(NewContext)
```

<a id="sym-204797"></a>

## FAVDevice::FAVDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 73 · prototype

```
FAVDevice::FAVDevice()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204798"></a>

## FAVDevice::~FAVDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVDevice.h, строка 74 · prototype

```
FAVDevice::~FAVDevice()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204799"></a>

## FAVExtension::IsCompatible

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVExtension.h, строка 50 · function

```
bool FAVExtension::IsCompatible(TSharedPtr<class FAVDevice> const & Device)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-204800"></a>

## FAVExtension::IsCompatible

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVExtension.h, строка 64 · function

```
bool FAVExtension::IsCompatible(TSharedPtr<class FAVInstance> const & Instance)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-204801"></a>

## FAVExtension::TransformResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVExtension.h, строка 77 · function

```
FAVResult FAVExtension::TransformResource(TSharedPtr<TOutput> & OutResource,TSharedPtr<TInput> const & InResource)
```

AST · строки 77–84

```
79 Операция — static_assert(std::is_base_of_v<TOutput, TInput>, "Input resource must be inherited from Output resource");
81 Записывает в OutResource значение InResource
83 Возвращает EAVResult::Success
```

<a id="sym-204802"></a>

## FAVExtension::TransformConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVExtension.h, строка 96 · function

```
FAVResult FAVExtension::TransformConfig(OutputType & OutConfig,InputType const & InConfig)
```

AST · строки 96–108

```
98 Если (std::is_same_v<InputType, OutputType> || !std::is_base_of_v<InputType, OutputType>)
100   Записывает в OutConfig значение InConfig
102 Иначе
104   Записывает в static_cast<InputType&>(OutConfig) значение InConfig
107 Возвращает EAVResult::Success
```

<a id="sym-204803"></a>

## FAVExtension::FAVExtension

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVExtension.h, строка 110 · prototype

```
FAVExtension::FAVExtension()
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204804"></a>

## FAVInstance::Has

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 27 · function

```
bool FAVInstance::Has() const
```

AST · строки 27–30

```
29 Возвращает Data.Contains<TData>()
```

<a id="sym-204805"></a>

## FAVInstance::Add

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 38 · function

```
void FAVInstance::Add()
```

AST · строки 38–41

```
40 Вызывает Edit<TData>()
```

<a id="sym-204806"></a>

## FAVInstance::TryGet

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 51 · function

```
bool FAVInstance::TryGet(TData & OutData)
```

AST · строки 51–62

```
53 Объявляет — TSharedPtr<TData>& Result = Data.Edit<TData>();
54 Если (Result.IsValid())
56   Записывает в OutData значение *Result
58   Возвращает true
61 Возвращает false
```

<a id="sym-204807"></a>

## FAVInstance::Get

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 71 · function

```
TData const & FAVInstance::Get()
```

Границы Ctags · строки 71–74

```
73 Возвращает Edit<TData>()
```

<a id="sym-204808"></a>

## FAVInstance::Set

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 83 · function

```
void FAVInstance::Set(TData const & NewData)
```

AST · строки 83–86

```
85 Записывает в Edit<TData>() значение NewData
```

<a id="sym-204809"></a>

## FAVInstance::TryEdit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 95 · function

```
TData * FAVInstance::TryEdit()
```

AST · строки 95–104

```
97 Объявляет — TSharedPtr<TData>& Result = Data.Edit<TData>();
98 Если (Result.IsValid())
100   Возвращает Result.Get()
103 Возвращает nullptr
```

<a id="sym-204810"></a>

## FAVInstance::Edit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 113 · function

```
TData & FAVInstance::Edit()
```

Границы Ctags · строки 113–122

```
115 Объявляет — TSharedPtr<TData>& Result = Data.Edit<TData>();
116 Если (!Result.IsValid())
118   Записывает в Result значение MakeShared<TData>()
121 Возвращает *Result
```

<a id="sym-204811"></a>

## FAVInstance::Remove

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 130 · function

```
void FAVInstance::Remove()
```

AST · строки 130–133

```
132 Вызывает Data.Remove<TData>()
```

<a id="sym-204812"></a>

## FAVInstance::FAVInstance

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 135 · prototype

```
FAVInstance::FAVInstance()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204813"></a>

## FAVInstance::~FAVInstance

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVInstance.h, строка 136 · prototype

```
FAVInstance::~FAVInstance()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204814"></a>

## FAVLayout::FAVLayout

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVLayout.h, строка 17 · prototype

```
FAVLayout::FAVLayout()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204815"></a>

## FAVLayout::FAVLayout

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVLayout.h, строка 18 · function

```
FAVLayout::FAVLayout(uint32 Stride,uint32 Offset,uint32 Size)
```

AST · строки 18–23

```
19 Инициализирует — : Stride(Stride) , Offset(Offset) , Size(Size)
22 Пустое тело функции.
```

<a id="sym-204816"></a>

## FAVLayout::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVLayout.h, строка 25 · function

```
bool FAVLayout::operator ==(FAVLayout const & RHS) const
```

AST · строки 25–28

```
27 Возвращает Stride == RHS.Stride && Offset == RHS.Offset && Size == RHS.Size
```

<a id="sym-204817"></a>

## FAVLayout::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVLayout.h, строка 30 · function

```
bool FAVLayout::operator !=(FAVLayout const & RHS) const
```

AST · строки 30–33

```
32 Возвращает !(*this == RHS)
```

<a id="sym-204818"></a>

## FAVPacket::GetData

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVPacket.h, строка 41 · function

```
TArrayView64<uint8> FAVPacket::GetData() const
```

AST · строки 41–41

```
41 Возвращает TArrayView64<uint8>(DataPtr.Get(), DataSize)
```

<a id="sym-204819"></a>

## FAVPacket::WriteToFile

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVPacket.h, строка 43 · function

```
void FAVPacket::WriteToFile(TCHAR * FileName) const
```

AST · строки 43–48

```
44 Объявляет — FString SaveName = FString::Printf(TEXT("%s%s"), *FPaths::ProjectSavedDir(), FileName);
46 Вызывает UE_LOGF(LogTemp, Display, "Saving Packet to %ls", *SaveName)
47 Вызывает FFileHelper::SaveArrayToFile(TArrayView64<uint8>(DataPtr.Get(), DataSize), *SaveName, &IFileManager::Get(), EFileWrite::FILEWRITE_Append)
```

<a id="sym-204820"></a>

## FAVPacket::IsEmpty

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVPacket.h, строка 55 · function

```
bool FAVPacket::IsEmpty() const
```

AST · строки 55–58

```
57 Возвращает !DataPtr.IsValid() || DataSize == 0
```

<a id="sym-204821"></a>

## FAVPacket::FAVPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVPacket.h, строка 60 · prototype

```
FAVPacket::FAVPacket()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204822"></a>

## FAVPacket::FAVPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVPacket.h, строка 61 · function

```
FAVPacket::FAVPacket(TSharedPtr<uint8> const & DataPtr,uint64 DataSize,uint64 Timestamp,uint64 Index)
```

AST · строки 61–67

```
62 Инициализирует — : DataPtr(DataPtr) , DataSize(DataSize) , Timestamp(Timestamp) , Index(Index)
66 Пустое тело функции.
```

<a id="sym-204823"></a>

## FAVResource::GetDevice

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 43 · function

```
TSharedRef<FAVDevice> const & FAVResource::GetDevice() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Device
```

<a id="sym-204824"></a>

## FAVResource::GetLayout

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 48 · function

```
FAVLayout const & FAVResource::GetLayout() const
```

Границы Ctags · строки 48–48

```
48 Возвращает Layout
```

<a id="sym-204825"></a>

## FAVResource::GetOffset

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 53 · function

```
uint64 FAVResource::GetOffset() const
```

AST · строки 53–53

```
53 Возвращает Layout.Offset
```

<a id="sym-204826"></a>

## FAVResource::GetMemorySize

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 58 · function

```
uint64 FAVResource::GetMemorySize() const
```

AST · строки 58–58

```
58 Возвращает Layout.Size
```

<a id="sym-204827"></a>

## FAVResource::GetStride

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 63 · function

```
uint64 FAVResource::GetStride() const
```

AST · строки 63–63

```
63 Возвращает Layout.Stride
```

<a id="sym-204828"></a>

## FAVResource::FAVResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 65 · prototype

```
UE_API FAVResource::FAVResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout)
```

[Разбор связанной реализации](symbols-0205.md#sym-204534)

<a id="sym-204829"></a>

## FAVResource::~FAVResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 66 · prototype

```
FAVResource::~FAVResource()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204830"></a>

## FAVResource::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 73 · prototype

```
UE_API FAVResult FAVResource::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204535)

Комментарий исходника

```
Test if the underlying resource is usable or misconfigured.

@return Result of the operation, @see FAVResult.
```

<a id="sym-204831"></a>

## FAVResource::Lock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 78 · prototype

```
UE_API void FAVResource::Lock()
```

[Разбор связанной реализации](symbols-0205.md#sym-204536)

Комментарий исходника

```
Lock this resource for internal use. Is a blocking call until the lock can be taken.
```

<a id="sym-204832"></a>

## FAVResource::LockScope

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 85 · prototype

```
UE_API FScopeLock FAVResource::LockScope()
```

[Разбор связанной реализации](symbols-0205.md#sym-204537)

Комментарий исходника

```
Lock this resource for internal use, within the current scope. Is a blocking call until the lock can be taken.

@return The lock object. Capture this, because when it goes out of scope it will unlock the resource.
```

<a id="sym-204833"></a>

## FAVResource::Unlock

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 90 · prototype

```
UE_API void FAVResource::Unlock()
```

[Разбор связанной реализации](symbols-0205.md#sym-204538)

Комментарий исходника

```
Release this resource for external use.
```

<a id="sym-204834"></a>

## FAVResource::PinMapping

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResource.h, строка 99 · function

```
TSharedPtr<TMapping> & FAVResource::PinMapping()
```

Границы Ctags · строки 99–102

```
101 Возвращает Mappings.Edit<TMapping>()
```

<a id="sym-204835"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAVCodecs,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-204836"></a>

## ToString

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 78 · prototype

```
FString ToString(EAVResult Result)
```

[Разбор связанной реализации](symbols-0205.md#sym-204540)

Комментарий исходника

```
AVResult string parser.

MAINTAINER NOTE: When adding a new EAVResult value, add a matching case statement to this.
```

<a id="sym-204837"></a>

## FAVResult::Log

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 98 · function

```
void FAVResult::Log(EAVResult Value,FString const & Message="",FString const & Vendor="",int32 VendorValue=EMPTY_VENDOR_VALUE)
```

AST · строки 98–101

```
100 Вызывает FAVResult(Value, Message, Vendor, VendorValue).Log()
```

<a id="sym-204838"></a>

## FAVResult::FAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 128 · prototype

```
FAVResult::FAVResult()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204839"></a>

## FAVResult::FAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 136 · function

```
FAVResult::FAVResult(EAVResult Value,FString const & Message="",FString const & Vendor="",int32 VendorValue=EMPTY_VENDOR_VALUE)
```

AST · строки 136–143

```
137 Инициализирует — : Value(Value) , Message(Message) , Vendor(Vendor) , VendorValue(VendorValue) , bHandled(false)
142 Пустое тело функции.
```

<a id="sym-204840"></a>

## FAVResult::FAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 145 · function

```
FAVResult::FAVResult(FAVResult const & From)
```

AST · строки 145–153

```
146 Инициализирует — : Value(From.Value) , Message(From.Message) , Vendor(From.Vendor) , VendorValue(From.VendorValue) , bHandled(From.bHandled)
152 Записывает в const_cast<FAVResult&>(From).bHandled значение true
```

<a id="sym-204841"></a>

## FAVResult::~FAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 155 · function

```
FAVResult::~FAVResult()
```

AST · строки 155–162

```
158 Если (!bHandled && Value < EAVResult::Pending)
160   Вызывает Log()
```

<a id="sym-204842"></a>

## FAVResult::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 164 · function

```
FAVResult & FAVResult::operator =(FAVResult const & From)
```

Границы Ctags · строки 164–175

```
166 Записывает в Value значение From.Value
167 Записывает в Message значение From.Message
168 Записывает в Vendor значение From.Vendor
169 Записывает в VendorValue значение From.VendorValue
170 Записывает в bHandled значение From.bHandled
172 Записывает в const_cast<FAVResult&>(From).bHandled значение true
174 Возвращает *this
```

<a id="sym-204843"></a>

## FAVResult::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 177 · function

```
bool FAVResult::operator ==(EAVResult OtherValue) const
```

Результат определяет оператор == для левого операнда Value и правого операнда OtherValue.

AST · строки 177–180

```
179 Возвращает Value == OtherValue
```

<a id="sym-204844"></a>

## FAVResult::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 182 · function

```
bool FAVResult::operator !=(EAVResult OtherValue) const
```

AST · строки 182–185

```
184 Возвращает !(*this == OtherValue)
```

<a id="sym-204845"></a>

## FAVResult::operator bool

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 187 · function

```
FAVResult::operator bool() const
```

Возвращает результат IsSuccess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 187–190

```
189 Возвращает IsSuccess()
```

<a id="sym-204846"></a>

## FAVResult::IsFatal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 195 · function

```
bool FAVResult::IsFatal() const
```

AST · строки 195–198

```
197 Возвращает Value >= EAVResult::Fatal && Value < EAVResult::Error
```

<a id="sym-204847"></a>

## FAVResult::IsNotFatal

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 203 · function

```
bool FAVResult::IsNotFatal() const
```

AST · строки 203–206

```
205 Возвращает !IsFatal()
```

<a id="sym-204848"></a>

## FAVResult::IsError

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 211 · function

```
bool FAVResult::IsError() const
```

AST · строки 211–214

```
213 Возвращает Value >= EAVResult::Error && Value < EAVResult::Warning
```

<a id="sym-204849"></a>

## FAVResult::IsNotError

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 219 · function

```
bool FAVResult::IsNotError() const
```

AST · строки 219–222

```
221 Возвращает !IsError()
```

<a id="sym-204850"></a>

## FAVResult::IsWarning

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 227 · function

```
bool FAVResult::IsWarning() const
```

AST · строки 227–230

```
229 Возвращает Value >= EAVResult::Warning && Value < EAVResult::Pending
```

<a id="sym-204851"></a>

## FAVResult::IsNotWarning

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 235 · function

```
bool FAVResult::IsNotWarning() const
```

AST · строки 235–238

```
237 Возвращает !IsWarning()
```

<a id="sym-204852"></a>

## FAVResult::IsPending

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 243 · function

```
bool FAVResult::IsPending() const
```

Результат определяет оператор >= для левого операнда Value и правого операнда EAVResult::Pending.

AST · строки 243–246

```
245 Возвращает Value >= EAVResult::Pending
```

<a id="sym-204853"></a>

## FAVResult::IsNotPending

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 251 · function

```
bool FAVResult::IsNotPending() const
```

AST · строки 251–254

```
253 Возвращает !IsPending()
```

<a id="sym-204854"></a>

## FAVResult::IsSuccess

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 259 · function

```
bool FAVResult::IsSuccess() const
```

Результат определяет оператор >= для левого операнда Value и правого операнда EAVResult::Success.

AST · строки 259–262

```
261 Возвращает Value >= EAVResult::Success
```

<a id="sym-204855"></a>

## FAVResult::IsNotSuccess

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 267 · function

```
bool FAVResult::IsNotSuccess() const
```

AST · строки 267–270

```
269 Возвращает !IsSuccess()
```

<a id="sym-204856"></a>

## FAVResult::Handle

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 275 · prototype

```
FAVResult & FAVResult::Handle()
```

[Разбор связанной реализации](symbols-0205.md#sym-204542)

Комментарий исходника

```
Flag this result as handled, so that it won't be logged.
```

<a id="sym-204857"></a>

## FAVResult::ToString

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 282 · prototype

```
FString FAVResult::ToString() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204543)

Комментарий исходника

```
Convert this error into a readable string.

@return Pretty string.
```

<a id="sym-204858"></a>

## FAVResult::Log

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 287 · prototype

```
void FAVResult::Log() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204544)

Комментарий исходника

```
Logs this result to the internal AVCodecCore log category.
```

<a id="sym-204859"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 302 · prototype

```
TAVResult::TAVResult()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204860"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 304 · function

```
TAVResult::TAVResult(TReturnValue const & ReturnValue)
```

AST · строки 304–308

```
305 Инициализирует — : FAVResult(EAVResult::Success) , ReturnValue(ReturnValue)
307 Пустое тело функции.
```

<a id="sym-204861"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 310 · function

```
TAVResult::TAVResult(FAVResult const & Result)
```

AST · строки 310–314

```
311 Инициализирует — : FAVResult(Result) , ReturnValue(TReturnValue())
313 Пустое тело функции.
```

<a id="sym-204862"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 316 · function

```
TAVResult::TAVResult(TReturnValue const & ReturnValue,FAVResult const & Result)
```

AST · строки 316–320

```
317 Инициализирует — : FAVResult(Result) , ReturnValue(ReturnValue)
319 Пустое тело функции.
```

<a id="sym-204863"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 322 · function

```
TAVResult::TAVResult(EAVResult Value,FString const & Message="",FString const & Vendor="",int32 VendorValue=-1)
```

AST · строки 322–326

```
323 Инициализирует — : FAVResult(Value, Message, Vendor, VendorValue) , ReturnValue(TReturnValue())
325 Пустое тело функции.
```

<a id="sym-204864"></a>

## TAVResult::TAVResult

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 328 · function

```
TAVResult::TAVResult(TReturnValue const & ReturnValue,EAVResult Value,FString const & Message="",FString const & Vendor="",int32 VendorValue=-1)
```

AST · строки 328–332

```
329 Инициализирует — : FAVResult(Value, Message, Vendor, VendorValue) , ReturnValue(ReturnValue)
331 Пустое тело функции.
```

<a id="sym-204865"></a>

## TAVResult::operator TReturnValue&

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 334 · function

```
TAVResult::operator TReturnValue&()
```

Границы Ctags · строки 334–337

```
336 Возвращает ReturnValue
```

<a id="sym-204866"></a>

## TAVResult::operator TReturnValue const&

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVResult.h, строка 339 · function

```
TAVResult::operator TReturnValue const&() const
```

Границы Ctags · строки 339–342

```
341 Возвращает ReturnValue
```

<a id="sym-204867"></a>

## TResolvable::TResolvable

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 35 · prototype

```
TResolvable::TResolvable()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204868"></a>

## TResolvable::~TResolvable

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 36 · prototype

```
TResolvable::~TResolvable()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204869"></a>

## TResolvable::Get

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 38 · function

```
TObject * TResolvable::Get() const
```

Возвращает результат Resolved.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает Resolved.Get()
```

<a id="sym-204870"></a>

## TResolvable::operator ->

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 43 · function

```
TObject * TResolvable::operator ->() const
```

Возвращает результат Resolved.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает Resolved.Get()
```

<a id="sym-204871"></a>

## TResolvable::operator TSharedPtr<TObject>&

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 48 · function

```
TResolvable::operator TSharedPtr<TObject>&()
```

Границы Ctags · строки 48–51

```
50 Возвращает Resolved
```

<a id="sym-204872"></a>

## TResolvable::operator TSharedPtr<TObject>const&

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 53 · function

```
TResolvable::operator TSharedPtr<TObject>const&() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Resolved
```

<a id="sym-204873"></a>

## TResolvable::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 58 · function

```
bool TResolvable::operator ==(TResolvable<TObject,TArgs...> const & Other) const
```

Результат определяет оператор == для левого операнда Resolved и правого операнда Other.Resolved.

AST · строки 58–61

```
60 Возвращает Resolved == Other.Resolved
```

<a id="sym-204874"></a>

## TResolvable::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 63 · function

```
bool TResolvable::operator !=(TResolvable<TObject,TArgs...> const & Other) const
```

AST · строки 63–66

```
65 Возвращает !(*this == Other)
```

<a id="sym-204875"></a>

## TResolvable::ToSharedRef

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 68 · function

```
TSharedRef<TObject> TResolvable::ToSharedRef() const
```

Возвращает результат Resolved.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Resolved.ToSharedRef()
```

<a id="sym-204876"></a>

## TResolvable::IsResolved

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 79 · function

```
bool TResolvable::IsResolved(TArgs const &...Args) const
```

AST · строки 79–87

```
81 Если (Resolved.IsValid() && ResolvedArgs == MakeTuple(Args...))
83   Возвращает true
86 Возвращает false
```

<a id="sym-204877"></a>

## TResolvable::IsResolved

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 94 · function

```
bool TResolvable::IsResolved() const
```

AST · строки 94–97

```
96 Возвращает ResolvedArgs.ApplyAfter([this](TArgs const&... Args) { return IsResolved(Args...); })
```

<a id="sym-204878"></a>

## TResolvable::IsResolved::__anon620659590102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 96 · function

```
TResolvable::IsResolved::__anon620659590102(TArgs const&... Args)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — [this]
96 Возвращает IsResolved(Args...)
```

<a id="sym-204879"></a>

## TResolvable::Resolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 105 · function

```
bool TResolvable::Resolve(TArgs const &...Args)
```

AST · строки 105–116

```
107 Если (IsResolved(Args...))
109   Возвращает true
112 Записывает в ResolvedArgs значение MakeTuple(Args...)
113 Записывает в Resolved значение TryResolve(Args...)
115 Возвращает Resolved.IsValid()
```

<a id="sym-204880"></a>

## TResolvable::Reset

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 121 · function

```
void TResolvable::Reset()
```

AST · строки 121–127

```
123 Если (Resolved.IsValid())
125   Вызывает Resolved.Reset()
```

<a id="sym-204881"></a>

## TResolvable::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 136 · prototype

```
TSharedPtr<TObject> TResolvable::TryResolve(TArgs const &...Args)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204882"></a>

## TDelegated::TDelegated

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 155 · function

```
TDelegated::TDelegated(FDelegate const & Delegate)
```

AST · строки 155–158

```
156 Инициализирует — : Delegate(Delegate)
157 Пустое тело функции.
```

<a id="sym-204883"></a>

## TDelegated::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 161 · function

```
TSharedPtr<TObject> TDelegated::TryResolve(TArgs const &...Args)
```

AST · строки 161–167

```
163 Объявляет — TSharedPtr<TObject> OldResolved = *this;
164 Вызывает Delegate(OldResolved, Args...)
166 Возвращает OldResolved
```

<a id="sym-204884"></a>

## FTypeID::FTypeID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 191 · function

```
FTypeID::FTypeID(void * Raw)
```

AST · строки 191–194

```
192 Инициализирует — : Raw(Raw)
193 Пустое тело функции.
```

<a id="sym-204885"></a>

## FTypeID::Get

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 203 · prototype

```
FTypeID FTypeID::Get()
```

Комментарий исходника

```
Get the static ID of a type.

@tparam TType Type to identify. Must be exported by the REGISTER_TYPEID macro above or this will fail with a linker error.
```

<a id="sym-204886"></a>

## FTypeID::FTypeID

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 205 · prototype

```
FTypeID::FTypeID()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204887"></a>

## FTypeID::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 207 · function

```
bool FTypeID::operator ==(FTypeID const & Other) const
```

AST · строки 207–210

```
209 Возвращает Raw != nullptr && Raw == Other.Raw
```

<a id="sym-204888"></a>

## FTypeID::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 212 · function

```
bool FTypeID::operator !=(FTypeID const & Other) const
```

AST · строки 212–215

```
214 Возвращает !(*this == Other)
```

<a id="sym-204889"></a>

## GetTypeHash

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 217 · function

```
uint32 GetTypeHash(FTypeID const & Key)
```

AST · строки 217–220

```
219 Возвращает ::GetTypeHash(Key.Raw)
```

<a id="sym-204890"></a>

## TTypeMap::TTypeMap

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 236 · prototype

```
TTypeMap::TTypeMap()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204891"></a>

## TTypeMap::Contains

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 245 · function

```
bool TTypeMap::Contains() const
```

AST · строки 245–248

```
247 Возвращает Get<TType>().IsValid()
```

<a id="sym-204892"></a>

## TTypeMap::Get

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 257 · function

```
TSharedPtr<TType> const & TTypeMap::Get() const
```

Границы Ctags · строки 257–267

```
260 Если (TSharedPtr<TType>* Object = (TSharedPtr<TType>*)Objects.Find(FTypeID::Get<TType>()))
262   Возвращает *Object
265 Объявляет — static TSharedPtr<TType> Empty = nullptr;
266 Возвращает Empty
```

<a id="sym-204893"></a>

## TTypeMap::Set

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 276 · function

```
void TTypeMap::Set(TSharedPtr<TType> const & NewObject)
```

AST · строки 276–279

```
278 Вызывает Objects.Add(FTypeID::Get<TType>(), NewObject)
```

<a id="sym-204894"></a>

## TTypeMap::Edit

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 288 · function

```
TSharedPtr<TType> & TTypeMap::Edit()
```

Границы Ctags · строки 288–292

```
291 Возвращает *(TSharedPtr<TType>*)&Objects.FindOrAdd(FTypeID::Get<TType>())
```

<a id="sym-204895"></a>

## TTypeMap::Remove

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 300 · function

```
void TTypeMap::Remove(TSharedPtr<TType> const & NewContext)
```

AST · строки 300–303

```
302 Вызывает Objects.Remove(FTypeID::Get<TType>())
```

<a id="sym-204896"></a>

## FAPI::Get

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 325 · function

```
TAPI const & FAPI::Get()
```

Границы Ctags · строки 325–334

```
327 Объявляет — TSharedPtr<TAPI>& Singleton = Singletons.Edit<TAPI>();
328 Если (!Singleton.IsValid())
330   Записывает в Singleton значение MakeShared<TAPI>()
333 Возвращает *Singleton
```

<a id="sym-204897"></a>

## FAPI::Shutdown

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 342 · function

```
void FAPI::Shutdown()
```

AST · строки 342–345

```
344 Вызывает Singletons.Edit<TAPI>().Reset()
```

<a id="sym-204898"></a>

## FAPI::IsValid

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 352 · prototype

```
bool FAPI::IsValid() const
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204899"></a>

## FAPI::FAPI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 355 · prototype

```
FAPI::FAPI()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204900"></a>

## FAPI::~FAPI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/AVUtility.h, строка 356 · prototype

```
FAPI::~FAPI()
```

Явное объявление · строки 356–356

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204901"></a>

## FAudioDecoderConfig::FAudioDecoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 16 · function

```
FAudioDecoderConfig::FAudioDecoderConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 16–17

```
17 Инициализирует — : FAVConfig(Preset)
17 Пустое тело функции.
```

<a id="sym-204902"></a>

## TAudioDecoder::TWrapper::TWrapper

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 39 · function

```
TAudioDecoder::TWrapper::TWrapper(TSharedRef<TAudioDecoder<TChildResource,TChildConfig>> const & Child)
```

AST · строки 39–42

```
40 Инициализирует — : TAVCoder<TAudioDecoder, TResource, TConfig>::template TWrapper<TChildResource, TChildConfig>(Child)
41 Пустое тело функции.
```

<a id="sym-204903"></a>

## TAudioDecoder::TWrapper::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 44 · function

```
FAVResult TAudioDecoder::TWrapper::SendPacket(FAudioPacket const & Packet)
```

AST · строки 44–58

```
46 Если (!this->IsOpen())
48   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
51 Объявляет — FAVResult Result = this->ApplyConfig();
52 Если (Result.IsNotSuccess())
54   Возвращает Result
57 Возвращает this->Child->SendPacket(Packet)
```

<a id="sym-204904"></a>

## TAudioDecoder::TWrapper::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 60 · function

```
FAVResult TAudioDecoder::TWrapper::ReceiveFrame(TResolvableAudioResource<TResource> & InOutResource)
```

AST · строки 60–85

```
62 Если (!this->IsOpen())
64   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Decoder not open"))
67 Объявляет — TDelegatedAudioResource<TChildResource> WrappedResource([&InOutResource](TSharedPtr<TChildResource>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FAudioDescriptor const& Descriptor) { InOutResult = nullptr; if (InOutResource.Resolve(InDevice, Descriptor)) { InOutResult = InOutResource->template PinMapping<TChildResource>(); if (!InOutResult.IsValid() || InOutResult->Validate().IsNotSuccess()) { if (FAVExtension::TransformResource<TChildResource, TResource>(InOutResult, InOutResource).IsNotSuccess()) { InOutResult.Reset(); } } } });
84 Возвращает this->Child->ReceiveFrame(WrappedResource)
```

<a id="sym-204905"></a>

## TAudioDecoder::TWrapper::ReceiveFrame::__anon648d70370102

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 68 · function

```
TAudioDecoder::TWrapper::ReceiveFrame::__anon648d70370102(TSharedPtr<TChildResource>& InOutResult, TSharedPtr<FAVDevice> const& InDevice, FAudioDescriptor const& Descriptor)
```

Лямбда AST · строки 68–82

```
67 Захват лямбды — [&InOutResource]
69 Записывает в InOutResult значение nullptr
71 Если (InOutResource.Resolve(InDevice, Descriptor))
73   Записывает в InOutResult значение InOutResource->template PinMapping<TChildResource>()
74   Если (!InOutResult.IsValid() || InOutResult->Validate().IsNotSuccess())
76     Если (FAVExtension::TransformResource<TChildResource, TResource>(InOutResult, InOutResource).IsNotSuccess())
78       Вызывает InOutResult.Reset()
```

<a id="sym-204906"></a>

## TAudioDecoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 93 · function

```
FAudioDecoderConfig TAudioDecoder::GetMinimalConfig()
```

AST · строки 93–99

```
95 Объявляет — FAudioDecoderConfig MinimalConfig;
96 Вызывает FAVExtension::TransformConfig<FAudioDecoderConfig, TConfig>(MinimalConfig, this->GetPendingConfig())
98 Возвращает MinimalConfig
```

<a id="sym-204907"></a>

## TAudioDecoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 106 · function

```
void TAudioDecoder::SetMinimalConfig(FAudioDecoderConfig const & MinimalConfig)
```

AST · строки 106–109

```
108 Вызывает FAVExtension::TransformConfig<TConfig, FAudioDecoderConfig>(this->EditPendingConfig(), MinimalConfig)
```

<a id="sym-204908"></a>

## TAudioDecoder::ReceiveFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 127 · prototype

```
FAVResult TAudioDecoder::ReceiveFrame(TResolvableAudioResource<TResource> & InOutResource)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204909"></a>

## TAudioDecoder::SendPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 145 · prototype

```
FAVResult TAudioDecoder::SendPacket(FAudioPacket const & Packet)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204910"></a>

## TAudioDecoder::FlushFrames

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 152 · function

```
FAVResult TAudioDecoder::FlushFrames()
```

AST · строки 152–155

```
154 Возвращает SendPacket(FAudioPacket())
```

<a id="sym-204911"></a>

## TAudioDecoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 162 · prototype

```
FAudioDecoderConfig TAudioDecoder::GetMinimalConfig()
```

[Разбор связанной реализации](symbols-0205.md#sym-204906)

Комментарий исходника

```
Get generic configuration values.

@return The current minimal configuration.
```

<a id="sym-204912"></a>

## TAudioDecoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioDecoder.h, строка 169 · prototype

```
void TAudioDecoder::SetMinimalConfig(FAudioDecoderConfig const & MinimalConfig)
```

[Разбор связанной реализации](symbols-0205.md#sym-204907)

Комментарий исходника

```
Set generic configuration values.

@param MinimalConfig New minimal configuration to set.
```

<a id="sym-204913"></a>

## FAudioEncoderConfig::FAudioEncoderConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 20 · function

```
FAudioEncoderConfig::FAudioEncoderConfig(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 20–46

```
21 Инициализирует — : FAVConfig(Preset)
23 Выбор ветви — switch (Preset)
25   Ветка EAVPreset::UltraLowQuality
26     Записывает в Bitrate значение 12000 * 8
28     Выходит из ближайшего цикла или switch — break;
29   Ветка EAVPreset::LowQuality
30     Записывает в Bitrate значение 16000 * 8
32     Выходит из ближайшего цикла или switch — break;
33   Ветка EAVPreset::Default
34     Записывает в Bitrate значение 20000 * 8
36     Выходит из ближайшего цикла или switch — break;
37   Ветка EAVPreset::HighQuality
38     Записывает в Bitrate значение 24000 * 8
40     Выходит из ближайшего цикла или switch — break;
41   Ветка EAVPreset::Lossless
42     Записывает в Bitrate значение 28000 * 8
44     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-204914"></a>

## TAudioEncoder::TWrapper::TWrapper

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 68 · function

```
TAudioEncoder::TWrapper::TWrapper(TSharedRef<TAudioEncoder<TChildResource,TChildConfig>> const & Child)
```

AST · строки 68–71

```
69 Инициализирует — : TAVCoder<TAudioEncoder, TResource, TConfig>::template TWrapper<TChildResource, TChildConfig>(Child)
70 Пустое тело функции.
```

<a id="sym-204915"></a>

## TAudioEncoder::TWrapper::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 73 · function

```
FAVResult TAudioEncoder::TWrapper::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp)
```

AST · строки 73–106

```
75 Если (!this->IsOpen())
77   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
80 Объявляет — FAVResult Result = this->ApplyConfig();
81 Если (Result.IsNotSuccess())
83   Возвращает Result
86 Если (!Resource.IsValid())
88   Возвращает this->Child->SendFrame(nullptr, Timestamp)
91 Объявляет — FScopeLock const Lock = Resource->LockScope();
93 Объявляет — TSharedPtr<TChildResource>& MappedResource = Resource->template PinMapping<TChildResource>();
94 Если (!MappedResource.IsValid() || MappedResource->Validate().IsNotSuccess())
96   Записывает в Result значение FAVExtension::TransformResource<TChildResource, TResource>(MappedResource, Resource)
97   Если (Result.IsNotSuccess())
99     Вызывает MappedResource.Reset()
101     Возвращает Result
105 Возвращает this->Child->SendFrame(MappedResource, Timestamp)
```

<a id="sym-204916"></a>

## TAudioEncoder::TWrapper::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 108 · function

```
FAVResult TAudioEncoder::TWrapper::ReceivePacket(FAudioPacket & OutPacket)
```

AST · строки 108–116

```
110 Если (!this->IsOpen())
112   Возвращает FAVResult(EAVResult::ErrorInvalidState, TEXT("Encoder not open"))
115 Возвращает this->Child->ReceivePacket(OutPacket)
```

<a id="sym-204917"></a>

## TAudioEncoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 124 · function

```
FAudioEncoderConfig TAudioEncoder::GetMinimalConfig()
```

AST · строки 124–130

```
126 Объявляет — FAudioEncoderConfig MinimalConfig;
127 Вызывает FAVExtension::TransformConfig<FAudioEncoderConfig, TConfig>(MinimalConfig, this->GetPendingConfig())
129 Возвращает MinimalConfig
```

<a id="sym-204918"></a>

## TAudioEncoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 137 · function

```
void TAudioEncoder::SetMinimalConfig(FAudioEncoderConfig const & MinimalConfig)
```

AST · строки 137–140

```
139 Вызывает FAVExtension::TransformConfig<TConfig, FAudioEncoderConfig>(this->EditPendingConfig(), MinimalConfig)
```

<a id="sym-204919"></a>

## TAudioEncoder::SendFrame

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 159 · prototype

```
FAVResult TAudioEncoder::SendFrame(TSharedPtr<TResource> const & Resource,uint32 Timestamp)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204920"></a>

## TAudioEncoder::FlushPackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 166 · function

```
FAVResult TAudioEncoder::FlushPackets()
```

Возвращает результат SendFrame с аргументами nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает SendFrame(nullptr, 0)
```

<a id="sym-204921"></a>

## TAudioEncoder::FlushAndReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 176 · function

```
FAVResult TAudioEncoder::FlushAndReceivePackets(TArray<FAudioPacket> & OutPackets)
```

AST · строки 176–185

```
178 Объявляет — FAVResult Result = FlushPackets();
179 Если (Result.IsNotSuccess())
181   Возвращает Result
184 Возвращает this->ReceivePackets(OutPackets)
```

<a id="sym-204922"></a>

## TAudioEncoder::ReceivePacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 203 · prototype

```
FAVResult TAudioEncoder::ReceivePacket(FAudioPacket & OutPacket)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-204923"></a>

## TAudioEncoder::ReceivePackets

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 211 · function

```
FAVResult TAudioEncoder::ReceivePackets(TArray<FAudioPacket> & OutPackets)
```

AST · строки 211–222

```
213 Объявляет — FAVResult Result;
215 Объявляет — FAudioPacket Packet;
216 Цикл с условием — while ((Result = ReceivePacket(Packet)).IsSuccess())
218   Вызывает OutPackets.Add(Packet)
221 Возвращает Result
```

<a id="sym-204924"></a>

## TAudioEncoder::GetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 229 · prototype

```
FAudioEncoderConfig TAudioEncoder::GetMinimalConfig()
```

[Разбор связанной реализации](symbols-0205.md#sym-204917)

Комментарий исходника

```
Get generic configuration values.

@return The current minimal configuration.
```

<a id="sym-204925"></a>

## TAudioEncoder::SetMinimalConfig

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioEncoder.h, строка 236 · prototype

```
void TAudioEncoder::SetMinimalConfig(FAudioEncoderConfig const & MinimalConfig)
```

[Разбор связанной реализации](symbols-0205.md#sym-204918)

Комментарий исходника

```
Set generic configuration values.

@param MinimalConfig New minimal configuration to set.
```

<a id="sym-204926"></a>

## FAudioPacket::FAudioPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioPacket.h, строка 13 · prototype

```
FAudioPacket::FAudioPacket()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204927"></a>

## FAudioPacket::FAudioPacket

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioPacket.h, строка 14 · function

```
FAudioPacket::FAudioPacket(TSharedPtr<uint8> const & DataPtr,uint64 DataSize,uint64 Timestamp,uint64 Index)
```

AST · строки 14–17

```
15 Инициализирует — : FAVPacket(DataPtr, DataSize, Timestamp, Index)
16 Пустое тело функции.
```

<a id="sym-204928"></a>

## FAudioDescriptor::FAudioDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 53 · prototype

```
FAudioDescriptor::FAudioDescriptor()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204929"></a>

## FAudioDescriptor::FAudioDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 54 · function

```
FAudioDescriptor::FAudioDescriptor(uint32 NumSamples,float SampleDuration)
```

AST · строки 54–58

```
55 Инициализирует — : NumSamples(NumSamples) , SampleDuration(SampleDuration)
57 Пустое тело функции.
```

<a id="sym-204930"></a>

## FAudioDescriptor::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 60 · function

```
bool FAudioDescriptor::operator ==(FAudioDescriptor const & RHS) const
```

AST · строки 60–63

```
62 Возвращает NumSamples == RHS.NumSamples && SampleDuration == RHS.SampleDuration
```

<a id="sym-204931"></a>

## FAudioDescriptor::operator !=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 65 · function

```
bool FAudioDescriptor::operator !=(FAudioDescriptor const & RHS) const
```

AST · строки 65–68

```
67 Возвращает !(*this == RHS)
```

<a id="sym-204932"></a>

## FAudioResource::GetDescriptor

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 86 · function

```
FAudioDescriptor const & FAudioResource::GetDescriptor() const
```

Границы Ctags · строки 86–86

```
86 Возвращает Descriptor
```

<a id="sym-204933"></a>

## FAudioResource::GetNumSamples

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 91 · function

```
float FAudioResource::GetNumSamples() const
```

AST · строки 91–91

```
91 Возвращает Descriptor.NumSamples
```

<a id="sym-204934"></a>

## FAudioResource::GetSampleDuration

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 96 · function

```
float FAudioResource::GetSampleDuration() const
```

AST · строки 96–96

```
96 Возвращает Descriptor.SampleDuration
```

<a id="sym-204935"></a>

## FAudioResource::FAudioResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 98 · prototype

```
UE_API FAudioResource::FAudioResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FAudioDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204548)

<a id="sym-204936"></a>

## FAudioResource::~FAudioResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 99 · prototype

```
FAudioResource::~FAudioResource()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204937"></a>

## TAudioResource::GetContext

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 109 · function

```
TSharedPtr<TContext> TAudioResource::GetContext() const
```

AST · строки 109–109

```
109 Возвращает GetDevice()->template GetContext<TContext>()
```

<a id="sym-204938"></a>

## TAudioResource::TAudioResource

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 111 · function

```
TAudioResource::TAudioResource(TSharedRef<FAVDevice> const & Device,FAVLayout const & Layout,FAudioDescriptor const & Descriptor)
```

AST · строки 111–114

```
112 Инициализирует — : FAudioResource(Device, Layout, Descriptor)
113 Пустое тело функции.
```

<a id="sym-204939"></a>

## TPooledAudioResource::IsResolved

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 138 · function

```
bool TPooledAudioResource::IsResolved(TSharedPtr<FAVDevice> const & Device,FAudioDescriptor const & Descriptor) const
```

AST · строки 138–141

```
140 Возвращает TResolvableAudioResource<TResource>::IsResolved(Device, Descriptor) && Pool.Contains(this->Get())
```

<a id="sym-204940"></a>

## TPooledAudioResource::TryResolve

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/AudioResource.h, строка 144 · function

```
TSharedPtr<TResource> TPooledAudioResource::TryResolve(TSharedPtr<FAVDevice> const & Device,FAudioDescriptor const & Descriptor)
```

AST · строки 144–155

```
146 Цикл — for (int i = 0; i < Pool.Num(); ++i)
148   Если (Pool[i]->GetDevice() == Device && Pool[i]->GetDescriptor() == Descriptor)
150     Возвращает Pool[i]
154 Возвращает nullptr
```

<a id="sym-204941"></a>

## FAudioEncoderConfigAAC::FAudioEncoderConfigAAC

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Encoders/Configs/AudioEncoderConfigAAC.h, строка 13 · function

```
FAudioEncoderConfigAAC::FAudioEncoderConfigAAC(EAVPreset Preset=EAVPreset::Default)
```

AST · строки 13–16

```
14 Инициализирует — : FAudioEncoderConfig(Preset)
15 Пустое тело функции.
```

<a id="sym-204942"></a>

## FAudioContextCPU::FAudioContextCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Resources/AudioResourceCPU.h, строка 17 · prototype

```
UE_API FAudioContextCPU::FAudioContextCPU()
```

[Разбор связанной реализации](symbols-0205.md#sym-204552)

<a id="sym-204943"></a>

## FAudioResourceCPU::GetRaw

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Resources/AudioResourceCPU.h, строка 26 · function

```
TSharedPtr<float> const & FAudioResourceCPU::GetRaw() const
```

Границы Ctags · строки 26–26

```
26 Возвращает Raw
```

<a id="sym-204944"></a>

## FAudioResourceCPU::FAudioResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Resources/AudioResourceCPU.h, строка 28 · prototype

```
UE_API FAudioResourceCPU::FAudioResourceCPU(TSharedRef<FAVDevice> const & Device,TSharedPtr<float> const & Raw,FAVLayout const & Layout,FAudioDescriptor const & Descriptor)
```

[Разбор связанной реализации](symbols-0205.md#sym-204553)

<a id="sym-204945"></a>

## FAudioResourceCPU::~FAudioResourceCPU

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Resources/AudioResourceCPU.h, строка 29 · prototype

```
FAudioResourceCPU::~FAudioResourceCPU()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204946"></a>

## FAudioResourceCPU::Validate

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Audio/Resources/AudioResourceCPU.h, строка 31 · prototype

```
UE_API FAVResult FAudioResourceCPU::Validate() const
```

[Разбор связанной реализации](symbols-0205.md#sym-204554)

<a id="sym-204947"></a>

## FBitstreamSegment::U::U

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 36 · prototype

```
FBitstreamSegment::U::U()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204948"></a>

## FBitstreamSegment::U::U

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 37 · function

```
FBitstreamSegment::U::U(ValueType const & Value)
```

AST · строки 37–37

```
37 Инициализирует — : Value(Value)
37 Пустое тело функции.
```

<a id="sym-204949"></a>

## FBitstreamSegment::U::operator ValueType

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 39 · function

```
FBitstreamSegment::U::operator ValueType() const
```

Границы Ctags · строки 39–42

```
41 Возвращает Value
```

<a id="sym-204950"></a>

## FBitstreamSegment::U::AsBool

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 44 · function

```
bool FBitstreamSegment::U::AsBool() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 44–47

```
46 Возвращает Value != 0
```

<a id="sym-204951"></a>

## FBitstreamSegment::U::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 49 · function

```
U & FBitstreamSegment::U::operator =(ValueType const & From)
```

Границы Ctags · строки 49–54

```
51 Записывает в Value значение From
53 Возвращает *this
```

<a id="sym-204952"></a>

## FBitstreamSegment::UnsignedExpGolomb::UnsignedExpGolomb

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 66 · prototype

```
FBitstreamSegment::UnsignedExpGolomb::UnsignedExpGolomb()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204953"></a>

## FBitstreamSegment::UnsignedExpGolomb::UnsignedExpGolomb

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 67 · function

```
FBitstreamSegment::UnsignedExpGolomb::UnsignedExpGolomb(ValueType Value)
```

AST · строки 67–67

```
67 Инициализирует — : Value(Value)
67 Пустое тело функции.
```

<a id="sym-204954"></a>

## FBitstreamSegment::UnsignedExpGolomb::operator ValueType

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 69 · function

```
FBitstreamSegment::UnsignedExpGolomb::operator ValueType() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Value
```

<a id="sym-204955"></a>

## FBitstreamSegment::UnsignedExpGolomb::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 74 · function

```
UnsignedExpGolomb & FBitstreamSegment::UnsignedExpGolomb::operator =(ValueType From)
```

Границы Ctags · строки 74–79

```
76 Записывает в Value значение From
78 Возвращает *this
```

<a id="sym-204956"></a>

## FBitstreamSegment::SignedExpGolomb::SignedExpGolomb

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 93 · prototype

```
FBitstreamSegment::SignedExpGolomb::SignedExpGolomb()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204957"></a>

## FBitstreamSegment::SignedExpGolomb::SignedExpGolomb

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 94 · function

```
FBitstreamSegment::SignedExpGolomb::SignedExpGolomb(ValueType Value)
```

AST · строки 94–94

```
94 Инициализирует — : Value(Value)
94 Пустое тело функции.
```

<a id="sym-204958"></a>

## FBitstreamSegment::SignedExpGolomb::operator ValueType

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 96 · function

```
FBitstreamSegment::SignedExpGolomb::operator ValueType() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Value
```

<a id="sym-204959"></a>

## FBitstreamSegment::SignedExpGolomb::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 101 · function

```
SignedExpGolomb & FBitstreamSegment::SignedExpGolomb::operator =(ValueType From)
```

Границы Ctags · строки 101–106

```
103 Записывает в Value значение From
105 Возвращает *this
```

<a id="sym-204960"></a>

## FBitstreamReader::FBitstreamReader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 118 · function

```
FBitstreamReader::FBitstreamReader(uint8 * Data,uint64 DataSize,uint64 BytePosition=0,uint8 BitPosition=0)
```

AST · строки 118–124

```
119 Инициализирует — : Data(Data) , DataSize(DataSize) , BytePosition(BytePosition) , BitPosition(BitPosition)
123 Пустое тело функции.
```

<a id="sym-204961"></a>

## FBitstreamReader::IsByteAligned

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 126 · function

```
bool FBitstreamReader::IsByteAligned() const
```

AST · строки 126–129

```
128 Возвращает (BitPosition & 7) == 0
```

<a id="sym-204962"></a>

## FBitstreamReader::GetDataRemaining

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 131 · function

```
uint8 * FBitstreamReader::GetDataRemaining() const
```

AST · строки 131–134

```
133 Возвращает Data + BytePosition
```

<a id="sym-204963"></a>

## FBitstreamReader::NumBytesRemaining

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 136 · function

```
uint64 FBitstreamReader::NumBytesRemaining() const
```

AST · строки 136–139

```
138 Возвращает DataSize - BytePosition
```

<a id="sym-204964"></a>

## FBitstreamReader::NumBitsRemaining

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 141 · function

```
uint64 FBitstreamReader::NumBitsRemaining() const
```

AST · строки 141–144

```
143 Возвращает NumBytesRemaining() * 8 + (BitPosition ? 8 - BitPosition : 0)
```

<a id="sym-204965"></a>

## FBitstreamReader::Seek

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 146 · function

```
void FBitstreamReader::Seek(uint64 NewBytePosition,uint32 NewBitPosition=0)
```

AST · строки 146–150

```
148 Записывает в BytePosition значение FMath::Min(DataSize, NewBytePosition)
149 Записывает в BitPosition значение FMath::Min(8u, NewBitPosition)
```

<a id="sym-204966"></a>

## FBitstreamReader::SkipBytes

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 152 · function

```
void FBitstreamReader::SkipBytes(uint64 NumBytes)
```

AST · строки 152–155

```
154 Обновляет BytePosition операцией += с NumBytes
```

<a id="sym-204967"></a>

## FBitstreamReader::SkipBits

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 157 · function

```
void FBitstreamReader::SkipBits(uint64 NumBits)
```

AST · строки 157–161

```
159 Вызывает SkipBytes(NumBits >> 3)
160 Вызывает ReadBits(NumBits & 7)
```

<a id="sym-204968"></a>

## FBitstreamReader::PeekBits

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 163 · function

```
uint32 FBitstreamReader::PeekBits(uint64 NumBits) const
```

AST · строки 163–229

```
165 Вызывает verifyf(NumBits <= 32, TEXT("This function can return at most 32 bits!"))
167 Если (NumBits == 0)
169   Возвращает 0
171 Иначе
173   Объявляет — uint32 PeekBytePosition = BytePosition + (BitPosition >> 3);
174   Объявляет — uint32 PeekBitPosition = BitPosition & 7;
176   Объявляет — uint32 Result;
177   Объявляет — uint64 const PeekBytesRemaining = NumBytesRemaining();
178   Если (PeekBytesRemaining >= 4)
180     Ветка препроцессора — #if defined(_MSC_VER)
181       Записывает в Result значение _byteswap_ulong(*(uint32*)(Data + PeekBytePosition))
182       Ветка препроцессора — #else
183         Записывает в Result значение __builtin_bswap32(*(uint32*)(Data + PeekBytePosition))
186   Иначе
188     Если (PeekBytesRemaining == 3)
190       Записывает в Result значение ((uint32)Data[PeekBytePosition + 0] << 24) | ((uint32)Data[PeekBytePosition + 1] << 16) | ((uint32)Data[PeekBytePosition + 2] << 8)
192     Иначе
192       Если (PeekBytesRemaining == 2)
194         Записывает в Result значение ((uint32)Data[PeekBytePosition + 0] << 24) | ((uint32)Data[PeekBytePosition + 1] << 16)
196       Иначе
196         Если (PeekBytesRemaining == 1)
198           Записывает в Result значение ((uint32)Data[PeekBytePosition + 0] << 24)
200         Иначе
202           Записывает в Result значение 0
207   Если (PeekBitPosition == 0)
209     Записывает в Result значение Result >> (32 - NumBits)
210     Возвращает Result
212   Иначе
214     Объявляет — uint32 w0 = Result;
215     Объявляет — uint8 w1;
216     Если (PeekBytesRemaining > 4)
218       Записывает в w1 значение *(uint8*)(Data + PeekBytePosition + 4)
220     Иначе
222       Записывает в w1 значение 0
224     Записывает в Result значение (w0 << PeekBitPosition) | uint32(w1 >> (8 - PeekBitPosition))
225     Записывает в Result значение Result >> (32 - NumBits)
226     Возвращает Result
```

<a id="sym-204969"></a>

## FBitstreamReader::ReadBits

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 231 · function

```
uint32 FBitstreamReader::ReadBits(uint64 NumBits)
```

AST · строки 231–240

```
233 Объявляет — uint32 const Result = PeekBits(NumBits);
235 Объявляет — uint32 const NewBitPosition = BitPosition + NumBits;
236 Обновляет BytePosition операцией += с NewBitPosition >> 3
237 Записывает в BitPosition значение NewBitPosition & 7
239 Возвращает Result
```

<a id="sym-204970"></a>

## FBitstreamReader::ReadBits64

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 242 · function

```
uint64 FBitstreamReader::ReadBits64(uint64 NumBits)
```

AST · строки 242–255

```
244 Если (NumBits <= 32)
246   Возвращает ReadBits(NumBits)
248 Иначе
250   Объявляет — uint32 const UpperResult = ReadBits(NumBits - 32);
251   Объявляет — uint32 const LowerResult = ReadBits(32);
253   Возвращает (uint64(UpperResult) << 32ULL) | uint64(LowerResult)
```

<a id="sym-204971"></a>

## FBitstreamReader::ReadBits

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 258 · function

```
void FBitstreamReader::ReadBits(TOutput & Output,uint64 NumBits)
```

AST · строки 258–265

```
260 Вызывает verifyf(NumBits <= static_cast<uint64>(sizeof(TOutput)) * 8, TEXT("Attempted to read more bits than we can hold!"))
262 Объявляет — uint64 const Bits = NumBits > 32 ? ReadBits64(NumBits) : ReadBits(NumBits);
264 Вызывает FMemory::Memcpy(&Output, &Bits, (NumBits + 7) >> 3)
```

<a id="sym-204972"></a>

## FBitstreamReader::Read

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 268 · function

```
void FBitstreamReader::Read(TOutput & Output)
```

Передаёт управление ReadBits с аргументами Output, TBitSizeOf<TOutput>::Value. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает ReadBits(Output, TBitSizeOf<TOutput>::Value)
```

<a id="sym-204973"></a>

## FBitstreamReader::Read

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 274 · function

```
void FBitstreamReader::Read(FBitstreamSegment::UnsignedExpGolomb<ValueType> & Output)
```

AST · строки 274–290

```
276 Объявляет — int32 lz = -1;
277 Цикл — for (uint32 b = 0; b == 0; ++lz)
279   Записывает в b значение ReadBits(1)
282 Если (lz > 0)
284   Записывает в Output значение static_cast<ValueType>(((1 << lz) | ReadBits(lz)) - 1)
286 Иначе
288   Записывает в Output значение static_cast<ValueType>(0u)
```

<a id="sym-204974"></a>

## FBitstreamReader::Read

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 293 · function

```
void FBitstreamReader::Read(FBitstreamSegment::SignedExpGolomb<ValueType> & Output)
```

AST · строки 293–299

```
295 Объявляет — FBitstreamSegment::UE c;
296 Вызывает Read(c)
298 Записывает в Output значение c & 1 ? ValueType((c + 1) >> 1) : -ValueType((c + 1) >> 1)
```

<a id="sym-204975"></a>

## FBitstreamReader::Read

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 302 · function

```
void FBitstreamReader::Read(TOutput & Output,TOutputs &...Outputs)
```

AST · строки 302–306

```
304 Вызывает Read(Output)
305 Вызывает Read(Outputs...)
```

<a id="sym-204976"></a>

## FBitstreamSegment::U::U

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 323 · prototype

```
FBitstreamSegment::U::U()
```

Явное объявление · строки 323–323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-204977"></a>

## FBitstreamSegment::U::U

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 324 · function

```
FBitstreamSegment::U::U(uint32 const & Value)
```

AST · строки 324–324

```
324 Инициализирует — : Value(Value)
324 Пустое тело функции.
```

<a id="sym-204978"></a>

## FBitstreamSegment::U::operator uint32

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 326 · function

```
FBitstreamSegment::U::operator uint32() const
```

Границы Ctags · строки 326–329

```
328 Возвращает Value
```

<a id="sym-204979"></a>

## FBitstreamSegment::U::operator =

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 331 · function

```
U & FBitstreamSegment::U::operator =(uint32 From)
```

Границы Ctags · строки 331–335

```
333 Записывает в Value значение From
334 Возвращает *this
```

<a id="sym-204980"></a>

## FBitstreamReader::Read

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Utils/BitstreamReader.h, строка 345 · prototype

```
void FBitstreamReader::Read(FBitstreamSegment::U<0> & Output)
```

Явное объявление · строки 345–345

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-204981"></a>

## UE::AVCodecCore::H264::operator |

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 156 · function

```
EH264ConstraintFlag UE::AVCodecCore::H264::operator |(EH264ConstraintFlag const & lhs,EH264ConstraintFlag const & rhs)
```

AST · строки 156–159

```
158 Возвращает (EH264ConstraintFlag)(static_cast<uint8>(lhs) | static_cast<uint8>(rhs))
```

<a id="sym-204982"></a>

## UE::AVCodecCore::H264::operator &

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 161 · function

```
EH264ConstraintFlag UE::AVCodecCore::H264::operator &(EH264ConstraintFlag const & lhs,EH264ConstraintFlag const & rhs)
```

AST · строки 161–164

```
163 Возвращает (EH264ConstraintFlag)(static_cast<uint8>(lhs) & static_cast<uint8>(rhs))
```

<a id="sym-204983"></a>

## UE::AVCodecCore::H264::operator |=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 166 · function

```
EH264ConstraintFlag UE::AVCodecCore::H264::operator |=(EH264ConstraintFlag const & lhs,EH264ConstraintFlag const & rhs)
```

AST · строки 166–169

```
168 Возвращает (EH264ConstraintFlag)(static_cast<uint8>(lhs) | static_cast<uint8>(rhs))
```

<a id="sym-204984"></a>

## UE::AVCodecCore::H264::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 171 · function

```
bool UE::AVCodecCore::H264::operator ==(EH264ConstraintFlag lhs,EH264ConstraintFlag rhs)
```

AST · строки 171–174

```
173 Возвращает static_cast<uint8>(lhs) == (static_cast<uint8>(lhs) & static_cast<uint8>(rhs))
```

<a id="sym-204985"></a>

## UE::AVCodecCore::H264::operator &

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 176 · function

```
uint8 UE::AVCodecCore::H264::operator &(uint8 const & lhs,EH264ConstraintFlag const & rhs)
```

AST · строки 176–179

```
178 Возвращает lhs & static_cast<uint8>(rhs)
```

<a id="sym-204986"></a>

## UE::AVCodecCore::H264::EBSPtoRBSP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 251 · function

```
int32 UE::AVCodecCore::H264::EBSPtoRBSP(uint8 * OutBuf,const uint8 * InBuf,int32 NumBytesIn)
```

AST · строки 251–272

```
253 Объявляет — uint8* OutBase = OutBuf;
254 Цикл с условием — while (NumBytesIn-- > 0)
256   Объявляет — uint8 b = *InBuf++;
257   Записывает в *OutBuf++ значение b
258   Если (b == 0)
260     Если (NumBytesIn > 1)
262       Если (InBuf[0] == 0x00 && InBuf[1] == 0x03)
264         Записывает в *OutBuf++ значение 0x00
265         Обновляет InBuf операцией += с 2
266         Обновляет NumBytesIn операцией -= с 2
271 Возвращает OutBuf - OutBase
```

<a id="sym-204987"></a>

## UE::AVCodecCore::H264::FindNALUs

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 283 · prototype

```
FAVResult UE::AVCodecCore::H264::FindNALUs(FVideoPacket const & InPacket,TArray<FNaluH264> & FoundNalus)
```

[Разбор связанной реализации](symbols-0205.md#sym-204555)

<a id="sym-204988"></a>

## UE::AVCodecCore::H264::ScaleListToWeightScale

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 357 · function

```
void UE::AVCodecCore::H264::ScaleListToWeightScale(const bool bIsFrame,const uint8 * ScalingList,const uint8 ListSize,uint8 * OutWeightList)
```

AST · строки 357–371

```
360 Цикл — for (uint8 i = 0; i < ListSize; i++)
362   Если (ListSize == 16)
364     Записывает в OutWeightList[i] значение ScalingList[bIsFrame ? ZigZag4x4[i] : FieldScan4x4[i]]
366   Иначе
368     Записывает в OutWeightList[i] значение ScalingList[bIsFrame ? ZigZag8x8[i] : FieldScan8x8[i]]
```

<a id="sym-204989"></a>

## UE::AVCodecCore::H264::SPS_t::GetProfile

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 455 · function

```
EH264Profile UE::AVCodecCore::H264::SPS_t::GetProfile() const
```

AST · строки 455–466

```
457 Перебор — for (FH264ProfileDefinition const& H264Profile : GH264ProfileDefinitions)
459   Если (profile_idc == H264Profile.PIDC && (constraint_flags == H264Profile.ConstraintFlags))
461     Возвращает H264Profile.Profile
465 Возвращает EH264Profile::MAX
```

<a id="sym-204990"></a>

## UE::AVCodecCore::H264::ParseSPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 469 · prototype

```
FAVResult UE::AVCodecCore::H264::ParseSPS(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> & OutMapSPS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204559)

<a id="sym-204991"></a>

## UE::AVCodecCore::H264::ParsePPS

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 504 · prototype

```
FAVResult UE::AVCodecCore::H264::ParsePPS(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> & OutMapPPS)
```

[Разбор связанной реализации](symbols-0205.md#sym-204560)

<a id="sym-204992"></a>

## UE::AVCodecCore::H264::ParseSliceHeader

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 559 · prototype

```
FAVResult UE::AVCodecCore::H264::ParseSliceHeader(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,TMap<uint32,SPS_t> const & InMapSPS,TMap<uint32,PPS_t> const & InMapPPS,Slice_t & OutSlice)
```

[Разбор связанной реализации](symbols-0205.md#sym-204562)

<a id="sym-204993"></a>

## UE::AVCodecCore::H264::ParseSEI

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH264.h, строка 566 · prototype

```
FAVResult UE::AVCodecCore::H264::ParseSEI(FBitstreamReader & Bitstream,FNaluH264 const & InNaluInfo,SEI_t & OutSEI)
```

[Разбор связанной реализации](symbols-0205.md#sym-204556)

<a id="sym-204994"></a>

## UE::AVCodecCore::H265::CheckProfileCompatabilityFlag

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 168 · function

```
bool UE::AVCodecCore::H265::CheckProfileCompatabilityFlag(uint32 const & profile_compatibility_flag,EH265ProfileIDC const & H265ProfileIdc)
```

AST · строки 168–172

```
170 Объявляет — const uint32 tempFlag = 1U << static_cast<uint32>(H265ProfileIdc);
171 Возвращает (profile_compatibility_flag & tempFlag) == tempFlag
```

<a id="sym-204995"></a>

## UE::AVCodecCore::H265::operator |

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 191 · function

```
EH265ConstraintFlag UE::AVCodecCore::H265::operator |(EH265ConstraintFlag const & lhs,EH265ConstraintFlag const & rhs)
```

AST · строки 191–194

```
193 Возвращает (EH265ConstraintFlag)(static_cast<uint16>(lhs) | static_cast<uint16>(rhs))
```

<a id="sym-204996"></a>

## UE::AVCodecCore::H265::operator &

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 196 · function

```
EH265ConstraintFlag UE::AVCodecCore::H265::operator &(EH265ConstraintFlag const & lhs,EH265ConstraintFlag const & rhs)
```

AST · строки 196–199

```
198 Возвращает (EH265ConstraintFlag)(static_cast<uint16>(lhs) & static_cast<uint16>(rhs))
```

<a id="sym-204997"></a>

## UE::AVCodecCore::H265::operator |=

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 201 · function

```
EH265ConstraintFlag UE::AVCodecCore::H265::operator |=(EH265ConstraintFlag const & lhs,EH265ConstraintFlag const & rhs)
```

AST · строки 201–204

```
203 Возвращает (EH265ConstraintFlag)(static_cast<uint16>(lhs) | static_cast<uint16>(rhs))
```

<a id="sym-204998"></a>

## UE::AVCodecCore::H265::operator ==

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 206 · function

```
bool UE::AVCodecCore::H265::operator ==(EH265ConstraintFlag lhs,EH265ConstraintFlag rhs)
```

AST · строки 206–209

```
208 Возвращает static_cast<uint16>(lhs) == (static_cast<uint16>(lhs) & static_cast<uint8>(rhs))
```

<a id="sym-204999"></a>

## UE::AVCodecCore::H265::operator &

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 211 · function

```
uint8 UE::AVCodecCore::H265::operator &(uint16 const & lhs,EH265ConstraintFlag const & rhs)
```

AST · строки 211–214

```
213 Возвращает lhs & static_cast<uint16>(rhs)
```

<a id="sym-205000"></a>

## UE::AVCodecCore::H265::EBSPtoRBSP

Plugins/Experimental/AVCodecs/AVCodecsCore/Source/AVCodecsCore/Public/Video/CodecUtils/CodecUtilsH265.h, строка 279 · function

```
int32 UE::AVCodecCore::H265::EBSPtoRBSP(uint8 * OutBuf,const uint8 * InBuf,int32 NumBytesIn)
```

AST · строки 279–300

```
281 Объявляет — uint8* OutBase = OutBuf;
282 Цикл с условием — while (NumBytesIn-- > 0)
284   Объявляет — uint8 b = *InBuf++;
285   Записывает в *OutBuf++ значение b
286   Если (b == 0)
288     Если (NumBytesIn > 1)
290       Если (InBuf[0] == 0x00 && InBuf[1] == 0x03)
292         Записывает в *OutBuf++ значение 0x00
293         Обновляет InBuf операцией += с 2
294         Обновляет NumBytesIn операцией -= с 2
299 Возвращает OutBuf - OutBase
```

