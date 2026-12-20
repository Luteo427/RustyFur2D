# Записи 357001–358000

[По модулям](README.md) · [Предыдущий том](symbols-0357.md) · [Следующий том](symbols-0359.md)

<a id="sym-357001"></a>

## UWebAPISubsystem::UWebAPISubsystem

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 61 · function

```
UWebAPISubsystem::UWebAPISubsystem()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-357002"></a>

## UWebAPISubsystem::MakeOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 65 · function

```
TObjectPtr<UWebAPIOperationObject> UWebAPISubsystem::MakeOperation(const UWebAPIDeveloperSettings * InSettings,const TSubclassOf<UWebAPIOperationObject> & InClass)
```

AST · строки 65–78

```
67 Вызывает check(InClass)
69 Если (!bUsePooling)
71   Возвращает NewObject<UWebAPIOperationObject>(this, InClass)
74 Объявляет — FName ClassName = InClass->GetFName();
75 Объявляет — FWebAPIPooledOperation& NamedOperationPool = OperationPool.FindOrAdd(MoveTemp(ClassName));
76 Записывает в NamedOperationPool.ItemClass значение InClass
77 Возвращает NamedOperationPool.Pop()
```

<a id="sym-357003"></a>

## UWebAPISubsystem::ReleaseOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 80 · function

```
void UWebAPISubsystem::ReleaseOperation(const TSubclassOf<UWebAPIOperationObject> & InClass,const TObjectPtr<UWebAPIOperationObject> & InOperation)
```

AST · строки 80–92

```
82 Вызывает check(InClass)
84 Если (!bUsePooling)
86   Завершает вызов без значения
89 Объявляет — FName ClassName = InClass->GetFName();
90 Объявляет — FWebAPIPooledOperation& NamedOperationPool = OperationPool.FindOrAdd(MoveTemp(ClassName));
91 Вызывает NamedOperationPool.Push(InOperation)
```

<a id="sym-357004"></a>

## UWebAPISubsystem::MakeHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 94 · function

```
TFuture<TTuple<TSharedPtr<IHttpResponse,ESPMode::ThreadSafe>,bool>> UWebAPISubsystem::MakeHttpRequest(const FString & InVerb,TUniqueFunction<void (const TSharedRef<IHttpRequest,ESPMode::ThreadSafe>)> OnRequestCreated)
```

AST · строки 94–115

```
96 Вызывает check(!InVerb.IsEmpty())
98 Объявляет — const TSharedPtr<TPromise<TTuple<FHttpResponsePtr, bool>>, ESPMode::ThreadSafe> Promise = MakeShared<TPromise<TTuple<FHttpResponsePtr, bool>>, ESPMode::ThreadSafe>();
100 Объявляет — FHttpModule& HttpModule = FHttpModule::Get();
102 Объявляет — const TSharedRef<IHttpRequest, ESPMode::ThreadSafe>& HttpRequest = RequestBuffer.Emplace_GetRef(HttpModule.CreateRequest());
103 Вызывает HttpRequest->SetVerb(InVerb)
105 Вызывает HttpRequest->OnProcessRequestComplete().BindLambda( [&, Promise](FHttpRequestPtr InRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful) { Promise->SetValue(MakeTuple(InResponse, bInWasSuccessful)); })
112 Вызывает OnRequestCreated(HttpRequest)
114 Возвращает Promise->GetFuture()
```

<a id="sym-357005"></a>

## UWebAPISubsystem::MakeHttpRequest::__anonbf2175d00102

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 107 · function

```
UWebAPISubsystem::MakeHttpRequest::__anonbf2175d00102(FHttpRequestPtr InRequestPtr, FHttpResponsePtr InResponse, bool bInWasSuccessful)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — [&, Promise]
108 Вызывает Promise->SetValue(MakeTuple(InResponse, bInWasSuccessful))
```

<a id="sym-357006"></a>

## UWebAPISubsystem::RetryRequestsForHost

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 117 · function

```
void UWebAPISubsystem::RetryRequestsForHost(const FString & InHost)
```

AST · строки 117–125

```
120 Если (const TArray<TSharedRef<IHttpRequest>>* Requests = HostRequestBuffer.Find(InHost))
122   Вызывает RequestBuffer.Append(*Requests)
123   Вызывает HostRequestBuffer.Remove(InHost)
```

<a id="sym-357007"></a>

## UWebAPISubsystem::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 127 · function

```
void UWebAPISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 127–132

```
129 Вызывает Super::Initialize(Collection)
131 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().AddUObject(this, &UWebAPISubsystem::OnEndPlayMap)
```

<a id="sym-357008"></a>

## UWebAPISubsystem::Deinitialize

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 134 · function

```
void UWebAPISubsystem::Deinitialize()
```

AST · строки 134–139

```
136 Вызывает FGameDelegates::Get().GetEndPlayMapDelegate().RemoveAll(this)
138 Вызывает Super::Deinitialize()
```

<a id="sym-357009"></a>

## UWebAPISubsystem::GetTickableTickType

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 141 · function

```
ETickableTickType UWebAPISubsystem::GetTickableTickType() const
```

AST · строки 141–148

```
143 Если (IsTemplate())
145   Возвращает ETickableTickType::Never
147 Возвращает ETickableTickType::Always
```

<a id="sym-357010"></a>

## UWebAPISubsystem::Tick

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 150 · function

```
void UWebAPISubsystem::Tick(float DeltaTime)
```

AST · строки 150–193

```
152 Цикл — for(auto It = RequestBuffer.CreateIterator(); It; ++It)
154   Объявляет — TSharedRef<IHttpRequest>& Request = *It;
155   Объявляет — const EHttpRequestStatus::Type RequestStatus = Request->GetStatus();
156   Если (RequestStatus == EHttpRequestStatus::NotStarted)
158     Вызывает Request->ProcessRequest()
160   Иначе
160     Если (RequestStatus == EHttpRequestStatus::Failed)
162       Если (Request->GetFailureReason() == EHttpFailureReason::ConnectionError)
164         Вызывает Request->ProcessRequest()
166       Иначе
169         Если (Request->GetResponse().IsValid())
171           Если (Request->GetResponse()->GetResponseCode() == EHttpResponseCodes::Denied)
173             Объявляет — FString Host = UWebAPIUtilities::GetHostFromUrl(Request->GetURL());
175             Объявляет — TArray<TSharedRef<IHttpRequest>>& HostRequests = HostRequestBuffer.FindOrAdd(Host);
177             Если (HostRequests.Num() <= CVarMaxDeniedHttpRetryCount->GetInt())
179               Вызывает HostRequests.Add(Request)
180               Вызывает HostRequestBuffer.Add(Host)
183             Вызывает It.RemoveCurrent()
185             Переходит к следующей итерации — continue;
189         Вызывает It.RemoveCurrent()
```

<a id="sym-357011"></a>

## UWebAPISubsystem::GetStatId

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 195 · function

```
TStatId UWebAPISubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UWebAPISubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UWebAPISubsystem, STATGROUP_Tickables)
```

<a id="sym-357012"></a>

## UWebAPISubsystem::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 200 · function

```
bool UWebAPISubsystem::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

AST · строки 200–213

```
202 Объявляет — const TArray<TSharedPtr<FWebAPIAuthenticationSchemeHandler>>& AuthenticationHandlers = InSettings->GetAuthenticationHandlers();
203 Перебор — for(const TSharedPtr<FWebAPIAuthenticationSchemeHandler>& AuthenticationHandler : AuthenticationHandlers)
206   Если (AuthenticationHandler->HandleHttpRequest(InRequest, InSettings))
208     Возвращает true
212 Возвращает false
```

<a id="sym-357013"></a>

## UWebAPISubsystem::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 215 · function

```
bool UWebAPISubsystem::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

AST · строки 215–234

```
217 Вызывает check(InSettings)
220 Если (InResponseCode == EHttpResponseCodes::Denied)
222   Объявляет — const TArray<TSharedPtr<FWebAPIAuthenticationSchemeHandler>>& AuthenticationHandlers = InSettings->GetAuthenticationHandlers();
223   Перебор — for(const TSharedPtr<FWebAPIAuthenticationSchemeHandler>& AuthenticationHandler : AuthenticationHandlers)
226     Если (AuthenticationHandler->HandleHttpResponse(InResponseCode, InResponse, bInWasSuccessful, InSettings))
228       Выходит из ближайшего цикла или switch — break;
233 Возвращает InSettings->HandleHttpResponse(InResponseCode, InResponse, bInWasSuccessful, InSettings)
```

<a id="sym-357014"></a>

## UWebAPISubsystem::OnEndPlayMap

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPISubsystem.cpp, строка 236 · function

```
void UWebAPISubsystem::OnEndPlayMap()
```

Передаёт управление OperationPool.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает OperationPool.Empty()
```

<a id="sym-357015"></a>

## UWebAPIUtilities::GetResponseMessage

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIUtilities.cpp, строка 6 · function

```
const FText & UWebAPIUtilities::GetResponseMessage(const FWebAPIMessageResponse & MessageResponse)
```

Возвращает результат MessageResponse.GetMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 6–9

```
8 Возвращает MessageResponse.GetMessage()
```

<a id="sym-357016"></a>

## UWebAPIUtilities::GetHostFromUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Private/WebAPIUtilities.cpp, строка 11 · function

```
FString UWebAPIUtilities::GetHostFromUrl(const FString & InUrl)
```

AST · строки 11–24

```
13 Объявляет — FString SchemeName;
14 Вызывает FParse::SchemeNameFromURI(*InUrl, SchemeName)
15 Объявляет — FString Host = InUrl.Replace(*(SchemeName + TEXT("://")), TEXT(""));
17 Объявляет — int32 DelimiterIdx = -1;
18 Если (Host.FindChar(TEXT('/'), DelimiterIdx))
20   Записывает в Host значение Host.Left(DelimiterIdx)
23 Возвращает Host
```

<a id="sym-357017"></a>

## IWebAPIModuleInterface::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 13 · function

```
void IWebAPIModuleInterface::StartupModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-357018"></a>

## IWebAPIModuleInterface::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 14 · function

```
void IWebAPIModuleInterface::ShutdownModule()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-357019"></a>

## IWebAPIModuleInterface::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 16 · function

```
IWebAPIModuleInterface & IWebAPIModuleInterface::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FName ModuleName = "WebAPI";
19 Возвращает FModuleManager::LoadModuleChecked<IWebAPIModuleInterface>(ModuleName)
```

<a id="sym-357020"></a>

## IWebAPIModuleInterface::CreateRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 23 · prototype

```
TSharedRequest<PayloadType> IWebAPIModuleInterface::CreateRequest(const FString & InURL,const FString & Verb=TEXT ("POST"),const FString & ContentType=TEXT ("application/json"))
```

[Разбор связанной реализации](symbols-0358.md#sym-357022)

<a id="sym-357021"></a>

## IWebAPIModuleInterface::BatchRequests

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 26 · prototype

```
TSharedRequest<PayloadType> IWebAPIModuleInterface::BatchRequests(TArray<TSharedRequest<PayloadType>> && Requests)
```

Реализация для этой записи пока не установлена.

<a id="sym-357022"></a>

## IWebAPIModuleInterface::CreateRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 30 · function

```
TSharedRequest<PayloadType> IWebAPIModuleInterface::CreateRequest(const FString & InURL,const FString & Verb,const FString & ContentType)
```

AST · строки 30–38

```
32 Вызывает ensure(IsInGameThread())
34 Объявляет — TSharedRef<TRequest<PayloadType>> NewRequest = MakeShared<TRequest<PayloadType>>();
35 Вызывает NewRequest->InitializeRequest(InURL, Verb, ContentType)
37 Возвращает MoveTemp(NewRequest)
```

<a id="sym-357023"></a>

## IWebAPIModuleInterface::BatchRequests

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/IWebAPIModule.h, строка 41 · function

```
TSharedRequest<PayloadType> IWebAPIModuleInterface::BatchRequests(TArray<TSharedRef<TRequest<PayloadType>>> && Requests)
```

AST · строки 41–74

```
43 Вызывает ensure(IsInGameThread() && Requests.Num() > 0)
45 Если (Requests.Num() == 1)
47   Вызывает ensure(Requests[0]->HasPayload())
48   Возвращает Requests[0]
51 Операция — using FTRequestPayloadRef = TSharedRef<TRequest<PayloadType>>;
52 Объявляет — FTRequestPayloadRef BatchedRequest = TRequest<PayloadType>::CopyHeadersToNewRequest(Requests[0]);
54 Объявляет — FString BatchedPayload = TEXT("[");
55 Перебор — for (const FTRequestPayloadRef& Request : Requests)
57   Вызывает ensure(Request->HasPayload())
58   Вызывает ensure(Requests[0] == Request)
60   Обновляет BatchedPayload операцией += с Request->PayloadToString().GetValue()
61   Обновляет BatchedPayload операцией += с TEXT(',')
65 Записывает в BatchedPayload[BatchedPayload.Len() - 1] значение TEXT(']')
66 Объявляет — const int32 Utf8Length = FTCHARToUTF8_Convert::ConvertedLength(*BatchedPayload, BatchedPayload.Len());
67 Объявляет — TArray<uint8> Buffer;
68 Вызывает Buffer.SetNumUninitialized(Utf8Length)
69 Вызывает FTCHARToUTF8_Convert::Convert(reinterpret_cast<UTF8CHAR*>(Buffer.GetData()), Buffer.Num(), *BatchedPayload, BatchedPayload.Len())
71 Вызывает BatchedRequest->SetPayloadData(Buffer)
73 Возвращает BatchedRequest
```

<a id="sym-357024"></a>

## UWebAPIOAuthSettings::UWebAPIOAuthSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 39 · prototype

```
UWebAPIOAuthSettings::UWebAPIOAuthSettings()
```

[Разбор связанной реализации](symbols-0357.md#sym-356975)

<a id="sym-357025"></a>

## UWebAPIOAuthSettings::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 74 · prototype

```
bool UWebAPIOAuthSettings::IsValid() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356976)

Комментарий исходника

```
Returns true if this contains sufficient information to request authentication.
```

<a id="sym-357026"></a>

## FWebAPIAuthenticationSchemeHandler::~FWebAPIAuthenticationSchemeHandler

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 82 · prototype

```
FWebAPIAuthenticationSchemeHandler::~FWebAPIAuthenticationSchemeHandler()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357027"></a>

## FWebAPIAuthenticationSchemeHandler::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 84 · prototype

```
bool FWebAPIAuthenticationSchemeHandler::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357028"></a>

## FWebAPIAuthenticationSchemeHandler::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 85 · prototype

```
bool FWebAPIAuthenticationSchemeHandler::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357029"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 92 · prototype

```
bool FWebAPIOAuthSchemeHandler::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0357.md#sym-356977)

<a id="sym-357030"></a>

## FWebAPIOAuthSchemeHandler::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 93 · prototype

```
bool FWebAPIOAuthSchemeHandler::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-357031"></a>

## FWebAPIOAuthSchemeHandler::GetAuthSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/Security/WebAPIAuthentication.h, строка 96 · prototype

```
UWebAPIOAuthSettings * FWebAPIOAuthSchemeHandler::GetAuthSettings(const UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0357.md#sym-356981)

<a id="sym-357032"></a>

## UWebAPIDeveloperSettings::UWebAPIDeveloperSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 26 · prototype

```
UWebAPIDeveloperSettings::UWebAPIDeveloperSettings()
```

[Разбор связанной реализации](symbols-0357.md#sym-356982)

<a id="sym-357033"></a>

## UWebAPIDeveloperSettings::FormatUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 65 · prototype

```
FString UWebAPIDeveloperSettings::FormatUrl(const FString & InSubPath) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356983)

Комментарий исходника

```
Returns a fully formatted Url, including the sub-path.
```

<a id="sym-357034"></a>

## UWebAPIDeveloperSettings::GetURI

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 68 · prototype

```
FString UWebAPIDeveloperSettings::GetURI() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356984)

Комментарий исходника

```
Returns the most secure URI, or the user specified URI if enabled.
```

<a id="sym-357035"></a>

## UWebAPIDeveloperSettings::MakeDefaultHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 70 · prototype

```
TMap<FString,FString> UWebAPIDeveloperSettings::MakeDefaultHeaders(const FName & InVerb) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356985)

<a id="sym-357036"></a>

## UWebAPIDeveloperSettings::GetAuthenticationHandlers

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 72 · prototype

```
const TArray<TSharedPtr<FWebAPIAuthenticationSchemeHandler>> & UWebAPIDeveloperSettings::GetAuthenticationHandlers() const
```

[Разбор связанной реализации](symbols-0357.md#sym-356986)

<a id="sym-357037"></a>

## UWebAPIDeveloperSettings::PostEditChangeChainProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 75 · prototype

```
void UWebAPIDeveloperSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0357.md#sym-356987)

<a id="sym-357038"></a>

## UWebAPIDeveloperSettings::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIDeveloperSettings.h, строка 84 · prototype

```
bool UWebAPIDeveloperSettings::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<class IHttpResponse,ESPMode::ThreadSafe> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0357.md#sym-356988)

Комментарий исходника

```
Called for all responses, providing the opportunity for custom interception.
```

<a id="sym-357039"></a>

## FWebAPIHttpRequestHandlerInterface::~FWebAPIHttpRequestHandlerInterface

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpMessageHandlers.h, строка 15 · prototype

```
FWebAPIHttpRequestHandlerInterface::~FWebAPIHttpRequestHandlerInterface()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357040"></a>

## FWebAPIHttpRequestHandlerInterface::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpMessageHandlers.h, строка 19 · prototype

```
bool FWebAPIHttpRequestHandlerInterface::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357041"></a>

## FWebAPIHttpResponseHandlerInterface::~FWebAPIHttpResponseHandlerInterface

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpMessageHandlers.h, строка 27 · prototype

```
FWebAPIHttpResponseHandlerInterface::~FWebAPIHttpResponseHandlerInterface()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357042"></a>

## FWebAPIHttpResponseHandlerInterface::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpMessageHandlers.h, строка 31 · prototype

```
bool FWebAPIHttpResponseHandlerInterface::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357043"></a>

## TRequest::InitializeRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 15 · prototype

```
void TRequest::InitializeRequest(const FString & Route,const FString & InVerb=TEXT ("POST"),const FString & InContentType=TEXT ("json"))
```

[Разбор связанной реализации](symbols-0358.md#sym-357076)

<a id="sym-357044"></a>

## TRequest::CopyHeadersToNewRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 17 · prototype

```
TSharedRef<TRequest<PayloadType>> TRequest::CopyHeadersToNewRequest(const TSharedRef<TRequest<PayloadType>> & Original)
```

[Разбор связанной реализации](symbols-0358.md#sym-357077)

<a id="sym-357045"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 19 · prototype

```
void TRequest::Post() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357078)

<a id="sym-357046"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 20 · prototype

```
void TRequest::Post(PayloadType && InPayload)
```

[Разбор связанной реализации](symbols-0358.md#sym-357079)

<a id="sym-357047"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 21 · prototype

```
void TRequest::Post(PayloadType && InPayload,TFunction<void (FHttpRequestPtr,FHttpResponsePtr,bool)> CompletionCallback)
```

[Разбор связанной реализации](symbols-0358.md#sym-357080)

<a id="sym-357048"></a>

## TRequest::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 23 · prototype

```
void TRequest::Get() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357081)

<a id="sym-357049"></a>

## TRequest::AddHeader

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 25 · prototype

```
TRequest<PayloadType> & TRequest::AddHeader(TPair<FString,FString> NewHeader) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357082)

<a id="sym-357050"></a>

## TRequest::BindCompletionCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 26 · prototype

```
TRequest<PayloadType> & TRequest::BindCompletionCallback(TFunction<void (FHttpRequestPtr,FHttpResponsePtr,bool)> CompletionCallback)
```

[Разбор связанной реализации](symbols-0358.md#sym-357083)

<a id="sym-357051"></a>

## TRequest::BindProgressCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 28 · prototype

```
TRequest<PayloadType> & TRequest::BindProgressCallback(TFunction<void (FHttpRequestPtr,int32,int32)> ProgressCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-357052"></a>

## TRequest::BindProgressCallback64

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 29 · prototype

```
TRequest<PayloadType> & TRequest::BindProgressCallback64(TFunction<void (FHttpRequestPtr,uint64,uint64)> ProgressCallback)
```

[Разбор связанной реализации](symbols-0358.md#sym-357084)

<a id="sym-357053"></a>

## TRequest::BindRetryCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 30 · prototype

```
TRequest<PayloadType> & TRequest::BindRetryCallback(TFunction<void (FHttpRequestPtr,FHttpResponsePtr,float)> RetryCallback)
```

[Разбор связанной реализации](symbols-0358.md#sym-357085)

<a id="sym-357054"></a>

## TRequest::BindHeaderReceivedCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 31 · prototype

```
TRequest<PayloadType> & TRequest::BindHeaderReceivedCallback(TFunction<void (FHttpRequestPtr,const FString &,const FString &)> HeaderReceivedCallback)
```

[Разбор связанной реализации](symbols-0358.md#sym-357086)

<a id="sym-357055"></a>

## TRequest::SetPayloadData

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 32 · prototype

```
TRequest<PayloadType> & TRequest::SetPayloadData(const PayloadType & InPayloadData)
```

[Разбор связанной реализации](symbols-0358.md#sym-357087)

<a id="sym-357056"></a>

## TRequest::SetPayloadData

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 33 · prototype

```
TRequest<PayloadType> & TRequest::SetPayloadData(TArray<uint8> & InPayloadData)
```

[Разбор связанной реализации](symbols-0358.md#sym-357088)

<a id="sym-357057"></a>

## TRequest::HasPayload

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 35 · prototype

```
bool TRequest::HasPayload() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357089)

<a id="sym-357058"></a>

## TRequest::GetVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 37 · function

```
FString TRequest::GetVerb() const
```

Возвращает результат InternalRequest->GetVerb без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает InternalRequest->GetVerb()
```

<a id="sym-357059"></a>

## TRequest::GetContentType

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 38 · function

```
FString TRequest::GetContentType() const
```

Возвращает результат InternalRequest->GetContentType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает InternalRequest->GetContentType()
```

<a id="sym-357060"></a>

## TRequest::GetRoute

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 39 · function

```
FString TRequest::GetRoute() const
```

Возвращает результат InternalRequest->GetURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает InternalRequest->GetURL()
```

<a id="sym-357061"></a>

## TRequest::SetHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 41 · prototype

```
void TRequest::SetHeaders(const TMap<FString,FString> & Headers) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357072)

<a id="sym-357062"></a>

## TRequest::GetAllHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 42 · prototype

```
TMap<FString,FString> TRequest::GetAllHeaders() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357073)

<a id="sym-357063"></a>

## TRequest::SetRoute

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 44 · prototype

```
void TRequest::SetRoute(const FString & InURL) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357074)

<a id="sym-357064"></a>

## TRequest::SetVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 45 · prototype

```
void TRequest::SetVerb(const FString & InVerb) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357075)

<a id="sym-357065"></a>

## TRequest::PayloadToString

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 47 · prototype

```
TValueOrError<FString,FString> TRequest::PayloadToString() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357070)

<a id="sym-357066"></a>

## TRequest::operator ==

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 49 · function

```
bool TRequest::operator ==(const TRequest<PayloadType> & Rhs) const
```

AST · строки 49–52

```
51 Возвращает GetVerb() == Rhs.GetVerb() && GetContentType() == Rhs.GetContentType() && GetRoute() == Rhs.GetRoute()
```

<a id="sym-357067"></a>

## TRequest::operator !=

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 54 · function

```
bool TRequest::operator !=(const TRequest<PayloadType> & Rhs) const
```

AST · строки 54–57

```
56 Возвращает !(*this == Rhs)
```

<a id="sym-357068"></a>

## TRequest::operator ()

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 59 · function

```
void TRequest::operator ()() const
```

Передаёт управление InternalRequest->ProcessRequest без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает InternalRequest->ProcessRequest()
```

<a id="sym-357069"></a>

## TRequest::PayloadToString_Internal

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 66 · prototype

```
TValueOrError<FString,FString> TRequest::PayloadToString_Internal(const PayloadType & InContent) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357090)

<a id="sym-357070"></a>

## TRequest::PayloadToString

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 72 · function

```
TValueOrError<FString,FString> TRequest::PayloadToString() const
```

AST · строки 72–102

```
74 Если (!HasPayload())
76   Возвращает MakeError(TEXT("Payload was invalid. Make sure you set the payload prior to calling"))
79 Объявляет — const auto ByteArrayToString = [](const TArray<uint8>* ByteArray, int32 Size)->FString { // Custom implementation of UnrealString::BytesToString // https://issues.unrealengine.com/issue/UE-33889 FString ConvertedString; ConvertedString.Reserve(Size); const uint8* RawData = ByteArray->GetData(); while (Size > 0) { Size--; const int16 Value = *RawData; ConvertedString += static_cast<TCHAR>(Value); ++RawData; } return ConvertedString; };
101 Возвращает MakeValue(ByteArrayToString(&InternalRequest->GetContent(), InternalRequest->GetContent().Num()))
```

<a id="sym-357071"></a>

## TRequest::PayloadToString::__anond9f207b30102

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 80 · function

```
FString TRequest::PayloadToString::__anond9f207b30102(const TArray<uint8>* ByteArray, int32 Size)
```

Лямбда AST · строки 80–99

```
79 Захват лямбды — []
84 Объявляет — FString ConvertedString;
85 Вызывает ConvertedString.Reserve(Size)
86 Объявляет — const uint8* RawData = ByteArray->GetData();
88 Цикл с условием — while (Size > 0)
90   Операция — Size--
92   Объявляет — const int16 Value = *RawData;
93   Обновляет ConvertedString операцией += с static_cast<TCHAR>(Value)
95   Операция — ++RawData
98 Возвращает ConvertedString
```

<a id="sym-357072"></a>

## TRequest::SetHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 105 · function

```
void TRequest::SetHeaders(const TMap<FString,FString> & Headers) const
```

AST · строки 105–111

```
107 Перебор — for (const TPair<FString, FString>& Header : Headers)
109   Вызывает InternalRequest->SetHeader(Header.Key, Header.Value)
```

<a id="sym-357073"></a>

## TRequest::GetAllHeaders

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 114 · function

```
TMap<FString,FString> TRequest::GetAllHeaders() const
```

AST · строки 114–135

```
116 Объявляет — TMap<FString, FString> OutMap;
117 Объявляет — const TArray<FString> Headers = InternalRequest->GetAllHeaders();
118 Вызывает OutMap.Reserve(Headers.Num())
119 Перебор — for (const FString& Header : Headers)
121   Объявляет — FString* Key = nullptr;
122   Объявляет — FString* Value = nullptr;
123   Вызывает Header.Split(TEXT(":"), Key, Value)
125   Вызывает check(Key)
126   Вызывает check(Value)
128   Если (Key && Value)
130     Вызывает OutMap.Emplace(MoveTemp(*Key), MoveTemp(*Value))
134 Возвращает OutMap
```

<a id="sym-357074"></a>

## TRequest::SetRoute

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 138 · function

```
void TRequest::SetRoute(const FString & InURL) const
```

Передаёт управление InternalRequest->SetURL с аргументами InURL. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает InternalRequest->SetURL(InURL)
```

<a id="sym-357075"></a>

## TRequest::SetVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 144 · function

```
void TRequest::SetVerb(const FString & InVerb) const
```

Передаёт управление InternalRequest->SetVerb с аргументами InVerb. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает InternalRequest->SetVerb(InVerb)
```

<a id="sym-357076"></a>

## TRequest::InitializeRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 150 · function

```
void TRequest::InitializeRequest(const FString & Route,const FString & InVerb,const FString & InContentType)
```

AST · строки 150–160

```
152 Вызывает ensure(!Route.IsEmpty())
154 Вызывает SetVerb(InVerb)
155 Вызывает SetRoute(Route)
156 Вызывает InternalRequest->SetHeader(TEXT("User-Agent"), TEXT("X-UnrealEngine-Agent"))
157 Вызывает InternalRequest->SetHeader(TEXT("Content-Type"), InContentType)
158 Вызывает InternalRequest->SetHeader(TEXT("Accept"), InContentType)
159 Вызывает InternalRequest->SetHeader(TEXT("Accept-Encoding"), TEXT("identity"))
```

<a id="sym-357077"></a>

## TRequest::CopyHeadersToNewRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 163 · function

```
TSharedRef<TRequest<PayloadType>> TRequest::CopyHeadersToNewRequest(const TSharedRef<TRequest<PayloadType>> & Original)
```

AST · строки 163–170

```
165 Объявляет — TSharedRef<TRequest<PayloadType>> NewRequest = MakeShared<TRequest<PayloadType>>();
166 Вызывает NewRequest->SetHeaders(Original->GetAllHeaders())
167 Вызывает NewRequest->SetVerb(Original->GetVerb())
168 Вызывает NewRequest->SetRoute(Original->GetRoute())
169 Возвращает MoveTemp(NewRequest)
```

<a id="sym-357078"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 173 · function

```
void TRequest::Post() const
```

AST · строки 173–177

```
175 Вызывает InternalRequest->SetVerb(TEXT("POST"))
176 Вызывает InternalRequest->ProcessRequest()
```

<a id="sym-357079"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 180 · function

```
void TRequest::Post(PayloadType && InPayload)
```

AST · строки 180–185

```
182 Вызывает InternalRequest->SetVerb(TEXT("POST"))
183 Вызывает SetPayloadData(MoveTemp(InPayload))()
184 Вызывает InternalRequest->ProcessRequest()
```

<a id="sym-357080"></a>

## TRequest::Post

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 188 · function

```
void TRequest::Post(PayloadType && InPayload,TFunction<void (FHttpRequestPtr,FHttpResponsePtr,bool)> CompletionCallback)
```

AST · строки 188–195

```
191 Вызывает InternalRequest->SetVerb(TEXT("POST"))
192 Вызывает InternalRequest->OnProcessRequestComplete().BindLambda(CompletionCallback)
193 Вызывает SetPayloadData(MoveTemp(InPayload))()
194 Вызывает InternalRequest->ProcessRequest()
```

<a id="sym-357081"></a>

## TRequest::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 198 · function

```
void TRequest::Get() const
```

AST · строки 198–202

```
200 Вызывает InternalRequest->SetVerb(TEXT("GET"))
201 Вызывает InternalRequest->ProcessRequest()
```

<a id="sym-357082"></a>

## TRequest::AddHeader

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 205 · function

```
TRequest<PayloadType> & TRequest::AddHeader(TPair<FString,FString> NewHeader) const
```

Границы Ctags · строки 205–209

```
207 Вызывает InternalRequest->SetHeader(NewHeader.Key, NewHeader.Value)
208 Возвращает *this
```

<a id="sym-357083"></a>

## TRequest::BindCompletionCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 212 · function

```
TRequest<PayloadType> & TRequest::BindCompletionCallback(TFunction<void (FHttpRequestPtr,FHttpResponsePtr,bool)> CompletionCallback)
```

Границы Ctags · строки 212–216

```
214 Вызывает InternalRequest->OnProcessRequestComplete().BindLambda(MoveTemp(CompletionCallback))
215 Возвращает *this
```

<a id="sym-357084"></a>

## TRequest::BindProgressCallback64

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 219 · function

```
TRequest<PayloadType> & TRequest::BindProgressCallback64(TFunction<void (FHttpRequestPtr,uint64,uint64)> ProgressCallback)
```

Границы Ctags · строки 219–223

```
221 Вызывает InternalRequest->OnRequestProgress64().BindLambda(MoveTemp(ProgressCallback))
222 Возвращает *this
```

<a id="sym-357085"></a>

## TRequest::BindRetryCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 226 · function

```
TRequest<PayloadType> & TRequest::BindRetryCallback(TFunction<void (FHttpRequestPtr,FHttpResponsePtr,float)> RetryCallback)
```

Границы Ctags · строки 226–230

```
228 Вызывает InternalRequest->OnRequestWillRetry().BindLambda(MoveTemp(RetryCallback))
229 Возвращает *this
```

<a id="sym-357086"></a>

## TRequest::BindHeaderReceivedCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 233 · function

```
TRequest<PayloadType> & TRequest::BindHeaderReceivedCallback(TFunction<void (FHttpRequestPtr,const FString &,const FString &)> HeaderReceivedCallback)
```

Границы Ctags · строки 233–237

```
235 Вызывает InternalRequest->OnHeaderReceived().BindLambda(MoveTemp(HeaderReceivedCallback))
236 Возвращает *this
```

<a id="sym-357087"></a>

## TRequest::SetPayloadData

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 240 · function

```
TRequest<PayloadType> & TRequest::SetPayloadData(const PayloadType & InPayloadData)
```

Границы Ctags · строки 240–249

```
242 Операция — static_assert(TModels_V<CStaticStructProvider, PayloadType>, "PayloadType must be a UStruct");
244 Объявляет — FString PayloadAsString = PayloadToString_Internal(InPayloadData).GetValue();
245 Вызывает PayloadAsString.Append(TEXT("]")).InsertAt(0, TEXT("["))
246 Вызывает InternalRequest->SetContentAsString(PayloadAsString)
248 Возвращает *this
```

<a id="sym-357088"></a>

## TRequest::SetPayloadData

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 252 · function

```
TRequest<PayloadType> & TRequest::SetPayloadData(TArray<uint8> & InPayloadData)
```

Границы Ctags · строки 252–256

```
254 Вызывает InternalRequest->SetContent(MoveTemp(InPayloadData))
255 Возвращает *this
```

<a id="sym-357089"></a>

## TRequest::HasPayload

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 259 · function

```
bool TRequest::HasPayload() const
```

AST · строки 259–262

```
261 Возвращает InternalRequest->GetContent().Num() > 0
```

<a id="sym-357090"></a>

## TRequest::PayloadToString_Internal

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIHttpRequest.h, строка 265 · function

```
TValueOrError<FString,FString> TRequest::PayloadToString_Internal(const PayloadType & InContent) const
```

AST · строки 265–276

```
267 Операция — static_assert(TModels_V<CStaticStructProvider, PayloadType>, "PayloadType must be a UStruct");
269 Объявляет — FString StringifiedContent;
270 Если (!FJsonObjectConverter::UStructToJsonObjectString(InContent, StringifiedContent))
272   Возвращает MakeError(TEXT("Failed to serialize Content. Ensure properties are marked with UPROPERTY() macro"))
275 Возвращает MakeValue(StringifiedContent)
```

<a id="sym-357091"></a>

## FWebAPIMessageResponse::~FWebAPIMessageResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIMessageResponse.h, строка 16 · prototype

```
FWebAPIMessageResponse::~FWebAPIMessageResponse()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357092"></a>

## FWebAPIMessageResponse::GetMessage

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIMessageResponse.h, строка 18 · prototype

```
const FText & FWebAPIMessageResponse::GetMessage() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357093)

<a id="sym-357093"></a>

## FWebAPIMessageResponse::GetMessage

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIMessageResponse.h, строка 21 · function

```
const FText & FWebAPIMessageResponse::GetMessage() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает FText::GetEmpty()
```

<a id="sym-357094"></a>

## UWebAPIOperationObject::Reset

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 29 · prototype

```
void UWebAPIOperationObject::Reset()
```

[Разбор связанной реализации](symbols-0357.md#sym-356996)

Комментарий исходника

```
Reset to initial state.
```

<a id="sym-357095"></a>

## UWebAPIOperationObject::FRawResponse::FRawResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 34 · function

```
UWebAPIOperationObject::FRawResponse::FRawResponse(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bInWasSuccessful,bool bInWasCancelled=false)
```

AST · строки 34–43

```
38 Инициализирует — : Request(InRequest) , Response(InResponse) , bWasSuccessful(bInWasSuccessful) , bWasCancelled(bInWasCancelled)
42 Пустое тело функции.
```

<a id="sym-357096"></a>

## UWebAPIOperationObject::FRawResponse::FRawResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 45 · prototype

```
UWebAPIOperationObject::FRawResponse::FRawResponse(const FRawResponse & Other)
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357097"></a>

## UWebAPIOperationObject::FRawResponse::FRawResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 47 · function

```
UWebAPIOperationObject::FRawResponse::FRawResponse(FRawResponse && Other)
```

AST · строки 47–60

```
48 Инициализирует — : bWasSuccessful(Other.bWasSuccessful) , bWasCancelled(Other.bWasCancelled)
51 Если (Other.Request.IsValid())
53   Записывает в Request значение MoveTemp(Other.Request)
56 Если (Other.Response.IsValid())
58   Записывает в Response значение MoveTemp(Other.Response)
```

<a id="sym-357098"></a>

## UWebAPIOperationObject::OnResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 74 · prototype

```
void UWebAPIOperationObject::OnResponse(FHttpRequestPtr InRequest,FHttpResponsePtr InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings) const
```

[Разбор связанной реализации](symbols-0357.md#sym-356997)

<a id="sym-357099"></a>

## UWebAPIOperationObject::RequestInternal

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIOperationObject.h, строка 77 · prototype

```
TFuture<FRawResponse> UWebAPIOperationObject::RequestInternal(const FName & InVerb,UWebAPIDeveloperSettings * InSettings,TUniqueFunction<void (const TSharedRef<IHttpRequest,ESPMode::ThreadSafe>)> OnRequestCreated)
```

Комментарий исходника

```
Creates and dispatches a Request, then returns the Response. Use OnRequestCreated callback to inject Request properties.
```

<a id="sym-357100"></a>

## FWebAPIPooledOperation::Pop

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 37 · prototype

```
TObjectPtr<UWebAPIOperationObject> FWebAPIPooledOperation::Pop()
```

[Разбор связанной реализации](symbols-0357.md#sym-356999)

Комментарий исходника

```
Returns a new or pooled Item.
```

<a id="sym-357101"></a>

## FWebAPIPooledOperation::Push

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 40 · prototype

```
bool FWebAPIPooledOperation::Push(const TObjectPtr<UWebAPIOperationObject> & InItem)
```

[Разбор связанной реализации](symbols-0357.md#sym-357000)

Комментарий исходника

```
Returns the item back to the pool.
```

<a id="sym-357102"></a>

## UWebAPISubsystem::UWebAPISubsystem

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 54 · prototype

```
UWebAPISubsystem::UWebAPISubsystem()
```

[Разбор связанной реализации](symbols-0358.md#sym-357001)

<a id="sym-357103"></a>

## UWebAPISubsystem::MakeOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 57 · prototype

```
TObjectPtr<UWebAPIOperationObject> UWebAPISubsystem::MakeOperation(const UWebAPIDeveloperSettings * InSettings,const TSubclassOf<UWebAPIOperationObject> & InClass)
```

[Разбор связанной реализации](symbols-0358.md#sym-357002)

Комментарий исходника

```
Get or create pooled operation for the given OperationType.
```

<a id="sym-357104"></a>

## UWebAPISubsystem::MakeOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 61 · prototype

```
TObjectPtr<OperationType> UWebAPISubsystem::MakeOperation(const UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0358.md#sym-357118)

Комментарий исходника

```
Get or create pooled operation for the given OperationType.
```

<a id="sym-357105"></a>

## UWebAPISubsystem::ReleaseOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 64 · prototype

```
void UWebAPISubsystem::ReleaseOperation(const TSubclassOf<UWebAPIOperationObject> & InClass,const TObjectPtr<UWebAPIOperationObject> & InOperation)
```

[Разбор связанной реализации](symbols-0358.md#sym-357003)

Комментарий исходника

```
Returns the provided operation to the pool, making it available for re-use.
```

<a id="sym-357106"></a>

## UWebAPISubsystem::ReleaseOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 68 · prototype

```
void UWebAPISubsystem::ReleaseOperation(const TObjectPtr<OperationType> & InOperation)
```

[Разбор связанной реализации](symbols-0358.md#sym-357119)

Комментарий исходника

```
Returns the provided operation to the pool, making it available for re-use.
```

<a id="sym-357107"></a>

## UWebAPISubsystem::MakeHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 71 · prototype

```
TFuture<TTuple<TSharedPtr<IHttpResponse,ESPMode::ThreadSafe>,bool>> UWebAPISubsystem::MakeHttpRequest(const FString & InVerb,TUniqueFunction<void (const TSharedRef<class IHttpRequest,ESPMode::ThreadSafe>)> OnRequestCreated)
```

[Разбор связанной реализации](symbols-0358.md#sym-357004)

Комментарий исходника

```
Convenience function to create a simple Http request.
```

<a id="sym-357108"></a>

## UWebAPISubsystem::RetryRequestsForHost

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 74 · prototype

```
void UWebAPISubsystem::RetryRequestsForHost(const FString & InHost)
```

[Разбор связанной реализации](symbols-0358.md#sym-357006)

Комментарий исходника

```
Retry any failed and buffered requests for the given host.
```

<a id="sym-357109"></a>

## UWebAPISubsystem::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 77 · prototype

```
void UWebAPISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0358.md#sym-357007)

Комментарий исходника

```
~Begin UEngineSubsystem interface
```

<a id="sym-357110"></a>

## UWebAPISubsystem::Deinitialize

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 78 · prototype

```
void UWebAPISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357008)

<a id="sym-357111"></a>

## UWebAPISubsystem::GetTickableGameObjectWorld

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 82 · function

```
UWorld * UWebAPISubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает GetWorld()
```

<a id="sym-357112"></a>

## UWebAPISubsystem::GetTickableTickType

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 83 · prototype

```
ETickableTickType UWebAPISubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357009)

<a id="sym-357113"></a>

## UWebAPISubsystem::Tick

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 84 · prototype

```
void UWebAPISubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0358.md#sym-357010)

<a id="sym-357114"></a>

## UWebAPISubsystem::GetStatId

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 85 · prototype

```
TStatId UWebAPISubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357011)

<a id="sym-357115"></a>

## UWebAPISubsystem::HandleHttpRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 104 · prototype

```
bool UWebAPISubsystem::HandleHttpRequest(TSharedPtr<IHttpRequest> InRequest,UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0358.md#sym-357012)

Комментарий исходника

```
Return true if the request was handled, subsequent handlers won't be called.
```

<a id="sym-357116"></a>

## UWebAPISubsystem::HandleHttpResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 107 · prototype

```
bool UWebAPISubsystem::HandleHttpResponse(EHttpResponseCodes::Type InResponseCode,TSharedPtr<IHttpResponse> InResponse,bool bInWasSuccessful,UWebAPIDeveloperSettings * InSettings)
```

[Разбор связанной реализации](symbols-0358.md#sym-357013)

Комментарий исходника

```
Called for all responses, providing the opportunity for custom interception.
```

<a id="sym-357117"></a>

## UWebAPISubsystem::OnEndPlayMap

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 109 · prototype

```
void UWebAPISubsystem::OnEndPlayMap()
```

[Разбор связанной реализации](symbols-0358.md#sym-357014)

<a id="sym-357118"></a>

## UWebAPISubsystem::MakeOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 113 · function

```
TObjectPtr<OperationType> UWebAPISubsystem::MakeOperation(const UWebAPIDeveloperSettings * InSettings)
```

AST · строки 113–117

```
115 Операция — static_assert(TModels_V<CStaticClassProvider, OperationType>, "OperationType should provide a StaticClass.");
116 Возвращает Cast<OperationType>(MakeOperation(InSettings, OperationType::StaticClass()))
```

<a id="sym-357119"></a>

## UWebAPISubsystem::ReleaseOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPISubsystem.h, строка 120 · function

```
void UWebAPISubsystem::ReleaseOperation(const TObjectPtr<OperationType> & InOperation)
```

AST · строки 120–124

```
122 Операция — static_assert(TModels_V<CStaticClassProvider, OperationType>, "OperationType should provide a StaticClass.");
123 Вызывает ReleaseOperation(OperationType::StaticClass(), InOperation)
```

<a id="sym-357120"></a>

## UWebAPIUtilities::GetResponseMessage

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIUtilities.h, строка 22 · prototype

```
const FText & UWebAPIUtilities::GetResponseMessage(const FWebAPIMessageResponse & MessageResponse)
```

[Разбор связанной реализации](symbols-0358.md#sym-357015)

Комментарий исходника

```
Return the message from the provided response.
```

<a id="sym-357121"></a>

## UWebAPIUtilities::GetHostFromUrl

Plugins/Experimental/Web/WebAPI/Source/WebAPI/Public/WebAPIUtilities.h, строка 26 · prototype

```
FString UWebAPIUtilities::GetHostFromUrl(const FString & InUrl)
```

[Разбор связанной реализации](symbols-0358.md#sym-357016)

Комментарий исходника

```
Return the host (only) from the provided Url.
```

<a id="sym-357122"></a>

## UE::WebAPI::Private::ValidDataPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 38 · function

```
bool UE::WebAPI::Private::ValidDataPin(const UEdGraphPin * InPin,EEdGraphPinDirection InDirection)
```

AST · строки 38–47

```
40 Объявляет — const bool bValidDataPin = InPin && !InPin->bOrphanedPin && (InPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec);
44 Объявляет — const bool bProperDirection = InPin && (InPin->Direction == InDirection);
46 Возвращает bValidDataPin && bProperDirection
```

<a id="sym-357123"></a>

## UE::WebAPI::Private::CreateDelegateForNewFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 49 · function

```
bool UE::WebAPI::Private::CreateDelegateForNewFunction(UEdGraphPin * DelegateInputPin,FName FunctionName,UK2Node * CurrentNode,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

AST · строки 49–67

```
51 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
52 Вызывает check(DelegateInputPin && Schema && CurrentNode && SourceGraph && (FunctionName != NAME_None))
53 Объявляет — bool bResult = true;
57 Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(CurrentNode, SourceGraph);
58 Вызывает SelfNode->AllocateDefaultPins()
60 Объявляет — UK2Node_CreateDelegate* CreateDelegateNode = CompilerContext.SpawnIntermediateNode<UK2Node_CreateDelegate>(CurrentNode, SourceGraph);
61 Вызывает CreateDelegateNode->AllocateDefaultPins()
62 Обновляет bResult операцией &= с Schema->TryCreateConnection(DelegateInputPin, CreateDelegateNode->GetDelegateOutPin())
63 Обновляет bResult операцией &= с Schema->TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), CreateDelegateNode->GetObjectInPin())
64 Вызывает CreateDelegateNode->SetFunction(FunctionName)
66 Возвращает bResult
```

<a id="sym-357124"></a>

## UE::WebAPI::Private::CopyEventSignature

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 69 · function

```
bool UE::WebAPI::Private::CopyEventSignature(UK2Node_CustomEvent * CENode,UFunction * Function,const UEdGraphSchema_K2 * Schema)
```

AST · строки 69–85

```
71 Вызывает check(CENode && Function && Schema)
73 Объявляет — bool bResult = true;
74 Цикл — for (TFieldIterator<FProperty> PropIt(Function); PropIt && (PropIt->PropertyFlags & CPF_Parm); ++PropIt)
76   Объявляет — const FProperty* Param = *PropIt;
77   Если (!Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm))
79     Объявляет — FEdGraphPinType PinType;
80     Обновляет bResult операцией &= с Schema->ConvertPropertyToPinType(Param, /*out*/ PinType)
81     Обновляет bResult операцией &= с (nullptr != CENode->CreateUserDefinedPin(Param->GetFName(), PinType, EGPD_Output))
84 Возвращает bResult
```

<a id="sym-357125"></a>

## UE::WebAPI::Private::HandleDelegateImplementation

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 87 · function

```
bool UE::WebAPI::Private::HandleDelegateImplementation(FMulticastDelegateProperty * CurrentProperty,const TArray<FOutputPinAndLocalVariable> & VariableOutputs,UEdGraphPin * ProxyObjectPin,UEdGraphPin * & InOutLastThenPin,UEdGraphPin * & OutLastActivatedThenPin,UK2Node * CurrentNode,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

AST · строки 87–141

```
92 Объявляет — bool bIsErrorFree = true;
93 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
94 Вызывает check(CurrentProperty && ProxyObjectPin && InOutLastThenPin && CurrentNode && SourceGraph && Schema)
96 Объявляет — UEdGraphPin* PinForCurrentDelegateProperty = CurrentNode->FindPin(CurrentProperty->GetFName());
97 Если (!PinForCurrentDelegateProperty || (UEdGraphSchema_K2::PC_Exec != PinForCurrentDelegateProperty->PinType.PinCategory))
99   Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("WrongDelegateProperty", "WebAPIOperation: Cannot find execution pin for delegate "), FText::FromString(CurrentProperty->GetName()));
100   Вызывает CompilerContext.MessageLog.Error(*ErrorMessage.ToString(), CurrentNode)
101   Возвращает false
104 Объявляет — UK2Node_CustomEvent* CurrentCustomEventNode = CompilerContext.SpawnIntermediateNode<UK2Node_CustomEvent>(CurrentNode, SourceGraph);
106 Объявляет — UK2Node_AddDelegate* AddDelegateNode = CompilerContext.SpawnIntermediateNode<UK2Node_AddDelegate>(CurrentNode, SourceGraph);
107 Вызывает AddDelegateNode->SetFromProperty(CurrentProperty, false, CurrentProperty->GetOwnerClass())
108 Вызывает AddDelegateNode->AllocateDefaultPins()
109 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(AddDelegateNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), ProxyObjectPin)
110 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(InOutLastThenPin, AddDelegateNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute))
111 Записывает в InOutLastThenPin значение AddDelegateNode->FindPinChecked(UEdGraphSchema_K2::PN_Then)
112 Записывает в CurrentCustomEventNode->CustomFunctionName значение *FString::Printf(TEXT("%s_%s"), *CurrentProperty->GetName(), *CompilerContext.GetGuid(CurrentNode))
113 Вызывает CurrentCustomEventNode->AllocateDefaultPins()
115 Обновляет bIsErrorFree операцией &= с CreateDelegateForNewFunction(AddDelegateNode->GetDelegatePin(), CurrentCustomEventNode->GetFunctionName(), CurrentNode, SourceGraph, CompilerContext)
116 Обновляет bIsErrorFree операцией &= с CopyEventSignature(CurrentCustomEventNode, AddDelegateNode->GetDelegateSignature(), Schema)
119 Записывает в OutLastActivatedThenPin значение CurrentCustomEventNode->FindPinChecked(UEdGraphSchema_K2::PN_Then)
120 Перебор — for (const FOutputPinAndLocalVariable& OutputPair : VariableOutputs) // CREATE CHAIN OF ASSIGMENTS
122   Объявляет — UEdGraphPin* PinWithData = CurrentCustomEventNode->FindPin(OutputPair.OutputPin->PinName);
123   Если (PinWithData == nullptr)
125     Переходит к следующей итерации — continue;
128   Объявляет — UK2Node_AssignmentStatement* AssignNode = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(CurrentNode, SourceGraph);
129   Вызывает AssignNode->AllocateDefaultPins()
130   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(OutLastActivatedThenPin, AssignNode->GetExecPin())
131   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(OutputPair.TempVar->GetVariablePin(), AssignNode->GetVariablePin())
132   Вызывает AssignNode->NotifyPinConnectionListChanged(AssignNode->GetVariablePin())
133   Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(AssignNode->GetValuePin(), PinWithData)
134   Вызывает AssignNode->NotifyPinConnectionListChanged(AssignNode->GetValuePin())
136   Записывает в OutLastActivatedThenPin значение AssignNode->GetThenPin()
139 Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*PinForCurrentDelegateProperty, *OutLastActivatedThenPin).CanSafeConnect()
140 Возвращает bIsErrorFree
```

<a id="sym-357126"></a>

## UK2Node_WebAPIOperation::AllocateDefaultPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 144 · function

```
void UK2Node_WebAPIOperation::AllocateDefaultPins()
```

AST · строки 144–288

```
146 Если (!IsValid())
148   Завершает вызов без значения
151 Вызывает InvalidatePinTooltips()
153 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
156 Если (!GetExecPin())
158   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
161 Если (!FindThenPin())
163   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
166 Объявляет — TArray<const FMulticastDelegateProperty*, TFixedAllocator<2>> DelegateProperties = { UE::WebAPI::Operation::GetPositiveOutcomeDelegate(OperationClass), UE::WebAPI::Operation::GetNegativeOutcomeDelegate(OperationClass) };
171 Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction)
174   Перебор — for(const FMulticastDelegateProperty* DelegateProperty : DelegateProperties)
176     Объявляет — UEdGraphPin* ExecPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, DelegateProperty->GetFName());
177     Записывает в ExecPin->PinToolTip значение DelegateProperty->GetToolTipText().ToString()
178     Записывает в ExecPin->PinFriendlyName значение DelegateProperty->GetDisplayNameText()
182   Объявляет — const UFunction* DelegateSignatureFunction = UE::WebAPI::Operation::GetOutcomeDelegateSignatureFunction(OperationClass);
183   Если (DelegateSignatureFunction)
185     Цикл — for (TFieldIterator<FProperty> ParameterIterator(DelegateSignatureFunction); ParameterIterator && (ParameterIterator->PropertyFlags & CPF_Parm); ++ParameterIterator)
187       Объявляет — const FProperty* Parameter = *ParameterIterator;
188       Объявляет — const bool bIsFunctionInput = !Parameter->HasAnyPropertyFlags(CPF_OutParm) || Parameter->HasAnyPropertyFlags(CPF_ReferenceParm);
189       Если (bIsFunctionInput)
191         Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Output, NAME_None, Parameter->GetFName());
192         Вызывает K2Schema->ConvertPropertyToPinType(Parameter, /*out*/ Pin->PinType)
195         Объявляет — const FString& PinDisplayName = Parameter->GetMetaData(FBlueprintMetadata::MD_DisplayName);
196         Если (!PinDisplayName.IsEmpty())
198           Записывает в Pin->PinFriendlyName значение FText::FromString(PinDisplayName)
201         Иначе
203           Объявляет — FString PinNameStr = Pin->PinName.ToString();
204           Вызывает UE::WebAPI::Graph::CleanupPinNameInline(PinNameStr)
205           Записывает в Pin->PinFriendlyName значение FText::FromString(PinNameStr)
208         Вызывает UK2Node_CallFunction::GeneratePinTooltipFromFunction(*Pin, DelegateSignatureFunction)
210         Вызывает UE::WebAPI::Graph::SplitPin(Pin)
216 Объявляет — bool bAllPinsGood = true;
217 Если (UFunction* Function = GetFactoryFunction())
219   Объявляет — TSet<FName> PinsToHide;
220   Вызывает FBlueprintEditorUtils::GetHiddenPinsForFunction(GetGraph(), Function, PinsToHide)
223   Цикл — for (TFieldIterator<FProperty> ParameterIterator(Function); ParameterIterator && (ParameterIterator->PropertyFlags & CPF_Parm); ++ParameterIterator)
225     Объявляет — const FProperty* Parameter = *ParameterIterator;
226     Объявляет — const bool bIsFunctionInput = !Parameter->HasAnyPropertyFlags(CPF_OutParm) || Parameter->HasAnyPropertyFlags(CPF_ReferenceParm);
227     Если (!bIsFunctionInput)
230       Переходит к следующей итерации — continue;
233     Объявляет — UEdGraphNode::FCreatePinParams PinParams;
234     Записывает в PinParams.bIsReference значение Parameter->HasAnyPropertyFlags(CPF_ReferenceParm) && bIsFunctionInput
236     Объявляет — UEdGraphPin* Pin = CreatePin(EGPD_Input, NAME_None, Parameter->GetFName(), PinParams);
237     Объявляет — const bool bPinGood = (Pin && K2Schema->ConvertPropertyToPinType(Parameter, /*out*/ Pin->PinType));
239     Если (bPinGood)
242       Объявляет — const FString& PinDisplayName = Parameter->GetMetaData(FBlueprintMetadata::MD_DisplayName);
243       Если (!PinDisplayName.IsEmpty())
245         Записывает в Pin->PinFriendlyName значение FText::FromString(PinDisplayName)
248       Иначе
250         Объявляет — FString PinNameStr = Pin->PinName.ToString();
251         Вызывает UE::WebAPI::Graph::CleanupPinNameInline(PinNameStr)
252         Записывает в Pin->PinFriendlyName значение FText::FromString(PinNameStr)
256       Записывает в Pin->bDefaultValueIsIgnored значение Parameter->HasAllPropertyFlags(CPF_ConstParm | CPF_ReferenceParm) && (!Function->HasMetaData(FBlueprintMetadata::MD_AutoCreateRefTerm) || Pin->PinType.IsContainer())
258       Объявляет — const bool bAdvancedPin = Parameter->HasAllPropertyFlags(CPF_AdvancedDisplay);
259       Записывает в Pin->bAdvancedView значение bAdvancedPin
260       Если (bAdvancedPin && (ENodeAdvancedPins::NoPins == AdvancedPinDisplay))
262         Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
265       Объявляет — FString ParameterValue;
266       Если (K2Schema->FindFunctionParameterDefaultValue(Function, Parameter, ParameterValue))
268         Вызывает K2Schema->SetPinAutogeneratedDefaultValue(Pin, ParameterValue)
270       Иначе
272         Вызывает K2Schema->SetPinAutogeneratedDefaultValueBasedOnType(Pin)
275       Если (PinsToHide.Contains(Pin->PinName))
277         Записывает в Pin->bHidden значение true
281     Вызывает UE::WebAPI::Graph::SplitPin(Pin)
283     Записывает в bAllPinsGood значение bAllPinsGood && bPinGood
287 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-357127"></a>

## UK2Node_WebAPIOperation::GetNodeTitle

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 290 · function

```
FText UK2Node_WebAPIOperation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 290–330

```
292 Объявляет — const FText FunctionName = ObjectTools::GetUserFacingFunctionName(GetFactoryFunction());
293 Объявляет — FText NamespaceName;
294 Объявляет — FText ServiceName;
296 Если (const UFunction* Function = GetFactoryFunction())
298   Записывает в NamespaceName значение Function->GetOuterUClass()->GetMetaDataText(TEXT("Namespace"))
299   Записывает в ServiceName значение Function->GetOuterUClass()->GetMetaDataText(TEXT("Service"))
302 Если (TitleType == ENodeTitleType::FullTitle)
304   Объявляет — FFormatNamedArguments Args;
305   Вызывает Args.Add(TEXT("FunctionName"), FunctionName)
306   Вызывает Args.Add(TEXT("NamespaceName"), NamespaceName)
307   Вызывает Args.Add(TEXT("ServiceName"), ServiceName)
309   Если (NamespaceName.IsEmpty() && ServiceName.IsEmpty())
311     Возвращает FText::Format(LOCTEXT("NodeTitle", "{FunctionName}"), Args)
313   Иначе
313     Если (NamespaceName.IsEmpty())
315       Возвращает FText::Format(LOCTEXT("NodeTitle_WithNamespace", "{FunctionName}\n{ServiceName}"), Args)
317     Иначе
317       Если (ServiceName.IsEmpty())
319         Возвращает FText::Format(LOCTEXT("NodeTitle_WithService", "{FunctionName}\n{NamespaceName}"), Args)
321       Иначе
323         Возвращает FText::Format(LOCTEXT("NodeTitle_WithNamespaceAndService", "{FunctionName}\n{NamespaceName}: {ServiceName}"), Args)
326 Иначе
328   Возвращает FunctionName
```

<a id="sym-357128"></a>

## UK2Node_WebAPIOperation::GetTooltipText

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 332 · function

```
FText UK2Node_WebAPIOperation::GetTooltipText() const
```

AST · строки 332–372

```
334 Объявляет — FText Tooltip;
336 Объявляет — UFunction* Function = GetFactoryFunction();
337 Если (Function == nullptr)
339   Возвращает FText::Format(LOCTEXT("CallUnknownFunction", "Call unknown function {0}"), FText::FromName(OperationAsyncType == EWebAPIOperationAsyncType::LatentAction ? LatentFunctionName : DelegatedFunctionName))
341 Иначе
341   Если (CachedTooltip.IsOutOfDate(this))
343     Объявляет — FText BaseTooltip = FText::FromString(ObjectTools::GetDefaultTooltipForFunction(Function));
345     Объявляет — FFormatNamedArguments Args;
346     Вызывает Args.Add(TEXT("DefaultTooltip"), BaseTooltip)
348     Если (Function->HasAllFunctionFlags(FUNC_BlueprintAuthorityOnly))
350       Вызывает Args.Add( TEXT("ClientString"), NSLOCTEXT("K2Node", "ServerFunction", "Authority Only. This function will only execute on the server.") )
355       Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("WebAPIOperation_SubtitledTooltip", "{DefaultTooltip}\n\n{ClientString}"), Args), this)
357     Иначе
357       Если (Function->HasAllFunctionFlags(FUNC_BlueprintCosmetic))
359         Вызывает Args.Add( TEXT("ClientString"), NSLOCTEXT("K2Node", "ClientFunction", "Cosmetic. This event is only for cosmetic, non-gameplay actions.") )
364         Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("WebAPIOperation_SubtitledTooltip", "{DefaultTooltip}\n\n{ClientString}"), Args), this)
366       Иначе
368         Вызывает CachedTooltip.SetCachedText(BaseTooltip, this)
371 Возвращает CachedTooltip
```

<a id="sym-357129"></a>

## UK2Node_WebAPIOperation::ReconstructNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 374 · function

```
void UK2Node_WebAPIOperation::ReconstructNode()
```

AST · строки 374–397

```
376 Если (IsValid())
379   Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction)
381     Перебор — for(UEdGraphPin* Pin : GetRequestDelegatePins())
383       Вызывает RemovePin(Pin)
387   Иначе
389     Перебор — for(UEdGraphPin* Pin : GetResponseExecPins())
391       Вызывает RemovePin(Pin)
396 Вызывает Super::ReconstructNode()
```

<a id="sym-357130"></a>

## UK2Node_WebAPIOperation::IsCompatibleWithGraph

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 399 · function

```
bool UK2Node_WebAPIOperation::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

Возвращает результат UK2Node::IsCompatibleWithGraph с аргументами TargetGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает UK2Node::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-357131"></a>

## UK2Node_WebAPIOperation::GetNodeContextMenuActions

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 404 · function

```
void UK2Node_WebAPIOperation::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 404–451

```
406 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
408 Если (!Context->bIsDebugging)
411   Если (GetSchema()->GetGraphType(GetGraph()) != EGraphType::GT_Function)
413     Объявляет — FText MenuEntryTitle = LOCTEXT("MakeCallbackTitle", "Convert to Callback responses");
414     Объявляет — FText MenuEntryTooltip = LOCTEXT("MakeCallbackTooltip", "Removes the execution pins and instead adds callbacks.");
416     Объявляет — bool bCanToggleAsyncType = true;
417     Объявляет — auto CanExecuteAsyncTypeToggle = [](const bool bInCanToggleAsyncType)->bool { return bInCanToggleAsyncType; };
422     Если (OperationAsyncType == EWebAPIOperationAsyncType::Callback)
424       Записывает в MenuEntryTitle значение LOCTEXT("MakeLatentActionTitle", "Convert to Latent Action")
425       Записывает в MenuEntryTooltip значение LOCTEXT("MakeLatentActionTooltip", "Adds in branching execution pins so that you can separatly handle the responses.")
427       Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<UEdGraphSchema_K2>(GetSchema());
428       Вызывает check(K2Schema != nullptr)
430       Записывает в bCanToggleAsyncType значение K2Schema->DoesGraphSupportImpureFunctions(GetGraph())
431       Если (!bCanToggleAsyncType)
433         Записывает в MenuEntryTooltip значение LOCTEXT("CannotMakeLatentActionTooltip", "This graph does not support latent actions.")
437     Объявляет — FToolMenuSection& Section = Menu->AddSection("K2NodeWebAPIOperation", LOCTEXT("AsyncTypeHeader", "Async Type"));
438     Вызывает Section.AddMenuEntry( "ToggleAsyncType", MenuEntryTitle, MenuEntryTooltip, FSlateIcon(), FUIAction( FExecuteAction::CreateUObject(const_cast<UK2Node_WebAPIOperation*>(this), &UK2Node_WebAPIOperation::ToggleAsyncType), FCanExecuteAction::CreateStatic(CanExecuteAsyncTypeToggle, bCanToggleAsyncType), FIsActionChecked() ) )
```

<a id="sym-357132"></a>

## UK2Node_WebAPIOperation::GetNodeContextMenuActions::__anon7be32afb0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 418 · function

```
bool UK2Node_WebAPIOperation::GetNodeContextMenuActions::__anon7be32afb0102(const bool bInCanToggleAsyncType)
```

Лямбда AST · строки 418–420

```
417 Захват лямбды — []
419 Возвращает bInCanToggleAsyncType
```

<a id="sym-357133"></a>

## UK2Node_WebAPIOperation::CanPasteHere

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 453 · function

```
bool UK2Node_WebAPIOperation::CanPasteHere(const UEdGraph * TargetGraph) const
```

Возвращает результат Super::CanPasteHere с аргументами TargetGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–456

```
455 Возвращает Super::CanPasteHere(TargetGraph)
```

<a id="sym-357134"></a>

## UK2Node_WebAPIOperation::ExpandNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 458 · function

```
void UK2Node_WebAPIOperation::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 458–590

```
462 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
464 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
465 Вызывает check(SourceGraph && Schema)
466 Объявляет — bool bIsErrorFree = true;
468 Объявляет — const UFunction* FactoryFunction = GetFactoryFunction();
469 Если (FactoryFunction == nullptr)
471   Объявляет — const FName ProxyFunctionName = OperationAsyncType == EWebAPIOperationAsyncType::LatentAction ? LatentFunctionName : DelegatedFunctionName;
476   Объявляет — const FText ClassName = OperationClass ? FText::FromString(OperationClass->GetName()) : LOCTEXT("MissingClassString", "Unknown Class");
477   Объявляет — const FString FormattedMessage = FText::Format( LOCTEXT("WebOperationErrorFmt", "WebAPIOperation: Missing function {0} from class {1} for operation @@"), FText::FromString(ProxyFunctionName.GetPlainNameString()), ClassName ).ToString();
483   Вызывает CompilerContext.MessageLog.Error(*FormattedMessage, this)
484   Завершает вызов без значения
488 Объявляет — UK2Node_CallFunction* CallCreateOperationNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
489 Вызывает CallCreateOperationNode->SetFromFunction(FactoryFunction)
490 Вызывает CallCreateOperationNode->AllocateDefaultPins()
492 Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*FindPinChecked(UEdGraphSchema_K2::PN_Execute), *CallCreateOperationNode->FindPinChecked(UEdGraphSchema_K2::PN_Execute)).CanSafeConnect()
495 Перебор — for (UEdGraphPin* Pin : Pins)
497   Если (UE::WebAPI::Private::ValidDataPin(Pin, EGPD_Input))
499     Объявляет — UEdGraphPin* DestPin = CallCreateOperationNode->FindPin(Pin->PinName);
500     Обновляет bIsErrorFree операцией &= с DestPin && CompilerContext.MovePinLinksToIntermediate(*Pin, *DestPin).CanSafeConnect()
505 Объявляет — UEdGraphPin* const OperationObjectPin = CallCreateOperationNode->GetReturnValuePin();
506 Вызывает check(OperationObjectPin)
508 Объявляет — static const FName AsyncTaskProxyName(TEXT("AsyncTaskProxy"));
509 Объявляет — UEdGraphPin* OutputAsyncTaskProxy = FindPin(AsyncTaskProxyName);
510 Обновляет bIsErrorFree операцией &= с !OutputAsyncTaskProxy || CompilerContext.MovePinLinksToIntermediate(*OutputAsyncTaskProxy, *OperationObjectPin).CanSafeConnect()
512 Обновляет bIsErrorFree операцией &= с ExpandDefaultToSelfPin(CompilerContext, SourceGraph, CallCreateOperationNode)
515 Объявляет — TArray<UE::WebAPI::Private::FOutputPinAndLocalVariable> VariableOutputs;
516 Объявляет — bool bPassedFactoryOutputs = false;
517 Перебор — for (UEdGraphPin* CurrentPin : Pins)
519   Если ((OutputAsyncTaskProxy != CurrentPin) && UE::WebAPI::Private::ValidDataPin(CurrentPin, EGPD_Output))
521     Если (!bPassedFactoryOutputs)
523       Объявляет — UEdGraphPin* DestPin = CallCreateOperationNode->FindPin(CurrentPin->PinName);
524       Обновляет bIsErrorFree операцией &= с DestPin && CompilerContext.MovePinLinksToIntermediate(*CurrentPin, *DestPin).CanSafeConnect()
526     Иначе
528       Объявляет — const FEdGraphPinType& PinType = CurrentPin->PinType;
529       Объявляет — UK2Node_TemporaryVariable* TempVarOutput = CompilerContext.SpawnInternalVariable( this, PinType.PinCategory, PinType.PinSubCategory, PinType.PinSubCategoryObject.Get(), PinType.ContainerType, PinType.PinValueType);
531       Обновляет bIsErrorFree операцией &= с TempVarOutput->GetVariablePin() && CompilerContext.MovePinLinksToIntermediate(*CurrentPin, *TempVarOutput->GetVariablePin()).CanSafeConnect()
532       Вызывает VariableOutputs.Add(UE::WebAPI::Private::FOutputPinAndLocalVariable(CurrentPin, TempVarOutput))
535   Иначе
535     Если (!bPassedFactoryOutputs && CurrentPin && CurrentPin->Direction == EGPD_Output)
539       Записывает в bPassedFactoryOutputs значение (CurrentPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec) && (CurrentPin->PinName != UEdGraphSchema_K2::PN_Then)
544 Объявляет — UEdGraphPin* LastThenPin = CallCreateOperationNode->FindPinChecked(UEdGraphSchema_K2::PN_Then);
546 Объявляет — UK2Node_CallFunction* IsValidFuncNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
547 Объявляет — const FName IsValidFuncName = GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, IsValid);
548 Вызывает IsValidFuncNode->FunctionReference.SetExternalMember(IsValidFuncName, UKismetSystemLibrary::StaticClass())
549 Вызывает IsValidFuncNode->AllocateDefaultPins()
550 Объявляет — UEdGraphPin* IsValidInputPin = IsValidFuncNode->FindPinChecked(TEXT("Object"));
552 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(OperationObjectPin, IsValidInputPin)
554 Объявляет — UK2Node_IfThenElse* ValidateProxyNode = CompilerContext.SpawnIntermediateNode<UK2Node_IfThenElse>(this, SourceGraph);
555 Вызывает ValidateProxyNode->AllocateDefaultPins()
556 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(IsValidFuncNode->GetReturnValuePin(), ValidateProxyNode->GetConditionPin())
558 Обновляет bIsErrorFree операцией &= с Schema->TryCreateConnection(LastThenPin, ValidateProxyNode->GetExecPin())
559 Записывает в LastThenPin значение ValidateProxyNode->GetThenPin()
561 Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction)
563   Обновляет bIsErrorFree операцией &= с HandleDelegates(VariableOutputs, OperationObjectPin, LastThenPin, SourceGraph, CompilerContext)
566 Если (CallCreateOperationNode->FindPinChecked(UEdGraphSchema_K2::PN_Then) == LastThenPin)
568   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("MissingDelegateProperties", "WebAPIOperation: Proxy has no delegates defined. @@").ToString(), this)
569   Завершает вызов без значения
574 Объявляет — UEdGraphPin* OriginalThenPin = FindPin(UEdGraphSchema_K2::PN_Then);
576 Если (OriginalThenPin)
578   Обновляет bIsErrorFree операцией &= с CompilerContext.MovePinLinksToIntermediate(*OriginalThenPin, *LastThenPin).CanSafeConnect()
580 Обновляет bIsErrorFree операцией &= с CompilerContext.CopyPinLinksToIntermediate(*LastThenPin, *ValidateProxyNode->GetElsePin()).CanSafeConnect()
583 Если (!bIsErrorFree)
585   Вызывает CompilerContext.MessageLog.Error(*LOCTEXT("InternalConnectionError", "WebAPIOperation: Internal connection error. @@").ToString(), this)
589 Вызывает BreakAllNodeLinks()
```

<a id="sym-357135"></a>

## UK2Node_WebAPIOperation::GetCornerIcon

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 592 · function

```
FName UK2Node_WebAPIOperation::GetCornerIcon() const
```

AST · строки 592–598

```
595 Возвращает OperationAsyncType == EWebAPIOperationAsyncType::LatentAction ? Super::GetCornerIcon() : NAME_None
```

<a id="sym-357136"></a>

## UK2Node_WebAPIOperation::PostPlacedNewNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 600 · function

```
void UK2Node_WebAPIOperation::PostPlacedNewNode()
```

AST · строки 600–610

```
603 Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction && GetSchema()->GetGraphType(GetGraph()) == GT_Function)
605   Записывает в OperationAsyncType значение EWebAPIOperationAsyncType::Callback
606   Вызывает ReconstructNode()
609 Вызывает Super::PostPlacedNewNode()
```

<a id="sym-357137"></a>

## UK2Node_WebAPIOperation::PostPasteNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 612 · function

```
void UK2Node_WebAPIOperation::PostPasteNode()
```

AST · строки 612–623

```
614 Объявляет — const bool bIsFunctionGraph = GetSchema()->GetGraphType(GetGraph()) == GT_Function;
617 Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction && bIsFunctionGraph)
619   Вызывает ToggleAsyncType()
622 Вызывает Super::PostPasteNode()
```

<a id="sym-357138"></a>

## UK2Node_WebAPIOperation::GetMenuActions

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 625 · function

```
void UK2Node_WebAPIOperation::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 625–671

```
627 Операция — struct GetMenuActions_Utils { static void SetNodeFunc(UEdGraphNode* NewNode, bool /*bIsTemplateNode*/, TWeakObjectPtr<UFunction> FunctionPtr) { UK2Node_WebAPIOperation* OperationNode = CastChecked<UK2Node_WebAPIOperation>(NewNode); if (FunctionPtr.IsValid()) { const UFunction* Func = FunctionPtr.Get(); FString LatentFunctionName = Func->GetName(); FString DelegatedFunctionName = LatentFunctionName; DelegatedFunctionName.RemoveFromEnd(TEXT("Async")); OperationNode->OperationClass = Func->GetOuterUClass(); OperationNode->LatentFunctionName = FName(LatentFunctionName); OperationNode->DelegatedFunctionName = FName(DelegatedFunctionName); check(OperationNode->CacheOutcomeDelegates()); } } }
649 Объявляет — UClass* NodeClass = GetClass();
650 Вызывает ActionRegistrar.RegisterClassFactoryActions<UWebAPIOperationObject>( FBlueprintActionDatabaseRegistrar::FMakeFuncSpawnerDelegate::CreateLambda( [NodeClass](const UFunction* FactoryFunc) -> UBlueprintNodeSpawner* { // Skip functions without "Async" suffix - these should explicitly not be shown. // switching implementations between latent (async suffix) and callback (no suffix) is automatic. if(!FactoryFunc->GetName().EndsWith(TEXT("Async"))) { return nullptr; } UBlueprintNodeSpawner* NodeSpawner = UBlueprintFunctionNodeSpawner::Create(FactoryFunc); check(NodeSpawner != nullptr); NodeSpawner->NodeClass = NodeClass; const TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc)); NodeSpawner->CustomizeNodeDelegate = UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr); return NodeSpawner; }))
```

<a id="sym-357139"></a>

## UK2Node_WebAPIOperation::GetMenuActions::GetMenuActions_Utils::SetNodeFunc

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 629 · function

```
void UK2Node_WebAPIOperation::GetMenuActions::GetMenuActions_Utils::SetNodeFunc(UEdGraphNode * NewNode,bool,TWeakObjectPtr<UFunction> FunctionPtr)
```

AST · строки 629–646

```
631 Объявляет — UK2Node_WebAPIOperation* OperationNode = CastChecked<UK2Node_WebAPIOperation>(NewNode);
632 Если (FunctionPtr.IsValid())
634   Объявляет — const UFunction* Func = FunctionPtr.Get();
636   Объявляет — FString LatentFunctionName = Func->GetName();
637   Объявляет — FString DelegatedFunctionName = LatentFunctionName;
638   Вызывает DelegatedFunctionName.RemoveFromEnd(TEXT("Async"))
640   Записывает в OperationNode->OperationClass значение Func->GetOuterUClass()
641   Записывает в OperationNode->LatentFunctionName значение FName(LatentFunctionName)
642   Записывает в OperationNode->DelegatedFunctionName значение FName(DelegatedFunctionName)
644   Вызывает check(OperationNode->CacheOutcomeDelegates())
```

<a id="sym-357140"></a>

## UK2Node_WebAPIOperation::GetMenuActions::__anon7be32afb0202

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 653 · function

```
UBlueprintNodeSpawner * UK2Node_WebAPIOperation::GetMenuActions::__anon7be32afb0202(const UFunction* FactoryFunc)
```

Лямбда AST · строки 653–670

```
652 Захват лямбды — [NodeClass]
656 Если (!FactoryFunc->GetName().EndsWith(TEXT("Async")))
658   Возвращает nullptr
661 Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintFunctionNodeSpawner::Create(FactoryFunc);
662 Вызывает check(NodeSpawner != nullptr)
664 Записывает в NodeSpawner->NodeClass значение NodeClass
666 Объявляет — const TWeakObjectPtr<UFunction> FunctionPtr = MakeWeakObjectPtr(const_cast<UFunction*>(FactoryFunc));
667 Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(GetMenuActions_Utils::SetNodeFunc, FunctionPtr)
669 Возвращает NodeSpawner
```

<a id="sym-357141"></a>

## UK2Node_WebAPIOperation::PostReconstructNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 673 · function

```
void UK2Node_WebAPIOperation::PostReconstructNode()
```

AST · строки 673–684

```
676 Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction && GetSchema()->GetGraphType(GetGraph()) == GT_Function)
678   Вызывает ToggleAsyncType()
679   Завершает вызов без значения
682 Вызывает Super::PostReconstructNode()
683 Вызывает InvalidatePinTooltips()
```

<a id="sym-357142"></a>

## UK2Node_WebAPIOperation::SetAsyncType

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 686 · function

```
void UK2Node_WebAPIOperation::SetAsyncType(EWebAPIOperationAsyncType InAsyncType)
```

AST · строки 686–708

```
688 Если (InAsyncType != OperationAsyncType)
690   Записывает в OperationAsyncType значение InAsyncType
693   Если (OperationAsyncType == EWebAPIOperationAsyncType::LatentAction)
695     Вызывает ConvertCallbackToLatent()
697   Иначе
699     Вызывает ConvertLatentToCallback()
702   Объявляет — const bool bHasBeenConstructed = (Pins.Num() > 0);
703   Если (bHasBeenConstructed)
705     Вызывает ReconstructNode()
```

<a id="sym-357143"></a>

## UK2Node_WebAPIOperation::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 710 · function

```
bool UK2Node_WebAPIOperation::IsValid() const
```

AST · строки 710–715

```
712 Возвращает (LatentFunctionName != NAME_None || DelegatedFunctionName != NAME_None) && OperationClass != nullptr && ((bHasCompilerMessage && ErrorType >= EMessageSeverity::Info) || !bHasCompilerMessage)
```

<a id="sym-357144"></a>

## UK2Node_WebAPIOperation::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 718 · function

```
EDataValidationResult UK2Node_WebAPIOperation::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 718–729

```
720 Объявляет — EDataValidationResult ValidationResult = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
722 Если (OperationClass == nullptr)
724   Вызывает Context.AddError(LOCTEXT("Missing_OperationClass", "OperationClass is invalid or missing"))
725   Записывает в ValidationResult значение EDataValidationResult::Invalid
728 Возвращает ValidationResult
```

<a id="sym-357145"></a>

## UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 732 · function

```
const UK2Node_CustomEvent * UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate(const UK2Node_WebAPIOperation * InNode,const FName & InOutcomeName)
```

AST · строки 732–756

```
736 Вызывает check(InNode)
738 Объявляет — TArray<UEdGraphPin*> DelegatePins = InNode->GetRequestDelegatePins();
739 Если (UEdGraphPin** OutcomeDelegatePin = DelegatePins.FindByPredicate( [InOutcomeName](const UEdGraphPin* InPin) { return InPin->PinName.ToString().Contains(InOutcomeName.ToString()); }))
746   Перебор — for(const UEdGraphPin* LinkedPin : (*OutcomeDelegatePin)->LinkedTo)
748     Если (LinkedPin->GetOwningNode()->IsA<UK2Node_CustomEvent>())
750       Возвращает Cast<UK2Node_CustomEvent>(LinkedPin->GetOwningNode())
755 Возвращает nullptr
```

<a id="sym-357146"></a>

## UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate::__anon7be32afb0302

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 741 · function

```
UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate::__anon7be32afb0302(const UEdGraphPin* InPin)
```

Лямбда AST · строки 741–743

```
740 Захват лямбды — [InOutcomeName]
742 Возвращает InPin->PinName.ToString().Contains(InOutcomeName.ToString())
```

<a id="sym-357147"></a>

## UK2Node_WebAPIOperation::GetFactoryFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 758 · function

```
UFunction * UK2Node_WebAPIOperation::GetFactoryFunction() const
```

AST · строки 758–783

```
760 Если (OperationClass == nullptr)
762   Вызывает UE_LOGF(LogWebAPIBlueprintGraph, Error, "OperationClass null in %ls. Was a class deleted or saved on a non promoted build?", *GetFullName())
763   Возвращает nullptr
766 Объявляет — const FName ProxyFunctionName = OperationAsyncType == EWebAPIOperationAsyncType::LatentAction ? LatentFunctionName : DelegatedFunctionName;
771 Объявляет — FMemberReference FunctionReference;
772 Вызывает FunctionReference.SetExternalMember(ProxyFunctionName, OperationClass)
774 Объявляет — UFunction* FactoryFunction = FunctionReference.ResolveMember<UFunction>(GetBlueprint());
776 Если (FactoryFunction == nullptr)
778   Записывает в FactoryFunction значение OperationClass->FindFunctionByName(ProxyFunctionName)
779   Вызывает UE_CLOGF(FactoryFunction == nullptr, LogWebAPIBlueprintGraph, Error, "FactoryFunction %ls null in %ls. Was a class deleted or saved on a non promoted build?", *ProxyFunctionName.ToString(), *GetFullName())
782 Возвращает FactoryFunction
```

<a id="sym-357148"></a>

## UK2Node_WebAPIOperation::GetRedirectPinNames

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 785 · function

```
void UK2Node_WebAPIOperation::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

Передаёт управление Super::GetRedirectPinNames с аргументами Pin, RedirectPinNames. Сам вызов записан как отдельная инструкция.

AST · строки 785–790

```
789 Вызывает Super::GetRedirectPinNames(Pin, RedirectPinNames)
```

<a id="sym-357149"></a>

## UK2Node_WebAPIOperation::ExpandDefaultToSelfPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 792 · function

```
bool UK2Node_WebAPIOperation::ExpandDefaultToSelfPin(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph,UK2Node_CallFunction * InIntermediateProxyNode)
```

AST · строки 792–824

```
797 Если (InSourceGraph && InIntermediateProxyNode)
800   Если (const UFunction* TargetFunc = InIntermediateProxyNode->GetTargetFunction())
802     Объявляет — const FString& MetaData = TargetFunc->GetMetaData(FBlueprintMetadata::MD_DefaultToSelf);
803     Если (!MetaData.IsEmpty())
806       Если (UEdGraphPin* DefaultToSelfPin = InIntermediateProxyNode->FindPinChecked(MetaData, EGPD_Input))
809         Если (DefaultToSelfPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface && DefaultToSelfPin->LinkedTo.Num() == 0)
811           Объявляет — const UEdGraphSchema_K2* Schema = InCompilerContext.GetSchema();
813           Объявляет — UK2Node_Self* SelfNode = InCompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, InSourceGraph);
814           Вызывает SelfNode->AllocateDefaultPins()
815           Объявляет — UEdGraphPin* SelfPin = SelfNode->FindPinChecked(UEdGraphSchema_K2::PSC_Self);
817           Возвращает Schema->TryCreateConnection(DefaultToSelfPin, SelfPin)
823 Возвращает true
```

<a id="sym-357150"></a>

## UK2Node_WebAPIOperation::HandleDelegates

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 826 · function

```
bool UK2Node_WebAPIOperation::HandleDelegates(const TArray<UE::WebAPI::Private::FOutputPinAndLocalVariable> & VariableOutputs,UEdGraphPin * ProxyObjectPin,UEdGraphPin * & InOutLastThenPin,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

AST · строки 826–840

```
833 Объявляет — bool bIsErrorFree = true;
834 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIt(OperationClass); PropertyIt && bIsErrorFree; ++PropertyIt)
836   Объявляет — UEdGraphPin* LastActivatedThenPin = nullptr;
837   Обновляет bIsErrorFree операцией &= с UE::WebAPI::Private::HandleDelegateImplementation(*PropertyIt, VariableOutputs, ProxyObjectPin, InOutLastThenPin, LastActivatedThenPin, this, SourceGraph, CompilerContext)
839 Возвращает bIsErrorFree
```

<a id="sym-357151"></a>

## UK2Node_WebAPIOperation::CacheOutcomeDelegates

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 842 · function

```
bool UK2Node_WebAPIOperation::CacheOutcomeDelegates()
```

AST · строки 842–869

```
845 Если (!PositiveDelegateProperty.IsValid() || !NegativeDelegateProperty.IsValid())
847   Вызывает check(OperationClass)
849   Объявляет — static FString PositiveOutcomeNameStr = UE::WebAPI::Operation::PositiveOutcomeName.ToString();
850   Объявляет — static FString NegativeOutcomeNameStr = UE::WebAPI::Operation::NegativeOutcomeName.ToString();
852   Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIt(OperationClass); PropertyIt; ++PropertyIt)
854     Если ((*PropertyIt)->GetName().Contains(PositiveOutcomeNameStr))
856       Записывает в PositiveDelegateProperty значение *PropertyIt
858     Иначе
858       Если ((*PropertyIt)->GetName().Contains(NegativeOutcomeNameStr))
860         Записывает в NegativeDelegateProperty значение *PropertyIt
865 Вызывает check(PositiveDelegateProperty.IsValid())
866 Вызывает check(NegativeDelegateProperty.IsValid())
868 Возвращает true
```

<a id="sym-357152"></a>

## UK2Node_WebAPIOperation::InvalidatePinTooltips

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 871 · function

```
void UK2Node_WebAPIOperation::InvalidatePinTooltips()
```

Выполняет присваивание bPinTooltipsValid из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 871–874

```
873 Записывает в bPinTooltipsValid значение false
```

<a id="sym-357153"></a>

## UK2Node_WebAPIOperation::FindPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 876 · function

```
UEdGraphPin * UK2Node_WebAPIOperation::FindPin(const FName & InName,const EEdGraphPinDirection & InDirection,const FName & InCategory,bool bFindPartial) const
```

Возвращает результат UE::WebAPI::Graph::FindPin с аргументами this, InName, InDirection, InCategory, bFindPartial. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–883

```
882 Возвращает UE::WebAPI::Graph::FindPin(this, InName, InDirection, InCategory, bFindPartial)
```

<a id="sym-357154"></a>

## UK2Node_WebAPIOperation::FindPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 885 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::FindPins(const FString & InName,const EEdGraphPinDirection & InDirection,bool bOnlySplitPins) const
```

Возвращает результат UE::WebAPI::Graph::FindPins с аргументами this, InName, InDirection, bOnlySplitPins. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–891

```
890 Возвращает UE::WebAPI::Graph::FindPins(this, InName, InDirection, bOnlySplitPins)
```

<a id="sym-357155"></a>

## UK2Node_WebAPIOperation::GetRequestPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 893 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetRequestPins() const
```

AST · строки 893–898

```
895 Объявляет — TArray<UEdGraphPin*> RequestPins = FindPins(TEXT("Request"), EGPD_Input);
896 Вызывает ensureMsgf(!RequestPins.IsEmpty(), TEXT("The function must contain a parameter with \"Request\" in the name."))
897 Возвращает RequestPins
```

<a id="sym-357156"></a>

## UK2Node_WebAPIOperation::GetRequestDelegatePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 900 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetRequestDelegatePins() const
```

AST · строки 900–907

```
902 Возвращает Pins.FilterByPredicate([](const UEdGraphPin* InPin) { return InPin->Direction == EGPD_Input && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Delegate; })
```

<a id="sym-357157"></a>

## UK2Node_WebAPIOperation::GetRequestDelegatePins::__anon7be32afb0402

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 903 · function

```
UK2Node_WebAPIOperation::GetRequestDelegatePins::__anon7be32afb0402(const UEdGraphPin* InPin)
```

Лямбда AST · строки 903–906

```
902 Захват лямбды — []
904 Возвращает InPin->Direction == EGPD_Input && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Delegate
```

<a id="sym-357158"></a>

## UK2Node_WebAPIOperation::GetResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 909 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetResponsePins() const
```

Возвращает результат UE::WebAPI::Graph::GetResponsePins с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 909–912

```
911 Возвращает UE::WebAPI::Graph::GetResponsePins(this)
```

<a id="sym-357159"></a>

## UK2Node_WebAPIOperation::FindThenPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 914 · function

```
UEdGraphPin * UK2Node_WebAPIOperation::FindThenPin() const
```

Возвращает результат FindPin с аргументами UEdGraphSchema_K2::PN_Then, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 914–917

```
916 Возвращает FindPin(UEdGraphSchema_K2::PN_Then, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec)
```

<a id="sym-357160"></a>

## UK2Node_WebAPIOperation::GetResponseExecPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 919 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetResponseExecPins() const
```

AST · строки 919–927

```
921 Возвращает Pins.FilterByPredicate([](const UEdGraphPin* InPin) { return InPin->Direction == EGPD_Output && InPin->PinName.ToString().StartsWith(TEXT("On")) && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec; })
```

<a id="sym-357161"></a>

## UK2Node_WebAPIOperation::GetResponseExecPins::__anon7be32afb0502

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 922 · function

```
UK2Node_WebAPIOperation::GetResponseExecPins::__anon7be32afb0502(const UEdGraphPin* InPin)
```

Лямбда AST · строки 922–926

```
921 Захват лямбды — []
923 Возвращает InPin->Direction == EGPD_Output && InPin->PinName.ToString().StartsWith(TEXT("On")) && InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec
```

<a id="sym-357162"></a>

## UK2Node_WebAPIOperation::GetErrorResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 929 · function

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetErrorResponsePins() const
```

Возвращает результат UE::WebAPI::Graph::GetErrorResponsePins с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 929–932

```
931 Возвращает UE::WebAPI::Graph::GetErrorResponsePins(this)
```

<a id="sym-357163"></a>

## UK2Node_WebAPIOperation::MakeCustomEvent

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 934 · function

```
UK2Node_CustomEvent * UK2Node_WebAPIOperation::MakeCustomEvent(const FName & InName,const UFunction * InSignature,const FVector2D & InPosition)
```

AST · строки 934–971

```
939 Если (!GetBlueprint() || !GetBlueprint()->SupportsEventGraphs())
941   Возвращает nullptr
944 Объявляет — UEdGraph* Graph = GetGraph();
945 Если (GetSchema()->GetGraphType(GetGraph()) != EGraphType::GT_Ubergraph)
947   Записывает в Graph значение GetBlueprint()->GetLastEditedUberGraph()
948   Если (!Graph)
950     Вызывает FKismetEditorUtilities::CreateDefaultEventGraphs(GetBlueprint())
952     Если (GetBlueprint()->UbergraphPages.IsEmpty())
954       Возвращает nullptr
957     Иначе
959       Возвращает MakeCustomEvent(InName, InSignature, InPosition)
964 Объявляет — const FString FunctionName = FString::Printf(TEXT("%s_Event"), *InName.ToString());
965 Объявляет — UK2Node_CustomEvent* CustomEventNode = UK2Node_CustomEvent::CreateFromFunction(InPosition, Graph, FunctionName, InSignature, false);
967 Вызывает UE::WebAPI::Graph::SplitPins(UE::WebAPI::Graph::GetResponsePins(CustomEventNode))
968 Вызывает UE::WebAPI::Graph::SplitPins(UE::WebAPI::Graph::GetErrorResponsePins(CustomEventNode))
970 Возвращает CustomEventNode
```

<a id="sym-357164"></a>

## FLatentActionPinMap::FLatentActionPinMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 977 · function

```
FLatentActionPinMap::FLatentActionPinMap(const UK2Node_WebAPIOperation * InNode)
```

AST · строки 977–989

```
979 Вызывает check(InNode)
981 Записывает в ExecIn значение InNode->GetExecPin()
982 Записывает в RequestParameters значение InNode->GetRequestPins()
984 Записывает в ExecOut значение InNode->FindThenPin()
985 Записывает в ExecPositive значение InNode->FindPin(UE::WebAPI::Operation::PositiveOutcomeName, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec, true)
986 Записывает в ExecNegative значение InNode->FindPin(UE::WebAPI::Operation::NegativeOutcomeName, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec, true)
987 Записывает в Responses значение InNode->GetResponsePins()
988 Вызывает Responses.Append(InNode->GetErrorResponsePins())
```

<a id="sym-357165"></a>

## FLatentActionPinMap::GetOutcomeExec

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1005 · function

```
UEdGraphPin * FLatentActionPinMap::GetOutcomeExec(int32 InIndex) const
```

AST · строки 1005–1008

```
1007 Возвращает InIndex == 0 ? ExecPositive : ExecNegative
```

<a id="sym-357166"></a>

## FLatentActionPinMap::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1010 · function

```
bool FLatentActionPinMap::IsValid() const
```

AST · строки 1010–1018

```
1012 Возвращает ExecIn && (RequestParameters.IsEmpty() ? true : Algo::AllOf(RequestParameters)) && ExecOut && ExecPositive && ExecNegative && (Responses.IsEmpty() ? true : Algo::AllOf(Responses))
```

<a id="sym-357167"></a>

## FOutcomeEventPinMap::FOutcomeEventPinMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1025 · prototype

```
FOutcomeEventPinMap::FOutcomeEventPinMap()
```

Явное объявление · строки 1025–1025

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357168"></a>

## FOutcomeEventPinMap::FOutcomeEventPinMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1026 · function

```
FOutcomeEventPinMap::FOutcomeEventPinMap(FName InName,const UK2Node_CustomEvent * InNode,const UFunction * InSignature)
```

AST · строки 1026–1036

```
1028 Вызывает check(InNode)
1029 Вызывает check(InSignature)
1031 Записывает в OutcomeName значение InName
1032 Записывает в ExecOut значение UE::WebAPI::Graph::FindPin(InNode, UEdGraphSchema_K2::PN_Then, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec)
1033 Записывает в DelegatePin значение InNode->FindPinChecked(InNode->DelegateOutputName)
1034 Записывает в Responses значение UE::WebAPI::Graph::GetResponsePins(InNode)
1035 Вызывает Responses.Append(UE::WebAPI::Graph::GetErrorResponsePins(InNode))
```

<a id="sym-357169"></a>

## FOutcomeEventPinMap::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1048 · function

```
bool FOutcomeEventPinMap::IsValid() const
```

AST · строки 1048–1053

```
1050 Возвращает ExecOut && DelegatePin && (Responses.IsEmpty() ? true : Algo::AllOf(Responses))
```

<a id="sym-357170"></a>

## FCallbackActionPinMap::FCallbackActionPinMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1061 · function

```
FCallbackActionPinMap::FCallbackActionPinMap(const UK2Node_WebAPIOperation * InNode)
```

AST · строки 1061–1066

```
1062 Инициализирует — : FCallbackActionPinMap(InNode , UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate(InNode, UE::WebAPI::Operation::PositiveOutcomeName) , UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate(InNode, UE::WebAPI::Operation::NegativeOutcomeName))
1065 Пустое тело функции.
```

<a id="sym-357171"></a>

## FCallbackActionPinMap::FCallbackActionPinMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1068 · function

```
FCallbackActionPinMap::FCallbackActionPinMap(const UK2Node_WebAPIOperation * InNode,const UK2Node_CustomEvent * InPositiveEvent,const UK2Node_CustomEvent * InNegativeEvent)
```

AST · строки 1068–1089

```
1073 Вызывает check(InNode)
1074 Вызывает check(InPositiveEvent)
1075 Вызывает check(InNegativeEvent)
1077 Записывает в ExecIn значение InNode->GetExecPin()
1078 Записывает в RequestParameters значение InNode->GetRequestPins()
1079 Записывает в CallbackPositive значение InNode->FindPin(UE::WebAPI::Operation::PositiveOutcomeName, EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_K2::PC_Delegate, true)
1080 Записывает в CallbackNegative значение InNode->FindPin(UE::WebAPI::Operation::NegativeOutcomeName, EEdGraphPinDirection::EGPD_Input, UEdGraphSchema_K2::PC_Delegate, true)
1082 Вызывает check(InNode->PositiveDelegateProperty.IsValid())
1083 Записывает в DelegateProperty значение InNode->PositiveDelegateProperty.Get()
1085 Записывает в ExecOut значение InNode->FindThenPin()
1087 Записывает в PositiveEventNodeMap значение FOutcomeEventPinMap(UE::WebAPI::Operation::PositiveOutcomeName, InPositiveEvent, DelegateProperty->SignatureFunction)
1088 Записывает в NegativeEventNodeMap значение FOutcomeEventPinMap(UE::WebAPI::Operation::NegativeOutcomeName, InNegativeEvent, DelegateProperty->SignatureFunction)
```

<a id="sym-357172"></a>

## FCallbackActionPinMap::GetCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1110 · function

```
UEdGraphPin * FCallbackActionPinMap::GetCallback(int32 InIndex) const
```

AST · строки 1110–1113

```
1112 Возвращает InIndex == 0 ? CallbackPositive : CallbackNegative
```

<a id="sym-357173"></a>

## FCallbackActionPinMap::GetEventNodeMap

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1115 · function

```
const FOutcomeEventPinMap & FCallbackActionPinMap::GetEventNodeMap(int32 InIndex) const
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает InIndex == 0 ? PositiveEventNodeMap : NegativeEventNodeMap
```

<a id="sym-357174"></a>

## FCallbackActionPinMap::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1120 · function

```
bool FCallbackActionPinMap::IsValid() const
```

AST · строки 1120–1127

```
1122 Возвращает ExecIn && (RequestParameters.IsEmpty() ? true : Algo::AllOf(RequestParameters)) && CallbackPositive && CallbackNegative && ExecOut
```

<a id="sym-357175"></a>

## UK2Node_WebAPIOperation::ConvertLatentToCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1130 · function

```
void UK2Node_WebAPIOperation::ConvertLatentToCallback()
```

AST · строки 1130–1181

```
1132 Вызывает CacheOutcomeDelegates()
1134 Объявляет — const FLatentActionPinMap LatentActionPinMap(this);
1135 Вызывает check(LatentActionPinMap.IsValid())
1137 Объявляет — const static TArray<FName, TFixedAllocator<2>> OutcomeNames = {UE::WebAPI::Operation::PositiveOutcomeName, UE::WebAPI::Operation::NegativeOutcomeName };
1138 Объявляет — TArray<UEdGraphPin*, TFixedAllocator<2>> LatentActionOutcomePins = { LatentActionPinMap.ExecPositive, LatentActionPinMap.ExecNegative };
1140 Объявляет — TArray<UK2Node_CustomEvent*, TFixedAllocator<2>> OutcomeEvents = { nullptr, nullptr };
1143 Цикл — for(int32 Idx = 0; Idx < OutcomeNames.Num(); ++Idx)
1145   Объявляет — const UEdGraphPin* OutcomeExecPin = LatentActionOutcomePins[Idx];
1146   Объявляет — FName OutcomeName = OutcomeNames[Idx];
1149   Объявляет — FVector2D OperationNodePosition = { static_cast<double>(NodePosX), static_cast<double>(NodePosY) };
1150   Обновляет OperationNodePosition операцией += с FVector2D(-200, OutcomeName == UE::WebAPI::Operation::PositiveOutcomeName ? 200 : 400)
1151   Объявляет — UK2Node_CustomEvent* CustomEvent = MakeCustomEvent(OutcomeName, PositiveDelegateProperty->SignatureFunction, OperationNodePosition);
1152   Записывает в OutcomeEvents[Idx] значение CustomEvent
1153   Вызывает check(CustomEvent)
1156   Объявляет — UEdGraphPin* EventExecPin = UE::WebAPI::Graph::FindPin(CustomEvent, UEdGraphSchema_K2::PN_Then, EEdGraphPinDirection::EGPD_Output, UEdGraphSchema_K2::PC_Exec);
1157   Вызывает UE::WebAPI::Graph::TransferPinConnections(OutcomeExecPin, EventExecPin)
1161 Вызывает AllocateDefaultPins()
1163 Объявляет — const FCallbackActionPinMap CallbackActionPinMap(this, OutcomeEvents[0], OutcomeEvents[1]);
1164 Вызывает check(CallbackActionPinMap.IsValid())
1167 Цикл — for(int32 Idx = 0; Idx < OutcomeNames.Num(); ++Idx)
1169   Объявляет — UEdGraphPin* CustomEventDelegatePin = CallbackActionPinMap.GetEventNodeMap(Idx).DelegatePin;
1172   Объявляет — UEdGraphPin* OperationDelegatePin = CallbackActionPinMap.GetCallback(Idx);
1173   Вызывает OperationDelegatePin->GetSchema()->TryCreateConnection(CustomEventDelegatePin, OperationDelegatePin)
1175   Объявляет — TArray<UEdGraphPin*> PinsInUse = UE::WebAPI::Graph::FilterPinsByRelated(LatentActionOutcomePins[Idx], LatentActionPinMap.Responses);
1176   Вызывает UE::WebAPI::Graph::TransferPins(PinsInUse, CallbackActionPinMap.GetEventNodeMap(Idx).Responses)
1180 Вызывает ReconstructNode()
```

<a id="sym-357176"></a>

## UK2Node_WebAPIOperation::ConvertCallbackToLatent

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1183 · function

```
void UK2Node_WebAPIOperation::ConvertCallbackToLatent()
```

AST · строки 1183–1228

```
1185 Вызывает CacheOutcomeDelegates()
1187 Объявляет — const static TArray<FName, TFixedAllocator<2>> OutcomeNames = { UE::WebAPI::Operation::PositiveOutcomeName, UE::WebAPI::Operation::NegativeOutcomeName };
1190 Объявляет — const FCallbackActionPinMap CallbackActionPinMap(this);
1191 Вызывает check(CallbackActionPinMap.IsValid())
1194 Вызывает AllocateDefaultPins()
1196 Объявляет — const FLatentActionPinMap LatentActionPinMap(this);
1197 Вызывает check(LatentActionPinMap.IsValid())
1199 Цикл — for(int32 Idx = 0; Idx < OutcomeNames.Num(); ++Idx)
1202   Объявляет — const FOutcomeEventPinMap& CustomEventPinMap = CallbackActionPinMap.GetEventNodeMap(Idx);
1205   Объявляет — const UEdGraphPin* EventExecPin = CustomEventPinMap.ExecOut;
1206   Вызывает UE::WebAPI::Graph::TransferPinConnections(EventExecPin, LatentActionPinMap.GetOutcomeExec(Idx))
1209   Объявляет — TArray<UEdGraphPin*> PinsInUse = UE::WebAPI::Graph::FilterPinsByRelated(CustomEventPinMap.ExecOut, CustomEventPinMap.Responses);
1210   Вызывает UE::WebAPI::Graph::TransferPins(PinsInUse, LatentActionPinMap.Responses)
1212   Объявляет — const bool bNothingLinkedToCustomEvent = Algo::AllOf(CustomEventPinMap.Responses, [](const UEdGraphPin* InPin) { return InPin->LinkedTo.IsEmpty(); });
1219   Если (bNothingLinkedToCustomEvent)
1221     Объявляет — UEdGraphNode* CustomEventNode = CustomEventPinMap.ExecOut->GetOwningNode();
1222     Вызывает CustomEventNode->GetGraph()->RemoveNode(CustomEventNode)
1227 Вызывает ReconstructNode()
```

<a id="sym-357177"></a>

## UK2Node_WebAPIOperation::ConvertCallbackToLatent::__anon7be32afb0602

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1214 · function

```
UK2Node_WebAPIOperation::ConvertCallbackToLatent::__anon7be32afb0602(const UEdGraphPin* InPin)
```

Лямбда AST · строки 1214–1216

```
1213 Захват лямбды — []
1215 Возвращает InPin->LinkedTo.IsEmpty()
```

<a id="sym-357178"></a>

## UK2Node_WebAPIOperation::ToggleAsyncType

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.cpp, строка 1230 · function

```
void UK2Node_WebAPIOperation::ToggleAsyncType()
```

AST · строки 1230–1240

```
1232 Объявляет — const FText TransactionTitle = OperationAsyncType == EWebAPIOperationAsyncType::Callback ? LOCTEXT("ToggleAsyncTypeToLatentAction", "Convert to Latent Action") : LOCTEXT("ToggleAsyncTypeToCallback", "Convert to Callback responses");
1236 Объявляет — const FScopedTransaction Transaction(TransactionTitle);
1237 Вызывает Modify()
1239 Вызывает SetAsyncType(StaticCast<EWebAPIOperationAsyncType>(FMath::Abs(StaticCast<int8>(OperationAsyncType) - 1)))
```

<a id="sym-357179"></a>

## UE::WebAPI::Private::FOutputPinAndLocalVariable::FOutputPinAndLocalVariable

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 24 · function

```
UE::WebAPI::Private::FOutputPinAndLocalVariable::FOutputPinAndLocalVariable(UEdGraphPin * Pin,UK2Node_TemporaryVariable * Var)
```

AST · строки 24–26

```
25 Инициализирует — : OutputPin(Pin) , TempVar(Var)
26 Пустое тело функции.
```

<a id="sym-357180"></a>

## UK2Node_WebAPIOperation::AllocateDefaultPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 49 · prototype

```
void UK2Node_WebAPIOperation::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0358.md#sym-357126)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-357181"></a>

## UK2Node_WebAPIOperation::GetNodeTitle

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 50 · prototype

```
FText UK2Node_WebAPIOperation::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357127)

<a id="sym-357182"></a>

## UK2Node_WebAPIOperation::GetTooltipText

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 51 · prototype

```
FText UK2Node_WebAPIOperation::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357128)

<a id="sym-357183"></a>

## UK2Node_WebAPIOperation::ReconstructNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 52 · prototype

```
void UK2Node_WebAPIOperation::ReconstructNode()
```

[Разбор связанной реализации](symbols-0358.md#sym-357129)

<a id="sym-357184"></a>

## UK2Node_WebAPIOperation::IsCompatibleWithGraph

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 53 · prototype

```
bool UK2Node_WebAPIOperation::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357130)

<a id="sym-357185"></a>

## UK2Node_WebAPIOperation::GetNodeContextMenuActions

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 54 · prototype

```
void UK2Node_WebAPIOperation::GetNodeContextMenuActions(class UToolMenu * Menu,class UGraphNodeContextMenuContext * Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357131)

<a id="sym-357186"></a>

## UK2Node_WebAPIOperation::PostPlacedNewNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 55 · prototype

```
void UK2Node_WebAPIOperation::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0358.md#sym-357136)

<a id="sym-357187"></a>

## UK2Node_WebAPIOperation::PostPasteNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 56 · prototype

```
void UK2Node_WebAPIOperation::PostPasteNode()
```

[Разбор связанной реализации](symbols-0358.md#sym-357137)

<a id="sym-357188"></a>

## UK2Node_WebAPIOperation::CanPasteHere

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 57 · prototype

```
bool UK2Node_WebAPIOperation::CanPasteHere(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357133)

<a id="sym-357189"></a>

## UK2Node_WebAPIOperation::ExpandNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 61 · prototype

```
void UK2Node_WebAPIOperation::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0358.md#sym-357134)

Комментарий исходника

```
UK2Node interface
```

<a id="sym-357190"></a>

## UK2Node_WebAPIOperation::GetCornerIcon

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 62 · prototype

```
FName UK2Node_WebAPIOperation::GetCornerIcon() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357135)

<a id="sym-357191"></a>

## UK2Node_WebAPIOperation::GetMenuActions

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 63 · prototype

```
void UK2Node_WebAPIOperation::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357138)

<a id="sym-357192"></a>

## UK2Node_WebAPIOperation::PostReconstructNode

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 64 · prototype

```
void UK2Node_WebAPIOperation::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0358.md#sym-357141)

<a id="sym-357193"></a>

## UK2Node_WebAPIOperation::SetAsyncType

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 68 · prototype

```
void UK2Node_WebAPIOperation::SetAsyncType(EWebAPIOperationAsyncType InAsyncType)
```

[Разбор связанной реализации](symbols-0358.md#sym-357142)

Комментарий исходника

```
Set the operation call type. If it differs from the current, the node will be re-arranged to suit the new type.
```

<a id="sym-357194"></a>

## UK2Node_WebAPIOperation::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 71 · prototype

```
bool UK2Node_WebAPIOperation::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357143)

Комментарий исходника

```
Validity of this node.
```

<a id="sym-357195"></a>

## UK2Node_WebAPIOperation::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 75 · prototype

```
EDataValidationResult UK2Node_WebAPIOperation::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357144)

Комментарий исходника

```
Add node validity to data validation messages.
```

<a id="sym-357196"></a>

## UK2Node_WebAPIOperation::GetFactoryFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 80 · prototype

```
UFunction * UK2Node_WebAPIOperation::GetFactoryFunction() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357147)

Комментарий исходника

```
Returns the factory function (checked)
```

<a id="sym-357197"></a>

## UK2Node_WebAPIOperation::GetRedirectPinNames

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 83 · prototype

```
void UK2Node_WebAPIOperation::GetRedirectPinNames(const UEdGraphPin & Pin,TArray<FString> & RedirectPinNames) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357148)

Комментарий исходника

```
Determines what the possible redirect pin names are *
```

<a id="sym-357198"></a>

## UK2Node_WebAPIOperation::ExpandDefaultToSelfPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 96 · prototype

```
bool UK2Node_WebAPIOperation::ExpandDefaultToSelfPin(FKismetCompilerContext & InCompilerContext,UEdGraph * InSourceGraph,UK2Node_CallFunction * InIntermediateProxyNode)
```

[Разбор связанной реализации](symbols-0358.md#sym-357149)

Комментарий исходника

```
If a the DefaultToSelf pin exists then it needs an actual connection to get properly casted
during compilation.

@param InCompilerContext			The current compiler context used during expansion
@param InSourceGraph				The graph to place the expanded self node on
@param InIntermediateProxyNode		The spawned intermediate proxy node that has a DefaultToSelfPin

@return	True if a successful connection was made to an intermediate node
		or if one was not necessary. False if a connection was failed.
```

<a id="sym-357199"></a>

## UK2Node_WebAPIOperation::HandleDelegates

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 99 · prototype

```
bool UK2Node_WebAPIOperation::HandleDelegates(const TArray<UE::WebAPI::Private::FOutputPinAndLocalVariable> & VariableOutputs,UEdGraphPin * ProxyObjectPin,UEdGraphPin * & InOutLastThenPin,UEdGraph * SourceGraph,FKismetCompilerContext & CompilerContext)
```

[Разбор связанной реализации](symbols-0358.md#sym-357150)

Комментарий исходника

```
Expand out the logic to handle the delegate output pins
```

<a id="sym-357200"></a>

## UK2Node_WebAPIOperation::CacheOutcomeDelegates

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 104 · prototype

```
bool UK2Node_WebAPIOperation::CacheOutcomeDelegates()
```

[Разбор связанной реализации](symbols-0358.md#sym-357151)

Комментарий исходника

```
Checks and caches outcome (success, error) delegates, returning true if both resolved.
```

<a id="sym-357201"></a>

## UK2Node_WebAPIOperation::InvalidatePinTooltips

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 107 · prototype

```
void UK2Node_WebAPIOperation::InvalidatePinTooltips()
```

[Разбор связанной реализации](symbols-0358.md#sym-357152)

Комментарий исходника

```
Invalidates current pin tool tips, so that they will be refreshed before being displayed:
```

<a id="sym-357202"></a>

## UK2Node_WebAPIOperation::FindPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 115 · prototype

```
UEdGraphPin * UK2Node_WebAPIOperation::FindPin(const FName & InName,const EEdGraphPinDirection & InDirection=EEdGraphPinDirection::EGPD_MAX,const FName & InCategory=NAME_All,bool bFindPartial=false) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357153)

Комментарий исходника

```
Find a single pin according to various criteria.
```

<a id="sym-357203"></a>

## UK2Node_WebAPIOperation::FindPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 122 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::FindPins(const FString & InName,const EEdGraphPinDirection & InDirection=EEdGraphPinDirection::EGPD_MAX,bool bOnlySplitPins=true) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357154)

Комментарий исходника

```
Find multiple pins according to various criteria.
```

<a id="sym-357204"></a>

## UK2Node_WebAPIOperation::FindThenPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 127 · prototype

```
UEdGraphPin * UK2Node_WebAPIOperation::FindThenPin() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357159)

<a id="sym-357205"></a>

## UK2Node_WebAPIOperation::GetRequestPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 130 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetRequestPins() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357155)

Комментарий исходника

```
Get all input pins that correspond to operation parameters.
```

<a id="sym-357206"></a>

## UK2Node_WebAPIOperation::GetRequestDelegatePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 133 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetRequestDelegatePins() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357156)

Комментарий исходника

```
Get both input request delegate pins, will return empty if this is Latent.
```

<a id="sym-357207"></a>

## UK2Node_WebAPIOperation::GetResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 136 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetResponsePins() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357158)

Комментарий исходника

```
Get all (non-exec, non-error) output pins, will return empty if this uses Callbacks.
```

<a id="sym-357208"></a>

## UK2Node_WebAPIOperation::GetResponseExecPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 139 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetResponseExecPins() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357160)

Комментарий исходника

```
Get both outcome exec pins, will return empty if this uses Callbacks.
```

<a id="sym-357209"></a>

## UK2Node_WebAPIOperation::GetErrorResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 142 · prototype

```
TArray<UEdGraphPin * > UK2Node_WebAPIOperation::GetErrorResponsePins() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357162)

Комментарий исходника

```
Get all error output pins, will return empty if this uses Callbacks.
```

<a id="sym-357210"></a>

## UK2Node_WebAPIOperation::MakeCustomEvent

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 145 · prototype

```
class:UK2Node_CustomEvent * UK2Node_WebAPIOperation::MakeCustomEvent(const FName & InName,const UFunction * InSignature,const FVector2D & InPosition={})
```

[Разбор связанной реализации](symbols-0358.md#sym-357163)

Комментарий исходника

```
Make and return a custom event in either the calling graph (if not function), or event graph.
```

<a id="sym-357211"></a>

## UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 150 · prototype

```
const UK2Node_CustomEvent * UK2Node_WebAPIOperation::GetCustomEventForOutcomeDelegate(const UK2Node_WebAPIOperation * InNode,const FName & InOutcomeName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357145)

Комментарий исходника

```
Get or make a custom event node for the supplied outcome.
```

<a id="sym-357212"></a>

## UK2Node_WebAPIOperation::ConvertLatentToCallback

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 153 · prototype

```
void UK2Node_WebAPIOperation::ConvertLatentToCallback()
```

[Разбор связанной реализации](symbols-0358.md#sym-357175)

Комментарий исходника

```
Called when converting FROM latent TO callback.
```

<a id="sym-357213"></a>

## UK2Node_WebAPIOperation::ConvertCallbackToLatent

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 156 · prototype

```
void UK2Node_WebAPIOperation::ConvertCallbackToLatent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357176)

Комментарий исходника

```
Called when converting FROM callback TO latent.
```

<a id="sym-357214"></a>

## UK2Node_WebAPIOperation::ToggleAsyncType

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/K2Node_WebAPIOperation.h, строка 159 · prototype

```
void UK2Node_WebAPIOperation::ToggleAsyncType()
```

[Разбор связанной реализации](symbols-0358.md#sym-357178)

Комментарий исходника

```
Flips the node's Async Type.
```

<a id="sym-357215"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogWebAPIBlueprintGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-357216"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebAPIBlueprintGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-357217"></a>

## FWebAPIBlueprintGraphModule::StartupModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphModule.cpp, строка 11 · function

```
void FWebAPIBlueprintGraphModule::StartupModule()
```

AST · строки 11–19

```
14 Объявляет — FBlueprintActionFilter WebAPIOperationFilter(FBlueprintActionFilter::BPFILTER_NoFlags);
15 Вызывает WebAPIOperationFilter.PermittedNodeTypes.Add(UK2Node_WebAPIOperation::StaticClass())
18 Вызывает FBlueprintActionFilter::AddUnique(WebAPIOperationFilter.TargetClasses, UK2Node_WebAPIOperation::StaticClass())
```

<a id="sym-357218"></a>

## FWebAPIBlueprintGraphModule::ShutdownModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphModule.cpp, строка 21 · function

```
void FWebAPIBlueprintGraphModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-357219"></a>

## UE::WebAPI::Operation::GetOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 15 · function

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetOutcomeDelegate(const TSubclassOf<UWebAPIOperationObject> & InOperationClass,FName InOutcomeName)
```

AST · строки 15–52

```
17 Вызывает check(InOperationClass)
19 Объявляет — FCachedOutcome* CachedOutcome = nullptr;
22 Если (FCachedOutcome* Found = CachedOutcomeDelegates.Find(InOperationClass->GetFName()))
25   Если (Found->Get<Index>().IsValid())
27     Возвращает Found->Get<Index>().Get()
31   Записывает в CachedOutcome значение Found
34 Иначе
36   Записывает в CachedOutcome значение &CachedOutcomeDelegates.Emplace(InOperationClass->GetFName())
39 Объявляет — FMulticastDelegateProperty* P = nullptr;
40 Объявляет — const FString OutcomeNameStr = InOutcomeName.ToString();
41 Цикл — for (TFieldIterator<FMulticastDelegateProperty> PropertyIterator(InOperationClass); PropertyIterator; ++PropertyIterator)
43   Если (PropertyIterator->GetName().Contains(OutcomeNameStr))
45     Записывает в P значение *PropertyIterator
46     Вызывает CachedOutcome->Set<Index>(*PropertyIterator)
47     Возвращает P
51 Возвращает nullptr
```

<a id="sym-357220"></a>

## UE::WebAPI::Operation::GetPositiveOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 54 · function

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetPositiveOutcomeDelegate(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

AST · строки 54–59

```
56 Вызывает check(InOperationClass)
58 Возвращает GetOutcomeDelegate<0>(InOperationClass, PositiveOutcomeName)
```

<a id="sym-357221"></a>

## UE::WebAPI::Operation::GetNegativeOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 61 · function

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetNegativeOutcomeDelegate(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

AST · строки 61–66

```
63 Вызывает check(InOperationClass)
65 Возвращает GetOutcomeDelegate<1>(InOperationClass, NegativeOutcomeName)
```

<a id="sym-357222"></a>

## UE::WebAPI::Operation::GetOutcomeDelegateSignatureFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 68 · function

```
UFunction * UE::WebAPI::Operation::GetOutcomeDelegateSignatureFunction(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

AST · строки 68–71

```
70 Возвращает GetPositiveOutcomeDelegate(InOperationClass)->SignatureFunction
```

<a id="sym-357223"></a>

## UE::WebAPI::Graph::CollectExecDownstreamNodes

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 78 · function

```
void UE::WebAPI::Graph::CollectExecDownstreamNodes(const UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 78–99

```
80 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
82 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
84 Перебор — for (UEdGraphPin*& Pin : AllPins)
86   Если (Pin->Direction == EGPD_Output && Pin->PinType.PinCategory == K2Schema->PC_Exec)
88     Перебор — for (UEdGraphPin*& Link : Pin->LinkedTo)
90       Объявляет — UEdGraphNode* LinkedNode = Cast<UEdGraphNode>(Link->GetOwningNode());
91       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
93         Вызывает CollectedNodes.Add(LinkedNode)
94         Вызывает CollectExecDownstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-357224"></a>

## UE::WebAPI::Graph::CollectExecUpstreamNodes

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 101 · function

```
void UE::WebAPI::Graph::CollectExecUpstreamNodes(const UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 101–122

```
103 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
105 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
107 Перебор — for (UEdGraphPin*& Pin : AllPins)
109   Если (Pin->Direction == EGPD_Input && Pin->PinType.PinCategory == K2Schema->PC_Exec)
111     Перебор — for (UEdGraphPin*& Link : Pin->LinkedTo)
113       Объявляет — UEdGraphNode* LinkedNode = Cast<UEdGraphNode>(Link->GetOwningNode());
114       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
116         Вызывает CollectedNodes.Add(LinkedNode)
117         Вызывает CollectExecUpstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-357225"></a>

## UE::WebAPI::Graph::CollectPureDownstreamNodes

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 124 · function

```
void UE::WebAPI::Graph::CollectPureDownstreamNodes(const UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 124–148

```
126 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
128 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
130 Перебор — for (UEdGraphPin*& Pin : AllPins)
132   Если (Pin->Direction == EGPD_Output && Pin->PinType.PinCategory != K2Schema->PC_Exec)
134     Перебор — for (UEdGraphPin*& Link : Pin->LinkedTo)
136       Объявляет — UK2Node* LinkedNode = Cast<UK2Node>(Link->GetOwningNode());
137       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
139         Вызывает CollectedNodes.Add(LinkedNode)
140         Если (LinkedNode->IsNodePure())
142           Вызывает CollectPureDownstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-357226"></a>

## UE::WebAPI::Graph::CollectPureUpstreamNodes

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 150 · function

```
void UE::WebAPI::Graph::CollectPureUpstreamNodes(const UEdGraphNode * CurrentNode,TArray<UEdGraphNode * > & CollectedNodes)
```

AST · строки 150–174

```
152 Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
154 Объявляет — TArray<UEdGraphPin*> AllPins = CurrentNode->GetAllPins();
156 Перебор — for (UEdGraphPin*& Pin : AllPins)
158   Если (Pin->Direction == EGPD_Input && Pin->PinType.PinCategory != K2Schema->PC_Exec)
160     Перебор — for (UEdGraphPin*& Link : Pin->LinkedTo)
162       Объявляет — UK2Node* LinkedNode = Cast<UK2Node>(Link->GetOwningNode());
163       Если (LinkedNode && !CollectedNodes.Contains(LinkedNode))
165         Вызывает CollectedNodes.Add(LinkedNode)
166         Если (LinkedNode->IsNodePure())
168           Вызывает CollectPureUpstreamNodes( LinkedNode, CollectedNodes )
```

<a id="sym-357227"></a>

## UE::WebAPI::Graph::TransferPinConnections

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 176 · function

```
void UE::WebAPI::Graph::TransferPinConnections(const UEdGraphPin * InSrc,UEdGraphPin * InDst)
```

AST · строки 176–186

```
180 Объявляет — TArray<UEdGraphPin*> LinkedPins = InSrc->LinkedTo;
181 Перебор — for(UEdGraphPin* LinkedPin : LinkedPins)
184   Вызывает InDst->GetSchema()->TryCreateConnection(InDst, LinkedPin)
```

<a id="sym-357228"></a>

## UE::WebAPI::Graph::TransferPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 189 · function

```
void UE::WebAPI::Graph::TransferPins(const TArray<UEdGraphPin * > & InSrcPins,const TArray<UEdGraphPin * > & InDstPins)
```

AST · строки 189–269

```
193 Перебор — for(UEdGraphPin* SrcPin : InSrcPins)
195   Если (SrcPin->bHidden)
197     Переходит к следующей итерации — continue;
201   Объявляет — const bool bIsRootPin = !SrcPin->ParentPin && SrcPin->SubPins.IsEmpty();
202   Если (bIsRootPin)
204     Если (UEdGraphPin* const* MatchingDstPin = InDstPins.FindByPredicate( [SrcPinName = SrcPin->PinName](const UEdGraphPin* InPin) { return InPin->PinName == SrcPinName; }))
210       Вызывает UE::WebAPI::Graph::TransferPinConnections(SrcPin, *MatchingDstPin)
213   Иначе
215     Объявляет — TArray Hierarchy = { SrcPin->PinName };
218     Объявляет — const UEdGraphPin* RootPin = SrcPin->ParentPin;
219     Цикл с условием — while(RootPin != nullptr)
221       Вызывает Hierarchy.Add(RootPin->PinName)
222       Записывает в RootPin значение RootPin->ParentPin
225     Вызывает Algo::Reverse(Hierarchy)
228     Объявляет — TArray<UEdGraphPin*> DstPinsToSearch = InDstPins;
229     Цикл — for(int32 PinIdx = 0; PinIdx < Hierarchy.Num(); ++PinIdx)
231       Объявляет — FName PinName = Hierarchy[PinIdx];
233       Если (UEdGraphPin* const* MatchingDstPin = DstPinsToSearch.FindByPredicate( [SrcPinName = PinName](const UEdGraphPin* InPin) { return InPin->PinName == SrcPinName; }))
239         Объявляет — const bool bIsLastItem = PinIdx == Hierarchy.Num() - 1;
240         Если (bIsLastItem)
242           Вызывает TransferPinConnections(SrcPin, *MatchingDstPin)
243           Переходит к следующей итерации — continue;
246         Если ((*MatchingDstPin)->SubPins.IsEmpty())
248           Вызывает (*MatchingDstPin)->GetSchema()->SplitPin(*MatchingDstPin)
251           Если ((*MatchingDstPin)->SubPins.Num() > 0)
253             Перебор — for (UEdGraphPin* SubPin : (*MatchingDstPin)->SubPins)
255               Объявляет — FString SubPinName = SubPin->PinName.ToString();
256               Вызывает CleanupPinNameInline(SubPinName)
259               Записывает в SubPin->PinFriendlyName значение FText::FromString(SubPinName)
264         Записывает в DstPinsToSearch значение (*MatchingDstPin)->SubPins
```

<a id="sym-357229"></a>

## UE::WebAPI::Graph::TransferPins::__anon74de950b0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 206 · function

```
UE::WebAPI::Graph::TransferPins::__anon74de950b0102(const UEdGraphPin* InPin)
```

Лямбда AST · строки 206–208

```
205 Захват лямбды — [SrcPinName = SrcPin->PinName]
207 Возвращает InPin->PinName == SrcPinName
```

<a id="sym-357230"></a>

## UE::WebAPI::Graph::TransferPins::__anon74de950b0202

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 235 · function

```
UE::WebAPI::Graph::TransferPins::__anon74de950b0202(const UEdGraphPin* InPin)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [SrcPinName = PinName]
236 Возвращает InPin->PinName == SrcPinName
```

<a id="sym-357231"></a>

## UE::WebAPI::Graph::SplitPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 271 · function

```
bool UE::WebAPI::Graph::SplitPins(const TArray<UEdGraphPin * > & InPins)
```

AST · строки 271–286

```
274 Если (!ensureAlways(!InPins.IsEmpty() && Algo::AllOf(InPins, [](const UEdGraphPin* InPin) { return InPin; })))
276   Возвращает false
279 Объявляет — bool bAllGood = true;
280 Перебор — for(UEdGraphPin* Pin : InPins)
282   Обновляет bAllGood операцией &= с SplitPin(Pin)
285 Возвращает bAllGood
```

<a id="sym-357232"></a>

## UE::WebAPI::Graph::SplitPins::__anon74de950b0302

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 274 · function

```
UE::WebAPI::Graph::SplitPins::__anon74de950b0302(const UEdGraphPin* InPin)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — []
274 Возвращает InPin
```

<a id="sym-357233"></a>

## UE::WebAPI::Graph::SplitPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 288 · function

```
bool UE::WebAPI::Graph::SplitPin(UEdGraphPin * InPin)
```

AST · строки 288–331

```
290 Объявляет — bool bWasSplit = false;
291 Если (const UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
293   Объявляет — uint32 PropertyNum = 0;
296   Если (InPin->SubPins.Num() == 0 && InPin->GetOwningNode()->CanSplitPin(InPin))
298     Цикл — for (TFieldIterator<const FProperty> PropertyIt(PinStructType, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated); PropertyIt; ++PropertyIt)
300       Если (PropertyIt->HasAnyPropertyFlags(CPF_Transient))
302         Переходит к следующей итерации — continue;
305       Операция — PropertyNum++
308     Если (PropertyNum == 1)
311       Объявляет — const UEdGraphSchema_K2* K2Schema = GetDefault<UEdGraphSchema_K2>();
312       Вызывает K2Schema->SplitPin(InPin)
317   Если (InPin->SubPins.Num() > 0)
319     Записывает в bWasSplit значение true
320     Перебор — for (UEdGraphPin* SubPin : InPin->SubPins)
322       Объявляет — FString SubPinName = SubPin->PinName.ToString();
323       Вызывает CleanupPinNameInline(SubPinName)
325       Записывает в SubPin->PinFriendlyName значение FText::FromString(SubPinName)
330 Возвращает bWasSplit
```

<a id="sym-357234"></a>

## UE::WebAPI::Graph::FilterPinsByRelated

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 333 · function

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::FilterPinsByRelated(const UEdGraphPin * InExecutionPin,const TArray<UEdGraphPin * > & InPinsToFilter)
```

AST · строки 333–439

```
337 Объявляет — TMap<FName, UEdGraphPin*> NameToPin;
338 Вызывает Algo::Transform(InPinsToFilter, NameToPin, [](UEdGraphPin* InPin) { return TPair<FName, UEdGraphPin*>(InPin->PinName, InPin); })
344 Объявляет — TMap<FName, TArray<UEdGraphPin*>> LinkedPins;
345 Вызывает Algo::Transform(InPinsToFilter, LinkedPins, [](const UEdGraphPin* InPin) { return TPair<FName, TArray<UEdGraphPin*>>(InPin->PinName, InPin->LinkedTo); })
351 Объявляет — TMap<FName, TSet<UEdGraphNode*>> LinkedNodes;
352 Вызывает Algo::Transform(InPinsToFilter, LinkedNodes, [](const UEdGraphPin* InPin) { TSet<UEdGraphNode*> LinkedToNodes; for(const UEdGraphPin* LinkedTo : InPin->LinkedTo) { LinkedToNodes.Add(LinkedTo->GetOwningNode()); } return TPair<FName, TSet<UEdGraphNode*>>(InPin->PinName, LinkedToNodes); })
364 Объявляет — TFunction<void(const UEdGraphPin*, TArray<UEdGraphNode*>&)> AppendConnectedToExec;
365 Записывает в AppendConnectedToExec значение [&AppendConnectedToExec](const UEdGraphPin* InPin, TArray<UEdGraphNode*>& OutNodes) { for(const UEdGraphPin* LinkedPin : InPin->LinkedTo) { UEdGraphNode* LinkedNode = LinkedPin->GetOwningNode(); OutNodes.Add(LinkedNode); TArray<UEdGraphPin*> LinkedNodeExecPins = LinkedNode->GetAllPins().FilterByPredicate([](const UEdGraphPin* InLinkedNodePin) { return InLinkedNodePin->Direction == EGPD_Output && InLinkedNodePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec; }); for(const UEdGraphPin* LinkedNodeExecPin : LinkedNodeExecPins) { AppendConnectedToExec(LinkedNodeExecPin, OutNodes); } } }
385 Объявляет — TArray<UEdGraphNode*> NodesInExecutionChain;
386 Вызывает AppendConnectedToExec(InExecutionPin, NodesInExecutionChain)
388 Объявляет — TArray<UEdGraphNode*> RelatedNodes;
390 Объявляет — TArray<UEdGraphNode*> ImpureNodes = NodesInExecutionChain.FilterByPredicate([](UEdGraphNode* InNode){ const UK2Node* K2Node = Cast<UK2Node>(InNode); if (K2Node) { return !K2Node->IsNodePure(); } return false; });
399 Объявляет — TArray<UEdGraphNode*> PureNodes = NodesInExecutionChain.FilterByPredicate([](UEdGraphNode* InNode){ const UK2Node* K2Node = Cast<UK2Node>(InNode); if (K2Node) { return K2Node->IsNodePure(); } // Treat a node which can't cast to an UK2Node as a pure node (like a document node or a commment node) // Make sure all selected nodes are handled return true; });
410 Перебор — for (UEdGraphNode* ImpureNode : ImpureNodes)
412   Вызывает RelatedNodes.Add(ImpureNode)
413   Вызывает CollectExecDownstreamNodes(ImpureNode, RelatedNodes)
414   Вызывает CollectExecUpstreamNodes(ImpureNode, RelatedNodes)
415   Вызывает CollectPureDownstreamNodes(ImpureNode, RelatedNodes)
416   Вызывает CollectPureUpstreamNodes(ImpureNode, RelatedNodes)
419 Перебор — for (UEdGraphNode* PureNode : PureNodes)
421   Вызывает RelatedNodes.Add(PureNode)
422   Вызывает CollectPureDownstreamNodes(PureNode, RelatedNodes)
423   Вызывает CollectPureUpstreamNodes(PureNode, RelatedNodes)
426 Объявляет — TSet<UEdGraphNode*> RelatedNodesSet{RelatedNodes};
427 Объявляет — TArray<UEdGraphPin*> UsedPins;
429 Перебор — for(const TPair<FName, TSet<UEdGraphNode*>>& PinNodes : LinkedNodes)
432   Если (!PinNodes.Value.Intersect(RelatedNodesSet).IsEmpty())
434     Вызывает UsedPins.Add(NameToPin[PinNodes.Key])
438 Возвращает UsedPins
```

<a id="sym-357235"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0402

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 340 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0402(UEdGraphPin* InPin)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает TPair<FName, UEdGraphPin*>(InPin->PinName, InPin)
```

<a id="sym-357236"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0502

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 347 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0502(const UEdGraphPin* InPin)
```

Лямбда AST · строки 347–349

```
346 Захват лямбды — []
348 Возвращает TPair<FName, TArray<UEdGraphPin*>>(InPin->PinName, InPin->LinkedTo)
```

<a id="sym-357237"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0602

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 354 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0602(const UEdGraphPin* InPin)
```

Лямбда AST · строки 354–362

```
353 Захват лямбды — []
355 Объявляет — TSet<UEdGraphNode*> LinkedToNodes;
356 Перебор — for(const UEdGraphPin* LinkedTo : InPin->LinkedTo)
358   Вызывает LinkedToNodes.Add(LinkedTo->GetOwningNode())
361 Возвращает TPair<FName, TSet<UEdGraphNode*>>(InPin->PinName, LinkedToNodes)
```

<a id="sym-357238"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0702

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 366 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0702(const UEdGraphPin* InPin, TArray<UEdGraphNode*>& OutNodes)
```

Лямбда AST · строки 366–383

```
365 Захват лямбды — [&AppendConnectedToExec]
367 Перебор — for(const UEdGraphPin* LinkedPin : InPin->LinkedTo)
369   Объявляет — UEdGraphNode* LinkedNode = LinkedPin->GetOwningNode();
370   Вызывает OutNodes.Add(LinkedNode)
372   Объявляет — TArray<UEdGraphPin*> LinkedNodeExecPins = LinkedNode->GetAllPins().FilterByPredicate([](const UEdGraphPin* InLinkedNodePin) { return InLinkedNodePin->Direction == EGPD_Output && InLinkedNodePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec; });
378   Перебор — for(const UEdGraphPin* LinkedNodeExecPin : LinkedNodeExecPins)
380     Вызывает AppendConnectedToExec(LinkedNodeExecPin, OutNodes)
```

<a id="sym-357239"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0702::__anon74de950b0802

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 373 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0702::__anon74de950b0802(const UEdGraphPin* InLinkedNodePin)
```

Лямбда AST · строки 373–376

```
372 Захват лямбды — []
374 Возвращает InLinkedNodePin->Direction == EGPD_Output && InLinkedNodePin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec
```

<a id="sym-357240"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0902

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 390 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0902(UEdGraphNode* InNode)
```

Лямбда AST · строки 390–397

```
390 Захват лямбды — []
391 Объявляет — const UK2Node* K2Node = Cast<UK2Node>(InNode);
392 Если (K2Node)
394   Возвращает !K2Node->IsNodePure()
396 Возвращает false
```

<a id="sym-357241"></a>

## UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 399 · function

```
UE::WebAPI::Graph::FilterPinsByRelated::__anon74de950b0a02(UEdGraphNode* InNode)
```

Лямбда AST · строки 399–408

```
399 Захват лямбды — []
400 Объявляет — const UK2Node* K2Node = Cast<UK2Node>(InNode);
401 Если (K2Node)
403   Возвращает K2Node->IsNodePure()
407 Возвращает true
```

<a id="sym-357242"></a>

## UE::WebAPI::Graph::FindPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 441 · function

```
UEdGraphPin * UE::WebAPI::Graph::FindPin(const UEdGraphNode * InNode,const FName & InName,const EEdGraphPinDirection & InDirection,const FName & InCategory,bool bFindPartial)
```

AST · строки 441–456

```
448 Объявляет — FString NameStr = InName.ToString();
450 Возвращает InNode->FindPinByPredicate([&InName, &InDirection, &InCategory, bFindPartial, &NameStr](const UEdGraphPin* InPin) { return (bFindPartial ? InPin->PinName.ToString().Contains(NameStr) : InPin->PinName == InName) && (InDirection < EEdGraphPinDirection::EGPD_MAX ? InPin->Direction == InDirection : true) && (InCategory != NAME_All ? InPin->PinType.PinCategory == InCategory : true); })
```

<a id="sym-357243"></a>

## UE::WebAPI::Graph::FindPin::__anon74de950b0b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 451 · function

```
UE::WebAPI::Graph::FindPin::__anon74de950b0b02(const UEdGraphPin* InPin)
```

Лямбда AST · строки 451–455

```
450 Захват лямбды — [&InName, &InDirection, &InCategory, bFindPartial, &NameStr]
452 Возвращает (bFindPartial ? InPin->PinName.ToString().Contains(NameStr) : InPin->PinName == InName) && (InDirection < EEdGraphPinDirection::EGPD_MAX ? InPin->Direction == InDirection : true) && (InCategory != NAME_All ? InPin->PinType.PinCategory == InCategory : true)
```

<a id="sym-357244"></a>

## UE::WebAPI::Graph::FindPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 458 · function

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::FindPins(const UEdGraphNode * InNode,const FString & InName,const EEdGraphPinDirection & InPinDirection,bool bOnlySplitPins)
```

AST · строки 458–471

```
464 Возвращает InNode->Pins.FilterByPredicate([&InPinDirection, InName, bOnlySplitPins](const UEdGraphPin* InPin) { return InPin->Direction == InPinDirection && (bOnlySplitPins ? InPin->ParentPin || InPin->SubPins.IsEmpty() : InPin->SubPins.IsEmpty()) && InPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && InPin->GetName().Contains(InName); })
```

<a id="sym-357245"></a>

## UE::WebAPI::Graph::FindPins::__anon74de950b0c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 465 · function

```
UE::WebAPI::Graph::FindPins::__anon74de950b0c02(const UEdGraphPin* InPin)
```

Лямбда AST · строки 465–470

```
464 Захват лямбды — [&InPinDirection, InName, bOnlySplitPins]
466 Возвращает InPin->Direction == InPinDirection && (bOnlySplitPins ? InPin->ParentPin || InPin->SubPins.IsEmpty() : InPin->SubPins.IsEmpty()) && InPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && InPin->GetName().Contains(InName)
```

<a id="sym-357246"></a>

## UE::WebAPI::Graph::GetResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 473 · function

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::GetResponsePins(const UEdGraphNode * InNode)
```

AST · строки 473–478

```
475 Объявляет — TArray<UEdGraphPin*> ResponsePins = FindPins(InNode, TEXT("Response"), EGPD_Output);
476 Вызывает ensureMsgf(!ResponsePins.IsEmpty(), TEXT("The Operation must contain a delegate with a parameter containing \"Response\" in the name."))
477 Возвращает ResponsePins
```

<a id="sym-357247"></a>

## UE::WebAPI::Graph::GetErrorResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 480 · function

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::GetErrorResponsePins(const UEdGraphNode * InNode)
```

AST · строки 480–487

```
482 Объявляет — static FString NegativeOutcomeNameStr = UE::WebAPI::Operation::NegativeOutcomeName.ToString();
484 Объявляет — TArray<UEdGraphPin*> ErrorResponsePins = FindPins(InNode, NegativeOutcomeNameStr, EGPD_Output);
485 Вызывает ensureMsgf(!ErrorResponsePins.IsEmpty(), TEXT("The Operation must contain a delegate with a parameter containing \"%s\" in the name."), *NegativeOutcomeNameStr)
486 Возвращает ErrorResponsePins
```

<a id="sym-357248"></a>

## UE::WebAPI::Graph::CleanupPinNameInline

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.cpp, строка 489 · function

```
void UE::WebAPI::Graph::CleanupPinNameInline(FString & InPinName)
```

AST · строки 489–498

```
491 Объявляет — constexpr static TCHAR DelimiterChar = TCHAR('_');
493 Объявляет — int32 UnderscorePosition = -1;
494 Если (InPinName.FindLastChar(DelimiterChar, UnderscorePosition))
496   Записывает в InPinName значение InPinName.RightChop(UnderscorePosition + 1)
```

<a id="sym-357249"></a>

## UE::WebAPI::Operation::FCachedOutcome::Get

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 24 · function

```
const TWeakFieldPtr<const FMulticastDelegateProperty> & UE::WebAPI::Operation::FCachedOutcome::Get() const
```

Границы Ctags · строки 24–34

```
26 Если (Index == 0)
28   Возвращает PositiveOutcomeDelegate
30 Иначе
32   Возвращает NegativeOutcomeDelegate
```

<a id="sym-357250"></a>

## UE::WebAPI::Operation::FCachedOutcome::Set

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 37 · function

```
void UE::WebAPI::Operation::FCachedOutcome::Set(const FMulticastDelegateProperty * InDelegateProperty)
```

AST · строки 37–47

```
39 Если (Index == 0)
41   Записывает в PositiveOutcomeDelegate значение InDelegateProperty
43 Иначе
45   Записывает в NegativeOutcomeDelegate значение InDelegateProperty
```

<a id="sym-357251"></a>

## UE::WebAPI::Operation::GetPositiveOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 59 · prototype

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetPositiveOutcomeDelegate(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

[Разбор связанной реализации](symbols-0358.md#sym-357220)

<a id="sym-357252"></a>

## UE::WebAPI::Operation::GetPositiveOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 62 · function

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetPositiveOutcomeDelegate()
```

AST · строки 62–65

```
64 Возвращает GetPositiveOutcomeDelegate(OperationType::StaticClass())
```

<a id="sym-357253"></a>

## UE::WebAPI::Operation::GetNegativeOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 67 · prototype

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetNegativeOutcomeDelegate(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

[Разбор связанной реализации](symbols-0358.md#sym-357221)

<a id="sym-357254"></a>

## UE::WebAPI::Operation::GetNegativeOutcomeDelegate

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 70 · function

```
const FMulticastDelegateProperty * UE::WebAPI::Operation::GetNegativeOutcomeDelegate()
```

AST · строки 70–73

```
72 Возвращает GetNegativeOutcomeDelegate(OperationType::StaticClass())
```

<a id="sym-357255"></a>

## UE::WebAPI::Operation::GetOutcomeDelegateSignatureFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 75 · prototype

```
UFunction * UE::WebAPI::Operation::GetOutcomeDelegateSignatureFunction(const TSubclassOf<UWebAPIOperationObject> & InOperationClass)
```

[Разбор связанной реализации](symbols-0358.md#sym-357222)

<a id="sym-357256"></a>

## UE::WebAPI::Graph::TransferPinConnections

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 81 · prototype

```
void UE::WebAPI::Graph::TransferPinConnections(const UEdGraphPin * InSrc,UEdGraphPin * InDst)
```

[Разбор связанной реализации](symbols-0358.md#sym-357227)

Комментарий исходника

```
Connects all pins linked to src, to dst.
```

<a id="sym-357257"></a>

## UE::WebAPI::Graph::TransferPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 84 · prototype

```
void UE::WebAPI::Graph::TransferPins(const TArray<UEdGraphPin * > & InSrcPins,const TArray<UEdGraphPin * > & InDstPins)
```

[Разбор связанной реализации](symbols-0358.md#sym-357228)

Комментарий исходника

```
Connects all pins linked to all src pins, to matching (same named) dst pins.
```

<a id="sym-357258"></a>

## UE::WebAPI::Graph::SplitPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 87 · prototype

```
bool UE::WebAPI::Graph::SplitPins(const TArray<UEdGraphPin * > & InPins)
```

[Разбор связанной реализации](symbols-0358.md#sym-357231)

Комментарий исходника

```
Split multiple pins according to various criteria, like unwrapping single property structs, etc.
```

<a id="sym-357259"></a>

## UE::WebAPI::Graph::SplitPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 90 · prototype

```
bool UE::WebAPI::Graph::SplitPin(UEdGraphPin * InPin)
```

[Разбор связанной реализации](symbols-0358.md#sym-357233)

Комментарий исходника

```
Split single pin according to various criteria, like unwrapping single property structs, etc.
```

<a id="sym-357260"></a>

## UE::WebAPI::Graph::FilterPinsByRelated

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 93 · prototype

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::FilterPinsByRelated(const UEdGraphPin * InExecutionPin,const TArray<UEdGraphPin * > & InPinsToFilter)
```

[Разбор связанной реализации](symbols-0358.md#sym-357234)

Комментарий исходника

```
Filter the inputs pins by the input execution chain (like "Hide Unrelated").
```

<a id="sym-357261"></a>

## UE::WebAPI::Graph::FindPin

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 96 · prototype

```
UEdGraphPin * UE::WebAPI::Graph::FindPin(const UEdGraphNode * InNode,const FName & InName,const EEdGraphPinDirection & InDirection=EEdGraphPinDirection::EGPD_MAX,const FName & InCategory=NAME_All,bool bFindPartial=false)
```

[Разбор связанной реализации](symbols-0358.md#sym-357242)

Комментарий исходника

```
Find a single pin according to various criteria.
```

<a id="sym-357262"></a>

## UE::WebAPI::Graph::FindPins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 104 · prototype

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::FindPins(const UEdGraphNode * InNode,const FString & InName,const EEdGraphPinDirection & InPinDirection,bool bOnlySplitPins=true)
```

[Разбор связанной реализации](symbols-0358.md#sym-357244)

Комментарий исходника

```
Find multiple pins according to various criteria.
```

<a id="sym-357263"></a>

## UE::WebAPI::Graph::GetResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 111 · prototype

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::GetResponsePins(const UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0358.md#sym-357246)

Комментарий исходника

```
Get all (non-exec, non-error) output pins, will return empty if this uses Callbacks.
```

<a id="sym-357264"></a>

## UE::WebAPI::Graph::GetErrorResponsePins

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 114 · prototype

```
TArray<UEdGraphPin * > UE::WebAPI::Graph::GetErrorResponsePins(const UEdGraphNode * InNode)
```

[Разбор связанной реализации](symbols-0358.md#sym-357247)

Комментарий исходника

```
Get all error output pins, will return empty if this uses Callbacks.
```

<a id="sym-357265"></a>

## UE::WebAPI::Graph::CleanupPinNameInline

Plugins/Experimental/Web/WebAPI/Source/WebAPIBlueprintGraph/Private/WebAPIBlueprintGraphUtilities.h, строка 117 · prototype

```
void UE::WebAPI::Graph::CleanupPinNameInline(FString & InPinName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357248)

Комментарий исходника

```
Returns the last part of a string, split by underscores.
```

<a id="sym-357266"></a>

## FWebAPIDefinitionAssetEditorToolkit::FWebAPIDefinitionAssetEditorToolkit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 38 · function

```
FWebAPIDefinitionAssetEditorToolkit::FWebAPIDefinitionAssetEditorToolkit()
```

AST · строки 38–42

```
39 Инициализирует — : Definition(nullptr)
41 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
```

<a id="sym-357267"></a>

## FWebAPIDefinitionAssetEditorToolkit::~FWebAPIDefinitionAssetEditorToolkit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 44 · function

```
FWebAPIDefinitionAssetEditorToolkit::~FWebAPIDefinitionAssetEditorToolkit()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-357268"></a>

## FWebAPIDefinitionAssetEditorToolkit::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 49 · function

```
void FWebAPIDefinitionAssetEditorToolkit::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost,UWebAPIDefinition * InDefinition)
```

AST · строки 49–103

```
51 Вызывает check(InDefinition)
52 Записывает в Definition значение TStrongObjectPtr(InDefinition)
55 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout("Standalone_WebAPIDefinitionEditor_v1") ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->AddTab(DetailsTabID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->AddTab(CodeTabID, ETabState::ClosedTab) ->AddTab(LogTabID, ETabState::ClosedTab) ) );
74 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
75 Объявляет — constexpr bool bCreateDefaultToolbar = true;
77 Вызывает FAssetEditorToolkit::InitAssetEditor( InMode, InToolkitHost, FWebAPIEditorModule::AppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, InDefinition )
87 Объявляет — FWebAPIEditorModule& WebAPIEditorModule = FModuleManager::LoadModuleChecked<FWebAPIEditorModule>("WebAPIEditor");
88 Вызывает AddMenuExtender(WebAPIEditorModule.GetMenuExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects()))
90 Объявляет — const TSharedPtr<FExtender> ToolbarExtender = WebAPIEditorModule.GetToolBarExtensibilityManager()->GetAllExtenders(GetToolkitCommands(), GetEditingObjects());
91 Вызывает ExtendToolbar(ToolbarExtender)
92 Вызывает AddToolbarExtender(ToolbarExtender)
94 Вызывает RegenerateMenusAndToolbars()
96 Вызывает WebAPIEditorModule.OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
97 Вызывает StandaloneDefaultLayout->ProcessExtensions(*LayoutExtender)
100 Вызывает GEditor->RegisterForUndo(this)
102 Вызывает SetupCommands()
```

<a id="sym-357269"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetToolkitFName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 105 · function

```
FName FWebAPIDefinitionAssetEditorToolkit::GetToolkitFName() const
```

AST · строки 105–108

```
107 Возвращает FName(TEXT("WebAPI Definition"))
```

<a id="sym-357270"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 110 · function

```
FText FWebAPIDefinitionAssetEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "WebAPIDefinitionEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает LOCTEXT("AppLabel", "WebAPIDefinitionEditor")
```

<a id="sym-357271"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 115 · function

```
FString FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

AST · строки 115–118

```
117 Возвращает LOCTEXT("WorldCentricTabPrefix", "WebAPIDefinitionEditor ").ToString()
```

<a id="sym-357272"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 120 · function

```
FLinearColor FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

AST · строки 120–123

```
122 Возвращает FLinearColor::White
```

<a id="sym-357273"></a>

## FWebAPIDefinitionAssetEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 125 · function

```
void FWebAPIDefinitionAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 125–170

```
127 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
129 Если (!AssetEditorTabsCategory.IsValid())
132   Объявляет — const TArray<TSharedRef<FWorkspaceItem>>& LocalCategories = InTabManager->GetLocalWorkspaceMenuRoot()->GetChildItems();
133   Записывает в AssetEditorTabsCategory значение LocalCategories.Num() > 0 ? LocalCategories[0] : InTabManager->GetLocalWorkspaceMenuRoot()
137 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
138 Объявляет — FDetailsViewArgs DetailsViewArgs;
139 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
140 Записывает в DetailsViewArgs.bHideSelectionTip значение true
142 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
147 Вызывает InTabManager->RegisterTabSpawner(DetailsTabID, FOnSpawnTab::CreateSP(this, &FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Details)) .SetDisplayName(LOCTEXT("Details", "Details")) .SetGroup(AssetEditorTabsCategory.ToSharedRef()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Details"))
154 Записывает в LogView значение SNew(SWebAPIMessageLog, Definition->GetMessageLog().ToSharedRef())
156 Вызывает InTabManager->RegisterTabSpawner(LogTabID, FOnSpawnTab::CreateSP(this, &FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Log)) .SetDisplayName(LOCTEXT("Log", "Log")) .SetGroup(AssetEditorTabsCategory.ToSharedRef())
163 Записывает в CodeViewModel значение FWebAPICodeViewModel::Create(Definition.Get())
164 Записывает в CodeView значение SNew(SWebAPICodeView, CodeViewModel.ToSharedRef())
166 Вызывает InTabManager->RegisterTabSpawner(CodeTabID, FOnSpawnTab::CreateSP(this, &FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Code)) .SetDisplayName(LOCTEXT("Code", "Code")) .SetGroup(AssetEditorTabsCategory.ToSharedRef())
```

<a id="sym-357274"></a>

## FWebAPIDefinitionAssetEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 172 · function

```
void FWebAPIDefinitionAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 172–182

```
174 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
176 Вызывает InTabManager->UnregisterTabSpawner(DetailsTabID)
177 Вызывает DetailsView.Reset()
179 Вызывает InTabManager->UnregisterTabSpawner(LogTabID)
181 Вызывает InTabManager->UnregisterTabSpawner(CodeTabID)
```

<a id="sym-357275"></a>

## FWebAPIDefinitionAssetEditorToolkit::CreateEditorModeManager

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 184 · function

```
void FWebAPIDefinitionAssetEditorToolkit::CreateEditorModeManager()
```

AST · строки 184–187

```
186 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
```

<a id="sym-357276"></a>

## FWebAPIDefinitionAssetEditorToolkit::RegisterToolbar

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 189 · function

```
void FWebAPIDefinitionAssetEditorToolkit::RegisterToolbar()
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-357277"></a>

## FWebAPIDefinitionAssetEditorToolkit::SetupCommands

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 193 · function

```
void FWebAPIDefinitionAssetEditorToolkit::SetupCommands()
```

AST · строки 193–198

```
195 Вызывает GetToolkitCommands()->MapAction( FWebAPIEditorCommands::Get().Generate, FExecuteAction::CreateRaw(this, &FWebAPIDefinitionAssetEditorToolkit::Generate))
```

<a id="sym-357278"></a>

## FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 200 · function

```
void FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar(const TSharedPtr<FExtender> InExtender)
```

AST · строки 200–224

```
202 Операция — struct FToolbarHelper { static void PopulateToolbar(FToolBarBuilder& InToolbarBuilder, FWebAPIDefinitionAssetEditorToolkit* Toolkit) { InToolbarBuilder.BeginSection("Toolbar"); { InToolbarBuilder.AddToolBarButton( FWebAPIEditorCommands::Get().Generate, NAME_None, TAttribute<FText>(), TAttribute<FText>(Toolkit, &FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Blueprint.CompileStatus.Background")); } InToolbarBuilder.EndSection(); } }
219 Вызывает InExtender->AddToolBarExtension( "Asset", EExtensionHook::Before, GetToolkitCommands(), FToolBarExtensionDelegate::CreateStatic(&FToolbarHelper::PopulateToolbar, this))
```

<a id="sym-357279"></a>

## FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar::FToolbarHelper::PopulateToolbar

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 204 · function

```
void FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar::FToolbarHelper::PopulateToolbar(FToolBarBuilder & InToolbarBuilder,FWebAPIDefinitionAssetEditorToolkit * Toolkit)
```

AST · строки 204–216

```
206 Вызывает InToolbarBuilder.BeginSection("Toolbar")
208 Вызывает InToolbarBuilder.AddToolBarButton( FWebAPIEditorCommands::Get().Generate, NAME_None, TAttribute<FText>(), TAttribute<FText>(Toolkit, &FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Blueprint.CompileStatus.Background"))
215 Вызывает InToolbarBuilder.EndSection()
```

<a id="sym-357280"></a>

## FWebAPIDefinitionAssetEditorToolkit::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 226 · function

```
void FWebAPIDefinitionAssetEditorToolkit::Generate() const
```

AST · строки 226–268

```
229 Вызывает Definition->GetMessageLog()->ClearLog()
231 Объявляет — const TScriptInterface<IWebAPICodeGeneratorInterface>& CodeGenerator = Definition->GetGeneratorSettings().GetGeneratorClass();
232 Если (!CodeGenerator)
234   Вызывает Definition->GetWebAPISchema()->GetMessageLog()->LogWarning(LOCTEXT("NoCodeGeneratorsAvailable", "No code generators are available."), LogName)
235   Завершает вызов без значения
239 Объявляет — FDataValidationContext Context;
240 Если (Definition->GetWebAPISchema()->IsDataValid(Context) == EDataValidationResult::Invalid)
242   Вызывает Definition->GetWebAPISchema()->GetMessageLog()->LogWarning(LOCTEXT("SchemaInvalid", "There are one or more validation errors in the asset, cannot Generate code."), LogName)
243   Завершает вызов без значения
246 Вызывает CodeGenerator->IsAvailable().Next([CodeGenerator = CodeGenerator, Definition = Definition](bool bIsAvailable) { if(!bIsAvailable) { FString CodeGeneratorName = CodeGenerator.GetObject()->GetName(); CodeGeneratorName.RemoveFromStart(TEXT("Default__")); FFormatNamedArguments Args; Args.Add(TEXT("Name"), FText::FromString(CodeGeneratorName)); Definition->GetWebAPISchema()->GetMessageLog()->LogError(FText::Format(LOCTEXT("CodeGeneratorNotAvailable", "The selected code generator \"{Name}\" is not available. Aborting."), Args), LogName); return; } CodeGenerator->Generate(Definition.Get()) .Next([Definition = Definition.Get()](auto) { AsyncTask(ENamedThreads::GameThread, [Definition] { Definition->GetWebAPISchema()->GetMessageLog()->LogInfo(LOCTEXT("CodeGenerationComplete", "Code generation complete!"), LogName); }); }); })
```

<a id="sym-357281"></a>

## FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 247 · function

```
FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102(bool bIsAvailable)
```

Лямбда AST · строки 247–267

```
246 Захват лямбды — [CodeGenerator = CodeGenerator, Definition = Definition]
248 Если (!bIsAvailable)
250   Объявляет — FString CodeGeneratorName = CodeGenerator.GetObject()->GetName();
251   Вызывает CodeGeneratorName.RemoveFromStart(TEXT("Default__"))
253   Объявляет — FFormatNamedArguments Args;
254   Вызывает Args.Add(TEXT("Name"), FText::FromString(CodeGeneratorName))
255   Вызывает Definition->GetWebAPISchema()->GetMessageLog()->LogError(FText::Format(LOCTEXT("CodeGeneratorNotAvailable", "The selected code generator \"{Name}\" is not available. Aborting."), Args), LogName)
256   Завершает вызов без значения
259 Вызывает CodeGenerator->Generate(Definition.Get()) .Next([Definition = Definition.Get()](auto) { AsyncTask(ENamedThreads::GameThread, [Definition] { Definition->GetWebAPISchema()->GetMessageLog()->LogInfo(LOCTEXT("CodeGenerationComplete", "Code generation complete!"), LogName); }); })
```

<a id="sym-357282"></a>

## FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102::__anonbdf919000202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 261 · function

```
FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102::__anonbdf919000202(auto)
```

Лямбда AST · строки 261–266

```
260 Захват лямбды — [Definition = Definition.Get()]
262 Вызывает AsyncTask(ENamedThreads::GameThread, [Definition] { Definition->GetWebAPISchema()->GetMessageLog()->LogInfo(LOCTEXT("CodeGenerationComplete", "Code generation complete!"), LogName); })
```

<a id="sym-357283"></a>

## FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102::__anonbdf919000202::__anonbdf919000302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 263 · function

```
FWebAPIDefinitionAssetEditorToolkit::Generate::__anonbdf919000102::__anonbdf919000202::__anonbdf919000302
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [Definition]
264 Вызывает Definition->GetWebAPISchema()->GetMessageLog()->LogInfo(LOCTEXT("CodeGenerationComplete", "Code generation complete!"), LogName)
```

<a id="sym-357284"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusImage

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 270 · function

```
FSlateIcon FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusImage() const
```

AST · строки 270–273

```
272 Возвращает {}
```

<a id="sym-357285"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 275 · function

```
FText FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает FText::GetEmpty()
```

<a id="sym-357286"></a>

## FWebAPIDefinitionAssetEditorToolkit::SetEditingObject

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 280 · function

```
void FWebAPIDefinitionAssetEditorToolkit::SetEditingObject(UObject * InObject)
```

AST · строки 280–282

```
281 Пустое тело функции.
```

<a id="sym-357287"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Details

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 284 · function

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Details(const FSpawnTabArgs & Args) const
```

AST · строки 284–295

```
286 Вызывает check(Args.GetTabId() == DetailsTabID)
288 Вызывает DetailsView->SetObject(Definition.Get())
290 Возвращает SNew(SDockTab) .Label(LOCTEXT("DetailsTitle", "Details")) [ DetailsView.ToSharedRef() ]
```

<a id="sym-357288"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Log

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 297 · function

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Log(const FSpawnTabArgs & Args) const
```

AST · строки 297–306

```
299 Вызывает check(Args.GetTabId() == LogTabID)
301 Возвращает SNew(SDockTab) .Label(LOCTEXT("LogTitle", "Log")) [ LogView.ToSharedRef() ]
```

<a id="sym-357289"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Code

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.cpp, строка 308 · function

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Code(const FSpawnTabArgs & Args) const
```

AST · строки 308–317

```
310 Вызывает check(Args.GetTabId() == CodeTabID)
312 Возвращает SNew(SDockTab) .Label(LOCTEXT("CodeViewTitle", "Code")) [ CodeView.ToSharedRef() ]
```

<a id="sym-357290"></a>

## FWebAPIDefinitionAssetEditorToolkit::FWebAPIDefinitionAssetEditorToolkit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 17 · prototype

```
FWebAPIDefinitionAssetEditorToolkit::FWebAPIDefinitionAssetEditorToolkit()
```

[Разбор связанной реализации](symbols-0358.md#sym-357266)

<a id="sym-357291"></a>

## FWebAPIDefinitionAssetEditorToolkit::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 21 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::Initialize(const EToolkitMode::Type InMode,const TSharedPtr<IToolkitHost> & InToolkitHost,UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357268)

Комментарий исходника

```
Initializes the toolkit for the given WebAPI Definition.
```

<a id="sym-357292"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetToolkitFName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 24 · prototype

```
FName FWebAPIDefinitionAssetEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357269)

Комментарий исходника

```
~ Begin IToolkit Interface.
```

<a id="sym-357293"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetBaseToolkitName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 25 · prototype

```
FText FWebAPIDefinitionAssetEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357270)

<a id="sym-357294"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabPrefix

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 26 · prototype

```
FString FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357271)

<a id="sym-357295"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabColorScale

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 27 · prototype

```
FLinearColor FWebAPIDefinitionAssetEditorToolkit::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357272)

<a id="sym-357296"></a>

## FWebAPIDefinitionAssetEditorToolkit::RegisterTabSpawners

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 31 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0358.md#sym-357273)

Комментарий исходника

```
~ Begin IToolkit Interface.
```

<a id="sym-357297"></a>

## FWebAPIDefinitionAssetEditorToolkit::UnregisterTabSpawners

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 32 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0358.md#sym-357274)

<a id="sym-357298"></a>

## FWebAPIDefinitionAssetEditorToolkit::SetEditingObject

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 36 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::SetEditingObject(class UObject * InObject)
```

[Разбор связанной реализации](symbols-0358.md#sym-357286)

<a id="sym-357299"></a>

## FWebAPIDefinitionAssetEditorToolkit::RegisterToolbar

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 37 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0358.md#sym-357276)

<a id="sym-357300"></a>

## FWebAPIDefinitionAssetEditorToolkit::CreateEditorModeManager

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 40 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0358.md#sym-357275)

Комментарий исходника

```
~ Begin IToolkit Interface.
```

<a id="sym-357301"></a>

## FWebAPIDefinitionAssetEditorToolkit::SetupCommands

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 46 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::SetupCommands()
```

[Разбор связанной реализации](symbols-0358.md#sym-357277)

Комментарий исходника

```
Builds the toolbar widget.
```

<a id="sym-357302"></a>

## FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 47 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::ExtendToolbar(const TSharedPtr<FExtender> InExtender)
```

[Разбор связанной реализации](symbols-0358.md#sym-357278)

<a id="sym-357303"></a>

## FWebAPIDefinitionAssetEditorToolkit::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 50 · prototype

```
void FWebAPIDefinitionAssetEditorToolkit::Generate() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357280)

Комментарий исходника

```
Execute the Generate command.
```

<a id="sym-357304"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusImage

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 53 · prototype

```
FSlateIcon FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusImage() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357284)

Комментарий исходника

```
The icon representing the current status of the Generate command.
```

<a id="sym-357305"></a>

## FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 56 · prototype

```
FText FWebAPIDefinitionAssetEditorToolkit::GetGenerateStatusTooltip() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357285)

Комментарий исходника

```
The tooltip for the current status of the Generate command.
```

<a id="sym-357306"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Details

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 71 · prototype

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Details(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357287)

Комментарий исходника

```
Main details tab.
```

<a id="sym-357307"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Log

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 74 · prototype

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Log(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357288)

Комментарий исходника

```
MessageLog tab.
```

<a id="sym-357308"></a>

## FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Code

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetEditorToolkit.h, строка 77 · prototype

```
TSharedRef<SDockTab> FWebAPIDefinitionAssetEditorToolkit::SpawnTab_Code(const FSpawnTabArgs & Args) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357289)

Комментарий исходника

```
Code view tab.
```

<a id="sym-357309"></a>

## FWebAPIDefinitionAssetTypeActions::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.cpp, строка 11 · function

```
FText FWebAPIDefinitionAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "TypeActionsName", "WebAPIDefinition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("TypeActionsName", "WebAPIDefinition")
```

<a id="sym-357310"></a>

## FWebAPIDefinitionAssetTypeActions::GetTypeColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.cpp, строка 16 · function

```
FColor FWebAPIDefinitionAssetTypeActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 38, 77, 228. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FColor(38, 77, 228)
```

<a id="sym-357311"></a>

## FWebAPIDefinitionAssetTypeActions::GetSupportedClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.cpp, строка 21 · function

```
UClass * FWebAPIDefinitionAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UWebAPIDefinition::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UWebAPIDefinition::StaticClass()
```

<a id="sym-357312"></a>

## FWebAPIDefinitionAssetTypeActions::GetCategories

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.cpp, строка 26 · function

```
uint32 FWebAPIDefinitionAssetTypeActions::GetCategories()
```

AST · строки 26–29

```
28 Возвращает IWebAPIEditorModuleInterface::Get().GetAssetCategory()
```

<a id="sym-357313"></a>

## FWebAPIDefinitionAssetTypeActions::OpenAssetEditor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.cpp, строка 31 · function

```
void FWebAPIDefinitionAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> InEditWithinLevelEditor)
```

AST · строки 31–43

```
33 Объявляет — const EToolkitMode::Type Mode = InEditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
35 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
37   Если (UWebAPIDefinition* Definition = Cast<UWebAPIDefinition>(*ObjIt))
39     Объявляет — const TSharedPtr<FWebAPIDefinitionAssetEditorToolkit> NewEditor = MakeShared<FWebAPIDefinitionAssetEditorToolkit>();
40     Вызывает NewEditor->Initialize(Mode, InEditWithinLevelEditor, Definition)
```

<a id="sym-357314"></a>

## FWebAPIDefinitionAssetTypeActions::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.h, строка 12 · prototype

```
FText FWebAPIDefinitionAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357309)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-357315"></a>

## FWebAPIDefinitionAssetTypeActions::GetTypeColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.h, строка 13 · prototype

```
FColor FWebAPIDefinitionAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357310)

<a id="sym-357316"></a>

## FWebAPIDefinitionAssetTypeActions::GetSupportedClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.h, строка 14 · prototype

```
UClass * FWebAPIDefinitionAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357311)

<a id="sym-357317"></a>

## FWebAPIDefinitionAssetTypeActions::GetCategories

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.h, строка 15 · prototype

```
uint32 FWebAPIDefinitionAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0358.md#sym-357312)

<a id="sym-357318"></a>

## FWebAPIDefinitionAssetTypeActions::OpenAssetEditor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Assets/WebAPIDefinitionAssetTypeActions.h, строка 16 · prototype

```
void FWebAPIDefinitionAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> InEditWithinLevelEditor)
```

[Разбор связанной реализации](symbols-0358.md#sym-357313)

<a id="sym-357319"></a>

## FWebAPICodeGenBase::FWebAPICodeGenBase

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenBase.cpp, строка 6 · function

```
FWebAPICodeGenBase::FWebAPICodeGenBase()
```

AST · строки 6–10

```
8 Вызывает Specifiers.Add(TEXT("BlueprintType"), TEXT(""))
9 Вызывает Metadata.Add(TEXT("DisplayName"), GetName(true))
```

<a id="sym-357320"></a>

## FWebAPICodeGenBase::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenBase.cpp, строка 12 · function

```
void FWebAPICodeGenBase::SetModule(const FString & InModule)
```

Выполняет присваивание Module из InModule. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в Module значение InModule
```

<a id="sym-357321"></a>

## FWebAPICodeGenBase::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenBase.cpp, строка 18 · function

```
void FWebAPICodeGenBase::GetIncludePaths(TSet<FString> & OutIncludePaths) const
```

AST · строки 18–23

```
20 Объявляет — TArray<FString> IncludePathsArray;
21 Вызывает GetIncludePaths(IncludePathsArray)
22 Вызывает OutIncludePaths.Append(IncludePathsArray)
```

<a id="sym-357322"></a>

## FWebAPICodeGenBase::GetTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenBase.cpp, строка 25 · function

```
const FName & FWebAPICodeGenBase::GetTypeName()
```

Границы Ctags · строки 25–29

```
27 Объявляет — static const FName None = NAME_None;
28 Возвращает None
```

<a id="sym-357323"></a>

## FWebAPICodeGenClass::FWebAPICodeGenClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenClass.cpp, строка 9 · function

```
FWebAPICodeGenClass::FWebAPICodeGenClass(const FWebAPICodeGenStruct & InStruct)
```

AST · строки 9–12

```
10 Инициализирует — : Super::FWebAPICodeGenStruct(InStruct)
11 Пустое тело функции.
```

<a id="sym-357324"></a>

## FWebAPICodeGenClass::FindOrAddFunction

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenClass.cpp, строка 14 · function

```
const TSharedPtr<FWebAPICodeGenFunction> & FWebAPICodeGenClass::FindOrAddFunction(const FWebAPINameVariant & InName)
```

Границы Ctags · строки 14–29

```
16 Объявляет — const TSharedPtr<FWebAPICodeGenFunction>* FoundFunction = Functions.FindByPredicate([&InName](const TSharedPtr<FWebAPICodeGenFunction>& InFunction) { return InFunction->Name == InName; });
21 Если (!FoundFunction)
23   Объявляет — const TSharedPtr<FWebAPICodeGenFunction>& Function = Functions.Emplace_GetRef(MakeShared<FWebAPICodeGenFunction>());
24   Записывает в Function->Name значение InName
25   Возвращает Function
28 Возвращает *FoundFunction
```

<a id="sym-357325"></a>

## FWebAPICodeGenClass::FindOrAddFunction::__anonc7c52a860102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenClass.cpp, строка 17 · function

```
FWebAPICodeGenClass::FindOrAddFunction::__anonc7c52a860102(const TSharedPtr<FWebAPICodeGenFunction>& InFunction)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [&InName]
18 Возвращает InFunction->Name == InName
```

<a id="sym-357326"></a>

## FWebAPICodeGenEnumValue::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenEnum.cpp, строка 11 · function

```
void FWebAPICodeGenEnumValue::FromWebAPI(const UWebAPIEnumValue * InSrcEnumValue)
```

AST · строки 11–19

```
13 Вызывает check(InSrcEnumValue)
15 Записывает в Name значение InSrcEnumValue->Name.ToMemberName(TEXT("EV"))
16 Записывает в DisplayName значение InSrcEnumValue->Name.GetDisplayName()
17 Записывает в JsonName значение InSrcEnumValue->Name.GetJsonName()
18 Записывает в Description значение InSrcEnumValue->Description
```

<a id="sym-357327"></a>

## FWebAPICodeGenEnum::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenEnum.cpp, строка 21 · function

```
void FWebAPICodeGenEnum::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 21–25

```
23 Вызывает Super::GetModuleDependencies(OutModules)
24 Вызывает OutModules.Append(Name.TypeInfo->Modules)
```

<a id="sym-357328"></a>

## FWebAPICodeGenEnum::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenEnum.cpp, строка 27 · function

```
void FWebAPICodeGenEnum::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

Передаёт управление Super::GetIncludePaths с аргументами OutIncludePaths. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Super::GetIncludePaths(OutIncludePaths)
```

<a id="sym-357329"></a>

## FWebAPICodeGenEnum::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenEnum.cpp, строка 32 · function

```
FString FWebAPICodeGenEnum::GetName(bool bJustName)
```

AST · строки 32–35

```
34 Возвращает Name.ToString(true) + (Name.HasTypeInfo() ? Name.TypeInfo->Suffix : TEXT(""))
```

<a id="sym-357330"></a>

## FWebAPICodeGenEnum::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenEnum.cpp, строка 37 · function

```
void FWebAPICodeGenEnum::FromWebAPI(const UWebAPIEnum * InSrcEnum)
```

AST · строки 37–80

```
39 Вызывает check(InSrcEnum)
41 Записывает в Name значение InSrcEnum->Name
42 Записывает в Description значение InSrcEnum->Description
44 Вызывает Metadata.FindOrAdd(TEXT("DisplayName"), Name.GetDisplayName())
45 Если (Name.HasTypeInfo() && !Name.TypeInfo->Namespace.IsEmpty())
47   Записывает в Namespace значение Name.TypeInfo->Namespace
48   Записывает в Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
51 Записывает в DefaultValue значение InSrcEnum->GetDefaultValue(true)
53 Если (InSrcEnum->bIsRequired)
55   Вызывает Metadata.FindOrAdd(TEXT("DefaultValue"), DefaultValue)
58 Перебор — for(const TObjectPtr<UWebAPIEnumValue>& SrcEnumValue : InSrcEnum->Values)
60   Объявляет — FWebAPICodeGenEnumValue DstEnumValue;
61   Вызывает DstEnumValue.FromWebAPI(SrcEnumValue)
62   Вызывает Values.Emplace(MoveTemp(DstEnumValue))
66 Объявляет — UWebAPIDefinition* OwningDefinition = InSrcEnum->GetTypedOuter<UWebAPIDefinition>();
67 Вызывает check(OwningDefinition)
69 Объявляет — const FString UnsetEnumValueName = OwningDefinition->GetProviderSettings().GetUnsetEnumValueName();
71 Объявляет — FWebAPICodeGenEnumValue DstEnumValue;
72 Записывает в DstEnumValue.Name значение UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TEXT("EV")) + TEXT("_") + UnsetEnumValueName
73 Записывает в DstEnumValue.DisplayName значение TEXT("(") + UnsetEnumValueName + TEXT(")")
74 Записывает в DstEnumValue.JsonName значение TEXT("none")
75 Записывает в DstEnumValue.Description значение TEXT("Represents an unset value for an optional enum.")
76 Записывает в DstEnumValue.IntegralValue значение 255
78 Вызывает Values.Emplace(MoveTemp(DstEnumValue))
```

<a id="sym-357331"></a>

## FWebAPICodeGenFile::AddItem

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenFile.cpp, строка 8 · function

```
void FWebAPICodeGenFile::AddItem(const TSharedPtr<FWebAPICodeGenBase> & InItem)
```

AST · строки 8–13

```
10 Вызывает InItem->GetModuleDependencies(Modules)
11 Вызывает InItem->GetIncludePaths(IncludePaths)
12 Вызывает SubItems.Add(InItem)
```

<a id="sym-357332"></a>

## FWebAPICodeGenFile::GetFullPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenFile.cpp, строка 15 · function

```
FString FWebAPICodeGenFile::GetFullPath()
```

AST · строки 15–18

```
17 Возвращает FPaths::Combine(BaseFilePath, RelativeFilePath, FileName + TEXT(".") + FileType)
```

<a id="sym-357333"></a>

## FWebAPICodeGenFile::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenFile.cpp, строка 20 · function

```
void FWebAPICodeGenFile::SetModule(const FString & InModule)
```

AST · строки 20–28

```
22 Вызывает Super::SetModule(InModule)
24 Перебор — for(const TSharedPtr<FWebAPICodeGenBase>& SubItem : SubItems)
26   Вызывает SubItem->SetModule(InModule)
```

<a id="sym-357334"></a>

## FWebAPICodeGenFile::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenFile.cpp, строка 30 · function

```
void FWebAPICodeGenFile::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 30–40

```
32 Вызывает Super::GetIncludePaths(OutIncludePaths)
34 Перебор — for(const TSharedPtr<FWebAPICodeGenBase>& SubItem : SubItems)
36   Вызывает SubItem->GetIncludePaths(OutIncludePaths)
39 Вызывает OutIncludePaths.Sort()
```

<a id="sym-357335"></a>

## FWebAPICodeGenFile::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenFile.cpp, строка 42 · function

```
void FWebAPICodeGenFile::GetIncludePaths(TSet<FString> & OutIncludePaths) const
```

Передаёт управление Super::GetIncludePaths с аргументами OutIncludePaths. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Super::GetIncludePaths(OutIncludePaths)
```

<a id="sym-357336"></a>

## FWebAPICodeGenOperationParameter::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 13 · function

```
void FWebAPICodeGenOperationParameter::FromWebAPI(const UWebAPIOperationParameter * InSrcOperationParameter)
```

AST · строки 13–26

```
15 Вызывает Super::FromWebAPI(InSrcOperationParameter)
17 Вызывает check(InSrcOperationParameter)
19 Записывает в Name значение InSrcOperationParameter->Name
20 Записывает в Description значение InSrcOperationParameter->Description
21 Записывает в Storage значение InSrcOperationParameter->Storage
22 Записывает в MediaType значение InSrcOperationParameter->MediaType
24 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение Name.GetDisplayName()
25 Записывает в Metadata.FindOrAdd(TEXT("JsonName")) значение Name.GetJsonName()
```

<a id="sym-357337"></a>

## FWebAPICodeGenOperationRequest::FindOrAddParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 28 · function

```
const TSharedPtr<FWebAPICodeGenOperationParameter> & FWebAPICodeGenOperationRequest::FindOrAddParameter(const FString & InName)
```

Границы Ctags · строки 28–48

```
30 Объявляет — TSharedPtr<FWebAPICodeGenOperationParameter>* FoundParameter = Parameters.FindByPredicate([&InName](const TSharedPtr<FWebAPICodeGenOperationParameter>& InParameter) { return InParameter->Name.NameInfo.ToMemberName().Equals(InName, ESearchCase::IgnoreCase); });
35 Если (!FoundParameter)
37   Объявляет — const TSharedPtr<FWebAPICodeGenOperationParameter>& Parameter = Parameters.Emplace_GetRef(MakeShared<FWebAPICodeGenOperationParameter>());
38   Записывает в Parameter->Name значение InName
39   Записывает в Parameter->Name.NameInfo.Name значение InName
42   Вызывает Properties.Add(Parameter)
44   Возвращает Parameter
47 Возвращает *FoundParameter
```

<a id="sym-357338"></a>

## FWebAPICodeGenOperationRequest::FindOrAddParameter::__anone62c6cc10102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 31 · function

```
FWebAPICodeGenOperationRequest::FindOrAddParameter::__anone62c6cc10102(const TSharedPtr<FWebAPICodeGenOperationParameter>& InParameter)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&InName]
32 Возвращает InParameter->Name.NameInfo.ToMemberName().Equals(InName, ESearchCase::IgnoreCase)
```

<a id="sym-357339"></a>

## FWebAPICodeGenOperationRequest::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 50 · function

```
void FWebAPICodeGenOperationRequest::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 50–58

```
52 Вызывает Super::GetModuleDependencies(OutModules)
54 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationParameter>& Parameter : Parameters)
56   Вызывает Parameter->GetModuleDependencies(OutModules)
```

<a id="sym-357340"></a>

## FWebAPICodeGenOperationRequest::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 60 · function

```
void FWebAPICodeGenOperationRequest::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 60–68

```
62 Вызывает Super::GetIncludePaths(OutIncludePaths)
64 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationParameter>& Parameter : Parameters)
66   Вызывает Parameter->GetIncludePaths(OutIncludePaths)
```

<a id="sym-357341"></a>

## FWebAPICodeGenOperationRequest::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 70 · function

```
void FWebAPICodeGenOperationRequest::SetModule(const FString & InModule)
```

AST · строки 70–78

```
72 Вызывает Super::SetModule(InModule)
74 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationParameter>& Parameter : Parameters)
76   Вызывает Parameter->SetModule(InModule)
```

<a id="sym-357342"></a>

## FWebAPICodeGenOperationRequest::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 80 · function

```
void FWebAPICodeGenOperationRequest::FromWebAPI(const UWebAPIOperationRequest * InSrcOperationRequest)
```

AST · строки 80–100

```
82 Вызывает Super::FromWebAPI(InSrcOperationRequest)
83 Вызывает Metadata.Remove(TEXT("JsonName"))
85 Вызывает check(InSrcOperationRequest)
87 Записывает в Name значение InSrcOperationRequest->Name
88 Записывает в Description значение InSrcOperationRequest->Description
90 Перебор — for(const TObjectPtr<UWebAPIOperationParameter>& SrcParameter : InSrcOperationRequest->Parameters)
92   Объявляет — const TSharedPtr<FWebAPICodeGenOperationParameter>& DstParameter = FindOrAddParameter(SrcParameter->Name.NameInfo.ToMemberName());
93   Вызывает DstParameter->FromWebAPI(SrcParameter)
95   Если (!Namespace.IsEmpty())
97     Записывает в DstParameter->Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
```

<a id="sym-357343"></a>

## FWebAPICodeGenOperationResponse::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 102 · function

```
void FWebAPICodeGenOperationResponse::GetModuleDependencies(TSet<FString> & OutModules) const
```

Передаёт управление Super::GetModuleDependencies с аргументами OutModules. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает Super::GetModuleDependencies(OutModules)
```

<a id="sym-357344"></a>

## FWebAPICodeGenOperationResponse::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 107 · function

```
void FWebAPICodeGenOperationResponse::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

Передаёт управление Super::GetIncludePaths с аргументами OutIncludePaths. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает Super::GetIncludePaths(OutIncludePaths)
```

<a id="sym-357345"></a>

## FWebAPICodeGenOperationResponse::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 112 · function

```
void FWebAPICodeGenOperationResponse::SetModule(const FString & InModule)
```

Передаёт управление Super::SetModule с аргументами InModule. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Super::SetModule(InModule)
```

<a id="sym-357346"></a>

## FWebAPICodeGenOperationResponse::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 117 · function

```
void FWebAPICodeGenOperationResponse::FromWebAPI(const UWebAPIOperationResponse * InSrcOperationResponse)
```

AST · строки 117–139

```
119 Вызывает Super::FromWebAPI(InSrcOperationResponse)
120 Вызывает Metadata.Remove(TEXT("JsonName"))
122 Вызывает check(InSrcOperationResponse)
124 Записывает в Name значение InSrcOperationResponse->Name
125 Записывает в ResponseCode значение InSrcOperationResponse->Code
126 Записывает в Description значение InSrcOperationResponse->Description
127 Записывает в Message значение Description
128 Записывает в Base значение IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->WebAPIMessageResponse
130 Объявляет — FString ResponseCodeStr = InSrcOperationResponse->Code > 0 ? FString::FormatAsNumber(InSrcOperationResponse->Code) : TEXT("Default");
132 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение FString::Printf(TEXT("Response (%s)"), *ResponseCodeStr)
133 Записывает в Metadata.FindOrAdd(TEXT("ResponseCode")) значение ResponseCodeStr
135 Если (!Namespace.IsEmpty())
137   Записывает в Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
```

<a id="sym-357347"></a>

## FWebAPICodeGenOperation::FindOrAddResponse

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 141 · function

```
const TSharedPtr<FWebAPICodeGenOperationResponse> & FWebAPICodeGenOperation::FindOrAddResponse(const uint32 & InResponseCode)
```

Границы Ctags · строки 141–156

```
143 Объявляет — const TSharedPtr<FWebAPICodeGenOperationResponse>* FoundResponse = Responses.FindByPredicate([&InResponseCode](const TSharedPtr<FWebAPICodeGenOperationResponse>& InResponse) { return InResponse->ResponseCode == InResponseCode; });
148 Если (!FoundResponse)
150   Объявляет — const TSharedPtr<FWebAPICodeGenOperationResponse>& Response = Responses.Emplace_GetRef(MakeShared<FWebAPICodeGenOperationResponse>());
151   Записывает в Response->ResponseCode значение InResponseCode
152   Возвращает Response
155 Возвращает *FoundResponse
```

<a id="sym-357348"></a>

## FWebAPICodeGenOperation::FindOrAddResponse::__anone62c6cc10202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 144 · function

```
FWebAPICodeGenOperation::FindOrAddResponse::__anone62c6cc10202(const TSharedPtr<FWebAPICodeGenOperationResponse>& InResponse)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&InResponseCode]
145 Возвращает InResponse->ResponseCode == InResponseCode
```

<a id="sym-357349"></a>

## FWebAPICodeGenOperation::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 158 · function

```
void FWebAPICodeGenOperation::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 158–171

```
160 Вызывает Super::GetModuleDependencies(OutModules)
162 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationRequest>& Request : Requests)
164   Вызывает Request->GetModuleDependencies(OutModules)
167 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationResponse>& Response : Responses)
169   Вызывает Response->GetModuleDependencies(OutModules)
```

<a id="sym-357350"></a>

## FWebAPICodeGenOperation::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 173 · function

```
void FWebAPICodeGenOperation::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 173–188

```
175 Вызывает Super::GetIncludePaths(OutIncludePaths)
177 Вызывает OutIncludePaths.Add(TEXT("Engine/Engine.h"))
179 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationRequest>& Request : Requests)
181   Вызывает Request->GetIncludePaths(OutIncludePaths)
184 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationResponse>& Response : Responses)
186   Вызывает Response->GetIncludePaths(OutIncludePaths)
```

<a id="sym-357351"></a>

## FWebAPICodeGenOperation::SetModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 190 · function

```
void FWebAPICodeGenOperation::SetModule(const FString & InModule)
```

AST · строки 190–203

```
192 Вызывает Super::SetModule(InModule)
194 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationRequest>& Request : Requests)
196   Вызывает Request->SetModule(InModule)
199 Перебор — for(const TSharedPtr<FWebAPICodeGenOperationResponse>& Response : Responses)
201   Вызывает Response->SetModule(InModule)
```

<a id="sym-357352"></a>

## FWebAPICodeGenOperation::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 205 · function

```
FString FWebAPICodeGenOperation::GetName(bool bJustName)
```

AST · строки 205–208

```
207 Возвращает Name.ToString(true) + (Name.HasTypeInfo() ? Name.TypeInfo->Suffix : TEXT(""))
```

<a id="sym-357353"></a>

## FWebAPICodeGenOperation::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenOperation.cpp, строка 210 · function

```
void FWebAPICodeGenOperation::FromWebAPI(const UWebAPIOperation * InSrcOperation)
```

AST · строки 210–242

```
212 Вызывает check(InSrcOperation)
214 Записывает в Name значение InSrcOperation->Name
215 Записывает в Description значение InSrcOperation->Description
216 Если (Name.HasTypeInfo() && !Name.TypeInfo->Namespace.IsEmpty())
218   Записывает в Namespace значение Name.TypeInfo->Namespace
221 Записывает в Verb значение InSrcOperation->Verb
222 Записывает в Path значение InSrcOperation->Path
224 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение Name.GetDisplayName()
225 Записывает в Metadata.FindOrAdd(TEXT("Service")) значение InSrcOperation->Service->Name.GetDisplayName()
227 Объявляет — const TSharedPtr<FWebAPICodeGenOperationRequest>& Request = Requests.Emplace_GetRef(MakeShared<FWebAPICodeGenOperationRequest>());
228 Вызывает Request->FromWebAPI(InSrcOperation->Request)
230 Если (!Namespace.IsEmpty())
232   Записывает в Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
235 Перебор — for(const TObjectPtr<UWebAPIOperationResponse>& SrcResponse : InSrcOperation->Responses)
237   Объявляет — const TSharedPtr<FWebAPICodeGenOperationResponse>& DstResponse = FindOrAddResponse(SrcResponse->Code);
238   Вызывает DstResponse->FromWebAPI(SrcResponse)
240   Записывает в DstResponse->Metadata.FindOrAdd(TEXT("Service")) значение InSrcOperation->Service->Name.GetDisplayName()
```

<a id="sym-357354"></a>

## FWebAPICodeGenProperty::FWebAPICodeGenProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenProperty.cpp, строка 9 · function

```
FWebAPICodeGenProperty::FWebAPICodeGenProperty()
```

AST · строки 9–14

```
11 Вызывает Specifiers.Remove(TEXT("BlueprintType"))
12 Вызывает Specifiers.Add(TEXT("EditAnywhere"))
13 Вызывает Specifiers.Add(TEXT("BlueprintReadWrite"))
```

<a id="sym-357355"></a>

## FWebAPICodeGenProperty::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenProperty.cpp, строка 16 · function

```
void FWebAPICodeGenProperty::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 16–23

```
18 Вызывает Super::GetModuleDependencies(OutModules)
19 Если (Type.HasTypeInfo())
21   Вызывает OutModules.Append(Type.TypeInfo->Modules)
```

<a id="sym-357356"></a>

## FWebAPICodeGenProperty::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenProperty.cpp, строка 25 · function

```
void FWebAPICodeGenProperty::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 25–32

```
27 Вызывает Super::GetIncludePaths(OutIncludePaths)
28 Если (Type.HasTypeInfo())
30   Вызывает OutIncludePaths.Append(Type.TypeInfo->IncludePaths.Array())
```

<a id="sym-357357"></a>

## FWebAPICodeGenProperty::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenProperty.cpp, строка 34 · function

```
void FWebAPICodeGenProperty::FromWebAPI(const UWebAPIProperty * InSrcProperty)
```

AST · строки 34–72

```
36 Вызывает check(InSrcProperty)
38 Записывает в Name значение InSrcProperty->Name.ToMemberName()
39 Записывает в Description значение InSrcProperty->Description
40 Записывает в Type значение InSrcProperty->Type
41 Записывает в DefaultValue значение InSrcProperty->GetDefaultValue(true)
42 Записывает в bIsArray значение InSrcProperty->bIsArray
43 Записывает в bIsMixin значение InSrcProperty->bIsMixin
45 Если (bIsMixin)
47   Вызывает Metadata.Add(TEXT("Mixin"))
50 Если (InSrcProperty->bIsReadOnly)
52   Вызывает Specifiers.Remove(TEXT("EditAnywhere"))
53   Вызывает Specifiers.Remove(TEXT("BlueprintReadWrite"))
55   Вызывает Specifiers.Add(TEXT("VisibleAnywhere"))
56   Вызывает Specifiers.Add(TEXT("BlueprintReadOnly"))
59 Если (InSrcProperty->bIsRequired)
61   Записывает в bIsRequired значение true
62   Вызывает Metadata.FindOrAdd(TEXT("DefaultValue"),InSrcProperty->GetDefaultValue(true).ReplaceQuotesWithEscapedQuotes())
65 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение Name.GetDisplayName()
66 Записывает в Metadata.FindOrAdd(TEXT("JsonName")) значение Name.GetJsonName()
68 Если (!InSrcProperty->bIsRequired)
70   Вызывает Metadata.FindOrAdd(TEXT("Optional"))
```

<a id="sym-357358"></a>

## FWebAPICodeGenSettings::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenSettings.cpp, строка 12 · function

```
void FWebAPICodeGenSettings::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 12–23

```
14 Вызывает Super::GetModuleDependencies(OutModules)
16 Вызывает OutModules.Add(TEXT("DeveloperSettings"))
18 Объявляет — TArray<FString> BaseClassModuleDependencies;
19 Если (ParentType.IsValid() && UE::WebAPI::FWebAPIEditorUtilities::Get()->GetModulesForClass(TSubclassOf<UObject>(ParentType.Get()), BaseClassModuleDependencies))
21   Вызывает OutModules.Append(BaseClassModuleDependencies)
```

<a id="sym-357359"></a>

## FWebAPICodeGenSettings::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenSettings.cpp, строка 25 · function

```
void FWebAPICodeGenSettings::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 25–36

```
27 Вызывает Super::GetIncludePaths(OutIncludePaths)
29 Вызывает OutIncludePaths.Add(TEXT("Engine/DeveloperSettings.h"))
31 Объявляет — TArray<FString> BaseClassHeaders;
32 Если (ParentType.IsValid() && UE::WebAPI::FWebAPIEditorUtilities::Get()->GetHeadersForClass(TSubclassOf<UObject>(ParentType.Get()), BaseClassHeaders))
34   Вызывает OutIncludePaths.Append(BaseClassHeaders)
```

<a id="sym-357360"></a>

## FWebAPICodeGenSettings::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenSettings.cpp, строка 38 · function

```
void FWebAPICodeGenSettings::FromWebAPI(const UWebAPIDefinition * InSrcModel)
```

AST · строки 38–64

```
40 Вызывает check(InSrcModel)
42 Записывает в Name.TypeInfo значение NewObject<UWebAPITypeInfo>(GetTransientPackage())
43 Вызывает Name.TypeInfo->SetName(FString::Printf(TEXT("%sSettings"), *InSrcModel->GetGeneratorSettings().TargetModule.Name))
44 Записывает в Name.TypeInfo->Prefix значение TEXT("U")
45 Записывает в Name.TypeInfo->Namespace значение InSrcModel->GetGeneratorSettings().GetNamespace()
47 Если (InSrcModel->GetGeneratorSettings().GeneratedSettingsBaseClass.IsValid())
49   Записывает в ParentType значение InSrcModel->GetGeneratorSettings().GeneratedSettingsBaseClass
52 Вызывает Specifiers.FindOrAdd(TEXT("BlueprintType"))
53 Записывает в Specifiers.FindOrAdd(TEXT("Config")) значение TEXT("Engine")
54 Вызывает Specifiers.FindOrAdd(TEXT("DefaultConfig"))
56 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение Name.GetDisplayName()
58 Объявляет — const UWebAPISchema* Schema = InSrcModel->GetWebAPISchema();
59 Записывает в Host значение Schema->Host
60 Записывает в BaseUrl значение Schema->BaseUrl
61 Записывает в UserAgent значение Schema->UserAgent
62 Записывает в DateTimeFormat значение Schema->DateTimeFormat
63 Записывает в Schemes значение Schema->URISchemes
```

<a id="sym-357361"></a>

## FWebAPICodeGenStruct::FindOrAddProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 10 · function

```
const TSharedPtr<FWebAPICodeGenProperty> & FWebAPICodeGenStruct::FindOrAddProperty(const FWebAPINameVariant & InName)
```

Границы Ctags · строки 10–25

```
12 Объявляет — const TSharedPtr<FWebAPICodeGenProperty>* FoundProperty = Properties.FindByPredicate([&InName](const TSharedPtr<FWebAPICodeGenProperty>& InFunction) { return InFunction->Name == InName; });
17 Если (!FoundProperty)
19   Объявляет — const TSharedPtr<FWebAPICodeGenProperty>& Property = Properties.Emplace_GetRef(MakeShared<FWebAPICodeGenProperty>());
20   Записывает в Property->Name значение InName
21   Возвращает Property
24 Возвращает *FoundProperty
```

<a id="sym-357362"></a>

## FWebAPICodeGenStruct::FindOrAddProperty::__anoncecd94150102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 13 · function

```
FWebAPICodeGenStruct::FindOrAddProperty::__anoncecd94150102(const TSharedPtr<FWebAPICodeGenProperty>& InFunction)
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — [&InName]
14 Возвращает InFunction->Name == InName
```

<a id="sym-357363"></a>

## FWebAPICodeGenStruct::GetModuleDependencies

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 27 · function

```
void FWebAPICodeGenStruct::GetModuleDependencies(TSet<FString> & OutModules) const
```

AST · строки 27–38

```
29 Вызывает Super::GetModuleDependencies(OutModules)
31 Вызывает check(Name.HasTypeInfo())
33 Вызывает OutModules.Append(Name.TypeInfo->Modules)
34 Перебор — for(const TSharedPtr<FWebAPICodeGenProperty>& Property : Properties)
36   Вызывает Property->GetModuleDependencies(OutModules)
```

<a id="sym-357364"></a>

## FWebAPICodeGenStruct::GetIncludePaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 40 · function

```
void FWebAPICodeGenStruct::GetIncludePaths(TArray<FString> & OutIncludePaths) const
```

AST · строки 40–53

```
42 Вызывает Super::GetIncludePaths(OutIncludePaths)
43 Вызывает OutIncludePaths.AddUnique(TEXT("CoreMinimal.h"))
44 Перебор — for(const TSharedPtr<FWebAPICodeGenProperty>& Property : Properties)
46   Вызывает Property->GetIncludePaths(OutIncludePaths)
49 Если (Base.HasTypeInfo())
51   Вызывает OutIncludePaths.Append(Base.TypeInfo->IncludePaths.Array())
```

<a id="sym-357365"></a>

## FWebAPICodeGenStruct::GetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 55 · function

```
FString FWebAPICodeGenStruct::GetName(bool bJustName)
```

AST · строки 55–58

```
57 Возвращает Name.ToString(true) + (Name.HasTypeInfo() ? Name.TypeInfo->Suffix : TEXT(""))
```

<a id="sym-357366"></a>

## FWebAPICodeGenStruct::FindRecursiveProperties

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 60 · function

```
bool FWebAPICodeGenStruct::FindRecursiveProperties(TArray<TSharedPtr<FWebAPICodeGenProperty>> & OutProperties)
```

AST · строки 60–74

```
62 Объявляет — bool bHasRecursiveType = false;
63 Перебор — for(const TSharedPtr<FWebAPICodeGenProperty>& Property : Properties)
65   Если (Property->Type == this->Name)
67     Записывает в Property->bIsRecursiveType значение true
68     Вызывает OutProperties.Add(Property)
69     Записывает в bHasRecursiveType значение true
73 Возвращает bHasRecursiveType
```

<a id="sym-357367"></a>

## FWebAPICodeGenStruct::FromWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/Dom/WebAPICodeGenStruct.cpp, строка 76 · function

```
void FWebAPICodeGenStruct::FromWebAPI(const UWebAPIModel * InSrcModel)
```

AST · строки 76–106

```
78 Вызывает check(InSrcModel)
79 Вызывает check(InSrcModel->Name.HasTypeInfo())
81 Записывает в Name значение InSrcModel->Name
82 Записывает в Description значение InSrcModel->Description
83 Если (Name.HasTypeInfo() && !Name.TypeInfo->Namespace.IsEmpty())
85   Записывает в Namespace значение Name.TypeInfo->Namespace
88 Записывает в Metadata.FindOrAdd(TEXT("DisplayName")) значение Name.GetDisplayName()
89 Записывает в Metadata.FindOrAdd(TEXT("JsonName")) значение Name.GetJsonName()
91 Если (!Namespace.IsEmpty())
93   Записывает в Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
96 Перебор — for(const TObjectPtr<UWebAPIProperty>& SrcProperty : InSrcModel->Properties)
98   Объявляет — const TSharedPtr<FWebAPICodeGenProperty>& DstProperty = FindOrAddProperty(SrcProperty->Name);
99   Вызывает DstProperty->FromWebAPI(SrcProperty)
100   Если (!Namespace.IsEmpty())
102     Записывает в DstProperty->Namespace значение Namespace
103     Записывает в DstProperty->Metadata.FindOrAdd(TEXT("Namespace")) значение Namespace
```

<a id="sym-357368"></a>

## MakeCodeGenFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 29 · function

```
TSharedPtr<FWebAPICodeGenFile> MakeCodeGenFile(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<CodeGenType> & InCodeGenObject,const FString & InBasePath,const FString & InRelativeFilePath,const TArray<FString> & InAdditionalIncludes={})
```

AST · строки 29–57

```
36 Объявляет — const TSharedPtr<FWebAPICodeGenFile>& CodeGenFile = MakeShared<FWebAPICodeGenFile>();
37 Объявляет — FString RelativePath;
38 Объявляет — FString FileName;
39 Объявляет — FString FileType;
40 Вызывает FPaths::Split(InRelativeFilePath, RelativePath, FileName, FileType)
42 Если (InRelativeFilePath.EndsWith(TEXT("h")) && InCodeGenObject->Name.HasTypeInfo())
44   Вызывает InCodeGenObject->Name.TypeInfo->IncludePaths.Add(InRelativeFilePath)
47 Записывает в CodeGenFile->BaseFilePath значение InBasePath
48 Записывает в CodeGenFile->RelativeFilePath значение RelativePath
49 Записывает в CodeGenFile->FileName значение FileName
50 Записывает в CodeGenFile->FileType значение FileType
51 Записывает в CodeGenFile->Namespace значение InDefinition->GetGeneratorSettings().GetNamespace()
52 Записывает в CodeGenFile->CopyrightNotice значение InDefinition->GetCopyrightNotice()
53 Вызывает CodeGenFile->IncludePaths.Append(InAdditionalIncludes)
54 Вызывает CodeGenFile->AddItem(InCodeGenObject)
56 Возвращает CodeGenFile
```

<a id="sym-357369"></a>

## MakeDeclDefn

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 60 · function

```
void MakeDeclDefn(const FString & InRelativePath,const FString & InName,const TSharedPtr<CodeGenType> & InCodeGenObject,const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,TArray<TSharedPtr<FWebAPICodeGenFile>> & CodeGenFiles,const TWeakObjectPtr<UObject> & InSrcSchemaObject={},const TArray<FString> & InAdditionalDeclIncludes={},const TArray<FString> & InAdditionalDefnIncludes={})
```

AST · строки 60–123

```
72 Объявляет — const FString BasePath = FPaths::Combine(InDefinition->GetGeneratorSettings().TargetModule.GetPath(), TEXT("Public"));
73 Объявляет — const FString RelativeFilePath = FPaths::Combine(InRelativePath, InName + TEXT(".h"));
75 Вызывает checkf(!CodeGenFiles.ContainsByPredicate([&BasePath, &RelativeFilePath](const TSharedPtr<FWebAPICodeGenFile>& InCodeGenFile) { return InCodeGenFile->BaseFilePath == BasePath && InCodeGenFile->RelativeFilePath == RelativeFilePath; }), TEXT("CodeGenFiles already contains a file with the same path (\"%s\"), this shouldn't happen!"), *RelativeFilePath)
81 Объявляет — TArray<FString> AdditionalIncludes = InAdditionalDeclIncludes;
83 Объявляет — const TSharedPtr<FWebAPICodeGenFile> CodeGenFile = MakeCodeGenFile(InDefinition, InCodeGenObject, BasePath, RelativeFilePath, AdditionalIncludes);
89 Вызывает CodeGenFile->SchemaObjects.Add(InSrcSchemaObject)
91 Вызывает CodeGenFiles.Add(CodeGenFile)
96 Объявляет — const FString BasePath = FPaths::Combine(InDefinition->GetGeneratorSettings().TargetModule.GetPath(), TEXT("Private"));
97 Объявляет — const FString RelativeFilePath = FPaths::Combine(InRelativePath, InName + TEXT(".cpp"));
99 Вызывает checkf(!CodeGenFiles.ContainsByPredicate([&BasePath, &RelativeFilePath](const TSharedPtr<FWebAPICodeGenFile>& InCodeGenFile) { return InCodeGenFile->BaseFilePath == BasePath && InCodeGenFile->RelativeFilePath == RelativeFilePath; }), TEXT("CodeGenFiles already contains a file with the same path (\"%s\"), this shouldn't happen!"), *RelativeFilePath)
105 Объявляет — TArray<FString> AdditionalIncludes = InAdditionalDefnIncludes;
107 Объявляет — const TSharedPtr<FWebAPICodeGenFile> CodeGenFile = MakeCodeGenFile(InDefinition, InCodeGenObject, BasePath, RelativeFilePath, AdditionalIncludes);
113 Вызывает CodeGenFile->SchemaObjects.Add(InSrcSchemaObject)
115 Вызывает CodeGenFiles.Add(CodeGenFile)
118 Объявляет — const TSharedPtr<FWebAPIMessageLog> MessageLog = InDefinition->GetMessageLog();
120 Объявляет — FFormatNamedArguments Args;
121 Вызывает Args.Add(TEXT("Name"), FText::FromString(InName))
122 Вызывает MessageLog->LogInfo(FText::Format(LOCTEXT("FilePrepared", "A file h/cpp pair called \"{Name}\" has been queued for generation."), Args), UWebAPICodeGeneratorBase::LogName)
```

<a id="sym-357370"></a>

## MakeDeclDefn::__anon21f1706e0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 76 · function

```
MakeDeclDefn::__anon21f1706e0102(const TSharedPtr<FWebAPICodeGenFile>& InCodeGenFile)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — [&BasePath, &RelativeFilePath]
77 Возвращает InCodeGenFile->BaseFilePath == BasePath && InCodeGenFile->RelativeFilePath == RelativeFilePath
```

<a id="sym-357371"></a>

## MakeDeclDefn::__anon21f1706e0202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 100 · function

```
MakeDeclDefn::__anon21f1706e0202(const TSharedPtr<FWebAPICodeGenFile>& InCodeGenFile)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [&BasePath, &RelativeFilePath]
101 Возвращает InCodeGenFile->BaseFilePath == BasePath && InCodeGenFile->RelativeFilePath == RelativeFilePath
```

<a id="sym-357372"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 126 · function

```
bool UWebAPICodeGeneratorBase::CheckNameConflicts(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TArray<TSharedPtr<CodeGenType>> & InItems) const
```

AST · строки 126–164

```
128 Операция — static_assert(std::is_base_of_v<FWebAPICodeGenBase, CodeGenType>, "CodeGenType must be derived from FWebAPICodeGenBase");
130 Вызывает check(InDefinition.IsValid())
132 Объявляет — TArray<TSharedPtr<FWebAPICodeGenBase>> Items = InItems;
133 Объявляет — const int32 UniqueItemCount = Algo::Unique(Items, [&](TSharedPtr<FWebAPICodeGenBase> A, TSharedPtr<FWebAPICodeGenBase> B) { return A->GetName(true).Equals(B->GetName(true)); });
140 Если (UniqueItemCount != InItems.Num())
142   Объявляет — TArray<TSharedPtr<FWebAPICodeGenBase>> SameItems;
143   Перебор — for(const TSharedPtr<FWebAPICodeGenBase>& Item : InItems)
145     Вызывает SameItems.Empty(SameItems.Num())
146     Вызывает Algo::CopyIf(InItems, SameItems, [&](const TSharedPtr<FWebAPICodeGenBase>& InItemInner) { return InItemInner->GetName(true).Equals(Item->GetName(true)); })
151     Если (SameItems.Num() > 1)
153       Объявляет — const TSharedPtr<FWebAPIMessageLog> MessageLog = InDefinition->GetMessageLog();
155       Объявляет — FFormatNamedArguments Args;
156       Вызывает Args.Add(TEXT("Name"), FText::FromString(Item->GetName(true)))
157       Вызывает MessageLog->LogError(FText::Format(LOCTEXT("DuplicateTypesFound", "One or more duplicates found with the name \"{Name}\"."), Args), UWebAPICodeGeneratorBase::LogName)
160   Возвращает false
163 Возвращает true
```

<a id="sym-357373"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 135 · function

```
UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0302(TSharedPtr<FWebAPICodeGenBase> A, TSharedPtr<FWebAPICodeGenBase> B)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&]
136 Возвращает A->GetName(true).Equals(B->GetName(true))
```

<a id="sym-357374"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0402

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 147 · function

```
UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0402(const TSharedPtr<FWebAPICodeGenBase>& InItemInner)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — [&]
148 Возвращает InItemInner->GetName(true).Equals(Item->GetName(true))
```

<a id="sym-357375"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 167 · function

```
bool UWebAPICodeGeneratorBase::CheckNameConflicts(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TArray<TSharedPtr<FWebAPICodeGenFile>> & InItems) const
```

Границы Ctags · строки 167–208

```
169 Вызывает check(InDefinition.IsValid())
171 Объявляет — TArray<TSharedPtr<FWebAPICodeGenFile>> Items = InItems;
172 Вызывает Items.StableSort([&](const TSharedPtr<FWebAPICodeGenFile>& A, const TSharedPtr<FWebAPICodeGenFile>& B) { return (A->FileName + A->FileType) < (B->FileName + B->FileType); })
177 Объявляет — const int32 UniqueItemCount = Algo::Unique(Items, [&](TSharedPtr<FWebAPICodeGenFile> A, TSharedPtr<FWebAPICodeGenFile> B) { return(A->FileName + A->FileType) == (B->FileName + B->FileType); });
184 Если (UniqueItemCount != InItems.Num())
186   Объявляет — TArray<TSharedPtr<FWebAPICodeGenFile>> SameItems;
187   Перебор — for(const TSharedPtr<FWebAPICodeGenFile>& Item : InItems)
189     Вызывает SameItems.Empty(SameItems.Num())
190     Вызывает Algo::CopyIf(InItems, SameItems, [&](const TSharedPtr<FWebAPICodeGenFile>& InItemInner) { return (InItemInner->FileName + InItemInner->FileType) == (Item->FileName + Item->FileType); })
195     Если (SameItems.Num() > 1)
197       Объявляет — const TSharedPtr<FWebAPIMessageLog> MessageLog = InDefinition->GetMessageLog();
199       Объявляет — FFormatNamedArguments Args;
200       Вызывает Args.Add(TEXT("Name"), FText::FromString(Item->FileName))
201       Вызывает MessageLog->LogError(FText::Format(LOCTEXT("DuplicateFilesFound", "One or more duplicate file output paths found with the filename \"{Name}\"."), Args), UWebAPICodeGeneratorBase::LogName)
204   Возвращает false
207 Возвращает true
```

<a id="sym-357376"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0502

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 173 · function

```
UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0502(const TSharedPtr<FWebAPICodeGenFile>& A, const TSharedPtr<FWebAPICodeGenFile>& B)
```

Лямбда AST · строки 173–175

```
172 Захват лямбды — [&]
174 Возвращает (A->FileName + A->FileType) < (B->FileName + B->FileType)
```

<a id="sym-357377"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0602

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 179 · function

```
UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0602(TSharedPtr<FWebAPICodeGenFile> A, TSharedPtr<FWebAPICodeGenFile> B)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [&]
180 Возвращает (A->FileName + A->FileType) == (B->FileName + B->FileType)
```

<a id="sym-357378"></a>

## UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0702

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 191 · function

```
UWebAPICodeGeneratorBase::CheckNameConflicts::__anon21f1706e0702(const TSharedPtr<FWebAPICodeGenFile>& InItemInner)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [&]
192 Возвращает (InItemInner->FileName + InItemInner->FileType) == (Item->FileName + Item->FileType)
```

<a id="sym-357379"></a>

## UWebAPICodeGeneratorBase::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 210 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::Generate(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

AST · строки 210–471

```
212 Объявляет — const TSharedRef<TPromise<EWebAPIGenerationResult>, ESPMode::ThreadSafe> Promise = MakeShared<TPromise<EWebAPIGenerationResult>, ESPMode::ThreadSafe>();
214 Вызывает AsyncTask(ENamedThreads::GameThread, [&, Promise, Definition = InDefinition] { if (!Definition.IsValid()) { Promise->SetValue(EWebAPIGenerationResult::Failed); return; } TStrongObjectPtr<UWebAPIDefinition> DefinitionPtr = TStrongObjectPtr<UWebAPIDefinition>(Definition.Get()); const TObjectPtr<UWebAPISchema> WebAPISchema = Definition->GetWebAPISchema(); TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry(); TArray<TSharedPtr<FWebAPICodeGenEnum>> CodeGenEnums; TMap<TSharedPtr<FWebAPICodeGenEnum>, TWeakObjectPtr<UObject>> CodeGenEnumSchemas; TArray<TSharedPtr<FWebAPICodeGenStruct>> CodeGenStructs; TMap<TSharedPtr<FWebAPICodeGenStruct>, TWeakObjectPtr<UObject>> CodeGenStructSchemas; TArray<TSharedPtr<FWebAPICodeGenClass>> CodeGenClasses; TMap<TSharedPtr<FWebAPICodeGenClass>, TWeakObjectPtr<UObject>> CodeGenClassSchemas; TMap<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>> CodeGenOperations; TMap<TSharedPtr<FWebAPICodeGenOperation>, TWeakObjectPtr<UObject>> CodeGenOperationSchemas; // Convert WebAPI schema to CodeGen objects { for (const TObjectPtr<UWebAPIModelBase>& Model : WebAPISchema->Models) { if (UWebAPIParameter* SrcParameter = Cast<UWebAPIParameter>(Model)) { const TSharedPtr<FWebAPICodeGenStruct> DstStruct = MakeShared<FWebAPICodeGenStruct>(); DstStruct->FromWebAPI(SrcParameter); CodeGenStructs.Add(DstStruct); CodeGenStructSchemas.Add(DstStruct, SrcParameter); } else if (UWebAPIModel* SrcModel = Cast<UWebAPIModel>(Model)) { if(!SrcModel->bGenerate) { continue; } const TSharedPtr<FWebAPICodeGenStruct> DstStruct = MakeShared<FWebAPICodeGenStruct>(); DstStruct->FromWebAPI(SrcModel); // If there are recursive properties (property type == struct type), make it a class/uobject instead of struct TArray<TSharedPtr<FWebAPICodeGenProperty>> RecursiveProperties; if(DstStruct->FindRecursiveProperties(RecursiveProperties)) { for(TSharedPtr<FWebAPICodeGenProperty>& Property : RecursiveProperties) { if(Property->Type.HasTypeInfo()) { // UObjects have "U" prefix rather than "F" for struct Property->Type.TypeInfo->Prefix = TEXT("U"); } } const TSharedPtr<FWebAPICodeGenClass> DstClass = MakeShared<FWebAPICodeGenClass>(*DstStruct.Get()); CodeGenClasses.Add(DstClass); CodeGenClassSchemas.Add(DstClass, SrcModel); } else { CodeGenStructs.Add(DstStruct); CodeGenStructSchemas.Add(DstStruct, SrcModel); } } else if (UWebAPIEnum* SrcEnum = Cast<UWebAPIEnum>(Model)) { if(!SrcEnum->bGenerate) { continue; } const TSharedPtr<FWebAPICodeGenEnum> DstEnum = MakeShared<FWebAPICodeGenEnum>(); DstEnum->FromWebAPI(SrcEnum); CodeGenEnums.Add(DstEnum); CodeGenEnumSchemas.Add(DstEnum, SrcEnum); } } for (const TTuple<FString, TObjectPtr<UWebAPIService>>& Service : WebAPISchema->Services) { if(!Service.Value->bGenerate) { continue; } FString ServiceName = Service.Key; TArray<TSharedPtr<FWebAPICodeGenOperation>> ServiceOperations; for (TObjectPtr<UWebAPIOperation>& SrcOperation : Service.Value->Operations) { if(!SrcOperation->bGenerate) { continue; } const TSharedPtr<FWebAPICodeGenOperation> DstOperation = MakeShared<FWebAPICodeGenOperation>(); DstOperation->FromWebAPI(SrcOperation); ServiceOperations.Add(DstOperation); CodeGenOperationSchemas.Add(DstOperation, SrcOperation); } CodeGenOperations.Add(Service.Value, MoveTemp(ServiceOperations)); } } TArray<TSharedPtr<FWebAPICodeGenBase>> CodeGenObjects; CodeGenObjects.Append(CodeGenEnums); CodeGenObjects.Append(CodeGenStructs); CodeGenObjects.Append(CodeGenClasses); TArray<TSharedPtr<FWebAPICodeGenOperation>> CodeGenOperationsOnly; Algo::ForEach(CodeGenOperations, [&](const TPair<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>>& InServiceOperationPair) { CodeGenOperationsOnly.Append(InServiceOperationPair.Value); }); CodeGenObjects.Append(CodeGenOperationsOnly); TSet<TSharedPtr<FWebAPICodeGenBase>> CodeGenObjectsSet(CodeGenObjects); if(!CheckNameConflicts(Definition, CodeGenObjects)) { Promise->SetValue(EWebAPIGenerationResult::FailedWithErrors); return; } // Convert CodeGen objects to Definition/Declarations FString SettingsTypeName = TEXT(""); TArray<TSharedPtr<FWebAPICodeGenFile>> CodeGenFiles; { for(const TSharedPtr<FWebAPICodeGenStruct>& CodeGenStruct : CodeGenStructs) { FStringFormatNamedArguments FormatArgs; FormatArgs.Add(TEXT("Model"), CodeGenStruct->Name.TypeInfo->ToMemberName()); FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs); MakeDeclDefn(RelativeFilePath, CodeGenStruct->Name.TypeInfo->ToMemberName(), CodeGenStruct, Definition, CodeGenFiles, CodeGenStructSchemas[CodeGenStruct], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") }); } for(const TSharedPtr<FWebAPICodeGenEnum>& CodeGenEnum : CodeGenEnums) { FStringFormatNamedArguments FormatArgs; FormatArgs.Add(TEXT("Model"), CodeGenEnum->Name.TypeInfo->ToMemberName()); FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs); MakeDeclDefn(RelativeFilePath, CodeGenEnum->Name.TypeInfo->ToMemberName(), CodeGenEnum, Definition, CodeGenFiles, CodeGenEnumSchemas[CodeGenEnum], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") }); } for(const TSharedPtr<FWebAPICodeGenClass>& CodeGenClass : CodeGenClasses) { FStringFormatNamedArguments FormatArgs; FormatArgs.Add(TEXT("Model"), CodeGenClass->Name.TypeInfo->ToMemberName()); FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs); MakeDeclDefn(RelativeFilePath, CodeGenClass->Name.TypeInfo->ToMemberName(), CodeGenClass, Definition, CodeGenFiles, CodeGenClassSchemas[CodeGenClass], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") }); } { const TSharedPtr<FWebAPICodeGenSettings> Settings = MakeShared<FWebAPICodeGenSettings>(); Settings->FromWebAPI(Definition.Get()); SettingsTypeName = Settings->Name.ToString(); MakeDeclDefn(TEXT(""), Settings->Name.TypeInfo->ToMemberName(), Settings, Definition, CodeGenFiles); } for(const TPair<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>>& ServiceOperations : CodeGenOperations) { for(const TSharedPtr<FWebAPICodeGenOperation>& CodeGenOperation : ServiceOperations.Value) { CodeGenOperation->SettingsTypeName = SettingsTypeName; FStringFormatNamedArguments FormatArgs; FormatArgs.Add(TEXT("Service"), ServiceOperations.Key->Name.TypeInfo->ToMemberName()); FormatArgs.Add(TEXT("Operation"), CodeGenOperation->Name.TypeInfo->ToMemberName()); FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().OperationOutputPath, FormatArgs); MakeDeclDefn(RelativeFilePath, CodeGenOperation->Name.TypeInfo->ToMemberName(), CodeGenOperation, Definition, CodeGenFiles, CodeGenOperationSchemas[CodeGenOperation], { TEXT("CoreMinimal.h"), TEXT("WebAPIOperationObject.h"), }, { TEXT("HttpModule.h"), TEXT("Interfaces/IHttpResponse.h"), TEXT("Serialization/JsonReader.h"), TEXT("Serialization/JsonSerializer.h"), TEXT("WebAPISubsystem.h"), SettingsTypeName.RightChop(1) + TEXT(".h") }); } } } // Check file outputs for duplicates TSet<TSharedPtr<FWebAPICodeGenFile>> CodeGenFilesSet(CodeGenFiles); if(!CheckNameConflicts(Definition, CodeGenFiles)) { Promise->SetValue(EWebAPIGenerationResult::FailedWithErrors); return; } // Add module name for(TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles) { CodeGenFile->SetModule(Definition->GetGeneratorSettings().TargetModule.Name); } // Re-gather includes for(TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles) { CodeGenFile->GetIncludePaths(CodeGenFile->IncludePaths); if(CodeGenFile->FileType == TEXT("h")) { const FString RelativeFilePath = FPaths::Combine(CodeGenFile->RelativeFilePath, CodeGenFile->FileName + TEXT(".") + CodeGenFile->FileType); CodeGenFile->IncludePaths.Remove(RelativeFilePath); } } Async(EAsyncExecution::Thread, [&, Promise, Definition = DefinitionPtr.Get(), CodeGenFiles] { // Clear (debug) CodeText on original schema objects { Algo::ForEach(WebAPISchema->Models, [&](const TObjectPtr<UWebAPIModelBase>& InModel) { InModel->SetCodeText(TEXT("")); }); Algo::ForEach(WebAPISchema->Services, [&](const TPair<FString, TObjectPtr<UWebAPIService>>& InServiceOperationPair) { Algo::ForEach(InServiceOperationPair.Value->Operations, [&](const TObjectPtr<UWebAPIOperation>& InOperation) { InOperation->SetCodeText(TEXT("")); }); }); } // Generate actual files for(const TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles) { GenerateFile(Definition, CodeGenFile); } Promise->SetValue(EWebAPIGenerationResult::Succeeded); }); })
470 Возвращает Promise->GetFuture()
```

<a id="sym-357380"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 215 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802
```

Лямбда AST · строки 215–468

```
214 Захват лямбды — [&, Promise, Definition = InDefinition]
216 Если (!Definition.IsValid())
218   Вызывает Promise->SetValue(EWebAPIGenerationResult::Failed)
219   Завершает вызов без значения
222 Объявляет — TStrongObjectPtr<UWebAPIDefinition> DefinitionPtr = TStrongObjectPtr<UWebAPIDefinition>(Definition.Get());
224 Объявляет — const TObjectPtr<UWebAPISchema> WebAPISchema = Definition->GetWebAPISchema();
225 Объявляет — TObjectPtr<UWebAPIStaticTypeRegistry> StaticTypeRegistry = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry();
227 Объявляет — TArray<TSharedPtr<FWebAPICodeGenEnum>> CodeGenEnums;
228 Объявляет — TMap<TSharedPtr<FWebAPICodeGenEnum>, TWeakObjectPtr<UObject>> CodeGenEnumSchemas;
230 Объявляет — TArray<TSharedPtr<FWebAPICodeGenStruct>> CodeGenStructs;
231 Объявляет — TMap<TSharedPtr<FWebAPICodeGenStruct>, TWeakObjectPtr<UObject>> CodeGenStructSchemas;
233 Объявляет — TArray<TSharedPtr<FWebAPICodeGenClass>> CodeGenClasses;
234 Объявляет — TMap<TSharedPtr<FWebAPICodeGenClass>, TWeakObjectPtr<UObject>> CodeGenClassSchemas;
236 Объявляет — TMap<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>> CodeGenOperations;
237 Объявляет — TMap<TSharedPtr<FWebAPICodeGenOperation>, TWeakObjectPtr<UObject>> CodeGenOperationSchemas;
241 Перебор — for (const TObjectPtr<UWebAPIModelBase>& Model : WebAPISchema->Models)
243   Если (UWebAPIParameter* SrcParameter = Cast<UWebAPIParameter>(Model))
245     Объявляет — const TSharedPtr<FWebAPICodeGenStruct> DstStruct = MakeShared<FWebAPICodeGenStruct>();
246     Вызывает DstStruct->FromWebAPI(SrcParameter)
247     Вызывает CodeGenStructs.Add(DstStruct)
248     Вызывает CodeGenStructSchemas.Add(DstStruct, SrcParameter)
250   Иначе
250     Если (UWebAPIModel* SrcModel = Cast<UWebAPIModel>(Model))
252       Если (!SrcModel->bGenerate)
254         Переходит к следующей итерации — continue;
257       Объявляет — const TSharedPtr<FWebAPICodeGenStruct> DstStruct = MakeShared<FWebAPICodeGenStruct>();
258       Вызывает DstStruct->FromWebAPI(SrcModel)
261       Объявляет — TArray<TSharedPtr<FWebAPICodeGenProperty>> RecursiveProperties;
262       Если (DstStruct->FindRecursiveProperties(RecursiveProperties))
264         Перебор — for(TSharedPtr<FWebAPICodeGenProperty>& Property : RecursiveProperties)
266           Если (Property->Type.HasTypeInfo())
269             Записывает в Property->Type.TypeInfo->Prefix значение TEXT("U")
272         Объявляет — const TSharedPtr<FWebAPICodeGenClass> DstClass = MakeShared<FWebAPICodeGenClass>(*DstStruct.Get());
273         Вызывает CodeGenClasses.Add(DstClass)
274         Вызывает CodeGenClassSchemas.Add(DstClass, SrcModel)
276       Иначе
278         Вызывает CodeGenStructs.Add(DstStruct)
279         Вызывает CodeGenStructSchemas.Add(DstStruct, SrcModel)
282     Иначе
282       Если (UWebAPIEnum* SrcEnum = Cast<UWebAPIEnum>(Model))
284         Если (!SrcEnum->bGenerate)
286           Переходит к следующей итерации — continue;
289         Объявляет — const TSharedPtr<FWebAPICodeGenEnum> DstEnum = MakeShared<FWebAPICodeGenEnum>();
290         Вызывает DstEnum->FromWebAPI(SrcEnum)
291         Вызывает CodeGenEnums.Add(DstEnum)
292         Вызывает CodeGenEnumSchemas.Add(DstEnum, SrcEnum)
296 Перебор — for (const TTuple<FString, TObjectPtr<UWebAPIService>>& Service : WebAPISchema->Services)
298   Если (!Service.Value->bGenerate)
300     Переходит к следующей итерации — continue;
303   Объявляет — FString ServiceName = Service.Key;
304   Объявляет — TArray<TSharedPtr<FWebAPICodeGenOperation>> ServiceOperations;
305   Перебор — for (TObjectPtr<UWebAPIOperation>& SrcOperation : Service.Value->Operations)
307     Если (!SrcOperation->bGenerate)
309       Переходит к следующей итерации — continue;
312     Объявляет — const TSharedPtr<FWebAPICodeGenOperation> DstOperation = MakeShared<FWebAPICodeGenOperation>();
313     Вызывает DstOperation->FromWebAPI(SrcOperation)
314     Вызывает ServiceOperations.Add(DstOperation)
315     Вызывает CodeGenOperationSchemas.Add(DstOperation, SrcOperation)
317   Вызывает CodeGenOperations.Add(Service.Value, MoveTemp(ServiceOperations))
321 Объявляет — TArray<TSharedPtr<FWebAPICodeGenBase>> CodeGenObjects;
322 Вызывает CodeGenObjects.Append(CodeGenEnums)
323 Вызывает CodeGenObjects.Append(CodeGenStructs)
324 Вызывает CodeGenObjects.Append(CodeGenClasses)
326 Объявляет — TArray<TSharedPtr<FWebAPICodeGenOperation>> CodeGenOperationsOnly;
327 Вызывает Algo::ForEach(CodeGenOperations, [&](const TPair<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>>& InServiceOperationPair) { CodeGenOperationsOnly.Append(InServiceOperationPair.Value); })
331 Вызывает CodeGenObjects.Append(CodeGenOperationsOnly)
333 Объявляет — TSet<TSharedPtr<FWebAPICodeGenBase>> CodeGenObjectsSet(CodeGenObjects);
334 Если (!CheckNameConflicts(Definition, CodeGenObjects))
336   Вызывает Promise->SetValue(EWebAPIGenerationResult::FailedWithErrors)
337   Завершает вызов без значения
341 Объявляет — FString SettingsTypeName = TEXT("");
342 Объявляет — TArray<TSharedPtr<FWebAPICodeGenFile>> CodeGenFiles;
344 Перебор — for(const TSharedPtr<FWebAPICodeGenStruct>& CodeGenStruct : CodeGenStructs)
346   Объявляет — FStringFormatNamedArguments FormatArgs;
347   Вызывает FormatArgs.Add(TEXT("Model"), CodeGenStruct->Name.TypeInfo->ToMemberName())
348   Объявляет — FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs);
349   Вызывает MakeDeclDefn(RelativeFilePath, CodeGenStruct->Name.TypeInfo->ToMemberName(), CodeGenStruct, Definition, CodeGenFiles, CodeGenStructSchemas[CodeGenStruct], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") })
356 Перебор — for(const TSharedPtr<FWebAPICodeGenEnum>& CodeGenEnum : CodeGenEnums)
358   Объявляет — FStringFormatNamedArguments FormatArgs;
359   Вызывает FormatArgs.Add(TEXT("Model"), CodeGenEnum->Name.TypeInfo->ToMemberName())
360   Объявляет — FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs);
361   Вызывает MakeDeclDefn(RelativeFilePath, CodeGenEnum->Name.TypeInfo->ToMemberName(), CodeGenEnum, Definition, CodeGenFiles, CodeGenEnumSchemas[CodeGenEnum], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") })
368 Перебор — for(const TSharedPtr<FWebAPICodeGenClass>& CodeGenClass : CodeGenClasses)
370   Объявляет — FStringFormatNamedArguments FormatArgs;
371   Вызывает FormatArgs.Add(TEXT("Model"), CodeGenClass->Name.TypeInfo->ToMemberName())
372   Объявляет — FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().ModelOutputPath, FormatArgs);
373   Вызывает MakeDeclDefn(RelativeFilePath, CodeGenClass->Name.TypeInfo->ToMemberName(), CodeGenClass, Definition, CodeGenFiles, CodeGenClassSchemas[CodeGenClass], { TEXT("Dom/JsonObject.h"), TEXT("Dom/JsonValue.h") })
381 Объявляет — const TSharedPtr<FWebAPICodeGenSettings> Settings = MakeShared<FWebAPICodeGenSettings>();
382 Вызывает Settings->FromWebAPI(Definition.Get())
383 Записывает в SettingsTypeName значение Settings->Name.ToString()
385 Вызывает MakeDeclDefn(TEXT(""), Settings->Name.TypeInfo->ToMemberName(), Settings, Definition, CodeGenFiles)
388 Перебор — for(const TPair<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>>& ServiceOperations : CodeGenOperations)
390   Перебор — for(const TSharedPtr<FWebAPICodeGenOperation>& CodeGenOperation : ServiceOperations.Value)
392     Записывает в CodeGenOperation->SettingsTypeName значение SettingsTypeName
394     Объявляет — FStringFormatNamedArguments FormatArgs;
395     Вызывает FormatArgs.Add(TEXT("Service"), ServiceOperations.Key->Name.TypeInfo->ToMemberName())
396     Вызывает FormatArgs.Add(TEXT("Operation"), CodeGenOperation->Name.TypeInfo->ToMemberName())
397     Объявляет — FString RelativeFilePath = FString::Format(*Definition->GetGeneratorSettings().OperationOutputPath, FormatArgs);
398     Вызывает MakeDeclDefn(RelativeFilePath, CodeGenOperation->Name.TypeInfo->ToMemberName(), CodeGenOperation, Definition, CodeGenFiles, CodeGenOperationSchemas[CodeGenOperation], { TEXT("CoreMinimal.h"), TEXT("WebAPIOperationObject.h"), }, { TEXT("HttpModule.h"), TEXT("Interfaces/IHttpResponse.h"), TEXT("Serialization/JsonReader.h"), TEXT("Serialization/JsonSerializer.h"), TEXT("WebAPISubsystem.h"), SettingsTypeName.RightChop(1) + TEXT(".h") })
416 Объявляет — TSet<TSharedPtr<FWebAPICodeGenFile>> CodeGenFilesSet(CodeGenFiles);
417 Если (!CheckNameConflicts(Definition, CodeGenFiles))
419   Вызывает Promise->SetValue(EWebAPIGenerationResult::FailedWithErrors)
420   Завершает вызов без значения
424 Перебор — for(TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles)
426   Вызывает CodeGenFile->SetModule(Definition->GetGeneratorSettings().TargetModule.Name)
430 Перебор — for(TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles)
432   Вызывает CodeGenFile->GetIncludePaths(CodeGenFile->IncludePaths)
434   Если (CodeGenFile->FileType == TEXT("h"))
436     Объявляет — const FString RelativeFilePath = FPaths::Combine(CodeGenFile->RelativeFilePath, CodeGenFile->FileName + TEXT(".") + CodeGenFile->FileType);
437     Вызывает CodeGenFile->IncludePaths.Remove(RelativeFilePath)
441 Вызывает Async(EAsyncExecution::Thread, [&, Promise, Definition = DefinitionPtr.Get(), CodeGenFiles] { // Clear (debug) CodeText on original schema objects { Algo::ForEach(WebAPISchema->Models, [&](const TObjectPtr<UWebAPIModelBase>& InModel) { InModel->SetCodeText(TEXT("")); }); Algo::ForEach(WebAPISchema->Services, [&](const TPair<FString, TObjectPtr<UWebAPIService>>& InServiceOperationPair) { Algo::ForEach(InServiceOperationPair.Value->Operations, [&](const TObjectPtr<UWebAPIOperation>& InOperation) { InOperation->SetCodeText(TEXT("")); }); }); } // Generate actual files for(const TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles) { GenerateFile(Definition, CodeGenFile); } Promise->SetValue(EWebAPIGenerationResult::Succeeded); })
```

<a id="sym-357381"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0902

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 328 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0902(const TPair<TObjectPtr<UWebAPIService>, TArray<TSharedPtr<FWebAPICodeGenOperation>>>& InServiceOperationPair)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [&]
329 Вызывает CodeGenOperationsOnly.Append(InServiceOperationPair.Value)
```

<a id="sym-357382"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 443 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02
```

Лямбда AST · строки 443–467

```
442 Захват лямбды — [&, Promise, Definition = DefinitionPtr.Get(), CodeGenFiles]
446 Вызывает Algo::ForEach(WebAPISchema->Models, [&](const TObjectPtr<UWebAPIModelBase>& InModel) { InModel->SetCodeText(TEXT("")); })
451 Вызывает Algo::ForEach(WebAPISchema->Services, [&](const TPair<FString, TObjectPtr<UWebAPIService>>& InServiceOperationPair) { Algo::ForEach(InServiceOperationPair.Value->Operations, [&](const TObjectPtr<UWebAPIOperation>& InOperation) { InOperation->SetCodeText(TEXT("")); }); })
461 Перебор — for(const TSharedPtr<FWebAPICodeGenFile>& CodeGenFile : CodeGenFiles)
463   Вызывает GenerateFile(Definition, CodeGenFile)
466 Вызывает Promise->SetValue(EWebAPIGenerationResult::Succeeded)
```

<a id="sym-357383"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 447 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0b02(const TObjectPtr<UWebAPIModelBase>& InModel)
```

Лямбда AST · строки 447–449

```
446 Захват лямбды — [&]
448 Вызывает InModel->SetCodeText(TEXT(""))
```

<a id="sym-357384"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0c02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 452 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0c02(const TPair<FString, TObjectPtr<UWebAPIService>>& InServiceOperationPair)
```

Лямбда AST · строки 452–457

```
451 Захват лямбды — [&]
453 Вызывает Algo::ForEach(InServiceOperationPair.Value->Operations, [&](const TObjectPtr<UWebAPIOperation>& InOperation) { InOperation->SetCodeText(TEXT("")); })
```

<a id="sym-357385"></a>

## UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0c02::__anon21f1706e0d02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 454 · function

```
UWebAPICodeGeneratorBase::Generate::__anon21f1706e0802::__anon21f1706e0a02::__anon21f1706e0c02::__anon21f1706e0d02(const TObjectPtr<UWebAPIOperation>& InOperation)
```

Лямбда AST · строки 454–456

```
453 Захват лямбды — [&]
455 Вызывает InOperation->SetCodeText(TEXT(""))
```

<a id="sym-357386"></a>

## IWebAPICodeGeneratorInterface::Generate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 473 · function

```
TFuture<EWebAPIGenerationResult> IWebAPICodeGeneratorInterface::Generate(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition)
```

AST · строки 473–476

```
475 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357387"></a>

## UWebAPICodeGeneratorBase::IsAvailable

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 478 · function

```
TFuture<bool> UWebAPICodeGeneratorBase::IsAvailable()
```

AST · строки 478–481

```
480 Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
```

<a id="sym-357388"></a>

## UWebAPICodeGeneratorBase::GenerateServiceOperations

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 483 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateServiceOperations(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const FString & InServiceName,const TArray<TSharedPtr<FWebAPICodeGenOperation>> & InOperations)
```

AST · строки 483–486

```
485 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357389"></a>

## UWebAPICodeGeneratorBase::GenerateEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 488 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateEnum(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenEnum> & InEnum)
```

AST · строки 488–491

```
490 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357390"></a>

## UWebAPICodeGeneratorBase::GenerateModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 493 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateModel(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenStruct> & InStruct)
```

AST · строки 493–496

```
495 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357391"></a>

## UWebAPICodeGeneratorBase::GenerateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 498 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateFile(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenFile> & InFile)
```

AST · строки 498–501

```
500 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357392"></a>

## UWebAPICodeGeneratorBase::GenerateSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGenerator.cpp, строка 503 · function

```
TFuture<EWebAPIGenerationResult> UWebAPICodeGeneratorBase::GenerateSettings(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<FWebAPICodeGenClass> & InSettingsClass)
```

AST · строки 503–506

```
505 Возвращает MakeFulfilledPromise<EWebAPIGenerationResult>().GetFuture()
```

<a id="sym-357393"></a>

## FWebAPICodeGeneratorSettings::FWebAPICodeGeneratorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGeneratorSettings.cpp, строка 9 · function

```
FWebAPICodeGeneratorSettings::FWebAPICodeGeneratorSettings()
```

AST · строки 9–12

```
11 Записывает в CopyrightNotice значение GetDefault<UGeneralProjectSettings>()->CopyrightNotice
```

<a id="sym-357394"></a>

## FWebAPICodeGeneratorSettings::GetGeneratorClass

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGeneratorSettings.cpp, строка 14 · function

```
TScriptInterface<IWebAPICodeGeneratorInterface> FWebAPICodeGeneratorSettings::GetGeneratorClass() const
```

AST · строки 14–24

```
16 Если (!CodeGeneratorClass.IsNull() && bOverrideGeneratorClass)
18   Объявляет — const TScriptInterface<IWebAPICodeGeneratorInterface> CodeGeneratorInstance = CodeGeneratorClass->GetDefaultObject();
19   Возвращает CodeGeneratorInstance
22 Объявляет — const UWebAPIEditorSettings* ProjectSettings = GetDefault<UWebAPIEditorSettings>();
23 Возвращает ProjectSettings->GetGeneratorClass()
```

<a id="sym-357395"></a>

## FWebAPICodeGeneratorSettings::GetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGeneratorSettings.cpp, строка 26 · function

```
const FString & FWebAPICodeGeneratorSettings::GetNamespace() const
```

Границы Ctags · строки 26–29

```
28 Возвращает Namespace
```

<a id="sym-357396"></a>

## FWebAPICodeGeneratorSettings::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGeneratorSettings.cpp, строка 31 · function

```
void FWebAPICodeGeneratorSettings::SetNamespace(const FString & InNamespace)
```

AST · строки 31–40

```
33 Если (InNamespace == Namespace)
35   Завершает вызов без значения
38 Записывает в Namespace значение InNamespace
39 Вызывает OnNamespaceChanged().Broadcast(Namespace)
```

<a id="sym-357397"></a>

## FWebAPICodeGeneratorSettings::OnNamespaceChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/CodeGen/WebAPICodeGeneratorSettings.cpp, строка 42 · function

```
FOnNamespaceChangedDelegate & FWebAPICodeGeneratorSettings::OnNamespaceChanged()
```

Границы Ctags · строки 42–45

```
44 Возвращает OnNamespaceChangedDelegate
```

<a id="sym-357398"></a>

## FWebAPICodeViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 10 · function

```
TSharedRef<FWebAPICodeViewModel> FWebAPICodeViewModel::Create(UWebAPIDefinition * InDefinition)
```

AST · строки 10–16

```
12 Объявляет — TSharedRef<FWebAPICodeViewModel> ViewModel = MakeShared<FWebAPICodeViewModel>(FPrivateToken{}, InDefinition);
13 Вызывает ViewModel->Initialize()
15 Возвращает ViewModel
```

<a id="sym-357399"></a>

## FWebAPICodeViewModel::FWebAPICodeViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 18 · function

```
FWebAPICodeViewModel::FWebAPICodeViewModel(FPrivateToken)
```

AST · строки 18–21

```
20 Записывает в CodeContents значение MakeShared<FText>()
```

<a id="sym-357400"></a>

## FWebAPICodeViewModel::FWebAPICodeViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 23 · function

```
FWebAPICodeViewModel::FWebAPICodeViewModel(FPrivateToken,UWebAPIDefinition * InDefinition)
```

AST · строки 23–28

```
24 Инициализирует — : Definition(InDefinition) , CodeContents(MakeShared<FText>())
27 Вызывает check(Definition.IsValid())
```

<a id="sym-357401"></a>

## FWebAPICodeViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 30 · function

```
void FWebAPICodeViewModel::Initialize()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-357402"></a>

## FWebAPICodeViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 34 · function

```
FText FWebAPICodeViewModel::GetCodeText() const
```

AST · строки 34–37

```
36 Возвращает *CodeContents
```

<a id="sym-357403"></a>

## FWebAPICodeViewModel::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 39 · function

```
void FWebAPICodeViewModel::SetCodeText(const FText & InCodeText) const
```

AST · строки 39–42

```
41 Записывает в *CodeContents значение InCodeText
```

<a id="sym-357404"></a>

## FWebAPICodeViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.cpp, строка 44 · function

```
bool FWebAPICodeViewModel::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 44–47

```
46 Возвращает true
```

<a id="sym-357405"></a>

## FWebAPICodeViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 12 · prototype

```
TSharedRef<FWebAPICodeViewModel> FWebAPICodeViewModel::Create(UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357398)

<a id="sym-357406"></a>

## FWebAPICodeViewModel::~FWebAPICodeViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 13 · prototype

```
FWebAPICodeViewModel::~FWebAPICodeViewModel()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357407"></a>

## FWebAPICodeViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 15 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPICodeViewModel::GetParent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 15–15

```
15 Возвращает nullptr
```

<a id="sym-357408"></a>

## FWebAPICodeViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 16 · function

```
bool FWebAPICodeViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-357409"></a>

## FWebAPICodeViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 17 · function

```
int32 FWebAPICodeViewModel::GetIndex() const
```

AST · строки 17–17

```
17 Возвращает 0
```

<a id="sym-357410"></a>

## FWebAPICodeViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 18 · function

```
const FName & FWebAPICodeViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 18–18

```
18 Возвращает IWebAPIViewModel::NAME_Code
```

<a id="sym-357411"></a>

## FWebAPICodeViewModel::GetDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 20 · function

```
const TWeakObjectPtr<UWebAPIDefinition> & FWebAPICodeViewModel::GetDefinition() const
```

Границы Ctags · строки 20–21

```
21 Возвращает Definition
```

<a id="sym-357412"></a>

## FWebAPICodeViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 22 · prototype

```
FText FWebAPICodeViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357402)

<a id="sym-357413"></a>

## FWebAPICodeViewModel::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 23 · prototype

```
void FWebAPICodeViewModel::SetCodeText(const FText & InCodeText) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357403)

<a id="sym-357414"></a>

## FWebAPICodeViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 26 · prototype

```
bool FWebAPICodeViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357404)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-357415"></a>

## FWebAPICodeViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 30 · prototype

```
FWebAPICodeViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357416"></a>

## FWebAPICodeViewModel::FWebAPICodeViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 33 · prototype

```
FWebAPICodeViewModel::FWebAPICodeViewModel(FPrivateToken)
```

[Разбор связанной реализации](symbols-0358.md#sym-357399)

<a id="sym-357417"></a>

## FWebAPICodeViewModel::FWebAPICodeViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 34 · prototype

```
FWebAPICodeViewModel::FWebAPICodeViewModel(FPrivateToken,UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357400)

<a id="sym-357418"></a>

## FWebAPICodeViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPICodeViewModel.h, строка 37 · prototype

```
void FWebAPICodeViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357401)

<a id="sym-357419"></a>

## FWebAPIEnumValueViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 9 · function

```
TSharedRef<FWebAPIEnumValueViewModel> FWebAPIEnumValueViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnumValue * InValue,int32 InIndex)
```

AST · строки 9–15

```
11 Объявляет — TSharedRef<FWebAPIEnumValueViewModel> ViewModel = MakeShared<FWebAPIEnumValueViewModel>(FPrivateToken{}, InParentViewModel, InValue, InIndex);
12 Вызывает ViewModel->Initialize()
14 Возвращает ViewModel
```

<a id="sym-357420"></a>

## FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 17 · function

```
FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnumValue * InValue,int32 InIndex)
```

AST · строки 17–23

```
18 Инициализирует — : Enum(InParentViewModel) , Value(InValue) , Index(InIndex)
22 Вызывает check(Value.IsValid())
```

<a id="sym-357421"></a>

## FWebAPIEnumValueViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 25 · function

```
void FWebAPIEnumValueViewModel::Initialize()
```

AST · строки 25–43

```
27 Записывает в CachedLabel значение FText::FromString(Value->Name.GetDisplayName())
29 Объявляет — const FString Prefix = TEXT("EV");
31 Объявляет — TArray<FText> TooltipArgs;
32 Вызывает TooltipArgs.Emplace(LOCTEXT("EnumValueTooltip_Header", "Enum Value").ToUpper())
33 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumValueTooltip_MemberName", "MemberName: {0}"), FText::FromString(Value->Name.NameInfo.ToMemberName(Prefix))))
35 Если (!Value->Description.IsEmpty())
37   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumValueTooltip_Description", "Description: {0}"), FText::FromString(Value->Description)))
40 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumValueTooltip_JsonName", "JsonName: {0}"), FText::FromString(Value->Name.GetJsonName())))
42 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357422"></a>

## FWebAPIEnumValueViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 45 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIEnumValueViewModel::GetParent()
```

AST · строки 45–48

```
47 Возвращает Enum
```

<a id="sym-357423"></a>

## FWebAPIEnumViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 50 · function

```
TSharedRef<FWebAPIEnumViewModel> FWebAPIEnumViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnum * InEnum,int32 InIndex)
```

AST · строки 50–56

```
52 Объявляет — TSharedRef<FWebAPIEnumViewModel> ViewModel = MakeShared<FWebAPIEnumViewModel>(FPrivateToken{}, InParentViewModel, InEnum, InIndex);
53 Вызывает ViewModel->Initialize()
55 Возвращает ViewModel
```

<a id="sym-357424"></a>

## FWebAPIEnumViewModel::FWebAPIEnumViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 58 · function

```
FWebAPIEnumViewModel::FWebAPIEnumViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnum * InEnum,int32 InIndex)
```

AST · строки 58–64

```
59 Инициализирует — : Schema(InParentViewModel) , Enum(InEnum) , Index(InIndex)
63 Вызывает check(Enum.IsValid())
```

<a id="sym-357425"></a>

## FWebAPIEnumViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 66 · function

```
void FWebAPIEnumViewModel::Initialize()
```

AST · строки 66–107

```
68 Вызывает Values.Empty(Values.Num())
69 Перебор — for(const TObjectPtr<UWebAPIEnumValue>& Value : Enum->Values)
71   Если (Value)
73     Объявляет — TSharedRef<FWebAPIEnumValueViewModel> EnumValueViewModel = FWebAPIEnumValueViewModel::Create(AsShared(), Value);
74     Вызывает Values.Add(MoveTemp(EnumValueViewModel))
78 Записывает в CachedLabel значение FText::FromString(Enum->Name.GetDisplayName())
80 Объявляет — TArray<FText> TooltipArgs;
82 Если (Enum->Name.HasTypeInfo() && Enum->Name.TypeInfo->bIsNested)
84   Вызывает TooltipArgs.Emplace(LOCTEXT("NestedEnumTooltip_Header", "Enum (Nested)").ToUpper())
85   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumTooltip_MemberName", "MemberName: {0}"), FText::FromString(Enum->Name.TypeInfo->ToMemberName())))
87 Иначе
89   Вызывает TooltipArgs.Emplace(LOCTEXT("EnumTooltip_Header", "Enum").ToUpper())
92 Если (!Enum->Description.IsEmpty())
94   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumTooltip_Description", "Description: {0}"), FText::FromString(Enum->Description)))
97 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumTooltip_JsonName", "JsonName: {0}"), FText::FromString(Enum->Name.GetJsonName())))
98 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumTooltip_Type", "Type: {0}"), FText::FromString(Enum->Type)))
100 Объявляет — const FString DefaultValue = Enum->GetDefaultValue();
101 Если (!DefaultValue.IsEmpty())
103   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("EnumTooltip_DefaultValue", "Default: {0}"), FText::FromString(DefaultValue)))
106 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357426"></a>

## FWebAPIEnumViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 109 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIEnumViewModel::GetParent()
```

AST · строки 109–112

```
111 Возвращает Schema
```

<a id="sym-357427"></a>

## FWebAPIEnumViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 114 · function

```
bool FWebAPIEnumViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 114–118

```
116 Вызывает OutChildren.Append(Values)
117 Возвращает !Values.IsEmpty()
```

<a id="sym-357428"></a>

## FWebAPIEnumViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.cpp, строка 120 · function

```
bool FWebAPIEnumViewModel::GetShouldGenerate() const
```

AST · строки 120–123

```
122 Возвращает Enum.IsValid() && Enum->bGenerate
```

<a id="sym-357429"></a>

## FWebAPIEnumValueViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 15 · prototype

```
TSharedRef<FWebAPIEnumValueViewModel> FWebAPIEnumValueViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnumValue * InValue,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357419)

<a id="sym-357430"></a>

## FWebAPIEnumValueViewModel::~FWebAPIEnumValueViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 17 · prototype

```
FWebAPIEnumValueViewModel::~FWebAPIEnumValueViewModel()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357431"></a>

## FWebAPIEnumValueViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 19 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIEnumValueViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357422)

<a id="sym-357432"></a>

## FWebAPIEnumValueViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 20 · function

```
bool FWebAPIEnumValueViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-357433"></a>

## FWebAPIEnumValueViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 21 · function

```
int32 FWebAPIEnumValueViewModel::GetIndex() const
```

AST · строки 21–21

```
21 Возвращает Index
```

<a id="sym-357434"></a>

## FWebAPIEnumValueViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 22 · function

```
const FName & FWebAPIEnumValueViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 22–22

```
22 Возвращает IWebAPIViewModel::NAME_EnumValue
```

<a id="sym-357435"></a>

## FWebAPIEnumValueViewModel::GetValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 24 · function

```
FString FWebAPIEnumValueViewModel::GetValue() const
```

Возвращает результат Value->Name.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает Value->Name.GetDisplayName()
```

<a id="sym-357436"></a>

## FWebAPIEnumValueViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 27 · function

```
bool FWebAPIEnumValueViewModel::IsValid() const
```

AST · строки 27–27

```
27 Возвращает !Value.IsValid()
```

<a id="sym-357437"></a>

## FWebAPIEnumValueViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 31 · prototype

```
FWebAPIEnumValueViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357438"></a>

## FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 34 · function

```
FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel(FPrivateToken)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-357439"></a>

## FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 35 · prototype

```
FWebAPIEnumValueViewModel::FWebAPIEnumValueViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnumValue * InValue,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357420)

<a id="sym-357440"></a>

## FWebAPIEnumValueViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 38 · prototype

```
void FWebAPIEnumValueViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357421)

<a id="sym-357441"></a>

## FWebAPIEnumViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 51 · prototype

```
TSharedRef<FWebAPIEnumViewModel> FWebAPIEnumViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnum * InEnum,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357423)

<a id="sym-357442"></a>

## FWebAPIEnumViewModel::~FWebAPIEnumViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 52 · prototype

```
FWebAPIEnumViewModel::~FWebAPIEnumViewModel()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357443"></a>

## FWebAPIEnumViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 54 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIEnumViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357426)

<a id="sym-357444"></a>

## FWebAPIEnumViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 55 · prototype

```
bool FWebAPIEnumViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357427)

<a id="sym-357445"></a>

## FWebAPIEnumViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 56 · function

```
int32 FWebAPIEnumViewModel::GetIndex() const
```

AST · строки 56–56

```
56 Возвращает Index
```

<a id="sym-357446"></a>

## FWebAPIEnumViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 57 · function

```
const FName & FWebAPIEnumViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 57–57

```
57 Возвращает IWebAPIViewModel::NAME_Enum
```

<a id="sym-357447"></a>

## FWebAPIEnumViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 59 · prototype

```
bool FWebAPIEnumViewModel::GetShouldGenerate() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357428)

<a id="sym-357448"></a>

## FWebAPIEnumViewModel::GetValues

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 60 · function

```
const TArray<TSharedPtr<FWebAPIEnumValueViewModel>> & FWebAPIEnumViewModel::GetValues() const
```

Границы Ctags · строки 60–60

```
60 Возвращает Values
```

<a id="sym-357449"></a>

## FWebAPIEnumViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 63 · function

```
bool FWebAPIEnumViewModel::IsValid() const
```

Возвращает результат Enum.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Enum.IsValid()
```

<a id="sym-357450"></a>

## FWebAPIEnumViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 67 · prototype

```
FWebAPIEnumViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357451"></a>

## FWebAPIEnumViewModel::FWebAPIEnumViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 70 · function

```
FWebAPIEnumViewModel::FWebAPIEnumViewModel(FPrivateToken)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-357452"></a>

## FWebAPIEnumViewModel::FWebAPIEnumViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 71 · prototype

```
FWebAPIEnumViewModel::FWebAPIEnumViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIEnum * InEnum,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357424)

<a id="sym-357453"></a>

## FWebAPIEnumViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIEnumViewModel.h, строка 74 · prototype

```
void FWebAPIEnumViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357425)

<a id="sym-357454"></a>

## FWebAPIPropertyViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 19 · function

```
TSharedRef<FWebAPIPropertyViewModel> FWebAPIPropertyViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIProperty * InProperty,int32 InIndex)
```

AST · строки 19–25

```
21 Объявляет — TSharedRef<FWebAPIPropertyViewModel> ViewModel = MakeShared<FWebAPIPropertyViewModel>(FPrivateToken{}, InParentViewModel, InProperty, InIndex);
22 Вызывает ViewModel->Initialize()
24 Возвращает ViewModel
```

<a id="sym-357455"></a>

## FWebAPIPropertyViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 27 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIPropertyViewModel::GetParent()
```

AST · строки 27–30

```
29 Возвращает Model
```

<a id="sym-357456"></a>

## FWebAPIPropertyViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 32 · function

```
bool FWebAPIPropertyViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 32–39

```
34 Если (NestedModel.IsValid())
36   Возвращает NestedModel->GetChildren(OutChildren)
38 Возвращает false
```

<a id="sym-357457"></a>

## FWebAPIPropertyViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 41 · function

```
bool FWebAPIPropertyViewModel::HasCodeText() const
```

AST · строки 41–64

```
43 Если (!IsValid())
45   Возвращает IWebAPIViewModel::HasCodeText()
48 Если (Property->Type.HasTypeInfo())
50   Если (const UObject* PropertyModel = Property->Type.TypeInfo->GetModel())
52     Если (const UWebAPIModel* AsModel = Cast<UWebAPIModel>(PropertyModel))
54       Возвращает !AsModel->GeneratedCodeText.IsEmpty()
56     Иначе
56       Если (const UWebAPIEnum* AsEnum = Cast<UWebAPIEnum>(PropertyModel))
58         Возвращает !AsEnum->GeneratedCodeText.IsEmpty()
63 Возвращает false
```

<a id="sym-357458"></a>

## FWebAPIPropertyViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 66 · function

```
FText FWebAPIPropertyViewModel::GetCodeText() const
```

AST · строки 66–89

```
68 Если (!IsValid())
70   Возвращает IWebAPIViewModel::GetCodeText()
73 Если (Property->Type.HasTypeInfo())
75   Если (const UObject* PropertyModel = Property->Type.TypeInfo->GetModel())
77     Если (const UWebAPIModel* AsModel = Cast<UWebAPIModel>(PropertyModel))
79       Возвращает FText::FromString(AsModel->GeneratedCodeText)
81     Иначе
81       Если (const UWebAPIEnum* AsEnum = Cast<UWebAPIEnum>(PropertyModel))
83         Возвращает FText::FromString(AsEnum->GeneratedCodeText)
88 Возвращает IWebAPIViewModel::GetCodeText()
```

<a id="sym-357459"></a>

## FWebAPIPropertyViewModel::GetPinColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 91 · function

```
FSlateColor FWebAPIPropertyViewModel::GetPinColor() const
```

AST · строки 91–99

```
93 Если (Property.IsValid() && Property->Type.HasTypeInfo())
95   Возвращает Property->Type.TypeInfo->PinColor
98 Возвращает FSlateColor(FLinearColor(0,0,0))
```

<a id="sym-357460"></a>

## FWebAPIPropertyViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 101 · function

```
bool FWebAPIPropertyViewModel::IsArray() const
```

AST · строки 101–108

```
103 Если (Property.IsValid())
105   Возвращает Property->bIsArray
107 Возвращает false
```

<a id="sym-357461"></a>

## FWebAPIPropertyViewModel::FWebAPIPropertyViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 110 · function

```
FWebAPIPropertyViewModel::FWebAPIPropertyViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIProperty * InProperty,int32 InIndex)
```

AST · строки 110–115

```
111 Инициализирует — : Model(InParentViewModel) , Property(InProperty) , Index(InIndex)
114 Пустое тело функции.
```

<a id="sym-357462"></a>

## FWebAPIPropertyViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 117 · function

```
void FWebAPIPropertyViewModel::Initialize()
```

AST · строки 117–168

```
119 Объявляет — const FString Name = Property->Name.ToString();
120 Объявляет — const FString Description = Property->Description;
121 Объявляет — const FWebAPITypeNameVariant Type = Property->Type;
123 Если (Type.HasTypeInfo() && Type.TypeInfo->bIsNested)
125   Если (UObject* PropertyModel = Type.TypeInfo->GetModel())
127     Записывает в NestedModel значение UE::WebAPI::Details::CreateViewModel(SharedThis(this), PropertyModel)
131 Объявляет — FString DebugLabel;
132 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
133   Объявляет — bool bIsTypeResolved = true;
134   Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
136     Записывает в bIsTypeResolved значение Type.TypeInfo->GetModel() != nullptr
139   Если (!bIsTypeResolved)
141     Записывает в DebugLabel значение TEXT(" (Unresolved)")
145 Записывает в CachedLabel значение FText::Format(LOCTEXT("PropertyLabel", "{0}: {1}"), FText::FromString(Name), FText::FromString(Type.GetDisplayName() + (IsArray() ? TEXT("[]") : TEXT("")) + DebugLabel))
149 Объявляет — TArray<FText> TooltipArgs;
150 Вызывает TooltipArgs.Emplace(LOCTEXT("PropertyTooltip_Header", "Property").ToUpper())
151 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("PropertyTooltip_MemberName", "MemberName: {0}"), FText::FromString(Property->Name.ToMemberName())))
153 Если (!Description.IsEmpty())
155   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("PropertyTooltip_Description", "Description: {0}"), FText::FromString(Description)))
158 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("PropertyTooltip_JsonName", "JsonName: {0}"), FText::FromString(Property->Name.GetJsonName())))
159 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("PropertyTooltip_Type", "Type: {0}"), FText::FromString(Type.ToString())))
161 Объявляет — const FString DefaultValue = Property->GetDefaultValue();
162 Если (!DefaultValue.IsEmpty())
164   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("PropertyTooltip_DefaultValue", "Default: {0}"), FText::FromString(DefaultValue)))
167 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357463"></a>

## FWebAPIModelViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 170 · function

```
TSharedRef<FWebAPIModelViewModel> FWebAPIModelViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIModel * InModel,int32 InIndex)
```

AST · строки 170–176

```
172 Объявляет — TSharedRef<FWebAPIModelViewModel> ViewModel = MakeShared<FWebAPIModelViewModel>(FPrivateToken{}, InParentViewModel, InModel, InIndex);
173 Вызывает ViewModel->Initialize()
175 Возвращает ViewModel
```

<a id="sym-357464"></a>

## FWebAPIModelViewModel::FWebAPIModelViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 178 · function

```
FWebAPIModelViewModel::FWebAPIModelViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIModel * InModel,int32 InIndex)
```

AST · строки 178–184

```
179 Инициализирует — : Schema(InParentViewModel) , Model(InModel) , Index(InIndex)
183 Вызывает check(Model.IsValid())
```

<a id="sym-357465"></a>

## FWebAPIModelViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 186 · function

```
void FWebAPIModelViewModel::Initialize()
```

AST · строки 186–221

```
188 Вызывает Properties.Empty(Properties.Num())
189 Перебор — for(const TObjectPtr<UWebAPIProperty>& Property : Model->Properties)
191   Объявляет — TSharedRef<FWebAPIPropertyViewModel> PropertyViewModel = FWebAPIPropertyViewModel::Create(AsShared(), Property);
192   Вызывает Properties.Add(MoveTemp(PropertyViewModel))
195 Записывает в CachedLabel значение FText::FromString(Model->Name.GetDisplayName())
197 Объявляет — TArray<FText> TooltipArgs;
198 Если (Model->Name.HasTypeInfo() && Model->Name.TypeInfo.LoadSynchronous()->bIsNested)
200   Вызывает TooltipArgs.Emplace(LOCTEXT("NestedModelTooltip_Header", "Model (Nested)").ToUpper())
202 Иначе
204   Вызывает TooltipArgs.Emplace(LOCTEXT("ModelTooltip_Header", "Model").ToUpper())
207 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ModelTooltip_MemberName", "MemberName: {0}"), FText::FromString(Model->Name.ToMemberName())))
209 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
210   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ModelTooltip_FullName", "FullName: {0}"), FText::FromString(Model->Name.ToString())))
213 Если (!Model->Description.IsEmpty())
215   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ModelTooltip_Description", "Description: {0}"), FText::FromString(Model->Description)))
218 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ModelTooltip_JsonName", "JsonName: {0}"), FText::FromString(Model->Name.GetJsonName())))
220 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357466"></a>

## FWebAPIModelViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 223 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIModelViewModel::GetParent()
```

AST · строки 223–226

```
225 Возвращает Schema
```

<a id="sym-357467"></a>

## FWebAPIModelViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 228 · function

```
bool FWebAPIModelViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 228–232

```
230 Вызывает OutChildren.Append(Properties)
231 Возвращает !Properties.IsEmpty()
```

<a id="sym-357468"></a>

## FWebAPIModelViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 234 · function

```
bool FWebAPIModelViewModel::HasCodeText() const
```

AST · строки 234–237

```
236 Возвращает IsValid() && !Model->GeneratedCodeText.IsEmpty()
```

<a id="sym-357469"></a>

## FWebAPIModelViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 239 · function

```
FText FWebAPIModelViewModel::GetCodeText() const
```

AST · строки 239–247

```
241 Если (!IsValid())
243   Возвращает IWebAPIViewModel::GetCodeText()
246 Возвращает FText::FromString(Model->GeneratedCodeText)
```

<a id="sym-357470"></a>

## FWebAPIModelViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.cpp, строка 249 · function

```
bool FWebAPIModelViewModel::GetShouldGenerate() const
```

AST · строки 249–252

```
251 Возвращает Model.IsValid() && Model->bGenerate
```

<a id="sym-357471"></a>

## FWebAPIPropertyViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 16 · prototype

```
TSharedRef<FWebAPIPropertyViewModel> FWebAPIPropertyViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIProperty * InProperty,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357454)

<a id="sym-357472"></a>

## FWebAPIPropertyViewModel::~FWebAPIPropertyViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 17 · prototype

```
FWebAPIPropertyViewModel::~FWebAPIPropertyViewModel()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357473"></a>

## FWebAPIPropertyViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 19 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIPropertyViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357455)

<a id="sym-357474"></a>

## FWebAPIPropertyViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 20 · prototype

```
bool FWebAPIPropertyViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357456)

<a id="sym-357475"></a>

## FWebAPIPropertyViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 21 · function

```
int32 FWebAPIPropertyViewModel::GetIndex() const
```

AST · строки 21–21

```
21 Возвращает Index
```

<a id="sym-357476"></a>

## FWebAPIPropertyViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 22 · function

```
const FName & FWebAPIPropertyViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 22–22

```
22 Возвращает IWebAPIViewModel::NAME_Property
```

<a id="sym-357477"></a>

## FWebAPIPropertyViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 23 · prototype

```
bool FWebAPIPropertyViewModel::HasCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357457)

<a id="sym-357478"></a>

## FWebAPIPropertyViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 24 · prototype

```
FText FWebAPIPropertyViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357458)

<a id="sym-357479"></a>

## FWebAPIPropertyViewModel::GetModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 26 · function

```
const TSharedPtr<IWebAPIViewModel> & FWebAPIPropertyViewModel::GetModel() const
```

Границы Ctags · строки 26–26

```
26 Возвращает Model
```

<a id="sym-357480"></a>

## FWebAPIPropertyViewModel::GetPinColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 27 · prototype

```
FSlateColor FWebAPIPropertyViewModel::GetPinColor() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357459)

<a id="sym-357481"></a>

## FWebAPIPropertyViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 29 · prototype

```
bool FWebAPIPropertyViewModel::IsArray() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357460)

<a id="sym-357482"></a>

## FWebAPIPropertyViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 32 · function

```
bool FWebAPIPropertyViewModel::IsValid() const
```

Возвращает результат Property.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает Property.IsValid()
```

<a id="sym-357483"></a>

## FWebAPIPropertyViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 36 · prototype

```
FWebAPIPropertyViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357484"></a>

## FWebAPIPropertyViewModel::FWebAPIPropertyViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 39 · function

```
FWebAPIPropertyViewModel::FWebAPIPropertyViewModel(FPrivateToken)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-357485"></a>

## FWebAPIPropertyViewModel::FWebAPIPropertyViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 40 · prototype

```
FWebAPIPropertyViewModel::FWebAPIPropertyViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIProperty * InProperty,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357461)

<a id="sym-357486"></a>

## FWebAPIPropertyViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 43 · prototype

```
void FWebAPIPropertyViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357462)

<a id="sym-357487"></a>

## FWebAPIModelViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 60 · prototype

```
TSharedRef<FWebAPIModelViewModel> FWebAPIModelViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIModel * InModel,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357463)

<a id="sym-357488"></a>

## FWebAPIModelViewModel::~FWebAPIModelViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 61 · prototype

```
FWebAPIModelViewModel::~FWebAPIModelViewModel()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357489"></a>

## FWebAPIModelViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 63 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIModelViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357466)

<a id="sym-357490"></a>

## FWebAPIModelViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 64 · prototype

```
bool FWebAPIModelViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357467)

<a id="sym-357491"></a>

## FWebAPIModelViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 65 · function

```
int32 FWebAPIModelViewModel::GetIndex() const
```

AST · строки 65–65

```
65 Возвращает Index
```

<a id="sym-357492"></a>

## FWebAPIModelViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 66 · function

```
const FName & FWebAPIModelViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 66–66

```
66 Возвращает IWebAPIViewModel::NAME_Model
```

<a id="sym-357493"></a>

## FWebAPIModelViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 67 · prototype

```
bool FWebAPIModelViewModel::HasCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357468)

<a id="sym-357494"></a>

## FWebAPIModelViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 68 · prototype

```
FText FWebAPIModelViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357469)

<a id="sym-357495"></a>

## FWebAPIModelViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 70 · prototype

```
bool FWebAPIModelViewModel::GetShouldGenerate() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357470)

<a id="sym-357496"></a>

## FWebAPIModelViewModel::GetProperties

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 71 · function

```
const TArray<TSharedPtr<FWebAPIPropertyViewModel>> & FWebAPIModelViewModel::GetProperties() const
```

Границы Ctags · строки 71–71

```
71 Возвращает Properties
```

<a id="sym-357497"></a>

## FWebAPIModelViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 74 · function

```
bool FWebAPIModelViewModel::IsValid() const
```

Возвращает результат Model.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает Model.IsValid()
```

<a id="sym-357498"></a>

## FWebAPIModelViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 78 · prototype

```
FWebAPIModelViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357499"></a>

## FWebAPIModelViewModel::FWebAPIModelViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 81 · function

```
FWebAPIModelViewModel::FWebAPIModelViewModel(FPrivateToken)
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-357500"></a>

## FWebAPIModelViewModel::FWebAPIModelViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 82 · prototype

```
FWebAPIModelViewModel::FWebAPIModelViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIModel * InModel,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357464)

<a id="sym-357501"></a>

## FWebAPIModelViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIModelViewModel.h, строка 85 · prototype

```
void FWebAPIModelViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357465)

<a id="sym-357502"></a>

## FWebAPIOperationParameterViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 11 · function

```
TSharedRef<FWebAPIOperationParameterViewModel> FWebAPIOperationParameterViewModel::Create(const TSharedRef<FWebAPIOperationRequestViewModel> & InParentViewModel,UWebAPIOperationParameter * InParameter,int32 InIndex)
```

AST · строки 11–17

```
13 Объявляет — TSharedRef<FWebAPIOperationParameterViewModel> ViewModel = MakeShared<FWebAPIOperationParameterViewModel>(FPrivateToken{}, InParentViewModel, InParameter, InIndex);
14 Вызывает ViewModel->Initialize()
16 Возвращает ViewModel
```

<a id="sym-357503"></a>

## FWebAPIOperationParameterViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 19 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationParameterViewModel::GetParent()
```

AST · строки 19–22

```
21 Возвращает Request
```

<a id="sym-357504"></a>

## FWebAPIOperationParameterViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 24 · function

```
bool FWebAPIOperationParameterViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–27

```
26 Возвращает false
```

<a id="sym-357505"></a>

## FWebAPIOperationParameterViewModel::GetPinColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 29 · function

```
FSlateColor FWebAPIOperationParameterViewModel::GetPinColor() const
```

AST · строки 29–37

```
31 Если (Parameter.IsValid() && Parameter->Type.HasTypeInfo())
33   Возвращает Parameter->Type.TypeInfo->PinColor
36 Возвращает FSlateColor(FLinearColor(0,0,0))
```

<a id="sym-357506"></a>

## FWebAPIOperationParameterViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 39 · function

```
bool FWebAPIOperationParameterViewModel::IsArray() const
```

AST · строки 39–42

```
41 Возвращает Parameter.IsValid() && Parameter->bIsArray
```

<a id="sym-357507"></a>

## FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 44 · function

```
FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationRequestViewModel> & InParentViewModel,UWebAPIOperationParameter * InParameter,int32 InIndex)
```

AST · строки 44–49

```
45 Инициализирует — : Request(InParentViewModel) , Parameter(InParameter) , Index(InIndex)
48 Пустое тело функции.
```

<a id="sym-357508"></a>

## FWebAPIOperationParameterViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.cpp, строка 51 · function

```
void FWebAPIOperationParameterViewModel::Initialize()
```

AST · строки 51–95

```
53 Объявляет — const FWebAPINameVariant Name = Parameter->Name;
54 Объявляет — const FString Description = Parameter->Description;
55 Объявляет — const FWebAPITypeNameVariant Type = Parameter->Type;
57 Объявляет — FString DebugLabel;
58 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
59   Объявляет — bool bIsTypeResolved = true;
60   Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
62     Записывает в bIsTypeResolved значение Type.TypeInfo->GetModel() != nullptr
65   Если (!bIsTypeResolved)
67     Записывает в DebugLabel значение TEXT(" (Unresolved)")
71 Записывает в CachedLabel значение FText::Format(LOCTEXT("ParameterLabel", "{0}: {1}"), FText::FromString(Name.ToString()), FText::FromString(Type.GetDisplayName() + (IsArray() ? TEXT("[]") : TEXT("")) + DebugLabel))
75 Объявляет — TArray<FText> TooltipArgs;
76 Вызывает TooltipArgs.Emplace(LOCTEXT("ParameterTooltip_Header", "Property").ToUpper())
77 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_MemberName", "MemberName: {0}"), FText::FromString(Parameter->Name.ToMemberName())))
78 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Storage", "Storage: {0}"), FText::FromString(UE::WebAPI::WebAPIParameterStorage::ToString(Parameter->Storage))))
80 Если (!Description.IsEmpty())
82   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Description", "Description: {0}"), FText::FromString(Description)))
85 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_JsonName", "JsonName: {0}"), FText::FromString(Parameter->Name.GetJsonName())))
86 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Type", "Type: {0}"), FText::FromString(Type.ToString())))
88 Объявляет — const FString DefaultValue = Parameter->GetDefaultValue();
89 Если (!DefaultValue.IsEmpty())
91   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_DefaultValue", "Default: {0}"), FText::FromString(DefaultValue)))
94 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357509"></a>

## FWebAPIOperationParameterViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 21 · prototype

```
TSharedRef<FWebAPIOperationParameterViewModel> FWebAPIOperationParameterViewModel::Create(const TSharedRef<FWebAPIOperationRequestViewModel> & InParentViewModel,UWebAPIOperationParameter * InParameter,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357502)

<a id="sym-357510"></a>

## FWebAPIOperationParameterViewModel::~FWebAPIOperationParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 22 · prototype

```
FWebAPIOperationParameterViewModel::~FWebAPIOperationParameterViewModel()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357511"></a>

## FWebAPIOperationParameterViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 24 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationParameterViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357503)

<a id="sym-357512"></a>

## FWebAPIOperationParameterViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 25 · prototype

```
bool FWebAPIOperationParameterViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357504)

<a id="sym-357513"></a>

## FWebAPIOperationParameterViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 26 · function

```
int32 FWebAPIOperationParameterViewModel::GetIndex() const
```

AST · строки 26–26

```
26 Возвращает Index
```

<a id="sym-357514"></a>

## FWebAPIOperationParameterViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 27 · function

```
const FName & FWebAPIOperationParameterViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 27–27

```
27 Возвращает IWebAPIViewModel::NAME_OperationParameter
```

<a id="sym-357515"></a>

## FWebAPIOperationParameterViewModel::GetRequest

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 29 · function

```
const TSharedPtr<FWebAPIOperationRequestViewModel> & FWebAPIOperationParameterViewModel::GetRequest() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Request
```

<a id="sym-357516"></a>

## FWebAPIOperationParameterViewModel::GetPinColor

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 30 · prototype

```
FSlateColor FWebAPIOperationParameterViewModel::GetPinColor() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357505)

<a id="sym-357517"></a>

## FWebAPIOperationParameterViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 32 · prototype

```
bool FWebAPIOperationParameterViewModel::IsArray() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357506)

<a id="sym-357518"></a>

## FWebAPIOperationParameterViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 35 · function

```
bool FWebAPIOperationParameterViewModel::IsValid() const
```

Возвращает результат Parameter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает Parameter.IsValid()
```

<a id="sym-357519"></a>

## FWebAPIOperationParameterViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 39 · prototype

```
FWebAPIOperationParameterViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357520"></a>

## FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 42 · function

```
FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel(FPrivateToken)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-357521"></a>

## FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 43 · prototype

```
FWebAPIOperationParameterViewModel::FWebAPIOperationParameterViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationRequestViewModel> & InParentViewModel,UWebAPIOperationParameter * InParameter,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357507)

<a id="sym-357522"></a>

## FWebAPIOperationParameterViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationParameterViewModel.h, строка 46 · prototype

```
void FWebAPIOperationParameterViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357508)

<a id="sym-357523"></a>

## FWebAPIOperationRequestViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 13 · function

```
TSharedRef<FWebAPIOperationRequestViewModel> FWebAPIOperationRequestViewModel::Create(const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex)
```

AST · строки 13–19

```
15 Объявляет — TSharedRef<FWebAPIOperationRequestViewModel> ViewModel = MakeShared<FWebAPIOperationRequestViewModel>(FPrivateToken{}, InParentViewModel, InOperation, InIndex);
16 Вызывает ViewModel->Initialize()
18 Возвращает ViewModel
```

<a id="sym-357524"></a>

## FWebAPIOperationRequestViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 21 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationRequestViewModel::GetParent()
```

AST · строки 21–24

```
23 Возвращает Operation
```

<a id="sym-357525"></a>

## FWebAPIOperationRequestViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 26 · function

```
bool FWebAPIOperationRequestViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 26–34

```
28 Вызывает OutChildren.Append(Parameters)
29 Если (Body.IsValid())
31   Вызывает OutChildren.Add(Body)
33 Возвращает !Parameters.IsEmpty()
```

<a id="sym-357526"></a>

## FWebAPIOperationRequestViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 36 · function

```
bool FWebAPIOperationRequestViewModel::IsValid() const
```

AST · строки 36–42

```
38 Возвращает Algo::AllOf(Parameters, [](const TSharedPtr<FWebAPIOperationParameterViewModel>& InParameter) { return InParameter.IsValid(); })
```

<a id="sym-357527"></a>

## FWebAPIOperationRequestViewModel::IsValid::__anone987b8b10102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 39 · function

```
FWebAPIOperationRequestViewModel::IsValid::__anone987b8b10102(const TSharedPtr<FWebAPIOperationParameterViewModel>& InParameter)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — []
40 Возвращает InParameter.IsValid()
```

<a id="sym-357528"></a>

## FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 44 · function

```
FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex)
```

AST · строки 44–49

```
45 Инициализирует — : Operation(InParentViewModel) , OperationObject(InOperation) , Index(InIndex)
48 Пустое тело функции.
```

<a id="sym-357529"></a>

## FWebAPIOperationRequestViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.cpp, строка 51 · function

```
void FWebAPIOperationRequestViewModel::Initialize()
```

AST · строки 51–79

```
53 Вызывает Parameters.Empty(Parameters.Num())
55 Перебор — for(const TObjectPtr<UWebAPIOperationParameter>& Input : OperationObject->Request->Parameters)
57   Объявляет — TSharedRef<FWebAPIOperationParameterViewModel> ParameterViewModel = FWebAPIOperationParameterViewModel::Create(AsShared(), Input);
58   Вызывает Parameters.Add(MoveTemp(ParameterViewModel))
61 Записывает в CachedLabel значение FText::Format(LOCTEXT("RequestLabel", "{0}"), FText::FromString(TEXT("Request")))
63 Объявляет — TArray<FText> TooltipArgs;
65 Объявляет — const TObjectPtr<UWebAPIOperationRequest> Request = OperationObject->Request;
67 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
68   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("RequestTooltip_FullName", "FullName: {0}"), FText::FromString(Request->Name.ToString())))
71 Если (!Request->Description.IsEmpty())
73   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("RequestTooltip_Description", "Description: {0}"), FText::FromString(Request->Description)))
76 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("RequestTooltip_JsonName", "JsonName: {0}"), FText::FromString(Request->Name.GetJsonName())))
78 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357530"></a>

## FWebAPIOperationRequestViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 21 · prototype

```
TSharedRef<FWebAPIOperationRequestViewModel> FWebAPIOperationRequestViewModel::Create(const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357523)

<a id="sym-357531"></a>

## FWebAPIOperationRequestViewModel::~FWebAPIOperationRequestViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 22 · prototype

```
FWebAPIOperationRequestViewModel::~FWebAPIOperationRequestViewModel()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357532"></a>

## FWebAPIOperationRequestViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 24 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationRequestViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357524)

<a id="sym-357533"></a>

## FWebAPIOperationRequestViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 25 · prototype

```
bool FWebAPIOperationRequestViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357525)

<a id="sym-357534"></a>

## FWebAPIOperationRequestViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 26 · function

```
int32 FWebAPIOperationRequestViewModel::GetIndex() const
```

AST · строки 26–26

```
26 Возвращает Index
```

<a id="sym-357535"></a>

## FWebAPIOperationRequestViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 27 · function

```
const FName & FWebAPIOperationRequestViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 27–27

```
27 Возвращает IWebAPIViewModel::NAME_OperationRequest
```

<a id="sym-357536"></a>

## FWebAPIOperationRequestViewModel::GetParameters

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 28 · function

```
const TArray<TSharedPtr<FWebAPIOperationParameterViewModel>> & FWebAPIOperationRequestViewModel::GetParameters() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Parameters
```

<a id="sym-357537"></a>

## FWebAPIOperationRequestViewModel::HasBody

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 29 · function

```
bool FWebAPIOperationRequestViewModel::HasBody() const
```

Возвращает результат Body.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Body.IsValid()
```

<a id="sym-357538"></a>

## FWebAPIOperationRequestViewModel::GetBody

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 30 · function

```
const TSharedPtr<FWebAPIModelViewModel> & FWebAPIOperationRequestViewModel::GetBody() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Body
```

<a id="sym-357539"></a>

## FWebAPIOperationRequestViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 33 · prototype

```
bool FWebAPIOperationRequestViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357526)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-357540"></a>

## FWebAPIOperationRequestViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 37 · prototype

```
FWebAPIOperationRequestViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357541"></a>

## FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 40 · function

```
FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel(FPrivateToken)
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-357542"></a>

## FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 41 · prototype

```
FWebAPIOperationRequestViewModel::FWebAPIOperationRequestViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357528)

<a id="sym-357543"></a>

## FWebAPIOperationRequestViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationRequestViewModel.h, строка 44 · prototype

```
void FWebAPIOperationRequestViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357529)

<a id="sym-357544"></a>

## FWebAPIOperationResponseViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 10 · function

```
TSharedRef<FWebAPIOperationResponseViewModel> FWebAPIOperationResponseViewModel::Create(const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperationResponse * InResponse,int32 InIndex)
```

AST · строки 10–16

```
12 Объявляет — TSharedRef<FWebAPIOperationResponseViewModel> ViewModel = MakeShared<FWebAPIOperationResponseViewModel>(FPrivateToken{}, InParentViewModel, InResponse, InIndex);
13 Вызывает ViewModel->Initialize()
15 Возвращает ViewModel
```

<a id="sym-357545"></a>

## FWebAPIOperationResponseViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 18 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationResponseViewModel::GetParent()
```

AST · строки 18–21

```
20 Возвращает Operation
```

<a id="sym-357546"></a>

## FWebAPIOperationResponseViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 23 · function

```
bool FWebAPIOperationResponseViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–26

```
25 Возвращает false
```

<a id="sym-357547"></a>

## FWebAPIOperationResponseViewModel::GetDescription

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 28 · function

```
const FText & FWebAPIOperationResponseViewModel::GetDescription() const
```

Границы Ctags · строки 28–31

```
30 Возвращает CachedDescription
```

<a id="sym-357548"></a>

## FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 33 · function

```
FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperationResponse * InResponse,int32 InIndex)
```

AST · строки 33–38

```
34 Инициализирует — : Operation(InParentViewModel) , Response(InResponse) , Index(InIndex)
37 Пустое тело функции.
```

<a id="sym-357549"></a>

## FWebAPIOperationResponseViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.cpp, строка 40 · function

```
void FWebAPIOperationResponseViewModel::Initialize()
```

AST · строки 40–77

```
42 Объявляет — const uint32 ResponseCode = Response->Code;
44 Объявляет — const FWebAPITypeNameVariant Name = Response->Name;
45 Объявляет — const FWebAPITypeNameVariant Type = Response->Type;
47 Если (ResponseCode > 0)
49   Записывает в CachedLabel значение FText::Format(LOCTEXT("ResponseLabel", "Response Code: {0}"), ResponseCode)
52 Иначе
54   Записывает в CachedLabel значение LOCTEXT("ResponseLabel_Default", "Response Code: Default")
58 Если (Response->Properties.IsEmpty() && !Response->Description.IsEmpty())
60   Записывает в CachedDescription значение FText::FromString(Response->Description)
63 Объявляет — TArray<FText> TooltipArgs;
65 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
66   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ResponseTooltip_FullName", "FullName: {0}"), FText::FromString(Response->Name.ToString())))
69 Если (!Response->Description.IsEmpty())
71   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ResponseTooltip_Description", "Description: {0}"), FText::FromString(Response->Description)))
74 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ResponseTooltip_JsonName", "JsonName: {0}"), FText::FromString(Response->Name.GetJsonName())))
76 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357550"></a>

## FWebAPIOperationResponseViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 17 · prototype

```
TSharedRef<FWebAPIOperationResponseViewModel> FWebAPIOperationResponseViewModel::Create(const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperationResponse * InResponse,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357544)

<a id="sym-357551"></a>

## FWebAPIOperationResponseViewModel::~FWebAPIOperationResponseViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 18 · prototype

```
FWebAPIOperationResponseViewModel::~FWebAPIOperationResponseViewModel()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357552"></a>

## FWebAPIOperationResponseViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 20 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationResponseViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357545)

<a id="sym-357553"></a>

## FWebAPIOperationResponseViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 21 · prototype

```
bool FWebAPIOperationResponseViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357546)

<a id="sym-357554"></a>

## FWebAPIOperationResponseViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 22 · function

```
int32 FWebAPIOperationResponseViewModel::GetIndex() const
```

AST · строки 22–22

```
22 Возвращает Index
```

<a id="sym-357555"></a>

## FWebAPIOperationResponseViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 23 · function

```
const FName & FWebAPIOperationResponseViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 23–23

```
23 Возвращает IWebAPIViewModel::NAME_OperationResponse
```

<a id="sym-357556"></a>

## FWebAPIOperationResponseViewModel::GetDescription

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 25 · prototype

```
const FText & FWebAPIOperationResponseViewModel::GetDescription() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357547)

<a id="sym-357557"></a>

## FWebAPIOperationResponseViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 28 · function

```
bool FWebAPIOperationResponseViewModel::IsValid() const
```

Возвращает результат Response.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Response.IsValid()
```

<a id="sym-357558"></a>

## FWebAPIOperationResponseViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 32 · prototype

```
FWebAPIOperationResponseViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357559"></a>

## FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 35 · function

```
FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel(FPrivateToken)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-357560"></a>

## FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 36 · prototype

```
FWebAPIOperationResponseViewModel::FWebAPIOperationResponseViewModel(FPrivateToken,const TSharedRef<FWebAPIOperationViewModel> & InParentViewModel,UWebAPIOperationResponse * InResponse,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357548)

<a id="sym-357561"></a>

## FWebAPIOperationResponseViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationResponseViewModel.h, строка 39 · prototype

```
void FWebAPIOperationResponseViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357549)

<a id="sym-357562"></a>

## FWebAPIOperationViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 13 · function

```
TSharedRef<FWebAPIOperationViewModel> FWebAPIOperationViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex)
```

AST · строки 13–19

```
15 Объявляет — TSharedRef<FWebAPIOperationViewModel> ViewModel = MakeShared<FWebAPIOperationViewModel>(FPrivateToken{}, InParentViewModel, InOperation, InIndex);
16 Вызывает ViewModel->Initialize()
18 Возвращает ViewModel
```

<a id="sym-357563"></a>

## FWebAPIOperationViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 21 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationViewModel::GetParent()
```

AST · строки 21–24

```
23 Возвращает Service
```

<a id="sym-357564"></a>

## FWebAPIOperationViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 26 · function

```
bool FWebAPIOperationViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 26–31

```
28 Вызывает OutChildren.Append(Requests)
29 Вызывает OutChildren.Append(Responses)
30 Возвращает !Requests.IsEmpty() || !Responses.IsEmpty()
```

<a id="sym-357565"></a>

## FWebAPIOperationViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 33 · function

```
bool FWebAPIOperationViewModel::HasCodeText() const
```

AST · строки 33–36

```
35 Возвращает IsValid() && !Operation->GeneratedCodeText.IsEmpty()
```

<a id="sym-357566"></a>

## FWebAPIOperationViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 38 · function

```
FText FWebAPIOperationViewModel::GetCodeText() const
```

AST · строки 38–46

```
40 Если (!IsValid())
42   Возвращает IWebAPIViewModel::GetCodeText()
45 Возвращает FText::FromString(Operation->GeneratedCodeText)
```

<a id="sym-357567"></a>

## FWebAPIOperationViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 48 · function

```
bool FWebAPIOperationViewModel::GetShouldGenerate(bool bInherit) const
```

AST · строки 48–64

```
50 Если (Operation.IsValid())
52   Объявляет — bool bParentShouldGenerate = true;
53   Если (const TSharedPtr<FWebAPIServiceViewModel> ParentService = StaticCastSharedPtr<FWebAPIServiceViewModel>(Service))
55     Записывает в bParentShouldGenerate значение ParentService->GetShouldGenerate()
58   Возвращает bInherit ? Operation->bGenerate && bParentShouldGenerate : Operation->bGenerate
63 Возвращает false
```

<a id="sym-357568"></a>

## FWebAPIOperationViewModel::SetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 66 · function

```
void FWebAPIOperationViewModel::SetShouldGenerate(bool bInShouldGenerate) const
```

AST · строки 66–74

```
68 Если (Operation.IsValid())
70   Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyOperationGenerate", "Modify operation generate flag"));
71   Вызывает Operation->Modify()
72   Записывает в Operation->bGenerate значение bInShouldGenerate
```

<a id="sym-357569"></a>

## FWebAPIOperationViewModel::GetService

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 76 · function

```
TSharedPtr<FWebAPIServiceViewModel> FWebAPIOperationViewModel::GetService() const
```

AST · строки 76–79

```
78 Возвращает StaticCastSharedPtr<FWebAPIServiceViewModel>(Service)
```

<a id="sym-357570"></a>

## FWebAPIOperationViewModel::FWebAPIOperationViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 81 · function

```
FWebAPIOperationViewModel::FWebAPIOperationViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex)
```

AST · строки 81–86

```
82 Инициализирует — : Service(InParentViewModel) , Operation(InOperation) , Index(InIndex)
85 Пустое тело функции.
```

<a id="sym-357571"></a>

## FWebAPIOperationViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 88 · function

```
void FWebAPIOperationViewModel::Initialize()
```

AST · строки 88–153

```
90 Вызывает Requests.Empty(Requests.Num())
91 Вызывает Responses.Empty(Responses.Num())
94 Объявляет — TSharedRef<FWebAPIOperationRequestViewModel> RequestViewModel = FWebAPIOperationRequestViewModel::Create(AsShared(), Operation.Get());
95 Вызывает Requests.Add(MoveTemp(RequestViewModel))
97 Перебор — for(const TObjectPtr<UWebAPIOperationResponse>& Response : Operation->Responses)
99   Объявляет — TSharedRef<FWebAPIOperationResponseViewModel> ResponseViewModel = FWebAPIOperationResponseViewModel::Create(AsShared(), Response);
100   Вызывает Responses.Add(MoveTemp(ResponseViewModel))
103 Вызывает Requests.Sort([](const TSharedPtr<FWebAPIOperationRequestViewModel>& Lhs, const TSharedPtr<FWebAPIOperationRequestViewModel>& Rhs) { return Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString(); })
108 Вызывает Responses.Sort([](const TSharedPtr<FWebAPIOperationResponseViewModel>& Lhs, const TSharedPtr<FWebAPIOperationResponseViewModel>& Rhs) { return Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString(); })
113 Объявляет — const FString Name = Operation->Name.GetDisplayName();
114 Записывает в CachedLabel значение FText::Format(LOCTEXT("OperationLabel", "{0}"), FText::FromString(Name))
117 Объявляет — FString VerbStr = Operation->Verb;
118 Вызывает VerbStr.ToUpperInline()
119 Записывает в VerbLabel значение FText::FromString(VerbStr)
122 Объявляет — const FString PathStr = Operation->Path;
123 Записывает в PathLabel значение FText::FromString(PathStr)
127 Объявляет — const FTextFormat TextFormat(PathLabel);
129 Объявляет — TArray<FString> PathFormatArgNames;
130 Вызывает TextFormat.GetFormatArgumentNames(PathFormatArgNames)
132 Объявляет — FFormatNamedArguments PathFormatArgs;
133 Перебор — for(const FString& ArgName : PathFormatArgNames)
135   Вызывает PathFormatArgs.Add(ArgName, FText::FromString(FString::Printf(TEXT("<RichTextBlock.BoldHighlight>{%s}</>"), *ArgName)))
138 Записывает в RichPathLabel значение FText::Format(TextFormat, PathFormatArgs)
141 Объявляет — TArray<FText> TooltipArgs;
143 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
144   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("OperationTooltip_FullName", "FullName: {0}"), FText::FromString(Operation->Name.ToString())))
147 Если (!Operation->Description.IsEmpty())
149   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("OperationTooltip_Description", "Description: {0}"), FText::FromString(Operation->Description)))
152 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357572"></a>

## FWebAPIOperationViewModel::Initialize::__anon06648ce80102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 104 · function

```
FWebAPIOperationViewModel::Initialize::__anon06648ce80102(const TSharedPtr<FWebAPIOperationRequestViewModel>& Lhs, const TSharedPtr<FWebAPIOperationRequestViewModel>& Rhs)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — []
105 Возвращает Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString()
```

<a id="sym-357573"></a>

## FWebAPIOperationViewModel::Initialize::__anon06648ce80202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.cpp, строка 109 · function

```
FWebAPIOperationViewModel::Initialize::__anon06648ce80202(const TSharedPtr<FWebAPIOperationResponseViewModel>& Lhs, const TSharedPtr<FWebAPIOperationResponseViewModel>& Rhs)
```

Лямбда AST · строки 109–111

```
108 Захват лямбды — []
110 Возвращает Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString()
```

<a id="sym-357574"></a>

## FWebAPIOperationViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 17 · prototype

```
TSharedRef<FWebAPIOperationViewModel> FWebAPIOperationViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357562)

<a id="sym-357575"></a>

## FWebAPIOperationViewModel::~FWebAPIOperationViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 18 · prototype

```
FWebAPIOperationViewModel::~FWebAPIOperationViewModel()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357576"></a>

## FWebAPIOperationViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 20 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIOperationViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357563)

<a id="sym-357577"></a>

## FWebAPIOperationViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 21 · prototype

```
bool FWebAPIOperationViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357564)

<a id="sym-357578"></a>

## FWebAPIOperationViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 22 · function

```
int32 FWebAPIOperationViewModel::GetIndex() const
```

AST · строки 22–22

```
22 Возвращает Index
```

<a id="sym-357579"></a>

## FWebAPIOperationViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 23 · function

```
const FName & FWebAPIOperationViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 23–23

```
23 Возвращает IWebAPIViewModel::NAME_Operation
```

<a id="sym-357580"></a>

## FWebAPIOperationViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 24 · prototype

```
bool FWebAPIOperationViewModel::HasCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357565)

<a id="sym-357581"></a>

## FWebAPIOperationViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 25 · prototype

```
FText FWebAPIOperationViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357566)

<a id="sym-357582"></a>

## FWebAPIOperationViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 27 · prototype

```
bool FWebAPIOperationViewModel::GetShouldGenerate(bool bInherit=true) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357567)

<a id="sym-357583"></a>

## FWebAPIOperationViewModel::SetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 28 · prototype

```
void FWebAPIOperationViewModel::SetShouldGenerate(bool bInShouldGenerate) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357568)

<a id="sym-357584"></a>

## FWebAPIOperationViewModel::GetService

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 29 · prototype

```
TSharedPtr<FWebAPIServiceViewModel> FWebAPIOperationViewModel::GetService() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357569)

<a id="sym-357585"></a>

## FWebAPIOperationViewModel::GetVerb

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 30 · function

```
const FText & FWebAPIOperationViewModel::GetVerb() const
```

Границы Ctags · строки 30–30

```
30 Возвращает VerbLabel
```

<a id="sym-357586"></a>

## FWebAPIOperationViewModel::GetPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 31 · function

```
const FText & FWebAPIOperationViewModel::GetPath() const
```

Границы Ctags · строки 31–31

```
31 Возвращает PathLabel
```

<a id="sym-357587"></a>

## FWebAPIOperationViewModel::GetRichPath

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 32 · function

```
const FText & FWebAPIOperationViewModel::GetRichPath() const
```

Границы Ctags · строки 32–32

```
32 Возвращает RichPathLabel
```

<a id="sym-357588"></a>

## FWebAPIOperationViewModel::GetRequests

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 33 · function

```
const TArray<TSharedPtr<FWebAPIOperationRequestViewModel>> & FWebAPIOperationViewModel::GetRequests() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Requests
```

<a id="sym-357589"></a>

## FWebAPIOperationViewModel::GetResponses

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 34 · function

```
const TArray<TSharedPtr<FWebAPIOperationResponseViewModel>> & FWebAPIOperationViewModel::GetResponses() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Responses
```

<a id="sym-357590"></a>

## FWebAPIOperationViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 37 · function

```
bool FWebAPIOperationViewModel::IsValid() const
```

Возвращает результат Operation.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Operation.IsValid()
```

<a id="sym-357591"></a>

## FWebAPIOperationViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 41 · prototype

```
FWebAPIOperationViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357592"></a>

## FWebAPIOperationViewModel::FWebAPIOperationViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 44 · function

```
FWebAPIOperationViewModel::FWebAPIOperationViewModel(FPrivateToken)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-357593"></a>

## FWebAPIOperationViewModel::FWebAPIOperationViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 45 · prototype

```
FWebAPIOperationViewModel::FWebAPIOperationViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIOperation * InOperation,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357570)

<a id="sym-357594"></a>

## FWebAPIOperationViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIOperationViewModel.h, строка 48 · prototype

```
void FWebAPIOperationViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357571)

<a id="sym-357595"></a>

## FWebAPIParameterViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 17 · function

```
TSharedRef<FWebAPIParameterViewModel> FWebAPIParameterViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIParameter * InParameter,int32 InIndex)
```

AST · строки 17–23

```
19 Объявляет — TSharedRef<FWebAPIParameterViewModel> ViewModel = MakeShared<FWebAPIParameterViewModel>(FPrivateToken{}, InParentViewModel, InParameter, InIndex);
20 Вызывает ViewModel->Initialize()
22 Возвращает ViewModel
```

<a id="sym-357596"></a>

## FWebAPIParameterViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 25 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIParameterViewModel::GetParent()
```

AST · строки 25–28

```
27 Возвращает Schema
```

<a id="sym-357597"></a>

## FWebAPIParameterViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 30 · function

```
bool FWebAPIParameterViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 30–43

```
32 Если (Property.IsValid())
34   Вызывает OutChildren.Add(Property)
37 Если (NestedModel.IsValid())
39   Вызывает NestedModel->GetChildren(OutChildren)
42 Возвращает Property.IsValid() || NestedModel.IsValid()
```

<a id="sym-357598"></a>

## FWebAPIParameterViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 45 · function

```
bool FWebAPIParameterViewModel::HasCodeText() const
```

AST · строки 45–48

```
47 Возвращает IsValid() && !Parameter->GeneratedCodeText.IsEmpty()
```

<a id="sym-357599"></a>

## FWebAPIParameterViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 50 · function

```
FText FWebAPIParameterViewModel::GetCodeText() const
```

AST · строки 50–58

```
52 Если (!IsValid())
54   Возвращает IWebAPIViewModel::GetCodeText()
57 Возвращает FText::FromString(Parameter->GeneratedCodeText)
```

<a id="sym-357600"></a>

## FWebAPIParameterViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 60 · function

```
bool FWebAPIParameterViewModel::GetShouldGenerate() const
```

AST · строки 60–63

```
62 Возвращает Parameter.IsValid() && Parameter->bGenerate
```

<a id="sym-357601"></a>

## FWebAPIParameterViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 65 · function

```
bool FWebAPIParameterViewModel::IsArray() const
```

AST · строки 65–68

```
67 Возвращает Parameter.IsValid() && Parameter->bIsArray
```

<a id="sym-357602"></a>

## FWebAPIParameterViewModel::FWebAPIParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 70 · function

```
FWebAPIParameterViewModel::FWebAPIParameterViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIParameter * InParameter,int32 InIndex)
```

AST · строки 70–75

```
71 Инициализирует — : Schema(InParentViewModel) , Parameter(InParameter) , Index(InIndex)
74 Пустое тело функции.
```

<a id="sym-357603"></a>

## FWebAPIParameterViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.cpp, строка 77 · function

```
void FWebAPIParameterViewModel::Initialize()
```

AST · строки 77–111

```
79 Объявляет — const FString Name = Parameter->Name.ToString();
80 Объявляет — const FString Description = Parameter->Description;
81 Объявляет — const FWebAPITypeNameVariant Type = Parameter->Type;
83 Если (Parameter->Property)
85   Записывает в Property значение FWebAPIPropertyViewModel::Create(AsShared(), Parameter->Property)
88 Если (Type.HasTypeInfo() && Type.TypeInfo->bIsNested)
90   Записывает в NestedModel значение UE::WebAPI::Details::CreateViewModel<FWebAPIParameterViewModel, IWebAPIViewModel>(SharedThis(this), Type.TypeInfo->GetModel())
93 Записывает в CachedLabel значение FText::FromString(Parameter->Name.GetDisplayName())
95 Объявляет — TArray<FText> TooltipArgs;
96 Вызывает TooltipArgs.Emplace(LOCTEXT("ParameterTooltip_Header", "Parameter").ToUpper())
97 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Storage", "Storage: {0}"), FText::FromString(UE::WebAPI::WebAPIParameterStorage::ToString(Parameter->Storage))))
99 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
100   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_FullName", "FullName: {0}"), FText::FromString(Parameter->Name.ToString())))
103 Если (!Parameter->Description.IsEmpty())
105   Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Description", "Description: {0}"), FText::FromString(Parameter->Description)))
108 Вызывает TooltipArgs.Emplace(FText::Format(LOCTEXT("ParameterTooltip_Type", "Type: {0}"), FText::FromString(Parameter->Type.ToString())))
110 Записывает в CachedTooltip значение FText::Join(FText::FromString(TEXT("\n")), TooltipArgs)
```

<a id="sym-357604"></a>

## FWebAPIParameterViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 20 · prototype

```
TSharedRef<FWebAPIParameterViewModel> FWebAPIParameterViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIParameter * InParameter,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357595)

<a id="sym-357605"></a>

## FWebAPIParameterViewModel::~FWebAPIParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 21 · prototype

```
FWebAPIParameterViewModel::~FWebAPIParameterViewModel()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357606"></a>

## FWebAPIParameterViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 23 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPIParameterViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357596)

<a id="sym-357607"></a>

## FWebAPIParameterViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 24 · prototype

```
bool FWebAPIParameterViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357597)

<a id="sym-357608"></a>

## FWebAPIParameterViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 25 · function

```
int32 FWebAPIParameterViewModel::GetIndex() const
```

AST · строки 25–25

```
25 Возвращает Index
```

<a id="sym-357609"></a>

## FWebAPIParameterViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 26 · function

```
const FName & FWebAPIParameterViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 26–26

```
26 Возвращает IWebAPIViewModel::NAME_Parameter
```

<a id="sym-357610"></a>

## FWebAPIParameterViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 27 · prototype

```
bool FWebAPIParameterViewModel::HasCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357598)

<a id="sym-357611"></a>

## FWebAPIParameterViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 28 · prototype

```
FText FWebAPIParameterViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357599)

<a id="sym-357612"></a>

## FWebAPIParameterViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 30 · prototype

```
bool FWebAPIParameterViewModel::GetShouldGenerate() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357600)

<a id="sym-357613"></a>

## FWebAPIParameterViewModel::GetProperty

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 31 · function

```
const TSharedPtr<FWebAPIPropertyViewModel> & FWebAPIParameterViewModel::GetProperty() const
```

Границы Ctags · строки 31–31

```
31 Возвращает Property
```

<a id="sym-357614"></a>

## FWebAPIParameterViewModel::IsArray

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 33 · prototype

```
bool FWebAPIParameterViewModel::IsArray() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357601)

<a id="sym-357615"></a>

## FWebAPIParameterViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 36 · function

```
bool FWebAPIParameterViewModel::IsValid() const
```

Возвращает результат Parameter.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Parameter.IsValid()
```

<a id="sym-357616"></a>

## FWebAPIParameterViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 40 · prototype

```
FWebAPIParameterViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357617"></a>

## FWebAPIParameterViewModel::FWebAPIParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 43 · function

```
FWebAPIParameterViewModel::FWebAPIParameterViewModel(FPrivateToken)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-357618"></a>

## FWebAPIParameterViewModel::FWebAPIParameterViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 44 · prototype

```
FWebAPIParameterViewModel::FWebAPIParameterViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIParameter * InParameter,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357602)

<a id="sym-357619"></a>

## FWebAPIParameterViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIParameterViewModel.h, строка 47 · prototype

```
void FWebAPIParameterViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357603)

<a id="sym-357620"></a>

## FWebAPIServiceViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 12 · function

```
TSharedRef<FWebAPIServiceViewModel> FWebAPIServiceViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIService * InService,int32 InIndex)
```

AST · строки 12–18

```
14 Объявляет — TSharedRef<FWebAPIServiceViewModel> ViewModel = MakeShared<FWebAPIServiceViewModel>(FPrivateToken{}, InParentViewModel, InService, InIndex);
15 Вызывает ViewModel->Initialize()
17 Возвращает ViewModel
```

<a id="sym-357621"></a>

## FWebAPIServiceViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 20 · function

```
bool FWebAPIServiceViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 20–24

```
22 Вызывает OutChildren.Append(Operations)
23 Возвращает !Operations.IsEmpty()
```

<a id="sym-357622"></a>

## FWebAPIServiceViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 26 · function

```
bool FWebAPIServiceViewModel::GetShouldGenerate() const
```

AST · строки 26–34

```
28 Если (Service.IsValid())
30   Возвращает Service->bGenerate
33 Возвращает false
```

<a id="sym-357623"></a>

## FWebAPIServiceViewModel::SetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 36 · function

```
void FWebAPIServiceViewModel::SetShouldGenerate(bool bInShouldGenerate) const
```

AST · строки 36–44

```
38 Если (Service.IsValid())
40   Объявляет — FScopedTransaction Transaction(LOCTEXT("ModifyServiceGenerate", "Modify service generate flag"));
41   Вызывает Service->Modify()
42   Записывает в Service->bGenerate значение bInShouldGenerate
```

<a id="sym-357624"></a>

## FWebAPIServiceViewModel::FWebAPIServiceViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 46 · function

```
FWebAPIServiceViewModel::FWebAPIServiceViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIService * InService,int32 InIndex)
```

AST · строки 46–51

```
47 Инициализирует — : Service(InService) , Index(InIndex)
50 Вызывает check(Service.IsValid())
```

<a id="sym-357625"></a>

## FWebAPIServiceViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 53 · function

```
void FWebAPIServiceViewModel::Initialize()
```

AST · строки 53–68

```
55 Вызывает Operations.Empty(Operations.Num())
56 Перебор — for(TObjectPtr<UWebAPIOperation>& Operation : Service->Operations)
58   Объявляет — TSharedRef<FWebAPIOperationViewModel> OperationViewModel = FWebAPIOperationViewModel::Create(AsShared(), Operation);
59   Вызывает Operations.Add(MoveTemp(OperationViewModel))
62 Вызывает Operations.Sort([](const TSharedPtr<FWebAPIOperationViewModel>& Lhs, const TSharedPtr<FWebAPIOperationViewModel>& Rhs) { return Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString(); })
67 Записывает в CachedLabel значение FText::FromString(Service->Name.GetDisplayName())
```

<a id="sym-357626"></a>

## FWebAPIServiceViewModel::Initialize::__anon9a23dea80102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.cpp, строка 63 · function

```
FWebAPIServiceViewModel::Initialize::__anon9a23dea80102(const TSharedPtr<FWebAPIOperationViewModel>& Lhs, const TSharedPtr<FWebAPIOperationViewModel>& Rhs)
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — []
64 Возвращает Lhs->GetLabel().ToString() < Rhs->GetLabel().ToString()
```

<a id="sym-357627"></a>

## FWebAPIServiceViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 15 · prototype

```
TSharedRef<FWebAPIServiceViewModel> FWebAPIServiceViewModel::Create(const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIService * InService,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357620)

<a id="sym-357628"></a>

## FWebAPIServiceViewModel::~FWebAPIServiceViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 16 · prototype

```
FWebAPIServiceViewModel::~FWebAPIServiceViewModel()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357629"></a>

## FWebAPIServiceViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 18 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIServiceViewModel::GetParent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 18–18

```
18 Возвращает nullptr
```

<a id="sym-357630"></a>

## FWebAPIServiceViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 19 · prototype

```
bool FWebAPIServiceViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357621)

<a id="sym-357631"></a>

## FWebAPIServiceViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 20 · function

```
int32 FWebAPIServiceViewModel::GetIndex() const
```

AST · строки 20–20

```
20 Возвращает Index
```

<a id="sym-357632"></a>

## FWebAPIServiceViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 21 · function

```
const FName & FWebAPIServiceViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 21–21

```
21 Возвращает IWebAPIViewModel::NAME_Service
```

<a id="sym-357633"></a>

## FWebAPIServiceViewModel::GetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 23 · prototype

```
bool FWebAPIServiceViewModel::GetShouldGenerate() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357622)

<a id="sym-357634"></a>

## FWebAPIServiceViewModel::SetShouldGenerate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 24 · prototype

```
void FWebAPIServiceViewModel::SetShouldGenerate(bool bInShouldGenerate) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357623)

<a id="sym-357635"></a>

## FWebAPIServiceViewModel::GetOperations

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 25 · function

```
const TArray<TSharedPtr<FWebAPIOperationViewModel>> & FWebAPIServiceViewModel::GetOperations() const
```

Границы Ctags · строки 25–25

```
25 Возвращает Operations
```

<a id="sym-357636"></a>

## FWebAPIServiceViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 28 · function

```
bool FWebAPIServiceViewModel::IsValid() const
```

Возвращает результат Service.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает Service.IsValid()
```

<a id="sym-357637"></a>

## FWebAPIServiceViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 32 · prototype

```
FWebAPIServiceViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357638"></a>

## FWebAPIServiceViewModel::FWebAPIServiceViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 35 · function

```
FWebAPIServiceViewModel::FWebAPIServiceViewModel(FPrivateToken)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-357639"></a>

## FWebAPIServiceViewModel::FWebAPIServiceViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 36 · prototype

```
FWebAPIServiceViewModel::FWebAPIServiceViewModel(FPrivateToken,const TSharedRef<IWebAPIViewModel> & InParentViewModel,UWebAPIService * InService,int32 InIndex=-1)
```

[Разбор связанной реализации](symbols-0358.md#sym-357624)

<a id="sym-357640"></a>

## FWebAPIServiceViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIServiceViewModel.h, строка 39 · prototype

```
void FWebAPIServiceViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357625)

<a id="sym-357641"></a>

## IWebAPIViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 32 · function

```
FText IWebAPIViewModel::GetCodeText() const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FText::GetEmpty()
```

<a id="sym-357642"></a>

## FWebAPIDefinitionViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 37 · function

```
TSharedRef<FWebAPIDefinitionViewModel> FWebAPIDefinitionViewModel::Create(UWebAPIDefinition * InDefinition)
```

AST · строки 37–43

```
39 Объявляет — TSharedRef<FWebAPIDefinitionViewModel> ViewModel = MakeShared<FWebAPIDefinitionViewModel>(FPrivateToken{}, InDefinition);
40 Вызывает ViewModel->Initialize()
42 Возвращает ViewModel
```

<a id="sym-357643"></a>

## FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 45 · function

```
FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel(FPrivateToken,UWebAPIDefinition * InDefinition)
```

AST · строки 45–49

```
46 Инициализирует — : Definition(InDefinition)
48 Вызывает check(Definition.IsValid())
```

<a id="sym-357644"></a>

## FWebAPIDefinitionViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 51 · function

```
bool FWebAPIDefinitionViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 51–55

```
53 Вызывает OutChildren.Add(Schema)
54 Возвращает true
```

<a id="sym-357645"></a>

## FWebAPIDefinitionViewModel::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 57 · function

```
void FWebAPIDefinitionViewModel::Refresh()
```

Передаёт управление Schema->Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает Schema->Refresh()
```

<a id="sym-357646"></a>

## FWebAPIDefinitionViewModel::IsSameDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 62 · function

```
bool FWebAPIDefinitionViewModel::IsSameDefinition(UObject * InObject) const
```

AST · строки 62–70

```
64 Если (InObject && IsValid())
66   Возвращает InObject == Definition.Get()
69 Возвращает false
```

<a id="sym-357647"></a>

## FWebAPIDefinitionViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 72 · function

```
bool FWebAPIDefinitionViewModel::IsValid() const
```

Возвращает результат Definition.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Definition.IsValid()
```

<a id="sym-357648"></a>

## FWebAPIDefinitionViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 77 · function

```
void FWebAPIDefinitionViewModel::Initialize()
```

AST · строки 77–81

```
79 Записывает в Schema значение FWebAPISchemaViewModel::Create(AsShared(), Definition->GetWebAPISchema())
80 Записывает в CachedLabel значение FText::GetEmpty()
```

<a id="sym-357649"></a>

## FWebAPISchemaViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 83 · function

```
TSharedRef<FWebAPISchemaViewModel> FWebAPISchemaViewModel::Create(const TSharedRef<FWebAPIDefinitionViewModel> & InParentViewModel,UWebAPISchema * InSchema)
```

AST · строки 83–89

```
85 Объявляет — TSharedRef<FWebAPISchemaViewModel> ViewModel = MakeShared<FWebAPISchemaViewModel>(FPrivateToken{}, InParentViewModel, InSchema);
86 Вызывает ViewModel->Initialize()
88 Возвращает ViewModel
```

<a id="sym-357650"></a>

## FWebAPISchemaViewModel::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 91 · function

```
void FWebAPISchemaViewModel::Refresh()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Initialize()
```

<a id="sym-357651"></a>

## FWebAPISchemaViewModel::FWebAPISchemaViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 96 · function

```
FWebAPISchemaViewModel::FWebAPISchemaViewModel(FPrivateToken,const TSharedRef<FWebAPIDefinitionViewModel> & InParentViewModel,UWebAPISchema * InSchema)
```

AST · строки 96–101

```
97 Инициализирует — : Definition(InParentViewModel) , Schema(InSchema)
100 Вызывает check(Schema.IsValid())
```

<a id="sym-357652"></a>

## FWebAPISchemaViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 103 · function

```
void FWebAPISchemaViewModel::Initialize()
```

AST · строки 103–151

```
105 Вызывает Services.Empty(Services.Num())
106 Перебор — for(TTuple<FString, TObjectPtr<UWebAPIService>>& Service : Schema->Services)
108   Объявляет — TSharedRef<FWebAPIServiceViewModel> ServiceViewModel = FWebAPIServiceViewModel::Create(AsShared(), Service.Value);
109   Вызывает Services.Add(MoveTemp(ServiceViewModel))
112 Объявляет — TArray<TObjectPtr<UWebAPIModelBase>> SourceModels = Schema->Models;
113 Вызывает Algo::SortBy(SourceModels, [](const TObjectPtr<UWebAPIModelBase>& InModel) { return InModel->GetSortKey(); })
118 Вызывает Models.Empty(Models.Num())
119 Перебор — for(const TObjectPtr<UWebAPIModelBase>& Model : SourceModels)
121   Если (UWebAPIEnum* SrcEnum = Cast<UWebAPIEnum>(Model))
123     Если (SrcEnum->Name.HasTypeInfo() && SrcEnum->Name.TypeInfo->bIsNested)
125       Переходит к следующей итерации — continue;
127     Объявляет — TSharedRef<FWebAPIEnumViewModel> EnumViewModel = FWebAPIEnumViewModel::Create(AsShared(), SrcEnum);
128     Вызывает Models.Add(MoveTemp(EnumViewModel))
130   Иначе
130     Если (UWebAPIParameter* SrcParameter = Cast<UWebAPIParameter>(Model))
132       Если (SrcParameter->Name.HasTypeInfo() && SrcParameter->Name.TypeInfo->bIsNested)
134         Переходит к следующей итерации — continue;
136       Объявляет — TSharedRef<FWebAPIParameterViewModel> ParameterViewModel = FWebAPIParameterViewModel::Create(AsShared(), SrcParameter);
137       Вызывает Models.Add(MoveTemp(ParameterViewModel))
139     Иначе
139       Если (UWebAPIModel* SrcModel = Cast<UWebAPIModel>(Model))
141         Если (SrcModel->Name.HasTypeInfo() && SrcModel->Name.TypeInfo->bIsNested)
143           Переходит к следующей итерации — continue;
145         Объявляет — TSharedRef<FWebAPIModelViewModel> ModelViewModel = FWebAPIModelViewModel::Create(AsShared(), SrcModel);
146         Вызывает Models.Add(MoveTemp(ModelViewModel))
150 Записывает в CachedLabel значение FText::GetEmpty()
```

<a id="sym-357653"></a>

## FWebAPISchemaViewModel::Initialize::__anona66454370102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 114 · function

```
FWebAPISchemaViewModel::Initialize::__anona66454370102(const TObjectPtr<UWebAPIModelBase>& InModel)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — []
115 Возвращает InModel->GetSortKey()
```

<a id="sym-357654"></a>

## FWebAPISchemaViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 153 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPISchemaViewModel::GetParent()
```

AST · строки 153–156

```
155 Возвращает Definition
```

<a id="sym-357655"></a>

## FWebAPISchemaViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.cpp, строка 158 · function

```
bool FWebAPISchemaViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

AST · строки 158–163

```
160 Вызывает OutChildren.Append(Services)
161 Вызывает OutChildren.Append(Models)
162 Возвращает !Services.IsEmpty() && !Models.IsEmpty()
```

<a id="sym-357656"></a>

## UE::WebAPI::Details::CreateViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 24 · prototype

```
TSharedPtr<ViewModelType> UE::WebAPI::Details::CreateViewModel(const TSharedRef<ParentViewModelType> & InParentViewModel,UObject * InModel)
```

[Разбор связанной реализации](symbols-0358.md#sym-357701)

<a id="sym-357657"></a>

## IWebAPIViewModel::~IWebAPIViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 33 · prototype

```
IWebAPIViewModel::~IWebAPIViewModel()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357658"></a>

## IWebAPIViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 37 · prototype

```
TSharedPtr<class IWebAPIViewModel> IWebAPIViewModel::GetParent()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357659"></a>

## IWebAPIViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 41 · prototype

```
TSharedPtr<ModelType> IWebAPIViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357670)

Комментарий исходника

```
Get Parent ViewModel of ModelType, if any.
```

<a id="sym-357660"></a>

## IWebAPIViewModel::GetLabel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 44 · function

```
FText IWebAPIViewModel::GetLabel()
```

AST · строки 44–44

```
44 Возвращает CachedLabel
```

<a id="sym-357661"></a>

## IWebAPIViewModel::GetTooltip

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 47 · function

```
FText IWebAPIViewModel::GetTooltip()
```

AST · строки 47–47

```
47 Возвращает CachedTooltip
```

<a id="sym-357662"></a>

## IWebAPIViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 50 · prototype

```
bool IWebAPIViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357663"></a>

## IWebAPIViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 53 · prototype

```
int32 IWebAPIViewModel::GetIndex() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357664"></a>

## IWebAPIViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 56 · prototype

```
const FName & IWebAPIViewModel::GetViewModelTypeName()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357665"></a>

## IWebAPIViewModel::ShouldExpandByDefault

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 59 · function

```
bool IWebAPIViewModel::ShouldExpandByDefault()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-357666"></a>

## IWebAPIViewModel::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 62 · function

```
void IWebAPIViewModel::Refresh()
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-357667"></a>

## IWebAPIViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 65 · prototype

```
bool IWebAPIViewModel::IsValid() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-357668"></a>

## IWebAPIViewModel::HasCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 68 · function

```
bool IWebAPIViewModel::HasCodeText() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-357669"></a>

## IWebAPIViewModel::GetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 71 · prototype

```
FText IWebAPIViewModel::GetCodeText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357641)

Комментарий исходника

```
Get code text, if present.
```

<a id="sym-357670"></a>

## IWebAPIViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 95 · function

```
TSharedPtr<ModelType> IWebAPIViewModel::GetParent()
```

AST · строки 95–110

```
97 Объявляет — TSharedPtr<IWebAPIViewModel> Parent = GetParent();
98 Цикл с условием — while(Parent.IsValid())
100   Если (const TSharedPtr<ModelType> FoundParentOfType = StaticCastSharedPtr<ModelType>(Parent))
102     Возвращает FoundParentOfType
106   Записывает в Parent значение Parent->GetParent()
109 Возвращает nullptr
```

<a id="sym-357671"></a>

## FWebAPIDefinitionViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 117 · prototype

```
TSharedRef<FWebAPIDefinitionViewModel> FWebAPIDefinitionViewModel::Create(UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357642)

<a id="sym-357672"></a>

## FWebAPIDefinitionViewModel::~FWebAPIDefinitionViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 118 · prototype

```
FWebAPIDefinitionViewModel::~FWebAPIDefinitionViewModel()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357673"></a>

## FWebAPIDefinitionViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 120 · function

```
TSharedPtr<IWebAPIViewModel> FWebAPIDefinitionViewModel::GetParent()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 120–120

```
120 Возвращает nullptr
```

<a id="sym-357674"></a>

## FWebAPIDefinitionViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 121 · prototype

```
bool FWebAPIDefinitionViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357644)

<a id="sym-357675"></a>

## FWebAPIDefinitionViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 122 · function

```
int32 FWebAPIDefinitionViewModel::GetIndex() const
```

AST · строки 122–122

```
122 Возвращает 0
```

<a id="sym-357676"></a>

## FWebAPIDefinitionViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 123 · function

```
const FName & FWebAPIDefinitionViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 123–123

```
123 Возвращает IWebAPIViewModel::NAME_Definition
```

<a id="sym-357677"></a>

## FWebAPIDefinitionViewModel::GetDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 125 · function

```
const TWeakObjectPtr<UWebAPIDefinition> & FWebAPIDefinitionViewModel::GetDefinition() const
```

Границы Ctags · строки 125–125

```
125 Возвращает Definition
```

<a id="sym-357678"></a>

## FWebAPIDefinitionViewModel::GetSchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 126 · function

```
TSharedPtr<FWebAPISchemaViewModel> FWebAPIDefinitionViewModel::GetSchema() const
```

AST · строки 126–126

```
126 Возвращает Schema
```

<a id="sym-357679"></a>

## FWebAPIDefinitionViewModel::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 129 · prototype

```
void FWebAPIDefinitionViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0358.md#sym-357645)

Комментарий исходника

```
Rebuild the ViewModel.
```

<a id="sym-357680"></a>

## FWebAPIDefinitionViewModel::IsSameDefinition

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 131 · prototype

```
bool FWebAPIDefinitionViewModel::IsSameDefinition(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357646)

<a id="sym-357681"></a>

## FWebAPIDefinitionViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 134 · prototype

```
bool FWebAPIDefinitionViewModel::IsValid() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357647)

Комментарий исходника

```
Checks validity of this ViewModel
```

<a id="sym-357682"></a>

## FWebAPIDefinitionViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 138 · prototype

```
FWebAPIDefinitionViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357683"></a>

## FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 141 · function

```
FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel(FPrivateToken)
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-357684"></a>

## FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 142 · prototype

```
FWebAPIDefinitionViewModel::FWebAPIDefinitionViewModel(FPrivateToken,UWebAPIDefinition * InDefinition)
```

[Разбор связанной реализации](symbols-0358.md#sym-357643)

<a id="sym-357685"></a>

## FWebAPIDefinitionViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 145 · prototype

```
void FWebAPIDefinitionViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357648)

<a id="sym-357686"></a>

## FWebAPISchemaViewModel::Create

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 157 · prototype

```
TSharedRef<FWebAPISchemaViewModel> FWebAPISchemaViewModel::Create(const TSharedRef<FWebAPIDefinitionViewModel> & InParentViewModel,UWebAPISchema * InSchema)
```

[Разбор связанной реализации](symbols-0358.md#sym-357649)

<a id="sym-357687"></a>

## FWebAPISchemaViewModel::~FWebAPISchemaViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 158 · prototype

```
FWebAPISchemaViewModel::~FWebAPISchemaViewModel()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357688"></a>

## FWebAPISchemaViewModel::GetParent

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 160 · prototype

```
TSharedPtr<IWebAPIViewModel> FWebAPISchemaViewModel::GetParent()
```

[Разбор связанной реализации](symbols-0358.md#sym-357654)

<a id="sym-357689"></a>

## FWebAPISchemaViewModel::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 161 · prototype

```
bool FWebAPISchemaViewModel::GetChildren(TArray<TSharedPtr<IWebAPIViewModel>> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357655)

<a id="sym-357690"></a>

## FWebAPISchemaViewModel::GetIndex

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 162 · function

```
int32 FWebAPISchemaViewModel::GetIndex() const
```

AST · строки 162–162

```
162 Возвращает 0
```

<a id="sym-357691"></a>

## FWebAPISchemaViewModel::GetViewModelTypeName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 163 · function

```
const FName & FWebAPISchemaViewModel::GetViewModelTypeName()
```

Границы Ctags · строки 163–163

```
163 Возвращает IWebAPIViewModel::NAME_Schema
```

<a id="sym-357692"></a>

## FWebAPISchemaViewModel::GetServices

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 165 · function

```
const TArray<TSharedPtr<FWebAPIServiceViewModel>> & FWebAPISchemaViewModel::GetServices() const
```

Границы Ctags · строки 165–165

```
165 Возвращает Services
```

<a id="sym-357693"></a>

## FWebAPISchemaViewModel::GetModels

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 166 · function

```
const TArray<TSharedPtr<IWebAPIViewModel>> & FWebAPISchemaViewModel::GetModels() const
```

Границы Ctags · строки 166–166

```
166 Возвращает Models
```

<a id="sym-357694"></a>

## FWebAPISchemaViewModel::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 169 · prototype

```
void FWebAPISchemaViewModel::Refresh()
```

[Разбор связанной реализации](symbols-0358.md#sym-357650)

Комментарий исходника

```
Rebuild the ViewModel.
```

<a id="sym-357695"></a>

## FWebAPISchemaViewModel::ShouldExpandByDefault

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 172 · function

```
bool FWebAPISchemaViewModel::ShouldExpandByDefault()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 172–172

```
172 Возвращает true
```

<a id="sym-357696"></a>

## FWebAPISchemaViewModel::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 175 · function

```
bool FWebAPISchemaViewModel::IsValid() const
```

Возвращает результат Schema.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Schema.IsValid()
```

<a id="sym-357697"></a>

## FWebAPISchemaViewModel::FPrivateToken::FPrivateToken

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 179 · prototype

```
FWebAPISchemaViewModel::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 179–179

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-357698"></a>

## FWebAPISchemaViewModel::FWebAPISchemaViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 182 · function

```
FWebAPISchemaViewModel::FWebAPISchemaViewModel(FPrivateToken)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-357699"></a>

## FWebAPISchemaViewModel::FWebAPISchemaViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 183 · prototype

```
FWebAPISchemaViewModel::FWebAPISchemaViewModel(FPrivateToken,const TSharedRef<FWebAPIDefinitionViewModel> & InParentViewModel,UWebAPISchema * InSchema)
```

[Разбор связанной реализации](symbols-0358.md#sym-357651)

<a id="sym-357700"></a>

## FWebAPISchemaViewModel::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.h, строка 186 · prototype

```
void FWebAPISchemaViewModel::Initialize()
```

[Разбор связанной реализации](symbols-0358.md#sym-357652)

<a id="sym-357701"></a>

## UE::WebAPI::Details::CreateViewModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/ViewModels/WebAPIViewModel.inl, строка 17 · function

```
TSharedPtr<ViewModelType> UE::WebAPI::Details::CreateViewModel(const TSharedRef<ParentViewModelType> & InParentViewModel,UObject * InModel)
```

AST · строки 17–74

```
19 Если (!InModel)
21   Возвращает nullptr
24 Объявляет — const UClass* ModelClass = InModel->GetClass();
25 Если (ModelClass->IsChildOf<UWebAPIModelBase>())
27   Если (ModelClass == UWebAPIEnum::StaticClass())
29     Возвращает FWebAPIEnumViewModel::Create(InParentViewModel, Cast<UWebAPIEnum>(InModel))
31   Иначе
31     Если (ModelClass == UWebAPIEnumValue::StaticClass())
33       Возвращает FWebAPIEnumValueViewModel::Create(InParentViewModel, Cast<UWebAPIEnumValue>(InModel))
35     Иначе
35       Если (ModelClass == UWebAPIModel::StaticClass())
37         Возвращает FWebAPIModelViewModel::Create(InParentViewModel, Cast<UWebAPIModel>(InModel))
39       Иначе
39         Если (ModelClass == UWebAPIProperty::StaticClass())
41           Возвращает FWebAPIPropertyViewModel::Create(InParentViewModel, Cast<UWebAPIProperty>(InModel))
43         Иначе
43           Если (ModelClass == UWebAPIService::StaticClass())
45             Возвращает FWebAPIServiceViewModel::Create(InParentViewModel, Cast<UWebAPIService>(InModel))
47           Иначе
47             Если (ModelClass == UWebAPIParameter::StaticClass())
49               Возвращает FWebAPIParameterViewModel::Create(InParentViewModel, Cast<UWebAPIParameter>(InModel))
51             Иначе
53               Вызывает checkNoEntry()
54               Возвращает nullptr
57 Иначе
57   Если (ModelClass->IsChildOf<UWebAPIOperation>())
59     Если (ModelClass == UWebAPIOperation::StaticClass())
61       Возвращает FWebAPIOperationViewModel::Create(InParentViewModel, Cast<UWebAPIOperation>(InModel))
63     Иначе
65       Вызывает checkNoEntry()
66       Возвращает nullptr
69   Иначе
71     Вызывает UE_LOGF(LogWebAPIEditor, Error, "Unsupported Type")
72     Возвращает nullptr
```

<a id="sym-357702"></a>

## FWebAPIDefinitionDetailsCustomization::FWebAPIDefinitionDetailsCustomization

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 18 · function

```
FWebAPIDefinitionDetailsCustomization::FWebAPIDefinitionDetailsCustomization()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-357703"></a>

## FWebAPIDefinitionDetailsCustomization::~FWebAPIDefinitionDetailsCustomization

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 22 · function

```
FWebAPIDefinitionDetailsCustomization::~FWebAPIDefinitionDetailsCustomization()
```

AST · строки 22–25

```
24 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.RemoveAll(this)
```

<a id="sym-357704"></a>

## FWebAPIDefinitionDetailsCustomization::MakeInstance

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 27 · function

```
TSharedRef<IDetailCustomization> FWebAPIDefinitionDetailsCustomization::MakeInstance()
```

AST · строки 27–32

```
29 Объявляет — TSharedRef<FWebAPIDefinitionDetailsCustomization> Result = MakeShared<FWebAPIDefinitionDetailsCustomization>();
30 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddSP(Result, &FWebAPIDefinitionDetailsCustomization::OnAssetImported)
31 Возвращает Result
```

<a id="sym-357705"></a>

## FWebAPIDefinitionDetailsCustomization::CustomizeDetails

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 34 · function

```
void FWebAPIDefinitionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 34–92

```
37 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetReimport.AddRaw(this, &FWebAPIDefinitionDetailsCustomization::OnDefinitionReimported)
39 Объявляет — static const FName DefaultCategoryName = UWebAPIDefinition::StaticClass()->GetFName();
41 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
42 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
45 Объявляет — TWeakObjectPtr<UObject>* FoundWebAPIDefinition = CustomizedObjects.FindByPredicate([](const TWeakObjectPtr<UObject>& Object) { return Object->IsA<UWebAPIDefinition>(); } );
46 Объявляет — UWebAPIDefinition* WebAPIDefinition = FoundWebAPIDefinition ? Cast<UWebAPIDefinition>((*FoundWebAPIDefinition).Get()) : nullptr;
47 Записывает в RootViewModel значение FWebAPIDefinitionViewModel::Create(WebAPIDefinition)
49 Объявляет — IDetailCategoryBuilder& DefaultCategory = DetailBuilder.EditCategory(DefaultCategoryName);
51 Вызывает DefaultCategory.SetCategoryVisibility(false)
53 Записывает в ServicesTreeView значение SNew(SWebAPITreeView, LOCTEXT("ServicesLabel", "Services")) .OnSelectionChanged(this, &FWebAPIDefinitionDetailsCustomization::OnServiceSelectionChanged)
56 Записывает в ModelsTreeView значение SNew(SWebAPITreeView, LOCTEXT("ModelsLabel", "Models")) .OnSelectionChanged(this, &FWebAPIDefinitionDetailsCustomization::OnModelSelectionChanged)
59 Объявляет — IDetailCategoryBuilder& ApiTreeViewCategory = DetailBuilder.EditCategory("API");
61 Вызывает ApiTreeViewCategory.SetSortOrder(-100)
63 Объявляет — IDetailCategoryBuilder& ImportSettingsCategory = DetailBuilder.EditCategory("Import Settings");
65 Вызывает ApiTreeViewCategory.SetSortOrder(100)
67 Операция — ApiTreeViewCategory .AddCustomRow(FText::FromString("Schema")) .WholeRowContent() .MaxDesiredWidth(250) [ SNew(SBox) .MinDesiredHeight(40) .MaxDesiredHeight(450) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Horizontal) + SSplitter::Slot() [ ServicesTreeView.ToSharedRef() ] + SSplitter::Slot() [ ModelsTreeView.ToSharedRef() ] ] ]
91 Вызывает Refresh()
```

<a id="sym-357706"></a>

## FWebAPIDefinitionDetailsCustomization::CustomizeDetails::__anon3c7c10a50102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 45 · function

```
FWebAPIDefinitionDetailsCustomization::CustomizeDetails::__anon3c7c10a50102(const TWeakObjectPtr<UObject>& Object)
```

Лямбда AST · строки 45–45

```
45 Захват лямбды — []
45 Возвращает Object->IsA<UWebAPIDefinition>()
```

<a id="sym-357707"></a>

## FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 94 · function

```
FOnWebAPISchemaObjectSelected & FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected()
```

Границы Ctags · строки 94–98

```
96 Объявляет — static FOnWebAPISchemaObjectSelected OnSchemaObjectSelectedDelegate;
97 Возвращает OnSchemaObjectSelectedDelegate
```

<a id="sym-357708"></a>

## FWebAPIDefinitionDetailsCustomization::OnAssetImported

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 100 · function

```
void FWebAPIDefinitionDetailsCustomization::OnAssetImported(UObject * InObject) const
```

AST · строки 100–106

```
102 Если (InObject && RootViewModel->IsSameDefinition(InObject))
104   Вызывает Refresh()
```

<a id="sym-357709"></a>

## FWebAPIDefinitionDetailsCustomization::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 108 · function

```
void FWebAPIDefinitionDetailsCustomization::GetChildren(FTreeItemType InObject,TArray<FTreeItemType> & OutChildren)
```

AST · строки 108–116

```
110 Если (!InObject.IsValid() || !InObject->IsValid())
112   Завершает вызов без значения
115 Вызывает InObject->GetChildren(OutChildren)
```

<a id="sym-357710"></a>

## FWebAPIDefinitionDetailsCustomization::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 118 · function

```
void FWebAPIDefinitionDetailsCustomization::Refresh() const
```

AST · строки 118–123

```
120 Вызывает RootViewModel->Refresh()
122 Вызывает RefreshTreeView()
```

<a id="sym-357711"></a>

## FWebAPIDefinitionDetailsCustomization::RefreshTreeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 125 · function

```
void FWebAPIDefinitionDetailsCustomization::RefreshTreeView() const
```

AST · строки 125–129

```
127 Вызывает ServicesTreeView->Refresh(RootViewModel->GetSchema()->GetServices())
128 Вызывает ModelsTreeView->Refresh(RootViewModel->GetSchema()->GetModels())
```

<a id="sym-357712"></a>

## FWebAPIDefinitionDetailsCustomization::OnServiceSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 131 · function

```
void FWebAPIDefinitionDetailsCustomization::OnServiceSelectionChanged(FTreeItemType InObject,ESelectInfo::Type InSelectInfo) const
```

AST · строки 131–134

```
133 Вызывает OnSchemaObjectSelected().Broadcast(RootViewModel->GetDefinition(), InObject)
```

<a id="sym-357713"></a>

## FWebAPIDefinitionDetailsCustomization::OnModelSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 136 · function

```
void FWebAPIDefinitionDetailsCustomization::OnModelSelectionChanged(FTreeItemType InObject,ESelectInfo::Type InSelectInfo) const
```

AST · строки 136–139

```
138 Вызывает OnSchemaObjectSelected().Broadcast(RootViewModel->GetDefinition(), InObject)
```

<a id="sym-357714"></a>

## FWebAPIDefinitionDetailsCustomization::OnDefinitionReimported

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.cpp, строка 141 · function

```
void FWebAPIDefinitionDetailsCustomization::OnDefinitionReimported(UObject * InObject) const
```

AST · строки 141–150

```
144 Если (!RootViewModel->IsSameDefinition(InObject))
146   Завершает вызов без значения
149 Вызывает Refresh()
```

<a id="sym-357715"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 18 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnWebAPISchemaObjectSelected,const TWeakObjectPtr<UWebAPIDefinition> &,const TSharedPtr<IWebAPIViewModel> &)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWebAPISchemaObjectSelected,const TWeakObjectPtr<UWebAPIDefinition> &,const TSharedPtr<IWebAPIViewModel> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-357716"></a>

## FWebAPIDefinitionDetailsCustomization::FWebAPIDefinitionDetailsCustomization

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 26 · prototype

```
FWebAPIDefinitionDetailsCustomization::FWebAPIDefinitionDetailsCustomization()
```

[Разбор связанной реализации](symbols-0358.md#sym-357702)

<a id="sym-357717"></a>

## FWebAPIDefinitionDetailsCustomization::MakeInstance

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 30 · prototype

```
TSharedRef<IDetailCustomization> FWebAPIDefinitionDetailsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0358.md#sym-357704)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-357718"></a>

## FWebAPIDefinitionDetailsCustomization::CustomizeDetails

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 33 · prototype

```
void FWebAPIDefinitionDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0358.md#sym-357705)

Комментарий исходника

```
IDetailsCustomization interface
```

<a id="sym-357719"></a>

## FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 36 · prototype

```
FOnWebAPISchemaObjectSelected & FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected()
```

[Разбор связанной реализации](symbols-0358.md#sym-357707)

Комментарий исходника

```
Global delegate for WebAPI schema object selection in the UI.
```

<a id="sym-357720"></a>

## FWebAPIDefinitionDetailsCustomization::OnAssetImported

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 39 · prototype

```
void FWebAPIDefinitionDetailsCustomization::OnAssetImported(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357708)

<a id="sym-357721"></a>

## FWebAPIDefinitionDetailsCustomization::GetChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 40 · prototype

```
void FWebAPIDefinitionDetailsCustomization::GetChildren(FTreeItemType InObject,TArray<FTreeItemType> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357709)

<a id="sym-357722"></a>

## FWebAPIDefinitionDetailsCustomization::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 43 · prototype

```
void FWebAPIDefinitionDetailsCustomization::Refresh() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357710)

Комментарий исходника

```
Call when ViewModel has regenerated
```

<a id="sym-357723"></a>

## FWebAPIDefinitionDetailsCustomization::RefreshTreeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 44 · prototype

```
void FWebAPIDefinitionDetailsCustomization::RefreshTreeView() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357711)

<a id="sym-357724"></a>

## FWebAPIDefinitionDetailsCustomization::OnServiceSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 47 · prototype

```
void FWebAPIDefinitionDetailsCustomization::OnServiceSelectionChanged(FTreeItemType InObject,ESelectInfo::Type InSelectInfo) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357712)

Комментарий исходника

```
Called when the item selection changes in the services tree view.
```

<a id="sym-357725"></a>

## FWebAPIDefinitionDetailsCustomization::OnModelSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 50 · prototype

```
void FWebAPIDefinitionDetailsCustomization::OnModelSelectionChanged(FTreeItemType InObject,ESelectInfo::Type InSelectInfo) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357713)

Комментарий исходника

```
Called when the item selection changes in the models tree view.
```

<a id="sym-357726"></a>

## FWebAPIDefinitionDetailsCustomization::OnDefinitionReimported

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionDetailsCustomization.h, строка 52 · prototype

```
void FWebAPIDefinitionDetailsCustomization::OnDefinitionReimported(UObject * InObject) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357714)

<a id="sym-357727"></a>

## FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 12 · function

```
void FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 12–64

```
14 Записывает в PropertyHandle значение InPropertyHandle
16 Записывает в NamePropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FWebAPIDefinitionTargetModule, Name))
17 Записывает в PathPropertyHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FWebAPIDefinitionTargetModule, AbsolutePath))
19 Вызывает check(NamePropertyHandle.IsValid())
20 Вызывает check(PathPropertyHandle.IsValid())
22 Объявляет — const TSharedPtr<IPropertyUtilities> PropertyUtilities = InCustomizationUtils.GetPropertyUtilities();
24 Объявляет — const TSharedRef<SWidget> AddModuleButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP(this, &FWebAPIDefinitionTargetModuleCustomization::OnAddModule), TAttribute<FText>(this, &FWebAPIDefinitionTargetModuleCustomization::GetAddModuleTooltip), TAttribute<bool>(this, &FWebAPIDefinitionTargetModuleCustomization::CanAddModule));
29 Объявляет — FString ModuleName;
30 Вызывает NamePropertyHandle->GetValue(ModuleName)
32 Операция — InHeaderRow .NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(200.0f) .MaxDesiredWidth(400.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) [ SNew(SWebAPIModulePicker) .ModuleName(ModuleName) .OnModuleChanged_Lambda([NamePropertyHandle = NamePropertyHandle, PathPropertyHandle = PathPropertyHandle](const FString& InModuleName, const FString& InModulePath) { NamePropertyHandle->SetValue(InModuleName); PathPropertyHandle->SetValue(InModulePath); }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.0f, 1.0f, 0.0f, 1.0f) [ AddModuleButton ] ]
```

<a id="sym-357728"></a>

## FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader::__anon309af5ac0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 49 · function

```
FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader::__anon309af5ac0102(const FString& InModuleName, const FString& InModulePath)
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [NamePropertyHandle = NamePropertyHandle, PathPropertyHandle = PathPropertyHandle]
50 Вызывает NamePropertyHandle->SetValue(InModuleName)
51 Вызывает PathPropertyHandle->SetValue(InModulePath)
```

<a id="sym-357729"></a>

## FWebAPIDefinitionTargetModuleCustomization::CustomizeChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 66 · function

```
void FWebAPIDefinitionTargetModuleCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-357730"></a>

## FWebAPIDefinitionTargetModuleCustomization::OnAddModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 70 · function

```
void FWebAPIDefinitionTargetModuleCustomization::OnAddModule()
```

AST · строки 70–73

```
72 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(FWebAPIEditorModule::PluginCreatorTabName)
```

<a id="sym-357731"></a>

## FWebAPIDefinitionTargetModuleCustomization::CanAddModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 75 · function

```
bool FWebAPIDefinitionTargetModuleCustomization::CanAddModule() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-357732"></a>

## FWebAPIDefinitionTargetModuleCustomization::GetAddModuleTooltip

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.cpp, строка 80 · function

```
FText FWebAPIDefinitionTargetModuleCustomization::GetAddModuleTooltip() const
```

Возвращает результат LOCTEXT с аргументами "AddModuleTooltip", "Add a new module or plugin". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает LOCTEXT("AddModuleTooltip", "Add a new module or plugin")
```

<a id="sym-357733"></a>

## FWebAPIDefinitionTargetModuleCustomization::MakeInstance

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FWebAPIDefinitionTargetModuleCustomization::MakeInstance()
```

AST · строки 12–15

```
14 Возвращает MakeShared<FWebAPIDefinitionTargetModuleCustomization>()
```

<a id="sym-357734"></a>

## FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 18 · prototype

```
void FWebAPIDefinitionTargetModuleCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0358.md#sym-357727)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-357735"></a>

## FWebAPIDefinitionTargetModuleCustomization::CustomizeChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 19 · prototype

```
void FWebAPIDefinitionTargetModuleCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

[Разбор связанной реализации](symbols-0358.md#sym-357729)

<a id="sym-357736"></a>

## FWebAPIDefinitionTargetModuleCustomization::OnAddModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 33 · prototype

```
void FWebAPIDefinitionTargetModuleCustomization::OnAddModule()
```

[Разбор связанной реализации](symbols-0358.md#sym-357730)

Комментарий исходника

```
Called when the "Add Module" button is pressed.
```

<a id="sym-357737"></a>

## FWebAPIDefinitionTargetModuleCustomization::CanAddModule

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 36 · prototype

```
bool FWebAPIDefinitionTargetModuleCustomization::CanAddModule() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357731)

Комментарий исходника

```
Returns true if the "Add Module" button can be pressed.
```

<a id="sym-357738"></a>

## FWebAPIDefinitionTargetModuleCustomization::GetAddModuleTooltip

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/WebAPIDefinitionTargetModuleCustomization.h, строка 39 · prototype

```
FText FWebAPIDefinitionTargetModuleCustomization::GetAddModuleTooltip() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357732)

Комментарий исходника

```
The tooltip attribute for the "Add Module" button.
```

<a id="sym-357739"></a>

## SWebAPICodeView::SWebAPICodeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.cpp, строка 15 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION SWebAPICodeView::SWebAPICodeView()
```

AST · строки 15–18

```
17 Вызывает FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected().AddRaw(this, &SWebAPICodeView::OnSchemaObjectSelected)
```

<a id="sym-357740"></a>

## SWebAPICodeView::~SWebAPICodeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.cpp, строка 20 · function

```
SWebAPICodeView::~SWebAPICodeView()
```

AST · строки 20–23

```
22 Вызывает FWebAPIDefinitionDetailsCustomization::OnSchemaObjectSelected().RemoveAll(this)
```

<a id="sym-357741"></a>

## SWebAPICodeView::OnSchemaObjectSelected

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.cpp, строка 25 · function

```
void SWebAPICodeView::OnSchemaObjectSelected(const TWeakObjectPtr<UWebAPIDefinition> & InDefinition,const TSharedPtr<IWebAPIViewModel> & InSchemaObjectViewModel) const
```

AST · строки 25–33

```
27 Если (CodeView && InDefinition.IsValid() && InSchemaObjectViewModel.IsValid() && CodeView->GetDefinition() == InDefinition && InSchemaObjectViewModel->HasCodeText())
31   Вызывает CodeView->SetCodeText(InSchemaObjectViewModel->GetCodeText())
```

<a id="sym-357742"></a>

## SWebAPICodeView::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.cpp, строка 35 · function

```
void SWebAPICodeView::Construct(const FArguments & InArgs,const TSharedRef<FWebAPICodeViewModel> & InViewModel)
```

AST · строки 35–56

```
37 Записывает в CodeView значение InViewModel
39 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(2.f) [ SNew(SScrollBox) + SScrollBox::Slot() [ SNew(SEditableTextBox) .Text_Lambda([&] { return CodeView->GetCodeText(); }) ] ] ]
```

<a id="sym-357743"></a>

## SWebAPICodeView::Construct::__anon9ea8dc6c0102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.cpp, строка 50 · function

```
SWebAPICodeView::Construct::__anon9ea8dc6c0102
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [&]
51 Возвращает CodeView->GetCodeText()
```

<a id="sym-357744"></a>

## SWebAPICodeView::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.h, строка 13 · function

```
SWebAPICodeView::SLATE_BEGIN_ARGS(SWebAPICodeView)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-357745"></a>

## SWebAPICodeView::SWebAPICodeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.h, строка 17 · prototype

```
SLATE_END_ARGS () SWebAPICodeView::SWebAPICodeView()
```

Вхождение вызова · строки 17–17

```
17 В теле другой функции вызывается SWebAPICodeView(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-357746"></a>

## SWebAPICodeView::~SWebAPICodeView

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.h, строка 18 · prototype

```
SWebAPICodeView::~SWebAPICodeView()
```

[Разбор связанной реализации](symbols-0358.md#sym-357740)

<a id="sym-357747"></a>

## SWebAPICodeView::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.h, строка 21 · prototype

```
void SWebAPICodeView::Construct(const FArguments & InArgs,const TSharedRef<FWebAPICodeViewModel> & InViewModel)
```

[Разбор связанной реализации](symbols-0358.md#sym-357742)

Комментарий исходника

```
Constructs this widget with InArgs
```

<a id="sym-357748"></a>

## SWebAPICodeView::OnSchemaObjectSelected

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPICodeView.h, строка 24 · prototype

```
void SWebAPICodeView::OnSchemaObjectSelected(const TWeakObjectPtr<class UWebAPIDefinition> & InDefinition,const TSharedPtr<class IWebAPIViewModel> & InSchemaObjectViewModel) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357741)

<a id="sym-357749"></a>

## SWebAPIMessageLog::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIMessageLog.cpp, строка 10 · function

```
void SWebAPIMessageLog::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIMessageLog> & InMessageLog)
```

AST · строки 10–25

```
13 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
14 Записывает в LogListingWidget значение MessageLogModule.CreateLogListingWidget(InMessageLog->GetMessageLogListing().ToSharedRef())
16 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(2.f) [ LogListingWidget.ToSharedRef() ] ]
```

<a id="sym-357750"></a>

## SWebAPIMessageLog::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIMessageLog.h, строка 15 · function

```
SWebAPIMessageLog::SLATE_BEGIN_ARGS(SWebAPIMessageLog)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-357751"></a>

## SWebAPIMessageLog::SLATE_END_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIMessageLog.h, строка 17 · prototype

```
SWebAPIMessageLog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-357752"></a>

## SWebAPIModulePicker::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 18 · function

```
void SWebAPIModulePicker::Construct(const FArguments & InArgs)
```

AST · строки 18–46

```
20 Записывает в ModuleName значение InArgs._ModuleName
21 Записывает в OnModuleChanged значение InArgs._OnModuleChanged
23 Вызывает GEditor->GetEditorSubsystem<UWebAPIEditorSubsystem>()->OnModuleCreated().AddSP(this, &SWebAPIModulePicker::OnModuleCreated)
24 Вызывает Refresh()
26 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0.0f, 0.0f, 0.0f, 0.0f) [ SAssignNew(AvailableModulesCombo, SComboBox<TSharedPtr<FModuleContextInfo>>) .ToolTipText( LOCTEXT("ModuleComboToolTip", "Choose the target module for your generated files") ) .OptionsSource( &AvailableModules ) .InitiallySelectedItem( SelectedModuleInfo ) .OnSelectionChanged( this, &SWebAPIModulePicker::SelectedModuleComboBoxSelectionChanged ) .OnGenerateWidget( this, &SWebAPIModulePicker::MakeWidgetForSelectedModuleCombo ) [ SNew(STextBlock) .Text( this, &SWebAPIModulePicker::GetSelectedModuleComboText ) ] ] ]
```

<a id="sym-357753"></a>

## SWebAPIModulePicker::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 48 · function

```
void SWebAPIModulePicker::Refresh()
```

AST · строки 48–130

```
51 Объявляет — TArray<FModuleContextInfo> CurrentModules = GameProjectUtils::GetCurrentProjectModules();
52 Вызывает check(!CurrentModules.IsEmpty())
54 Объявляет — const TArray<FModuleContextInfo> CurrentPluginModules = GameProjectUtils::GetCurrentProjectPluginModules();
56 Вызывает CurrentModules.Append(CurrentPluginModules)
58 Вызывает AvailableModules.Reserve(CurrentModules.Num())
59 Перебор — for(FModuleContextInfo& ModuleInfo : CurrentModules)
61   Вызывает AvailableModules.Emplace(MakeShared<FModuleContextInfo>(MoveTemp(ModuleInfo)))
64 Вызывает Algo::SortBy(AvailableModules, &FModuleContextInfo::ModuleName)
68 Перебор — for(const auto& AvailableModule : AvailableModules)
70   Если (AvailableModule->ModuleName.Equals(ModuleName, ESearchCase::IgnoreCase))
72     Записывает в SelectedModuleInfo значение AvailableModule
73     Выходит из ближайшего цикла или switch — break;
80 Если (!SelectedModuleInfo.IsValid())
82   Объявляет — const FString ProjectName = FApp::GetProjectName();
86   Объявляет — TSharedPtr<FModuleContextInfo> ProjectModule;
87   Объявляет — TSharedPtr<FModuleContextInfo> RuntimeModule;
89   Перебор — for (const auto& AvailableModule : AvailableModules)
92     Если (AvailableModule->ModuleName == LastSelectedModuleName)
94       Записывает в SelectedModuleInfo значение AvailableModule
95       Выходит из ближайшего цикла или switch — break;
98     Если (AvailableModule->ModuleName == ProjectName)
100       Записывает в ProjectModule значение AvailableModule
103     Если (AvailableModule->ModuleType == EHostType::Runtime)
105       Записывает в RuntimeModule значение AvailableModule
109   Если (!SelectedModuleInfo.IsValid())
111     Если (ProjectModule.IsValid())
114       Записывает в SelectedModuleInfo значение ProjectModule
116     Иначе
116       Если (RuntimeModule.IsValid())
119         Записывает в SelectedModuleInfo значение RuntimeModule
121       Иначе
124         Записывает в SelectedModuleInfo значение AvailableModules[0]
128   Записывает в ModuleName значение SelectedModuleInfo->ModuleSourcePath
```

<a id="sym-357754"></a>

## SWebAPIModulePicker::GetSelectedModuleComboText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 132 · function

```
FText SWebAPIModulePicker::GetSelectedModuleComboText() const
```

AST · строки 132–138

```
134 Объявляет — FFormatNamedArguments Args;
135 Вызывает Args.Add(TEXT("ModuleName"), FText::FromString(SelectedModuleInfo->ModuleName))
136 Вызывает Args.Add(TEXT("ModuleType"), FText::FromString(EHostType::ToString(SelectedModuleInfo->ModuleType)))
137 Возвращает FText::Format(LOCTEXT("ModuleComboEntry", "{ModuleName} ({ModuleType})"), Args)
```

<a id="sym-357755"></a>

## SWebAPIModulePicker::SelectedModuleComboBoxSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 140 · function

```
void SWebAPIModulePicker::SelectedModuleComboBoxSelectionChanged(TSharedPtr<FModuleContextInfo> InValue,ESelectInfo::Type InSelectInfo)
```

AST · строки 140–144

```
142 Записывает в SelectedModuleInfo значение InValue
143 Вызывает OnModuleChanged.ExecuteIfBound(SelectedModuleInfo->ModuleName, SelectedModuleInfo->ModuleSourcePath)
```

<a id="sym-357756"></a>

## SWebAPIModulePicker::MakeWidgetForSelectedModuleCombo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 146 · function

```
TSharedRef<SWidget> SWebAPIModulePicker::MakeWidgetForSelectedModuleCombo(TSharedPtr<FModuleContextInfo> InValue) const
```

AST · строки 146–153

```
148 Объявляет — FFormatNamedArguments Args;
149 Вызывает Args.Add(TEXT("ModuleName"), FText::FromString(InValue->ModuleName))
150 Вызывает Args.Add(TEXT("ModuleType"), FText::FromString(EHostType::ToString(InValue->ModuleType)))
151 Возвращает SNew(STextBlock) .Text(FText::Format(LOCTEXT("ModuleComboEntry", "{ModuleName} ({ModuleType})"), Args))
```

<a id="sym-357757"></a>

## SWebAPIModulePicker::OnModuleCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.cpp, строка 155 · function

```
void SWebAPIModulePicker::OnModuleCreated(FString InModuleName)
```

Передаёт управление Refresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Refresh()
```

<a id="sym-357758"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnModuleChanged,const FString &,const FString &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnModuleChanged,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-357759"></a>

## SWebAPIModulePicker::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 23 · function

```
SWebAPIModulePicker::SLATE_BEGIN_ARGS(SWebAPIModulePicker)
```

AST · строки 23–24

```
24 Пустое тело функции.
```

<a id="sym-357760"></a>

## SWebAPIModulePicker::SLATE_ARGUMENT

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 26 · prototype

```
SWebAPIModulePicker::SLATE_ARGUMENT(FString,ModuleName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The module initially provided.
```

<a id="sym-357761"></a>

## SWebAPIModulePicker::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 36 · prototype

```
void SWebAPIModulePicker::Refresh()
```

[Разбор связанной реализации](symbols-0358.md#sym-357753)

Комментарий исходника

```
Refreshes the list of available modules, accounting for any added or removed.
```

<a id="sym-357762"></a>

## SWebAPIModulePicker::GetSelectedModuleComboText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 40 · prototype

```
FText SWebAPIModulePicker::GetSelectedModuleComboText() const
```

[Разбор связанной реализации](symbols-0358.md#sym-357754)

Комментарий исходника

```
Get the combo box text for the currently selected module
```

<a id="sym-357763"></a>

## SWebAPIModulePicker::SelectedModuleComboBoxSelectionChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 43 · prototype

```
void SWebAPIModulePicker::SelectedModuleComboBoxSelectionChanged(TSharedPtr<FModuleContextInfo> InValue,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0358.md#sym-357755)

Комментарий исходника

```
Called when the currently selected module is changed
```

<a id="sym-357764"></a>

## SWebAPIModulePicker::MakeWidgetForSelectedModuleCombo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 46 · prototype

```
TSharedRef<SWidget> SWebAPIModulePicker::MakeWidgetForSelectedModuleCombo(TSharedPtr<FModuleContextInfo> InValue) const
```

[Разбор связанной реализации](symbols-0358.md#sym-357756)

Комментарий исходника

```
Create the widget to use as the combo box entry for the given module info
```

<a id="sym-357765"></a>

## SWebAPIModulePicker::OnModuleCreated

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPIModulePicker.h, строка 49 · prototype

```
void SWebAPIModulePicker::OnModuleCreated(FString InModuleName)
```

[Разбор связанной реализации](symbols-0358.md#sym-357757)

Комментарий исходника

```
When a module/plugin is newly created.
```

<a id="sym-357766"></a>

## SWebAPISchemaEnumRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumRow.cpp, строка 12 · function

```
void SWebAPISchemaEnumRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIEnumViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 12–78

```
14 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) // Model Type + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBorder) .IsEnabled(InViewModel, &FWebAPIEnumViewModel::GetShouldGenerate) .BorderImage(FWebAPIEditorStyle::Get().GetBrush("WebAPI.TreeView.LabelBackground")) [ SNew(SBox) .WidthOverride(60) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ModelType", "Enum")) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] ] ] + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357767"></a>

## SWebAPISchemaEnumRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumRow.h, строка 16 · function

```
SWebAPISchemaEnumRow::SLATE_BEGIN_ARGS(SWebAPISchemaEnumRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357768"></a>

## SWebAPISchemaEnumRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumRow.h, строка 21 · prototype

```
void SWebAPISchemaEnumRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIEnumViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357766)

<a id="sym-357769"></a>

## SWebAPISchemaEnumValueRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumValueRow.cpp, строка 9 · function

```
void SWebAPISchemaEnumValueRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIEnumValueViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–48

```
11 Объявляет — FSlateColor TypeColor = FSlateColor();
13 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PlacementBrowser.Asset.Name") .Text(InViewModel->GetLabel()) ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357770"></a>

## SWebAPISchemaEnumValueRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumValueRow.h, строка 16 · function

```
SWebAPISchemaEnumValueRow::SLATE_BEGIN_ARGS(SWebAPISchemaEnumValueRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357771"></a>

## SWebAPISchemaEnumValueRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaEnumValueRow.h, строка 21 · prototype

```
void SWebAPISchemaEnumValueRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIEnumValueViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357769)

<a id="sym-357772"></a>

## SWebAPISchemaModelRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaModelRow.cpp, строка 12 · function

```
void SWebAPISchemaModelRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIModelViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 12–74

```
14 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .IsEnabled(InViewModel, &FWebAPIModelViewModel::GetShouldGenerate) .Content() [ SNew(SBox) [ SNew(SHorizontalBox) // Model Type + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBorder) .IsEnabled(InViewModel, &FWebAPIModelViewModel::GetShouldGenerate) .BorderImage(FWebAPIEditorStyle::Get().GetBrush("WebAPI.TreeView.LabelBackground")) [ SNew(SBox) .WidthOverride(60) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ModelType", "Model")) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] ] ] + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBox) .IsEnabled(InViewModel, &FWebAPIModelViewModel::GetShouldGenerate) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357773"></a>

## SWebAPISchemaModelRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaModelRow.h, строка 16 · function

```
SWebAPISchemaModelRow::SLATE_BEGIN_ARGS(SWebAPISchemaModelRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357774"></a>

## SWebAPISchemaModelRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaModelRow.h, строка 21 · prototype

```
void SWebAPISchemaModelRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIModelViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357772)

<a id="sym-357775"></a>

## SWebAPISchemaOperationParameterRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationParameterRow.cpp, строка 9 · function

```
void SWebAPISchemaOperationParameterRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationParameterViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–72

```
11 Объявляет — const FSlateBrush* ArrayIcon = FAppStyle::GetBrush(TEXT("Graph.ArrayPin.Connected"));
12 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("Graph.Pin.Connected"));
14 Объявляет — const FSlateColor TypeColor = InViewModel->GetPinColor();
16 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBox) .WidthOverride(20) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([&, ArrayIcon, Icon] { return ViewModel->IsArray() ? ArrayIcon : Icon; }) .ColorAndOpacity(TypeColor) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PlacementBrowser.Asset.Name") .Text(InViewModel->GetLabel()) ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357776"></a>

## SWebAPISchemaOperationParameterRow::Construct::__anon377345d10102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationParameterRow.cpp, строка 41 · function

```
SWebAPISchemaOperationParameterRow::Construct::__anon377345d10102
```

Лямбда AST · строки 41–45

```
40 Захват лямбды — [&, ArrayIcon, Icon]
42 Возвращает ViewModel->IsArray() ? ArrayIcon : Icon
```

<a id="sym-357777"></a>

## SWebAPISchemaOperationParameterRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationParameterRow.h, строка 16 · function

```
SWebAPISchemaOperationParameterRow::SLATE_BEGIN_ARGS(SWebAPISchemaOperationParameterRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357778"></a>

## SWebAPISchemaOperationParameterRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationParameterRow.h, строка 21 · prototype

```
void SWebAPISchemaOperationParameterRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationParameterViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357775)

<a id="sym-357779"></a>

## SWebAPISchemaOperationRequestRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRequestRow.cpp, строка 9 · function

```
void SWebAPISchemaOperationRequestRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationRequestViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–58

```
11 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357780"></a>

## SWebAPISchemaOperationRequestRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRequestRow.h, строка 18 · function

```
SWebAPISchemaOperationRequestRow::SLATE_BEGIN_ARGS(SWebAPISchemaOperationRequestRow)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-357781"></a>

## SWebAPISchemaOperationRequestRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRequestRow.h, строка 23 · prototype

```
void SWebAPISchemaOperationRequestRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationRequestViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357779)

<a id="sym-357782"></a>

## SWebAPISchemaOperationResponseRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationResponseRow.cpp, строка 9 · function

```
void SWebAPISchemaOperationResponseRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationResponseViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–59

```
11 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357783"></a>

## SWebAPISchemaOperationResponseRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationResponseRow.h, строка 18 · function

```
SWebAPISchemaOperationResponseRow::SLATE_BEGIN_ARGS(SWebAPISchemaOperationResponseRow)
```

AST · строки 18–19

```
19 Пустое тело функции.
```

<a id="sym-357784"></a>

## SWebAPISchemaOperationResponseRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationResponseRow.h, строка 23 · prototype

```
void SWebAPISchemaOperationResponseRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationResponseViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357782)

<a id="sym-357785"></a>

## SWebAPISchemaOperationRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRow.cpp, строка 13 · function

```
void SWebAPISchemaOperationRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 13–125

```
15 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .IsEnabled(InViewModel, &FWebAPIOperationViewModel::GetShouldGenerate, true) .Content() [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) // hide drawn border .Padding(4) [ SNew(SBox) [ SNew(SVerticalBox) // Main row + SVerticalBox::Slot() .Padding(0) [ SNew(SHorizontalBox) // Generation Toggle + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBox) .IsEnabled(InViewModel->GetService().Get(), &FWebAPIServiceViewModel::GetShouldGenerate) .WidthOverride(20) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([InViewModel](const ECheckBoxState InCheckState) { InViewModel->SetShouldGenerate(InCheckState == ECheckBoxState::Checked); }) .IsChecked_Lambda([InViewModel] { return InViewModel->GetShouldGenerate(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] ] // HTTP Verb + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBorder) .IsEnabled(InViewModel, &FWebAPIOperationViewModel::GetShouldGenerate, true) .BorderImage(FWebAPIEditorStyle::Get().GetBrush("WebAPI.TreeView.LabelBackground")) [ SNew(SBox) .WidthOverride(60) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetVerb()) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] ] ] // Operation Label + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBox) .IsEnabled(InViewModel, &FWebAPIOperationViewModel::GetShouldGenerate, true) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .TextStyle(FAppStyle::Get(), "PlacementBrowser.Asset.Name") ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] // Path row + SVerticalBox::Slot() .Padding(0) [ SNew(SHorizontalBox) // Operation Path + SHorizontalBox::Slot() // 20 = Generation Toggle checkbox width .Padding(20, 9, 0, 1) .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .Text(InViewModel->GetRichPath()) ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357786"></a>

## SWebAPISchemaOperationRow::Construct::__anond2b168700102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRow.cpp, строка 47 · function

```
SWebAPISchemaOperationRow::Construct::__anond2b168700102(const ECheckBoxState InCheckState)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — [InViewModel]
47 Вызывает InViewModel->SetShouldGenerate(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-357787"></a>

## SWebAPISchemaOperationRow::Construct::__anond2b168700202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRow.cpp, строка 49 · function

```
SWebAPISchemaOperationRow::Construct::__anond2b168700202
```

Лямбда AST · строки 49–49

```
48 Захват лямбды — [InViewModel]
49 Возвращает InViewModel->GetShouldGenerate(false) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-357788"></a>

## SWebAPISchemaOperationRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRow.h, строка 16 · function

```
SWebAPISchemaOperationRow::SLATE_BEGIN_ARGS(SWebAPISchemaOperationRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357789"></a>

## SWebAPISchemaOperationRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaOperationRow.h, строка 21 · prototype

```
void SWebAPISchemaOperationRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIOperationViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357785)

<a id="sym-357790"></a>

## SWebAPISchemaParameterRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaParameterRow.cpp, строка 12 · function

```
void SWebAPISchemaParameterRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIParameterViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 12–71

```
14 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBox) [ SNew(SHorizontalBox) // Model Type + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBorder) .BorderImage(FWebAPIEditorStyle::Get().GetBrush("WebAPI.TreeView.LabelBackground")) [ SNew(SBox) .WidthOverride(60) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ModelType", "Param")) .Font(FAppStyle::Get().GetFontStyle("SmallFontBold")) .TransformPolicy(ETextTransformPolicy::ToUpper) ] ] ] + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ], InViewModel, InOwnerTableView)
70 Операция — ;
```

<a id="sym-357791"></a>

## SWebAPISchemaParameterRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaParameterRow.h, строка 16 · function

```
SWebAPISchemaParameterRow::SLATE_BEGIN_ARGS(SWebAPISchemaParameterRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357792"></a>

## SWebAPISchemaParameterRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaParameterRow.h, строка 21 · prototype

```
void SWebAPISchemaParameterRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIParameterViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357790)

<a id="sym-357793"></a>

## SWebAPISchemaPropertyRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaPropertyRow.cpp, строка 9 · function

```
void SWebAPISchemaPropertyRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIPropertyViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 9–71

```
11 Объявляет — const FSlateBrush* ArrayIcon = FAppStyle::GetBrush(TEXT("Graph.ArrayPin.Connected"));
12 Объявляет — const FSlateBrush* Icon = FAppStyle::GetBrush(TEXT("Graph.Pin.Connected"));
13 Объявляет — const FSlateColor TypeColor = InViewModel->GetPinColor();
15 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .ToolTipText(InViewModel->GetTooltip()) .BorderBackgroundColor(FLinearColor(0,0,0,0)) .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBox) .WidthOverride(20) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image_Lambda([&, ArrayIcon, Icon] { return ViewModel->IsArray() ? ArrayIcon : Icon; }) .ColorAndOpacity(TypeColor) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Fill) .Padding(0) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "PlacementBrowser.Asset.Name") .Text(InViewModel->GetLabel()) ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357794"></a>

## SWebAPISchemaPropertyRow::Construct::__anon01b560840102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaPropertyRow.cpp, строка 40 · function

```
SWebAPISchemaPropertyRow::Construct::__anon01b560840102
```

Лямбда AST · строки 40–44

```
39 Захват лямбды — [&, ArrayIcon, Icon]
41 Возвращает ViewModel->IsArray() ? ArrayIcon : Icon
```

<a id="sym-357795"></a>

## SWebAPISchemaPropertyRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaPropertyRow.h, строка 16 · function

```
SWebAPISchemaPropertyRow::SLATE_BEGIN_ARGS(SWebAPISchemaPropertyRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357796"></a>

## SWebAPISchemaPropertyRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaPropertyRow.h, строка 21 · prototype

```
void SWebAPISchemaPropertyRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIPropertyViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357793)

<a id="sym-357797"></a>

## SWebAPISchemaServiceRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaServiceRow.cpp, строка 10 · function

```
void SWebAPISchemaServiceRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIServiceViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 10–70

```
12 Вызывает SWebAPISchemaTreeTableRow::Construct( SWebAPISchemaTreeTableRow::FArguments() .Content() [ SNew(SBorder) .BorderBackgroundColor(FLinearColor(0,0,0,0)) // hide drawn border .Padding(4) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0) .AutoWidth() [ SNew(SBox) .WidthOverride(20) .HeightOverride(20) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCheckBox) .OnCheckStateChanged_Lambda([InViewModel](const ECheckBoxState InCheckState) { InViewModel->SetShouldGenerate(InCheckState == ECheckBoxState::Checked); }) .IsChecked_Lambda([InViewModel] { return InViewModel->GetShouldGenerate() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ] ] + SHorizontalBox::Slot() .Padding(0) .FillWidth(1.0f) [ SNew(SBox) .IsEnabled(InViewModel, &FWebAPIServiceViewModel::GetShouldGenerate) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(9, 0, 0, 1) .VAlign(VAlign_Center) [ SNew(STextBlock) .IsEnabled(InViewModel, &FWebAPIServiceViewModel::GetShouldGenerate) .Text(InViewModel->GetLabel()) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNullWidget::NullWidget ] ] ] ] ] ], InViewModel, InOwnerTableView)
```

<a id="sym-357798"></a>

## SWebAPISchemaServiceRow::Construct::__anon15a75b300102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaServiceRow.cpp, строка 34 · function

```
SWebAPISchemaServiceRow::Construct::__anon15a75b300102(const ECheckBoxState InCheckState)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [InViewModel]
34 Вызывает InViewModel->SetShouldGenerate(InCheckState == ECheckBoxState::Checked)
```

<a id="sym-357799"></a>

## SWebAPISchemaServiceRow::Construct::__anon15a75b300202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaServiceRow.cpp, строка 36 · function

```
SWebAPISchemaServiceRow::Construct::__anon15a75b300202
```

Лямбда AST · строки 36–36

```
35 Захват лямбды — [InViewModel]
36 Возвращает InViewModel->GetShouldGenerate() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-357800"></a>

## SWebAPISchemaServiceRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaServiceRow.h, строка 16 · function

```
SWebAPISchemaServiceRow::SLATE_BEGIN_ARGS(SWebAPISchemaServiceRow)
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-357801"></a>

## SWebAPISchemaServiceRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaServiceRow.h, строка 21 · prototype

```
void SWebAPISchemaServiceRow::Construct(const FArguments & InArgs,const TSharedRef<FWebAPIServiceViewModel> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357797)

<a id="sym-357802"></a>

## GetEntryAbove

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.cpp, строка 11 · function

```
TSharedPtr<IWebAPIViewModel> GetEntryAbove(TSharedPtr<IWebAPIViewModel> InEntry)
```

AST · строки 11–27

```
13 Объявляет — const TSharedPtr<IWebAPIViewModel> Outer = InEntry->GetParent();
14 Если (Outer)
16   Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> Children;
17   Вызывает Outer->GetChildren(Children)
18   Цикл — for (int32 Index = 1; Index < Children.Num(); Index++)
20     Если (Children[Index] == InEntry)
22       Возвращает Children[Index - 1]
26 Возвращает nullptr
```

<a id="sym-357803"></a>

## GetEntryBelow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.cpp, строка 29 · function

```
TSharedPtr<IWebAPIViewModel> GetEntryBelow(TSharedPtr<IWebAPIViewModel> InEntry)
```

AST · строки 29–45

```
31 Объявляет — const TSharedPtr<IWebAPIViewModel> Outer = InEntry->GetParent();
32 Если (Outer)
34   Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> Children;
35   Вызывает Outer->GetChildren(Children)
36   Цикл — for (int32 Index = 0; Index < Children.Num() - 1; Index++)
38     Если (Children[Index] == InEntry)
40       Возвращает Children[Index + 1]
44 Возвращает nullptr
```

<a id="sym-357804"></a>

## SWebAPISchemaTreeTableRow::DECLARE_DELEGATE_OneParam

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.h, строка 21 · prototype

```
SWebAPISchemaTreeTableRow::DECLARE_DELEGATE_OneParam(FOnColumnWidthChanged,float)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColumnWidthChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-357805"></a>

## SWebAPISchemaTreeTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.h, строка 24 · function

```
SWebAPISchemaTreeTableRow::SLATE_BEGIN_ARGS(SWebAPISchemaTreeTableRow)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-357806"></a>

## SWebAPISchemaTreeTableRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.h, строка 33 · prototype

```
void SWebAPISchemaTreeTableRow::Construct(const FArguments & InArgs,const TSharedRef<ItemType> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0358.md#sym-357807)

<a id="sym-357807"></a>

## SWebAPISchemaTreeTableRow::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPISchemaTreeTableRow.inl, строка 8 · function

```
void SWebAPISchemaTreeTableRow::Construct(const FArguments & InArgs,const TSharedRef<ItemType> & InViewModel,const TSharedRef<STableViewBase> & InOwnerTableView)
```

AST · строки 8–27

```
10 Записывает в ViewModel значение InViewModel
12 Объявляет — typename FSuperRowType::FArguments InnerArgs;
13 Операция — InnerArgs .Padding(0) .Content() [ // Wrap in border to use common Tooltip getter SNew(SBorder) .BorderBackgroundColor(FLinearColor(0, 0, 0, 0)) .ToolTipText(InViewModel->GetTooltip()) [ InArgs._Content.Widget ] ]
26 Вызывает STableRow<TSharedRef<ItemType>>::Construct(MoveTemp(InnerArgs), InOwnerTableView)
```

<a id="sym-357808"></a>

## FWebAPITreeViewFilterContext::FWebAPITreeViewFilterContext

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 36 · function

```
FWebAPITreeViewFilterContext::FWebAPITreeViewFilterContext(const FText & InString)
```

AST · строки 36–39

```
37 Инициализирует — : String(InString)
38 Пустое тело функции.
```

<a id="sym-357809"></a>

## FWebAPITreeViewFilterContext::TestBasicStringExpression

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 41 · function

```
bool FWebAPITreeViewFilterContext::TestBasicStringExpression(const FTextFilterString & InValue,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

AST · строки 41–44

```
43 Возвращает TextFilterUtils::TestBasicStringExpression(String.ToString(), InValue, InTextComparisonMode)
```

<a id="sym-357810"></a>

## FWebAPITreeViewFilterContext::TestComplexExpression

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 46 · function

```
bool FWebAPITreeViewFilterContext::TestComplexExpression(const FName & InKey,const FTextFilterString & InValue,const ETextFilterComparisonOperation InComparisonOperation,const ETextFilterTextComparisonMode InTextComparisonMode) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-357811"></a>

## SWebAPITreeView::Construct

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 55 · function

```
void SWebAPITreeView::Construct(const FArguments & InArgs,const FText & InLabel,const TArray<FTreeItemType> & InTreeViewItems)
```

AST · строки 55–96

```
57 Объявляет — static const FName ColumnName("Name");
59 Записывает в TreeViewItems значение InTreeViewItems
60 Записывает в TextFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)
62 Записывает в TreeViewWidget значение SNew(STreeView<FTreeItemType>) .SelectionMode(ESelectionMode::Multi) .TreeItemsSource(&FilteredTreeViewItems) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnGetChildren(this, &SWebAPITreeView::GetTreeItemChildren) .OnGenerateRow(this, &SWebAPITreeView::GenerateRow) .HeaderRow( SNew(SHeaderRow) .Visibility(EVisibility::Visible) +SHeaderRow::Column(ColumnName) .DefaultLabel(InLabel) )
76 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SSearchBox) .OnTextChanged(this, &SWebAPITreeView::OnFilterTextChanged) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, TreeViewWidget.ToSharedRef()) [ TreeViewWidget.ToSharedRef() ] ] ]
```

<a id="sym-357812"></a>

## SWebAPITreeView::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 98 · function

```
void SWebAPITreeView::Refresh(const TArray<TSharedPtr<IWebAPIViewModel>> & InTreeViewModels)
```

AST · строки 98–160

```
100 Если (!TreeViewWidget.IsValid())
102   Завершает вызов без значения
105 Если (!InTreeViewModels.IsEmpty())
107   Записывает в TreeViewItems значение InTreeViewModels
110 Объявляет — TUniqueFunction<void(const FTreeItemType&)> ExpandRecursive = [&](const FTreeItemType& InParent) { if(!InParent->ShouldExpandByDefault()) { return; } TreeViewWidget->SetItemExpansion(InParent, true); TArray<TSharedPtr<IWebAPIViewModel>> Children; InParent->GetChildren(Children); Algo::ForEach(Children, [&ExpandRecursive](const FTreeItemType& InChild) { ExpandRecursive(InChild); }); };
127 Вызывает Algo::ForEach(TreeViewItems, [&ExpandRecursive](const FTreeItemType& InChild) { ExpandRecursive(InChild); })
132 Если (FilterText.IsEmpty())
134   Записывает в FilteredTreeViewItems значение TreeViewItems
136 Иначе
138   Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> AllTreeViewItems;
141   Перебор — for(const FTreeItemType& TreeViewItem : TreeViewItems)
143     Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> TreeViewItemChildren;
144     Вызывает TreeViewItem->GetChildren(AllTreeViewItems)
147     Вызывает TreeViewWidget->SetItemExpansion(TreeViewItem, true)
150   Перебор — for(const FTreeItemType& TreeViewItem : AllTreeViewItems)
152     Если (TextFilter->TestTextFilter(FWebAPITreeViewFilterContext(TreeViewItem->GetLabel())))
154       Вызывает FilteredTreeViewItems.Add(TreeViewItem)
159 Вызывает TreeViewWidget->RequestTreeRefresh()
```

<a id="sym-357813"></a>

## SWebAPITreeView::Refresh::__anon72f2c0c10102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 111 · function

```
SWebAPITreeView::Refresh::__anon72f2c0c10102(const FTreeItemType& InParent)
```

Лямбда AST · строки 111–125

```
110 Захват лямбды — [&]
112 Если (!InParent->ShouldExpandByDefault())
114   Завершает вызов без значения
117 Вызывает TreeViewWidget->SetItemExpansion(InParent, true)
119 Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> Children;
120 Вызывает InParent->GetChildren(Children)
121 Вызывает Algo::ForEach(Children, [&ExpandRecursive](const FTreeItemType& InChild) { ExpandRecursive(InChild); })
```

<a id="sym-357814"></a>

## SWebAPITreeView::Refresh::__anon72f2c0c10102::__anon72f2c0c10202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 122 · function

```
SWebAPITreeView::Refresh::__anon72f2c0c10102::__anon72f2c0c10202(const FTreeItemType& InChild)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — [&ExpandRecursive]
123 Вызывает ExpandRecursive(InChild)
```

<a id="sym-357815"></a>

## SWebAPITreeView::Refresh::__anon72f2c0c10302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 128 · function

```
SWebAPITreeView::Refresh::__anon72f2c0c10302(const FTreeItemType& InChild)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — [&ExpandRecursive]
129 Вызывает ExpandRecursive(InChild)
```

<a id="sym-357816"></a>

## SWebAPITreeView::GetTreeItemChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 162 · function

```
void SWebAPITreeView::GetTreeItemChildren(FTreeItemType InObject,TArray<FTreeItemType> & OutChildren)
```

AST · строки 162–170

```
164 Если (!InObject.IsValid() || !InObject->IsValid())
166   Завершает вызов без значения
169 Вызывает InObject->GetChildren(OutChildren)
```

<a id="sym-357817"></a>

## SWebAPITreeView::OnFilterTextChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 172 · function

```
void SWebAPITreeView::OnFilterTextChanged(const FText & InSearchText)
```

AST · строки 172–179

```
174 Записывает в FilterText значение InSearchText
175 Вызывает FilteredTreeViewItems.Reset()
176 Вызывает TextFilter->SetFilterText(FilterText)
178 Вызывает Refresh()
```

<a id="sym-357818"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 182 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<IWebAPIViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 182–246

```
184 Вызывает check(InViewModel.IsValid())
186 Объявляет — const FName ViewModelTypeName = InViewModel->GetViewModelTypeName();
188 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Service)
190   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIServiceViewModel>(InViewModel), InOwnerTable)
193 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Operation)
195   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIOperationViewModel>(InViewModel), InOwnerTable)
198 Если (ViewModelTypeName == IWebAPIViewModel::NAME_OperationRequest)
200   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIOperationRequestViewModel>(InViewModel), InOwnerTable)
203 Если (ViewModelTypeName == IWebAPIViewModel::NAME_OperationParameter)
205   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIOperationParameterViewModel>(InViewModel), InOwnerTable)
208 Если (ViewModelTypeName == IWebAPIViewModel::NAME_OperationResponse)
210   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIOperationResponseViewModel>(InViewModel), InOwnerTable)
213 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Model)
215   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIModelViewModel>(InViewModel), InOwnerTable)
218 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Property)
220   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIPropertyViewModel>(InViewModel), InOwnerTable)
223 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Enum)
225   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIEnumViewModel>(InViewModel), InOwnerTable)
228 Если (ViewModelTypeName == IWebAPIViewModel::NAME_EnumValue)
230   Возвращает GenerateRow(StaticCastSharedPtr<FWebAPIEnumValueViewModel>(InViewModel), InOwnerTable)
233 Если (ViewModelTypeName == IWebAPIViewModel::NAME_Parameter)
235   Возвращает GenerateRow<FWebAPIParameterViewModel>(StaticCastSharedPtr<FWebAPIParameterViewModel>(InViewModel), InOwnerTable)
238 Объявляет — TSharedRef<STableRow<FTreeItemType>> Row = SNew(STableRow<FTreeItemType>, InOwnerTable) [ SNew(STextBlock) .Text(InViewModel->GetLabel()) ];
245 Возвращает Row
```

<a id="sym-357819"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 249 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIServiceViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 249–252

```
251 Возвращает SNew(SWebAPISchemaServiceRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357820"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 255 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 255–258

```
257 Возвращает SNew(SWebAPISchemaOperationRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357821"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 261 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationRequestViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 261–264

```
263 Возвращает SNew(SWebAPISchemaOperationRequestRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357822"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 267 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationParameterViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 267–270

```
269 Возвращает SNew(SWebAPISchemaOperationParameterRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357823"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 273 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationResponseViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 273–276

```
275 Возвращает SNew(SWebAPISchemaOperationResponseRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357824"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 279 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIModelViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 279–282

```
281 Возвращает SNew(SWebAPISchemaModelRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357825"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 285 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIPropertyViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 285–288

```
287 Возвращает SNew(SWebAPISchemaPropertyRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357826"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 291 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIEnumViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 291–294

```
293 Возвращает SNew(SWebAPISchemaEnumRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357827"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 297 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIEnumValueViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 297–300

```
299 Возвращает SNew(SWebAPISchemaEnumValueRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357828"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.cpp, строка 303 · function

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIParameterViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Границы Ctags · строки 303–306

```
305 Возвращает SNew(SWebAPISchemaParameterRow, InViewModel.ToSharedRef(), InOwnerTable)
```

<a id="sym-357829"></a>

## SWebAPITreeView::SLATE_BEGIN_ARGS

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 33 · function

```
SWebAPITreeView::SLATE_BEGIN_ARGS(SWebAPITreeView)
```

AST · строки 33–35

```
34 Инициализирует — : _OnSelectionChanged()
35 Пустое тело функции.
```

<a id="sym-357830"></a>

## SWebAPITreeView::SLATE_EVENT

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 36 · prototype

```
SWebAPITreeView::SLATE_EVENT(FOnSelectionChanged,OnSelectionChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-357831"></a>

## SWebAPITreeView::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 43 · prototype

```
void SWebAPITreeView::Refresh(const TArray<TSharedPtr<IWebAPIViewModel>> & InTreeViewModels={})
```

[Разбор связанной реализации](symbols-0358.md#sym-357812)

Комментарий исходника

```
Refresh the tree view. If new items are provided, they'll be replaced for this widget.
```

<a id="sym-357832"></a>

## SWebAPITreeView::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 47 · prototype

```
void SWebAPITreeView::Refresh(const TArray<TSharedPtr<ViewModelType>> & InTreeViewModels={})
```

[Разбор связанной реализации](symbols-0358.md#sym-357847)

Комментарий исходника

```
Refresh the tree view. If new items are provided, they'll be replaced for this widget.
```

<a id="sym-357833"></a>

## SWebAPITreeView::GetTreeItemChildren

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 51 · prototype

```
void SWebAPITreeView::GetTreeItemChildren(FTreeItemType InObject,TArray<FTreeItemType> & OutChildren)
```

[Разбор связанной реализации](symbols-0358.md#sym-357816)

Комментарий исходника

```
Appends children of the provided Object to OutChildren.
```

<a id="sym-357834"></a>

## SWebAPITreeView::OnFilterTextChanged

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 54 · prototype

```
void SWebAPITreeView::OnFilterTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0358.md#sym-357817)

Комментарий исходника

```
Called when the associated search input changes.
```

<a id="sym-357835"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 58 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<ViewModelType> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

Комментарий исходника

```
Makes the row widget for the provided ViewModel.
```

<a id="sym-357836"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 61 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<IWebAPIViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357818)

<a id="sym-357837"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 64 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIServiceViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357819)

<a id="sym-357838"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 67 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357820)

<a id="sym-357839"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 70 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationRequestViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357821)

<a id="sym-357840"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 73 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationParameterViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357822)

<a id="sym-357841"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 76 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIOperationResponseViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357823)

<a id="sym-357842"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 79 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIModelViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357824)

<a id="sym-357843"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 82 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIPropertyViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357825)

<a id="sym-357844"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 85 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIEnumViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357826)

<a id="sym-357845"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 88 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIEnumValueViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357827)

<a id="sym-357846"></a>

## SWebAPITreeView::GenerateRow

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 91 · prototype

```
TSharedRef<ITableRow> SWebAPITreeView::GenerateRow(TSharedPtr<FWebAPIParameterViewModel> InViewModel,const TSharedRef<STableViewBase> & InOwnerTable)
```

[Разбор связанной реализации](symbols-0358.md#sym-357828)

<a id="sym-357847"></a>

## SWebAPITreeView::Refresh

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 111 · function

```
void SWebAPITreeView::Refresh(const TArray<TSharedPtr<ViewModelType>> & InTreeViewModels)
```

AST · строки 111–119

```
113 Объявляет — TArray<TSharedPtr<IWebAPIViewModel>> CastTreeViewModels;
114 Вызывает Algo::Transform(InTreeViewModels, CastTreeViewModels, [](const TSharedPtr<ViewModelType>& InItem) { return InItem; })
118 Вызывает Refresh(MoveTemp(CastTreeViewModels))
```

<a id="sym-357848"></a>

## SWebAPITreeView::Refresh::__anon7d2ac5a60102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Details/Widgets/SWebAPITreeView.h, строка 115 · function

```
SWebAPITreeView::Refresh::__anon7d2ac5a60102(const TSharedPtr<ViewModelType>& InItem)
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Возвращает InItem
```

<a id="sym-357849"></a>

## UE::WebAPI::WebAPIModelCompositionType::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPICompositeModel.cpp, строка 9 · function

```
const FString & UE::WebAPI::WebAPIModelCompositionType::ToString(const EWebAPIModelCompositionType & InEnumValue)
```

Границы Ctags · строки 9–18

```
11 Объявляет — static TMap<EWebAPIModelCompositionType, FString> EnumNames = { { EWebAPIModelCompositionType::Single, TEXT("Single") }, { EWebAPIModelCompositionType::Multiple, TEXT("Multiple") }, { EWebAPIModelCompositionType::All, TEXT("All") } };
17 Возвращает EnumNames[InEnumValue]
```

<a id="sym-357850"></a>

## UE::WebAPI::WebAPIModelCompositionType::FromString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPICompositeModel.cpp, строка 20 · function

```
const EWebAPIModelCompositionType & UE::WebAPI::WebAPIModelCompositionType::FromString(const FString & InStringValue)
```

Границы Ctags · строки 20–29

```
22 Объявляет — static TMap<FString, EWebAPIModelCompositionType> EnumValues = { { TEXT("Single"), EWebAPIModelCompositionType::Single }, { TEXT("Multiple"), EWebAPIModelCompositionType::Multiple }, { TEXT("All"), EWebAPIModelCompositionType::All }, };
28 Возвращает EnumValues[InStringValue]
```

<a id="sym-357851"></a>

## UWebAPICompositeModel::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPICompositeModel.cpp, строка 32 · function

```
FString UWebAPICompositeModel::GetSortKey() const
```

Возвращает результат Name.ToString с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Name.ToString(true)
```

<a id="sym-357852"></a>

## UWebAPICompositeModel::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPICompositeModel.cpp, строка 37 · function

```
void UWebAPICompositeModel::SetNamespace(const FString & InNamespace)
```

AST · строки 37–45

```
39 Вызывает Super::SetNamespace(InNamespace)
41 Если (Name.HasTypeInfo() && !Name.TypeInfo->bIsBuiltinType)
43   Записывает в Name.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357853"></a>

## UWebAPIEnum::AddValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 7 · function

```
TObjectPtr<UWebAPIEnumValue> UWebAPIEnum::AddValue()
```

AST · строки 7–10

```
9 Возвращает Values.Add_GetRef(NewObject<UWebAPIEnumValue>(this))
```

<a id="sym-357854"></a>

## UWebAPIEnum::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 12 · function

```
FString UWebAPIEnum::GetSortKey() const
```

Возвращает результат Name.ToString с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает Name.ToString(true)
```

<a id="sym-357855"></a>

## UWebAPIEnum::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 17 · function

```
void UWebAPIEnum::SetNamespace(const FString & InNamespace)
```

AST · строки 17–25

```
19 Вызывает Super::SetNamespace(InNamespace)
21 Если (Name.HasTypeInfo() && !Name.TypeInfo->bIsBuiltinType)
23   Записывает в Name.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357856"></a>

## UWebAPIEnum::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 27 · function

```
void UWebAPIEnum::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 27–35

```
29 Вызывает Super::Visit(InVisitor)
31 Перебор — for(const TObjectPtr<UWebAPIEnumValue>& Value : Values)
33   Вызывает Value->Visit(InVisitor)
```

<a id="sym-357857"></a>

## UWebAPIEnum::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 37 · function

```
bool UWebAPIEnum::ToJson(TSharedPtr<FJsonObject> & OutJson)
```

Возвращает результат IWebAPISchemaObjectInterface::ToJson с аргументами OutJson. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает IWebAPISchemaObjectInterface::ToJson(OutJson)
```

<a id="sym-357858"></a>

## UWebAPIEnum::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 42 · function

```
FString UWebAPIEnum::GetDefaultValue(bool bQualified) const
```

AST · строки 42–57

```
44 Если (!DefaultValue.IsEmpty())
46   Возвращает bQualified ? Name.ToString() + TEXT("::") + DefaultValue : DefaultValue
51 Объявляет — const FString Prefix = TEXT("EV");
52 Возвращает !Values.IsEmpty() ? bQualified ? Name.ToString() + TEXT("::") + Values[0]->Name.ToMemberName(Prefix) : Values[0]->Name.ToMemberName(Prefix) : TEXT("")
```

<a id="sym-357859"></a>

## UWebAPIEnum::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 59 · function

```
void UWebAPIEnum::BindToTypeInfo()
```

AST · строки 59–73

```
61 Вызывает Super::BindToTypeInfo()
63 Вызывает check(Name.HasTypeInfo())
65 Если (!Name.TypeInfo->bIsBuiltinType && Name.TypeInfo->GetModel() == nullptr)
67   Вызывает Name.TypeInfo->SetModel(this)
68   Если (Name.TypeInfo->DefaultValue.IsEmpty())
70     Записывает в Name.TypeInfo->DefaultValue значение GetDefaultValue()
```

<a id="sym-357860"></a>

## UWebAPIEnum::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 76 · function

```
void UWebAPIEnum::SetCodeText(const FString & InCodeText)
```

Выполняет присваивание GeneratedCodeText из InCodeText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в GeneratedCodeText значение InCodeText
```

<a id="sym-357861"></a>

## UWebAPIEnum::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIEnum.cpp, строка 81 · function

```
void UWebAPIEnum::AppendCodeText(const FString & InCodeText)
```

AST · строки 81–84

```
83 Обновляет GeneratedCodeText операцией += с TEXT("\n") + InCodeText
```

<a id="sym-357862"></a>

## UWebAPIProperty::IsRequired

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 15 · function

```
bool UWebAPIProperty::IsRequired() const
```

AST · строки 15–18

```
17 Возвращает bIsRequired
```

<a id="sym-357863"></a>

## UWebAPIProperty::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 20 · function

```
void UWebAPIProperty::SetNamespace(const FString & InNamespace)
```

AST · строки 20–27

```
22 Вызывает Super::SetNamespace(InNamespace)
23 Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
25   Записывает в Type.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357864"></a>

## UWebAPIProperty::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 29 · function

```
FString UWebAPIProperty::GetDefaultValue(bool bQualified) const
```

AST · строки 29–69

```
31 Если (!DefaultValue.IsEmpty())
33   Возвращает DefaultValue
36 Если (!bIsArray && Type.HasTypeInfo() && !Type.TypeInfo->DefaultValue.IsEmpty())
38   Возвращает Type.TypeInfo->GetDefaultValue(bQualified)
41 Объявляет — UWebAPIDefinition* OwningDefinition = GetTypedOuter<UWebAPIDefinition>();
42 Вызывает check(OwningDefinition)
44 Если (Type.HasTypeInfo())
46   Если (const UObject* Model = Type.TypeInfo->GetModel())
48     Если (const UWebAPIEnum* Enum = Cast<UWebAPIEnum>(Model))
50       Возвращает Enum->GetDefaultValue(bQualified)
56 Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType && Type.TypeInfo->IsEnum())
58   Если (bQualified)
60     Возвращает Type.TypeInfo.ToString() + TEXT("::") + OwningDefinition->GetProviderSettings().GetUnsetEnumValueName()
62   Иначе
64     Возвращает OwningDefinition->GetProviderSettings().GetUnsetEnumValueName()
68 Возвращает TEXT("")
```

<a id="sym-357865"></a>

## UWebAPIProperty::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 72 · function

```
EDataValidationResult UWebAPIProperty::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 72–83

```
74 Объявляет — EDataValidationResult ValidationResult = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
76 Если (Name.ToString(true).IsEmpty())
78   Вызывает Context.AddError(LOCTEXT("Missing_Name", "Property missing name"))
79   Записывает в ValidationResult значение EDataValidationResult::Invalid
82 Возвращает ValidationResult
```

<a id="sym-357866"></a>

## UWebAPIModel::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 86 · function

```
FString UWebAPIModel::GetSortKey() const
```

Возвращает результат Name.ToString с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Name.ToString(true)
```

<a id="sym-357867"></a>

## UWebAPIModel::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 91 · function

```
void UWebAPIModel::SetNamespace(const FString & InNamespace)
```

AST · строки 91–104

```
93 Вызывает Super::SetNamespace(InNamespace)
95 Если (Name.HasTypeInfo())
97   Записывает в Name.TypeInfo->Namespace значение InNamespace
100 Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
102   Записывает в Type.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357868"></a>

## UWebAPIModel::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 106 · function

```
void UWebAPIModel::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 106–114

```
108 Вызывает Super::Visit(InVisitor)
110 Перебор — for(const TObjectPtr<UWebAPIProperty>& Property : Properties)
112   Вызывает Property->Visit(InVisitor)
```

<a id="sym-357869"></a>

## UWebAPIModel::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 116 · function

```
void UWebAPIModel::BindToTypeInfo()
```

AST · строки 116–126

```
118 Вызывает Super::BindToTypeInfo()
120 Вызывает check(Name.HasTypeInfo())
122 Если (!Name.TypeInfo->bIsBuiltinType && Name.TypeInfo->GetModel() == nullptr)
124   Вызывает Name.TypeInfo->SetModel(this)
```

<a id="sym-357870"></a>

## UWebAPIModel::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 129 · function

```
void UWebAPIModel::SetCodeText(const FString & InCodeText)
```

Выполняет присваивание GeneratedCodeText из InCodeText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в GeneratedCodeText значение InCodeText
```

<a id="sym-357871"></a>

## UWebAPIModel::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 134 · function

```
void UWebAPIModel::AppendCodeText(const FString & InCodeText)
```

AST · строки 134–137

```
136 Обновляет GeneratedCodeText операцией += с TEXT("\n") + InCodeText
```

<a id="sym-357872"></a>

## UWebAPIModel::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIModel.cpp, строка 139 · function

```
EDataValidationResult UWebAPIModel::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 139–150

```
141 Объявляет — EDataValidationResult ValidationResult = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
143 Если (Name.ToString(true).IsEmpty())
145   Вызывает Context.AddError(LOCTEXT("Missing_Model_Name", "Model missing name"))
146   Записывает в ValidationResult значение EDataValidationResult::Invalid
149 Возвращает ValidationResult
```

<a id="sym-357873"></a>

## UE::WebAPI::WebAPIParameterStorage::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 11 · function

```
const FString & UE::WebAPI::WebAPIParameterStorage::ToString(const EWebAPIParameterStorage & InEnumValue)
```

Границы Ctags · строки 11–22

```
13 Объявляет — static TMap<EWebAPIParameterStorage, FString> EnumNames = { { EWebAPIParameterStorage::Path, TEXT("Path") }, { EWebAPIParameterStorage::Query, TEXT("Query") }, { EWebAPIParameterStorage::Header, TEXT("Header") }, { EWebAPIParameterStorage::Cookie, TEXT("Cookie") }, { EWebAPIParameterStorage::Body, TEXT("Body") } };
21 Возвращает EnumNames[InEnumValue]
```

<a id="sym-357874"></a>

## UE::WebAPI::WebAPIParameterStorage::FromString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 24 · function

```
const EWebAPIParameterStorage & UE::WebAPI::WebAPIParameterStorage::FromString(const FString & InStringValue)
```

Границы Ctags · строки 24–35

```
26 Объявляет — static TMap<FString, EWebAPIParameterStorage> EnumValues = { { TEXT("Path"), EWebAPIParameterStorage::Path }, { TEXT("Query"), EWebAPIParameterStorage::Query }, { TEXT("Header"), EWebAPIParameterStorage::Header }, { TEXT("Cookie"), EWebAPIParameterStorage::Cookie }, { TEXT("Body"), EWebAPIParameterStorage::Body } };
34 Возвращает EnumValues[InStringValue]
```

<a id="sym-357875"></a>

## UWebAPIOperationParameter::IsRequired

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 38 · function

```
bool UWebAPIOperationParameter::IsRequired() const
```

AST · строки 38–42

```
41 Возвращает Storage == EWebAPIParameterStorage::Path || Super::IsRequired()
```

<a id="sym-357876"></a>

## UWebAPIOperationParameter::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 44 · function

```
void UWebAPIOperationParameter::SetNamespace(const FString & InNamespace)
```

AST · строки 44–51

```
46 Вызывает Super::SetNamespace(InNamespace)
47 Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
49   Записывает в Type.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357877"></a>

## UWebAPIOperationRequest::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 53 · function

```
void UWebAPIOperationRequest::SetNamespace(const FString & InNamespace)
```

AST · строки 53–60

```
55 Вызывает Super::SetNamespace(InNamespace)
56 Если (Type.HasTypeInfo() && !Type.TypeInfo->bIsBuiltinType)
58   Записывает в Type.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357878"></a>

## UWebAPIOperationRequest::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 62 · function

```
void UWebAPIOperationRequest::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 62–70

```
64 Вызывает Super::Visit(InVisitor)
66 Перебор — for(const TObjectPtr<UWebAPIOperationParameter>& Parameter : Parameters)
68   Вызывает Parameter->Visit(InVisitor)
```

<a id="sym-357879"></a>

## UWebAPIOperation::UWebAPIOperation

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 72 · function

```
UWebAPIOperation::UWebAPIOperation()
```

AST · строки 72–75

```
74 Записывает в Request значение CreateDefaultSubobject<UWebAPIOperationRequest>(TEXT("Request"))
```

<a id="sym-357880"></a>

## UWebAPIOperation::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 77 · function

```
void UWebAPIOperation::SetNamespace(const FString & InNamespace)
```

AST · строки 77–85

```
79 Вызывает check(Name.HasTypeInfo())
81 Если (Name.HasTypeInfo() && !Name.TypeInfo->bIsBuiltinType)
83   Записывает в Name.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357881"></a>

## UWebAPIOperation::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 87 · function

```
void UWebAPIOperation::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 87–101

```
89 Вызывает IWebAPISchemaObjectInterface::Visit(InVisitor)
91 Вызывает Request->Visit(InVisitor)
92 Перебор — for(const TObjectPtr<UWebAPIOperationResponse>& Response : Responses)
94   Вызывает Response->Visit(InVisitor)
97 Перебор — for(const TObjectPtr<UWebAPIOperationError>& Error : Errors)
99   Вызывает Error->Visit(InVisitor)
```

<a id="sym-357882"></a>

## UWebAPIOperation::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 105 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UWebAPIOperation::BindToTypeInfo()
```

AST · строки 105–113

```
107 Вызывает check(Name.HasTypeInfo())
109 Если (!Name.TypeInfo->GetModel())
111   Вызывает Name.TypeInfo->SetModel(this)
```

<a id="sym-357883"></a>

## UWebAPIOperation::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 118 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UWebAPIOperation::SetCodeText(const FString & InCodeText)
```

Выполняет присваивание GeneratedCodeText из InCodeText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в GeneratedCodeText значение InCodeText
```

<a id="sym-357884"></a>

## UWebAPIOperation::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 123 · function

```
void UWebAPIOperation::AppendCodeText(const FString & InCodeText)
```

AST · строки 123–126

```
125 Обновляет GeneratedCodeText операцией += с TEXT("\n") + InCodeText
```

<a id="sym-357885"></a>

## UWebAPIOperation::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIOperation.cpp, строка 128 · function

```
EDataValidationResult UWebAPIOperation::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 128–138

```
130 Объявляет — EDataValidationResult ValidationResult = Request->IsDataValid(Context);
132 Перебор — for(const TObjectPtr<UWebAPIOperationResponse>& Response : Responses)
134   Записывает в ValidationResult значение CombineDataValidationResults(Response->IsDataValid(Context), ValidationResult)
137 Возвращает ValidationResult
```

<a id="sym-357886"></a>

## UWebAPIParameter::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIParameter.cpp, строка 6 · function

```
void UWebAPIParameter::SetCodeText(const FString & InCodeText)
```

Выполняет присваивание GeneratedCodeText из InCodeText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6–9

```
8 Записывает в GeneratedCodeText значение InCodeText
```

<a id="sym-357887"></a>

## UWebAPIParameter::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIParameter.cpp, строка 11 · function

```
void UWebAPIParameter::AppendCodeText(const FString & InCodeText)
```

AST · строки 11–14

```
13 Обновляет GeneratedCodeText операцией += с TEXT("\n") + InCodeText
```

<a id="sym-357888"></a>

## IWebAPISchemaObjectInterface::GetSortKey

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 16 · function

```
FString IWebAPISchemaObjectInterface::GetSortKey() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает TEXT("")
```

<a id="sym-357889"></a>

## IWebAPISchemaObjectInterface::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 21 · function

```
void IWebAPISchemaObjectInterface::SetNamespace(const FString & InNamespace)
```

AST · строки 21–30

```
23 Вызывает Visit([this, &InNamespace](IWebAPISchemaObjectInterface* InSchemaObject) { if(InSchemaObject != this) { InSchemaObject->SetNamespace(InNamespace); } })
```

<a id="sym-357890"></a>

## IWebAPISchemaObjectInterface::SetNamespace::__anonb64b7f280102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 24 · function

```
IWebAPISchemaObjectInterface::SetNamespace::__anonb64b7f280102(IWebAPISchemaObjectInterface* InSchemaObject)
```

Лямбда AST · строки 24–29

```
23 Захват лямбды — [this, &InNamespace]
25 Если (InSchemaObject != this)
27   Вызывает InSchemaObject->SetNamespace(InNamespace)
```

<a id="sym-357891"></a>

## IWebAPISchemaObjectInterface::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 32 · function

```
void IWebAPISchemaObjectInterface::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 32–36

```
34 Объявляет — IWebAPISchemaObjectInterface* Self = this;
35 Вызывает InVisitor(Self)
```

<a id="sym-357892"></a>

## IWebAPISchemaObjectInterface::ToJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 38 · function

```
bool IWebAPISchemaObjectInterface::ToJson(TSharedPtr<FJsonObject> & OutJson)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–41

```
40 Возвращает false
```

<a id="sym-357893"></a>

## IWebAPISchemaObjectInterface::SetCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 43 · function

```
void IWebAPISchemaObjectInterface::SetCodeText(const FString & InCodeText)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-357894"></a>

## IWebAPISchemaObjectInterface::AppendCodeText

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 45 · function

```
void IWebAPISchemaObjectInterface::AppendCodeText(const FString & InCodeText)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-357895"></a>

## FWebAPINameInfo::FWebAPINameInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 47 · function

```
FWebAPINameInfo::FWebAPINameInfo(const FString & InName,const FString & InJsonName,const FWebAPITypeNameVariant & InTypeInfo)
```

AST · строки 47–55

```
48 Инициализирует — : Name(InName) , JsonName(InJsonName)
51 Если (InTypeInfo == IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Boolean)
53   Записывает в Prefix значение TEXT("b")
```

<a id="sym-357896"></a>

## FWebAPINameInfo::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 57 · function

```
FString FWebAPINameInfo::ToString(bool bInJustName) const
```

AST · строки 57–70

```
59 Если (bInJustName)
61   Возвращает Name
64 Объявляет — FStringFormatNamedArguments FormatArgs;
65 Вызывает FormatArgs.Add(TEXT("BoolPrefix"), Name.Equals(TEXT("bool"), ESearchCase::IgnoreCase) ? TEXT("b") : TEXT(""))
66 Вызывает FormatArgs.Add(TEXT("Prefix"), Prefix)
67 Вызывает FormatArgs.Add(TEXT("Name"), Name)
69 Возвращает FString::Format(TEXT("{BoolPrefix}{Prefix}{Name}"), FormatArgs)
```

<a id="sym-357897"></a>

## FWebAPINameInfo::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 72 · function

```
FString FWebAPINameInfo::ToMemberName(const FString & InPrefix) const
```

AST · строки 72–75

```
74 Возвращает UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(Name, InPrefix)
```

<a id="sym-357898"></a>

## FWebAPINameInfo::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 77 · function

```
FString FWebAPINameInfo::GetDisplayName() const
```

Возвращает результат ToString с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает ToString(true)
```

<a id="sym-357899"></a>

## FWebAPINameInfo::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 82 · function

```
FString FWebAPINameInfo::GetJsonName() const
```

AST · строки 82–85

```
84 Возвращает JsonName.IsEmpty() ? Name : JsonName
```

<a id="sym-357900"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 87 · function

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const TObjectPtr<UWebAPITypeInfo> & InTypeName)
```

AST · строки 87–90

```
88 Инициализирует — : TypeInfo(InTypeName)
89 Пустое тело функции.
```

<a id="sym-357901"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 92 · function

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const FString & InStringName)
```

AST · строки 92–95

```
93 Инициализирует — : TypeString(InStringName)
94 Пустое тело функции.
```

<a id="sym-357902"></a>

## FWebAPITypeNameVariant::FWebAPITypeNameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 97 · function

```
FWebAPITypeNameVariant::FWebAPITypeNameVariant(const TCHAR * InStringName)
```

AST · строки 97–100

```
98 Инициализирует — : TypeString(InStringName)
99 Пустое тело функции.
```

<a id="sym-357903"></a>

## FWebAPITypeNameVariant::HasTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 102 · function

```
bool FWebAPITypeNameVariant::HasTypeInfo() const
```

AST · строки 102–110

```
104 Если (TypeInfo.IsValid() || !TypeInfo.IsNull())
106   Объявляет — UWebAPITypeInfo* Resolved = TypeInfo.LoadSynchronous();
107   Возвращает Resolved != nullptr
109 Возвращает false
109 Операция — ;
```

<a id="sym-357904"></a>

## FWebAPITypeNameVariant::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 112 · function

```
bool FWebAPITypeNameVariant::IsValid() const
```

AST · строки 112–115

```
114 Возвращает HasTypeInfo() || !TypeString.IsEmpty()
```

<a id="sym-357905"></a>

## FWebAPITypeNameVariant::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 117 · function

```
FString FWebAPITypeNameVariant::ToMemberName(const FString & InPrefix) const
```

AST · строки 117–121

```
119 Объявляет — const FString TypeNameString = ToString(true);
120 Возвращает TypeNameString.IsEmpty() ? TEXT("") : UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TypeNameString, InPrefix)
```

<a id="sym-357906"></a>

## FWebAPITypeNameVariant::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 123 · function

```
FString FWebAPITypeNameVariant::ToString(bool bInJustName) const
```

AST · строки 123–131

```
125 Объявляет — FString Result;
126 Если (HasTypeInfo())
128   Записывает в Result значение TypeInfo->ToString(bInJustName)
130 Возвращает Result.IsEmpty() ? TypeString : Result
```

<a id="sym-357907"></a>

## FWebAPITypeNameVariant::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 133 · function

```
FString FWebAPITypeNameVariant::GetDisplayName() const
```

AST · строки 133–141

```
135 Объявляет — FString Result;
136 Если (HasTypeInfo())
138   Записывает в Result значение TypeInfo->GetDisplayName()
140 Возвращает Result.IsEmpty() ? TypeString : Result
```

<a id="sym-357908"></a>

## FWebAPITypeNameVariant::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 143 · function

```
FString FWebAPITypeNameVariant::GetJsonName() const
```

AST · строки 143–148

```
145 Возвращает HasTypeInfo() ? TypeInfo->GetJsonName() : TypeString
```

<a id="sym-357909"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 150 · function

```
FWebAPINameVariant::FWebAPINameVariant(const FWebAPINameInfo & InNameInfo)
```

AST · строки 150–154

```
151 Инициализирует — : NameInfo(InNameInfo)
152 Пустое тело функции.
```

<a id="sym-357910"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 156 · function

```
FWebAPINameVariant::FWebAPINameVariant(const FString & InStringName)
```

AST · строки 156–163

```
157 Инициализирует — : NameString(InStringName)
159 Если (HasNameInfo())
161   Записывает в NameInfo.Name значение InStringName
```

<a id="sym-357911"></a>

## FWebAPINameVariant::FWebAPINameVariant

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 165 · function

```
FWebAPINameVariant::FWebAPINameVariant(const TCHAR * InStringName)
```

AST · строки 165–172

```
166 Инициализирует — : NameString(InStringName)
168 Если (HasNameInfo())
170   Записывает в NameInfo.Name значение InStringName
```

<a id="sym-357912"></a>

## FWebAPINameVariant::HasNameInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 174 · function

```
bool FWebAPINameVariant::HasNameInfo() const
```

AST · строки 174–177

```
176 Возвращает !NameInfo.Name.IsEmpty() || !NameInfo.JsonName.IsEmpty()
```

<a id="sym-357913"></a>

## FWebAPINameVariant::IsValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 179 · function

```
bool FWebAPINameVariant::IsValid() const
```

AST · строки 179–182

```
181 Возвращает HasNameInfo() || !NameString.IsEmpty()
```

<a id="sym-357914"></a>

## FWebAPINameVariant::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 184 · function

```
FString FWebAPINameVariant::ToString(bool bInJustName) const
```

AST · строки 184–191

```
186 Если (HasNameInfo() && !NameInfo.Name.IsEmpty())
188   Возвращает bInJustName ? NameInfo.Name : NameInfo.ToString(bInJustName)
190 Возвращает NameString
```

<a id="sym-357915"></a>

## FWebAPINameVariant::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 193 · function

```
FString FWebAPINameVariant::ToMemberName(const FString & InPrefix) const
```

AST · строки 193–198

```
195 Возвращает HasNameInfo() ? NameInfo.ToMemberName(InPrefix) : UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(NameString, InPrefix)
```

<a id="sym-357916"></a>

## FWebAPINameVariant::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 200 · function

```
FString FWebAPINameVariant::GetDisplayName() const
```

AST · строки 200–205

```
202 Возвращает HasNameInfo() ? NameInfo.GetDisplayName() : NameString
```

<a id="sym-357917"></a>

## FWebAPINameVariant::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 207 · function

```
FString FWebAPINameVariant::GetJsonName() const
```

AST · строки 207–212

```
209 Возвращает HasNameInfo() ? NameInfo.GetJsonName() : NameString
```

<a id="sym-357918"></a>

## FWebAPINameVariant::operator =

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 214 · function

```
FWebAPINameVariant & FWebAPINameVariant::operator =(const FString & InStringName)
```

Границы Ctags · строки 214–224

```
216 Записывает в NameString значение InStringName
218 Если (HasNameInfo())
220   Записывает в NameInfo.Name значение InStringName
223 Возвращает *this
```

<a id="sym-357919"></a>

## UWebAPIModelBase::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 226 · function

```
void UWebAPIModelBase::SetNamespace(const FString & InNamespace)
```

Передаёт управление IWebAPISchemaObjectInterface::SetNamespace с аргументами InNamespace. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает IWebAPISchemaObjectInterface::SetNamespace(InNamespace)
```

<a id="sym-357920"></a>

## UWebAPIModelBase::BindToTypeInfo

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 231 · function

```
void UWebAPIModelBase::BindToTypeInfo()
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-357921"></a>

## UWebAPIModelBase::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 234 · function

```
EDataValidationResult UWebAPIModelBase::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 234–237

```
236 Возвращает EDataValidationResult::Valid
```

<a id="sym-357922"></a>

## UWebAPISchema::UWebAPISchema

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 240 · function

```
UWebAPISchema::UWebAPISchema()
```

AST · строки 240–243

```
242 Записывает в TypeRegistry значение CreateDefaultSubobject<UWebAPITypeRegistry>(TEXT("TypeRegistry"))
```

<a id="sym-357923"></a>

## UWebAPISchema::AddEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 245 · function

```
UWebAPIEnum * UWebAPISchema::AddEnum(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo)
```

AST · строки 245–281

```
247 Вызывает check(InTypeInfo)
249 Объявляет — const TObjectPtr<UWebAPIModelBase>& AddedModel = Models.Add_GetRef(NewObject<UWebAPIEnum>(this));
251 Объявляет — const TObjectPtr<UWebAPIEnum> AddedEnum = Cast<UWebAPIEnum>(AddedModel);
252 Записывает в AddedEnum->Name значение InTypeInfo
254 Объявляет — FStringFormatNamedArguments FormatArgs;
255 Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIEnum::StaticClass()->GetName())
256 Вызывает FormatArgs.Add(TEXT("EnumName"), InTypeInfo->ToString(true))
258 Объявляет — const FName EnumObjectName = MakeUniqueObjectName(this, UWebAPIEnum::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{EnumName}"), FormatArgs)));
259 Вызывает AddedEnum->Rename(*EnumObjectName.ToString(), AddedEnum->GetOuter())
261 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
262   Обновляет AddedEnum->Name.TypeInfo->DebugString операцией += с TEXT(">AddEnum")
266 Записывает в AddedEnum->bGenerate значение true
268 Если (InTypeInfo)
270   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedEnumWithName", "Added a new Enum \"{EnumName}\"."), TEXT("EnumName"), FText::FromString(AddedEnum->Name.ToString(true)));
273   Вызывает GetMessageLog()->LogInfo(LogMessage, UWebAPISchema::LogName)
275 Иначе
277   Вызывает GetMessageLog()->LogInfo(LOCTEXT("AddedEnum", "Added a new (unnamed) Enum."), UWebAPISchema::LogName)
280 Возвращает Cast<UWebAPIEnum>(AddedModel)
```

<a id="sym-357924"></a>

## UWebAPISchema::AddParameter

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 283 · function

```
UWebAPIParameter * UWebAPISchema::AddParameter(const TObjectPtr<UWebAPITypeInfo> & InTypeInfo)
```

AST · строки 283–319

```
285 Вызывает check(InTypeInfo)
287 Объявляет — const TObjectPtr<UWebAPIModelBase>& AddedModel = Models.Add_GetRef(NewObject<UWebAPIParameter>(this));
289 Объявляет — const TObjectPtr<UWebAPIParameter> AddedParameter = Cast<UWebAPIParameter>(AddedModel);
290 Записывает в AddedParameter->Name значение InTypeInfo
292 Объявляет — FStringFormatNamedArguments FormatArgs;
293 Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIParameter::StaticClass()->GetName())
294 Вызывает FormatArgs.Add(TEXT("ParameterName"), InTypeInfo->ToString(true))
296 Объявляет — const FName ParameterObjectName = MakeUniqueObjectName(this, UWebAPIParameter::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{ParameterName}"), FormatArgs)));
297 Вызывает AddedParameter->Rename(*ParameterObjectName.ToString(), AddedParameter->GetOuter())
299 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
300   Обновляет AddedParameter->Name.TypeInfo->DebugString операцией += с TEXT(">AddParameter")
304 Записывает в AddedParameter->bGenerate значение true
306 Если (InTypeInfo)
308   Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedParameterWithName", "Added a new Parameter \"{ParameterName}\"."), TEXT("ParameterName"), FText::FromString(AddedParameter->Name.ToString(true)));
311   Вызывает GetMessageLog()->LogInfo(LogMessage, UWebAPISchema::LogName)
313 Иначе
315   Вызывает GetMessageLog()->LogInfo(LOCTEXT("AddedParameter", "Added a new (unnamed) Parameter."), UWebAPISchema::LogName)
318 Возвращает Cast<UWebAPIParameter>(AddedModel)
```

<a id="sym-357925"></a>

## UWebAPISchema::GetOrMakeService

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 321 · function

```
TObjectPtr<UWebAPIService> UWebAPISchema::GetOrMakeService(const FString & InName)
```

AST · строки 321–361

```
323 Если (const TObjectPtr<UWebAPIService>* FoundService = Services.Find(InName))
325   Возвращает *FoundService
328 Объявляет — const FText LogMessage = FText::FormatNamed( LOCTEXT("AddedService", "Added a new Service \"{ServiceName}\"."), TEXT("ServiceName"), FText::FromString(InName));
331 Вызывает GetMessageLog()->LogInfo(LogMessage, UWebAPISchema::LogName)
333 Объявляет — FStringFormatNamedArguments FormatArgs;
334 Вызывает FormatArgs.Add(TEXT("ClassName"), UWebAPIService::StaticClass()->GetName())
335 Вызывает FormatArgs.Add(TEXT("ServiceName"), InName)
337 Объявляет — const FName ServiceObjectName = MakeUniqueObjectName(this, UWebAPIService::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{ServiceName}"), FormatArgs)));
339 Вызывает ensure(IsInGameThread())
340 Вызывает Services.Add(InName, NewObject<UWebAPIService>(this, ServiceObjectName))
342 Объявляет — const TObjectPtr<UWebAPIService>& AddedService = Services[InName];
343 Вызывает check(IsValid(AddedService))
344 Записывает в AddedService->Name значение TypeRegistry->GetOrMakeGeneratedType(EWebAPISchemaType::Service, InName, InName, IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object)
345 Объявляет — auto* Test = TypeRegistry->FindGeneratedType(EWebAPISchemaType::Service, InName);
346 Записывает в AddedService->Name.TypeInfo значение *Test
347 Вызывает check(AddedService->Name.HasTypeInfo())
349 Вызывает check(Test)
350 Вызывает check(IsValid(AddedService))
351 Вызывает check(AddedService->Name.HasTypeInfo())
352 Вызывает AddedService->Name.TypeInfo->SetName(InName)
353 Записывает в AddedService->Name.TypeInfo->Prefix значение TEXT("")
354 Записывает в AddedService->Name.TypeInfo->SchemaType значение EWebAPISchemaType::Service
356 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
357   Обновляет AddedService->Name.TypeInfo->DebugString операцией += с TEXT(">GetOrMakeService")
360 Возвращает AddedService
```

<a id="sym-357926"></a>

## UWebAPISchema::Clear

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 363 · function

```
void UWebAPISchema::Clear()
```

AST · строки 363–372

```
365 Вызывает APIName.Empty()
366 Вызывает Host.Empty()
367 Вызывает BaseUrl.Empty()
368 Вызывает DateTimeFormat.Empty()
369 Вызывает Version.Empty()
370 Вызывает Services.Empty(Services.Num())
371 Вызывает Models.Empty(Models.Num())
```

<a id="sym-357927"></a>

## UWebAPISchema::GetMessageLog

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 374 · function

```
const TSharedPtr<FWebAPIMessageLog> & UWebAPISchema::GetMessageLog() const
```

Границы Ctags · строки 374–380

```
376 Объявляет — UWebAPIDefinition* OuterDefinition = GetTypedOuter<UWebAPIDefinition>();
377 Вызывает check(OuterDefinition)
379 Возвращает OuterDefinition->GetMessageLog()
```

<a id="sym-357928"></a>

## UWebAPISchema::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 382 · function

```
void UWebAPISchema::Visit(TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 382–395

```
384 Вызывает IWebAPISchemaObjectInterface::Visit(InVisitor)
386 Перебор — for(const TPair<FString, TObjectPtr<UWebAPIService>>& Service : Services)
388   Вызывает Service.Value->Visit(InVisitor)
391 Перебор — for(const TObjectPtr<UWebAPIModelBase>& Model : Models)
393   Вызывает Model->Visit(InVisitor)
```

<a id="sym-357929"></a>

## UWebAPISchema::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPISchema.cpp, строка 398 · function

```
EDataValidationResult UWebAPISchema::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 398–413

```
400 Объявляет — EDataValidationResult ValidationResult = EDataValidationResult::Valid;
402 Перебор — for(const TPair<FString, TObjectPtr<UWebAPIService>>& ServicePair : Services)
404   Записывает в ValidationResult значение CombineDataValidationResults(ServicePair.Value->IsDataValid(Context), ValidationResult)
407 Перебор — for(const TObjectPtr<UWebAPIModelBase>& Model : Models)
409   Записывает в ValidationResult значение CombineDataValidationResults(Model->IsDataValid(Context), ValidationResult)
412 Возвращает ValidationResult
```

<a id="sym-357930"></a>

## UWebAPIService::SetNamespace

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIService.cpp, строка 14 · function

```
void UWebAPIService::SetNamespace(const FString & InNamespace)
```

AST · строки 14–23

```
16 Вызывает Super::SetNamespace(InNamespace)
17 Вызывает check(Name.HasTypeInfo())
19 Если (Name.HasTypeInfo() && !Name.TypeInfo->bIsBuiltinType)
21   Записывает в Name.TypeInfo->Namespace значение InNamespace
```

<a id="sym-357931"></a>

## UWebAPIService::Visit

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIService.cpp, строка 25 · function

```
void UWebAPIService::Visit(const TFunctionRef<void (IWebAPISchemaObjectInterface * &)> InVisitor)
```

AST · строки 25–33

```
27 Вызывает Super::Visit(InVisitor)
29 Перебор — for(const TObjectPtr<UWebAPIOperation>& Operation : Operations)
31   Вызывает Operation->Visit(InVisitor)
```

<a id="sym-357932"></a>

## UWebAPIService::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIService.cpp, строка 36 · function

```
EDataValidationResult UWebAPIService::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 36–46

```
38 Объявляет — EDataValidationResult ValidationResult = Super::IsDataValid(Context);
40 Перебор — for(const TObjectPtr<UWebAPIOperation>& Operation : Operations)
42   Записывает в ValidationResult значение CombineDataValidationResults(Operation->IsDataValid(Context), ValidationResult)
45 Возвращает ValidationResult
```

<a id="sym-357933"></a>

## UE::WebAPI::WebAPISchemaType::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 17 · function

```
const FString & UE::WebAPI::WebAPISchemaType::ToString(EWebAPISchemaType SchemaType)
```

Границы Ctags · строки 17–29

```
19 Объявляет — static TMap<EWebAPISchemaType, FString> SchemaTypeToString = { {EWebAPISchemaType::Model, TEXT("Model")}, {EWebAPISchemaType::Service, TEXT("Service")}, {EWebAPISchemaType::Operation, TEXT("Operation")}, {EWebAPISchemaType::Property, TEXT("Property")}, {EWebAPISchemaType::Parameter, TEXT("Parameter")}, {EWebAPISchemaType::Unspecified, TEXT("Unspecified")} };
28 Возвращает SchemaTypeToString[SchemaType]
```

<a id="sym-357934"></a>

## UWebAPITypeInfo::IsEnum

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 32 · function

```
bool UWebAPITypeInfo::IsEnum() const
```

AST · строки 32–35

```
34 Возвращает DeclarationType != NAME_None && (DeclarationType == NAME_Enum || DeclarationType == NAME_EnumProperty || DeclarationType == NAME_UserDefinedEnum)
```

<a id="sym-357935"></a>

## UWebAPITypeInfo::Duplicate

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 37 · function

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeInfo::Duplicate(const TObjectPtr<UWebAPITypeRegistry> & InTypeRegistry) const
```

AST · строки 37–46

```
39 Вызывает check(InTypeRegistry)
40 Объявляет — const TObjectPtr<UWebAPITypeInfo> DuplicatedObject = InTypeRegistry->GetOrMakeGeneratedType(this->SchemaType, this->Name, this->JsonName, this);
41 Если (DuplicatedObject->DebugString.IsEmpty())
43   Обновляет DuplicatedObject->DebugString операцией += с TEXT("Duplicated from another type.")
45 Возвращает DuplicatedObject
```

<a id="sym-357936"></a>

## UWebAPITypeInfo::ToString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 48 · function

```
FString UWebAPITypeInfo::ToString(bool bInJustName) const
```

AST · строки 48–72

```
51 Если (Name.IsEmpty() && IsEnum())
53   Возвращает TEXT("")
56 Если (bInJustName)
58   Возвращает Name.IsEmpty() ? TEXT("") : Name
61 Объявляет — FStringFormatNamedArguments FormatArgs;
62 Вызывает FormatArgs.Add(TEXT("Prefix"), Prefix)
63 Вызывает FormatArgs.Add(TEXT("Name"), Name)
64 Вызывает FormatArgs.Add(TEXT("Namespace"), Namespace)
65 Вызывает FormatArgs.Add(TEXT("Suffix"), Suffix)
67 Объявляет — FString TypeStr = Namespace.IsEmpty() || bIsBuiltinType ? FString::Format(TEXT("{Prefix}{Name}{Suffix}"), FormatArgs) : FString::Format(TEXT("{Prefix}{Namespace}_{Name}{Suffix}"), FormatArgs);
71 Возвращает TypeStr
```

<a id="sym-357937"></a>

## UWebAPITypeInfo::ToMemberName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 74 · function

```
FString UWebAPITypeInfo::ToMemberName(const FString & InPrefix) const
```

AST · строки 74–77

```
76 Возвращает UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(ToString(true) + Suffix, InPrefix)
```

<a id="sym-357938"></a>

## UWebAPITypeInfo::GetDisplayName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 79 · function

```
FString UWebAPITypeInfo::GetDisplayName() const
```

AST · строки 79–82

```
81 Возвращает !DisplayName.IsEmpty() ? DisplayName : ToString(true)
```

<a id="sym-357939"></a>

## UWebAPITypeInfo::GetJsonName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 84 · function

```
FString UWebAPITypeInfo::GetJsonName() const
```

AST · строки 84–87

```
86 Возвращает JsonName.IsEmpty() ? Name : JsonName
```

<a id="sym-357940"></a>

## UWebAPITypeInfo::GetDefaultValue

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 89 · function

```
FString UWebAPITypeInfo::GetDefaultValue(bool bQualified) const
```

AST · строки 89–97

```
91 Если (IsEnum() && bQualified)
93   Возвращает ToString() + TEXT("::") + DefaultValue
96 Возвращает DefaultValue
```

<a id="sym-357941"></a>

## UWebAPITypeInfo::SetName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 99 · function

```
void UWebAPITypeInfo::SetName(const FString & InName)
```

AST · строки 99–111

```
101 Если (Name == InName)
103   Завершает вызов без значения
106 Записывает в Name значение InName
107 Если (GetName().Contains(TEXT("__")))
109   Вызывает Rename(*UE::WebAPI::MakeTypeInfoName(GetOuter(), SchemaType, Name).ToString())
```

<a id="sym-357942"></a>

## UWebAPITypeInfo::SetNested

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 113 · function

```
void UWebAPITypeInfo::SetNested(const FWebAPITypeNameVariant & InNester)
```

AST · строки 113–119

```
115 Вызывает checkf(InNester.HasTypeInfo(), TEXT("A nested type must have a resolved TypeInfo as it's containing type."))
117 Записывает в bIsNested значение true
118 Записывает в ContainingType значение InNester
```

<a id="sym-357943"></a>

## UWebAPITypeInfo::GetModel

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 121 · function

```
UObject * UWebAPITypeInfo::GetModel() const
```

AST · строки 121–129

```
123 Если (Model.IsNull())
125   Возвращает nullptr
128 Возвращает Model.LoadSynchronous()
```

<a id="sym-357944"></a>

## operator ==

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 131 · function

```
bool operator ==(const UWebAPITypeInfo & A,const UWebAPITypeInfo & B)
```

AST · строки 131–136

```
133 Возвращает (A.Name + A.Suffix) == (B.Name + B.Suffix) && A.SchemaType == B.SchemaType && A.bIsBuiltinType == B.bIsBuiltinType
```

<a id="sym-357945"></a>

## UWebAPITypeInfo::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPIType.cpp, строка 139 · function

```
EDataValidationResult UWebAPITypeInfo::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 139–150

```
141 Объявляет — EDataValidationResult ValidationResult = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
143 Если (ToString(true).IsEmpty())
145   Вызывает Context.AddError(LOCTEXT("Missing_Name", "Unnamed TypeInfo"))
146   Записывает в ValidationResult значение EDataValidationResult::Invalid
149 Возвращает ValidationResult
```

<a id="sym-357946"></a>

## UWebAPIStaticTypeRegistry::GetOrMakeBuiltinType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 13 · function

```
const TObjectPtr<UWebAPITypeInfo> & UWebAPIStaticTypeRegistry::GetOrMakeBuiltinType(const FString & InName,const FString & InJsonName,const FSlateColor & InPinColor,const FString & InPrefix,FName InDeclarationType)
```

Границы Ctags · строки 13–39

```
15 Если (const TObjectPtr<UWebAPITypeInfo>* FoundType = FindBuiltinType(InName))
17   Возвращает *FoundType
20 Объявляет — UWebAPITypeInfo* TypeInfo = NewObject<UWebAPITypeInfo>(this, UE::WebAPI::MakeTypeInfoName(this, EWebAPISchemaType::Unspecified, InName));
21 Записывает в TypeInfo->Prefix значение InPrefix
22 Вызывает TypeInfo->SetName(InName)
23 Записывает в TypeInfo->JsonName значение InJsonName
24 Записывает в TypeInfo->bIsBuiltinType значение true
25 Записывает в TypeInfo->DeclarationType значение InDeclarationType
26 Записывает в TypeInfo->PinColor значение InPinColor
28 Если (TypeInfo->Name.IsEmpty())
31   Если (InDeclarationType != NAME_None && !TypeInfo->IsEnum())
33     Записывает в TypeInfo->Prefix значение TEXT("F")
34     Вызывает TypeInfo->SetName(TEXT("String"))
38 Возвращает BuiltinTypes.Add_GetRef(MoveTemp(TypeInfo))
```

<a id="sym-357947"></a>

## UWebAPIStaticTypeRegistry::FindBuiltinType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 41 · function

```
const TObjectPtr<UWebAPITypeInfo> * UWebAPIStaticTypeRegistry::FindBuiltinType(const FString & InName)
```

AST · строки 41–57

```
44 Если (!InName.IsEmpty())
46   Если (const TObjectPtr<UWebAPITypeInfo>* FoundType = BuiltinTypes.FindByPredicate( [&InName](const TObjectPtr<UWebAPITypeInfo>& InTypeInfo) { return InTypeInfo->Name == InName; }))
52     Возвращает FoundType
56 Возвращает nullptr
```

<a id="sym-357948"></a>

## UWebAPIStaticTypeRegistry::FindBuiltinType::__anonb4729c920102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 48 · function

```
UWebAPIStaticTypeRegistry::FindBuiltinType::__anonb4729c920102(const TObjectPtr<UWebAPITypeInfo>& InTypeInfo)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&InName]
49 Возвращает InTypeInfo->Name == InName
```

<a id="sym-357949"></a>

## UWebAPIStaticTypeRegistry::Initialize

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 59 · function

```
void UWebAPIStaticTypeRegistry::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 59–64

```
61 Вызывает Super::Initialize(Collection)
63 Вызывает InitializeTypes()
```

<a id="sym-357950"></a>

## UWebAPIStaticTypeRegistry::GetGraphEditorSettings

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 66 · function

```
const UGraphEditorSettings * UWebAPIStaticTypeRegistry::GetGraphEditorSettings()
```

AST · строки 66–69

```
68 Возвращает GetDefault<UGraphEditorSettings>()
```

<a id="sym-357951"></a>

## UWebAPIStaticTypeRegistry::InitializeTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 71 · function

```
void UWebAPIStaticTypeRegistry::InitializeTypes()
```

AST · строки 71–157

```
73 Объявляет — static TMap<EJson, FName> EJson_EnumToString = { { EJson::None, TEXT("None") }, { EJson::Null, TEXT("Null") }, { EJson::String, TEXT("String") }, { EJson::Boolean, TEXT("Bool") }, { EJson::Number, TEXT("Number") }, { EJson::Array, TEXT("Array") }, { EJson::Object, TEXT("Object") }, };
83 Записывает в Nullptr значение GetOrMakeBuiltinType(TEXT("nullptr"), {}, GetGraphEditorSettings()->ExecutionPinTypeColor)
84 Записывает в Nullptr->JsonType значение EJson_EnumToString[EJson::Null]
86 Записывает в Auto значение GetOrMakeBuiltinType(TEXT("auto"), {}, GetGraphEditorSettings()->WildcardPinTypeColor)
87 Записывает в Void значение GetOrMakeBuiltinType(TEXT("void"), {}, GetGraphEditorSettings()->ExecutionPinTypeColor)
89 Записывает в String значение GetOrMakeBuiltinType(TEXT("String"), {}, GetGraphEditorSettings()->StringPinTypeColor, TEXT("F"))
90 Записывает в String->JsonType значение EJson_EnumToString[EJson::String]
91 Записывает в String->PrintFormatSpecifier значение TEXT("s")
92 Записывает в String->DefaultValue значение TEXT("TEXT(\"\")")
94 Записывает в Name значение GetOrMakeBuiltinType(TEXT("Name"), {}, GetGraphEditorSettings()->NamePinTypeColor, TEXT("F"))
95 Записывает в Name->JsonType значение EJson_EnumToString[EJson::String]
96 Записывает в Name->DefaultValue значение TEXT("NAME_None")
97 Записывает в Name->PrintFormatSpecifier значение TEXT("s")
98 Записывает в Name->PrintFormatExpression значение TEXT("{Property}.ToString()")
100 Записывает в Text значение GetOrMakeBuiltinType(TEXT("Text"), {}, GetGraphEditorSettings()->TextPinTypeColor, TEXT("F"))
101 Записывает в Text->JsonType значение EJson_EnumToString[EJson::String]
102 Записывает в Text->PrintFormatSpecifier значение TEXT("s")
103 Записывает в Text->DefaultValue значение TEXT("FText::GetEmpty()")
105 Записывает в Char значение GetOrMakeBuiltinType(TEXT("Char"), {}, GetGraphEditorSettings()->StringPinTypeColor, TEXT("F"))
106 Записывает в Char->JsonType значение EJson_EnumToString[EJson::String]
108 Записывает в Boolean значение GetOrMakeBuiltinType(TEXT("bool"), {}, GetGraphEditorSettings()->BooleanPinTypeColor)
109 Записывает в Boolean->JsonType значение EJson_EnumToString[EJson::Boolean]
110 Записывает в Boolean->DefaultValue значение TEXT("false")
112 Записывает в Float значение GetOrMakeBuiltinType(TEXT("float"), {}, GetGraphEditorSettings()->FloatPinTypeColor)
113 Записывает в Float->DefaultValue значение TEXT("0.0f")
115 Записывает в Double значение GetOrMakeBuiltinType(TEXT("double"), {}, GetGraphEditorSettings()->DoublePinTypeColor)
116 Записывает в Double->DefaultValue значение TEXT("0.0")
118 Записывает в Byte значение GetOrMakeBuiltinType(TEXT("uint8"), {}, GetGraphEditorSettings()->BytePinTypeColor)
119 Записывает в Int16 значение GetOrMakeBuiltinType(TEXT("int16"), {}, GetGraphEditorSettings()->IntPinTypeColor)
120 Записывает в Int32 значение GetOrMakeBuiltinType(TEXT("int32"), {}, GetGraphEditorSettings()->IntPinTypeColor)
121 Записывает в Int64 значение GetOrMakeBuiltinType(TEXT("int64"), {}, GetGraphEditorSettings()->Int64PinTypeColor)
123 Записывает в Float->JsonType значение Double->JsonType = Byte->JsonType = Int16->JsonType = Int32->JsonType = Int64->JsonType = EJson_EnumToString[EJson::Number]
124 Записывает в Byte->DefaultValue значение Int16->DefaultValue = Int32->DefaultValue = Int64->DefaultValue = TEXT("0")
125 Записывает в Float->PrintFormatSpecifier значение Double->PrintFormatSpecifier = Byte->PrintFormatSpecifier = Int16->PrintFormatSpecifier = Int32->PrintFormatSpecifier = Int64->PrintFormatSpecifier = TEXT("d")
127 Записывает в FilePath значение GetOrMakeBuiltinType(TEXT("FilePath"), {}, GetGraphEditorSettings()->StructPinTypeColor, TEXT("F"))
128 Записывает в FilePath->JsonType значение EJson_EnumToString[EJson::String]
129 Записывает в FilePath->JsonPropertyToSerialize значение TEXT("FilePath")
130 Записывает в FilePath->PrintFormatSpecifier значение TEXT("s")
132 Записывает в DateTime значение GetOrMakeBuiltinType(TEXT("DateTime"), {}, GetGraphEditorSettings()->StructPinTypeColor, TEXT("F"))
133 Записывает в DateTime->JsonType значение EJson_EnumToString[EJson::String]
134 Записывает в DateTime->PrintFormatSpecifier значение TEXT("s")
135 Записывает в DateTime->PrintFormatExpression значение TEXT("{Property}.ToString()")
137 Записывает в Enum значение GetOrMakeBuiltinType(TEXT(""), {}, GetGraphEditorSettings()->IndexPinTypeColor, TEXT("E"), NAME_Enum)
138 Записывает в Enum->JsonType значение ToFromJsonType
139 Записывает в Enum->bIsBuiltinType значение true
140 Записывает в Enum->PrintFormatSpecifier значение TEXT("s")
141 Записывает в Enum->PrintFormatExpression значение TEXT("UE::{Namespace}::ToString({Property})")
143 Записывает в Object значение GetOrMakeBuiltinType(TEXT(""), {}, GetGraphEditorSettings()->ObjectPinTypeColor, TEXT("U"))
144 Записывает в Object->bIsBuiltinType значение true
145 Записывает в Object->PrintFormatSpecifier значение TEXT("")
147 Записывает в WebAPIMessageResponse значение GetOrMakeBuiltinType(TEXT("WebAPIMessageResponse"), {}, GetGraphEditorSettings()->StructPinTypeColor, TEXT("F"))
148 Записывает в WebAPIMessageResponse->PrintFormatSpecifier значение TEXT("s")
149 Записывает в WebAPIMessageResponse->PrintFormatExpression значение TEXT("{Property}.GetMessage()")
150 Вызывает WebAPIMessageResponse->IncludePaths.Add(TEXT("WebAPIMessageResponse.h"))
152 Записывает в JsonObject значение GetOrMakeBuiltinType(TEXT("JsonObjectWrapper"), {}, GetGraphEditorSettings()->StructPinTypeColor, TEXT("F"))
153 Записывает в JsonObject->DisplayName значение TEXT("JsonObject")
154 Записывает в JsonObject->JsonType значение ToFromJsonObject
155 Вызывает JsonObject->Modules.Add(TEXT("Json"))
156 Вызывает JsonObject->IncludePaths.Add(TEXT("JsonObjectWrapper.h"))
```

<a id="sym-357952"></a>

## UWebAPITypeRegistry::GetOrMakeGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 159 · function

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeRegistry::GetOrMakeGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName,const FString & InJsonName,const FString & InPrefix,FName InDeclarationType)
```

AST · строки 159–199

```
166 Вызывает ensureAlways(!InName.IsEmpty())
168 Если (const TObjectPtr<UWebAPITypeInfo>* FoundType = FindGeneratedType(InSchemaType, InName))
170   Возвращает *FoundType
173 Объявляет — const FName TypeName = UE::WebAPI::MakeTypeInfoName(this, InSchemaType, InName);
174 Объявляет — UWebAPITypeInfo* TypeInfo = NewObject<UWebAPITypeInfo>(this, TypeName);
175 Записывает в TypeInfo->SchemaType значение InSchemaType
176 Записывает в TypeInfo->JsonName значение InJsonName
177 Записывает в TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
178 Записывает в TypeInfo->Prefix значение InPrefix
179 Записывает в TypeInfo->bIsBuiltinType значение false
180 Записывает в TypeInfo->DeclarationType значение InDeclarationType
181 Вызывает TypeInfo->SetName(InName)
183 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
184   Вызывает UE_LOGF(LogWebAPIEditor, Display, "New Type Path: %ls", *TypeInfo->GetPathName())
185   Обновляет TypeInfo->DebugString операцией += с TEXT(">Created in GetOrMakeGeneratedType")
188 Объявляет — FSlateColor PinColor = UWebAPIStaticTypeRegistry::GetGraphEditorSettings()->StructPinTypeColor;
189 Если (TypeInfo->DeclarationType != NAME_None)
191   Если (TypeInfo->IsEnum())
193     Записывает в PinColor значение UWebAPIStaticTypeRegistry::GetGraphEditorSettings()->BytePinTypeColor
197 Записывает в TypeInfo->PinColor значение PinColor
198 Возвращает GeneratedTypes.Add_GetRef(MoveTemp(TypeInfo))
```

<a id="sym-357953"></a>

## UWebAPITypeRegistry::GetOrMakeGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 201 · function

```
TObjectPtr<UWebAPITypeInfo> UWebAPITypeRegistry::GetOrMakeGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName,const FString & InJsonName,const TObjectPtr<const UWebAPITypeInfo> & InTemplateTypeInfo)
```

AST · строки 201–247

```
207 Вызывает ensureAlways(!InName.IsEmpty())
209 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
210   Вызывает UE_LOGF(LogWebAPIEditor, Display, "Template Type Path: %ls", *InTemplateTypeInfo->GetPathName())
213 Если (const TObjectPtr<UWebAPITypeInfo>* FoundType = FindGeneratedType(InSchemaType, InName))
215   Возвращает *FoundType
218 Объявляет — const FName TypeName = UE::WebAPI::MakeTypeInfoName(this, InSchemaType, InName);
219 Вызывает GeneratedTypes.Emplace(DuplicateObject(InTemplateTypeInfo.Get(), this, TypeName))
220 Объявляет — const TObjectPtr<UWebAPITypeInfo>& TypeInfo = GeneratedTypes.Last();
222 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
223   Вызывает UE_LOGF(LogWebAPIEditor, Display, "Duplicate Type Path: %ls", *TypeInfo->GetPathName())
226 Записывает в TypeInfo->Name значение InName
227 Записывает в TypeInfo->SchemaType значение InSchemaType
228 Записывает в TypeInfo->JsonName значение InJsonName
229 Записывает в TypeInfo->JsonType значение UWebAPIStaticTypeRegistry::ToFromJsonType
230 Записывает в TypeInfo->bIsBuiltinType значение false
232 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
233   Обновляет TypeInfo->DebugString операцией += с TEXT(">Created in GetOrMakeGeneratedType")
236 Объявляет — FSlateColor PinColor = UWebAPIStaticTypeRegistry::GetGraphEditorSettings()->StructPinTypeColor;
237 Если (TypeInfo->DeclarationType != NAME_None)
239   Если (TypeInfo->IsEnum())
241     Записывает в PinColor значение UWebAPIStaticTypeRegistry::GetGraphEditorSettings()->BytePinTypeColor
245 Записывает в TypeInfo->PinColor значение PinColor
246 Возвращает TypeInfo
```

<a id="sym-357954"></a>

## UWebAPITypeRegistry::FindGeneratedType

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 249 · function

```
const TObjectPtr<UWebAPITypeInfo> * UWebAPITypeRegistry::FindGeneratedType(const EWebAPISchemaType & InSchemaType,const FString & InName)
```

AST · строки 249–265

```
251 Если (!InName.IsEmpty())
253   Если (const TObjectPtr<UWebAPITypeInfo>* FoundType = GeneratedTypes.FindByPredicate( [&InName, &InSchemaType](const TObjectPtr<UWebAPITypeInfo>& InTypeInfo) { return InTypeInfo->Name == InName && InTypeInfo->SchemaType == InSchemaType; }))
260     Возвращает FoundType
264 Возвращает nullptr
```

<a id="sym-357955"></a>

## UWebAPITypeRegistry::FindGeneratedType::__anonb4729c920202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 255 · function

```
UWebAPITypeRegistry::FindGeneratedType::__anonb4729c920202(const TObjectPtr<UWebAPITypeInfo>& InTypeInfo)
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [&InName, &InSchemaType]
256 Возвращает InTypeInfo->Name == InName && InTypeInfo->SchemaType == InSchemaType
```

<a id="sym-357956"></a>

## UWebAPITypeRegistry::GetGeneratedTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 267 · function

```
const TArray<TObjectPtr<UWebAPITypeInfo>> & UWebAPITypeRegistry::GetGeneratedTypes() const
```

Границы Ctags · строки 267–270

```
269 Возвращает GeneratedTypes
```

<a id="sym-357957"></a>

## UWebAPITypeRegistry::GetMutableGeneratedTypes

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 272 · function

```
TArray<TObjectPtr<UWebAPITypeInfo>> & UWebAPITypeRegistry::GetMutableGeneratedTypes()
```

Границы Ctags · строки 272–275

```
274 Возвращает GeneratedTypes
```

<a id="sym-357958"></a>

## UWebAPITypeRegistry::Clear

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 277 · function

```
void UWebAPITypeRegistry::Clear()
```

AST · строки 277–281

```
280 Вызывает GeneratedTypes.Empty(GeneratedTypes.Num())
```

<a id="sym-357959"></a>

## UWebAPITypeRegistry::CheckAllNamed

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 283 · function

```
bool UWebAPITypeRegistry::CheckAllNamed() const
```

AST · строки 283–292

```
285 Объявляет — TArray<TObjectPtr<UWebAPITypeInfo>> UnnamedTypes;
286 Если (!CheckAllNamed(UnnamedTypes))
288   Возвращает false
291 Возвращает true
```

<a id="sym-357960"></a>

## UWebAPITypeRegistry::CheckAllNamed

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 294 · function

```
bool UWebAPITypeRegistry::CheckAllNamed(TArray<TObjectPtr<UWebAPITypeInfo>> & OutUnnamedTypes) const
```

AST · строки 294–302

```
296 Вызывает Algo::CopyIf(GeneratedTypes, OutUnnamedTypes, [](const TObjectPtr<UWebAPITypeInfo>& InTypeInfo) { return InTypeInfo->ToString(true).IsEmpty(); })
301 Возвращает OutUnnamedTypes.IsEmpty()
```

<a id="sym-357961"></a>

## UWebAPITypeRegistry::CheckAllNamed::__anonb4729c920302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 297 · function

```
UWebAPITypeRegistry::CheckAllNamed::__anonb4729c920302(const TObjectPtr<UWebAPITypeInfo>& InTypeInfo)
```

Лямбда AST · строки 297–299

```
296 Захват лямбды — []
298 Возвращает InTypeInfo->ToString(true).IsEmpty()
```

<a id="sym-357962"></a>

## UWebAPITypeRegistry::IsDataValid

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 304 · function

```
EDataValidationResult UWebAPITypeRegistry::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 304–314

```
306 Объявляет — EDataValidationResult ValidationResult = CombineDataValidationResults(Super::IsDataValid(Context), EDataValidationResult::Valid);
308 Перебор — for(const TObjectPtr<UWebAPITypeInfo>& GeneratedType : GeneratedTypes)
310   Записывает в ValidationResult значение CombineDataValidationResults(GeneratedType->IsDataValid(Context), EDataValidationResult::Valid)
313 Возвращает ValidationResult
```

<a id="sym-357963"></a>

## UE::WebAPI::MakeTypeInfoName

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Dom/WebAPITypeRegistry.cpp, строка 316 · function

```
FName UE::WebAPI::MakeTypeInfoName(UObject * InOuter,const EWebAPISchemaType & InSchemaType,const FString & InName)
```

Границы Ctags · строки 316–338

```
318 Объявляет — FStringFormatNamedArguments NameArgs;
319 Вызывает NameArgs.Add(TEXT("ClassName"), UWebAPITypeInfo::StaticClass()->GetName())
320 Вызывает NameArgs.Add(TEXT("SchemaType"), UE::WebAPI::WebAPISchemaType::ToString(InSchemaType))
321 Вызывает NameArgs.Add(TEXT("TypeName"), InName.IsEmpty() ? UWebAPIStaticTypeRegistry::UnnamedTypeName : InName)
323 Объявляет — FName Result;
324 Если (InSchemaType == EWebAPISchemaType::Unspecified)
326   Записывает в Result значение MakeUniqueObjectName(InOuter, UWebAPITypeInfo::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{TypeName}_"), NameArgs)))
328 Иначе
330   Записывает в Result значение MakeUniqueObjectName(InOuter, UWebAPITypeInfo::StaticClass(), FName(FString::Format(TEXT("{ClassName}_{SchemaType}_{TypeName}_"), NameArgs)))
333 Ветка препроцессора — #if WITH_WEBAPI_DEBUG
334   Вызывает UE_LOGF(LogWebAPIEditor, Display, "MakeTypeName: %ls", *Result.ToString())
337 Возвращает Result
```

<a id="sym-357964"></a>

## UWebAPIDefinitionFactory::UWebAPIDefinitionFactory

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 30 · function

```
UWebAPIDefinitionFactory::UWebAPIDefinitionFactory()
```

AST · строки 30–40

```
30 Инициализирует — : Super()
32 Записывает в SupportedClass значение UWebAPIDefinition::StaticClass()
33 Записывает в bCreateNew значение false
34 Записывает в bEditorImport значение true
35 Записывает в bText значение true
36 Записывает в bEditAfterNew значение true
39 Операция — ++ImportPriority
```

<a id="sym-357965"></a>

## UWebAPIDefinitionFactory::CanImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 42 · function

```
bool UWebAPIDefinitionFactory::CanImportWebAPI(const FString & InFileName,const FString & InFileContents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-357966"></a>

## UWebAPIDefinitionFactory::ImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 47 · function

```
TFuture<bool> UWebAPIDefinitionFactory::ImportWebAPI(UWebAPIDefinition * InDefinition,const FString & InFileName,const FString & InFileContents)
```

AST · строки 47–50

```
49 Возвращает MakeFulfilledPromise<bool>(false).GetFuture()
```

<a id="sym-357967"></a>

## AddMissingDefaultResponses

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 52 · function

```
bool AddMissingDefaultResponses(const UWebAPIDefinition * InDefinition,const TObjectPtr<UWebAPIOperation> & InOperation,TArray<TObjectPtr<UWebAPIOperationResponse>> & InOperationResponses)
```

AST · строки 52–80

```
54 Объявляет — static TSet<uint32> DefaultResponseCodes = { 200, 404 };
56 Объявляет — TSet<uint32> OperationResponseCodes;
57 Вызывает Algo::Transform(InOperationResponses, OperationResponseCodes, [](const TObjectPtr<UWebAPIOperationResponse>& InResponse) { return InResponse->Code; })
62 Объявляет — const TSet<uint32> MissingResponses = DefaultResponseCodes.Difference(OperationResponseCodes);
63 Вызывает Algo::ForEach(MissingResponses, [&InOperation, &InDefinition, &InOperationResponses](const uint32& InResponseCode) { const FString ResponseTypeNameStr = FString::Printf(TEXT("%s_Response_%s"), *InOperation->Name.ToString(true), InResponseCode > 0 ? *FString::FormatAsNumber(InResponseCode) : TEXT("Default")); const FWebAPITypeNameVariant ResponseTypeName = InDefinition->GetWebAPISchema()->TypeRegistry->GetOrMakeGeneratedType(EWebAPISchemaType::Model, ResponseTypeNameStr, ResponseTypeNameStr, IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object); ResponseTypeName.TypeInfo->Prefix = TEXT("F"); const TObjectPtr<UWebAPIOperationResponse> Response = NewObject<UWebAPIOperationResponse>(InOperation); Response->Name = ResponseTypeName; Response->Code = InResponseCode; Response->Description = EHttpResponseCodes::GetDescription(StaticCast<EHttpResponseCodes::Type>(InResponseCode)).ToString(); Response->BindToTypeInfo(); InOperationResponses.Add(Response); })
79 Возвращает true
```

<a id="sym-357968"></a>

## AddMissingDefaultResponses::__anon0c8becb80102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 58 · function

```
AddMissingDefaultResponses::__anon0c8becb80102(const TObjectPtr<UWebAPIOperationResponse>& InResponse)
```

Лямбда AST · строки 58–60

```
57 Захват лямбды — []
59 Возвращает InResponse->Code
```

<a id="sym-357969"></a>

## AddMissingDefaultResponses::__anon0c8becb80202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 64 · function

```
AddMissingDefaultResponses::__anon0c8becb80202(const uint32& InResponseCode)
```

Лямбда AST · строки 64–77

```
63 Захват лямбды — [&InOperation, &InDefinition, &InOperationResponses]
65 Объявляет — const FString ResponseTypeNameStr = FString::Printf(TEXT("%s_Response_%s"), *InOperation->Name.ToString(true), InResponseCode > 0 ? *FString::FormatAsNumber(InResponseCode) : TEXT("Default"));
68 Объявляет — const FWebAPITypeNameVariant ResponseTypeName = InDefinition->GetWebAPISchema()->TypeRegistry->GetOrMakeGeneratedType(EWebAPISchemaType::Model, ResponseTypeNameStr, ResponseTypeNameStr, IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->Object);
69 Записывает в ResponseTypeName.TypeInfo->Prefix значение TEXT("F")
71 Объявляет — const TObjectPtr<UWebAPIOperationResponse> Response = NewObject<UWebAPIOperationResponse>(InOperation);
72 Записывает в Response->Name значение ResponseTypeName
73 Записывает в Response->Code значение InResponseCode
74 Записывает в Response->Description значение EHttpResponseCodes::GetDescription(StaticCast<EHttpResponseCodes::Type>(InResponseCode)).ToString()
75 Вызывает Response->BindToTypeInfo()
76 Вызывает InOperationResponses.Add(Response)
```

<a id="sym-357970"></a>

## UWebAPIDefinitionFactory::PostImportWebAPI

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 82 · function

```
TFuture<void> UWebAPIDefinitionFactory::PostImportWebAPI(UWebAPIDefinition * InDefinition)
```

AST · строки 82–165

```
86 Объявляет — TArray<TObjectPtr<UWebAPIOperation>> AllOperations;
87 Перебор — for(const TPair<FString, TObjectPtr<UWebAPIService>>& Service : InDefinition->GetWebAPISchema()->Services)
89   Вызывает AllOperations.Append(Service.Value->Operations)
92 Перебор — for(TObjectPtr<UWebAPIOperation>& Operation : AllOperations)
94   Вызывает AddMissingDefaultResponses(InDefinition, Operation, Operation->Responses)
99 Вызывает InDefinition->GetWebAPISchema()->SetNamespace(InDefinition->GetGeneratorSettings().GetNamespace())
102 Объявляет — TArray<TObjectPtr<UWebAPITypeInfo>>& GeneratedTypes = InDefinition->GetWebAPISchema()->TypeRegistry->GetMutableGeneratedTypes();
103 Объявляет — const int32 FirstUnresolvedObjectIndex = Algo::Partition( GeneratedTypes.GetData(), GeneratedTypes.Num(), [](const TObjectPtr<UWebAPITypeInfo>& InGeneratedType) { // check if either built-in type, or Model property is set return InGeneratedType->bIsBuiltinType || InGeneratedType->GetModel() || InGeneratedType->SchemaType != EWebAPISchemaType::Model; });
116 Если (FirstUnresolvedObjectIndex < GeneratedTypes.Num())
118   Объявляет — const TObjectPtr<UWebAPITypeInfo> JsonObjectType = IWebAPIEditorModuleInterface::Get().GetStaticTypeRegistry()->JsonObject;
120   Объявляет — TArray<TObjectPtr<UObject>> UnresolvedTypes;
121   Объявляет — TMap<UObject*, UObject*> Redirects;
122   Цикл — for(int32 Idx = FirstUnresolvedObjectIndex; Idx < GeneratedTypes.Num(); ++Idx)
124     Вызывает UnresolvedTypes.Add(GeneratedTypes[Idx])
125     Вызывает Redirects.Add(GeneratedTypes[Idx], JsonObjectType)
128   Объявляет — TArray<UObject*> Referencers;
129   Перебор — for (auto Referencer : TFindObjectReferencers<UObject>(UnresolvedTypes, nullptr, false, true))
131     Вызывает Referencers.Add(Referencer.Value)
134   Перебор — for (UObject* Referencer : Referencers)
136     Вызывает FArchiveReplaceObjectRef<UObject>(Referencer, Redirects)
141 Вызывает GeneratedTypes.RemoveAt(FirstUnresolvedObjectIndex, GeneratedTypes.Num() - FirstUnresolvedObjectIndex)
143 Объявляет — FDataValidationContext Context;
144 Объявляет — EDataValidationResult ValidationResult = InDefinition->IsDataValid(Context);
146 Объявляет — TArray<FText> Warnings, Errors;
147 Вызывает Context.SplitIssues(Warnings, Errors)
149 Перебор — for (const FText& ValidationWarning : Warnings)
151   Вызывает InDefinition->GetMessageLog()->LogWarning(ValidationWarning, LogName)
154 Перебор — for (const FText& ValidationError : Errors)
156   Вызывает InDefinition->GetMessageLog()->LogError(ValidationError, LogName)
159 Если (ValidationResult == EDataValidationResult::Invalid)
161   Вызывает InDefinition->GetMessageLog()->LogError(LOCTEXT("DataValidationFailed", "There was one or more errors validating the WebAPI InDefinition after reimport."), LogName)
164 Возвращает MakeFulfilledPromise<void>().GetFuture()
```

<a id="sym-357971"></a>

## UWebAPIDefinitionFactory::PostImportWebAPI::__anon0c8becb80302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 108 · function

```
UWebAPIDefinitionFactory::PostImportWebAPI::__anon0c8becb80302(const TObjectPtr<UWebAPITypeInfo>& InGeneratedType)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — []
110 Возвращает InGeneratedType->bIsBuiltinType || InGeneratedType->GetModel() || InGeneratedType->SchemaType != EWebAPISchemaType::Model
```

<a id="sym-357972"></a>

## UWebAPIDefinitionFactory::IsValidFileExtension

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 167 · function

```
bool UWebAPIDefinitionFactory::IsValidFileExtension(const FString & InFileExtension) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-357973"></a>

## UWebAPIDefinitionFactory::FactoryCanImport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 169 · function

```
bool UWebAPIDefinitionFactory::FactoryCanImport(const FString & InFileName)
```

AST · строки 169–173

```
171 Объявляет — const FString FileContents = ReadFileContents(InFileName);
172 Возвращает CanImportWebAPI(InFileName, FileContents)
```

<a id="sym-357974"></a>

## UWebAPIDefinitionFactory::FactoryCreateFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 175 · function

```
UObject * UWebAPIDefinitionFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParms,FFeedbackContext * InWarn,bool & bOutOperationCanceled)
```

AST · строки 175–217

```
177 Объявляет — const FString FileExtension = FPaths::GetExtension(InFilename);
178 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, *FileExtension)
180 Объявляет — UWebAPIDefinition* NewAsset = NewObject<UWebAPIDefinition>(InParent, InClass, InName, InFlags | RF_Transactional | RF_MarkAsRootSet);
181 Если (!ensure(NewAsset))
183   Возвращает nullptr
186 Если (!NewAsset->AssetImportData)
188   Записывает в NewAsset->AssetImportData значение NewObject<UAssetImportData>()
191 Объявляет — FAssetImportInfo Info;
192 Вызывает Info.Insert(FAssetImportInfo::FSourceFile(InFilename))
193 Записывает в NewAsset->AssetImportData->SourceData значение MoveTemp(Info)
195 Объявляет — const FString FileContents = ReadFileContents(InFilename);
196 Вызывает ImportWebAPI(NewAsset, InFilename, FileContents) .Next([&](bool bInSucceeded) { ensure(IsInGameThread()); if(bInSucceeded) { ensure(!NewAsset->GetWebAPISchema()->APIName.IsEmpty()); const FName DesiredAssetName = FName(UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TEXT("WAPI_") + NewAsset->GetWebAPISchema()->APIName)); NewAsset->Rename(*MakeUniqueObjectName(NewAsset->GetOuter(), UWebAPIDefinition::StaticClass(), DesiredAssetName).ToString()); NewAsset->GetGeneratorSettings().SetNamespace(UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(NewAsset->GetWebAPISchema()->APIName)); PostImportWebAPI(NewAsset); GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, NewAsset); } }) .Wait()
216 Возвращает NewAsset
```

<a id="sym-357975"></a>

## UWebAPIDefinitionFactory::FactoryCreateFile::__anon0c8becb80402

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 198 · function

```
UWebAPIDefinitionFactory::FactoryCreateFile::__anon0c8becb80402(bool bInSucceeded)
```

Лямбда AST · строки 198–213

```
197 Захват лямбды — [&]
199 Вызывает ensure(IsInGameThread())
201 Если (bInSucceeded)
203   Вызывает ensure(!NewAsset->GetWebAPISchema()->APIName.IsEmpty())
205   Объявляет — const FName DesiredAssetName = FName(UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TEXT("WAPI_") + NewAsset->GetWebAPISchema()->APIName));
206   Вызывает NewAsset->Rename(*MakeUniqueObjectName(NewAsset->GetOuter(), UWebAPIDefinition::StaticClass(), DesiredAssetName).ToString())
208   Вызывает NewAsset->GetGeneratorSettings().SetNamespace(UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(NewAsset->GetWebAPISchema()->APIName))
209   Вызывает PostImportWebAPI(NewAsset)
211   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, NewAsset)
```

<a id="sym-357976"></a>

## UWebAPIDefinitionFactory::CanReimport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 219 · function

```
bool UWebAPIDefinitionFactory::CanReimport(UObject * InObj,TArray<FString> & OutFilenames)
```

AST · строки 219–244

```
221 Если (const UWebAPIDefinition* Asset = Cast<UWebAPIDefinition>(InObj))
223   Если (const UAssetImportData* AssetImportData = Asset->AssetImportData)
225     Объявляет — const bool bIsValidFile = UWebAPIDefinitionFactory::IsValidFile(AssetImportData->GetFirstFilename());
226     Если (!bIsValidFile)
228       Возвращает false
230     Вызывает OutFilenames.Add(AssetImportData->GetFirstFilename())
232   Иначе
234     Вызывает OutFilenames.Add(TEXT(""))
237   Возвращает Algo::AnyOf(OutFilenames, [this](const FString& InFileName) { const FString FileContents = ReadFileContents(InFileName); return CanImportWebAPI(InFileName, FileContents); })
243 Возвращает false
```

<a id="sym-357977"></a>

## UWebAPIDefinitionFactory::CanReimport::__anon0c8becb80502

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 238 · function

```
UWebAPIDefinitionFactory::CanReimport::__anon0c8becb80502(const FString& InFileName)
```

Лямбда AST · строки 238–241

```
237 Захват лямбды — [this]
239 Объявляет — const FString FileContents = ReadFileContents(InFileName);
240 Возвращает CanImportWebAPI(InFileName, FileContents)
```

<a id="sym-357978"></a>

## UWebAPIDefinitionFactory::SetReimportPaths

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 246 · function

```
void UWebAPIDefinitionFactory::SetReimportPaths(UObject * InObj,const TArray<FString> & NewReimportPaths)
```

AST · строки 246–256

```
248 Объявляет — UWebAPIDefinition* Asset = Cast<UWebAPIDefinition>(InObj);
249 Если (Asset && ensure(NewReimportPaths.Num() == 1))
251   Если (UAssetImportData* AssetImportData = Asset->AssetImportData)
253     Вызывает AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-357979"></a>

## UWebAPIDefinitionFactory::Reimport

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 258 · function

```
EReimportResult::Type UWebAPIDefinitionFactory::Reimport(UObject * InObj)
```

AST · строки 258–325

```
260 Объявляет — UWebAPIDefinition* Definition = Cast<UWebAPIDefinition>(InObj);
261 Если (!Definition)
263   Возвращает EReimportResult::Failed
266 Объявляет — UAssetImportData* AssetImportData = Definition->AssetImportData;
267 Если (!AssetImportData)
269   Записывает в AssetImportData значение Definition->AssetImportData = NewObject<UAssetImportData>(Definition, TEXT("AssetImportData"))
273 Объявляет — const FString ImportedFilename = AssetImportData->GetFirstFilename();
274 Объявляет — const bool bIsValidFile = UWebAPIDefinitionFactory::IsValidFile(ImportedFilename);
275 Если (!bIsValidFile)
277   Возвращает EReimportResult::Failed
280 Если (!ImportedFilename.Len())
282   Возвращает EReimportResult::Failed
286 Если (IFileManager::Get().FileSize(*ImportedFilename) == INDEX_NONE)
288   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "UWebAPIDefinitionFactory::Reimport(): Cannot reimport, source file cannot be found.")
289   Возвращает EReimportResult::Failed
293 Вызывает Definition->GetMessageLog()->ClearLog()
295 Вызывает Definition->GetWebAPISchema()->Clear()
296 Объявляет — const FString FileContents = ReadFileContents(ImportedFilename);
298 Объявляет — const TFuture<EReimportResult::Type> ImportResult = ImportWebAPI(Definition, ImportedFilename, FileContents) .Next([this, &Definition, &AssetImportData, &ImportedFilename](bool bInSuccessful) { EReimportResult::Type ReimportResult = EReimportResult::Succeeded; if(!bInSuccessful) { UE_LOGF(LogWebAPIEditor, Warning, "UWebAPIDefinitionFactory::Reimport(): Load failed."); ReimportResult = EReimportResult::Failed; } PostImportWebAPI(Definition); // Broadcast import event, make sure all modifications are done before this AsyncTask(ENamedThreads::GameThread, [Definition] { GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetReimport(Definition); }); // Only return success if ImportWebAPI returns true AssetImportData->Update(ImportedFilename); return ReimportResult; });
322 Вызывает ImportResult.Wait()
324 Возвращает ImportResult.Get()
```

<a id="sym-357980"></a>

## UWebAPIDefinitionFactory::Reimport::__anon0c8becb80602

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 300 · function

```
UWebAPIDefinitionFactory::Reimport::__anon0c8becb80602(bool bInSuccessful)
```

Лямбда AST · строки 300–319

```
299 Захват лямбды — [this, &Definition, &AssetImportData, &ImportedFilename]
301 Объявляет — EReimportResult::Type ReimportResult = EReimportResult::Succeeded;
302 Если (!bInSuccessful)
304   Вызывает UE_LOGF(LogWebAPIEditor, Warning, "UWebAPIDefinitionFactory::Reimport(): Load failed.")
305   Записывает в ReimportResult значение EReimportResult::Failed
308 Вызывает PostImportWebAPI(Definition)
311 Вызывает AsyncTask(ENamedThreads::GameThread, [Definition] { GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetReimport(Definition); })
317 Вызывает AssetImportData->Update(ImportedFilename)
318 Возвращает ReimportResult
```

<a id="sym-357981"></a>

## UWebAPIDefinitionFactory::Reimport::__anon0c8becb80602::__anon0c8becb80702

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 312 · function

```
UWebAPIDefinitionFactory::Reimport::__anon0c8becb80602::__anon0c8becb80702
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [Definition]
313 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetReimport(Definition)
```

<a id="sym-357982"></a>

## UWebAPIDefinitionFactory::ReadFileContents

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 327 · function

```
FString UWebAPIDefinitionFactory::ReadFileContents(const FString & InFileName) const
```

AST · строки 327–337

```
329 Объявляет — FString FileContents;
330 Если (!FFileHelper::LoadFileToString(FileContents, *InFileName))
332   Вызывает UE_LOGF(LogWebAPIEditor, Error, "UWebAPIDefinitionFactory::ReadFileContents(): File contents failed to load.")
333   Возвращает TEXT("")
336 Возвращает FileContents
```

<a id="sym-357983"></a>

## UWebAPIDefinitionFactory::IsValidFile

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Factories/WebAPIDefinitionFactory.cpp, строка 339 · function

```
bool UWebAPIDefinitionFactory::IsValidFile(const FString & InFilename) const
```

AST · строки 339–343

```
341 Объявляет — const FString FileExtension = FPaths::GetExtension(InFilename, /*bIncludeDot*/ false);
342 Возвращает IsValidFileExtension(FileExtension)
```

<a id="sym-357984"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIEditorUtilities.spec.cpp, строка 13 · function

```
FWebAPIEditorUtilitiesSpec,TEXT ("Plugins.WebAPI.Editor.Utilities"),EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter|EAutomationTestFlags_ApplicationContextMask END_DEFINE_SPEC(FWebAPIEditorUtilitiesSpec)
```

Границы Ctags · строки 13–32

```
17 Объявляет — using namespace UE::WebAPI;
19 Вызывает Describe(TEXT("ToPascalCase"), [this] { It(TEXT("Strips leading illegal tokens"), [this] { const FStringView TestString = TEXT("$teststring"); const FString ExpectedString = TEXT("teststring"); const FString ResultString = UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TestString); // String equality is case-sensitive by default TestEqual("String doesn't contain illegal characters", ResultString, ExpectedString); }); })
```

<a id="sym-357985"></a>

## END_DEFINE_SPEC::__anona78f57a60102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIEditorUtilities.spec.cpp, строка 20 · function

```
END_DEFINE_SPEC::__anona78f57a60102
```

Лямбда AST · строки 20–31

```
19 Захват лямбды — [this]
21 Вызывает It(TEXT("Strips leading illegal tokens"), [this] { const FStringView TestString = TEXT("$teststring"); const FString ExpectedString = TEXT("teststring"); const FString ResultString = UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TestString); // String equality is case-sensitive by default TestEqual("String doesn't contain illegal characters", ResultString, ExpectedString); })
```

<a id="sym-357986"></a>

## END_DEFINE_SPEC::__anona78f57a60102::__anona78f57a60202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIEditorUtilities.spec.cpp, строка 22 · function

```
END_DEFINE_SPEC::__anona78f57a60102::__anona78f57a60202
```

Лямбда AST · строки 22–30

```
21 Захват лямбды — [this]
23 Объявляет — const FStringView TestString = TEXT("$teststring");
24 Объявляет — const FString ExpectedString = TEXT("teststring");
26 Объявляет — const FString ResultString = UE::WebAPI::FWebAPIStringUtilities::Get()->MakeValidMemberName(TestString);
29 Вызывает TestEqual("String doesn't contain illegal characters", ResultString, ExpectedString)
```

<a id="sym-357987"></a>

## UE::WebAPI::Testing::FTestStruct::FromJson

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonTestData.h, строка 40 · function

```
bool UE::WebAPI::Testing::FTestStruct::FromJson(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 40–49

```
43 Объявляет — bool bResult = false;
44 Обновляет bResult операцией |= с Json::TryGetField(InJsonObject, GET_MEMBER_NAME_STRING_CHECKED(FTestStruct, TestFloat), TestFloat)
45 Обновляет bResult операцией |= с Json::TryGetField(InJsonObject, GET_MEMBER_NAME_STRING_CHECKED(FTestStruct, TestText), TestText)
46 Обновляет bResult операцией |= с Json::TryGetField(InJsonObject, GET_MEMBER_NAME_STRING_CHECKED(FTestStruct, TestPtrOfContainingType), TestPtrOfContainingType)
47 Обновляет bResult операцией |= с Json::TryGetField(InJsonObject, GET_MEMBER_NAME_STRING_CHECKED(FTestStruct, ArrayOfOuterType), ArrayOfOuterType)
48 Возвращает bResult
```

<a id="sym-357988"></a>

## DeserializeJsonString

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 17 · function

```
bool DeserializeJsonString(const FString & InJsonString)
```

AST · строки 17–21

```
19 Объявляет — const TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(InJsonString);
20 Возвращает FJsonSerializer::Deserialize(JsonReader, JsonObject)
```

<a id="sym-357989"></a>

## END_DEFINE_SPEC

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 23 · function

```
END_DEFINE_SPEC(FWebAPIEditorJsonSpec)
```

Границы Ctags · строки 23–352

```
27 Объявляет — using namespace UE::WebAPI;
29 Вызывает Describe(TEXT("Deserialization"), [this] { Describe(TEXT("Enum"), [this] { It(TEXT("loads from string"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "enumValueB"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("EnumValue is EnumValueB"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueB); } }); // UEnum doesn't require a String to Value lookup - it gets that from StaticEnum<>
			It(TEXT("loads UEnum from string"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "uenumValue": "enumValueC"
				})_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, UEnumValue),
						TestObject.UEnumValue);
				
					TestTrue(TEXT("TryGetField"), bGotField);
					TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.UEnumValue, EWAPITestUEnum::EnumValueC);
				}
			});

			It(TEXT("doesn't load from string that doesn't name a valid value"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "enumValue": "invalidEnumValue" })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);
	
				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue),
						TestObject.EnumValue,
						Testing::StringToTestEnum);
								
					TestFalse(TEXT("TryGetField"), bGotField);
				}
			});

			It(TEXT("loads from integer"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "enumValue": 7 })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue),
						TestObject.EnumValue,
						Testing::StringToTestEnum);
												
					TestTrue(TEXT("TryGetField"), bGotField);
					TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueC);
				}
			});
		});

		Describe(TEXT("Arrays"), [this]
		{
			Describe(TEXT("String"), [this]
			{
				It(TEXT("loads 2 strings"), [this]
				{
					static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "arrayOfStrings": [ "test string", "string test" ] })_JSON");
					const bool bDeserialized = DeserializeJsonString(ExampleJson);
					TestTrue(TEXT("Deserialized Json"), bDeserialized);

					if(bDeserialized)
					{
						Testing::FTestClass TestObject;
						const bool bGotField = UE::Json::TryGetField(
							JsonObject,
							GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStrings),
							TestObject.ArrayOfStrings);
								
						TestTrue(TEXT("TryGetField"), bGotField);
						TestEqual(TEXT("Array has 2 elements"), TestObject.ArrayOfStrings.Num(), 2);
						TestEqual(TEXT("Array[0] is test string"), TestObject.ArrayOfStrings[0], TEXT("test string"));
						TestEqual(TEXT("Array[1] is string test"), TestObject.ArrayOfStrings[1], TEXT("string test")); 
					}
				});
			});

			Describe(TEXT("Value"), [this]
			{
				It(TEXT("loads 3 elements"), [this]
				{
					static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "arrayOfStructs": [ { "testFloat": 35.5 }, { "testText": "Some other text" }, { "testPtrOfContainingType": { "testFloat": 23.1 } } ] })_JSON");
					const bool bDeserialized = DeserializeJsonString(ExampleJson);
					TestTrue(TEXT("Deserialized Json"), bDeserialized);

					if(bDeserialized)
					{
						Testing::FTestClass TestObject;
						const bool bGotField = UE::Json::TryGetField(
							JsonObject,
							GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStructs),
							TestObject.ArrayOfStructs);
											
						TestTrue(TEXT("TryGetField"), bGotField);
						TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfStructs.Num(), 3);
						TestEqual(TEXT("Array[0].testFloat is 35.5"), TestObject.ArrayOfStructs[0].TestFloat, 35.5f);
						TestEqual(TEXT("Array[1].testText is Some other text"), TestObject.ArrayOfStructs[1].TestText.ToString(), TEXT("Some other text"));
						TestEqual(TEXT("Array[2].testPtrOfContainingType.testFloat is 23.1"), TestObject.ArrayOfStructs[2].TestPtrOfContainingType->TestFloat, 23.1f);
					}
				});
			});

			Describe(TEXT("SharedPtr"), [this]
			{
				It(TEXT("loads 3 elements"), [this]
				{
					static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "arrayOfSharedPtr": [ { "testFloat": 5.5 }, { "testText": "SharedPtr text" }, null ] })_JSON");
					const bool bDeserialized = DeserializeJsonString(ExampleJson);
					TestTrue(TEXT("Deserialized Json"), bDeserialized);

					if(bDeserialized)
					{
						Testing::FTestClass TestObject;
						const bool bGotField = UE::Json::TryGetField(
							JsonObject,
							GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtr),
							TestObject.ArrayOfSharedPtr);
	
						TestTrue(TEXT("TryGetField"), bGotField);
						TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfSharedPtr.Num(), 3);
						TestEqual(TEXT("Array[0].testFloat"), TestObject.ArrayOfSharedPtr[0]->TestFloat, 5.5f);
						TestEqual(TEXT("Array[1].testText is SharedPtr text"), TestObject.ArrayOfSharedPtr[1]->TestText.ToString(), TEXT("SharedPtr text"));
						TestNull(TEXT("Array[2]"), TestObject.ArrayOfSharedPtr[2].Get());
					}
				});

				It(TEXT("loads 4 Optional elements"), [this]
				{
					static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "arrayOfSharedPtrOptional": [ null, { "testFloat": 5.5 }, { "testText": "SharedPtr Optional text" }, null ] })_JSON");
					const bool bDeserialized = DeserializeJsonString(ExampleJson);
					TestTrue(TEXT("Deserialized Json"), bDeserialized);

					if(bDeserialized)
					{
						Testing::FTestClass TestObject;					
						const bool bGotField = UE::Json::TryGetField(
							JsonObject,
							GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtrOptional),
							TestObject.ArrayOfSharedPtrOptional);
							
						TestTrue(TEXT("TryGetField"), bGotField);
						TestEqual(TEXT("Array has 4 elements"), TestObject.ArrayOfSharedPtrOptional.Num(), 4);
						TestNull(TEXT("Array[0]"), TestObject.ArrayOfSharedPtrOptional[0].Get());
						TestEqual(TEXT("Array[1].testFloat"), TestObject.ArrayOfSharedPtrOptional[1]->GetValue().TestFloat, 5.5f);
						TestEqual(TEXT("Array[2].testText is SharedPtr Optional text"), TestObject.ArrayOfSharedPtrOptional[2]->GetValue().TestText.ToString(), TEXT("SharedPtr Optional text"));
						TestNull(TEXT("Array[3]"), TestObject.ArrayOfSharedPtrOptional[3].Get());
					}
				});
			});
		});

		Describe(TEXT("Variant"), [this]
		{
			It(TEXT("loads enum"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "Variant": "enumValueC" })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant),
						TestObject.Variant);

					if(TestTrue(TEXT("TryGetField"), bGotField))
					{
						TestTrue(TEXT("Variant is an enum"), TestObject.Variant.IsType<EWAPITestUEnum>());
						TestEqual(TEXT("Enum value is EnumValueC"), TestObject.Variant.Get<EWAPITestUEnum>(), EWAPITestUEnum::EnumValueC);
					}
				}
			});

			It(TEXT("loads struct"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "Variant": { "testFloat": 16.5, "testText": "Variant nested text" } })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant),
						TestObject.Variant);

					if(TestTrue(TEXT("TryGetField"), bGotField))
					{
						TestTrue(TEXT("Variant is a struct"), TestObject.Variant.IsType<Testing::FTestStruct>());
						TestEqual(TEXT("Variant.testFloat is 16.5"), TestObject.Variant.Get<Testing::FTestStruct>().TestFloat, 16.5f);
						TestEqual(TEXT("Variant.testText is Variant nested text"), TestObject.Variant.Get<Testing::FTestStruct>().TestText.ToString(), TEXT("Variant nested text"));
					}
				}
			});

			It(TEXT("loads boolean"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "Variant": false })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant),
						TestObject.Variant);

					if(TestTrue(TEXT("TryGetField"), bGotField))
					{
						TestEqual(TEXT("Field is a boolean"), JsonObject->GetField<EJson::Boolean>(TEXT("Variant"))->Type, EJson::Boolean);
						TestTrue(TEXT("Variant is a boolean"), TestObject.Variant.IsType<bool>());
						TestFalse(TEXT("Bool value is false"), TestObject.Variant.Get<bool>()); } } }); }); })
```

<a id="sym-357990"></a>

## END_DEFINE_SPEC::__anond4d02a590102

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 30 · function

```
END_DEFINE_SPEC::__anond4d02a590102
```

Лямбда AST · строки 30–351

```
29 Захват лямбды — [this]
31 Вызывает Describe(TEXT("Enum"), [this] { It(TEXT("loads from string"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "enumValueB"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("EnumValue is EnumValueB"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueB); } }); // UEnum doesn't require a String to Value lookup - it gets that from StaticEnum<>
			It(TEXT("loads UEnum from string"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "uenumValue": "enumValueC"
				})_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, UEnumValue),
						TestObject.UEnumValue);
				
					TestTrue(TEXT("TryGetField"), bGotField);
					TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.UEnumValue, EWAPITestUEnum::EnumValueC);
				}
			});

			It(TEXT("doesn't load from string that doesn't name a valid value"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "enumValue": "invalidEnumValue" })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);
	
				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue),
						TestObject.EnumValue,
						Testing::StringToTestEnum);
								
					TestFalse(TEXT("TryGetField"), bGotField);
				}
			});

			It(TEXT("loads from integer"), [this]
			{
				static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON( { "enumValue": 7 })_JSON");
				const bool bDeserialized = DeserializeJsonString(ExampleJson);
				TestTrue(TEXT("Deserialized Json"), bDeserialized);

				if(bDeserialized)
				{
					Testing::FTestClass TestObject;
					const bool bGotField = UE::Json::TryGetField(
						JsonObject,
						GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue),
						TestObject.EnumValue,
						Testing::StringToTestEnum);
												
					TestTrue(TEXT("TryGetField"), bGotField);
					TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueC); } }); })
125 Вызывает Describe(TEXT("Arrays"), [this] { Describe(TEXT("String"), [this] { It(TEXT("loads 2 strings"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
						"arrayOfStrings": [
					        "test string",
					        "string test"
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStrings), TestObject.ArrayOfStrings); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 2 elements"), TestObject.ArrayOfStrings.Num(), 2); TestEqual(TEXT("Array[0] is test string"), TestObject.ArrayOfStrings[0], TEXT("test string")); TestEqual(TEXT("Array[1] is string test"), TestObject.ArrayOfStrings[1], TEXT("string test")); } }); }); Describe(TEXT("Value"), [this] { It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfStructs": [
					        {
					            "testFloat": 35.5            
					        },
					        {
					            "testText": "Some other text"         
					        },
					        {
					            "testPtrOfContainingType": {
					                "testFloat": 23.1            
					            }
					        }
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStructs), TestObject.ArrayOfStructs); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfStructs.Num(), 3); TestEqual(TEXT("Array[0].testFloat is 35.5"), TestObject.ArrayOfStructs[0].TestFloat, 35.5f); TestEqual(TEXT("Array[1].testText is Some other text"), TestObject.ArrayOfStructs[1].TestText.ToString(), TEXT("Some other text")); TestEqual(TEXT("Array[2].testPtrOfContainingType.testFloat is 23.1"), TestObject.ArrayOfStructs[2].TestPtrOfContainingType->TestFloat, 23.1f); } }); }); Describe(TEXT("SharedPtr"), [this] { It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtr": [
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtr), TestObject.ArrayOfSharedPtr); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfSharedPtr.Num(), 3); TestEqual(TEXT("Array[0].testFloat"), TestObject.ArrayOfSharedPtr[0]->TestFloat, 5.5f); TestEqual(TEXT("Array[1].testText is SharedPtr text"), TestObject.ArrayOfSharedPtr[1]->TestText.ToString(), TEXT("SharedPtr text")); TestNull(TEXT("Array[2]"), TestObject.ArrayOfSharedPtr[2].Get()); } }); It(TEXT("loads 4 Optional elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtrOptional": [
							null,
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr Optional text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtrOptional), TestObject.ArrayOfSharedPtrOptional); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 4 elements"), TestObject.ArrayOfSharedPtrOptional.Num(), 4); TestNull(TEXT("Array[0]"), TestObject.ArrayOfSharedPtrOptional[0].Get()); TestEqual(TEXT("Array[1].testFloat"), TestObject.ArrayOfSharedPtrOptional[1]->GetValue().TestFloat, 5.5f); TestEqual(TEXT("Array[2].testText is SharedPtr Optional text"), TestObject.ArrayOfSharedPtrOptional[2]->GetValue().TestText.ToString(), TEXT("SharedPtr Optional text")); TestNull(TEXT("Array[3]"), TestObject.ArrayOfSharedPtrOptional[3].Get()); } }); }); })
269 Вызывает Describe(TEXT("Variant"), [this] { It(TEXT("loads enum"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": "enumValueC"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestTrue(TEXT("Variant is an enum"), TestObject.Variant.IsType<EWAPITestUEnum>()); TestEqual(TEXT("Enum value is EnumValueC"), TestObject.Variant.Get<EWAPITestUEnum>(), EWAPITestUEnum::EnumValueC); } } }); It(TEXT("loads struct"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": {
						"testFloat": 16.5,
						"testText": "Variant nested text"
					}
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestTrue(TEXT("Variant is a struct"), TestObject.Variant.IsType<Testing::FTestStruct>()); TestEqual(TEXT("Variant.testFloat is 16.5"), TestObject.Variant.Get<Testing::FTestStruct>().TestFloat, 16.5f); TestEqual(TEXT("Variant.testText is Variant nested text"), TestObject.Variant.Get<Testing::FTestStruct>().TestText.ToString(), TEXT("Variant nested text")); } } }); It(TEXT("loads boolean"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "Variant": false
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, Variant), TestObject.Variant); if(TestTrue(TEXT("TryGetField"), bGotField)) { TestEqual(TEXT("Field is a boolean"), JsonObject->GetField<EJson::Boolean>(TEXT("Variant"))->Type, EJson::Boolean); TestTrue(TEXT("Variant is a boolean"), TestObject.Variant.IsType<bool>()); TestFalse(TEXT("Bool value is false"), TestObject.Variant.Get<bool>()); } } }); })
```

<a id="sym-357991"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 32 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202
```

Лямбда AST · строки 32–123

```
31 Захват лямбды — [this]
33 Вызывает It(TEXT("loads from string"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "enumValueB"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("EnumValue is EnumValueB"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueB); } })
57 Вызывает It(TEXT("loads UEnum from string"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "uenumValue": "enumValueC"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, UEnumValue), TestObject.UEnumValue); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.UEnumValue, EWAPITestUEnum::EnumValueC); } })
79 Вызывает It(TEXT("doesn't load from string that doesn't name a valid value"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "invalidEnumValue"
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum); TestFalse(TEXT("TryGetField"), bGotField); } })
101 Вызывает It(TEXT("loads from integer"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": 7
				})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueC); } })
```

<a id="sym-357992"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590302

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 34 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590302
```

Лямбда AST · строки 34–54

```
33 Захват лямбды — [this]
35 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "enumValueB"
				})_JSON");
39 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
40 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
42 Если (bDeserialized)
44   Объявляет — Testing::FTestClass TestObject;
45   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum);
51   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
52   Вызывает TestEqual(TEXT("EnumValue is EnumValueB"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueB)
```

<a id="sym-357993"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590402

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590402
```

Лямбда AST · строки 58–77

```
57 Захват лямбды — [this]
59 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "uenumValue": "enumValueC"
				})_JSON");
63 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
64 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
66 Если (bDeserialized)
68   Объявляет — Testing::FTestClass TestObject;
69   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, UEnumValue), TestObject.UEnumValue);
74   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
75   Вызывает TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.UEnumValue, EWAPITestUEnum::EnumValueC)
```

<a id="sym-357994"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590502

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 80 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590502
```

Лямбда AST · строки 80–99

```
79 Захват лямбды — [this]
81 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": "invalidEnumValue"
				})_JSON");
85 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
86 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
88 Если (bDeserialized)
90   Объявляет — Testing::FTestClass TestObject;
91   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum);
97   Вызывает TestFalse(TEXT("TryGetField"), bGotField)
```

<a id="sym-357995"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590602

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 102 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590202::__anond4d02a590602
```

Лямбда AST · строки 102–122

```
101 Захват лямбды — [this]
103 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
				{
				    "enumValue": 7
				})_JSON");
107 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
108 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
110 Если (bDeserialized)
112   Объявляет — Testing::FTestClass TestObject;
113   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, EnumValue), TestObject.EnumValue, Testing::StringToTestEnum);
119   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
120   Вызывает TestEqual(TEXT("EnumValue is EnumValueC"), TestObject.EnumValue, Testing::EWAPITestEnum::EnumValueC)
```

<a id="sym-357996"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 126 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702
```

Лямбда AST · строки 126–267

```
125 Захват лямбды — [this]
127 Вызывает Describe(TEXT("String"), [this] { It(TEXT("loads 2 strings"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
						"arrayOfStrings": [
					        "test string",
					        "string test"
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStrings), TestObject.ArrayOfStrings); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 2 elements"), TestObject.ArrayOfStrings.Num(), 2); TestEqual(TEXT("Array[0] is test string"), TestObject.ArrayOfStrings[0], TEXT("test string")); TestEqual(TEXT("Array[1] is string test"), TestObject.ArrayOfStrings[1], TEXT("string test")); } }); })
157 Вызывает Describe(TEXT("Value"), [this] { It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfStructs": [
					        {
					            "testFloat": 35.5            
					        },
					        {
					            "testText": "Some other text"         
					        },
					        {
					            "testPtrOfContainingType": {
					                "testFloat": 23.1            
					            }
					        }
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStructs), TestObject.ArrayOfStructs); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfStructs.Num(), 3); TestEqual(TEXT("Array[0].testFloat is 35.5"), TestObject.ArrayOfStructs[0].TestFloat, 35.5f); TestEqual(TEXT("Array[1].testText is Some other text"), TestObject.ArrayOfStructs[1].TestText.ToString(), TEXT("Some other text")); TestEqual(TEXT("Array[2].testPtrOfContainingType.testFloat is 23.1"), TestObject.ArrayOfStructs[2].TestPtrOfContainingType->TestFloat, 23.1f); } }); })
197 Вызывает Describe(TEXT("SharedPtr"), [this] { It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtr": [
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtr), TestObject.ArrayOfSharedPtr); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfSharedPtr.Num(), 3); TestEqual(TEXT("Array[0].testFloat"), TestObject.ArrayOfSharedPtr[0]->TestFloat, 5.5f); TestEqual(TEXT("Array[1].testText is SharedPtr text"), TestObject.ArrayOfSharedPtr[1]->TestText.ToString(), TEXT("SharedPtr text")); TestNull(TEXT("Array[2]"), TestObject.ArrayOfSharedPtr[2].Get()); } }); It(TEXT("loads 4 Optional elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfSharedPtrOptional": [
							null,
					        {
					            "testFloat": 5.5            
					        },
					        {
					            "testText": "SharedPtr Optional text"         
					        },
					        null
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfSharedPtrOptional), TestObject.ArrayOfSharedPtrOptional); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 4 elements"), TestObject.ArrayOfSharedPtrOptional.Num(), 4); TestNull(TEXT("Array[0]"), TestObject.ArrayOfSharedPtrOptional[0].Get()); TestEqual(TEXT("Array[1].testFloat"), TestObject.ArrayOfSharedPtrOptional[1]->GetValue().TestFloat, 5.5f); TestEqual(TEXT("Array[2].testText is SharedPtr Optional text"), TestObject.ArrayOfSharedPtrOptional[2]->GetValue().TestText.ToString(), TEXT("SharedPtr Optional text")); TestNull(TEXT("Array[3]"), TestObject.ArrayOfSharedPtrOptional[3].Get()); } }); })
```

<a id="sym-357997"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590802

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 128 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590802
```

Лямбда AST · строки 128–155

```
127 Захват лямбды — [this]
129 Вызывает It(TEXT("loads 2 strings"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
						"arrayOfStrings": [
					        "test string",
					        "string test"
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStrings), TestObject.ArrayOfStrings); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 2 elements"), TestObject.ArrayOfStrings.Num(), 2); TestEqual(TEXT("Array[0] is test string"), TestObject.ArrayOfStrings[0], TEXT("test string")); TestEqual(TEXT("Array[1] is string test"), TestObject.ArrayOfStrings[1], TEXT("string test")); } })
```

<a id="sym-357998"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590802::__anond4d02a590902

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 130 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590802::__anond4d02a590902
```

Лямбда AST · строки 130–154

```
129 Захват лямбды — [this]
131 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
						"arrayOfStrings": [
					        "test string",
					        "string test"
					    ]
					})_JSON");
138 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
139 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
141 Если (bDeserialized)
143   Объявляет — Testing::FTestClass TestObject;
144   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStrings), TestObject.ArrayOfStrings);
149   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
150   Вызывает TestEqual(TEXT("Array has 2 elements"), TestObject.ArrayOfStrings.Num(), 2)
151   Вызывает TestEqual(TEXT("Array[0] is test string"), TestObject.ArrayOfStrings[0], TEXT("test string"))
152   Вызывает TestEqual(TEXT("Array[1] is string test"), TestObject.ArrayOfStrings[1], TEXT("string test"))
```

<a id="sym-357999"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590a02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 158 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590a02
```

Лямбда AST · строки 158–195

```
157 Захват лямбды — [this]
159 Вызывает It(TEXT("loads 3 elements"), [this] { static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfStructs": [
					        {
					            "testFloat": 35.5            
					        },
					        {
					            "testText": "Some other text"         
					        },
					        {
					            "testPtrOfContainingType": {
					                "testFloat": 23.1            
					            }
					        }
					    ]
					})_JSON"); const bool bDeserialized = DeserializeJsonString(ExampleJson); TestTrue(TEXT("Deserialized Json"), bDeserialized); if(bDeserialized) { Testing::FTestClass TestObject; const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStructs), TestObject.ArrayOfStructs); TestTrue(TEXT("TryGetField"), bGotField); TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfStructs.Num(), 3); TestEqual(TEXT("Array[0].testFloat is 35.5"), TestObject.ArrayOfStructs[0].TestFloat, 35.5f); TestEqual(TEXT("Array[1].testText is Some other text"), TestObject.ArrayOfStructs[1].TestText.ToString(), TEXT("Some other text")); TestEqual(TEXT("Array[2].testPtrOfContainingType.testFloat is 23.1"), TestObject.ArrayOfStructs[2].TestPtrOfContainingType->TestFloat, 23.1f); } })
```

<a id="sym-358000"></a>

## END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590a02::__anond4d02a590b02

Plugins/Experimental/Web/WebAPI/Source/WebAPIEditor/Private/Tests/WebAPIJsonUtilities.spec.cpp, строка 160 · function

```
END_DEFINE_SPEC::__anond4d02a590102::__anond4d02a590702::__anond4d02a590a02::__anond4d02a590b02
```

Лямбда AST · строки 160–194

```
159 Захват лямбды — [this]
161 Объявляет — static constexpr const TCHAR* ExampleJson = TEXT(R"_JSON(
					{
					    "arrayOfStructs": [
					        {
					            "testFloat": 35.5            
					        },
					        {
					            "testText": "Some other text"         
					        },
					        {
					            "testPtrOfContainingType": {
					                "testFloat": 23.1            
					            }
					        }
					    ]
					})_JSON");
177 Объявляет — const bool bDeserialized = DeserializeJsonString(ExampleJson);
178 Вызывает TestTrue(TEXT("Deserialized Json"), bDeserialized)
180 Если (bDeserialized)
182   Объявляет — Testing::FTestClass TestObject;
183   Объявляет — const bool bGotField = UE::Json::TryGetField( JsonObject, GET_MEMBER_NAME_STRING_CHECKED(Testing::FTestClass, ArrayOfStructs), TestObject.ArrayOfStructs);
188   Вызывает TestTrue(TEXT("TryGetField"), bGotField)
189   Вызывает TestEqual(TEXT("Array has 3 elements"), TestObject.ArrayOfStructs.Num(), 3)
190   Вызывает TestEqual(TEXT("Array[0].testFloat is 35.5"), TestObject.ArrayOfStructs[0].TestFloat, 35.5f)
191   Вызывает TestEqual(TEXT("Array[1].testText is Some other text"), TestObject.ArrayOfStructs[1].TestText.ToString(), TEXT("Some other text"))
192   Вызывает TestEqual(TEXT("Array[2].testPtrOfContainingType.testFloat is 23.1"), TestObject.ArrayOfStructs[2].TestPtrOfContainingType->TestFloat, 23.1f)
```

