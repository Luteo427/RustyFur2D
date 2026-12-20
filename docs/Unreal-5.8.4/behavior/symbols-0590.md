# Записи 589001–590000

[По модулям](README.md) · [Предыдущий том](symbols-0589.md) · [Следующий том](symbols-0591.md)

<a id="sym-589001"></a>

## FMQTTTopicFilter::~FMQTTTopicFilter

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 155 · prototype

```
FMQTTTopicFilter::~FMQTTTopicFilter()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589002"></a>

## FMQTTTopicFilter::IsValid

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 158 · prototype

```
bool FMQTTTopicFilter::IsValid() const
```

[Разбор связанной реализации](symbols-0589.md#sym-588900)

Комментарий исходника

```
Gets the validity of the TopicFilter.
```

<a id="sym-589003"></a>

## FMQTTTopicFilter::MakeValid

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 161 · prototype

```
void FMQTTTopicFilter::MakeValid()
```

[Разбор связанной реализации](symbols-0589.md#sym-588901)

Комментарий исходника

```
Attempts to make the topic TopicFilter.
```

<a id="sym-589004"></a>

## FMQTTTopicFilter::ToString

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 164 · prototype

```
FString FMQTTTopicFilter::ToString() const
```

[Разбор связанной реализации](symbols-0589.md#sym-588902)

Комментарий исходника

```
Get the TopicFilter as a string.
```

<a id="sym-589005"></a>

## FMQTTTopicTemplate::PopulateTemplate

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 173 · prototype

```
bool FMQTTTopicTemplate::PopulateTemplate(const FStringFormatNamedArguments & InArgs,FMQTTTopic & OutTopic) const
```

[Разбор связанной реализации](symbols-0589.md#sym-588903)

<a id="sym-589006"></a>

## FMQTTSubscription::FMQTTSubscription

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 180 · function

```
FMQTTSubscription::FMQTTSubscription(const FMQTTTopic & InTopic,const EMQTTQualityOfService InGrantedQoS)
```

AST · строки 180–184

```
181 Инициализирует — : Topic(InTopic) , GrantedQoS(InGrantedQoS)
183 Пустое тело функции.
```

<a id="sym-589007"></a>

## FMQTTSubscription::Matches

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 186 · prototype

```
bool FMQTTSubscription::Matches(const FString & InTopic,const FString & InSubscription)
```

[Разбор связанной реализации](symbols-0589.md#sym-588904)

<a id="sym-589008"></a>

## FMQTTSubscription::Matches

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 187 · prototype

```
bool FMQTTSubscription::Matches(const FString & InTopic) const
```

[Разбор связанной реализации](symbols-0589.md#sym-588905)

<a id="sym-589009"></a>

## FMQTTSubscription::GetTopic

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 189 · function

```
const FMQTTTopic & FMQTTSubscription::GetTopic() const
```

Границы Ctags · строки 189–189

```
189 Возвращает Topic
```

<a id="sym-589010"></a>

## FMQTTSubscription::IsValid

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 192 · prototype

```
bool FMQTTSubscription::IsValid() const
```

[Разбор связанной реализации](symbols-0589.md#sym-588906)

Комментарий исходника

```
Gets the validity of the Subscription.
```

<a id="sym-589011"></a>

## FMQTTSubscription::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 194 · prototype

```
FMQTTSubscription::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSubscriptionMessage,const FMQTTClientMessage &)
```

Явное объявление · строки 194–194

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSubscriptionMessage,const FMQTTClientMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-589012"></a>

## FMQTTSubscription::OnSubscriptionMessage

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 195 · function

```
FOnSubscriptionMessage & FMQTTSubscription::OnSubscriptionMessage()
```

Границы Ctags · строки 195–195

```
195 Возвращает OnSubscriptionMessageDelegate
```

<a id="sym-589013"></a>

## FMQTTSubscription::GetGrantedQoS

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 197 · function

```
EMQTTQualityOfService FMQTTSubscription::GetGrantedQoS() const
```

AST · строки 197–197

```
197 Возвращает GrantedQoS
```

<a id="sym-589014"></a>

## GetTypeHash

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 199 · function

```
uint32 GetTypeHash(const FMQTTSubscription & InSubscription)
```

AST · строки 199–202

```
201 Возвращает GetTypeHash(InSubscription.Topic.ToString())
```

<a id="sym-589015"></a>

## FMQTTSubscribeResult::FMQTTSubscribeResult

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 214 · prototype

```
FMQTTSubscribeResult::FMQTTSubscribeResult()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589016"></a>

## FMQTTSubscribeResult::FMQTTSubscribeResult

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTShared.h, строка 216 · function

```
FMQTTSubscribeResult::FMQTTSubscribeResult(const EMQTTSubscribeReturnCode InReturnCode,TSharedPtr<FMQTTSubscription,ESPMode::ThreadSafe> InSubscription)
```

AST · строки 216–222

```
219 Инициализирует — : ReturnCode(InReturnCode) , Subscription(MoveTemp(InSubscription))
221 Пустое тело функции.
```

<a id="sym-589017"></a>

## UMQTTSubsystem::GetOrCreateClient_WithProjectURL

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTSubsystem.h, строка 27 · prototype

```
UMQTTClientObject * UMQTTSubsystem::GetOrCreateClient_WithProjectURL(UObject * InParent)
```

[Разбор связанной реализации](symbols-0589.md#sym-588924)

<a id="sym-589018"></a>

## UMQTTSubsystem::GetOrCreateClient

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTSubsystem.h, строка 30 · prototype

```
UMQTTClientObject * UMQTTSubsystem::GetOrCreateClient(UObject * InParent,const FMQTTURL & InURL)
```

[Разбор связанной реализации](symbols-0589.md#sym-588925)

<a id="sym-589019"></a>

## UMQTTSubsystem::GetPayloadString

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTSubsystem.h, строка 33 · prototype

```
FString UMQTTSubsystem::GetPayloadString(const FMQTTClientMessage & InClientMessage)
```

[Разбор связанной реализации](symbols-0589.md#sym-588926)

<a id="sym-589020"></a>

## UMQTTSubsystem::GetPayloadJson

Plugins/Protocols/MQTT/Source/MQTTCore/Public/MQTTSubsystem.h, строка 36 · prototype

```
bool UMQTTSubsystem::GetPayloadJson(UObject * InParent,const FMQTTClientMessage & InClientMessage,FJsonObjectWrapper & OutJson)
```

[Разбор связанной реализации](symbols-0589.md#sym-588927)

<a id="sym-589021"></a>

## DEFINE_LOG_CATEGORY

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMQTTCoreEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-589022"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMQTTCoreEditor,VeryVerbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-589023"></a>

## FMQTTCoreEditorModule::StartupModule

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorModule.cpp, строка 11 · function

```
void FMQTTCoreEditorModule::StartupModule()
```

AST · строки 11–24

```
13 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
16 Если (SettingsModule != nullptr)
18   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MQTT", LOCTEXT("ProjectSettings_Label", "MQTT"), LOCTEXT("ProjectSettings_Description", "Configure MQTT settings"), GetMutableDefault<UMQTTClientSettings>() )
```

<a id="sym-589024"></a>

## FMQTTCoreEditorModule::ShutdownModule

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorModule.cpp, строка 26 · function

```
void FMQTTCoreEditorModule::ShutdownModule()
```

AST · строки 26–34

```
29 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
30 Если (SettingsModule)
32   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "MQTT")
```

<a id="sym-589025"></a>

## FMQTTCoreEditorModule::StartupModule

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorModule.h, строка 12 · prototype

```
void FMQTTCoreEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589023)

<a id="sym-589026"></a>

## FMQTTCoreEditorModule::ShutdownModule

Plugins/Protocols/MQTT/Source/MQTTCoreEditor/Private/MQTTCoreEditorModule.h, строка 13 · prototype

```
void FMQTTCoreEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589024)

<a id="sym-589027"></a>

## FRPCBaseModule::StartupModule

Plugins/RPCBase/Source/RPCBase/Private/RPCBaseModule.cpp, строка 6 · function

```
void FRPCBaseModule::StartupModule()
```

AST · строки 6–8

```
7 Пустое тело функции.
```

<a id="sym-589028"></a>

## FRPCBaseModule::ShutdownModule

Plugins/RPCBase/Source/RPCBase/Private/RPCBaseModule.cpp, строка 10 · function

```
void FRPCBaseModule::ShutdownModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-589029"></a>

## IMPLEMENT_MODULE

Plugins/RPCBase/Source/RPCBase/Private/RPCBaseModule.cpp, строка 14 · prototype

```
IMPLEMENT_MODULE(FRPCBaseModule,RPCBase)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-589030"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRPCLibraryBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-589031"></a>

## URPCLibraryBase::URPCLibraryBase

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 9 · function

```
URPCLibraryBase::URPCLibraryBase()
```

AST · строки 9–12

```
10 Пустое тело функции.
```

<a id="sym-589032"></a>

## URPCLibraryBase::~URPCLibraryBase

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 14 · function

```
URPCLibraryBase::~URPCLibraryBase()
```

AST · строки 14–23

```
16 Ветка препроцессора — #if WITH_RPC_REGISTRY
17   Если (Registrator != nullptr)
19     Вызывает Registrator->DeregisterHttpCallbacks()
20     Вызывает Registrator->RemoveFromRoot()
```

<a id="sym-589033"></a>

## URPCLibraryBase::Initialize

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 25 · function

```
void URPCLibraryBase::Initialize()
```

AST · строки 25–45

```
27 Ветка препроцессора — #if WITH_RPC_REGISTRY
28   Вызывает UE_LOGF(LogRPCLibraryBase, Display, "RPC library initialization")
30   Вызывает check(UExternalRpcRegistry::GetInstance())
32   Записывает в Registrator значение NewObject<UExternalRpcRegistrationComponent>()
33   Вызывает FParse::Value(FCommandLine::Get(), TEXT("externalrpclistenaddress="), Registrator->ListenerAddress)
34   Вызывает FParse::Value(FCommandLine::Get(), TEXT("rpcsenderid="), Registrator->SenderID)
36   Вызывает Registrator->AddToRoot()
39   Вызывает RegisterRPC( TEXT("RegistrationFinished"), FHttpPath(TEXT("/rpclibraryybase/registrationfinished")), EHttpServerRequestVerbs::VERB_POST, FHttpRequestHandler::CreateUObject(this, &URPCLibraryBase::HandleRegistrationFinishedRoute))
```

<a id="sym-589034"></a>

## URPCLibraryBase::StartListening

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 47 · function

```
void URPCLibraryBase::StartListening()
```

AST · строки 47–58

```
49 Ветка препроцессора — #if WITH_RPC_REGISTRY
50   Объявляет — static bool bListenersStarted = false;
51   Если (!bListenersStarted)
53     Вызывает UE_LOGF(LogRPCLibraryBase, Display, "FHttpServerModule: calling StartAllListeners")
54     Вызывает FHttpServerModule::Get().StartAllListeners()
55     Записывает в bListenersStarted значение true
```

<a id="sym-589035"></a>

## URPCLibraryBase::RegisterRPC

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 61 · function

```
void URPCLibraryBase::RegisterRPC(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerbs,const FHttpRequestHandler & Handler,bool bOverrideIfBound,FString OptionalCategory,FString OptionalContentType,TArray<FExternalRpcArgumentDesc> OptionalInArguments)
```

AST · строки 61–76

```
63 Если (!Registrator->RegisteredRoutes.Contains(RouteName))
65   Вызывает UE_LOGF(LogRPCLibraryBase, Display, "Registering new route %ls at path %ls", *RouteName.ToString(), *HttpPath.GetPath())
67   Объявляет — FExternalRouteInfo NewRouteInfo;
68   Записывает в NewRouteInfo.RouteName значение RouteName
69   Записывает в NewRouteInfo.RoutePath значение HttpPath
70   Записывает в NewRouteInfo.RequestVerbs значение RequestVerbs
71   Записывает в NewRouteInfo.InputContentType значение MoveTemp(OptionalContentType)
72   Записывает в NewRouteInfo.ExpectedArguments значение MoveTemp(OptionalInArguments)
73   Записывает в NewRouteInfo.RpcCategory значение MoveTemp(OptionalCategory)
74   Вызывает Registrator->RegisterHttpCallback(MoveTemp(NewRouteInfo), Registrator->CreateRouteHandle(Handler), bOverrideIfBound)
```

<a id="sym-589036"></a>

## URPCLibraryBase::HandleRegistrationFinishedRoute

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 78 · function

```
bool URPCLibraryBase::HandleRegistrationFinishedRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

AST · строки 78–91

```
80 Объявляет — FString ResponseStr;
81 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ResponseStr);
82 Вызывает JsonWriter->WriteObjectStart()
83 Вызывает JsonWriter->WriteValue(TEXT("RegistrationFinished"), RegistrationFinished)
84 Вызывает JsonWriter->WriteObjectEnd()
85 Вызывает JsonWriter->Close()
87 Объявляет — auto Response = Registrator->CreateSimpleResponse(true, ResponseStr, false);
88 Вызывает OnComplete(MoveTemp(Response))
90 Возвращает true
```

<a id="sym-589037"></a>

## URPCLibraryBase::CreateSimpleResponse

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 93 · function

```
TUniquePtr<FHttpServerResponse> URPCLibraryBase::CreateSimpleResponse(bool bInWasSuccessful,FString InValue,bool bInFatal)
```

Возвращает результат Registrator->CreateSimpleResponse с аргументами bInWasSuccessful, InValue, bInFatal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Registrator->CreateSimpleResponse(bInWasSuccessful, InValue, bInFatal)
```

<a id="sym-589038"></a>

## URPCLibraryBase::DeserializeRequest

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 98 · function

```
bool URPCLibraryBase::DeserializeRequest(TSharedPtr<FJsonObject> & RootObject,const TSharedRef<TJsonReader<>> & JsonReader,const TSharedRef<TJsonWriter<>> & JsonWriter)
```

AST · строки 98–110

```
100 Если (!FJsonSerializer::Deserialize(JsonReader, RootObject))
102   Объявляет — FString ErrorMessage = TEXT("Cannot deserialize RootObject from request body.");
103   Вызывает UE_LOGF(LogRPCLibraryBase, Warning, "%ls", *ErrorMessage)
104   Вызывает JsonWriter->WriteValue(TEXT("Error"), ErrorMessage)
105   Вызывает JsonWriter->WriteObjectEnd()
106   Вызывает JsonWriter->Close()
107   Возвращает false
109 Возвращает true
```

<a id="sym-589039"></a>

## URPCLibraryBase::GetStringField

Plugins/RPCBase/Source/RPCBase/Private/RPCLibraryBase.cpp, строка 112 · function

```
bool URPCLibraryBase::GetStringField(TSharedPtr<FJsonObject> & RootObject,FString FieldName,FString & OutFieldValue,const TSharedRef<TJsonWriter<>> & JsonWriter)
```

AST · строки 112–123

```
114 Если (!RootObject->TryGetStringField(FieldName, OutFieldValue))
116   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Cannot get field %s from request body."), *FieldName);
117   Вызывает JsonWriter->WriteValue(TEXT("Error"), ErrorMessage)
118   Вызывает JsonWriter->WriteObjectEnd()
119   Вызывает JsonWriter->Close()
120   Возвращает false
122 Возвращает true
```

<a id="sym-589040"></a>

## FRPCBaseModule::StartupModule

Plugins/RPCBase/Source/RPCBase/Public/RPCBaseModule.h, строка 10 · prototype

```
void FRPCBaseModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589027)

<a id="sym-589041"></a>

## FRPCBaseModule::ShutdownModule

Plugins/RPCBase/Source/RPCBase/Public/RPCBaseModule.h, строка 11 · prototype

```
void FRPCBaseModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589028)

<a id="sym-589042"></a>

## URPCLibraryBase::URPCLibraryBase

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 35 · prototype

```
URPCLibraryBase::URPCLibraryBase()
```

[Разбор связанной реализации](symbols-0590.md#sym-589031)

<a id="sym-589043"></a>

## URPCLibraryBase::~URPCLibraryBase

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 36 · prototype

```
URPCLibraryBase::~URPCLibraryBase()
```

[Разбор связанной реализации](symbols-0590.md#sym-589032)

<a id="sym-589044"></a>

## URPCLibraryBase::Initialize

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 38 · prototype

```
void URPCLibraryBase::Initialize()
```

[Разбор связанной реализации](symbols-0590.md#sym-589033)

<a id="sym-589045"></a>

## URPCLibraryBase::StartListening

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 39 · prototype

```
void URPCLibraryBase::StartListening()
```

[Разбор связанной реализации](symbols-0590.md#sym-589034)

<a id="sym-589046"></a>

## URPCLibraryBase::RegisterRPC

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 42 · prototype

```
void URPCLibraryBase::RegisterRPC(FName RouteName,const FHttpPath & HttpPath,const EHttpServerRequestVerbs & RequestVerb,const FHttpRequestHandler & Handler,bool bOverrideIfBound=false,FString OptionalCategory={},FString OptionalContentType={},TArray<FExternalRpcArgumentDesc> OptionalInArguments=TArray<FExternalRpcArgumentDesc> ())
```

[Разбор связанной реализации](symbols-0590.md#sym-589035)

<a id="sym-589047"></a>

## URPCLibraryBase::HandleRegistrationFinishedRoute

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 43 · prototype

```
bool URPCLibraryBase::HandleRegistrationFinishedRoute(const FHttpServerRequest & Request,const FHttpResultCallback & OnComplete)
```

[Разбор связанной реализации](symbols-0590.md#sym-589036)

<a id="sym-589048"></a>

## URPCLibraryBase::CreateSimpleResponse

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 44 · prototype

```
TUniquePtr<FHttpServerResponse> URPCLibraryBase::CreateSimpleResponse(bool bInWasSuccessful,FString InValue="",bool bInFatal=false)
```

[Разбор связанной реализации](symbols-0590.md#sym-589037)

<a id="sym-589049"></a>

## URPCLibraryBase::DeserializeRequest

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 45 · prototype

```
bool URPCLibraryBase::DeserializeRequest(TSharedPtr<FJsonObject> & RootObject,const TSharedRef<TJsonReader<>> & JsonReader,const TSharedRef<TJsonWriter<>> & JsonWriter)
```

[Разбор связанной реализации](symbols-0590.md#sym-589038)

<a id="sym-589050"></a>

## URPCLibraryBase::GetStringField

Plugins/RPCBase/Source/RPCBase/Public/RPCLibraryBase.h, строка 46 · prototype

```
bool URPCLibraryBase::GetStringField(TSharedPtr<FJsonObject> & RootObject,FString FiledName,FString & OutFieldValue,const TSharedRef<TJsonWriter<>> & JsonWriter)
```

[Разбор связанной реализации](symbols-0590.md#sym-589039)

<a id="sym-589051"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::FRenderGraphAnalyzer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.cpp, строка 14 · function

```
UE::RenderGraphInsights::FRenderGraphAnalyzer::FRenderGraphAnalyzer(TraceServices::IAnalysisSession & InSession,FRenderGraphProvider & InRenderGraphProvider)
```

AST · строки 14–18

```
15 Инициализирует — : Session(InSession) , Provider(InRenderGraphProvider) , bIsValidGraph(false)
18 Пустое тело функции.
```

<a id="sym-589052"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisBegin

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.cpp, строка 20 · function

```
void UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 20–32

```
22 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
24 Вызывает Builder.RouteEvent(RouteId_Graph, "RDGTrace", "GraphMessage")
25 Вызывает Builder.RouteEvent(RouteId_GraphEnd, "RDGTrace", "GraphEndMessage")
26 Вызывает Builder.RouteEvent(RouteId_Scope, "RDGTrace", "ScopeMessage")
27 Вызывает Builder.RouteEvent(RouteId_Pass, "RDGTrace", "PassMessage")
28 Вызывает Builder.RouteEvent(RouteId_Texture, "RDGTrace", "TextureMessage")
29 Вызывает Builder.RouteEvent(RouteId_Buffer, "RDGTrace", "BufferMessage")
31 Записывает в bIsValidGraph значение false
```

<a id="sym-589053"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::OnEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.cpp, строка 34 · function

```
bool UE::RenderGraphInsights::FRenderGraphAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

AST · строки 34–83

```
36 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FRenderGraphAnalyzer"))
38 Объявляет — TraceServices::FAnalysisSessionEditScope _(Session);
39 Выбор ветви — switch (RouteId)
41   Ветка RouteId_Graph
43     Вызывает ensure(!bIsValidGraph)
44     Объявляет — double EndTime{};
45     Вызывает Provider.AddGraph(Context, EndTime)
46     Вызывает Session.UpdateDurationSeconds(EndTime)
47     Записывает в bIsValidGraph значение true
48     Выходит из ближайшего цикла или switch — break;
50   Ветка RouteId_GraphEnd
51     Если (bIsValidGraph)
53       Вызывает Provider.AddGraphEnd()
54       Записывает в bIsValidGraph значение false
56     Выходит из ближайшего цикла или switch — break;
57   Ветка RouteId_Scope
58     Если (bIsValidGraph)
60       Вызывает Provider.AddScope(FScopePacket(Context))
62     Выходит из ближайшего цикла или switch — break;
63   Ветка RouteId_Pass
64     Если (bIsValidGraph)
66       Вызывает Provider.AddPass(FPassPacket(Context))
68     Выходит из ближайшего цикла или switch — break;
69   Ветка RouteId_Texture
70     Если (bIsValidGraph)
72       Вызывает Provider.AddTexture(FTexturePacket(Context))
74     Выходит из ближайшего цикла или switch — break;
75   Ветка RouteId_Buffer
76     Если (bIsValidGraph)
78       Вызывает Provider.AddBuffer(FBufferPacket(Context))
80     Выходит из ближайшего цикла или switch — break;
82 Возвращает true
```

<a id="sym-589054"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::FRenderGraphAnalyzer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.h, строка 19 · prototype

```
UE::RenderGraphInsights::FRenderGraphAnalyzer::FRenderGraphAnalyzer(TraceServices::IAnalysisSession & InSession,FRenderGraphProvider & InRenderGraphProvider)
```

[Разбор связанной реализации](symbols-0590.md#sym-589051)

<a id="sym-589055"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisBegin

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.h, строка 21 · prototype

```
void UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589052)

<a id="sym-589056"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisEnd

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.h, строка 22 · function

```
void UE::RenderGraphInsights::FRenderGraphAnalyzer::OnAnalysisEnd()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-589057"></a>

## UE::RenderGraphInsights::FRenderGraphAnalyzer::OnEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphAnalyzer.h, строка 23 · prototype

```
bool UE::RenderGraphInsights::FRenderGraphAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589053)

<a id="sym-589058"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::Get

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.cpp, строка 13 · function

```
FRenderGraphInsightsModule & UE::RenderGraphInsights::FRenderGraphInsightsModule::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked<FRenderGraphInsightsModule>("RenderGraphInsights")
```

<a id="sym-589059"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::StartupModule

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.cpp, строка 18 · function

```
void UE::RenderGraphInsights::FRenderGraphInsightsModule::StartupModule()
```

AST · строки 18–22

```
20 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
21 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-589060"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::ShutdownModule

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.cpp, строка 24 · function

```
void UE::RenderGraphInsights::FRenderGraphInsightsModule::ShutdownModule()
```

AST · строки 24–28

```
26 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-589061"></a>

## IMPLEMENT_MODULE

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(UE::RenderGraphInsights::FRenderGraphInsightsModule,RenderGraphInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-589062"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::Get

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.h, строка 20 · prototype

```
FRenderGraphInsightsModule & UE::RenderGraphInsights::FRenderGraphInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0590.md#sym-589058)

<a id="sym-589063"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::StartupModule

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.h, строка 23 · prototype

```
void UE::RenderGraphInsights::FRenderGraphInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589059)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-589064"></a>

## UE::RenderGraphInsights::FRenderGraphInsightsModule::ShutdownModule

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphInsightsModule.h, строка 24 · prototype

```
void UE::RenderGraphInsights::FRenderGraphInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589060)

<a id="sym-589065"></a>

## UE::RenderGraphInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 11 · prototype

```
FPacket UE::RenderGraphInsights::INSIGHTS_IMPLEMENT_RTTI(FScopePacket)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-589066"></a>

## UE::RenderGraphInsights::ConvertTo32Bits

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 22 · function

```
TRDGHandle<ObjectType,uint32> UE::RenderGraphInsights::ConvertTo32Bits(TRDGHandle<ObjectType,uint16> Handle)
```

AST · строки 22–29

```
24 Если (Handle.IsValid())
26   Возвращает TRDGHandle<ObjectType, uint32>(Handle.GetIndex())
28 Возвращает {}
```

<a id="sym-589067"></a>

## UE::RenderGraphInsights::SerializeHandle

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 32 · function

```
HandleType UE::RenderGraphInsights::SerializeHandle(const UE::Trace::IAnalyzer::FEventData & EventData,const ANSICHAR * FieldName)
```

AST · строки 32–39

```
34 Если (EventData.GetValue<bool>("IsHandleType32Bits"))
36   Возвращает EventData.GetValue<HandleType>(FieldName)
38 Возвращает ConvertTo32Bits(EventData.GetValue<TRDGHandle<typename HandleType::ObjectType, uint16>>(FieldName))
```

<a id="sym-589068"></a>

## UE::RenderGraphInsights::SerializeHandleArray

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 42 · function

```
TArray<HandleType> UE::RenderGraphInsights::SerializeHandleArray(const UE::Trace::IAnalyzer::FEventData & EventData,const ANSICHAR * FieldName)
```

AST · строки 42–59

```
44 Если (EventData.GetValue<bool>("IsHandleType32Bits"))
46   Операция — static_assert(sizeof(typename HandleType::IndexType) == 4);
47   Возвращает TArray<HandleType>(EventData.GetArrayView<HandleType>(FieldName))
50 Операция — using HandleType16 = TRDGHandle<typename HandleType::ObjectType, uint16>;
51 Объявляет — TConstArrayView<HandleType16> Handles = EventData.GetArrayView<HandleType16>(FieldName);
52 Объявляет — TArray<HandleType> Result;
53 Вызывает Result.Reserve(Handles.Num())
54 Перебор — for (HandleType16 Handle : Handles)
56   Вызывает Result.Emplace(ConvertTo32Bits(Handle))
58 Возвращает Result
```

<a id="sym-589069"></a>

## UE::RenderGraphInsights::GetSizeName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 61 · function

```
FString UE::RenderGraphInsights::GetSizeName(uint32 Bytes)
```

AST · строки 61–74

```
63 Объявляет — const uint32 KB = 1024;
64 Объявляет — const uint32 MB = 1024 * 1024;
66 Если (Bytes < MB)
68   Возвращает FString::Printf(TEXT(" (%.3fKB)"), (float)Bytes / (float)KB)
70 Иначе
72   Возвращает FString::Printf(TEXT(" (%.3fMB)"), (float)Bytes / (float)MB)
```

<a id="sym-589070"></a>

## UE::RenderGraphInsights::GetString

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 76 · function

```
FStringView UE::RenderGraphInsights::GetString(const UE::Trace::IAnalyzer::FEventData & EventData,const ANSICHAR * FieldName)
```

AST · строки 76–81

```
78 Объявляет — FStringView Value;
79 Вызывает EventData.GetString(FieldName, Value)
80 Возвращает Value
```

<a id="sym-589071"></a>

## UE::RenderGraphInsights::FPacket::FPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 83 · function

```
UE::RenderGraphInsights::FPacket::FPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 83–87

```
84 Инициализирует — : Name(GetString(Context.EventData, "Name")) , StartTime(Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("StartCycles"))) , EndTime(Context.EventTime.AsSeconds(Context.EventData.GetValue<uint64>("EndCycles")))
87 Пустое тело функции.
```

<a id="sym-589072"></a>

## UE::RenderGraphInsights::FPassIntervalPacket::FPassIntervalPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 89 · function

```
UE::RenderGraphInsights::FPassIntervalPacket::FPassIntervalPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 89–93

```
90 Инициализирует — : FPacket(Context) , FirstPass(SerializeHandle<FRDGPassHandle>(Context.EventData, "FirstPass")) , LastPass(SerializeHandle<FRDGPassHandle>(Context.EventData, "LastPass"))
93 Пустое тело функции.
```

<a id="sym-589073"></a>

## UE::RenderGraphInsights::FScopePacket::FScopePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 95 · function

```
UE::RenderGraphInsights::FScopePacket::FScopePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 95–98

```
96 Инициализирует — : FPassIntervalPacket(Context) , Depth(Context.EventData.GetValue<uint16>("Depth"))
98 Пустое тело функции.
```

<a id="sym-589074"></a>

## UE::RenderGraphInsights::FResourcePacket::FResourcePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 100 · function

```
UE::RenderGraphInsights::FResourcePacket::FResourcePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 100–135

```
101 Инициализирует — : FPassIntervalPacket(Context) , Order(Context.EventData.GetValue<uint16>("Order")) , SizeInBytes(Context.EventData.GetValue<uint64>("SizeInBytes")) , Passes(SerializeHandleArray<FRDGPassHandle>(Context.EventData, "Passes")) , bExternal(Context.EventData.GetValue<bool>("IsExternal")) , bExtracted(Context.EventData.GetValue<bool>("IsExtracted")) , bCulled(Context.EventData.GetValue<bool>("IsCulled")) , bTrackingSkipped(Context.EventData.GetValue<bool>("IsTrackingSkipped")) , bTransient(Context.EventData.GetValue<bool>("IsTransient")) , bTransientUntracked(Context.EventData.GetValue<bool>("IsTransientUntracked")) , bTransientCacheHit(Context.EventData.GetValue<bool>("IsTransientCacheHit"))
113 Объявляет — const auto TransientAllocationOffsetMins = Context.EventData.GetArrayView<uint64>("TransientAllocationOffsetMins");
114 Объявляет — const auto TransientAllocationOffsetMaxs = Context.EventData.GetArrayView<uint64>("TransientAllocationOffsetMaxs");
115 Объявляет — const auto TransientAllocationMemoryRanges = Context.EventData.GetArrayView<uint16>("TransientAllocationMemoryRanges");
116 Вызывает check(TransientAllocationOffsetMins.Num() == TransientAllocationOffsetMaxs.Num() && TransientAllocationOffsetMaxs.Num() == TransientAllocationMemoryRanges.Num())
118 Вызывает TransientAllocations.SetNum(TransientAllocationOffsetMins.Num())
120 Цикл — for (int32 LocalIndex = 0; LocalIndex < TransientAllocationOffsetMins.Num(); ++LocalIndex)
122   Записывает в TransientAllocations[LocalIndex].OffsetMin значение TransientAllocationOffsetMins[LocalIndex]
123   Записывает в TransientAllocations[LocalIndex].OffsetMax значение TransientAllocationOffsetMaxs[LocalIndex]
124   Записывает в TransientAllocations[LocalIndex].MemoryRangeIndex значение TransientAllocationMemoryRanges[LocalIndex]
127 Записывает в TransientAcquirePass значение Context.EventData.GetValue<FRDGPassHandle>("TransientAcquirePass")
128 Записывает в TransientDiscardPass значение Context.EventData.GetValue<FRDGPassHandle>("TransientDiscardPass")
130 Если (Passes.Num())
132   Записывает в FirstPass значение Passes[0]
133   Записывает в LastPass значение Passes.Last()
```

<a id="sym-589075"></a>

## UE::RenderGraphInsights::FTexturePacket::FTexturePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 137 · function

```
UE::RenderGraphInsights::FTexturePacket::FTexturePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 137–153

```
138 Инициализирует — : FResourcePacket(Context) , Handle(SerializeHandle<FRDGTextureHandle>(Context.EventData, "Handle")) , NextOwnerHandle(SerializeHandle<FRDGTextureHandle>(Context.EventData, "NextOwnerHandle"))
142 Записывает в Desc.Flags значение ETextureCreateFlags(Context.EventData.GetValue<uint64>("CreateFlags"))
143 Записывает в Desc.Dimension значение ETextureDimension(Context.EventData.GetValue<uint16>("Dimension"))
144 Записывает в Desc.Format значение EPixelFormat(Context.EventData.GetValue<uint16>("Format"))
145 Записывает в Desc.Extent.X значение Context.EventData.GetValue<uint32>("ExtentX")
146 Записывает в Desc.Extent.Y значение Context.EventData.GetValue<uint32>("ExtentY")
147 Записывает в Desc.Depth значение Context.EventData.GetValue<uint16>("Depth")
148 Записывает в Desc.ArraySize значение Context.EventData.GetValue<uint16>("ArraySize")
149 Записывает в Desc.NumMips значение Context.EventData.GetValue<uint8>("NumMips")
150 Записывает в Desc.NumSamples значение Context.EventData.GetValue<uint8>("NumSamples")
152 Обновляет Name операцией += с GetSizeName(SizeInBytes)
```

<a id="sym-589076"></a>

## UE::RenderGraphInsights::FBufferPacket::FBufferPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 155 · function

```
UE::RenderGraphInsights::FBufferPacket::FBufferPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 155–166

```
156 Инициализирует — : FResourcePacket(Context) , Handle(SerializeHandle<FRDGBufferHandle>(Context.EventData, "Handle")) , NextOwnerHandle(SerializeHandle<FRDGBufferHandle>(Context.EventData, "NextOwnerHandle"))
160 Записывает в Desc.Usage значение EBufferUsageFlags(Context.EventData.GetValue<uint32>("UsageFlags"))
161 Записывает в Desc.BytesPerElement значение Context.EventData.GetValue<uint32>("BytesPerElement")
162 Записывает в Desc.NumElements значение Context.EventData.GetValue<uint32>("NumElements")
164 Записывает в SizeInBytes значение Desc.BytesPerElement * Desc.NumElements
165 Обновляет Name операцией += с GetSizeName(SizeInBytes)
```

<a id="sym-589077"></a>

## UE::RenderGraphInsights::FPassPacket::FPassPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 168 · function

```
UE::RenderGraphInsights::FPassPacket::FPassPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 168–187

```
169 Инициализирует — : FPacket(Context) , Textures(SerializeHandleArray<FRDGTextureHandle>(Context.EventData, "Textures")) , Buffers(SerializeHandleArray<FRDGBufferHandle>(Context.EventData, "Buffers")) , Handle(SerializeHandle<FRDGPassHandle>(Context.EventData, "Handle")) , GraphicsForkPass(SerializeHandle<FRDGPassHandle>(Context.EventData, "GraphicsForkPass")) , GraphicsJoinPass(SerializeHandle<FRDGPassHandle>(Context.EventData, "GraphicsJoinPass")) , Flags(ERDGPassFlags(Context.EventData.GetValue<uint16>("Flags"))) , Pipeline(ERHIPipeline(Context.EventData.GetValue<uint8>("Pipeline"))) , bCulled(Context.EventData.GetValue<bool>("IsCulled")) , bAsyncComputeBegin(Context.EventData.GetValue<bool>("IsAsyncComputeBegin")) , bAsyncComputeEnd(Context.EventData.GetValue<bool>("IsAsyncComputeEnd")) , bSkipRenderPassBegin(Context.EventData.GetValue<bool>("SkipRenderPassBegin")) , bSkipRenderPassEnd(Context.EventData.GetValue<bool>("SkipRenderPassEnd")) , bParallelExecuteBegin(Context.EventData.GetValue<bool>("IsParallelExecuteBegin")) , bParallelExecuteEnd(Context.EventData.GetValue<bool>("IsParallelExecuteEnd")) , bParallelExecute(Context.EventData.GetValue<bool>("IsParallelExecute")) , bParallelExecuteAllowed(Context.EventData.GetValue<bool>("IsParallelExecuteAllowed")) , bParallelExecuteAsyncAllowed(Context.EventData.GetValue<bool>("IsParallelExecuteAsyncAllowed"))
187 Пустое тело функции.
```

<a id="sym-589078"></a>

## UE::RenderGraphInsights::FGraphPacket::FGraphPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 191 · function

```
UE::RenderGraphInsights::FGraphPacket::FGraphPacket(TraceServices::ILinearAllocator & Allocator,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

AST · строки 191–219

```
192 Инициализирует — : FPacket(Context) , Scopes(Allocator, PageSize) , Passes(Allocator, PageSize) , Textures(Allocator, PageSize) , Buffers(Allocator, PageSize) , PassCount(Context.EventData.GetValue<uint16>("PassCount"))
199 Записывает в NormalizedPassDuration значение (EndTime - StartTime) / double(PassCount)
201 Объявляет — const auto CommitSizes = Context.EventData.GetArrayView<uint64>("TransientMemoryCommitSizes");
202 Объявляет — const auto Capacities = Context.EventData.GetArrayView<uint64>("TransientMemoryCapacities");
203 Объявляет — const auto Flags = Context.EventData.GetArrayView<uint8>("TransientMemoryFlags");
204 Вызывает check(CommitSizes.Num() == Capacities.Num() && Capacities.Num() == Flags.Num())
206 Объявляет — uint64 CurrentOffset = 0;
207 Вызывает TransientMemoryRangeByteOffsets.Reserve(CommitSizes.Num())
209 Цикл — for (int32 Index = 0; Index < CommitSizes.Num(); ++Index)
211   Объявляет — auto& MemoryRange = TransientAllocationStats.MemoryRanges.AddDefaulted_GetRef();
212   Записывает в MemoryRange.CommitSize значение CommitSizes[Index]
213   Записывает в MemoryRange.Capacity значение Capacities[Index]
214   Записывает в MemoryRange.Flags значение (FRHITransientAllocationStats::EMemoryRangeFlags)Flags[Index]
216   Вызывает TransientMemoryRangeByteOffsets.Emplace(CurrentOffset)
217   Обновляет CurrentOffset операцией += с MemoryRange.CommitSize
```

<a id="sym-589079"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::FRenderGraphProvider

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 221 · function

```
UE::RenderGraphInsights::FRenderGraphProvider::FRenderGraphProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 221–224

```
222 Инициализирует — : Session(InSession) , GraphTimeline(Session.GetLinearAllocator())
224 Пустое тело функции.
```

<a id="sym-589080"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 226 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddGraph(const UE::Trace::IAnalyzer::FOnEventContext & Context,double & OutEndTime)
```

AST · строки 226–232

```
228 Записывает в CurrentGraph значение MakeShared<FGraphPacket>(Session.GetLinearAllocator(), Context)
229 Вызывает SanitizeName(CurrentGraph->Name)
231 Записывает в OutEndTime значение CurrentGraph->EndTime
```

<a id="sym-589081"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddGraphEnd

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 234 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddGraphEnd()
```

AST · строки 234–239

```
236 Объявляет — const double EndTime = CurrentGraph->EndTime;
237 Объявляет — const uint64 EventId = GraphTimeline.EmplaceBeginEvent(CurrentGraph->StartTime, MoveTemp(CurrentGraph));
238 Вызывает GraphTimeline.EndEvent(EventId, EndTime)
```

<a id="sym-589082"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddScope

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 241 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddScope(FScopePacket InScope)
```

AST · строки 241–252

```
243 Объявляет — const FPassPacket& FirstPass = *CurrentGraph->GetPass(InScope.FirstPass);
244 Объявляет — const FPassPacket& LastPass = *CurrentGraph->GetPass(InScope.LastPass);
246 Записывает в InScope.Graph значение CurrentGraph.Get()
247 Записывает в InScope.StartTime значение FirstPass.StartTime
248 Записывает в InScope.EndTime значение LastPass.EndTime
250 Записывает в CurrentGraph->ScopeDepth значение FMath::Max(CurrentGraph->ScopeDepth, InScope.Depth)
251 Вызывает CurrentGraph->Scopes.EmplaceBack(InScope)
```

<a id="sym-589083"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddPass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 254 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddPass(FPassPacket InPass)
```

AST · строки 254–264

```
256 Записывает в InPass.Graph значение CurrentGraph.Get()
258 Объявляет — const double NormalizedPassDuration = CurrentGraph->NormalizedPassDuration;
259 Объявляет — const uint32 PassIndex = CurrentGraph->Passes.Num();
260 Записывает в InPass.StartTime значение CurrentGraph->StartTime + NormalizedPassDuration * double(PassIndex)
261 Записывает в InPass.EndTime значение InPass.StartTime + NormalizedPassDuration
263 Вызывает CurrentGraph->Passes.EmplaceBack(InPass)
```

<a id="sym-589084"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::SetupResource

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 266 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::SetupResource(FResourcePacket & Resource)
```

AST · строки 266–290

```
268 Записывает в Resource.Graph значение CurrentGraph.Get()
270 Если (Resource.bCulled)
272   Завершает вызов без значения
275 Объявляет — const FPassPacket* FirstPass = CurrentGraph->GetPass(Resource.FirstPass);
276 Объявляет — const FPassPacket* LastPass = CurrentGraph->GetPass(Resource.LastPass);
278 Если (Resource.bExternal || Resource.bTransientUntracked)
280   Записывает в FirstPass значение CurrentGraph->GetProloguePass()
283 Если (Resource.bExtracted || Resource.bTransientUntracked)
285   Записывает в LastPass значение CurrentGraph->GetEpiloguePass()
288 Записывает в Resource.StartTime значение FirstPass->StartTime
289 Записывает в Resource.EndTime значение LastPass->EndTime
```

<a id="sym-589085"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddTexture

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 292 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddTexture(const FTexturePacket InTexture)
```

AST · строки 292–308

```
294 Объявляет — FTexturePacket& Texture = CurrentGraph->Textures.EmplaceBack(InTexture);
295 Записывает в Texture.Index значение CurrentGraph->Textures.Num() - 1
296 Вызывает SetupResource(Texture)
298 Если (const FTexturePacket* const* PreviousOwnerPtr = CurrentGraph->TextureHandleToPreviousOwner.Find(Texture.Handle))
300   Объявляет — const FTexturePacket* PreviousOwner = *PreviousOwnerPtr;
301   Записывает в Texture.PrevousOwnerHandle значение PreviousOwner->Handle
304 Если (Texture.NextOwnerHandle.IsValid())
306   Вызывает CurrentGraph->TextureHandleToPreviousOwner.Emplace(Texture.NextOwnerHandle, &Texture)
```

<a id="sym-589086"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddBuffer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.cpp, строка 310 · function

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddBuffer(const FBufferPacket InBuffer)
```

AST · строки 310–326

```
312 Объявляет — FBufferPacket& Buffer = CurrentGraph->Buffers.EmplaceBack(InBuffer);
313 Записывает в Buffer.Index значение CurrentGraph->Buffers.Num() - 1
314 Вызывает SetupResource(Buffer)
316 Если (const FBufferPacket* const* PreviousOwnerPtr = CurrentGraph->BufferHandleToPreviousOwner.Find(Buffer.Handle))
318   Объявляет — const FBufferPacket* PreviousOwner = *PreviousOwnerPtr;
319   Записывает в Buffer.PrevousOwnerHandle значение PreviousOwner->Handle
322 Если (Buffer.NextOwnerHandle.IsValid())
324   Вызывает CurrentGraph->BufferHandleToPreviousOwner.Emplace(Buffer.NextOwnerHandle, &Buffer)
```

<a id="sym-589087"></a>

## UE::RenderGraphInsights::SanitizeName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 21 · function

```
void UE::RenderGraphInsights::SanitizeName(FString & Name)
```

AST · строки 21–27

```
23 Если (Name.IsEmpty())
25   Записывает в Name значение TEXT("<unnamed>")
```

<a id="sym-589088"></a>

## UE::RenderGraphInsights::GetSanitizedName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 29 · function

```
FString UE::RenderGraphInsights::GetSanitizedName(FString Name)
```

AST · строки 29–33

```
31 Вызывает SanitizeName(Name)
32 Возвращает MoveTemp(Name)
```

<a id="sym-589089"></a>

## UE::RenderGraphInsights::FPacket::INSIGHTS_DECLARE_RTTI_BASE

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 41 · prototype

```
UE::RenderGraphInsights::FPacket::INSIGHTS_DECLARE_RTTI_BASE(FPacket)
```

[Одноимённые определения макроса](macros.md#macro-689)

<a id="sym-589090"></a>

## UE::RenderGraphInsights::FPacket::~FPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 43 · prototype

```
UE::RenderGraphInsights::FPacket::~FPacket()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589091"></a>

## UE::RenderGraphInsights::FPacket::FPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 50 · prototype

```
UE::RenderGraphInsights::FPacket::FPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589071)

<a id="sym-589092"></a>

## UE::RenderGraphInsights::FPassIntervalPacket::FPassIntervalPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 60 · prototype

```
UE::RenderGraphInsights::FPassIntervalPacket::FPassIntervalPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589072)

<a id="sym-589093"></a>

## UE::RenderGraphInsights::FScopePacket::FScopePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 71 · prototype

```
UE::RenderGraphInsights::FScopePacket::FScopePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589073)

<a id="sym-589094"></a>

## UE::RenderGraphInsights::FResourcePacket::FResourcePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 98 · prototype

```
UE::RenderGraphInsights::FResourcePacket::FResourcePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589074)

<a id="sym-589095"></a>

## UE::RenderGraphInsights::FTexturePacket::FTexturePacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 110 · prototype

```
UE::RenderGraphInsights::FTexturePacket::FTexturePacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589075)

<a id="sym-589096"></a>

## UE::RenderGraphInsights::FBufferPacket::FBufferPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 122 · prototype

```
UE::RenderGraphInsights::FBufferPacket::FBufferPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589076)

<a id="sym-589097"></a>

## UE::RenderGraphInsights::FPassPacket::FPassPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 150 · prototype

```
UE::RenderGraphInsights::FPassPacket::FPassPacket(const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589077)

<a id="sym-589098"></a>

## UE::RenderGraphInsights::FGraphPacket::FGraphPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 175 · prototype

```
UE::RenderGraphInsights::FGraphPacket::FGraphPacket(TraceServices::ILinearAllocator & Allocator,const UE::Trace::IAnalyzer::FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589078)

<a id="sym-589099"></a>

## UE::RenderGraphInsights::FGraphPacket::GetProloguePass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 177 · function

```
const FPassPacket * UE::RenderGraphInsights::FGraphPacket::GetProloguePass() const
```

AST · строки 177–180

```
179 Возвращает &Passes[0]
```

<a id="sym-589100"></a>

## UE::RenderGraphInsights::FGraphPacket::GetEpiloguePass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 182 · function

```
const FPassPacket * UE::RenderGraphInsights::FGraphPacket::GetEpiloguePass() const
```

AST · строки 182–185

```
184 Возвращает &Passes.Last()
```

<a id="sym-589101"></a>

## UE::RenderGraphInsights::FGraphPacket::GetPass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 187 · function

```
const FPassPacket * UE::RenderGraphInsights::FGraphPacket::GetPass(FRDGPassHandle Handle) const
```

AST · строки 187–190

```
189 Возвращает &Passes[Handle.GetIndex()]
```

<a id="sym-589102"></a>

## UE::RenderGraphInsights::FGraphPacket::GetTexture

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 192 · function

```
const FTexturePacket * UE::RenderGraphInsights::FGraphPacket::GetTexture(FRDGTextureHandle Handle) const
```

AST · строки 192–195

```
194 Возвращает &Textures[Handle.GetIndex()]
```

<a id="sym-589103"></a>

## UE::RenderGraphInsights::FGraphPacket::GetBuffer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 197 · function

```
const FBufferPacket * UE::RenderGraphInsights::FGraphPacket::GetBuffer(FRDGBufferHandle Handle) const
```

AST · строки 197–200

```
199 Возвращает &Buffers[Handle.GetIndex()]
```

<a id="sym-589104"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::FRenderGraphProvider

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 208 · prototype

```
UE::RenderGraphInsights::FRenderGraphProvider::FRenderGraphProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589079)

<a id="sym-589105"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 210 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddGraph(const UE::Trace::IAnalyzer::FOnEventContext & Context,double & OutEndTime)
```

[Разбор связанной реализации](symbols-0590.md#sym-589080)

<a id="sym-589106"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddGraphEnd

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 211 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddGraphEnd()
```

[Разбор связанной реализации](symbols-0590.md#sym-589081)

<a id="sym-589107"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddScope

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 212 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddScope(FScopePacket Scope)
```

[Разбор связанной реализации](symbols-0590.md#sym-589082)

<a id="sym-589108"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddPass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 213 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddPass(FPassPacket Pass)
```

[Разбор связанной реализации](symbols-0590.md#sym-589083)

<a id="sym-589109"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddTexture

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 214 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddTexture(FTexturePacket Texture)
```

[Разбор связанной реализации](symbols-0590.md#sym-589085)

<a id="sym-589110"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::AddBuffer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 215 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::AddBuffer(FBufferPacket Buffer)
```

[Разбор связанной реализации](symbols-0590.md#sym-589086)

<a id="sym-589111"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::GetGraphTimeline

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 218 · function

```
const TGraphTimeline & UE::RenderGraphInsights::FRenderGraphProvider::GetGraphTimeline() const
```

Границы Ctags · строки 218–222

```
220 Вызывает Session.ReadAccessCheck()
221 Возвращает GraphTimeline
```

<a id="sym-589112"></a>

## UE::RenderGraphInsights::FRenderGraphProvider::SetupResource

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 225 · prototype

```
void UE::RenderGraphInsights::FRenderGraphProvider::SetupResource(FResourcePacket & ResourcePacket)
```

[Разбор связанной реализации](symbols-0590.md#sym-589084)

<a id="sym-589113"></a>

## UE::RenderGraphInsights::Intersects

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 234 · function

```
bool UE::RenderGraphInsights::Intersects(const FPassIntervalPacket & A,const FPassPacket & B)
```

AST · строки 234–237

```
236 Возвращает A.FirstPass <= B.Handle && A.LastPass >= B.Handle
```

<a id="sym-589114"></a>

## UE::RenderGraphInsights::Intersects

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphProvider.h, строка 239 · function

```
bool UE::RenderGraphInsights::Intersects(const FPassIntervalPacket & A,const FPassIntervalPacket & B)
```

AST · строки 239–242

```
241 Возвращает !(B.LastPass < A.FirstPass || A.LastPass < B.FirstPass)
```

<a id="sym-589115"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnBeginSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.cpp, строка 14 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 14–33

```
16 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
18   Завершает вызов без значения
21 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
22 Если (PerSessionData == nullptr)
24   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
25   Записывает в PerSessionData->SharedData значение MakeUnique<FRenderGraphTimingViewSession>()
27   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
29 Иначе
31   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
```

<a id="sym-589116"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnEndSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.cpp, строка 35 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 35–49

```
37 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
39   Завершает вызов без значения
42 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
43 Если (PerSessionData != nullptr)
45   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
48 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-589117"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::Tick

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.cpp, строка 51 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 51–58

```
53 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
54 Если (PerSessionData != nullptr)
56   Вызывает PerSessionData->SharedData->Tick(InSession, InAnalysisSession)
```

<a id="sym-589118"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::ExtendFilterMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.cpp, строка 60 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 60–67

```
62 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
63 Если (PerSessionData != nullptr)
65   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-589119"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnBeginSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.h, строка 22 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589115)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender interface
```

<a id="sym-589120"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnEndSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.h, строка 23 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589116)

<a id="sym-589121"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::Tick

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.h, строка 24 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589117)

<a id="sym-589122"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewExtender::ExtendFilterMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewExtender.h, строка 25 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0590.md#sym-589118)

<a id="sym-589123"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnBeginSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 18 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 18–23

```
20 Записывает в TimingViewSession значение &InTimingViewSession
22 Вызывает Track.Reset()
```

<a id="sym-589124"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnEndSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 25 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 25–29

```
27 Вызывает Track.Reset()
28 Записывает в TimingViewSession значение nullptr
```

<a id="sym-589125"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::Tick

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 31 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 31–53

```
33 Записывает в AnalysisSession значение &InAnalysisSession
35 Объявляет — const FRenderGraphProvider* RenderGraphProvider = InAnalysisSession.ReadProvider<FRenderGraphProvider>(FRenderGraphProvider::ProviderName);
37 Если (RenderGraphProvider)
39   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(GetAnalysisSession());
41   Объявляет — const FRenderGraphProvider::TGraphTimeline& GraphTimeline = RenderGraphProvider->GetGraphTimeline();
43   Если (GraphTimeline.GetEventCount() && !Track.IsValid())
45     Записывает в Track значение MakeShared<FRenderGraphTrack>(*this)
46     Вызывает Track->SetVisibilityFlag(bTrackVisible)
47     Вызывает Track->SetOrder(MAX_int32)
49     Вызывает InTimingViewSession.AddScrollableTrack(Track)
50     Вызывает InTimingViewSession.InvalidateScrollableTracksOrder()
```

<a id="sym-589126"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 55 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 55–73

```
57 Вызывает InMenuBuilder.BeginSection("RenderGraphTracks", LOCTEXT("RenderGraphHeader", "RDG"))
59 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("RenderGraphTimingTracks", "RDG Tracks"), LOCTEXT("RenderGraphTimingTracks_Tooltip", "Show/hide the RDG track"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FRenderGraphTimingViewSession::ToggleRenderGraphTrack), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bTrackVisible; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
72 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-589127"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu::__anonf1a79b9e0102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 66 · function

```
UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu::__anonf1a79b9e0102()
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [this]
66 Возвращает bTrackVisible
```

<a id="sym-589128"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::ToggleRenderGraphTrack

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.cpp, строка 75 · function

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::ToggleRenderGraphTrack()
```

AST · строки 75–83

```
77 Записывает в bTrackVisible значение !bTrackVisible
79 Если (Track)
81   Вызывает Track->SetVisibilityFlag(bTrackVisible)
```

<a id="sym-589129"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::FRenderGraphTimingViewSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 22 · prototype

```
UE::RenderGraphInsights::FRenderGraphTimingViewSession::FRenderGraphTimingViewSession()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589130"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnBeginSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 24 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589123)

<a id="sym-589131"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnEndSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 25 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589124)

<a id="sym-589132"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::Tick

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 26 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589125)

<a id="sym-589133"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 27 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0590.md#sym-589126)

<a id="sym-589134"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::GetAnalysisSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 30 · function

```
const TraceServices::IAnalysisSession & UE::RenderGraphInsights::FRenderGraphTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 30–30

```
30 Возвращает *AnalysisSession
```

<a id="sym-589135"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::IsAnalysisSessionValid

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 33 · function

```
bool UE::RenderGraphInsights::FRenderGraphTimingViewSession::IsAnalysisSessionValid() const
```

Результат определяет оператор != для левого операнда AnalysisSession и правого операнда nullptr.

AST · строки 33–33

```
33 Возвращает AnalysisSession != nullptr
```

<a id="sym-589136"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::ToggleRenderGraphTrack

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 36 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTimingViewSession::ToggleRenderGraphTrack()
```

[Разбор связанной реализации](symbols-0590.md#sym-589128)

Комментарий исходника

```
Show/Hide the RenderGraph track
```

<a id="sym-589137"></a>

## UE::RenderGraphInsights::FRenderGraphTimingViewSession::GetTimingViewSession

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTimingViewSession.h, строка 38 · function

```
UE::Insights::Timing::ITimingViewSession * UE::RenderGraphInsights::FRenderGraphTimingViewSession::GetTimingViewSession() const
```

AST · строки 38–38

```
38 Возвращает TimingViewSession
```

<a id="sym-589138"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GetModuleInfo

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.cpp, строка 14 · function

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 14–18

```
16 Записывает в OutModuleInfo.Name значение ModuleName
17 Записывает в OutModuleInfo.DisplayName значение TEXT("RDG")
```

<a id="sym-589139"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::OnAnalysisBegin

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.cpp, строка 20 · function

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 20–26

```
22 Объявляет — TSharedPtr<FRenderGraphProvider> RenderGraphProvider = MakeShared<FRenderGraphProvider>(InSession);
23 Вызывает InSession.AddProvider(FRenderGraphProvider::ProviderName, RenderGraphProvider)
25 Вызывает InSession.AddAnalyzer(new FRenderGraphAnalyzer(InSession, *RenderGraphProvider))
```

<a id="sym-589140"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GetLoggers

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.cpp, строка 28 · function

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 28–31

```
30 Вызывает OutLoggers.Add(TEXT("RDG"))
```

<a id="sym-589141"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GenerateReports

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.cpp, строка 33 · function

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

AST · строки 33–36

```
34 Пустое тело функции.
```

<a id="sym-589142"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GetModuleInfo

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.h, строка 16 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0590.md#sym-589138)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-589143"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::OnAnalysisBegin

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.h, строка 17 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0590.md#sym-589139)

<a id="sym-589144"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GetLoggers

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.h, строка 18 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0590.md#sym-589140)

<a id="sym-589145"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GenerateReports

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.h, строка 19 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTraceModule::GenerateReports(const TraceServices::IAnalysisSession & Session,const TCHAR * CmdLine,const TCHAR * OutputDirectory)
```

[Разбор связанной реализации](symbols-0590.md#sym-589141)

<a id="sym-589146"></a>

## UE::RenderGraphInsights::FRenderGraphTraceModule::GetCommandLineArgument

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTraceModule.h, строка 20 · function

```
const TCHAR * UE::RenderGraphInsights::FRenderGraphTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "rdgtrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("rdgtrace")
```

<a id="sym-589147"></a>

## UE::RenderGraphInsights::GetPassColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 32 · function

```
uint32 UE::RenderGraphInsights::GetPassColor(const FPassPacket & Packet)
```

AST · строки 32–64

```
34 Объявляет — const ERDGPassFlags Flags = Packet.Flags;
36 Объявляет — uint32 Color = 0;
38 Объявляет — const bool bNoParameterPass = (!Packet.Buffers.Num() && !Packet.Textures.Num());
40 Если (bNoParameterPass && !Packet.bCulled)
42   Записывает в Color значение kNoParameterPassColor
44 Иначе
44   Если (EnumHasAnyFlags(Flags, ERDGPassFlags::AsyncCompute))
46     Записывает в Color значение kAsyncComputePassColor
48   Иначе
48     Если (EnumHasAnyFlags(Flags, ERDGPassFlags::Raster))
50       Записывает в Color значение kRasterPassColor
52     Иначе
54       Записывает в Color значение kComputePassColor
57 Если (Packet.bCulled)
59   Обновляет Color операцией &= с 0x00FFFFFF
60   Обновляет Color операцией |= с 0x40000000
63 Возвращает Color
```

<a id="sym-589148"></a>

## UE::RenderGraphInsights::GetResourceColorBySize

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 66 · function

```
uint32 UE::RenderGraphInsights::GetResourceColorBySize(uint64 Size,uint64 MaxSize)
```

AST · строки 66–72

```
68 Объявляет — const FLinearColor Low(0.01f, 0.01f, 0.01f, 0.25f);
69 Объявляет — const FLinearColor High(1.0, 0.1f, 0.1f, 1.0f);
70 Объявляет — const float Percentage = FMath::Sqrt(float(Size) / float(MaxSize));
71 Возвращает FLinearColor::LerpUsingHSV(Low, High, Percentage).ToFColor(false).ToPackedARGB()
```

<a id="sym-589149"></a>

## UE::RenderGraphInsights::GetResourceColorByTransientCache

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 74 · function

```
uint32 UE::RenderGraphInsights::GetResourceColorByTransientCache(bool bHit)
```

AST · строки 74–79

```
76 Объявляет — static const uint32 HitColor = FLinearColor(0.01f, 0.01f, 0.01f, 0.25f).ToFColor(false).ToPackedARGB();
77 Объявляет — static const uint32 MissColor = FLinearColor(1.0f, 0.1f, 0.1f, 1.0f).ToFColor(false).ToPackedARGB();
78 Возвращает bHit ? HitColor : MissColor
```

<a id="sym-589150"></a>

## UE::RenderGraphInsights::GetResourceColorByName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 81 · function

```
uint32 UE::RenderGraphInsights::GetResourceColorByName(const TCHAR * Str)
```

AST · строки 81–92

```
83 Объявляет — uint32 Color = 0;
84 Если (Str != nullptr)
86   Цикл — for (const TCHAR* c = Str; *c; ++c)
88     Записывает в Color значение (Color + *c) * 0x2c2c57ed
91 Возвращает Color | 0xFF000000
```

<a id="sym-589151"></a>

## UE::RenderGraphInsights::AddVisibleItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 97 · function

```
VisibleItemType & UE::RenderGraphInsights::AddVisibleItem(TArray<VisibleItemType> & VisibleItems,const VisibleItemType & InVisibleItem)
```

Границы Ctags · строки 97–106

```
99 Объявляет — const uint32 VisibleIndex = VisibleItems.Num();
101 Объявляет — VisibleItemType& VisibleItem = VisibleItems.Emplace_GetRef(InVisibleItem);
102 Вызывает check(VisibleItem.GetPacket().VisibleIndex == kInvalidVisibleIndex)
103 Записывает в VisibleItem.GetPacket().VisibleIndex значение VisibleIndex
104 Записывает в VisibleItem.Index значение VisibleIndex
105 Возвращает VisibleItem
```

<a id="sym-589152"></a>

## UE::RenderGraphInsights::ResetVisibleItemArray

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 109 · function

```
void UE::RenderGraphInsights::ResetVisibleItemArray(TArray<VisibleItemType> & VisibleItems)
```

AST · строки 109–117

```
111 Перебор — for (VisibleItemType& VisibleItem : VisibleItems)
113   Вызывает check(VisibleItem.GetPacket().VisibleIndex == VisibleItem.Index)
114   Записывает в VisibleItem.GetPacket().VisibleIndex значение kInvalidVisibleIndex
116 Вызывает VisibleItems.Empty()
```

<a id="sym-589153"></a>

## UE::RenderGraphInsights::AddVisibleResource

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 120 · function

```
VisibleResourceType & UE::RenderGraphInsights::AddVisibleResource(TArray<VisibleResourceType> & VisibleResources,const VisibleResourceType & InVisibleResource)
```

Границы Ctags · строки 120–129

```
122 Объявляет — const uint32 VisibleIndex = VisibleResources.Num();
124 Объявляет — VisibleResourceType& VisibleResource = VisibleResources.Emplace_GetRef(InVisibleResource);
125 Вызывает check(!VisibleResource.GetPacket().VisibleItems.Contains(VisibleIndex))
126 Вызывает VisibleResource.GetPacket().VisibleItems.Emplace(VisibleIndex)
127 Записывает в VisibleResource.Index значение VisibleIndex
128 Возвращает VisibleResource
```

<a id="sym-589154"></a>

## UE::RenderGraphInsights::ResetVisibleResourceArray

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 132 · function

```
void UE::RenderGraphInsights::ResetVisibleResourceArray(TArray<VisibleResourceType> & VisibleResources)
```

AST · строки 132–139

```
134 Перебор — for (VisibleResourceType& VisibleResource : VisibleResources)
136   Вызывает VisibleResource.GetPacket().VisibleItems.Reset()
138 Вызывает VisibleResources.Empty()
```

<a id="sym-589155"></a>

## UE::RenderGraphInsights::FRenderGraphTimingEvent::FRenderGraphTimingEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 147 · function

```
UE::RenderGraphInsights::FRenderGraphTimingEvent::FRenderGraphTimingEvent(const TSharedRef<const FBaseTimingTrack> InTrack,const FVisibleItem & InItem)
```

AST · строки 147–149

```
148 Инициализирует — : FTimingEvent(InTrack, InItem.Packet->StartTime, InItem.Packet->EndTime, (int32)InItem.DepthH)
149 Пустое тело функции.
```

<a id="sym-589156"></a>

## UE::RenderGraphInsights::FRenderGraphTimingEvent::Equals

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 151 · function

```
bool UE::RenderGraphInsights::FRenderGraphTimingEvent::Equals(const ITimingEvent & Other) const
```

AST · строки 151–158

```
153 Если (Other.Is<FRenderGraphTimingEvent>())
155   Возвращает &GetPacket() == &Other.As<FRenderGraphTimingEvent>().GetPacket()
157 Возвращает false
```

<a id="sym-589157"></a>

## UE::RenderGraphInsights::FRenderGraphTimingEvent::GetItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 160 · prototype

```
const FVisibleItem & UE::RenderGraphInsights::FRenderGraphTimingEvent::GetItem() const
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589158"></a>

## UE::RenderGraphInsights::FRenderGraphTimingEvent::GetPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 161 · prototype

```
const FPacket & UE::RenderGraphInsights::FRenderGraphTimingEvent::GetPacket() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589159"></a>

## UE::RenderGraphInsights::FRenderGraphTimingEvent::GetAllocationIndex

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 162 · function

```
uint32 UE::RenderGraphInsights::FRenderGraphTimingEvent::GetAllocationIndex() const
```

AST · строки 162–162

```
162 Возвращает 0
```

<a id="sym-589160"></a>

## UE::RenderGraphInsights::TRenderGraphTimingEventHelper::TRenderGraphTimingEventHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 169 · function

```
UE::RenderGraphInsights::TRenderGraphTimingEventHelper::TRenderGraphTimingEventHelper(const TSharedRef<const FBaseTimingTrack> & InTrack,const ItemType & InItem)
```

AST · строки 169–176

```
170 Инициализирует — : FRenderGraphTimingEvent(InTrack, InItem) , Item(InItem)
173 Записывает в Item.Index значение kInvalidVisibleIndex
174 Записывает в Item.StartTime значение GetPacket().StartTime
175 Записывает в Item.EndTime значение GetPacket().EndTime
```

<a id="sym-589161"></a>

## UE::RenderGraphInsights::TRenderGraphTimingEventHelper::GetItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 178 · function

```
const ItemType & UE::RenderGraphInsights::TRenderGraphTimingEventHelper::GetItem() const
```

Границы Ctags · строки 178–181

```
180 Возвращает Item
```

<a id="sym-589162"></a>

## UE::RenderGraphInsights::TRenderGraphTimingEventHelper::GetPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 183 · function

```
const typename ItemType::PacketType & UE::RenderGraphInsights::TRenderGraphTimingEventHelper::GetPacket() const
```

Возвращает результат Item.GetPacket без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает Item.GetPacket()
```

<a id="sym-589163"></a>

## UE::RenderGraphInsights::FVisibleScopeEvent::FVisibleScopeEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 196 · function

```
UE::RenderGraphInsights::FVisibleScopeEvent::FVisibleScopeEvent(const TSharedRef<const FBaseTimingTrack> & InTrack,const FVisibleScope & InItem)
```

AST · строки 196–198

```
197 Инициализирует — : TRenderGraphTimingEventHelper<FVisibleScope>(InTrack, InItem)
198 Пустое тело функции.
```

<a id="sym-589164"></a>

## UE::RenderGraphInsights::FVisiblePassEvent::FVisiblePassEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 205 · function

```
UE::RenderGraphInsights::FVisiblePassEvent::FVisiblePassEvent(const TSharedRef<const FBaseTimingTrack> & InTrack,const FVisiblePass & InItem)
```

AST · строки 205–207

```
206 Инициализирует — : TRenderGraphTimingEventHelper<FVisiblePass>(InTrack, InItem)
207 Пустое тело функции.
```

<a id="sym-589165"></a>

## UE::RenderGraphInsights::FVisibleTextureEvent::FVisibleTextureEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 214 · function

```
UE::RenderGraphInsights::FVisibleTextureEvent::FVisibleTextureEvent(const TSharedRef<const FBaseTimingTrack> & InTrack,const FVisibleTexture & InItem)
```

AST · строки 214–216

```
215 Инициализирует — : TRenderGraphTimingEventHelper<FVisibleTexture>(InTrack, InItem)
216 Пустое тело функции.
```

<a id="sym-589166"></a>

## UE::RenderGraphInsights::FVisibleTextureEvent::GetAllocationIndex

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 218 · function

```
uint32 UE::RenderGraphInsights::FVisibleTextureEvent::GetAllocationIndex() const
```

AST · строки 218–218

```
218 Возвращает GetItem().AllocationIndex
```

<a id="sym-589167"></a>

## UE::RenderGraphInsights::FVisibleBufferEvent::FVisibleBufferEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 225 · function

```
UE::RenderGraphInsights::FVisibleBufferEvent::FVisibleBufferEvent(const TSharedRef<const FBaseTimingTrack> & InTrack,const FVisibleBuffer & InItem)
```

AST · строки 225–227

```
226 Инициализирует — : TRenderGraphTimingEventHelper<FVisibleBuffer>(InTrack, InItem)
227 Пустое тело функции.
```

<a id="sym-589168"></a>

## UE::RenderGraphInsights::FVisibleBufferEvent::GetAllocationIndex

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 229 · function

```
uint32 UE::RenderGraphInsights::FVisibleBufferEvent::GetAllocationIndex() const
```

AST · строки 229–229

```
229 Возвращает GetItem().AllocationIndex
```

<a id="sym-589169"></a>

## UE::RenderGraphInsights::TryGetPassPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 232 · function

```
const FPassPacket * UE::RenderGraphInsights::TryGetPassPacket(const TSharedPtr<const ITimingEvent> & TimingEventBase)
```

AST · строки 232–242

```
234 Если (TimingEventBase)
236   Если (TimingEventBase->Is<FVisiblePassEvent>())
238     Возвращает &TimingEventBase->As<FVisiblePassEvent>().GetPacket()
241 Возвращает nullptr
```

<a id="sym-589170"></a>

## UE::RenderGraphInsights::FPacketFilter::FPacketFilter

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 252 · function

```
UE::RenderGraphInsights::FPacketFilter::FPacketFilter(const TSharedPtr<const FRenderGraphTimingEvent> & InEvent)
```

AST · строки 252–257

```
253 Инициализирует — : Event(InEvent) , Packet(&InEvent->GetPacket()) , Graph(Packet->Graph) , AllocationIndex(InEvent->GetAllocationIndex())
257 Пустое тело функции.
```

<a id="sym-589171"></a>

## UE::RenderGraphInsights::FPacketFilter::~FPacketFilter

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 258 · function

```
UE::RenderGraphInsights::FPacketFilter::~FPacketFilter()
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-589172"></a>

## UE::RenderGraphInsights::FPacketFilter::FilterPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 260 · function

```
bool UE::RenderGraphInsights::FPacketFilter::FilterPacket(const FPacket & PacketToFilter) const
```

AST · строки 260–289

```
262 Если (FilterPacketExact(PacketToFilter))
264   Возвращает true
267 Если (PacketToFilter.Graph != Graph)
269   Возвращает false
272 Если (Packet->Is<FScopePacket>())
274   Объявляет — const FScopePacket& Scope = Packet->As<FScopePacket>();
276   Если (PacketToFilter.Is<FPassIntervalPacket>())
278     Объявляет — const FPassIntervalPacket& PassIntervalToFilter = PacketToFilter.As<FPassIntervalPacket>();
279     Возвращает Intersects(Scope, PassIntervalToFilter)
281   Иначе
281     Если (PacketToFilter.Is<FPassPacket>())
283       Объявляет — const FPassPacket& PassToFilter = PacketToFilter.As<FPassPacket>();
284       Возвращает Intersects(Scope, PassToFilter)
288 Возвращает false
```

<a id="sym-589173"></a>

## UE::RenderGraphInsights::FPacketFilter::FilterPacketExact

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 291 · function

```
bool UE::RenderGraphInsights::FPacketFilter::FilterPacketExact(const FPacket & PacketToFilter) const
```

AST · строки 291–294

```
293 Возвращает Packet == &PacketToFilter
```

<a id="sym-589174"></a>

## UE::RenderGraphInsights::FPacketFilter::GetPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 296 · function

```
const FPacket & UE::RenderGraphInsights::FPacketFilter::GetPacket() const
```

Границы Ctags · строки 296–299

```
298 Возвращает *Packet
```

<a id="sym-589175"></a>

## UE::RenderGraphInsights::FPacketFilter::GetGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 301 · function

```
const FGraphPacket & UE::RenderGraphInsights::FPacketFilter::GetGraph() const
```

Границы Ctags · строки 301–304

```
303 Возвращает *Graph
```

<a id="sym-589176"></a>

## UE::RenderGraphInsights::FPacketFilter::GetAllocationIndex

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 306 · function

```
uint32 UE::RenderGraphInsights::FPacketFilter::GetAllocationIndex() const
```

AST · строки 306–309

```
308 Возвращает AllocationIndex
```

<a id="sym-589177"></a>

## UE::RenderGraphInsights::FPacketFilter::FilterTrack

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 313 · function

```
bool UE::RenderGraphInsights::FPacketFilter::FilterTrack(const FBaseTimingTrack & InTrack) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 313–313

```
313 Возвращает true
```

<a id="sym-589178"></a>

## UE::RenderGraphInsights::FPacketFilter::FilterEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 314 · function

```
bool UE::RenderGraphInsights::FPacketFilter::FilterEvent(const ITimingEvent & InEvent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 314–314

```
314 Возвращает true
```

<a id="sym-589179"></a>

## UE::RenderGraphInsights::FPacketFilter::FilterEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 315 · function

```
bool UE::RenderGraphInsights::FPacketFilter::FilterEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-589180"></a>

## UE::RenderGraphInsights::FPacketFilter::GetChangeNumber

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 316 · function

```
uint32 UE::RenderGraphInsights::FPacketFilter::GetChangeNumber() const
```

AST · строки 316–316

```
316 Возвращает 0
```

<a id="sym-589181"></a>

## UE::RenderGraphInsights::TryFilterPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 325 · function

```
bool UE::RenderGraphInsights::TryFilterPacket(const FPacketFilter * Filter,const FPacket & Packet)
```

AST · строки 325–328

```
327 Возвращает Filter ? Filter->FilterPacket(Packet) : false
```

<a id="sym-589182"></a>

## UE::RenderGraphInsights::TryFilterPacketExact

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 330 · function

```
bool UE::RenderGraphInsights::TryFilterPacketExact(const FPacketFilter * Filter,const FPacket & Packet)
```

AST · строки 330–333

```
332 Возвращает Filter ? Filter->FilterPacketExact(Packet) : false
```

<a id="sym-589183"></a>

## UE::RenderGraphInsights::GetPacketFilter

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 335 · function

```
const FPacketFilter * UE::RenderGraphInsights::GetPacketFilter(const TSharedPtr<ITimingEventFilter> & EventFilter)
```

AST · строки 335–342

```
337 Если (EventFilter && EventFilter->Is<FPacketFilter>())
339   Возвращает &EventFilter->As<FPacketFilter>()
341 Возвращает nullptr
```

<a id="sym-589184"></a>

## UE::RenderGraphInsights::FVisibleItem::GetBoundingBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 346 · function

```
FBoundingBox UE::RenderGraphInsights::FVisibleItem::GetBoundingBox(const FTimingViewLayout & Layout) const
```

AST · строки 346–349

```
348 Возвращает FBoundingBox(FVector2D(SlateX, DepthY), FVector2D(SlateX + SlateW, DepthY + DepthH))
```

<a id="sym-589185"></a>

## UE::RenderGraphInsights::FVisibleItem::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 351 · function

```
void UE::RenderGraphInsights::FVisibleItem::Draw(FRenderGraphTrackDrawStateBuilder & Builder) const
```

AST · строки 351–361

```
353 Если (DepthH != 1.0f || FMath::Fractional(DepthY) != 0.0f)
355   Вызывает Builder.AddEvent(StartTime, EndTime, DepthY, DepthH, Color, [this](float) { return Name; })
357 Иначе
359   Вызывает Builder.AddEvent(StartTime, EndTime, DepthY, Color, [this](float) { return Name; })
```

<a id="sym-589186"></a>

## UE::RenderGraphInsights::FVisibleItem::Draw::__anon90c57c4c0102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 355 · function

```
UE::RenderGraphInsights::FVisibleItem::Draw::__anon90c57c4c0102(float)
```

Лямбда AST · строки 355–355

```
355 Захват лямбды — [this]
355 Возвращает Name
```

<a id="sym-589187"></a>

## UE::RenderGraphInsights::FVisibleItem::Draw::__anon90c57c4c0202

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 359 · function

```
UE::RenderGraphInsights::FVisibleItem::Draw::__anon90c57c4c0202(float)
```

Лямбда AST · строки 359–359

```
359 Захват лямбды — [this]
359 Возвращает Name
```

<a id="sym-589188"></a>

## UE::RenderGraphInsights::FVisibleGraph::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 365 · function

```
void UE::RenderGraphInsights::FVisibleGraph::Reset()
```

AST · строки 365–371

```
367 Вызывает ResetVisibleItemArray(Scopes)
368 Вызывает ResetVisibleItemArray(Passes)
369 Вызывает ResetVisibleResourceArray(Textures)
370 Вызывает ResetVisibleResourceArray(Buffers)
```

<a id="sym-589189"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddScope

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 373 · function

```
void UE::RenderGraphInsights::FVisibleGraph::AddScope(const FVisibleScope & VisibleScope)
```

Передаёт управление AddVisibleItem с аргументами Scopes, VisibleScope. Сам вызов записан как отдельная инструкция.

AST · строки 373–376

```
375 Вызывает AddVisibleItem(Scopes, VisibleScope)
```

<a id="sym-589190"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddPass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 378 · function

```
void UE::RenderGraphInsights::FVisibleGraph::AddPass(const FVisiblePass & InVisiblePass)
```

AST · строки 378–386

```
380 Объявляет — const FVisiblePass& VisiblePass = AddVisibleItem(Passes, InVisiblePass);
382 Если (EnumHasAnyFlags(VisiblePass.GetPacket().Flags, ERDGPassFlags::AsyncCompute))
384   Вызывает AsyncComputePasses.Add(VisiblePass.Index)
```

<a id="sym-589191"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddTexture

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 388 · function

```
void UE::RenderGraphInsights::FVisibleGraph::AddTexture(const FVisibleTexture & VisibleTexture)
```

AST · строки 388–393

```
390 Вызывает AddVisibleResource(Textures, VisibleTexture)
392 Записывает в DepthH значение FMath::Max(DepthH, VisibleTexture.DepthY + VisibleTexture.DepthH)
```

<a id="sym-589192"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddBuffer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 395 · function

```
void UE::RenderGraphInsights::FVisibleGraph::AddBuffer(const FVisibleBuffer & VisibleBuffer)
```

AST · строки 395–400

```
397 Вызывает AddVisibleResource(Buffers, VisibleBuffer)
399 Записывает в DepthH значение FMath::Max(DepthH, VisibleBuffer.DepthY + VisibleBuffer.DepthH)
```

<a id="sym-589193"></a>

## UE::RenderGraphInsights::FVisibleGraph::FindItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 402 · function

```
const FVisibleItem * UE::RenderGraphInsights::FVisibleGraph::FindItem(float InSlateX,float InDepthY) const
```

AST · строки 402–437

```
404 Перебор — for (const FVisibleTexture& Texture : Textures)
406   Если (Texture.Intersects(InSlateX, InDepthY))
408     Возвращает &Texture
412 Перебор — for (const FVisibleBuffer& Buffer : Buffers)
414   Если (Buffer.Intersects(InSlateX, InDepthY))
416     Возвращает &Buffer
420 Перебор — for (const FVisibleScope& Scope : Scopes)
422   Если (Scope.Intersects(InSlateX, InDepthY))
424     Возвращает &Scope
428 Перебор — for (const FVisiblePass& Pass : Passes)
430   Если (Pass.Intersects(InSlateX, InDepthY))
432     Возвращает &Pass
436 Возвращает nullptr
```

<a id="sym-589194"></a>

## UE::RenderGraphInsights::FVisibleGraph::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 439 · function

```
void UE::RenderGraphInsights::FVisibleGraph::Draw(FRenderGraphTrackDrawStateBuilder & Builder) const
```

Передаёт управление Builder.AddEvent с аргументами StartTime, EndTime, 0, Name, 0, kBuilderColor. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает Builder.AddEvent(StartTime, EndTime, 0, Name, 0, kBuilderColor)
```

<a id="sym-589195"></a>

## UE::RenderGraphInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 447 · function

```
FRenderGraphTimingEvent UE::RenderGraphInsights::INSIGHTS_IMPLEMENT_RTTI(FPacketFilter)
```

Передаёт управление SetValidLocations с аргументами ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 447–464

```
463 Вызывает SetValidLocations(ETimingTrackLocation::Scrollable | ETimingTrackLocation::TopDocked | ETimingTrackLocation::BottomDocked)
```

<a id="sym-589196"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetTextureColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 466 · function

```
uint32 UE::RenderGraphInsights::FRenderGraphTrack::GetTextureColor(const FTexturePacket & Texture,uint64 MaxSizeInBytes) const
```

AST · строки 466–485

```
468 Если (Texture.bTransientUntracked)
470   Возвращает kUntrackedColor
472 Если (ResourceColor == EResourceColor::Name)
474   Возвращает GetResourceColorByName(*Texture.Name)
476 Если (ResourceColor == EResourceColor::Type)
478   Возвращает kTextureColor
480 Если (ResourceColor == EResourceColor::TransientCache)
482   Возвращает GetResourceColorByTransientCache(!Texture.bTransient || Texture.bTransientCacheHit)
484 Возвращает GetResourceColorBySize(Texture.SizeInBytes, MaxSizeInBytes)
```

<a id="sym-589197"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetBufferColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 487 · function

```
uint32 UE::RenderGraphInsights::FRenderGraphTrack::GetBufferColor(const FBufferPacket & Buffer,uint64 MaxSizeInBytes) const
```

AST · строки 487–506

```
489 Если (Buffer.bTransientUntracked)
491   Возвращает kUntrackedColor
493 Если (ResourceColor == EResourceColor::Name)
495   Возвращает GetResourceColorByName(*Buffer.Name)
497 Если (ResourceColor == EResourceColor::Type)
499   Возвращает kBufferColor
501 Если (ResourceColor == EResourceColor::TransientCache)
503   Возвращает GetResourceColorByTransientCache(!Buffer.bTransient || Buffer.bTransientCacheHit)
505 Возвращает GetResourceColorBySize(Buffer.SizeInBytes, MaxSizeInBytes)
```

<a id="sym-589198"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepth

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 508 · function

```
float UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepth(uint64 MemoryOffset) const
```

AST · строки 508–518

```
510 Если (MemoryOffset == 0)
512   Возвращает 0
514 Иначе
516   Возвращает FMath::Max((float)MemoryOffset / TransientBytesPerDepthSlot, 1.0f / 16.0f)
```

<a id="sym-589199"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToSlateY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 520 · function

```
float UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToSlateY(const FTimingViewLayout & Layout,uint64 MemoryOffset) const
```

AST · строки 520–523

```
522 Возвращает (Layout.EventH + Layout.EventDY) * TransientByteOffsetToDepth(MemoryOffset)
```

<a id="sym-589200"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 525 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::Reset()
```

AST · строки 525–532

```
527 Вызывает FBaseTimingTrack::Reset()
529 Записывает в NumLanes значение 0
530 Вызывает DrawState->Reset()
531 Вызывает FilteredDrawState->Reset()
```

<a id="sym-589201"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PreUpdate

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 534 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 534–657

```
536 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
537 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
539 Если (IsDirty() || Viewport.IsHorizontalViewportDirty())
541   Вызывает ClearDirtyFlag()
543   Перебор — for (FVisibleGraph& VisibleGraph : VisibleGraphs)
545     Вызывает VisibleGraph.Reset()
547   Вызывает ResetVisibleItemArray(VisibleGraphs)
549   Объявляет — int32 MaxDepth = -1;
552   Объявляет — FRenderGraphTrackDrawStateBuilder Builder(*DrawState, Viewport);
554   Вызывает BuildDrawState(Builder, Context)
556   Вызывает Builder.Flush()
558   Если (Builder.GetMaxDepth() > MaxDepth)
560     Записывает в MaxDepth значение Builder.GetMaxDepth()
564   Объявляет — const TSharedPtr<ITimingEventFilter> EventFilter = Context.GetEventFilter();
565   Если ((EventFilter.IsValid() && EventFilter->FilterTrack(*this)))
567     Объявляет — const bool bFastLastBuild = FilteredDrawStateInfo.LastBuildDuration < 0.005;
568     Объявляет — const bool bFilterPointerChanged = !FilteredDrawStateInfo.LastEventFilter.HasSameObject(EventFilter.Get());
570     Если (bFastLastBuild || bFilterPointerChanged)
572       Записывает в FilteredDrawStateInfo.LastEventFilter значение EventFilter
573       Записывает в FilteredDrawStateInfo.ViewportStartTime значение Viewport.GetStartTime()
574       Записывает в FilteredDrawStateInfo.ViewportScaleX значение Viewport.GetScaleX()
575       Записывает в FilteredDrawStateInfo.Counter значение 0
577     Иначе
579       Если (FilteredDrawStateInfo.ViewportStartTime == Viewport.GetStartTime() && FilteredDrawStateInfo.ViewportScaleX == Viewport.GetScaleX())
582         Если (FilteredDrawStateInfo.Counter > 0)
584           Операция — FilteredDrawStateInfo.Counter--
587       Иначе
589         Записывает в FilteredDrawStateInfo.ViewportStartTime значение Viewport.GetStartTime()
590         Записывает в FilteredDrawStateInfo.ViewportScaleX значение Viewport.GetScaleX()
591         Записывает в FilteredDrawStateInfo.Counter значение 1
595     Если (FilteredDrawStateInfo.Counter == 0)
597       Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
599       Объявляет — FRenderGraphTrackDrawStateBuilder Builder(*FilteredDrawState, Viewport);
600       Вызывает BuildFilteredDrawState(Builder, Context)
601       Вызывает Builder.Flush()
603       Объявляет — const uint64 EndTime = FPlatformTime::Cycles64();
604       Записывает в FilteredDrawStateInfo.LastBuildDuration значение static_cast<double>(EndTime - StartTime) * FPlatformTime::GetSecondsPerCycle64()
606     Иначе
608       Вызывает FilteredDrawState->Reset()
609       Записывает в FilteredDrawStateInfo.Opacity значение 0.0f
610       Вызывает SetDirtyFlag()
613   Иначе
615     Записывает в FilteredDrawStateInfo.LastBuildDuration значение 0.0
617     Если (FilteredDrawStateInfo.LastEventFilter.IsValid())
619       Вызывает FilteredDrawStateInfo.LastEventFilter.Reset()
620       Записывает в FilteredDrawStateInfo.Counter значение 0
621       Вызывает FilteredDrawState->Reset()
625   Записывает в NumLanes значение MaxDepth + 1
628 Объявляет — const float CurrentTrackHeight = GetHeight();
629 Объявляет — const float DesiredTrackHeight = Layout.ComputeTrackHeight(NumLanes);
631 Если (CurrentTrackHeight < DesiredTrackHeight)
633   Объявляет — float NewTrackHeight;
634   Если (Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
636     Записывает в NewTrackHeight значение DesiredTrackHeight
638   Иначе
640     Записывает в NewTrackHeight значение FMath::CeilToFloat(CurrentTrackHeight * 0.9f + DesiredTrackHeight * 0.1f)
642   Вызывает SetHeight(NewTrackHeight)
644 Иначе
644   Если (CurrentTrackHeight > DesiredTrackHeight)
646     Объявляет — float NewTrackHeight;
647     Если (Viewport.IsDirty(ETimingTrackViewportDirtyFlags::VLayoutChanged))
649       Записывает в NewTrackHeight значение DesiredTrackHeight
651     Иначе
653       Записывает в NewTrackHeight значение FMath::FloorToFloat(CurrentTrackHeight * 0.9f + DesiredTrackHeight * 0.1f)
655     Вызывает SetHeight(NewTrackHeight)
```

<a id="sym-589202"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Update

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 659 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

AST · строки 659–685

```
661 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
662 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
664 Объявляет — const FVector2D MousePosition = Context.GetMousePosition();
665 Записывает в MouseSlateX значение MousePosition.X
666 Записывает в MouseSlateY значение MousePosition.Y - GetPosY()
667 Записывает в MouseDepthY значение GetDepthFromLaneY(Layout, MouseSlateY)
669 Объявляет — const TSharedPtr<const ITimingEvent> SelectedEventPtr = Context.GetSelectedEvent();
670 Если (SelectedEventPtr.IsValid() && SelectedEventPtr->Is<FRenderGraphTimingEvent>())
672   Объявляет — const FRenderGraphTimingEvent& SelectedEvent = SelectedEventPtr->As<FRenderGraphTimingEvent>();
674   Объявляет — const FVector2D ViewportPos(Viewport.GetWidth(), Viewport.GetHeight());
676   Вызывает InitTooltip(SelectedTooltipState, SelectedEvent)
677   Вызывает SelectedTooltipState.SetDesiredOpacity(0.75f)
678   Вызывает SelectedTooltipState.SetPosition(ViewportPos, 0.0f, Viewport.GetWidth(), 0.0f, Viewport.GetHeight())
679   Вызывает SelectedTooltipState.Update()
681 Иначе
683   Вызывает SelectedTooltipState.Reset()
```

<a id="sym-589203"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PostUpdate

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 687 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

AST · строки 687–703

```
689 Объявляет — constexpr float HeaderWidth = 100.0f;
690 Объявляет — constexpr float HeaderHeight = 14.0f;
692 Объявляет — const float MouseY = Context.GetMousePosition().Y;
693 Если (MouseY >= GetPosY() && MouseY < GetPosY() + GetHeight())
695   Объявляет — const float MouseX = Context.GetMousePosition().X;
696   Вызывает SetHeaderHoveredState(MouseX < HeaderWidth&& MouseY < GetPosY() + HeaderHeight)
697   Вызывает SetHoveredState(true)
699 Иначе
701   Вызывает SetHoveredState(false)
```

<a id="sym-589204"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 705 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

AST · строки 705–1000

```
707 Объявляет — FRenderGraphTrackDrawHelper DrawHelper(Context);
709 Объявляет — const bool bFilterActive = Context.GetEventFilter().IsValid() && Context.GetEventFilter()->FilterTrack(*this);
711 Если (bFilterActive)
713   Вызывает DrawHelper.DrawFadedEvents(*DrawState, *this, 0.1f)
715   Если (FilteredDrawStateInfo.Opacity == 1.0f)
717     Вызывает DrawHelper.DrawEvents(*FilteredDrawState, *this)
719   Иначе
721     Записывает в FilteredDrawStateInfo.Opacity значение FMath::Min(1.0f, FilteredDrawStateInfo.Opacity + 0.05f)
723     Вызывает DrawHelper.DrawFadedEvents(*FilteredDrawState, *this, FilteredDrawStateInfo.Opacity)
726 Иначе
728   Вызывает DrawHelper.DrawEvents(*DrawState, *this)
731 Вызывает DrawHelper.DrawTrackHeader(*this)
733 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
734 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
735 Объявляет — const FDrawContext& DrawContext = Context.GetDrawContext();
737 Объявляет — const FLinearColor EdgeColor = DrawHelper.GetEdgeColor();
738 Объявляет — const float ViewportWidth = Viewport.GetWidth();
740 Объявляет — const FPassPacket* SelectedPass = TryGetPassPacket(Context.GetSelectedEvent());
741 Объявляет — const FPassPacket* HoveredPass = TryGetPassPacket(Context.GetHoveredEvent());
742 Объявляет — const FPacketFilter* PacketFilter = GetPacketFilter(Context.GetEventFilter());
744 Перебор — for (const FVisibleGraph& VisibleGraph : VisibleGraphs)
746   Если (VisibleGraph.IsCulled())
748     Переходит к следующей итерации — continue;
751   Объявляет — const FGraphPacket& Graph = VisibleGraph.GetPacket();
752   Объявляет — const float GraphWidth = VisibleGraph.SlateW;
758   Объявляет — const float PassLineStrideMin = 5.0f;
759   Объявляет — const float PassLineStride = GraphWidth / float(Graph.PassCount);
761   Если (GraphWidth >= PassLineStrideMin)
763     Вызывает DrawHelper.DrawBox(*this, VisibleGraph.SlateX, 0.0f, 1.0f, VisibleGraph.DepthH, EdgeColor, EDrawLayer::Background)
764     Вызывает DrawHelper.DrawBox(*this, VisibleGraph.SlateX + VisibleGraph.SlateW, 0.0f, 1.0f, VisibleGraph.DepthH, EdgeColor, EDrawLayer::Background)
767   Объявляет — float RenderPassMergeMinX = 0.0f;
768   Объявляет — float ParallelExecuteMinX = 0.0f;
770   Объявляет — constexpr uint32 BarCount = 2;
771   Объявляет — constexpr float BarDepth = 0.3f;
772   Объявляет — constexpr float BarMargin = (1.0f / float(BarCount + 1)) - BarDepth;
774   Цикл — for (uint32 PassIndex = 0; PassIndex < Graph.PassCount; ++PassIndex)
776     Объявляет — const FPassPacket& Pass = Graph.Passes[PassIndex];
777     Объявляет — const FVisiblePass& VisiblePass = VisibleGraph.GetVisiblePass(Pass);
778     Объявляет — const FBoundingBox VisiblePassBox = VisiblePass.GetBoundingBox(Layout);
780     Если (Pass.bParallelExecuteBegin)
782       Записывает в ParallelExecuteMinX значение VisiblePassBox.Min.X
785     Если (Pass.bParallelExecuteEnd)
787       Объявляет — const float W = VisiblePassBox.Max.X - ParallelExecuteMinX;
788       Объявляет — const float H = BarDepth;
789       Объявляет — const float X = ParallelExecuteMinX;
790       Объявляет — const float Y = VisibleGraph.HeaderPassBarDepth + BarMargin;
792       Вызывает DrawHelper.DrawBox(*this, X, Y, W, H, FLinearColor(1.0f, 1.0f, 1.0f, 0.75f), EDrawLayer::Background)
795     Если (!Pass.bSkipRenderPassBegin && Pass.bSkipRenderPassEnd)
797       Записывает в RenderPassMergeMinX значение VisiblePassBox.Min.X
800     Если (Pass.bSkipRenderPassBegin && !Pass.bSkipRenderPassEnd)
802       Объявляет — const float W = VisiblePassBox.Max.X - RenderPassMergeMinX;
803       Объявляет — const float H = BarDepth;
804       Объявляет — const float X = RenderPassMergeMinX;
805       Объявляет — const float Y = VisibleGraph.HeaderPassBarDepth + BarMargin * 2.0f + BarDepth;
807       Вызывает DrawHelper.DrawBox(*this, X, Y, W, H, FLinearColor(0.8f, 0.2f, 0.2f, 0.75f), EDrawLayer::Background)
810     Если (Pass.bParallelExecuteAsyncAllowed)
812       Объявляет — const float W = VisiblePassBox.Max.X - VisiblePassBox.Min.X;
813       Объявляет — const float H = BarDepth;
814       Объявляет — const float X = VisiblePassBox.Min.X;
815       Объявляет — const float Y = VisibleGraph.HeaderPassBarDepth + BarMargin * 3.0f + BarDepth;
817       Вызывает DrawHelper.DrawBox(*this, X, Y, W, H, FLinearColor(0.2f, 0.2f, 0.8f, 0.75f), EDrawLayer::Background)
820     Объявляет — const float X = Viewport.TimeToSlateUnitsRounded(Pass.StartTime);
821     Объявляет — const float Y = VisiblePassBox.Max.Y;
822     Объявляет — const float H = VisibleGraph.DepthH - VisiblePassBox.Max.Y;
824     Объявляет — const bool bHoveredPass = HoveredPass == &Pass;
825     Объявляет — const bool bSelectedPass = SelectedPass == &Pass;
826     Объявляет — const bool bFilteredPass = TryFilterPacket(PacketFilter, Pass);
828     Если (bHoveredPass || bFilteredPass || bSelectedPass)
830       Объявляет — const float W = PassLineStride + 1;
831       Объявляет — const FLinearColor EdgeColorTranslucent = FLinearColor(EdgeColor.R, EdgeColor.G, EdgeColor.B, bFilteredPass ? 1.0f : 0.5f);
833       Вызывает DrawHelper.DrawBox(*this, X, Y, W, H, EdgeColorTranslucent, EDrawLayer::Background)
835     Иначе
835       Если (PassLineStride >= PassLineStrideMin && PassIndex != 0)
837         Объявляет — const float W = 1.0f;
839         Вызывает DrawHelper.DrawBox(*this, X, Y, W, H, EdgeColor, EDrawLayer::Background)
847   Перебор — for (uint32 VisibleIndex : VisibleGraph.AsyncComputePasses)
849     Объявляет — const FVisiblePass& AsyncComputeVisiblePass = VisibleGraph.Passes[VisibleIndex];
850     Объявляет — const FPassPacket& AsyncComputePass = AsyncComputeVisiblePass.GetPacket();
852     Объявляет — float TintAlpha = 0.25f;
854     Если (!bFilterActive || TryFilterPacket(PacketFilter, AsyncComputePass))
856       Записывает в TintAlpha значение 0.75f
859     Объявляет — const float StartT = 0.2f;
860     Объявляет — const float EndT = 1.0f - StartT;
861     Объявляет — const float SplineDir = 20.0f;
863     Объявляет — const FRDGPassHandle GraphicsForkHandle = AsyncComputePass.GraphicsForkPass;
865     Если (GraphicsForkHandle.IsValid() && AsyncComputePass.bAsyncComputeBegin)
867       Объявляет — const FPassPacket& GraphicsForkPass = *Graph.GetPass(AsyncComputePass.GraphicsForkPass);
868       Объявляет — const FVisiblePass& GraphicsForkVisiblePass = VisibleGraph.GetVisiblePass(GraphicsForkPass);
870       Объявляет — const float X = GraphicsForkVisiblePass.SlateX + GraphicsForkVisiblePass.SlateW * EndT;
871       Объявляет — const float Y = GraphicsForkVisiblePass.DepthY + GraphicsForkVisiblePass.DepthH;
872       Объявляет — const float LocalEndX = AsyncComputeVisiblePass.SlateX + (AsyncComputeVisiblePass.SlateW * StartT) - X;
873       Объявляет — const float LocalEndY = AsyncComputeVisiblePass.DepthY - Y;
875       Объявляет — FSplinePrimitive Spline;
876       Записывает в Spline.Start.X значение X
877       Записывает в Spline.Start.Y значение Y
878       Записывает в Spline.StartDir значение FVector2D(0, SplineDir)
879       Записывает в Spline.End значение FVector2D(LocalEndX, LocalEndY)
880       Записывает в Spline.EndDir значение FVector2D(0, SplineDir)
881       Записывает в Spline.Thickness значение 2.0f
882       Записывает в Spline.Tint значение FLinearColor(0.4f, 1.0f, 0.4f, TintAlpha)
883       Вызывает DrawHelper.DrawSpline(*this, Spline, EDrawLayer::EventFill)
886     Объявляет — const FRDGPassHandle GraphicsJoinHandle = AsyncComputePass.GraphicsJoinPass;
888     Если (GraphicsJoinHandle.IsValid() && AsyncComputePass.bAsyncComputeEnd)
890       Объявляет — const FPassPacket& GraphicsJoinPass = *Graph.GetPass(AsyncComputePass.GraphicsJoinPass);
891       Объявляет — const FVisiblePass& GraphicsJoinVisiblePass = VisibleGraph.GetVisiblePass(GraphicsJoinPass);
893       Объявляет — const float X = AsyncComputeVisiblePass.SlateX + AsyncComputeVisiblePass.SlateW * EndT;
894       Объявляет — const float Y = AsyncComputeVisiblePass.DepthY;
895       Объявляет — const float LocalEndX = GraphicsJoinVisiblePass.SlateX + (GraphicsJoinVisiblePass.SlateW * StartT) - X;
896       Объявляет — const float LocalEndY = GraphicsJoinVisiblePass.DepthY + GraphicsJoinVisiblePass.DepthH - Y;
898       Объявляет — FSplinePrimitive Spline;
899       Записывает в Spline.Start.X значение X
900       Записывает в Spline.Start.Y значение Y
901       Записывает в Spline.StartDir значение FVector2D(0, -SplineDir)
902       Записывает в Spline.End значение FVector2D(LocalEndX, LocalEndY)
903       Записывает в Spline.EndDir значение FVector2D(0, -SplineDir)
904       Записывает в Spline.Thickness значение 2.0f
905       Записывает в Spline.Tint значение FLinearColor(1.0f, 0.4f, 0.4f, TintAlpha)
906       Вызывает DrawHelper.DrawSpline(*this, Spline, EDrawLayer::EventFill)
914   Если (Visualizer == EVisualizer::TransientMemory)
916     Объявляет — const FLinearColor MBLineColor(0.8f, 0.1f, 0.1f, 0.2f);
917     Объявляет — const FLinearColor MBTextColor(0.8f, 0.1f, 0.1f, 0.8f);
919     Объявляет — const float StartDepth = VisibleGraph.HeaderEndDepth;
921     Объявляет — const bool bDrawText = GraphWidth > 100.0f;
923     Объявляет — const uint64 MiB = 1024 * 1024;
925     Объявляет — const auto DrawMibText = [&](float Depth, uint64 Offset, uint32 MemoryRangeIndex, uint32 MemoryRangeSizeInMB, FRHITransientAllocationStats::EMemoryRangeFlags MemoryRangeFlags) { FString Text; FLinearColor TextColor = MBTextColor; if (Offset != 0) { Text = FString::Printf(TEXT("%0.2fMiB"), (float)Offset / MiB); } else { Text = FString::Printf(TEXT("Memory Range [%d] %uMiB"), MemoryRangeIndex, MemoryRangeSizeInMB); if (EnumHasAnyFlags(MemoryRangeFlags, FRHITransientAllocationStats::EMemoryRangeFlags::FastVRAM)) { Text += TEXT("(FastVRAM)"); } TextColor.A = 1.0f; } const FSlateFontInfo& Font = DrawHelper.GetEventFont(); const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService(); const FVector2D TextExtent = FontMeasureService->Measure(Text, Font); const float X = FMath::Max(VisibleGraph.SlateX - 2.0f - TextExtent.X, 2.0f); const float Y = GetPosY() + GetLaneY(Layout, Depth) - TextExtent.Y * 0.5f; DrawContext.DrawText(DrawHelper.GetFirstLayerId() + int32(EDrawLayer::Background), X, Y, Text, Font, TextColor); return X + TextExtent.X + 2.0f; };
957     Объявляет — const float SinglePixelDepth = 1.0f / Layout.EventH;
959     Цикл — for (int32 MemoryRangeIndex = 0; MemoryRangeIndex < Graph.TransientMemoryRangeByteOffsets.Num(); ++MemoryRangeIndex)
961       Объявляет — const float MemoryRangeStartDepth = StartDepth + VisibleGraph.TransientMemoryRangeDepthOffsets[MemoryRangeIndex];
963       Объявляет — const auto& TransientMemoryRange = Graph.TransientAllocationStats.MemoryRanges[MemoryRangeIndex];
965       Объявляет — uint64 Offset = 0;
966       Объявляет — uint32 OffsetIndex = 0;
968       Объявляет — const uint32 TicksPerText = 4;
970       Цикл с условием — while (Offset < TransientMemoryRange.CommitSize)
972         Объявляет — const float Depth = MemoryRangeStartDepth + TransientByteOffsetToDepth(Offset);
974         Объявляет — FLinearColor LineColor = MBLineColor;
976         Объявляет — float LineStartX = VisibleGraph.SlateX;
977         Объявляет — float LineWidth = VisibleGraph.SlateW;
979         Объявляет — const bool bMajorTick = (OffsetIndex % TicksPerText) == 0;
981         Если (bMajorTick)
983           Записывает в LineColor.A значение 0.5f
986         Если (bDrawText && bMajorTick)
988           Записывает в LineStartX значение DrawMibText(Depth, Offset, MemoryRangeIndex, TransientMemoryRange.Capacity / MiB, TransientMemoryRange.Flags)
989           Обновляет LineWidth операцией -= с LineStartX - VisibleGraph.SlateX
992         Вызывает DrawHelper.DrawBox(*this, LineStartX, Depth, LineWidth, SinglePixelDepth, LineColor, EDrawLayer::Background)
994         Обновляет Offset операцией += с TransientBytesPerDepthSlot * (Layout.bIsCompactMode ? 3 : 1)
995         Операция — OffsetIndex++
```

<a id="sym-589205"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Draw::__anon90c57c4c0302

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 926 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::Draw::__anon90c57c4c0302(float Depth, uint64 Offset, uint32 MemoryRangeIndex, uint32 MemoryRangeSizeInMB, FRHITransientAllocationStats::EMemoryRangeFlags MemoryRangeFlags)
```

Лямбда AST · строки 926–955

```
925 Захват лямбды — [&]
927 Объявляет — FString Text;
928 Объявляет — FLinearColor TextColor = MBTextColor;
930 Если (Offset != 0)
932   Записывает в Text значение FString::Printf(TEXT("%0.2fMiB"), (float)Offset / MiB)
934 Иначе
936   Записывает в Text значение FString::Printf(TEXT("Memory Range [%d] %uMiB"), MemoryRangeIndex, MemoryRangeSizeInMB)
938   Если (EnumHasAnyFlags(MemoryRangeFlags, FRHITransientAllocationStats::EMemoryRangeFlags::FastVRAM))
940     Обновляет Text операцией += с TEXT("(FastVRAM)")
943   Записывает в TextColor.A значение 1.0f
946 Объявляет — const FSlateFontInfo& Font = DrawHelper.GetEventFont();
947 Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
948 Объявляет — const FVector2D TextExtent = FontMeasureService->Measure(Text, Font);
950 Объявляет — const float X = FMath::Max(VisibleGraph.SlateX - 2.0f - TextExtent.X, 2.0f);
951 Объявляет — const float Y = GetPosY() + GetLaneY(Layout, Depth) - TextExtent.Y * 0.5f;
953 Вызывает DrawContext.DrawText(DrawHelper.GetFirstLayerId() + int32(EDrawLayer::Background), X, Y, Text, Font, TextColor)
954 Возвращает X + TextExtent.X + 2.0f
```

<a id="sym-589206"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PostDraw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1002 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

AST · строки 1002–1005

```
1004 Вызывает SelectedTooltipState.Draw(Context.GetDrawContext())
```

<a id="sym-589207"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1007 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState(FRenderGraphTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 1007–1447

```
1009 Объявляет — const float kMinGraphPixels = 5.0f;
1010 Объявляет — const float kMinPassMarginPixels = 5.0f;
1012 Объявляет — const FRenderGraphProvider* RenderGraphProvider = SharedData.GetAnalysisSession().ReadProvider<FRenderGraphProvider>(FRenderGraphProvider::ProviderName);
1014 Если (!RenderGraphProvider)
1016   Завершает вызов без значения
1019 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
1020 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
1022 Объявляет — const auto DrawPasses = [&](double GraphStartTime, double GraphEndTime, FVisibleGraph& VisibleGraph, double& SinglePixelTimeMargin, uint32& DepthOffset) { SinglePixelTimeMargin = Viewport.GetDurationForViewportDX(1.0); const FGraphPacket& GraphPacket = VisibleGraph.GetPacket(); if (Viewport.GetViewportDXForDuration(GraphPacket.NormalizedPassDuration) <= kMinPassMarginPixels) { SinglePixelTimeMargin = 0.0; } DepthOffset = 1; for (uint32 ScopeIndex = 0, ScopeCount = GraphPacket.Scopes.Num(); ScopeIndex < ScopeCount; ++ScopeIndex) { const FScopePacket& Scope = GraphPacket.Scopes[ScopeIndex]; const double StartTime = Scope.StartTime + SinglePixelTimeMargin; const double EndTime = Scope.EndTime; const FVisibleScope VisibleScope(Viewport, Scope, FTimingEvent::ComputeEventColor(*Scope.Name), StartTime, EndTime, DepthOffset + Scope.Depth); VisibleScope.Draw(Builder); VisibleGraph.AddScope(VisibleScope); } if (GraphPacket.ScopeDepth) { DepthOffset += GraphPacket.ScopeDepth + 1; } VisibleGraph.HeaderPassBarDepth = DepthOffset++; bool bAnyAsyncCompute = false; for (uint32 PassIndex = 0, PassCount = GraphPacket.Passes.Num(); PassIndex < PassCount; ++PassIndex) { const FPassPacket& Pass = GraphPacket.Passes[PassIndex]; const double StartTime = Pass.StartTime + SinglePixelTimeMargin; const double EndTime = Pass.EndTime; const bool bAsyncCompute = EnumHasAnyFlags(Pass.Flags, ERDGPassFlags::AsyncCompute); const uint32 Depth = DepthOffset + (bAsyncCompute ? 2 : 0); const uint32 Color = GetPassColor(Pass); const FVisiblePass VisiblePass(Viewport, Pass, Color, StartTime, EndTime, Depth); VisiblePass.Draw(Builder); VisibleGraph.AddPass(VisiblePass); bAnyAsyncCompute |= bAsyncCompute; } // Empty space between passes / resources. DepthOffset += bAnyAsyncCompute ? 3 : 1; VisibleGraph.HeaderEndDepth = DepthOffset; VisibleGraph.DepthH = DepthOffset; };
1078 Если (Visualizer == EVisualizer::TransientMemory)
1080   Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
1082   Объявляет — const FRenderGraphProvider::TGraphTimeline& GraphTimeline = RenderGraphProvider->GetGraphTimeline();
1083   Вызывает GraphTimeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [&](double GraphStartTime, double GraphEndTime, uint32, const TSharedPtr<FGraphPacket>& Graph) { FVisibleGraph& VisibleGraph = AddVisibleGraph(Viewport, *Graph, kBuilderColor); VisibleGraph.Draw(Builder); if (Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime) <= kMinGraphPixels) { return TraceServices::EEventEnumerate::Continue; } uint32 DepthOffset; double SinglePixelTimeMargin; DrawPasses(GraphStartTime, GraphEndTime, VisibleGraph, SinglePixelTimeMargin, DepthOffset); const float YOffset = Layout.GetLaneY(DepthOffset); const auto IsPacketCulled = [&](const FResourcePacket& Packet) { if (!Packet.bTransient) { return true; } if (!Packet.bTransientUntracked && !ShowTracked()) { return true; } if (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f)) { return true; } if (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText)) { return true; } return false; }; uint64 MaxSizeInBytes = 0; for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex) { FTexturePacket& Texture = Graph->Textures[TextureIndex]; if (!IsPacketCulled(Texture)) { MaxSizeInBytes = FMath::Max(MaxSizeInBytes, Texture.SizeInBytes); } } for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex) { FBufferPacket& Buffer = Graph->Buffers[BufferIndex]; if (!IsPacketCulled(Buffer)) { MaxSizeInBytes = FMath::Max(MaxSizeInBytes, Buffer.SizeInBytes); } } for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex) { FTexturePacket& Texture = Graph->Textures[TextureIndex]; if (IsPacketCulled(Texture)) { continue; } for (int32 AllocationIndex = 0; AllocationIndex < Texture.TransientAllocations.Num(); ++AllocationIndex) { const FRHITransientAllocationStats::FAllocation& Allocation = Texture.TransientAllocations[AllocationIndex]; const float MemoryRangeOffsetDepthBase = VisibleGraph.TransientMemoryRangeDepthOffsets[Allocation.MemoryRangeIndex]; const float DepthY = TransientByteOffsetToDepth(Allocation.OffsetMin) + MemoryRangeOffsetDepthBase + DepthOffset; const float DepthH = TransientByteOffsetToDepth(Allocation.OffsetMax - Allocation.OffsetMin); const double StartTime = Texture.StartTime + SinglePixelTimeMargin; const double EndTime = Texture.EndTime; const uint32 Color = GetTextureColor(Texture, MaxSizeInBytes); const FVisibleTexture VisibleTexture(Viewport, Texture, Color, StartTime, EndTime, DepthY, DepthH, AllocationIndex); VisibleTexture.Draw(Builder); VisibleGraph.AddTexture(VisibleTexture); } } for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex) { FBufferPacket& Buffer = Graph->Buffers[BufferIndex]; if (IsPacketCulled(Buffer)) { continue; } for (int32 AllocationIndex = 0; AllocationIndex < Buffer.TransientAllocations.Num(); ++AllocationIndex) { const FRHITransientAllocationStats::FAllocation& Allocation = Buffer.TransientAllocations[AllocationIndex]; const float MemoryRangeOffsetDepthBase = VisibleGraph.TransientMemoryRangeDepthOffsets[Allocation.MemoryRangeIndex]; const float DepthY = TransientByteOffsetToDepth(Allocation.OffsetMin) + MemoryRangeOffsetDepthBase + DepthOffset; const float DepthH = TransientByteOffsetToDepth(Allocation.OffsetMax - Allocation.OffsetMin); const double StartTime = Buffer.StartTime + SinglePixelTimeMargin; const double EndTime = Buffer.EndTime; const uint32 Color = GetBufferColor(Buffer, MaxSizeInBytes); const FVisibleBuffer VisibleBuffer(Viewport, Buffer, Color, StartTime, EndTime, DepthY, DepthH, AllocationIndex); VisibleBuffer.Draw(Builder); VisibleGraph.AddBuffer(VisibleBuffer); } } return TraceServices::EEventEnumerate::Continue; })
1204 Иначе
1204   Если (Visualizer == EVisualizer::Resources)
1206     Операция — struct FResourceEntry { double StartTime{}; double EndTime{}; uint64 SizeInBytes{}; uint32 Index{}; uint32 Order{}; ERDGViewableResourceType Type = ERDGViewableResourceType::Texture; bool bHasPreviousOwner{}; }
1217     Объявляет — TArray<FResourceEntry> Resources;
1218     Объявляет — TArray<uint16> TextureIndexToDepth;
1219     Объявляет — TArray<uint16> BufferIndexToDepth;
1221     Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(SharedData.GetAnalysisSession());
1223     Объявляет — const FRenderGraphProvider::TGraphTimeline& GraphTimeline = RenderGraphProvider->GetGraphTimeline();
1224     Вызывает GraphTimeline.EnumerateEvents(Viewport.GetStartTime(), Viewport.GetEndTime(), [&](double GraphStartTime, double GraphEndTime, uint32, const TSharedPtr<FGraphPacket>& Graph) { FVisibleGraph& VisibleGraph = AddVisibleGraph(Viewport, *Graph, kBuilderColor); VisibleGraph.Draw(Builder); if (Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime) <= kMinGraphPixels) { return TraceServices::EEventEnumerate::Continue; } uint32 DepthOffset; double SinglePixelTimeMargin; DrawPasses(GraphStartTime, GraphEndTime, VisibleGraph, SinglePixelTimeMargin, DepthOffset); Resources.Reset(); Resources.Reserve(Graph->Textures.Num() + Graph->Buffers.Num()); TextureIndexToDepth.SetNum(Graph->Textures.Num()); BufferIndexToDepth.SetNum(Graph->Buffers.Num()); TBitArray<TInlineAllocator<8>> CulledTextures(true, Graph->Textures.Num()); const auto IsPacketCulled = [&](const FResourcePacket& Packet) { if (Packet.bCulled || Packet.bTrackingSkipped || Packet.bTransientUntracked) { return true; } if (Packet.bTransient && !ShowTransient()) { return true; } if (Packet.bExternal && !ShowExternal()) { return true; } if (Packet.bExtracted && !ShowExtracted()) { return true; } if (!Packet.bExternal && !Packet.bExtracted && !ShowInternal()) { return true; } if (!Packet.bTransient && !ShowPooled()) { return true; } if (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f)) { return true; } if (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText)) { return true; } return false; }; if (ShowTextures()) { for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex) { FTexturePacket& Texture = Graph->Textures[TextureIndex]; const bool bCulled = IsPacketCulled(Texture); CulledTextures[TextureIndex] = bCulled; if (bCulled) { continue; } FResourceEntry& Entry = Resources.AddDefaulted_GetRef(); Entry.StartTime = Texture.StartTime; Entry.EndTime = Texture.EndTime; Entry.SizeInBytes = Texture.SizeInBytes; Entry.Index = TextureIndex; Entry.Order = Texture.Order; Entry.Type = ERDGViewableResourceType::Texture; Entry.bHasPreviousOwner = Texture.PrevousOwnerHandle.IsValid(); } } TBitArray<TInlineAllocator<8>> CulledBuffers(true, Graph->Buffers.Num()); if (ShowBuffers()) { for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex) { FBufferPacket& Buffer = Graph->Buffers[BufferIndex]; const bool bCulled = IsPacketCulled(Buffer); CulledBuffers[BufferIndex] = bCulled; if (bCulled) { continue; } FResourceEntry& Entry = Resources.AddDefaulted_GetRef(); Entry.StartTime = Buffer.StartTime; Entry.EndTime = Buffer.EndTime; Entry.SizeInBytes = Buffer.SizeInBytes; Entry.Index = BufferIndex; Entry.Order = Buffer.Order; Entry.Type = ERDGViewableResourceType::Buffer; Entry.bHasPreviousOwner = Buffer.PrevousOwnerHandle.IsValid(); } } switch (ResourceSort) { case EResourceSort::LargestSize: Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.SizeInBytes > RHS.SizeInBytes; }); break; case EResourceSort::SmallestSize: Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.SizeInBytes < RHS.SizeInBytes; }); break; case EResourceSort::StartOfLifetime: Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.StartTime < RHS.StartTime; }); break; case EResourceSort::EndOfLifetime: Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.EndTime > RHS.EndTime; }); break; default: Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.Order < RHS.Order; }); break; } uint64 MaxSizeInBytes = 0; for (FResourceEntry& Entry : Resources) { if (!Entry.bHasPreviousOwner) { auto& Array = Entry.Type == ERDGViewableResourceType::Texture ? TextureIndexToDepth : BufferIndexToDepth; Array[Entry.Index] = DepthOffset++; } MaxSizeInBytes = FMath::Max(MaxSizeInBytes, Entry.SizeInBytes); } if (ShowTextures()) { for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex) { if (CulledTextures[TextureIndex]) { continue; } FTexturePacket& Texture = Graph->Textures[TextureIndex]; if (Texture.PrevousOwnerHandle.IsValid()) { TextureIndexToDepth[TextureIndex] = TextureIndexToDepth[Texture.PrevousOwnerHandle.GetIndex()]; } const uint32 Depth = TextureIndexToDepth[TextureIndex]; const double StartTime = Texture.StartTime + SinglePixelTimeMargin; const double EndTime = Texture.EndTime; const uint32 Color = GetTextureColor(Texture, MaxSizeInBytes); const FVisibleTexture VisibleTexture(Viewport, Texture, Color, StartTime, EndTime, Depth); VisibleTexture.Draw(Builder); VisibleGraph.AddTexture(VisibleTexture); } } if (ShowBuffers()) { for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex) { if (CulledBuffers[BufferIndex]) { continue; } FBufferPacket& Buffer = Graph->Buffers[BufferIndex]; if (Buffer.PrevousOwnerHandle.IsValid()) { BufferIndexToDepth[BufferIndex] = BufferIndexToDepth[Buffer.PrevousOwnerHandle.GetIndex()]; } const uint32 Depth = BufferIndexToDepth[BufferIndex]; const double StartTime = Buffer.StartTime + SinglePixelTimeMargin; const double EndTime = Buffer.EndTime; const uint32 Color = GetBufferColor(Buffer, MaxSizeInBytes); const FVisibleBuffer VisibleBuffer(Viewport, Buffer, Color, StartTime, EndTime, Depth); VisibleBuffer.Draw(Builder); VisibleGraph.AddBuffer(VisibleBuffer); } } return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-589208"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0402

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1023 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0402(double GraphStartTime, double GraphEndTime, FVisibleGraph& VisibleGraph, double& SinglePixelTimeMargin, uint32& DepthOffset)
```

Лямбда AST · строки 1023–1076

```
1022 Захват лямбды — [&]
1024 Записывает в SinglePixelTimeMargin значение Viewport.GetDurationForViewportDX(1.0)
1026 Объявляет — const FGraphPacket& GraphPacket = VisibleGraph.GetPacket();
1028 Если (Viewport.GetViewportDXForDuration(GraphPacket.NormalizedPassDuration) <= kMinPassMarginPixels)
1030   Записывает в SinglePixelTimeMargin значение 0.0
1033 Записывает в DepthOffset значение 1
1035 Цикл — for (uint32 ScopeIndex = 0, ScopeCount = GraphPacket.Scopes.Num(); ScopeIndex < ScopeCount; ++ScopeIndex)
1037   Объявляет — const FScopePacket& Scope = GraphPacket.Scopes[ScopeIndex];
1038   Объявляет — const double StartTime = Scope.StartTime + SinglePixelTimeMargin;
1039   Объявляет — const double EndTime = Scope.EndTime;
1041   Объявляет — const FVisibleScope VisibleScope(Viewport, Scope, FTimingEvent::ComputeEventColor(*Scope.Name), StartTime, EndTime, DepthOffset + Scope.Depth);
1042   Вызывает VisibleScope.Draw(Builder)
1043   Вызывает VisibleGraph.AddScope(VisibleScope)
1046 Если (GraphPacket.ScopeDepth)
1048   Обновляет DepthOffset операцией += с GraphPacket.ScopeDepth + 1
1051 Записывает в VisibleGraph.HeaderPassBarDepth значение DepthOffset++
1053 Объявляет — bool bAnyAsyncCompute = false;
1055 Цикл — for (uint32 PassIndex = 0, PassCount = GraphPacket.Passes.Num(); PassIndex < PassCount; ++PassIndex)
1057   Объявляет — const FPassPacket& Pass = GraphPacket.Passes[PassIndex];
1058   Объявляет — const double StartTime = Pass.StartTime + SinglePixelTimeMargin;
1059   Объявляет — const double EndTime = Pass.EndTime;
1060   Объявляет — const bool bAsyncCompute = EnumHasAnyFlags(Pass.Flags, ERDGPassFlags::AsyncCompute);
1061   Объявляет — const uint32 Depth = DepthOffset + (bAsyncCompute ? 2 : 0);
1062   Объявляет — const uint32 Color = GetPassColor(Pass);
1064   Объявляет — const FVisiblePass VisiblePass(Viewport, Pass, Color, StartTime, EndTime, Depth);
1065   Вызывает VisiblePass.Draw(Builder)
1066   Вызывает VisibleGraph.AddPass(VisiblePass)
1068   Обновляет bAnyAsyncCompute операцией |= с bAsyncCompute
1072 Обновляет DepthOffset операцией += с bAnyAsyncCompute ? 3 : 1
1074 Записывает в VisibleGraph.HeaderEndDepth значение DepthOffset
1075 Записывает в VisibleGraph.DepthH значение DepthOffset
```

<a id="sym-589209"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0502

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1085 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0502(double GraphStartTime, double GraphEndTime, uint32, const TSharedPtr<FGraphPacket>& Graph)
```

Лямбда AST · строки 1085–1202

```
1084 Захват лямбды — [&]
1086 Объявляет — FVisibleGraph& VisibleGraph = AddVisibleGraph(Viewport, *Graph, kBuilderColor);
1087 Вызывает VisibleGraph.Draw(Builder)
1089 Если (Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime) <= kMinGraphPixels)
1091   Возвращает TraceServices::EEventEnumerate::Continue
1094 Объявляет — uint32 DepthOffset;
1095 Объявляет — double SinglePixelTimeMargin;
1096 Вызывает DrawPasses(GraphStartTime, GraphEndTime, VisibleGraph, SinglePixelTimeMargin, DepthOffset)
1098 Объявляет — const float YOffset = Layout.GetLaneY(DepthOffset);
1100 Объявляет — const auto IsPacketCulled = [&](const FResourcePacket& Packet) { if (!Packet.bTransient) { return true; } if (!Packet.bTransientUntracked && !ShowTracked()) { return true; } if (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f)) { return true; } if (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText)) { return true; } return false; };
1125 Объявляет — uint64 MaxSizeInBytes = 0;
1127 Цикл — for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex)
1129   Объявляет — FTexturePacket& Texture = Graph->Textures[TextureIndex];
1131   Если (!IsPacketCulled(Texture))
1133     Записывает в MaxSizeInBytes значение FMath::Max(MaxSizeInBytes, Texture.SizeInBytes)
1137 Цикл — for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex)
1139   Объявляет — FBufferPacket& Buffer = Graph->Buffers[BufferIndex];
1141   Если (!IsPacketCulled(Buffer))
1143     Записывает в MaxSizeInBytes значение FMath::Max(MaxSizeInBytes, Buffer.SizeInBytes)
1147 Цикл — for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex)
1149   Объявляет — FTexturePacket& Texture = Graph->Textures[TextureIndex];
1151   Если (IsPacketCulled(Texture))
1153     Переходит к следующей итерации — continue;
1156   Цикл — for (int32 AllocationIndex = 0; AllocationIndex < Texture.TransientAllocations.Num(); ++AllocationIndex)
1158     Объявляет — const FRHITransientAllocationStats::FAllocation& Allocation = Texture.TransientAllocations[AllocationIndex];
1160     Объявляет — const float MemoryRangeOffsetDepthBase = VisibleGraph.TransientMemoryRangeDepthOffsets[Allocation.MemoryRangeIndex];
1162     Объявляет — const float DepthY = TransientByteOffsetToDepth(Allocation.OffsetMin) + MemoryRangeOffsetDepthBase + DepthOffset;
1163     Объявляет — const float DepthH = TransientByteOffsetToDepth(Allocation.OffsetMax - Allocation.OffsetMin);
1164     Объявляет — const double StartTime = Texture.StartTime + SinglePixelTimeMargin;
1165     Объявляет — const double EndTime = Texture.EndTime;
1166     Объявляет — const uint32 Color = GetTextureColor(Texture, MaxSizeInBytes);
1168     Объявляет — const FVisibleTexture VisibleTexture(Viewport, Texture, Color, StartTime, EndTime, DepthY, DepthH, AllocationIndex);
1169     Вызывает VisibleTexture.Draw(Builder)
1170     Вызывает VisibleGraph.AddTexture(VisibleTexture)
1174 Цикл — for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex)
1176   Объявляет — FBufferPacket& Buffer = Graph->Buffers[BufferIndex];
1178   Если (IsPacketCulled(Buffer))
1180     Переходит к следующей итерации — continue;
1183   Цикл — for (int32 AllocationIndex = 0; AllocationIndex < Buffer.TransientAllocations.Num(); ++AllocationIndex)
1185     Объявляет — const FRHITransientAllocationStats::FAllocation& Allocation = Buffer.TransientAllocations[AllocationIndex];
1187     Объявляет — const float MemoryRangeOffsetDepthBase = VisibleGraph.TransientMemoryRangeDepthOffsets[Allocation.MemoryRangeIndex];
1189     Объявляет — const float DepthY = TransientByteOffsetToDepth(Allocation.OffsetMin) + MemoryRangeOffsetDepthBase + DepthOffset;
1190     Объявляет — const float DepthH = TransientByteOffsetToDepth(Allocation.OffsetMax - Allocation.OffsetMin);
1191     Объявляет — const double StartTime = Buffer.StartTime + SinglePixelTimeMargin;
1192     Объявляет — const double EndTime = Buffer.EndTime;
1193     Объявляет — const uint32 Color = GetBufferColor(Buffer, MaxSizeInBytes);
1195     Объявляет — const FVisibleBuffer VisibleBuffer(Viewport, Buffer, Color, StartTime, EndTime, DepthY, DepthH, AllocationIndex);
1196     Вызывает VisibleBuffer.Draw(Builder)
1197     Вызывает VisibleGraph.AddBuffer(VisibleBuffer)
1201 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-589210"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0502::__anon90c57c4c0602

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1101 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0502::__anon90c57c4c0602(const FResourcePacket& Packet)
```

Лямбда AST · строки 1101–1123

```
1100 Захват лямбды — [&]
1102 Если (!Packet.bTransient)
1104   Возвращает true
1107 Если (!Packet.bTransientUntracked && !ShowTracked())
1109   Возвращает true
1112 Если (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f))
1114   Возвращает true
1117 Если (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText))
1119   Возвращает true
1122 Возвращает false
```

<a id="sym-589211"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1226 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702(double GraphStartTime, double GraphEndTime, uint32, const TSharedPtr<FGraphPacket>& Graph)
```

Лямбда AST · строки 1226–1445

```
1225 Захват лямбды — [&]
1227 Объявляет — FVisibleGraph& VisibleGraph = AddVisibleGraph(Viewport, *Graph, kBuilderColor);
1228 Вызывает VisibleGraph.Draw(Builder)
1230 Если (Viewport.GetViewportDXForDuration(GraphEndTime - GraphStartTime) <= kMinGraphPixels)
1232   Возвращает TraceServices::EEventEnumerate::Continue
1235 Объявляет — uint32 DepthOffset;
1236 Объявляет — double SinglePixelTimeMargin;
1237 Вызывает DrawPasses(GraphStartTime, GraphEndTime, VisibleGraph, SinglePixelTimeMargin, DepthOffset)
1239 Вызывает Resources.Reset()
1240 Вызывает Resources.Reserve(Graph->Textures.Num() + Graph->Buffers.Num())
1241 Вызывает TextureIndexToDepth.SetNum(Graph->Textures.Num())
1242 Вызывает BufferIndexToDepth.SetNum(Graph->Buffers.Num())
1244 Объявляет — TBitArray<TInlineAllocator<8>> CulledTextures(true, Graph->Textures.Num());
1246 Объявляет — const auto IsPacketCulled = [&](const FResourcePacket& Packet) { if (Packet.bCulled || Packet.bTrackingSkipped || Packet.bTransientUntracked) { return true; } if (Packet.bTransient && !ShowTransient()) { return true; } if (Packet.bExternal && !ShowExternal()) { return true; } if (Packet.bExtracted && !ShowExtracted()) { return true; } if (!Packet.bExternal && !Packet.bExtracted && !ShowInternal()) { return true; } if (!Packet.bTransient && !ShowPooled()) { return true; } if (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f)) { return true; } if (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText)) { return true; } return false; };
1291 Если (ShowTextures())
1293   Цикл — for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex)
1295     Объявляет — FTexturePacket& Texture = Graph->Textures[TextureIndex];
1297     Объявляет — const bool bCulled = IsPacketCulled(Texture);
1298     Записывает в CulledTextures[TextureIndex] значение bCulled
1300     Если (bCulled)
1302       Переходит к следующей итерации — continue;
1305     Объявляет — FResourceEntry& Entry = Resources.AddDefaulted_GetRef();
1306     Записывает в Entry.StartTime значение Texture.StartTime
1307     Записывает в Entry.EndTime значение Texture.EndTime
1308     Записывает в Entry.SizeInBytes значение Texture.SizeInBytes
1309     Записывает в Entry.Index значение TextureIndex
1310     Записывает в Entry.Order значение Texture.Order
1311     Записывает в Entry.Type значение ERDGViewableResourceType::Texture
1312     Записывает в Entry.bHasPreviousOwner значение Texture.PrevousOwnerHandle.IsValid()
1316 Объявляет — TBitArray<TInlineAllocator<8>> CulledBuffers(true, Graph->Buffers.Num());
1318 Если (ShowBuffers())
1320   Цикл — for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex)
1322     Объявляет — FBufferPacket& Buffer = Graph->Buffers[BufferIndex];
1324     Объявляет — const bool bCulled = IsPacketCulled(Buffer);
1325     Записывает в CulledBuffers[BufferIndex] значение bCulled
1327     Если (bCulled)
1329       Переходит к следующей итерации — continue;
1332     Объявляет — FResourceEntry& Entry = Resources.AddDefaulted_GetRef();
1333     Записывает в Entry.StartTime значение Buffer.StartTime
1334     Записывает в Entry.EndTime значение Buffer.EndTime
1335     Записывает в Entry.SizeInBytes значение Buffer.SizeInBytes
1336     Записывает в Entry.Index значение BufferIndex
1337     Записывает в Entry.Order значение Buffer.Order
1338     Записывает в Entry.Type значение ERDGViewableResourceType::Buffer
1339     Записывает в Entry.bHasPreviousOwner значение Buffer.PrevousOwnerHandle.IsValid()
1343 Выбор ветви — switch (ResourceSort)
1345   Ветка EResourceSort::LargestSize
1346     Вызывает Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.SizeInBytes > RHS.SizeInBytes; })
1350     Выходит из ближайшего цикла или switch — break;
1351   Ветка EResourceSort::SmallestSize
1352     Вызывает Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.SizeInBytes < RHS.SizeInBytes; })
1356     Выходит из ближайшего цикла или switch — break;
1357   Ветка EResourceSort::StartOfLifetime
1358     Вызывает Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.StartTime < RHS.StartTime; })
1362     Выходит из ближайшего цикла или switch — break;
1363   Ветка EResourceSort::EndOfLifetime
1364     Вызывает Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.EndTime > RHS.EndTime; })
1368     Выходит из ближайшего цикла или switch — break;
1369   Ветка default
1370     Вызывает Resources.StableSort([](const FResourceEntry& LHS, const FResourceEntry& RHS) { return LHS.Order < RHS.Order; })
1374     Выходит из ближайшего цикла или switch — break;
1377 Объявляет — uint64 MaxSizeInBytes = 0;
1379 Перебор — for (FResourceEntry& Entry : Resources)
1381   Если (!Entry.bHasPreviousOwner)
1383     Объявляет — auto& Array = Entry.Type == ERDGViewableResourceType::Texture ? TextureIndexToDepth : BufferIndexToDepth;
1384     Записывает в Array[Entry.Index] значение DepthOffset++
1387   Записывает в MaxSizeInBytes значение FMath::Max(MaxSizeInBytes, Entry.SizeInBytes)
1390 Если (ShowTextures())
1392   Цикл — for (uint32 TextureIndex = 0, TextureCount = Graph->Textures.Num(); TextureIndex < TextureCount; ++TextureIndex)
1394     Если (CulledTextures[TextureIndex])
1396       Переходит к следующей итерации — continue;
1399     Объявляет — FTexturePacket& Texture = Graph->Textures[TextureIndex];
1401     Если (Texture.PrevousOwnerHandle.IsValid())
1403       Записывает в TextureIndexToDepth[TextureIndex] значение TextureIndexToDepth[Texture.PrevousOwnerHandle.GetIndex()]
1406     Объявляет — const uint32 Depth = TextureIndexToDepth[TextureIndex];
1407     Объявляет — const double StartTime = Texture.StartTime + SinglePixelTimeMargin;
1408     Объявляет — const double EndTime = Texture.EndTime;
1409     Объявляет — const uint32 Color = GetTextureColor(Texture, MaxSizeInBytes);
1411     Объявляет — const FVisibleTexture VisibleTexture(Viewport, Texture, Color, StartTime, EndTime, Depth);
1412     Вызывает VisibleTexture.Draw(Builder)
1413     Вызывает VisibleGraph.AddTexture(VisibleTexture)
1417 Если (ShowBuffers())
1419   Цикл — for (uint32 BufferIndex = 0, BufferCount = Graph->Buffers.Num(); BufferIndex < BufferCount; ++BufferIndex)
1421     Если (CulledBuffers[BufferIndex])
1423       Переходит к следующей итерации — continue;
1426     Объявляет — FBufferPacket& Buffer = Graph->Buffers[BufferIndex];
1428     Если (Buffer.PrevousOwnerHandle.IsValid())
1430       Записывает в BufferIndexToDepth[BufferIndex] значение BufferIndexToDepth[Buffer.PrevousOwnerHandle.GetIndex()]
1433     Объявляет — const uint32 Depth = BufferIndexToDepth[BufferIndex];
1434     Объявляет — const double StartTime = Buffer.StartTime + SinglePixelTimeMargin;
1435     Объявляет — const double EndTime = Buffer.EndTime;
1436     Объявляет — const uint32 Color = GetBufferColor(Buffer, MaxSizeInBytes);
1438     Объявляет — const FVisibleBuffer VisibleBuffer(Viewport, Buffer, Color, StartTime, EndTime, Depth);
1439     Вызывает VisibleBuffer.Draw(Builder)
1440     Вызывает VisibleGraph.AddBuffer(VisibleBuffer)
1444 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-589212"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0802

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1247 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0802(const FResourcePacket& Packet)
```

Лямбда AST · строки 1247–1289

```
1246 Захват лямбды — [&]
1248 Если (Packet.bCulled || Packet.bTrackingSkipped || Packet.bTransientUntracked)
1250   Возвращает true
1253 Если (Packet.bTransient && !ShowTransient())
1255   Возвращает true
1258 Если (Packet.bExternal && !ShowExternal())
1260   Возвращает true
1263 Если (Packet.bExtracted && !ShowExtracted())
1265   Возвращает true
1268 Если (!Packet.bExternal && !Packet.bExtracted && !ShowInternal())
1270   Возвращает true
1273 Если (!Packet.bTransient && !ShowPooled())
1275   Возвращает true
1278 Если (FilterSize > 0.0f && Packet.SizeInBytes < uint64(FilterSize * 1024.0f * 1024.0f))
1280   Возвращает true
1283 Если (!FilterText.IsEmpty() && !Packet.Name.Contains(FilterText))
1285   Возвращает true
1288 Возвращает false
```

<a id="sym-589213"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0902

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1347 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0902(const FResourceEntry& LHS, const FResourceEntry& RHS)
```

Лямбда AST · строки 1347–1349

```
1346 Захват лямбды — []
1348 Возвращает LHS.SizeInBytes > RHS.SizeInBytes
```

<a id="sym-589214"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0a02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1353 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0a02(const FResourceEntry& LHS, const FResourceEntry& RHS)
```

Лямбда AST · строки 1353–1355

```
1352 Захват лямбды — []
1354 Возвращает LHS.SizeInBytes < RHS.SizeInBytes
```

<a id="sym-589215"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0b02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1359 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0b02(const FResourceEntry& LHS, const FResourceEntry& RHS)
```

Лямбда AST · строки 1359–1361

```
1358 Захват лямбды — []
1360 Возвращает LHS.StartTime < RHS.StartTime
```

<a id="sym-589216"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0c02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1365 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0c02(const FResourceEntry& LHS, const FResourceEntry& RHS)
```

Лямбда AST · строки 1365–1367

```
1364 Захват лямбды — []
1366 Возвращает LHS.EndTime > RHS.EndTime
```

<a id="sym-589217"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0d02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1371 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState::__anon90c57c4c0702::__anon90c57c4c0d02(const FResourceEntry& LHS, const FResourceEntry& RHS)
```

Лямбда AST · строки 1371–1373

```
1370 Захват лямбды — []
1372 Возвращает LHS.Order < RHS.Order
```

<a id="sym-589218"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1449 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState(FRenderGraphTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 1449–1613

```
1451 Объявляет — const FPacketFilter* PacketFilter = GetPacketFilter(Context.GetEventFilter());
1453 Если (!PacketFilter)
1455   Завершает вызов без значения
1458 Объявляет — const FGraphPacket& Graph = PacketFilter->GetGraph();
1459 Объявляет — const FVisibleGraph* VisibleGraph = GetVisibleGraph(Graph);
1461 Если (!VisibleGraph)
1463   Завершает вызов без значения
1466 Вызывает VisibleGraph->Draw(Builder)
1468 Объявляет — TSet<const FVisibleItem*> VisibleItems;
1470 Перебор — for (const FVisibleScope& VisibleScope : VisibleGraph->Scopes)
1472   Если (!PacketFilter->FilterPacket(VisibleScope.GetPacket()))
1474     Переходит к следующей итерации — continue;
1477   Вызывает VisibleItems.Add(&VisibleScope)
1480 Перебор — for (const FVisiblePass& VisiblePass : VisibleGraph->Passes)
1482   Объявляет — const FPassPacket& Pass = VisiblePass.GetPacket();
1484   Если (!PacketFilter->FilterPacket(Pass))
1486     Переходит к следующей итерации — continue;
1489   Вызывает VisibleItems.Add(&VisiblePass)
1491   Если (ShowTextures())
1493     Перебор — for (FRDGTextureHandle TextureHandle : Pass.Textures)
1495       Объявляет — const FTexturePacket& Texture = *Graph.GetTexture(TextureHandle);
1497       Вызывает VisibleGraph->EnumerateVisibleTextures(Texture, [&](const FVisibleTexture& VisibleTexture) { VisibleItems.Add(&VisibleTexture); })
1504   Если (ShowBuffers())
1506     Перебор — for (FRDGBufferHandle BufferHandle : Pass.Buffers)
1508       Объявляет — const FBufferPacket& Buffer = *Graph.GetBuffer(BufferHandle);
1510       Вызывает VisibleGraph->EnumerateVisibleBuffers(Buffer, [&](const FVisibleBuffer& VisibleBuffer) { VisibleItems.Add(&VisibleBuffer); })
1517   Перебор — for (const FVisibleScope& VisibleScope : VisibleGraph->Scopes)
1519     Объявляет — const FScopePacket& Scope = VisibleScope.GetPacket();
1520     Если (Intersects(Scope, Pass))
1522       Вызывает VisibleItems.Add(&VisibleScope)
1526   Объявляет — const auto AddFencePassEvent = [&](FRDGPassHandle InFencePassHandle) { const FPassPacket& GraphicsPass = *Graph.GetPass(InFencePassHandle); const FVisiblePass& GraphicsVisiblePass = VisibleGraph->GetVisiblePass(GraphicsPass); VisibleItems.Add(&GraphicsVisiblePass); };
1533   Если (Pass.GraphicsForkPass.IsValid())
1535     Вызывает AddFencePassEvent(Pass.GraphicsForkPass)
1538   Если (Pass.GraphicsJoinPass.IsValid())
1540     Вызывает AddFencePassEvent(Pass.GraphicsJoinPass)
1544 Объявляет — const FTimingViewLayout& Layout = Context.GetViewport().GetLayout();
1546 Объявляет — const auto AddResourcePassEvents = [&](const auto& VisibleResource, TArrayView<const FRDGPassHandle> Passes, uint32 AllocationIndex) { VisibleResource.Draw(Builder); if (VisibleResource.AllocationIndex == AllocationIndex) { for (FRDGPassHandle PassHandle : Passes) { const FPassPacket& Pass = *Graph.GetPass(PassHandle); const FVisiblePass& VisiblePass = VisibleGraph->GetVisiblePass(Pass); VisiblePass.Draw(Builder); const float DepthY = VisiblePass.DepthY + VisiblePass.DepthH; FSplinePrimitive Spline; Spline.Start.X = VisiblePass.SlateX + (VisiblePass.SlateW * 0.5f); Spline.Start.Y = DepthY; Spline.StartDir = FVector2D(0, -1); Spline.End = FVector2D(0, VisibleResource.DepthY - DepthY); Spline.EndDir = FVector2D(0, 1); Spline.Thickness = 1.0f; Spline.Tint = FLinearColor(0.8f, 0.8f, 0.8f, 0.7f); Builder.AddSpline(Spline); for (const FVisibleScope& VisibleScope : VisibleGraph->Scopes) { const FScopePacket& Scope = VisibleScope.GetPacket(); if (Intersects(Scope, Pass)) { VisibleItems.Add(&VisibleScope); } } } } };
1583 Если (ShowTextures())
1585   Перебор — for (const FVisibleTexture& VisibleTexture : VisibleGraph->Textures)
1587     Объявляет — const FTexturePacket& Texture = VisibleTexture.GetPacket();
1589     Если (PacketFilter->FilterPacketExact(Texture))
1591       Вызывает AddResourcePassEvents(VisibleTexture, Texture.Passes, PacketFilter->GetAllocationIndex())
1596 Если (ShowBuffers())
1598   Перебор — for (const FVisibleBuffer& VisibleBuffer : VisibleGraph->Buffers)
1600     Объявляет — const FBufferPacket& Buffer = VisibleBuffer.GetPacket();
1602     Если (PacketFilter->FilterPacketExact(Buffer))
1604       Вызывает AddResourcePassEvents(VisibleBuffer, Buffer.Passes, PacketFilter->GetAllocationIndex())
1609 Перебор — for (const FVisibleItem* VisibleItem : VisibleItems)
1611   Вызывает VisibleItem->Draw(Builder)
```

<a id="sym-589219"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c0e02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1498 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c0e02(const FVisibleTexture& VisibleTexture)
```

Лямбда AST · строки 1498–1500

```
1497 Захват лямбды — [&]
1499 Вызывает VisibleItems.Add(&VisibleTexture)
```

<a id="sym-589220"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c0f02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1511 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c0f02(const FVisibleBuffer& VisibleBuffer)
```

Лямбда AST · строки 1511–1513

```
1510 Захват лямбды — [&]
1512 Вызывает VisibleItems.Add(&VisibleBuffer)
```

<a id="sym-589221"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c1002

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1527 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c1002(FRDGPassHandle InFencePassHandle)
```

Лямбда AST · строки 1527–1531

```
1526 Захват лямбды — [&]
1528 Объявляет — const FPassPacket& GraphicsPass = *Graph.GetPass(InFencePassHandle);
1529 Объявляет — const FVisiblePass& GraphicsVisiblePass = VisibleGraph->GetVisiblePass(GraphicsPass);
1530 Вызывает VisibleItems.Add(&GraphicsVisiblePass)
```

<a id="sym-589222"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c1102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1547 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState::__anon90c57c4c1102(const auto& VisibleResource, TArrayView<const FRDGPassHandle> Passes, uint32 AllocationIndex)
```

Лямбда AST · строки 1547–1581

```
1546 Захват лямбды — [&]
1548 Вызывает VisibleResource.Draw(Builder)
1550 Если (VisibleResource.AllocationIndex == AllocationIndex)
1552   Перебор — for (FRDGPassHandle PassHandle : Passes)
1554     Объявляет — const FPassPacket& Pass = *Graph.GetPass(PassHandle);
1555     Объявляет — const FVisiblePass& VisiblePass = VisibleGraph->GetVisiblePass(Pass);
1557     Вызывает VisiblePass.Draw(Builder)
1559     Объявляет — const float DepthY = VisiblePass.DepthY + VisiblePass.DepthH;
1561     Объявляет — FSplinePrimitive Spline;
1562     Записывает в Spline.Start.X значение VisiblePass.SlateX + (VisiblePass.SlateW * 0.5f)
1563     Записывает в Spline.Start.Y значение DepthY
1564     Записывает в Spline.StartDir значение FVector2D(0, -1)
1565     Записывает в Spline.End значение FVector2D(0, VisibleResource.DepthY - DepthY)
1566     Записывает в Spline.EndDir значение FVector2D(0, 1)
1567     Записывает в Spline.Thickness значение 1.0f
1568     Записывает в Spline.Tint значение FLinearColor(0.8f, 0.8f, 0.8f, 0.7f)
1569     Вызывает Builder.AddSpline(Spline)
1571     Перебор — for (const FVisibleScope& VisibleScope : VisibleGraph->Scopes)
1573       Объявляет — const FScopePacket& Scope = VisibleScope.GetPacket();
1574       Если (Intersects(Scope, Pass))
1576         Вызывает VisibleItems.Add(&VisibleScope)
```

<a id="sym-589223"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::DrawEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1615 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

AST · строки 1615–1625

```
1617 Если (InTimingEvent.CheckTrack(this) && InTimingEvent.Is<FRenderGraphTimingEvent>())
1619   Объявляет — const FRenderGraphTimingEvent& TrackEvent = InTimingEvent.As<FRenderGraphTimingEvent>();
1620   Объявляет — const FVisibleItem TrackItem = TrackEvent.GetItem();
1622   Объявляет — FRenderGraphTrackDrawHelper DrawHelper(Context);
1623   Вызывает DrawHelper.DrawTimingEventHighlight(*this, TrackEvent.GetStartTime(), TrackEvent.GetEndTime(), TrackItem.DepthY, TrackItem.DepthH, InDrawMode)
```

<a id="sym-589224"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1627 · function

```
const TSharedPtr<const ITimingEvent> UE::RenderGraphInsights::FRenderGraphTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

AST · строки 1627–1662

```
1629 Объявляет — TSharedPtr<FRenderGraphTimingEvent> Event;
1631 Объявляет — const float DepthY = GetDepthFromLaneY(Viewport.GetLayout(), InPosY - GetPosY());
1633 Перебор — for (const FVisibleGraph& Graph : VisibleGraphs)
1635   Если (Graph.Intersects(InPosX, DepthY))
1637     Если (const FVisibleItem* Item = Graph.FindItem(InPosX, DepthY))
1639       Объявляет — const FPacket& Packet = *Item->Packet;
1641       Если (Packet.Is<FScopePacket>())
1643         Записывает в Event значение MakeShared<FVisibleScopeEvent>(SharedThis(this), *static_cast<const FVisibleScope*>(Item))
1645       Иначе
1645         Если (Packet.Is<FPassPacket>())
1647           Записывает в Event значение MakeShared<FVisiblePassEvent>(SharedThis(this), *static_cast<const FVisiblePass*>(Item))
1649         Иначе
1649           Если (ShowTextures() && Packet.Is<FTexturePacket>())
1651             Записывает в Event значение MakeShared<FVisibleTextureEvent>(SharedThis(this), *static_cast<const FVisibleTexture*>(Item))
1653           Иначе
1653             Если (ShowBuffers() && Packet.Is<FBufferPacket>())
1655               Записывает в Event значение MakeShared<FVisibleBufferEvent>(SharedThis(this), *static_cast<const FVisibleBuffer*>(Item))
1661 Возвращает Event
```

<a id="sym-589225"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetFilterByEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1664 · function

```
TSharedPtr<ITimingEventFilter> UE::RenderGraphInsights::FRenderGraphTrack::GetFilterByEvent(const TSharedPtr<const ITimingEvent> InTimingEvent) const
```

AST · строки 1664–1675

```
1666 Если (InTimingEvent.IsValid() && InTimingEvent->Is<FRenderGraphTimingEvent>())
1668   Объявляет — bool bFilterable = false;
1669   Если (InTimingEvent->As<FRenderGraphTimingEvent>().GetItem().Intersects(MouseSlateX, MouseDepthY, bFilterable) && bFilterable)
1671     Возвращает MakeShared<FPacketFilter>(StaticCastSharedPtr<const FRenderGraphTimingEvent>(InTimingEvent))
1674 Возвращает nullptr
```

<a id="sym-589226"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1677 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 1677–2230

```
1679 Вызывает Super::BuildContextMenu(MenuBuilder)
1681 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingViewSession = SharedData.GetTimingViewSession();
1683 Вызывает MenuBuilder.BeginSection("Visualizer", LOCTEXT("Visualizer", "Visualizer Mode"))
1685 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("Resources", "Resources"), LOCTEXT("Resources_Tooltip", "Show each resource on its own line."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TimingViewSession]() { Visualizer = EVisualizer::Resources; TimingViewSession->ResetSelectedEvent(); TimingViewSession->ResetEventFilter(); SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, TimingViewSession]() { return Visualizer == EVisualizer::Resources; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1705 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("TransientHeap", "Transient Heaps"), LOCTEXT("TransientHeap_Tooltip", "Shows resource placement in transient heaps."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, TimingViewSession]() { Visualizer = EVisualizer::TransientMemory; TimingViewSession->ResetSelectedEvent(); TimingViewSession->ResetEventFilter(); ResourceShow = EResourceShow::All; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return Visualizer == EVisualizer::TransientMemory; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1726 Вызывает MenuBuilder.EndSection()
1728 Вызывает MenuBuilder.BeginSection("Color", LOCTEXT("ColorMenuHeader", "Track Resource Coloration"))
1730 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ColorName", "By Name"), LOCTEXT("ColorName_Tooltip", "Each resource name has a unique color."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceColor = EResourceColor::Name; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceColor == EResourceColor::Name; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1748 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ColorType", "By Type"), LOCTEXT("ColorType_Tooltip", "Each type of resource has a unique color."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceColor = EResourceColor::Type; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceColor == EResourceColor::Type; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1766 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ColorSize", "By Size"), LOCTEXT("ColorSize_Tooltip", "Larger resources are more brightly colored."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceColor = EResourceColor::Size; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceColor == EResourceColor::Size; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1784 Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ColorTransientCache", "By Transient Cache"), LOCTEXT("ColorTransientCache_Tooltip", "Resources that cause a cache miss are brightly colored."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceColor = EResourceColor::TransientCache; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceColor == EResourceColor::TransientCache; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1802 Вызывает MenuBuilder.EndSection()
1804 Если (Visualizer == EVisualizer::Resources)
1806   Вызывает MenuBuilder.BeginSection("Show", LOCTEXT("ShowMenuHeader", "Track Show Flags"))
1808   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowTextures", "Show Textures"), LOCTEXT("ShowTextures_Tooltip", "Show Texture resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Textures; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Textures); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1826   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowBuffers", "Show Buffers"), LOCTEXT("ShowBuffers_Tooltip", "Show Buffer resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Buffers; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Buffers); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1844   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowTransient", "Show Transient"), LOCTEXT("ShowTransient_Tooltip", "Show transient resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Transient; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Transient); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1862   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowExternal", "Show External"), LOCTEXT("ShowExternal_Tooltip", "Show external resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::External; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::External); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1880   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowInternal", "Show Internal"), LOCTEXT("ShowInternal_Tooltip", "Show internal resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Internal; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Internal); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1898   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowExtracted", "Show Extracted"), LOCTEXT("ShowExtracted_Tooltip", "Show extracted resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Extracted; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Extracted); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1916   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowPooled", "Show Pooled"), LOCTEXT("ShowPooled_Tooltip", "Show pooled resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Pooled; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Pooled); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1934   Вызывает MenuBuilder.EndSection()
1935   Вызывает MenuBuilder.BeginSection("Sort", LOCTEXT("SortMenuHeader", "Track Sort By"))
1937   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SortCreation", "Creation"), LOCTEXT("SortCreation_Tooltip", "Resources created earlier in the graph builder are ordered first."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceSort = EResourceSort::Creation; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceSort == EResourceSort::Creation; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1955   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SortLargestSize", "Largest Size"), LOCTEXT("SortLargestSize_Tooltip", "Resources with larger allocations are ordered first."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceSort = EResourceSort::LargestSize; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceSort == EResourceSort::LargestSize; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1973   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SortSmallestSize", "Smallest Size"), LOCTEXT("SortSmallestSize_Tooltip", "Resources with smaller allocations are ordered first."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceSort = EResourceSort::SmallestSize; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceSort == EResourceSort::SmallestSize; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
1991   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SortStartOfLifetime", "Start Of Lifetime"), LOCTEXT("SortStartOfLifetime_Tooltip", "Resources with earlier starting lifetimes are ordered first."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceSort = EResourceSort::StartOfLifetime; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceSort == EResourceSort::StartOfLifetime; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2009   Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("SortEndOfLifetime", "End Of Lifetime"), LOCTEXT("SortEndOfLifetime_Tooltip", "Resources with later ending lifetimes are ordered first."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceSort = EResourceSort::EndOfLifetime; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return ResourceSort == EResourceSort::EndOfLifetime; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2027   Вызывает MenuBuilder.EndSection()
2029 Иначе
2029   Если (Visualizer == EVisualizer::TransientMemory)
2031     Объявляет — const uint64 KiB = 1024;
2032     Объявляет — const uint64 MiB = 1024 * KiB;
2034     Вызывает MenuBuilder.BeginSection("HeapZoom", LOCTEXT("HeapZoomHeader", "Vertical Zoom"))
2036     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("4MiB", "4MiB"), LOCTEXT("4MiB_Tooltip", "Each depth slot in the timing view is 4MiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MiB]() { TransientBytesPerDepthSlot = 4 * MiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MiB]() { return TransientBytesPerDepthSlot == 4 * MiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2054     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("2MiB", "2MiB"), LOCTEXT("2MiB_Tooltip", "Each depth slot in the timing view is 2MiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MiB]() { TransientBytesPerDepthSlot = 2 * MiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MiB]() { return TransientBytesPerDepthSlot == 2 * MiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2072     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("1MiB", "1MiB"), LOCTEXT("1MiB_Tooltip", "Each depth slot in the timing view is 1MiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, MiB]() { TransientBytesPerDepthSlot = MiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, MiB]() { return TransientBytesPerDepthSlot == MiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2090     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("512KiB", "512KiB"), LOCTEXT("512KiB_Tooltip", "Each depth slot in the timing view is 512KiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, KiB]() { TransientBytesPerDepthSlot = 512 * KiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, KiB]() { return TransientBytesPerDepthSlot == 512 * KiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2108     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("256KiB", "256KiB"), LOCTEXT("256KiB_Tooltip", "Each depth slot in the timing view is 256KiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, KiB]() { TransientBytesPerDepthSlot = 256 * KiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, KiB]() { return TransientBytesPerDepthSlot == 256 * KiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2126     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("128KiB", "128KiB"), LOCTEXT("128KiB_Tooltip", "Each depth slot in the timing view is 128KiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, KiB]() { TransientBytesPerDepthSlot = 128 * KiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, KiB]() { return TransientBytesPerDepthSlot == 128 * KiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2144     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("64KiB", "64KiB"), LOCTEXT("64KiB_Tooltip", "Each depth slot in the timing view is 64KiB in size on the vertical axis."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, KiB]() { TransientBytesPerDepthSlot = 64 * KiB; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this, KiB]() { return TransientBytesPerDepthSlot == 64 * KiB; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
2162     Вызывает MenuBuilder.EndSection()
2164     Вызывает MenuBuilder.BeginSection("Show", LOCTEXT("ShowMenuHeader", "Track Show Flags"))
2166     Вызывает MenuBuilder.AddMenuEntry ( LOCTEXT("ShowTracked", "Show Tracked"), LOCTEXT("ShowTracked_Tooltip", "Show Tracked resources in the lifetime view."), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { ResourceShow ^= EResourceShow::Tracked; SetDirtyFlag(); }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return EnumHasAnyFlags(ResourceShow, EResourceShow::Tracked); }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
2184     Вызывает MenuBuilder.EndSection()
2187 Вызывает MenuBuilder.BeginSection("FilterText", LOCTEXT("FilterTextHeader", "Track Resource Filter"))
2189 Вызывает MenuBuilder.AddWidget( SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ // Search box allows for filtering SNew(SSearchBox) .InitialText(FText::FromString(FilterText)) .HintText(LOCTEXT("SearchHint", "Filter By Name")) .OnTextChanged_Lambda([this](const FText& InText) { FilterText = InText.ToString(); SetDirtyFlag(); }) ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SizeThreshold", "Filter By Size (MB)")) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSpinBox<float>) .MinValue(0) .MaxValue(1024) .Value(FilterSize) .MaxFractionalDigits(3) .MinDesiredWidth(60) .OnValueCommitted_Lambda([this](float InValue, ETextCommit::Type) { FilterSize = InValue; SetDirtyFlag(); }) ] ], FText::GetEmpty(), true )
2229 Вызывает MenuBuilder.EndSection()
```

<a id="sym-589227"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1202

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1692 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1202()
```

Лямбда AST · строки 1692–1697

```
1691 Захват лямбды — [this, TimingViewSession]
1693 Записывает в Visualizer значение EVisualizer::Resources
1694 Вызывает TimingViewSession->ResetSelectedEvent()
1695 Вызывает TimingViewSession->ResetEventFilter()
1696 Вызывает SetDirtyFlag()
```

<a id="sym-589228"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1302

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1699 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1302()
```

Лямбда AST · строки 1699–1699

```
1699 Захват лямбды — [this, TimingViewSession]
1699 Возвращает Visualizer == EVisualizer::Resources
```

<a id="sym-589229"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1402

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1712 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1402()
```

Лямбда AST · строки 1712–1718

```
1711 Захват лямбды — [this, TimingViewSession]
1713 Записывает в Visualizer значение EVisualizer::TransientMemory
1714 Вызывает TimingViewSession->ResetSelectedEvent()
1715 Вызывает TimingViewSession->ResetEventFilter()
1716 Записывает в ResourceShow значение EResourceShow::All
1717 Вызывает SetDirtyFlag()
```

<a id="sym-589230"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1502

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1720 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1502()
```

Лямбда AST · строки 1720–1720

```
1720 Захват лямбды — [this]
1720 Возвращает Visualizer == EVisualizer::TransientMemory
```

<a id="sym-589231"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1602

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1737 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1602()
```

Лямбда AST · строки 1737–1740

```
1736 Захват лямбды — [this]
1738 Записывает в ResourceColor значение EResourceColor::Name
1739 Вызывает SetDirtyFlag()
```

<a id="sym-589232"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1702

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1742 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1702()
```

Лямбда AST · строки 1742–1742

```
1742 Захват лямбды — [this]
1742 Возвращает ResourceColor == EResourceColor::Name
```

<a id="sym-589233"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1802

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1755 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1802()
```

Лямбда AST · строки 1755–1758

```
1754 Захват лямбды — [this]
1756 Записывает в ResourceColor значение EResourceColor::Type
1757 Вызывает SetDirtyFlag()
```

<a id="sym-589234"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1902

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1760 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1902()
```

Лямбда AST · строки 1760–1760

```
1760 Захват лямбды — [this]
1760 Возвращает ResourceColor == EResourceColor::Type
```

<a id="sym-589235"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1a02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1773 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1a02()
```

Лямбда AST · строки 1773–1776

```
1772 Захват лямбды — [this]
1774 Записывает в ResourceColor значение EResourceColor::Size
1775 Вызывает SetDirtyFlag()
```

<a id="sym-589236"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1b02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1778 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1b02()
```

Лямбда AST · строки 1778–1778

```
1778 Захват лямбды — [this]
1778 Возвращает ResourceColor == EResourceColor::Size
```

<a id="sym-589237"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1c02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1791 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1c02()
```

Лямбда AST · строки 1791–1794

```
1790 Захват лямбды — [this]
1792 Записывает в ResourceColor значение EResourceColor::TransientCache
1793 Вызывает SetDirtyFlag()
```

<a id="sym-589238"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1d02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1796 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1d02()
```

Лямбда AST · строки 1796–1796

```
1796 Захват лямбды — [this]
1796 Возвращает ResourceColor == EResourceColor::TransientCache
```

<a id="sym-589239"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1e02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1815 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1e02()
```

Лямбда AST · строки 1815–1818

```
1814 Захват лямбды — [this]
1816 Обновляет ResourceShow операцией ^= с EResourceShow::Textures
1817 Вызывает SetDirtyFlag()
```

<a id="sym-589240"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1f02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1820 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c1f02()
```

Лямбда AST · строки 1820–1820

```
1820 Захват лямбды — [this]
1820 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Textures)
```

<a id="sym-589241"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2002

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1833 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2002()
```

Лямбда AST · строки 1833–1836

```
1832 Захват лямбды — [this]
1834 Обновляет ResourceShow операцией ^= с EResourceShow::Buffers
1835 Вызывает SetDirtyFlag()
```

<a id="sym-589242"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1838 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2102()
```

Лямбда AST · строки 1838–1838

```
1838 Захват лямбды — [this]
1838 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Buffers)
```

<a id="sym-589243"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2202

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1851 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2202()
```

Лямбда AST · строки 1851–1854

```
1850 Захват лямбды — [this]
1852 Обновляет ResourceShow операцией ^= с EResourceShow::Transient
1853 Вызывает SetDirtyFlag()
```

<a id="sym-589244"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2302

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1856 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2302()
```

Лямбда AST · строки 1856–1856

```
1856 Захват лямбды — [this]
1856 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Transient)
```

<a id="sym-589245"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2402

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1869 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2402()
```

Лямбда AST · строки 1869–1872

```
1868 Захват лямбды — [this]
1870 Обновляет ResourceShow операцией ^= с EResourceShow::External
1871 Вызывает SetDirtyFlag()
```

<a id="sym-589246"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2502

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1874 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2502()
```

Лямбда AST · строки 1874–1874

```
1874 Захват лямбды — [this]
1874 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::External)
```

<a id="sym-589247"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2602

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1887 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2602()
```

Лямбда AST · строки 1887–1890

```
1886 Захват лямбды — [this]
1888 Обновляет ResourceShow операцией ^= с EResourceShow::Internal
1889 Вызывает SetDirtyFlag()
```

<a id="sym-589248"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2702

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1892 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2702()
```

Лямбда AST · строки 1892–1892

```
1892 Захват лямбды — [this]
1892 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Internal)
```

<a id="sym-589249"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2802

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1905 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2802()
```

Лямбда AST · строки 1905–1908

```
1904 Захват лямбды — [this]
1906 Обновляет ResourceShow операцией ^= с EResourceShow::Extracted
1907 Вызывает SetDirtyFlag()
```

<a id="sym-589250"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2902

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1910 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2902()
```

Лямбда AST · строки 1910–1910

```
1910 Захват лямбды — [this]
1910 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Extracted)
```

<a id="sym-589251"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2a02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1923 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2a02()
```

Лямбда AST · строки 1923–1926

```
1922 Захват лямбды — [this]
1924 Обновляет ResourceShow операцией ^= с EResourceShow::Pooled
1925 Вызывает SetDirtyFlag()
```

<a id="sym-589252"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2b02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1928 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2b02()
```

Лямбда AST · строки 1928–1928

```
1928 Захват лямбды — [this]
1928 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Pooled)
```

<a id="sym-589253"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2c02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1944 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2c02()
```

Лямбда AST · строки 1944–1947

```
1943 Захват лямбды — [this]
1945 Записывает в ResourceSort значение EResourceSort::Creation
1946 Вызывает SetDirtyFlag()
```

<a id="sym-589254"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2d02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1949 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2d02()
```

Лямбда AST · строки 1949–1949

```
1949 Захват лямбды — [this]
1949 Возвращает ResourceSort == EResourceSort::Creation
```

<a id="sym-589255"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2e02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1962 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2e02()
```

Лямбда AST · строки 1962–1965

```
1961 Захват лямбды — [this]
1963 Записывает в ResourceSort значение EResourceSort::LargestSize
1964 Вызывает SetDirtyFlag()
```

<a id="sym-589256"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2f02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1967 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c2f02()
```

Лямбда AST · строки 1967–1967

```
1967 Захват лямбды — [this]
1967 Возвращает ResourceSort == EResourceSort::LargestSize
```

<a id="sym-589257"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3002

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1980 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3002()
```

Лямбда AST · строки 1980–1983

```
1979 Захват лямбды — [this]
1981 Записывает в ResourceSort значение EResourceSort::SmallestSize
1982 Вызывает SetDirtyFlag()
```

<a id="sym-589258"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1985 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3102()
```

Лямбда AST · строки 1985–1985

```
1985 Захват лямбды — [this]
1985 Возвращает ResourceSort == EResourceSort::SmallestSize
```

<a id="sym-589259"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3202

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 1998 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3202()
```

Лямбда AST · строки 1998–2001

```
1997 Захват лямбды — [this]
1999 Записывает в ResourceSort значение EResourceSort::StartOfLifetime
2000 Вызывает SetDirtyFlag()
```

<a id="sym-589260"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3302

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2003 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3302()
```

Лямбда AST · строки 2003–2003

```
2003 Захват лямбды — [this]
2003 Возвращает ResourceSort == EResourceSort::StartOfLifetime
```

<a id="sym-589261"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3402

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2016 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3402()
```

Лямбда AST · строки 2016–2019

```
2015 Захват лямбды — [this]
2017 Записывает в ResourceSort значение EResourceSort::EndOfLifetime
2018 Вызывает SetDirtyFlag()
```

<a id="sym-589262"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3502

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2021 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3502()
```

Лямбда AST · строки 2021–2021

```
2021 Захват лямбды — [this]
2021 Возвращает ResourceSort == EResourceSort::EndOfLifetime
```

<a id="sym-589263"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3602

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2043 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3602()
```

Лямбда AST · строки 2043–2046

```
2042 Захват лямбды — [this, MiB]
2044 Записывает в TransientBytesPerDepthSlot значение 4 * MiB
2045 Вызывает SetDirtyFlag()
```

<a id="sym-589264"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3702

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2048 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3702()
```

Лямбда AST · строки 2048–2048

```
2048 Захват лямбды — [this, MiB]
2048 Возвращает TransientBytesPerDepthSlot == 4 * MiB
```

<a id="sym-589265"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3802

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2061 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3802()
```

Лямбда AST · строки 2061–2064

```
2060 Захват лямбды — [this, MiB]
2062 Записывает в TransientBytesPerDepthSlot значение 2 * MiB
2063 Вызывает SetDirtyFlag()
```

<a id="sym-589266"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3902

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2066 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3902()
```

Лямбда AST · строки 2066–2066

```
2066 Захват лямбды — [this, MiB]
2066 Возвращает TransientBytesPerDepthSlot == 2 * MiB
```

<a id="sym-589267"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3a02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2079 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3a02()
```

Лямбда AST · строки 2079–2082

```
2078 Захват лямбды — [this, MiB]
2080 Записывает в TransientBytesPerDepthSlot значение MiB
2081 Вызывает SetDirtyFlag()
```

<a id="sym-589268"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3b02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2084 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3b02()
```

Лямбда AST · строки 2084–2084

```
2084 Захват лямбды — [this, MiB]
2084 Возвращает TransientBytesPerDepthSlot == MiB
```

<a id="sym-589269"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3c02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2097 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3c02()
```

Лямбда AST · строки 2097–2100

```
2096 Захват лямбды — [this, KiB]
2098 Записывает в TransientBytesPerDepthSlot значение 512 * KiB
2099 Вызывает SetDirtyFlag()
```

<a id="sym-589270"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3d02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2102 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3d02()
```

Лямбда AST · строки 2102–2102

```
2102 Захват лямбды — [this, KiB]
2102 Возвращает TransientBytesPerDepthSlot == 512 * KiB
```

<a id="sym-589271"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3e02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2115 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3e02()
```

Лямбда AST · строки 2115–2118

```
2114 Захват лямбды — [this, KiB]
2116 Записывает в TransientBytesPerDepthSlot значение 256 * KiB
2117 Вызывает SetDirtyFlag()
```

<a id="sym-589272"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3f02

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2120 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c3f02()
```

Лямбда AST · строки 2120–2120

```
2120 Захват лямбды — [this, KiB]
2120 Возвращает TransientBytesPerDepthSlot == 256 * KiB
```

<a id="sym-589273"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4002

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2133 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4002()
```

Лямбда AST · строки 2133–2136

```
2132 Захват лямбды — [this, KiB]
2134 Записывает в TransientBytesPerDepthSlot значение 128 * KiB
2135 Вызывает SetDirtyFlag()
```

<a id="sym-589274"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2138 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4102()
```

Лямбда AST · строки 2138–2138

```
2138 Захват лямбды — [this, KiB]
2138 Возвращает TransientBytesPerDepthSlot == 128 * KiB
```

<a id="sym-589275"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4202

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2151 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4202()
```

Лямбда AST · строки 2151–2154

```
2150 Захват лямбды — [this, KiB]
2152 Записывает в TransientBytesPerDepthSlot значение 64 * KiB
2153 Вызывает SetDirtyFlag()
```

<a id="sym-589276"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4302

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2156 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4302()
```

Лямбда AST · строки 2156–2156

```
2156 Захват лямбды — [this, KiB]
2156 Возвращает TransientBytesPerDepthSlot == 64 * KiB
```

<a id="sym-589277"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4402

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2173 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4402()
```

Лямбда AST · строки 2173–2176

```
2172 Захват лямбды — [this]
2174 Обновляет ResourceShow операцией ^= с EResourceShow::Tracked
2175 Вызывает SetDirtyFlag()
```

<a id="sym-589278"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4502

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2178 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4502()
```

Лямбда AST · строки 2178–2178

```
2178 Захват лямбды — [this]
2178 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Tracked)
```

<a id="sym-589279"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4602

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2199 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4602(const FText& InText)
```

Лямбда AST · строки 2199–2199

```
2199 Захват лямбды — [this]
2199 Записывает в FilterText значение InText.ToString()
2199 Вызывает SetDirtyFlag()
```

<a id="sym-589280"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4702

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2222 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu::__anon90c57c4c4702(float InValue, ETextCommit::Type)
```

Лямбда AST · строки 2222–2222

```
2222 Захват лямбды — [this]
2222 Записывает в FilterSize значение InValue
2222 Вызывает SetDirtyFlag()
```

<a id="sym-589281"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2232 · function

```
void UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & InTooltipEvent) const
```

AST · строки 2232–2373

```
2234 Вызывает Tooltip.ResetContent()
2236 Если (InTooltipEvent.CheckTrack(this) && InTooltipEvent.Is<FRenderGraphTimingEvent>())
2238   Объявляет — const auto AddCommonResourceText = [&](const FResourcePacket& Resource) { if (Resource.bTransient) { Tooltip.AddTextLine(TEXT("Transient"), FLinearColor::Red); Tooltip.AddNameValueTextLine(TEXT("Transient Cache Hit:"), Resource.bTransientCacheHit ? TEXT("Yes") : TEXT("No")); if (Resource.TransientAcquirePass.IsValid()) { Tooltip.AddNameValueTextLine(TEXT("Transient Acquire Pass:"), FString::Printf(TEXT("%u"), Resource.TransientAcquirePass.GetIndex())); } if (Resource.TransientDiscardPass.IsValid()) { Tooltip.AddNameValueTextLine(TEXT("Transient Discard Pass:"), FString::Printf(TEXT("%u"), Resource.TransientDiscardPass.GetIndex())); } } if (!Resource.TransientAllocations.IsEmpty()) { for (const FRHITransientAllocationStats::FAllocation& Allocation : Resource.TransientAllocations) { Tooltip.AddNameValueTextLine(TEXT("Transient Memory:"), FString::Printf(TEXT("Range: %u, Start: %.3fMb, End: %.3fMb"), Allocation.MemoryRangeIndex, (float)Allocation.OffsetMin / (1024.0f * 1024.0f), (float)Allocation.OffsetMax / (1024.0f * 1024.0f) ) ); } } if (Resource.bExtracted) { Tooltip.AddTextLine(TEXT("Extracted"), FLinearColor::Red); } if (Resource.bExternal) { Tooltip.AddTextLine(TEXT("External"), FLinearColor::Red); } if (Resource.bTransientUntracked) { Tooltip.AddTextLine(TEXT("Untracked by RDG"), FLinearColor::Red); } };
2286   Если (InTooltipEvent.Is<FVisibleScopeEvent>())
2288     Объявляет — const auto& TooltipEvent = InTooltipEvent.As<FVisibleScopeEvent>();
2289     Объявляет — const FScopePacket& Scope = TooltipEvent.GetPacket();
2290     Вызывает Tooltip.AddTitle(Scope.Name)
2292     Объявляет — const uint32 PassCount = Scope.LastPass.GetIndex() - Scope.FirstPass.GetIndex() + 1;
2293     Вызывает Tooltip.AddNameValueTextLine(TEXT("Passes:"), FString::Printf(TEXT("%d"), PassCount))
2295   Иначе
2295     Если (InTooltipEvent.Is<FVisiblePassEvent>())
2297       Объявляет — const auto& TooltipEvent = InTooltipEvent.As<FVisiblePassEvent>();
2298       Объявляет — const FPassPacket& Pass = TooltipEvent.GetPacket();
2300       Вызывает Tooltip.AddTitle(GetSanitizedName(Pass.Name))
2301       Вызывает Tooltip.AddNameValueTextLine(TEXT("Handle:"), FString::Printf(TEXT("%d"), Pass.Handle.GetIndex()))
2303       Если (Pass.bCulled)
2305         Вызывает Tooltip.AddTextLine(TEXT("Culled"), FLinearColor::Red)
2307       Иначе
2309         Вызывает Tooltip.AddNameValueTextLine(TEXT("Used Textures:"), FString::Printf(TEXT("%d"), Pass.Textures.Num()))
2310         Вызывает Tooltip.AddNameValueTextLine(TEXT("Used Buffers:"), FString::Printf(TEXT("%d"), Pass.Buffers.Num()))
2313       Если (Pass.bParallelExecuteAllowed)
2315         Вызывает Tooltip.AddNameValueTextLine(TEXT("Parallel Execute:"), Pass.bParallelExecute ? Pass.bParallelExecuteAsyncAllowed ? TEXT("Yes (Async)") : TEXT("Yes (Await)") : TEXT("No"))
2321       Иначе
2323         Вызывает Tooltip.AddNameValueTextLine(TEXT("Parallel Execute:"), TEXT("Not Allowed"))
2326       Если (Pass.bSkipRenderPassBegin || Pass.bSkipRenderPassEnd)
2328         Вызывает Tooltip.AddTextLine(TEXT("Merged RenderPass"), FLinearColor::Red)
2331       Если (Pass.GraphicsForkPass.IsValid())
2333         Вызывает Tooltip.AddNameValueTextLine(TEXT("GraphicsForkPass:"), FString::Printf(TEXT("%d"), Pass.GraphicsForkPass.GetIndex()))
2336       Если (Pass.GraphicsJoinPass.IsValid())
2338         Вызывает Tooltip.AddNameValueTextLine(TEXT("GraphicsJoinPass:"), FString::Printf(TEXT("%d"), Pass.GraphicsJoinPass.GetIndex()))
2341     Иначе
2341       Если (InTooltipEvent.Is<FVisibleTextureEvent>())
2343         Объявляет — const auto& TooltipEvent = InTooltipEvent.As<FVisibleTextureEvent>();
2344         Объявляет — const FTexturePacket& Texture = TooltipEvent.GetPacket();
2346         Вызывает Tooltip.AddTitle(Texture.Name)
2347         Вызывает Tooltip.AddNameValueTextLine(TEXT("Dimension:"), GetTextureDimensionString(Texture.Desc.Dimension))
2348         Вызывает Tooltip.AddNameValueTextLine(TEXT("Create Flags:"), GetTextureCreateFlagsName(Texture.Desc.Flags))
2349         Вызывает Tooltip.AddNameValueTextLine(TEXT("Format:"), UEnum::GetValueAsString(Texture.Desc.Format))
2350         Вызывает Tooltip.AddNameValueTextLine(TEXT("Extent:"), FString::Printf(TEXT("%d, %d"), Texture.Desc.Extent.X, Texture.Desc.Extent.Y))
2351         Вызывает Tooltip.AddNameValueTextLine(TEXT("Depth:"), FString::Printf(TEXT("%d"), Texture.Desc.Depth))
2352         Вызывает Tooltip.AddNameValueTextLine(TEXT("Mips:"), FString::Printf(TEXT("%d"), Texture.Desc.NumMips))
2353         Вызывает Tooltip.AddNameValueTextLine(TEXT("Array Size:"), FString::Printf(TEXT("%d"), Texture.Desc.ArraySize))
2354         Вызывает Tooltip.AddNameValueTextLine(TEXT("Samples:"), FString::Printf(TEXT("%d"), Texture.Desc.NumSamples))
2355         Вызывает Tooltip.AddNameValueTextLine(TEXT("Used Passes:"), FString::Printf(TEXT("%d"), Texture.Passes.Num()))
2356         Вызывает AddCommonResourceText(Texture)
2358       Иначе
2358         Если (InTooltipEvent.Is<FVisibleBufferEvent>())
2360           Объявляет — const auto& TooltipEvent = InTooltipEvent.As<FVisibleBufferEvent>();
2361           Объявляет — const FBufferPacket& Buffer = TooltipEvent.GetPacket();
2363           Вызывает Tooltip.AddTitle(Buffer.Name)
2364           Вызывает Tooltip.AddNameValueTextLine(TEXT("Usage Flags:"), GetBufferUsageFlagsName(Buffer.Desc.Usage))
2365           Вызывает Tooltip.AddNameValueTextLine(TEXT("Bytes Per Element:"), FString::Printf(TEXT("%d"), Buffer.Desc.BytesPerElement))
2366           Вызывает Tooltip.AddNameValueTextLine(TEXT("Elements:"), FString::Printf(TEXT("%d"), Buffer.Desc.NumElements))
2367           Вызывает Tooltip.AddNameValueTextLine(TEXT("Used Passes:"), FString::Printf(TEXT("%d"), Buffer.Passes.Num()))
2368           Вызывает AddCommonResourceText(Buffer)
2371   Вызывает Tooltip.UpdateLayout()
```

<a id="sym-589282"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip::__anon90c57c4c4802

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.cpp, строка 2239 · function

```
UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip::__anon90c57c4c4802(const FResourcePacket& Resource)
```

Лямбда AST · строки 2239–2284

```
2238 Захват лямбды — [&]
2240 Если (Resource.bTransient)
2242   Вызывает Tooltip.AddTextLine(TEXT("Transient"), FLinearColor::Red)
2243   Вызывает Tooltip.AddNameValueTextLine(TEXT("Transient Cache Hit:"), Resource.bTransientCacheHit ? TEXT("Yes") : TEXT("No"))
2245   Если (Resource.TransientAcquirePass.IsValid())
2247     Вызывает Tooltip.AddNameValueTextLine(TEXT("Transient Acquire Pass:"), FString::Printf(TEXT("%u"), Resource.TransientAcquirePass.GetIndex()))
2250   Если (Resource.TransientDiscardPass.IsValid())
2252     Вызывает Tooltip.AddNameValueTextLine(TEXT("Transient Discard Pass:"), FString::Printf(TEXT("%u"), Resource.TransientDiscardPass.GetIndex()))
2256 Если (!Resource.TransientAllocations.IsEmpty())
2258   Перебор — for (const FRHITransientAllocationStats::FAllocation& Allocation : Resource.TransientAllocations)
2260     Вызывает Tooltip.AddNameValueTextLine(TEXT("Transient Memory:"), FString::Printf(TEXT("Range: %u, Start: %.3fMb, End: %.3fMb"), Allocation.MemoryRangeIndex, (float)Allocation.OffsetMin / (1024.0f * 1024.0f), (float)Allocation.OffsetMax / (1024.0f * 1024.0f) ) )
2270 Если (Resource.bExtracted)
2272   Вызывает Tooltip.AddTextLine(TEXT("Extracted"), FLinearColor::Red)
2275 Если (Resource.bExternal)
2277   Вызывает Tooltip.AddTextLine(TEXT("External"), FLinearColor::Red)
2280 Если (Resource.bTransientUntracked)
2282   Вызывает Tooltip.AddTextLine(TEXT("Untracked by RDG"), FLinearColor::Red)
```

<a id="sym-589283"></a>

## UE::RenderGraphInsights::FBoundingBox::FBoundingBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 26 · prototype

```
UE::RenderGraphInsights::FBoundingBox::FBoundingBox()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589284"></a>

## UE::RenderGraphInsights::FBoundingBox::FBoundingBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 28 · function

```
UE::RenderGraphInsights::FBoundingBox::FBoundingBox(FVector2D InMin,FVector2D InMax)
```

AST · строки 28–31

```
29 Инициализирует — : Min(InMin) , Max(InMax)
31 Пустое тело функции.
```

<a id="sym-589285"></a>

## UE::RenderGraphInsights::FVisibleItem::FVisibleItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 40 · function

```
UE::RenderGraphInsights::FVisibleItem::FVisibleItem(const FTimingTrackViewport & InViewport,const FPacket & InPacket,uint32 InColor,double InStartTime,double InEndTime,float InDepthY,float InDepthH=1.0f)
```

AST · строки 40–51

```
41 Инициализирует — : Packet(&InPacket) , Name(*InPacket.Name) , StartTime(InStartTime) , EndTime(InEndTime) , DepthY(InDepthY) , DepthH(InDepthH) , Color(InColor)
49 Записывает в SlateX значение InViewport.TimeToSlateUnitsRounded(StartTime)
50 Записывает в SlateW значение InViewport.TimeToSlateUnitsRounded(EndTime) - SlateX
```

<a id="sym-589286"></a>

## UE::RenderGraphInsights::FVisibleItem::Intersects

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 53 · function

```
bool UE::RenderGraphInsights::FVisibleItem::Intersects(float InSlateX,float InDepthY,bool & bOutFilterable) const
```

AST · строки 53–57

```
55 Записывает в bOutFilterable значение true
56 Возвращает InSlateX >= SlateX && InSlateX < (SlateX + SlateW) && InDepthY > DepthY && InDepthY < (DepthY + DepthH)
```

<a id="sym-589287"></a>

## UE::RenderGraphInsights::FVisibleItem::Intersects

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 59 · function

```
bool UE::RenderGraphInsights::FVisibleItem::Intersects(float InSlateX,float InDepthY) const
```

AST · строки 59–63

```
61 Объявляет — bool bFilterable = false;
62 Возвращает Intersects(InSlateX, InDepthY, bFilterable)
```

<a id="sym-589288"></a>

## UE::RenderGraphInsights::FVisibleItem::GetBoundingBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 65 · prototype

```
FBoundingBox UE::RenderGraphInsights::FVisibleItem::GetBoundingBox(const FTimingViewLayout & Layout) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589184)

<a id="sym-589289"></a>

## UE::RenderGraphInsights::FVisibleItem::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 67 · prototype

```
void UE::RenderGraphInsights::FVisibleItem::Draw(FRenderGraphTrackDrawStateBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589185)

<a id="sym-589290"></a>

## UE::RenderGraphInsights::TVisibleItemHelper::TVisibleItemHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 87 · function

```
UE::RenderGraphInsights::TVisibleItemHelper::TVisibleItemHelper(const FTimingTrackViewport & Viewport,const PacketType & InPacket,uint32 InColor,double InStartTime,double InEndTime,float InDepthY,float InDepthH=1.0f)
```

AST · строки 87–89

```
88 Инициализирует — : FVisibleItem(Viewport, InPacket, InColor, InStartTime, InEndTime, InDepthY, InDepthH)
89 Пустое тело функции.
```

<a id="sym-589291"></a>

## UE::RenderGraphInsights::TVisibleItemHelper::GetPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 91 · function

```
const PacketType & UE::RenderGraphInsights::TVisibleItemHelper::GetPacket() const
```

Границы Ctags · строки 91–94

```
93 Возвращает static_cast<const PacketType&>(*Packet)
```

<a id="sym-589292"></a>

## UE::RenderGraphInsights::FVisiblePass::FVisiblePass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 100 · function

```
UE::RenderGraphInsights::FVisiblePass::FVisiblePass(const FTimingTrackViewport & Viewport,const FPassPacket & InPacket,uint32 InColor,double InStartTime,double InEndTime,float InDepthY,float InDepthH=1.0f)
```

AST · строки 100–102

```
101 Инициализирует — : TVisibleItemHelper(Viewport, InPacket, InColor, InStartTime, InEndTime, InDepthY, InDepthH)
102 Пустое тело функции.
```

<a id="sym-589293"></a>

## UE::RenderGraphInsights::FVisiblePass::Intersects

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 104 · function

```
bool UE::RenderGraphInsights::FVisiblePass::Intersects(float InSlateX,float InDepthY,bool & bOutFilterable) const
```

AST · строки 104–113

```
107 Если (InSlateX >= SlateX && InSlateX < (SlateX + SlateW) && InDepthY >= DepthY)
109   Записывает в bOutFilterable значение InDepthY < (DepthY + DepthH)
110   Возвращает true
112 Возвращает false
```

<a id="sym-589294"></a>

## UE::RenderGraphInsights::TVisibleResourceHelper::TVisibleResourceHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 126 · function

```
UE::RenderGraphInsights::TVisibleResourceHelper::TVisibleResourceHelper(const FTimingTrackViewport & Viewport,const PacketType & InPacket,uint32 InColor,double InStartTime,double InEndTime,float InDepthY,float InDepthH=1.0f,uint32 InAllocationIndex=0)
```

AST · строки 126–129

```
127 Инициализирует — : FVisibleItem(Viewport, InPacket, InColor, InStartTime, InEndTime, InDepthY, InDepthH) , AllocationIndex(InAllocationIndex)
129 Пустое тело функции.
```

<a id="sym-589295"></a>

## UE::RenderGraphInsights::TVisibleResourceHelper::GetPacket

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 131 · function

```
const PacketType & UE::RenderGraphInsights::TVisibleResourceHelper::GetPacket() const
```

Границы Ctags · строки 131–134

```
133 Возвращает static_cast<const PacketType&>(*Packet)
```

<a id="sym-589296"></a>

## UE::RenderGraphInsights::FVisibleGraph::FVisibleGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 145 · function

```
UE::RenderGraphInsights::FVisibleGraph::FVisibleGraph(const FTimingTrackViewport & Viewport,const FGraphPacket & InGraph,uint32 InColor,float InDepthH)
```

AST · строки 145–147

```
146 Инициализирует — : TVisibleItemHelper(Viewport, InGraph, InColor, InGraph.StartTime, InGraph.EndTime, 0.0f, InDepthH)
147 Пустое тело функции.
```

<a id="sym-589297"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddScope

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 149 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::AddScope(const FVisibleScope & VisibleScope)
```

[Разбор связанной реализации](symbols-0590.md#sym-589189)

<a id="sym-589298"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddPass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 150 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::AddPass(const FVisiblePass & VisiblePass)
```

[Разбор связанной реализации](symbols-0590.md#sym-589190)

<a id="sym-589299"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddTexture

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 151 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::AddTexture(const FVisibleTexture & VisibleTexture)
```

[Разбор связанной реализации](symbols-0590.md#sym-589191)

<a id="sym-589300"></a>

## UE::RenderGraphInsights::FVisibleGraph::AddBuffer

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 152 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::AddBuffer(const FVisibleBuffer & VisibleBuffer)
```

[Разбор связанной реализации](symbols-0590.md#sym-589192)

<a id="sym-589301"></a>

## UE::RenderGraphInsights::FVisibleGraph::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 154 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::Reset()
```

[Разбор связанной реализации](symbols-0590.md#sym-589188)

<a id="sym-589302"></a>

## UE::RenderGraphInsights::FVisibleGraph::FindItem

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 156 · prototype

```
const FVisibleItem * UE::RenderGraphInsights::FVisibleGraph::FindItem(float InSlateX,float InDepthY) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589193)

<a id="sym-589303"></a>

## UE::RenderGraphInsights::FVisibleGraph::GetVisibleScope

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 158 · function

```
const FVisibleScope & UE::RenderGraphInsights::FVisibleGraph::GetVisibleScope(const FScopePacket & Scope) const
```

Возвращает результат индексирования Scopes значением Scope.VisibleIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Scopes.

Границы Ctags · строки 158–161

```
160 Возвращает Scopes[Scope.VisibleIndex]
```

<a id="sym-589304"></a>

## UE::RenderGraphInsights::FVisibleGraph::GetVisiblePass

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 163 · function

```
const FVisiblePass & UE::RenderGraphInsights::FVisibleGraph::GetVisiblePass(const FPassPacket & Pass) const
```

Возвращает результат индексирования Passes значением Pass.VisibleIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Passes.

Границы Ctags · строки 163–166

```
165 Возвращает Passes[Pass.VisibleIndex]
```

<a id="sym-589305"></a>

## UE::RenderGraphInsights::FVisibleGraph::EnumerateVisibleTextures

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 169 · function

```
void UE::RenderGraphInsights::FVisibleGraph::EnumerateVisibleTextures(const FTexturePacket & Texture,FunctionType Function) const
```

AST · строки 169–175

```
171 Перебор — for (int32 VisibleIndex : Texture.VisibleItems)
173   Вызывает Function(Textures[VisibleIndex])
```

<a id="sym-589306"></a>

## UE::RenderGraphInsights::FVisibleGraph::EnumerateVisibleBuffers

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 178 · function

```
void UE::RenderGraphInsights::FVisibleGraph::EnumerateVisibleBuffers(const FBufferPacket & Buffer,FunctionType Function) const
```

AST · строки 178–184

```
180 Перебор — for (int32 VisibleIndex : Buffer.VisibleItems)
182   Вызывает Function(Buffers[VisibleIndex])
```

<a id="sym-589307"></a>

## UE::RenderGraphInsights::FVisibleGraph::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 186 · prototype

```
void UE::RenderGraphInsights::FVisibleGraph::Draw(FRenderGraphTrackDrawStateBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589194)

<a id="sym-589308"></a>

## UE::RenderGraphInsights::FVisibleGraph::IsCulled

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 188 · function

```
bool UE::RenderGraphInsights::FVisibleGraph::IsCulled() const
```

Возвращает результат Passes.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает Passes.IsEmpty()
```

<a id="sym-589309"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::FRenderGraphTrack

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 209 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrack::FRenderGraphTrack(const FRenderGraphTimingViewSession & InSharedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-589310"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 212 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::Reset()
```

[Разбор связанной реализации](symbols-0590.md#sym-589200)

Комментарий исходника

```
~ Begin FBaseTimingTrack interface
```

<a id="sym-589311"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PreUpdate

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 213 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::PreUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589201)

<a id="sym-589312"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Update

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 214 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::Update(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589202)

<a id="sym-589313"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PostUpdate

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 215 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::PostUpdate(const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589203)

<a id="sym-589314"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::Draw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 216 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::Draw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589204)

<a id="sym-589315"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::PostDraw

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 217 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::PostDraw(const ITimingTrackDrawContext & Context) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589206)

<a id="sym-589316"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::DrawEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 218 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::DrawEvent(const ITimingTrackDrawContext & Context,const ITimingEvent & InTimingEvent,EDrawEventMode InDrawMode) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589223)

<a id="sym-589317"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 219 · prototype

```
const TSharedPtr<const ITimingEvent> UE::RenderGraphInsights::FRenderGraphTrack::GetEvent(float InPosX,float InPosY,const FTimingTrackViewport & Viewport) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589224)

<a id="sym-589318"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetFilterByEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 220 · prototype

```
TSharedPtr<ITimingEventFilter> UE::RenderGraphInsights::FRenderGraphTrack::GetFilterByEvent(const TSharedPtr<const ITimingEvent> InTimingEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589225)

<a id="sym-589319"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 221 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildContextMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0590.md#sym-589226)

<a id="sym-589320"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 222 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & HoveredTimingEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589281)

<a id="sym-589321"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 228 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildDrawState(FRenderGraphTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589207)

<a id="sym-589322"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 229 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrack::BuildFilteredDrawState(FRenderGraphTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589218)

<a id="sym-589323"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::AddVisibleGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 231 · function

```
FVisibleGraph & UE::RenderGraphInsights::FRenderGraphTrack::AddVisibleGraph(const FTimingTrackViewport & Viewport,const FGraphPacket & Graph,uint32 Color)
```

Границы Ctags · строки 231–245

```
233 Объявляет — const uint32 VisibleIndex = VisibleGraphs.Num();
234 Объявляет — FVisibleGraph& VisibleGraph = VisibleGraphs.Emplace_GetRef(Viewport, Graph, Color, 1.0f);
235 Вызывает check(VisibleGraph.GetPacket().VisibleIndex == kInvalidVisibleIndex)
236 Записывает в VisibleGraph.GetPacket().VisibleIndex значение VisibleIndex
237 Записывает в VisibleGraph.Index значение VisibleIndex
239 Перебор — for (uint64 ByteOffset : Graph.TransientMemoryRangeByteOffsets)
241   Вызывает VisibleGraph.TransientMemoryRangeDepthOffsets.Emplace(FMath::CeilToFloat(TransientByteOffsetToDepth(ByteOffset)))
244 Возвращает VisibleGraph
```

<a id="sym-589324"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetVisibleGraph

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 247 · function

```
const FVisibleGraph * UE::RenderGraphInsights::FRenderGraphTrack::GetVisibleGraph(const FGraphPacket & Packet) const
```

AST · строки 247–254

```
249 Если (Packet.VisibleIndex != kInvalidVisibleIndex)
251   Возвращает &VisibleGraphs[Packet.VisibleIndex]
253 Возвращает nullptr
```

<a id="sym-589325"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepth

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 256 · prototype

```
float UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepth(uint64 ByteOffset) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589198)

<a id="sym-589326"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepthAligned

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 257 · prototype

```
float UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToDepthAligned(uint64 ByteOffset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-589327"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToSlateY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 258 · prototype

```
float UE::RenderGraphInsights::FRenderGraphTrack::TransientByteOffsetToSlateY(const FTimingViewLayout & Layout,uint64 ByteOffset) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589199)

<a id="sym-589328"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetTextureColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 278 · prototype

```
uint32 UE::RenderGraphInsights::FRenderGraphTrack::GetTextureColor(const FTexturePacket & Texture,uint64 MaxSizeInBytes) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589196)

<a id="sym-589329"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::GetBufferColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 279 · prototype

```
uint32 UE::RenderGraphInsights::FRenderGraphTrack::GetBufferColor(const FBufferPacket & Buffer,uint64 MaxSizeInBytes) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589197)

<a id="sym-589330"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowTextures

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 281 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowTextures() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Textures. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Textures)
```

<a id="sym-589331"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowBuffers

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 282 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowBuffers() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Buffers)
```

<a id="sym-589332"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowTransient

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 283 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowTransient() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Transient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Transient)
```

<a id="sym-589333"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowExternal

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 284 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowExternal() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::External. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::External)
```

<a id="sym-589334"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowInternal

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 285 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowInternal() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Internal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Internal)
```

<a id="sym-589335"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowExtracted

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 286 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowExtracted() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Extracted. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Extracted)
```

<a id="sym-589336"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowPooled

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 287 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowPooled() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Pooled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Pooled)
```

<a id="sym-589337"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::ShowTracked

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 288 · function

```
bool UE::RenderGraphInsights::FRenderGraphTrack::ShowTracked() const
```

Возвращает результат EnumHasAnyFlags с аргументами ResourceShow, EResourceShow::Tracked. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает EnumHasAnyFlags(ResourceShow, EResourceShow::Tracked)
```

<a id="sym-589338"></a>

## UE::RenderGraphInsights::FRenderGraphTrack::FRIEND_ENUM_CLASS_FLAGS

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 302 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrack::FRIEND_ENUM_CLASS_FLAGS(FRenderGraphTrack::EResourceShow)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-589339"></a>

## UE::RenderGraphInsights::ENUM_CLASS_FLAGS

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrack.h, строка 353 · prototype

```
UE::RenderGraphInsights::ENUM_CLASS_FLAGS(FRenderGraphTrack::EResourceShow)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-589340"></a>

## UE::RenderGraphInsights::ConvertToLinearColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 22 · function

```
FLinearColor UE::RenderGraphInsights::ConvertToLinearColor(uint32 InColor)
```

AST · строки 22–30

```
24 Объявляет — FLinearColor LinearColor;
25 Записывает в LinearColor.R значение ((InColor >> 16) & 0xFF) / 255.0f
26 Записывает в LinearColor.G значение ((InColor >> 8) & 0xFF) / 255.0f
27 Записывает в LinearColor.B значение ((InColor) & 0xFF) / 255.0f
28 Записывает в LinearColor.A значение ((InColor >> 24) & 0xFF) / 255.0f
29 Возвращает LinearColor
```

<a id="sym-589341"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 32 · function

```
UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder(FRenderGraphTrackDrawState & InState,const FTimingTrackViewport & InViewport)
```

AST · строки 32–38

```
33 Инициализирует — : DrawState(InState) , Viewport(InViewport) , EventFont(FCoreStyle::GetDefaultFontStyle("Regular", 8))
37 Вызывает DrawState.Reset()
```

<a id="sym-589342"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AppendDurationToEventName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 40 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AppendDurationToEventName(FString & InOutEventName,const double InDuration)
```

AST · строки 40–45

```
42 Обновляет InOutEventName операцией += с TEXT(" (")
43 Обновляет InOutEventName операцией += с UE::Insights::FormatTimeAuto(InDuration)
44 Обновляет InOutEventName операцией += с TEXT(")")
```

<a id="sym-589343"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 47 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double EventStartTime,double EventEndTime,uint32 EventDepth,const TCHAR * EventName,uint64 EventType,uint32 EventColor)
```

AST · строки 47–66

```
49 Если (EventColor == 0)
51   Записывает в EventColor значение FTimingEvent::ComputeEventColor(EventName)
54 Вызывает AddEvent(EventStartTime, EventEndTime, EventDepth, EventColor, [EventName, EventType, EventStartTime, EventEndTime](float Width) { FString Name = EventName; if (Width > Name.Len() * 4.0f + 32.0f) { AppendDurationToEventName(Name, EventEndTime - EventStartTime); } return Name; })
```

<a id="sym-589344"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent::__anon74c7f23a0102

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 56 · function

```
UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent::__anon74c7f23a0102(float Width)
```

Лямбда AST · строки 56–65

```
55 Захват лямбды — [EventName, EventType, EventStartTime, EventEndTime]
57 Объявляет — FString Name = EventName;
59 Если (Width > Name.Len() * 4.0f + 32.0f)
61   Вызывает AppendDurationToEventName(Name, EventEndTime - EventStartTime)
64 Возвращает Name
```

<a id="sym-589345"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 68 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double EventStartTime,double EventEndTime,uint32 EventDepth,uint32 EventColor,GetEventNameCallback GetEventNameCallback)
```

AST · строки 68–208

```
70 Объявляет — float EventX1 = Viewport.TimeToSlateUnitsRounded(EventStartTime);
71 Если (EventX1 > Viewport.GetWidth())
73   Завершает вызов без значения
76 Объявляет — const double RestrictedEndTime = Viewport.RestrictEndTime(EventEndTime);
77 Объявляет — float EventX2 = Viewport.TimeToSlateUnitsRounded(RestrictedEndTime);
78 Если (EventX2 < 0)
80   Завершает вызов без значения
84 Если (EventX1 == EventX2)
86   Записывает в EventX2 значение EventX1 + 1.0f
89 Объявляет — const int32 Depth = static_cast<int32>(EventDepth);
90 Записывает в MaxDepthCached значение FMath::Max(MaxDepthCached, Depth)
93 Если (LastBox.Num() <= Depth)
95   Вызывает LastBox.AddDefaulted(Depth + 1 - LastBox.Num())
99 Цикл с условием — while (LastEventX2.Num() <= Depth)
101   Вызывает LastEventX2.Add(-1.0f)
106 Объявляет — const float MinX = -2.0f;
107 Если (EventX1 < MinX)
109   Записывает в EventX1 значение MinX
113 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
114 Если (EventX2 > MaxX)
116   Записывает в EventX2 значение MaxX
119 Объявляет — const float EventW = EventX2 - EventX1;
122 Если (EventW == 1.0f && EventX1 == LastEventX2[Depth] - 1.0f)
125   Завершает вызов без значения
128 Объявляет — const FLinearColor EventColorFill = ConvertToLinearColor(EventColor);
131 Записывает в LastEventX2[Depth] значение EventX2
133 Если (EventW > 2.0f)
135   Объявляет — FBoxData& Box = LastBox[Depth];
136   Если (Box.X1 < Box.X2)
138     Вызывает FlushBox(Box, Depth)
139     Вызывает Box.Reset()
143   Вызывает DrawState.InsideBoxes.AddUninitialized()
144   Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& InsideBox = DrawState.InsideBoxes.Last();
145   Записывает в InsideBox.DepthY значение Depth
146   Записывает в InsideBox.DepthH значение 1.0f
147   Записывает в InsideBox.X значение EventX1 + 1.0f
148   Записывает в InsideBox.W значение EventW - 2.0f
149   Записывает в InsideBox.Color значение EventColorFill
152   Вызывает DrawState.Borders.AddUninitialized()
153   Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& BorderBox = DrawState.Borders.Last();
154   Записывает в BorderBox.DepthY значение Depth
155   Записывает в BorderBox.DepthH значение 1.0f
156   Записывает в BorderBox.X значение EventX1
157   Записывает в BorderBox.W значение EventW
158   Записывает в BorderBox.Color значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
160 Иначе
162   Объявляет — FBoxData& Box = LastBox[Depth];
166   Если (EventColor == Box.Color && // same color EventX1 <= Box.X2)
170     Записывает в Box.X2 значение EventX2
172   Иначе
175     Если (Box.X1 < Box.X2)
177       Вызывает FlushBox(Box, Depth)
181     Записывает в Box.X1 значение EventX1
182     Записывает в Box.X2 значение EventX2
183     Записывает в Box.Color значение EventColor
184     Записывает в Box.LinearColor значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
188 Если (EventW > 8.0f)
190   Объявляет — const FString Name = GetEventNameCallback(EventW);
192   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
193   Объявляет — const int32 LastWholeCharacterIndex = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(Name, EventFont, FMath::RoundToInt(EventW - 2.0f));
195   Если (LastWholeCharacterIndex >= 0)
197     Объявляет — const bool bIsDarkColor = (EventColorFill.GetLuminance() < 0.4f);
199     Вызывает DrawState.Texts.AddDefaulted()
200     Объявляет — FRenderGraphTrackDrawState::FTextPrimitive& DrawText = DrawState.Texts.Last();
201     Записывает в DrawText.Depth значение Depth
202     Записывает в DrawText.X значение EventX1 + 2.0f
203     Записывает в DrawText.Text значение Name.Left(LastWholeCharacterIndex + 1)
204     Записывает в DrawText.bWhite значение bIsDarkColor
205     Записывает в DrawText.Color значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
```

<a id="sym-589346"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 210 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double EventStartTime,double EventEndTime,float EventDepthY,float EventDepthH,uint32 EventColor,GetEventNameCallback GetEventNameCallback)
```

AST · строки 210–304

```
212 Объявляет — float EventX1 = Viewport.TimeToSlateUnitsRounded(EventStartTime);
213 Если (EventX1 > Viewport.GetWidth())
215   Завершает вызов без значения
218 Объявляет — const double RestrictedEndTime = Viewport.RestrictEndTime(EventEndTime);
219 Объявляет — float EventX2 = Viewport.TimeToSlateUnitsRounded(RestrictedEndTime);
220 Если (EventX2 < 0)
222   Завершает вызов без значения
226 Если (EventX1 == EventX2)
228   Записывает в EventX2 значение EventX1 + 1.0f
231 Записывает в MaxDepth значение FMath::Max<int32>(MaxDepth, FMath::CeilToFloat(EventDepthY + EventDepthH))
235 Объявляет — const float MinX = -2.0f;
236 Если (EventX1 < MinX)
238   Записывает в EventX1 значение MinX
242 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
243 Если (EventX2 > MaxX)
245   Записывает в EventX2 значение MaxX
248 Объявляет — const float EventW = EventX2 - EventX1;
249 Объявляет — const FLinearColor EventColorFill = ConvertToLinearColor(EventColor);
251 Если (EventW > 0.0f)
253   Вызывает DrawState.Boxes.AddUninitialized()
254   Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& DrawBox = DrawState.Boxes.Last();
255   Записывает в DrawBox.X значение EventX1
256   Записывает в DrawBox.W значение EventW
257   Записывает в DrawBox.DepthY значение EventDepthY
258   Записывает в DrawBox.DepthH значение EventDepthH
259   Записывает в DrawBox.Color значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
262   Вызывает DrawState.InsideBoxes.AddUninitialized()
263   Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& InsideBox = DrawState.InsideBoxes.Last();
264   Записывает в InsideBox.X значение EventX1 + 1.0f
265   Записывает в InsideBox.W значение EventW - 2.0f
266   Записывает в InsideBox.DepthY значение EventDepthY
267   Записывает в InsideBox.DepthH значение EventDepthH
268   Записывает в InsideBox.Color значение EventColorFill
271   Вызывает DrawState.Borders.AddUninitialized()
272   Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& BorderBox = DrawState.Borders.Last();
273   Записывает в BorderBox.X значение EventX1
274   Записывает в BorderBox.W значение EventW
275   Записывает в BorderBox.DepthY значение EventDepthY
276   Записывает в BorderBox.DepthH значение EventDepthH
277   Записывает в BorderBox.Color значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
281 Если (EventW > 8.0f && EventDepthH >= 1.0f)
283   Объявляет — const FString Name = GetEventNameCallback(EventW);
285   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
286   Объявляет — const int32 LastWholeCharacterIndex = FontMeasureService->FindLastWholeCharacterIndexBeforeOffset(Name, EventFont, FMath::RoundToInt(EventW - 2.0f));
288   Если (LastWholeCharacterIndex >= 0)
293     Объявляет — const bool bIsDarkColor = (EventColorFill.GetLuminance() < 0.4f);
295     Вызывает DrawState.Texts.AddDefaulted()
296     Объявляет — FRenderGraphTrackDrawState::FTextPrimitive& DrawText = DrawState.Texts.Last();
297     Записывает в DrawText.X значение EventX1 + 2.0f
298     Записывает в DrawText.Depth значение EventDepthY
299     Записывает в DrawText.Text значение Name.Left(LastWholeCharacterIndex + 1)
300     Записывает в DrawText.bWhite значение bIsDarkColor
301     Записывает в DrawText.Color значение FLinearColor(EventColorFill.R * kBorderColorFactor, EventColorFill.G * kBorderColorFactor, EventColorFill.B * kBorderColorFactor, EventColorFill.A)
```

<a id="sym-589347"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FlushBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 306 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

AST · строки 306–315

```
308 Вызывает DrawState.Boxes.AddUninitialized()
309 Объявляет — FRenderGraphTrackDrawState::FBoxPrimitive& DrawBox = DrawState.Boxes.Last();
310 Записывает в DrawBox.DepthY значение Depth
311 Записывает в DrawBox.DepthH значение 1.0f
312 Записывает в DrawBox.X значение Box.X1
313 Записывает в DrawBox.W значение Box.X2 - Box.X1
314 Записывает в DrawBox.Color значение Box.LinearColor
```

<a id="sym-589348"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::Flush

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 317 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::Flush()
```

AST · строки 317–327

```
319 Цикл — for (int32 Depth = 0; Depth <= MaxDepthCached; ++Depth)
321   Объявляет — const FBoxData& Box = LastBox[Depth];
322   Если (Box.X1 < Box.X2)
324     Вызывает FlushBox(Box, Depth)
```

<a id="sym-589349"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 329 · function

```
UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper(const ITimingTrackDrawContext & Context)
```

AST · строки 329–342

```
330 Инициализирует — : DrawContext(Context.GetDrawContext()) , Viewport(Context.GetViewport()) , ParentHelper(Context.GetHelper()) , WhiteBrush(ParentHelper.GetWhiteBrush()) , EventBorderBrush(ParentHelper.GetEventBorderBrush()) , HoveredEventBorderBrush(ParentHelper.GetHoveredEventBorderBrush()) , SelectedEventBorderBrush(ParentHelper.GetSelectedEventBorderBrush()) , ValidAreaColor(ParentHelper.GetValidAreaColor()) , InvalidAreaColor(ParentHelper.GetInvalidAreaColor()) , EdgeColor(ParentHelper.GetEdgeColor()) , EventFont(ParentHelper.GetEventFont()) , ReservedLayerId(ParentHelper.GetFirstLayerId())
342 Пустое тело функции.
```

<a id="sym-589350"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawEvents

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 344 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawEvents(const FRenderGraphTrackDrawState & DrawState,const FBaseTimingTrack & Track) const
```

AST · строки 344–409

```
346 Объявляет — const float TrackH = Track.GetHeight();
347 Если (TrackH > 0.0f)
349   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
351   Объявляет — float TopLaneY = Track.GetPosY() + Layout.TimelineDY + 1.0f;
355   Объявляет — const int32 EventFillLayerId = ReservedLayerId + int32(EDrawLayer::EventFill);
357   Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
359     Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY);
360     Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH);
361     Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, H, WhiteBrush, Box.Color)
366   Если (Layout.EventH > 2.0f)
368     Объявляет — const int32 EventFillLayerId = ReservedLayerId + int32(EDrawLayer::EventFill);
370     Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
372       Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY) + 1.0f;
373       Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH) - 2.0f;
374       Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, H, WhiteBrush, Box.Color)
380   Объявляет — const int32 EventBorderLayerId = ReservedLayerId + int32(EDrawLayer::EventBorder);
382   Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
384     Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY);
385     Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH);
386     Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, H, WhiteBrush, Box.Color)
391   Если (Layout.EventH > 10.0f)
393     Объявляет — const int32 EventTextLayerId = ReservedLayerId + int32(EDrawLayer::EventText);
394     Перебор — for (const FRenderGraphTrackDrawState::FTextPrimitive& Text : DrawState.Texts)
396       Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Text.Depth) + 1.0f;
397       Вызывает DrawContext.DrawText(EventTextLayerId, Text.X, Y, Text.Text, EventFont, Text.bWhite ? FLinearColor::White : FLinearColor::Black)
402   Объявляет — const EDrawLayer SplineLayer = EDrawLayer::Foreground;
403   Перебор — for (const FSplinePrimitive& Spline : DrawState.Splines)
405     Вызывает DrawSpline(Track, Spline, SplineLayer)
```

<a id="sym-589351"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawFadedEvents

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 411 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawFadedEvents(const FRenderGraphTrackDrawState & DrawState,const FBaseTimingTrack & Track,const float Opacity) const
```

AST · строки 411–472

```
413 Объявляет — const float TrackH = Track.GetHeight();
414 Если (TrackH > 0.0f)
416   Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
418   Объявляет — float TopLaneY = Track.GetPosY() + Layout.TimelineDY + 1.0f;
422   Объявляет — const int32 EventFillLayerId = ReservedLayerId + int32(EDrawLayer::EventFill);
424   Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.Boxes)
426     Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY);
427     Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH);
428     Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, H, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
433   Если (Layout.EventH > 2.0f)
435     Объявляет — const int32 EventFillLayerId = ReservedLayerId + int32(EDrawLayer::EventFill);
437     Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.InsideBoxes)
439       Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY) + 1.0f;
440       Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH) - 2.0f;
441       Вызывает DrawContext.DrawBox(EventFillLayerId, Box.X, Y, Box.W, H, WhiteBrush, Box.Color.CopyWithNewOpacity(Opacity))
447   Объявляет — const int32 EventBorderLayerId = ReservedLayerId + int32(EDrawLayer::EventBorder);
449   Перебор — for (const FRenderGraphTrackDrawState::FBoxPrimitive& Box : DrawState.Borders)
451     Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Box.DepthY);
452     Объявляет — const float H = GetLaneHeight(Layout, Box.DepthH);
453     Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 0.0f, Box.Color.CopyWithNewOpacity(Opacity), 1.0f);
454     Вызывает DrawContext.DrawBox(EventBorderLayerId, Box.X, Y, Box.W, H, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
459   Если (Layout.EventH > 10.0f)
461     Объявляет — const FLinearColor WhiteColor(1.0f, 1.0f, 1.0f, Opacity);
462     Объявляет — const FLinearColor BlackColor(0.0f, 0.0f, 0.0f, Opacity);
464     Объявляет — const int32 EventTextLayerId = ReservedLayerId + int32(EDrawLayer::EventText);
465     Перебор — for (const FRenderGraphTrackDrawState::FTextPrimitive& Text : DrawState.Texts)
467       Объявляет — const float Y = GetLaneY(TopLaneY, Layout, Text.Depth) + 1.0f;
468       Вызывает DrawContext.DrawText(EventTextLayerId, Text.X, Y, Text.Text, EventFont, Text.bWhite ? WhiteColor : BlackColor)
```

<a id="sym-589352"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTimingEventHighlight

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 474 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTimingEventHighlight(const FBaseTimingTrack & Track,double StartTime,double EndTime,float DepthY,float DepthH,EDrawEventMode Mode) const
```

AST · строки 474–540

```
476 Объявляет — float EventX1 = Viewport.TimeToSlateUnitsRounded(StartTime);
477 Если (EventX1 > Viewport.GetWidth())
479   Завершает вызов без значения
482 Записывает в EndTime значение Viewport.RestrictEndTime(EndTime)
483 Объявляет — float EventX2 = Viewport.TimeToSlateUnitsRounded(EndTime);
484 Если (EventX2 < 0)
486   Завершает вызов без значения
490 Если (EventX1 == EventX2)
492   Записывает в EventX2 значение EventX1 + 1.0f
496 Объявляет — const float MinX = -2.0f;
497 Если (EventX1 < MinX)
499   Записывает в EventX1 значение MinX
503 Объявляет — const float MaxX = Viewport.GetWidth() + 2.0f;
504 Если (EventX2 > MaxX)
506   Записывает в EventX2 значение MaxX
509 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
511 Объявляет — const float EventW = EventX2 - EventX1;
512 Объявляет — const float EventY = Track.GetPosY() + GetLaneY(Layout, DepthY);
513 Объявляет — const float EventH = GetLaneHeight(Layout, DepthH);
515 Объявляет — const int32 LayerId = ReservedLayerId + int32(EDrawLayer::EventHighlight);
517 Объявляет — constexpr float BorderOffset = 2.0f;
519 Если (Mode == EDrawEventMode::Hovered)
521   Объявляет — const FLinearColor Color(1.0f, 1.0f, 0.0f, 1.0f);
524   Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
525   Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, EventH + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
527 Иначе
530   Объявляет — const double Time = static_cast<double>(FPlatformTime::Cycles64()) * FPlatformTime::GetSecondsPerCycle64();
531   Объявляет — float S = FMath::Sin(2.0 * Time);
532   Записывает в S значение S * S
533   Объявляет — const float Blue = (Mode == EDrawEventMode::SelectedAndHovered) ? 0.0f : S;
534   Объявляет — const FLinearColor Color(S, S, Blue, 1.0f);
537   Объявляет — FSlateRoundedBoxBrush Brush(FLinearColor(0.0f, 0.0f, 0.0f, 0.0f), 2.0f, Color, 2.0f);
538   Вызывает DrawContext.DrawBox(LayerId, EventX1 - BorderOffset, EventY - BorderOffset, EventW + 2 * BorderOffset, EventH + 2 * BorderOffset, &Brush, FLinearColor(0.0f, 0.0f, 0.0f, 0.0f))
```

<a id="sym-589353"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 542 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track) const
```

AST · строки 542–548

```
544 Объявляет — const int32 HeaderLayerId = ReservedLayerId + int32(EDrawLayer::HeaderBackground);
545 Объявляет — const int32 HeaderTextLayerId = ReservedLayerId + int32(EDrawLayer::HeaderText);
547 Вызывает DrawTrackHeader(Track, HeaderLayerId, HeaderTextLayerId)
```

<a id="sym-589354"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 550 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track,const int32 HeaderLayerId,const int32 HeaderTextLayerId) const
```

AST · строки 550–597

```
552 Объявляет — const float TrackY = Track.GetPosY();
553 Объявляет — const float TrackH = Track.GetHeight();
555 Если (TrackH > 0.0f)
558   Вызывает DrawContext.DrawBox(HeaderLayerId, 0.0f, TrackY, Viewport.GetWidth(), 1.0f, WhiteBrush, EdgeColor)
561   Если (TrackH > 4.0f)
563     Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
564     Объявляет — float TextWidth = FontMeasureService->Measure(Track.GetName(), EventFont).X;
566     Объявляет — constexpr float PinWidth = 8.0f;
567     Если (Track.IsSelected())
569       Обновляет TextWidth операцией += с PinWidth
572     Объявляет — const float HeaderX = 0.0f;
573     Объявляет — const float HeaderW = TextWidth + 4.0f;
575     Объявляет — const float HeaderY = TrackY + 1.0f;
576     Объявляет — const float HeaderH = FMath::Min(12.0f, Track.GetHeight() - 1.0f);
578     Если (HeaderH > 0)
580       Вызывает DrawContext.DrawBox(HeaderLayerId, HeaderX, HeaderY, HeaderW, HeaderH, WhiteBrush, EdgeColor)
582       Объявляет — const FLinearColor TextColor = GetTrackNameTextColor(Track);
584       Объявляет — float TextX = HeaderX + 2.0f;
585       Объявляет — const float TextY = HeaderY + HeaderH / 2.0f - 7.0f;
587       Если (Track.IsSelected())
589         Вызывает DrawContext.DrawText(HeaderTextLayerId, TextX, TextY, TEXT("\u25CA"), EventFont, TextColor)
590         Обновляет TextX операцией += с PinWidth
593       Вызывает DrawContext.DrawText(HeaderTextLayerId, TextX, TextY, Track.GetName(), EventFont, TextColor)
```

<a id="sym-589355"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawSpline

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 599 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawSpline(const FBaseTimingTrack & Track,const FSplinePrimitive & Spline,EDrawLayer Layer) const
```

AST · строки 599–630

```
601 Объявляет — const float ViewportWidth = Viewport.GetWidth();
603 Объявляет — const float Guardband = 1024.0f;
604 Объявляет — float StartX = FMath::Max(Spline.Start.X , -Guardband);
605 Объявляет — float EndX = FMath::Min(Spline.Start.X + Spline.End.X, Guardband + ViewportWidth);
606 Объявляет — const float Width = EndX - StartX;
608 Если (StartX > ViewportWidth || EndX < 0.0f)
610   Завершает вызов без значения
613 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
615 Объявляет — const float TopLaneY = Track.GetPosY() + Layout.TimelineDY + 1.0f;
616 Объявляет — const float StartY = GetLaneY(TopLaneY, Layout, Spline.Start.Y);
617 Объявляет — const float EndY = GetChildLaneY(Layout, Spline.End.Y);
619 Вызывает DrawContext.DrawSpline( ReservedLayerId + int32(Layer), StartX, StartY, FVector2D::ZeroVector, Spline.StartDir, FVector2D(Width, EndY), Spline.EndDir, Spline.Thickness, Spline.Tint )
```

<a id="sym-589356"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 632 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawBox(const FBaseTimingTrack & Track,float SlateX,float DepthY,float SlateW,float DepthH,FLinearColor Color,EDrawLayer Layer) const
```

AST · строки 632–652

```
634 Объявляет — const float ViewportWidth = Viewport.GetWidth();
636 Объявляет — const float Guardband = 1024.0f;
637 Объявляет — const float SlateMinX = FMath::Max(SlateX , -Guardband);
638 Объявляет — const float SlateMaxX = FMath::Min(SlateX + SlateW, Guardband + ViewportWidth);
639 Записывает в SlateW значение SlateMaxX - SlateMinX
641 Если (SlateMinX > ViewportWidth || SlateMaxX < 0.0f)
643   Завершает вызов без значения
646 Объявляет — const FTimingViewLayout& Layout = Viewport.GetLayout();
648 Объявляет — const float SlateY = GetLaneY(Layout, DepthY) + Track.GetPosY();
649 Объявляет — const float SlateH = GetLaneHeight(Layout, DepthH);
651 Вызывает DrawContext.DrawBox(ReservedLayerId + int32(Layer), SlateMinX, SlateY, SlateW, SlateH, WhiteBrush, Color)
```

<a id="sym-589357"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetTrackNameTextColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.cpp, строка 654 · function

```
FLinearColor UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetTrackNameTextColor(const FBaseTimingTrack & Track) const
```

AST · строки 654–659

```
656 Возвращает Track.IsHovered() ? FLinearColor(1.0f, 1.0f, 0.0f, 1.0f) : Track.IsSelected() ? FLinearColor(1.0f, 1.0f, 0.5f, 1.0f) : FLinearColor(1.0f, 1.0f, 1.0f, 1.0f)
```

<a id="sym-589358"></a>

## UE::RenderGraphInsights::GetChildLaneY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 22 · function

```
float UE::RenderGraphInsights::GetChildLaneY(const FTimingViewLayout & Layout,float DepthY)
```

AST · строки 22–25

```
24 Возвращает (Layout.EventH + Layout.EventDY) * DepthY
```

<a id="sym-589359"></a>

## UE::RenderGraphInsights::GetLaneY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 27 · function

```
float UE::RenderGraphInsights::GetLaneY(float TopLaneY,const FTimingViewLayout & Layout,float DepthY)
```

AST · строки 27–30

```
29 Возвращает TopLaneY + GetChildLaneY(Layout, DepthY)
```

<a id="sym-589360"></a>

## UE::RenderGraphInsights::GetLaneY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 32 · function

```
float UE::RenderGraphInsights::GetLaneY(const FTimingViewLayout & Layout,float DepthY)
```

Возвращает результат GetLaneY с аргументами Layout.TimelineDY + 1.0f, Layout, DepthY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает GetLaneY(Layout.TimelineDY + 1.0f, Layout, DepthY)
```

<a id="sym-589361"></a>

## UE::RenderGraphInsights::GetLaneHeight

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 37 · function

```
float UE::RenderGraphInsights::GetLaneHeight(const FTimingViewLayout & Layout,float DepthH)
```

AST · строки 37–40

```
39 Возвращает Layout.EventH * DepthH + Layout.EventDY * (FMath::CeilToFloat(DepthH) - 1)
```

<a id="sym-589362"></a>

## UE::RenderGraphInsights::GetDepthFromLaneY

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 42 · function

```
float UE::RenderGraphInsights::GetDepthFromLaneY(const FTimingViewLayout & Layout,float Y)
```

AST · строки 42–45

```
44 Возвращает (Y - 1.0f - Layout.TimelineDY) / (Layout.EventH + Layout.EventDY)
```

<a id="sym-589363"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawState::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 93 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawState::Reset()
```

AST · строки 93–100

```
95 Вызывает Boxes.Reset()
96 Вызывает InsideBoxes.Reset()
97 Вызывает Borders.Reset()
98 Вызывает Texts.Reset()
99 Вызывает Splines.Reset()
```

<a id="sym-589364"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FBoxData::Reset

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 119 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FBoxData::Reset()
```

AST · строки 119–119

```
119 Записывает в X1 значение 0.0f
119 Записывает в X2 значение 0.0f
119 Записывает в Color значение 0
```

<a id="sym-589365"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 123 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder(FRenderGraphTrackDrawState & InState,const FTimingTrackViewport & InViewport)
```

[Разбор связанной реализации](symbols-0590.md#sym-589341)

<a id="sym-589366"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 125 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FRenderGraphTrackDrawStateBuilder(const FRenderGraphTrackDrawStateBuilder &)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-589367"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::operator =

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 126 · prototype

```
FRenderGraphTrackDrawStateBuilder & UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::operator =(const FRenderGraphTrackDrawStateBuilder &)
```

Явное объявление · строки 126–126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-589368"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::GetViewport

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 128 · function

```
const FTimingTrackViewport & UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::GetViewport() const
```

Границы Ctags · строки 128–128

```
128 Возвращает Viewport
```

<a id="sym-589369"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 132 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,const TCHAR * InEventName,uint64 InEventType=0,uint32 InEventColor=0)
```

[Разбор связанной реализации](symbols-0590.md#sym-589343)

<a id="sym-589370"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 133 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,uint32 InEventDepth,uint32 InEventColor,GetEventNameCallback InGetEventNameCallback)
```

[Разбор связанной реализации](symbols-0590.md#sym-589345)

<a id="sym-589371"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 134 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddEvent(double InEventStartTime,double InEventEndTime,float InEventDepthY,float InEventDepthH,uint32 InEventColor,GetEventNameCallback InGetEventNameCallback)
```

[Разбор связанной реализации](symbols-0590.md#sym-589346)

<a id="sym-589372"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::Flush

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 135 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::Flush()
```

[Разбор связанной реализации](symbols-0590.md#sym-589348)

<a id="sym-589373"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddSpline

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 137 · function

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AddSpline(const FSplinePrimitive & Spline)
```

Передаёт управление DrawState.Splines.Add с аргументами Spline. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает DrawState.Splines.Add(Spline)
```

<a id="sym-589374"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::GetMaxDepth

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 142 · function

```
int32 UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::GetMaxDepth() const
```

Возвращает результат FMath::Max с аргументами MaxDepth, MaxDepthCached. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает FMath::Max(MaxDepth, MaxDepthCached)
```

<a id="sym-589375"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FlushBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 145 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::FlushBox(const FBoxData & Box,const int32 Depth)
```

[Разбор связанной реализации](symbols-0590.md#sym-589347)

<a id="sym-589376"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AppendDurationToEventName

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 147 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawStateBuilder::AppendDurationToEventName(FString & InOutEventName,const double InDuration)
```

[Разбор связанной реализации](symbols-0590.md#sym-589342)

<a id="sym-589377"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 164 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper(const ITimingTrackDrawContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589349)

<a id="sym-589378"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 166 · prototype

```
UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::FRenderGraphTrackDrawHelper(const FRenderGraphTrackDrawHelper &)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-589379"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::operator =

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 167 · prototype

```
FRenderGraphTrackDrawHelper & UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::operator =(const FRenderGraphTrackDrawHelper &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-589380"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetDrawContext

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 169 · function

```
const FDrawContext & UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetDrawContext() const
```

Границы Ctags · строки 169–169

```
169 Возвращает DrawContext
```

<a id="sym-589381"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetViewport

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 170 · function

```
const FTimingTrackViewport & UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetViewport() const
```

Границы Ctags · строки 170–170

```
170 Возвращает Viewport
```

<a id="sym-589382"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawEvents

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 172 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawEvents(const FRenderGraphTrackDrawState & DrawState,const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589350)

<a id="sym-589383"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawFadedEvents

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 173 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawFadedEvents(const FRenderGraphTrackDrawState & DrawState,const FBaseTimingTrack & Track,const float Opacity=0.1f) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589351)

<a id="sym-589384"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTimingEventHighlight

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 175 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTimingEventHighlight(const FBaseTimingTrack & Track,double StartTime,double EndTime,float DepthY,float DepthH,EDrawEventMode Mode) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589352)

<a id="sym-589385"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 177 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589353)

<a id="sym-589386"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 178 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawTrackHeader(const FBaseTimingTrack & Track,const int32 HeaderLayerId,const int32 HeaderTextLayerId) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589354)

<a id="sym-589387"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawSpline

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 180 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawSpline(const FBaseTimingTrack & Track,const FSplinePrimitive & Spline,EDrawLayer Layer) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589355)

<a id="sym-589388"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawBox

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 182 · prototype

```
void UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::DrawBox(const FBaseTimingTrack & Track,float SlateX,float DepthY,float SlateW,float DepthH,FLinearColor Color,EDrawLayer Layer) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589356)

<a id="sym-589389"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetTrackNameTextColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 184 · prototype

```
FLinearColor UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetTrackNameTextColor(const FBaseTimingTrack & Track) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589357)

<a id="sym-589390"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetEdgeColor

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 186 · function

```
FLinearColor UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetEdgeColor() const
```

AST · строки 186–186

```
186 Возвращает EdgeColor
```

<a id="sym-589391"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetEventFont

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 187 · function

```
const FSlateFontInfo & UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetEventFont() const
```

Границы Ctags · строки 187–187

```
187 Возвращает EventFont
```

<a id="sym-589392"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetWhiteBrush

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 188 · function

```
const FSlateBrush * UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetWhiteBrush() const
```

AST · строки 188–188

```
188 Возвращает WhiteBrush
```

<a id="sym-589393"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetFirstLayerId

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 189 · function

```
int32 UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetFirstLayerId() const
```

AST · строки 189–189

```
189 Возвращает ReservedLayerId
```

<a id="sym-589394"></a>

## UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetNumLayerIds

Plugins/RenderGraphInsights/Source/RenderGraphInsights/Private/RenderGraphTrackDrawHelper.h, строка 190 · function

```
int32 UE::RenderGraphInsights::FRenderGraphTrackDrawHelper::GetNumLayerIds() const
```

Возвращает результат int32 с аргументами EDrawLayer::Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает int32(EDrawLayer::Count)
```

<a id="sym-589395"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::FRenderTraceAnalyzer

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 27 · function

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::FRenderTraceAnalyzer(TraceServices::IAnalysisSession & InSession,IEditableRenderTraceProvider & InProvider)
```

AST · строки 27–30

```
28 Инициализирует — : Session(InSession) , Provider(InProvider)
30 Пустое тело функции.
```

<a id="sym-589396"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisBegin

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 32 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

AST · строки 32–78

```
34 Объявляет — UE::Trace::IAnalyzer::FInterfaceBuilder& Builder = Context.InterfaceBuilder;
36 Операция — #define ROUTE_EVENT(EventName) Builder.RouteEvent(Packet_##EventName, "RenderTrace", #EventName "Message");
38 Вызывает ROUTE_EVENT(CommandListCreated)
39 Вызывает ROUTE_EVENT(CommandListDetach)
40 Вызывает ROUTE_EVENT(CommandListFinishRecording)
41 Вызывает ROUTE_EVENT(CommandListDestroyed)
42 Вызывает ROUTE_EVENT(RDGPassNameSpec)
43 Вызывает ROUTE_EVENT(BeginExecuteRDGPass)
44 Вызывает ROUTE_EVENT(EndExecuteRDGPass)
45 Вызывает ROUTE_EVENT(BeginExecuteDispatchPass)
46 Вызывает ROUTE_EVENT(AddDispatchPassCommandList)
47 Вызывает ROUTE_EVENT(EndExecuteDispatchPass)
48 Вызывает ROUTE_EVENT(SubmitCommandLists)
49 Вызывает ROUTE_EVENT(SplitTranslateJob)
50 Вызывает ROUTE_EVENT(DispatchCommandList)
51 Вызывает ROUTE_EVENT(BeginTranslateCommandList)
52 Вызывает ROUTE_EVENT(ActivatePipelines)
53 Вызывает ROUTE_EVENT(SetTranslateContext)
54 Вызывает ROUTE_EVENT(EndTranslateCommandList)
55 Вызывает ROUTE_EVENT(FinalizeTranslateJob)
56 Вызывает ROUTE_EVENT(SubmitTranslateJobs)
57 Вызывает ROUTE_EVENT(AssociateContext)
58 Вызывает ROUTE_EVENT(PayloadCreated)
59 Вызывает ROUTE_EVENT(AddPayload)
60 Вызывает ROUTE_EVENT(CommandListOp)
61 Вызывает ROUTE_EVENT(SyncPointOp)
62 Вызывает ROUTE_EVENT(ManualFenceOp)
63 Вызывает ROUTE_EVENT(ProcessSubmissionQueueEnter)
64 Вызывает ROUTE_EVENT(SubmitYieldOnUnresolvedSyncPoint)
65 Вызывает ROUTE_EVENT(SubmitYieldOnUnresolvedManualFence)
66 Вызывает ROUTE_EVENT(SubmitWaitQueueFence)
67 Вызывает ROUTE_EVENT(SubmitWaitManualFence)
68 Вызывает ROUTE_EVENT(SubmitPlatformCommandLists)
69 Вызывает ROUTE_EVENT(SubmitSignalManualFence)
70 Вызывает ROUTE_EVENT(SubmitSignalQueueFence)
71 Вызывает ROUTE_EVENT(SubmitResolveSyncPoint)
72 Вызывает ROUTE_EVENT(ProcessSubmissionQueueExit)
73 Вызывает ROUTE_EVENT(ProcessInterruptQueueEnter)
74 Вызывает ROUTE_EVENT(InterruptQueueFenceSignaled)
75 Вызывает ROUTE_EVENT(ProcessInterruptQueueExit)
77 Операция — #undef ROUTE_EVENT
```

<a id="sym-589397"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::BeginCmdListExecute

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 80 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::BeginCmdListExecute(uint64 CmdListAppID,uint32 PermanentPassID,double Timestamp)
```

AST · строки 80–102

```
82 Объявляет — FRDGPassInstance& Pass = Provider.EditRDGPass(PermanentPassID);
84 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListAppID);
85 Если (!PermanentCmdListID)
87   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got unknown command list %llx for begin execute RDG pass for '%ls' (permanent ID %x), ignoring.", CmdListAppID, Pass.Name, PermanentPassID)
89   Завершает вызов без значения
92 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
93 Если (!CmdList.RecordingEvents.IsEmpty() && CmdList.RecordingEvents.Last().End == 0.0)
95   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got begin execute RDG pass for '%ls' (permanent ID %x) on command list %llx which has an open recording event (ID %x). Ignoring.", Pass.Name, PermanentPassID, CmdList.AppID, CmdList.RecordingEvents.Last().ItemID)
97   Завершает вызов без значения
100 Вызывает Pass.CommandListIDs.Add(*PermanentCmdListID)
101 Вызывает CmdList.RecordingEvents.Emplace(PermanentPassID, Timestamp)
```

<a id="sym-589398"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndRDGPassExecute

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 104 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndRDGPassExecute(uint32 PermanentPassID,double Timestamp)
```

AST · строки 104–124

```
106 Объявляет — FRDGPassInstance& Pass = Provider.EditRDGPass(PermanentPassID);
107 Записывает в Pass.EndTime значение Timestamp
109 Перебор — for (uint32 PermanentCmdListID : Pass.CommandListIDs)
111   Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(PermanentCmdListID);
112   Вызывает check(!CmdList.RecordingEvents.IsEmpty() && CmdList.RecordingEvents.Last().ItemID == PermanentPassID)
116   Если (CmdList.RecordingEvents.Last().End == 0.0)
118     Записывает в CmdList.RecordingEvents.Last().End значение Timestamp
122 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditRDGThreadTimeline(Pass.ExecThreadID);
123 Вызывает Timeline.AppendEndEvent(Timestamp)
```

<a id="sym-589399"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::AddCommandListToTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 126 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::AddCommandListToTimeline(uint32 PermanentCmdListID)
```

AST · строки 126–269

```
128 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(PermanentCmdListID);
133 Если (CmdList.TimelineIndex != -1)
135   Завершает вызов без значения
138 Объявляет — int32 FirstEligibleTimeline;
139 Объявляет — double StartTime, EndTime;
140 Выбор ветви — switch (CmdList.Type)
142   Ветка ECommandListType::Immediate
146     Записывает в FirstEligibleTimeline значение 0
147     Записывает в StartTime значение CmdList.CreateTime
148     Записывает в EndTime значение FMath::Max(CmdList.FinishRecordingTime, CmdList.DestroyTime)
149     Выходит из ближайшего цикла или switch — break;
152   Ветка ECommandListType::Detached
155     Если (CmdList.SourceCmdListID == INVALID_EVENT_ID)
157       Записывает в CmdList.TimelineIndex значение -2
158       Завершает вызов без значения
161     Объявляет — const FCommandListInstance& SourceCmdList = Provider.EditCommandList(CmdList.SourceCmdListID);
162     Если (SourceCmdList.RecordingEvents.IsEmpty())
164       Записывает в CmdList.TimelineIndex значение -2
165       Завершает вызов без значения
168     Записывает в FirstEligibleTimeline значение 1
169     Записывает в StartTime значение CmdList.CreateTime
170     Записывает в EndTime значение FMath::Max(CmdList.FinishRecordingTime, StartTime)
171     Выходит из ближайшего цикла или switch — break;
174   Ветка ECommandListType::Regular
177     Если (CmdList.RecordingEvents.IsEmpty())
179       Записывает в CmdList.TimelineIndex значение -2
180       Завершает вызов без значения
183     Записывает в FirstEligibleTimeline значение 1
186     Записывает в StartTime значение CmdList.RecordingEvents[0].Start
187     Записывает в EndTime значение FMath::Max(CmdList.FinishRecordingTime, CmdList.RecordingEvents.Last().End)
188     Выходит из ближайшего цикла или switch — break;
191   Ветка default
192     Вызывает checkNoEntry()
193     Завершает вызов без значения
196 Записывает в CmdList.TimelineStart значение StartTime
198 Если (StartTime == EndTime)
202   Обновляет EndTime операцией += с UE::Insights::FTimeValue::Microsecond
205 Объявляет — int32 BestTimelineIdx = -1;
206 Объявляет — IRenderTraceProvider::TEventTimeline* BestTimeline = nullptr;
207 Объявляет — double BestDist = std::numeric_limits<double>::infinity();
208 Объявляет — const int32 NumTimelines = Provider.GetNumCommandListTimelines();
209 Цикл — for (int32 TimelineIdx = FirstEligibleTimeline; TimelineIdx < NumTimelines; ++TimelineIdx)
211   Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditCommandListTimeline(TimelineIdx);
212   Объявляет — double Distance = StartTime - Timeline.GetLastTimestamp();
213   Если (Distance >= 0 && Distance < BestDist)
215     Записывает в BestDist значение Distance
216     Записывает в BestTimeline значение &Timeline
217     Записывает в BestTimelineIdx значение TimelineIdx
218     Если (TimelineIdx == 0)
222       Выходит из ближайшего цикла или switch — break;
227 Если (BestTimeline == nullptr)
229   Объявляет — TPair<uint32, IRenderTraceProvider::TEventTimeline&> NewTimeline = Provider.AddCommandListTimeline();
230   Записывает в BestTimelineIdx значение NewTimeline.Key
232   Записывает в BestTimeline значение &NewTimeline.Value
235 Записывает в CmdList.TimelineIndex значение BestTimelineIdx
236 Вызывает BestTimeline->AppendBeginEvent(StartTime, FRenderTraceEvent(PermanentCmdListID))
238 Цикл — for (int32 RecordEventIdx = 0; RecordEventIdx < CmdList.RecordingEvents.Num(); ++RecordEventIdx)
240   Объявляет — FEventInterval& RecordEvent = CmdList.RecordingEvents[RecordEventIdx];
241   Вызывает BestTimeline->AppendBeginEvent(RecordEvent.Start, FRenderTraceEvent(RecordEvent.ItemID, PermanentCmdListID))
243   Если (RecordEvent.End == 0.0)
246     Если (RecordEventIdx == CmdList.RecordingEvents.Num() - 1)
248       Записывает в RecordEvent.End значение EndTime
250     Иначе
252       Вызывает UE_LOGF(LogRenderTrace, Warning, "Command list %llx (permanent ID %x) is being added to the timeline with an open recording event that's not the last in the list (index %d, num %d).", CmdList.AppID, PermanentCmdListID, RecordEventIdx, CmdList.RecordingEvents.Num())
257   Если (RecordEvent.End <= RecordEvent.Start)
261     Объявляет — const double NextEventStart = (RecordEventIdx < CmdList.RecordingEvents.Num() - 1) ? CmdList.RecordingEvents[RecordEventIdx + 1].Start : EndTime;
262     Записывает в RecordEvent.End значение FMath::Min(RecordEvent.Start + UE::Insights::FTimeValue::Microsecond, NextEventStart)
265   Вызывает BestTimeline->AppendEndEvent(RecordEvent.End)
268 Вызывает BestTimeline->AppendEndEvent(EndTime)
```

<a id="sym-589400"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 271 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndCommandList(uint32 PermanentCmdListID,double Timestamp)
```

AST · строки 271–289

```
273 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(PermanentCmdListID);
274 Если (!CmdList.RecordingEvents.IsEmpty() && CmdList.RecordingEvents.Last().End == 0.0)
279   Если (CmdList.Type != ECommandListType::Immediate)
281     Вызывает UE_LOGF(LogRenderTrace, Warning, "Command list %llx (permanent ID %x) ended with open recording event for pass %x, force-closing.", CmdList.AppID, PermanentCmdListID, CmdList.RecordingEvents.Last().ItemID)
284   Записывает в CmdList.RecordingEvents.Last().End значение Timestamp
286 Записывает в CmdList.DestroyTime значение Timestamp
288 Вызывает AddCommandListToTimeline(PermanentCmdListID)
```

<a id="sym-589401"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 291 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline(uint32 ThreadID)
```

AST · строки 291–339

```
293 Объявляет — TArray<FLiveTranslateJob*, TInlineAllocator<8>> PendingJobs;
294 Перебор — for (auto& It : LiveTranslateJobs)
296   Объявляет — const FRHITranslateTask& PendingTask = Provider.GetRHITranslateTask(It.Value.PermanentID);
297   Если (!It.Value.bAddedToTimeline && PendingTask.ThreadID == ThreadID)
299     Вызывает PendingJobs.Add(&It.Value)
303 Если (PendingJobs.IsEmpty())
305   Завершает вызов без значения
309 Вызывает Algo::Sort(PendingJobs, [this](const FLiveTranslateJob* LiveJob1, const FLiveTranslateJob* LiveJob2) { const FRHITranslateTask& Task1 = Provider.GetRHITranslateTask(LiveJob1->PermanentID); const FRHITranslateTask& Task2 = Provider.GetRHITranslateTask(LiveJob2->PermanentID); return Task1.StartTime < Task2.StartTime; })
315 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditRHITranslateThreadTimeline(ThreadID);
318 Перебор — for (FLiveTranslateJob* LiveJob : PendingJobs)
320   Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(LiveJob->PermanentID);
321   Если (Task.EndTime == 0.0)
323     Выходит из ближайшего цикла или switch — break;
326   Вызывает Timeline.AppendBeginEvent(Task.StartTime, FRenderTraceEvent(LiveJob->PermanentID))
329   Перебор — for (const FEventInterval& CmdList : Task.ProcessedItems)
331     Вызывает Timeline.AppendBeginEvent(CmdList.Start, FRenderTraceEvent(CmdList.ItemID, LiveJob->PermanentID))
332     Вызывает Timeline.AppendEndEvent(CmdList.End)
335   Вызывает Timeline.AppendEndEvent(Task.EndTime)
337   Записывает в LiveJob->bAddedToTimeline значение true
```

<a id="sym-589402"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline::__anone53253740102

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 309 · function

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline::__anone53253740102(const FLiveTranslateJob* LiveJob1, const FLiveTranslateJob* LiveJob2)
```

Лямбда AST · строки 309–313

```
309 Захват лямбды — [this]
310 Объявляет — const FRHITranslateTask& Task1 = Provider.GetRHITranslateTask(LiveJob1->PermanentID);
311 Объявляет — const FRHITranslateTask& Task2 = Provider.GetRHITranslateTask(LiveJob2->PermanentID);
312 Возвращает Task1.StartTime < Task2.StartTime
```

<a id="sym-589403"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndTranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 341 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndTranslateTask(uint32 PermanentTaskID,double Timestamp)
```

AST · строки 341–376

```
343 Объявляет — FRHITranslateTask& TranslateTask = Provider.EditRHITranslateTask(PermanentTaskID);
344 Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
346 Если (TranslateTask.EndTime == 0.0)
348   Записывает в TranslateTask.EndTime значение Timestamp
351 Цикл — for (int PipeIdx = 0; PipeIdx < 2; ++PipeIdx)
353   Объявляет — FRHITranslateContext& TranslateContext = TranslateTask.Contexts[PipeIdx];
354   Если (!TranslateContext.ActiveIntervals.IsEmpty() && TranslateContext.ActiveIntervals.Last().End == 0.0)
356     Записывает в TranslateContext.ActiveIntervals.Last().End значение TranslateTask.EndTime
359   Перебор — for (uint32 PayloadID : TranslateContext.PayloadIDs)
361     Объявляет — FPlatformPayload& Payload = Provider.EditPlatformPayload(PayloadID);
362     Если (Payload.EndTime == 0.0)
364       Записывает в Payload.EndTime значение TranslateTask.EndTime
367     Записывает в Payload.StartTime значение FMath::Min(Payload.StartTime, TranslateTask.EndTime)
368     Записывает в Payload.EndTime значение FMath::Min(Payload.EndTime, TranslateTask.EndTime)
375 Вызывает AddTranslateTasksToTimeline(TranslateTask.ThreadID)
```

<a id="sym-589404"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::FindPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 378 · function

```
FPlatformPayload * UE::RenderTraceInsights::FRenderTraceAnalyzer::FindPlatformPayload(uint64 PayloadID,const TCHAR * EventName,uint32 ThreadID)
```

AST · строки 378–391

```
380 Объявляет — const uint32* ExistingPermanentID = LivePlatformPayloads.Find(PayloadID);
381 Если (!ExistingPermanentID)
383   Если (ThreadID != GameThreadID)
385     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got %ls event for payload ID %llx, but the payload is not in the live payloads list.", EventName, PayloadID)
387   Возвращает nullptr
390 Возвращает &Provider.EditPlatformPayload(*ExistingPermanentID)
```

<a id="sym-589405"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListCreated

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 393 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListCreated(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 393–407

```
395 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
396 Объявляет — const bool bImmediate = EventData.GetValue<bool>("bImmediate");
398 Объявляет — const uint32* ExistingPermanentID = LiveCommandLists.Find(CmdListID);
399 Если (ExistingPermanentID)
401   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got create command list for ID %llx while it's already open, ignoring.", CmdListID)
402   Завершает вызов без значения
405 Объявляет — TPair<uint32, FCommandListInstance&> NewCmdListEntry = Provider.AddCommandList(CmdListID, Timestamp, bImmediate ? ECommandListType::Immediate : ECommandListType::Regular);
406 Вызывает LiveCommandLists.Add(CmdListID, NewCmdListEntry.Key)
```

<a id="sym-589406"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListDetach

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 409 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListDetach(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 409–450

```
411 Объявляет — const uint64 SourceCmdListID = EventData.GetValue<uint64>("SourceCmdListID");
412 Объявляет — const uint64 DetachedCmdListID = EventData.GetValue<uint64>("DetachedCmdListID");
413 Объявляет — const bool bIsImmediateFlush = EventData.GetValue<bool>("bIsImmediateFlush");
415 Объявляет — const uint32* PermanentSourceCmdListIDPtr = LiveCommandLists.Find(SourceCmdListID);
416 Если (!PermanentSourceCmdListIDPtr)
418   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got detach command list event for unknown command list ID %llx.", SourceCmdListID)
419   Завершает вызов без значения
421 Объявляет — const uint32 PermanentSourceCmdListID = *PermanentSourceCmdListIDPtr;
425 Объявляет — uint32 PermanentDetachedCmdListID;
426 Объявляет — const uint32* ExistingDetachedPermanentID = LiveCommandLists.Find(DetachedCmdListID);
427 Если (!ExistingDetachedPermanentID)
429   Объявляет — TPair<uint32, FCommandListInstance&> NewCmdListEntry = Provider.AddCommandList(DetachedCmdListID, Timestamp, ECommandListType::Detached);
430   Записывает в PermanentDetachedCmdListID значение NewCmdListEntry.Key
431   Вызывает LiveCommandLists.Add(DetachedCmdListID, PermanentDetachedCmdListID)
433 Иначе
435   Записывает в PermanentDetachedCmdListID значение *ExistingDetachedPermanentID
438 Объявляет — FCommandListInstance& SourceCmdList = Provider.EditCommandList(PermanentSourceCmdListID);
439 Если (SourceCmdList.DetachedCmdListID != INVALID_EVENT_ID)
441   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got detach command list event for source command list %llx to new command list %llx, but the source has already been detached to permanent ID %x.", SourceCmdListID, DetachedCmdListID, SourceCmdList.DetachedCmdListID)
444 Записывает в SourceCmdList.DetachedCmdListID значение PermanentDetachedCmdListID
445 Записывает в SourceCmdList.DetachTime значение Timestamp
447 Объявляет — FCommandListInstance& DetachedCmdList = Provider.EditCommandList(PermanentDetachedCmdListID);
448 Записывает в DetachedCmdList.Type значение ECommandListType::Detached
449 Записывает в DetachedCmdList.SourceCmdListID значение PermanentSourceCmdListID
```

<a id="sym-589407"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListFinishRecording

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 452 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListFinishRecording(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 452–469

```
454 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
455 Объявляет — const uint8 Flags = EventData.GetValue<uint8>("Flags");
457 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
458 Если (!PermanentCmdListID)
460   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got finish recording event for unknown command list ID %llx.", CmdListID)
461   Завершает вызов без значения
464 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
465 Записывает в CmdList.FinishRecordingTime значение Timestamp
466 Записывает в CmdList.RecordingFlags значение Flags
468 Вызывает AddCommandListToTimeline(*PermanentCmdListID)
```

<a id="sym-589408"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListDestroyed

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 471 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListDestroyed(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 471–483

```
473 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
474 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
475 Если (!PermanentCmdListID)
477   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got destroy event for unknown command list ID %llx.", CmdListID)
478   Завершает вызов без значения
481 Вызывает EndCommandList(*PermanentCmdListID, Timestamp)
482 Вызывает LiveCommandLists.Remove(CmdListID)
```

<a id="sym-589409"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessRDGPassNameSpec

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 485 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessRDGPassNameSpec(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 485–493

```
487 Объявляет — const uint32 NameID = EventData.GetValue<uint32>("NameID");
489 Объявляет — FString Name;
490 Вызывает EventData.GetString("Name", Name)
492 Вызывает PassNameLookup.Add(NameID, Session.StoreString(Name))
```

<a id="sym-589410"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginExecuteRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 495 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginExecuteRDGPass(const FEventData & EventData,uint32 ThreadID,double Timestamp,bool bIsDispatch)
```

AST · строки 495–538

```
497 Объявляет — const uint64 PassID = EventData.GetValue<uint64>("PassID");
498 Объявляет — const uint32 NameID = EventData.GetValue<uint32>("NameID");
500 Объявляет — const TCHAR* Name = TEXT("UNKNOWN");
503 Если (NameID > 0)
505   Объявляет — const TCHAR* const* FoundName = PassNameLookup.Find(NameID);
506   Если (FoundName)
508     Записывает в Name значение *FoundName
510   Иначе
512     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got unknown name ID %u for RDG pass %llx.", NameID, PassID)
516 Объявляет — const uint32* ExistingPermanentID = LiveRDGPasses.Find(PassID);
517 Если (ExistingPermanentID)
519   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got execute RDG pass for '%ls' (app ID %llx) while it's already open (permanent ID %x), ignoring.", Name, PassID, *ExistingPermanentID)
521   Завершает вызов без значения
524 Объявляет — TPair<uint32, FRDGPassInstance&> NewPassEntry = Provider.AddRDGPass(Name, ThreadID, Timestamp, bIsDispatch ? ERDGPassType::Dispatch : ERDGPassType::Regular);
525 Вызывает LiveRDGPasses.Add(PassID, NewPassEntry.Key)
527 Если (!bIsDispatch)
529   Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
530   Вызывает BeginCmdListExecute(CmdListID, NewPassEntry.Key, Timestamp)
532   Записывает в NewPassEntry.Value.Flags значение EventData.GetValue<uint16>("PassFlags")
533   Записывает в NewPassEntry.Value.TaskMode значение static_cast<ERDGPassTaskMode>(EventData.GetValue<uint8>("TaskMode"))
536 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditRDGThreadTimeline(ThreadID);
537 Вызывает Timeline.AppendBeginEvent(Timestamp, FRenderTraceEvent(NewPassEntry.Key))
```

<a id="sym-589411"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndExecuteRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 540 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndExecuteRDGPass(const FEventData & EventData,uint32 ThreadID,double Timestamp,bool bIsDispatch)
```

AST · строки 540–561

```
542 Объявляет — const uint64 PassID = EventData.GetValue<uint64>("PassID");
543 Объявляет — const uint32* PermanentPassID = LiveRDGPasses.Find(PassID);
544 Если (!PermanentPassID)
546   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end execute RDG pass for unknown pass ID %llx.", PassID)
547   Завершает вызов без значения
550 Если (bIsDispatch)
552   Объявляет — const uint64 EpilogueCmdListID = EventData.GetValue<uint64>("EpilogueCmdListID");
553   Если (EpilogueCmdListID > 0)
555     Вызывает BeginCmdListExecute(EpilogueCmdListID, *PermanentPassID, Timestamp)
559 Вызывает EndRDGPassExecute(*PermanentPassID, Timestamp)
560 Вызывает LiveRDGPasses.Remove(PassID)
```

<a id="sym-589412"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAddDispatchPassCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 563 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAddDispatchPassCommandList(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 563–577

```
565 Объявляет — const uint64 PassID = EventData.GetValue<uint64>("PassID");
566 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
568 Объявляет — const uint32* PermanentPassID = LiveRDGPasses.Find(PassID);
569 Если (!PermanentPassID)
571   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got add RDG pass command list for unknown pass ID %llx.", PassID)
572   Завершает вызов без значения
575 Объявляет — FRDGPassInstance& Pass = Provider.EditRDGPass(*PermanentPassID);
576 Вызывает BeginCmdListExecute(CmdListID, *PermanentPassID, Timestamp)
```

<a id="sym-589413"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitCommandLists

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 579 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitCommandLists(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 579–621

```
581 Объявляет — TConstArrayView<uint64> CmdListIDs = EventData.GetArrayView<uint64>("CmdListIDs");
582 Объявляет — const uint32 RTSubmissionID = EventData.GetValue<uint32>("RTSubmissionID");
583 Объявляет — const uint16 Flags = EventData.GetValue<uint16>("Flags");
587 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditRenderThreadSubmissionTimeline();
588 Объявляет — const double EventStartTime = FMath::Max(Timestamp, Timeline.GetLastTimestamp());
591 Объявляет — const TCHAR* PassName = (RTSubmissionID != 0) ? TEXT("SubmitToGPU") : TEXT("Queue Submit");
592 Объявляет — TPair<uint32, FRDGPassInstance&> SubmitPassEntry = Provider.AddRDGPass(PassName, ThreadID, EventStartTime, ERDGPassType::Submit);
593 Объявляет — FRDGPassInstance& Pass = SubmitPassEntry.Value;
594 Записывает в Pass.Flags значение Flags
595 Записывает в Pass.EndTime значение Pass.StartTime + 10 * UE::Insights::FTimeValue::Microsecond
597 Если (RTSubmissionID != 0)
600   Вызывает PendingRTSubmitIDs.Add(RTSubmissionID, SubmitPassEntry.Key)
603 Вызывает Pass.CommandListIDs.Reserve(CmdListIDs.Num())
604 Перебор — for (uint64 CmdListID : CmdListIDs)
606   Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
607   Если (!PermanentCmdListID)
609     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got submit event for unknown command list ID %llx.", CmdListID)
610     Переходит к следующей итерации — continue;
613   Вызывает Pass.CommandListIDs.Add(*PermanentCmdListID)
614   Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
615   Записывает в CmdList.SubmitTime значение Timestamp
616   Записывает в CmdList.SubmitPassID значение SubmitPassEntry.Key
619 Вызывает Timeline.AppendBeginEvent(Pass.StartTime, FRenderTraceEvent(SubmitPassEntry.Key))
620 Вызывает Timeline.AppendEndEvent(Pass.EndTime)
```

<a id="sym-589414"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSplitTranslateJob

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 623 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSplitTranslateJob(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 623–642

```
625 Объявляет — const uint64 TranslateJobID = EventData.GetValue<uint64>("TranslateJobID");
626 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
627 Объявляет — const uint8 Flags = EventData.GetValue<uint8>("Flags");
629 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
630 Если (!PermanentCmdListID)
632   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got split event with unknown command list ID %llx.", CmdListID)
633   Завершает вызов без значения
639 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
640 Записывает в CmdList.TranslatePrevJobAppID значение TranslateJobID
641 Записывает в CmdList.TranslateSplitFlags значение Flags
```

<a id="sym-589415"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessDispatchCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 644 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessDispatchCommandList(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 644–657

```
646 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
648 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
649 Если (!PermanentCmdListID)
651   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got dispatch event for unknown command list ID %llx.", CmdListID)
652   Завершает вызов без значения
655 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
656 Записывает в CmdList.DispatchTime значение Timestamp
```

<a id="sym-589416"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginTranslateCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 659 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginTranslateCommandList(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 659–730

```
661 Объявляет — const uint64 TranslateJobID = EventData.GetValue<uint64>("TranslateJobID");
662 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
664 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
665 Если (!PermanentCmdListID)
667   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got begin translate event for unknown command list ID %llx.", CmdListID)
668   Завершает вызов без значения
671 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
672 Если (CmdList.TranslateTaskID != INVALID_EVENT_ID)
674   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got begin translate event for command list ID %llx which is already associated with task %x.", CmdListID, CmdList.TranslateTaskID)
675   Завершает вызов без значения
678 Объявляет — uint32 PermanentTranslateJobID = INVALID_EVENT_ID, ForceSplitFromJobID = INVALID_EVENT_ID;
680 Объявляет — const FLiveTranslateJob* LiveTranslateJob = LiveTranslateJobs.Find(TranslateJobID);
681 Если (LiveTranslateJob)
683   Записывает в PermanentTranslateJobID значение LiveTranslateJob->PermanentID
684   Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(PermanentTranslateJobID);
685   Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
686   Если (TranslateJob.ThreadID != ThreadID)
690     Вызывает EndTranslateTask(PermanentTranslateJobID, Timestamp)
691     Записывает в ForceSplitFromJobID значение PermanentTranslateJobID
692     Записывает в PermanentTranslateJobID значение INVALID_EVENT_ID
696 Если (PermanentTranslateJobID == INVALID_EVENT_ID)
698   Объявляет — TPair<uint32, FRHITranslateTask&> NewTaskEntry = Provider.AddRHITranslateTask(TranslateJobID, ERHITranslateTaskType::Translate, ThreadID, Timestamp);
699   Записывает в PermanentTranslateJobID значение NewTaskEntry.Key
700   Вызывает LiveTranslateJobs.Emplace(TranslateJobID, PermanentTranslateJobID)
703 Записывает в CmdList.TranslateTaskID значение PermanentTranslateJobID
705 Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(PermanentTranslateJobID);
706 Вызывает TranslateJob.ProcessedItems.Emplace(*PermanentCmdListID, Timestamp)
708 Если (ForceSplitFromJobID != INVALID_EVENT_ID)
713   Объявляет — const FRHITranslateTask& OldJob = Provider.EditRHITranslateTask(ForceSplitFromJobID);
714   Цикл — for (int PipeIdx = 0; PipeIdx < 2; ++PipeIdx)
716     Объявляет — const uint64 RHIContextID = OldJob.Contexts[PipeIdx].RHIContextID;
717     Если (RHIContextID != 0)
719       Объявляет — FRHITranslateContext& Context = TranslateJob.Contexts[PipeIdx];
720       Записывает в Context.RHIContextID значение RHIContextID
721       Вызывает Context.ActiveIntervals.Emplace(Timestamp)
722       Вызывает LiveRHIContexts.Add(RHIContextID, PermanentTranslateJobID)
727   Записывает в CmdList.TranslatePrevJobAppID значение OldJob.AppID
728   Записывает в CmdList.TranslateSplitFlags значение ERHITranslateJobSplitFlag_JumpThreads
```

<a id="sym-589417"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::GetTranslateJobForCmdList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 732 · function

```
FRHITranslateTask * UE::RenderTraceInsights::FRenderTraceAnalyzer::GetTranslateJobForCmdList(uint64 CmdListID,const TCHAR * EventName,uint32 ThreadID,uint32 * OutTranslateJobID)
```

AST · строки 732–765

```
734 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
735 Если (!PermanentCmdListID)
739   Если (ThreadID != GameThreadID)
741     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got %ls event for unknown command list ID %llx.", EventName, CmdListID)
743   Возвращает nullptr
746 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
747 Если (CmdList.TranslateTaskID == INVALID_EVENT_ID)
749   Если (ThreadID != GameThreadID)
751     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got %ls event for command list ID %llx which doesn't have a translate job.", EventName, CmdListID)
753   Возвращает nullptr
756 Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(CmdList.TranslateTaskID);
757 Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
759 Если (OutTranslateJobID)
761   Записывает в *OutTranslateJobID значение CmdList.TranslateTaskID
764 Возвращает &TranslateJob
```

<a id="sym-589418"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessActivatePipelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 767 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessActivatePipelines(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 767–799

```
769 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
770 Объявляет — const uint8 Pipelines = EventData.GetValue<uint8>("Pipelines");
772 Объявляет — FRHITranslateTask* TranslateJob = GetTranslateJobForCmdList(CmdListID, TEXT("activate pipelines"), ThreadID, nullptr);
773 Если (!TranslateJob)
775   Завершает вызов без значения
778 Цикл — for (int PipelineIdx = 0; PipelineIdx < 2; ++PipelineIdx)
780   Объявляет — const bool bActive = (Pipelines & (1 << PipelineIdx)) != 0;
781   Объявляет — FRHITranslateContext& TranslateContext = TranslateJob->Contexts[PipelineIdx];
782   Если (bActive)
785     Если (TranslateContext.ActiveIntervals.IsEmpty() || TranslateContext.ActiveIntervals.Last().End != 0.0)
787       Вызывает TranslateContext.ActiveIntervals.Emplace(Timestamp)
790   Иначе
793     Если (!TranslateContext.ActiveIntervals.IsEmpty() && TranslateContext.ActiveIntervals.Last().End == 0.0)
795       Записывает в TranslateContext.ActiveIntervals.Last().End значение Timestamp
```

<a id="sym-589419"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSetTranslateContext

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 801 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSetTranslateContext(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 801–851

```
803 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
804 Объявляет — const uint64 ContextID = EventData.GetValue<uint64>("ContextID");
805 Объявляет — const uint8 Pipeline = EventData.GetValue<uint8>("Pipeline");
807 Объявляет — uint8 PipelineIdx;
808 Выбор ветви — switch (Pipeline)
810   Ветка 1 << 0
810     Записывает в PipelineIdx значение 0
810     Выходит из ближайшего цикла или switch — break;
811   Ветка 1 << 1
811     Записывает в PipelineIdx значение 1
811     Выходит из ближайшего цикла или switch — break;
812   Ветка default
813     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got set translate context event for command list ID %llx with invalid pipeline mask 0x%x.", CmdListID, Pipeline)
814     Завершает вызов без значения
817 Объявляет — uint32 TranslateJobID;
818 Объявляет — FRHITranslateTask* TranslateJob = GetTranslateJobForCmdList(CmdListID, TEXT("set translate context"), ThreadID, &TranslateJobID);
819 Если (!TranslateJob)
821   Завершает вызов без значения
824 Объявляет — FRHITranslateContext& TranslateContext = TranslateJob->Contexts[PipelineIdx];
825 Если (TranslateContext.RHIContextID != 0)
827   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got set translate context event for command list ID %llx with context ID %llx on pipe %u, but the job is already using context %llx on that pipe. Ignoring.", CmdListID, ContextID, PipelineIdx, TranslateContext.RHIContextID)
829   Завершает вызов без значения
849 Записывает в TranslateContext.RHIContextID значение ContextID
850 Вызывает LiveRHIContexts.Add(ContextID, TranslateJobID)
```

<a id="sym-589420"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndTranslateCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 853 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndTranslateCommandList(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 853–897

```
855 Объявляет — const uint64 CmdListID = EventData.GetValue<uint64>("CmdListID");
857 Объявляет — const uint32* PermanentCmdListID = LiveCommandLists.Find(CmdListID);
858 Если (!PermanentCmdListID)
860   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end translate event for unknown command list ID %llx.", CmdListID)
861   Завершает вызов без значения
864 Объявляет — FCommandListInstance& CmdList = Provider.EditCommandList(*PermanentCmdListID);
865 Если (CmdList.TranslateTaskID == INVALID_EVENT_ID)
867   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end translate event for command list ID %llx which doesn't have a translate task.", CmdListID)
868   Завершает вызов без значения
871 Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(CmdList.TranslateTaskID);
872 Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
874 Если (TranslateJob.ThreadID != ThreadID)
876   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end translate event for command list ID %llx on task %llx, but the current thread %u doesn't match the job's thread %u.", CmdListID, TranslateJob.AppID, ThreadID, TranslateJob.ThreadID)
880 Если (TranslateJob.ProcessedItems.IsEmpty())
882   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end translate event for command list ID %llx on task %llx, but there's no open translation event.", CmdListID, TranslateJob.AppID)
883   Завершает вызов без значения
886 Объявляет — FEventInterval& CmdListEvent = TranslateJob.ProcessedItems.Last();
887 Если (CmdListEvent.ItemID != *PermanentCmdListID)
889   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end translate event for command list ID %llx (permanent ID %x) on task %llx, but the currently open translation event is for command list permanent ID %x.", CmdListID, *PermanentCmdListID, TranslateJob.AppID, CmdListEvent.ItemID)
891   Завершает вызов без значения
895 Записывает в CmdListEvent.End значение Timestamp
896 Записывает в TranslateJob.EndTime значение Timestamp
```

<a id="sym-589421"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessFinalizeTranslateJob

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 899 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessFinalizeTranslateJob(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 899–934

```
901 Объявляет — const uint64 TranslateJobID = EventData.GetValue<uint64>("TranslateJobID");
902 Объявляет — const FLiveTranslateJob* LiveTranslateJob = LiveTranslateJobs.Find(TranslateJobID);
903 Объявляет — const uint8 Flags = EventData.GetValue<uint8>("Flags");
904 Если (!LiveTranslateJob)
906   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got finalize event for unknown translate job ID %llx.", TranslateJobID)
907   Завершает вызов без значения
910 Объявляет — const uint32 PermanentTranslateJobID = LiveTranslateJob->PermanentID;
911 Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(PermanentTranslateJobID);
912 Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
913 Записывает в TranslateJob.JobFlags значение Flags
915 Вызывает EndTranslateTask(PermanentTranslateJobID, Timestamp)
917 Цикл — for (int PipeIdx = 0; PipeIdx < 2; ++PipeIdx)
919   Объявляет — FRHITranslateContext& TranslateContext = TranslateJob.Contexts[PipeIdx];
920   Если (TranslateContext.RHIContextID == 0)
922     Переходит к следующей итерации — continue;
928   Объявляет — const uint32* ExistingRHIContextMapping = LiveRHIContexts.Find(TranslateContext.RHIContextID);
929   Если (ExistingRHIContextMapping && *ExistingRHIContextMapping == PermanentTranslateJobID)
931     Вызывает LiveRHIContexts.Remove(TranslateContext.RHIContextID)
```

<a id="sym-589422"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitTranslateJobs

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 936 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitTranslateJobs(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 936–1043

```
938 Объявляет — TConstArrayView<uint64> TranslateJobIDs = EventData.GetArrayView<uint64>("TranslateJobIDs");
939 Объявляет — const uint64 SubmissionID = EventData.GetValue<uint64>("SubmissionID");
943 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditRHISubmissionTimeline();
944 Объявляет — const double EventStartTime = FMath::Max(Timestamp, Timeline.GetLastTimestamp());
946 Объявляет — TPair<uint32, FRHITranslateTask&> NewTaskEntry = Provider.AddRHITranslateTask(0, ERHITranslateTaskType::Submit, ThreadID, EventStartTime);
947 Объявляет — FRHITranslateTask& SubmitTask = NewTaskEntry.Value;
950 Записывает в SubmitTask.AppID значение NewTaskEntry.Key
951 Записывает в SubmitTask.EndTime значение SubmitTask.StartTime + 10 * UE::Insights::FTimeValue::Microsecond
953 Вызывает Timeline.AppendBeginEvent(SubmitTask.StartTime, FRenderTraceEvent(NewTaskEntry.Key))
958 Если (SubmissionID & 0x01)
961   Объявляет — const uint32 RTSubmissionID = (uint32)(SubmissionID >> 32);
962   Объявляет — const uint32* SubmitPassID = PendingRTSubmitIDs.Find(RTSubmissionID);
963   Если (SubmitPassID)
965     Объявляет — FRDGPassInstance& SubmitPass = Provider.EditRDGPass(*SubmitPassID);
966     Вызывает check(SubmitPass.Type == ERDGPassType::Submit)
967     Записывает в SubmitPass.SubmitTaskID значение NewTaskEntry.Key
969     Записывает в SubmitTask.bEagerSubmission значение false
970     Записывает в SubmitTask.SubmitTaskID значение *SubmitPassID
972     Вызывает PendingRTSubmitIDs.Remove(RTSubmissionID)
974   Иначе
976     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got submit event with unknown render thread pass ID %x, not linking.", RTSubmissionID)
979 Иначе
981   Объявляет — const FLiveTranslateJob* LiveTranslateJob = LiveTranslateJobs.Find(SubmissionID);
982   Если (LiveTranslateJob)
984     Объявляет — FRHITranslateTask& InstigatorTask = Provider.EditRHITranslateTask(LiveTranslateJob->PermanentID);
985     Вызывает check(InstigatorTask.Type == ERHITranslateTaskType::Translate)
986     Записывает в InstigatorTask.SubmitTaskID значение NewTaskEntry.Key
988     Записывает в SubmitTask.bEagerSubmission значение true
989     Записывает в SubmitTask.SubmitTaskID значение LiveTranslateJob->PermanentID
991   Иначе
993     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got submit event with unknown instigator translate job ID %llx, not linking.", SubmissionID)
1000 Объявляет — const double EventDuration = SubmitTask.EndTime - SubmitTask.StartTime;
1001 Объявляет — const double SubEventDuration = EventDuration / TranslateJobIDs.Num();
1002 Объявляет — double SubEventStartTime = SubmitTask.StartTime;
1004 Перебор — for (uint64 TranslateJobID : TranslateJobIDs)
1006   Объявляет — const FLiveTranslateJob* LiveTranslateJob = LiveTranslateJobs.Find(TranslateJobID);
1007   Если (!LiveTranslateJob)
1009     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got submit event for unknown translate job ID %llx.", TranslateJobID)
1010     Переходит к следующей итерации — continue;
1013   Объявляет — const uint32 PermanentTranslateJobID = LiveTranslateJob->PermanentID;
1014   Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(PermanentTranslateJobID);
1015   Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
1016   Записывает в TranslateJob.NextPhaseTaskID значение NewTaskEntry.Key
1018   Если (!LiveTranslateJob->bAddedToTimeline)
1022     Если (TranslateJob.EndTime != 0.0)
1024       Вызывает AddTranslateTasksToTimeline(TranslateJob.ThreadID)
1026     Иначе
1028       Вызывает UE_LOGF(LogRenderTrace, Warning, "Got submit event translate job ID %llx which doesn't have an end time.", TranslateJobID)
1032   Объявляет — const double SubEventEndTime = FMath::Min(SubEventStartTime + SubEventDuration, SubmitTask.EndTime);
1034   Объявляет — FEventInterval& SubEvent = SubmitTask.ProcessedItems.Emplace_GetRef(PermanentTranslateJobID, SubEventStartTime, SubEventEndTime);
1035   Вызывает Timeline.AppendBeginEvent(SubEvent.Start, FRenderTraceEvent(SubEvent.ItemID, NewTaskEntry.Key))
1036   Вызывает Timeline.AppendEndEvent(SubEvent.End)
1038   Вызывает LiveTranslateJobs.Remove(TranslateJobID)
1039   Записывает в SubEventStartTime значение SubEventEndTime
1042 Вызывает Timeline.AppendEndEvent(SubmitTask.EndTime)
```

<a id="sym-589423"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAssociateContext

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1045 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAssociateContext(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1045–1066

```
1050 Объявляет — const uint64 PlatformContextID = EventData.GetValue<uint64>("PlatformContextID");
1051 Объявляет — const uint64 RHIContextID = EventData.GetValue<uint64>("RHIContextID");
1053 Объявляет — const uint64* ExistingPlatformContextMapping = PlatformToRHIContext.Find(PlatformContextID);
1054 Если (ExistingPlatformContextMapping)
1056   Если (*ExistingPlatformContextMapping != RHIContextID)
1058     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got associate platform context event from platform context ID %llx to RHI context ID %llx, but the platform context is already associated with RHI context %llx.", PlatformContextID, RHIContextID, *ExistingPlatformContextMapping)
1062   Завершает вызов без значения
1065 Вызывает PlatformToRHIContext.Add(PlatformContextID, RHIContextID)
```

<a id="sym-589424"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessPayloadCreated

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1068 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessPayloadCreated(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1068–1082

```
1070 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1071 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1073 Объявляет — const uint32* ExistingPermanentID = LivePlatformPayloads.Find(PayloadID);
1074 Если (ExistingPermanentID)
1076   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got payload created event for payload ID %llx, but the payload is already live. Ignoring.", PayloadID)
1077   Завершает вызов без значения
1080 Объявляет — TPair<uint32, FPlatformPayload&> NewPayloadEntry = Provider.AddPlatformPayload(PayloadID, Timestamp, Queue);
1081 Вызывает LivePlatformPayloads.Add(PayloadID, NewPayloadEntry.Key)
```

<a id="sym-589425"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAddPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1084 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessAddPayload(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1084–1136

```
1086 Объявляет — const uint64 PlatformContextID = EventData.GetValue<uint64>("PlatformContextID");
1087 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1089 Объявляет — const uint32* ExistingPermanentPayloadID = LivePlatformPayloads.Find(PayloadID);
1090 Если (!ExistingPermanentPayloadID)
1092   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got add payload event for unknown payload ID %llx. Ignoring.", PayloadID)
1093   Завершает вызов без значения
1096 Объявляет — FPlatformPayload& Payload = Provider.EditPlatformPayload(*ExistingPermanentPayloadID);
1097 Если (Payload.PipeIdx > 1)
1100   Завершает вызов без значения
1103 Объявляет — const uint64* ExistingPlatformContextMapping = PlatformToRHIContext.Find(PlatformContextID);
1104 Если (!ExistingPlatformContextMapping)
1106   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got add payload event for unknown platform context ID %llx.", PlatformContextID)
1107   Завершает вызов без значения
1110 Объявляет — const uint32* ExistingRHIContextMapping = LiveRHIContexts.Find(*ExistingPlatformContextMapping);
1111 Если (!ExistingRHIContextMapping)
1114   Если (ThreadID != GameThreadID)
1116     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got add payload event for platform context ID %llx which maps to RHI context ID %llx, but the RHI context isn't live.", PlatformContextID, *ExistingPlatformContextMapping)
1118   Завершает вызов без значения
1121 Объявляет — const uint32 TranslateJobID = *ExistingRHIContextMapping;
1122 Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(TranslateJobID);
1124 Объявляет — FRHITranslateContext& TranslateContext = TranslateJob.Contexts[Payload.PipeIdx];
1125 Если (TranslateContext.RHIContextID != *ExistingPlatformContextMapping)
1127   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got add payload event for platform context ID 0x%llx, payload ID 0x%llx, but the context on pipe %u is 0x%llx, not 0x%llx. Ignoring.", PlatformContextID, PayloadID, Payload.PipeIdx, TranslateContext.RHIContextID, *ExistingPlatformContextMapping)
1129   Завершает вызов без значения
1132 Вызывает TranslateContext.PayloadIDs.Emplace(*ExistingPermanentPayloadID)
1134 Записывает в Payload.TranslateEvent.ParentItemID значение TranslateJobID
1135 Записывает в Payload.TranslateEvent.ItemID значение TranslateContext.PayloadIDs.Num() - 1
```

<a id="sym-589426"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListOp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1138 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessCommandListOp(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1138–1180

```
1140 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1141 Объявляет — const uint64 PlatformCmdListID = EventData.GetValue<uint64>("PlatformCmdListID");
1142 Объявляет — const uint8 Op = EventData.GetValue<uint8>("Op");
1144 Объявляет — FPlatformPayload* Payload = FindPlatformPayload(PayloadID, TEXT("command list op"), ThreadID);
1145 Если (!Payload)
1147   Завершает вызов без значения
1150 Выбор ветви — switch (Op)
1152   Ветка CommandListOp_Open
1154     Вызывает Payload->CmdLists.Emplace(PlatformCmdListID)
1155     Выходит из ближайшего цикла или switch — break;
1158   Ветка CommandListOp_Close
1161     Записывает в Payload->EndTime значение FMath::Max(Timestamp, Payload->EndTime)
1162     Если (Payload->TranslateEvent.ParentItemID != INVALID_EVENT_ID)
1164       Объявляет — FRHITranslateTask& TranslateJob = Provider.EditRHITranslateTask(Payload->TranslateEvent.ParentItemID);
1165       Если (TranslateJob.EndTime != 0.0)
1167         Записывает в Payload->EndTime значение FMath::Min(Payload->EndTime, TranslateJob.EndTime)
1170     Выходит из ближайшего цикла или switch — break;
1173   Ветка default
1175     Вызывает UE_LOGF(LogRenderTrace, Warning, "Got command list open event for payload ID %llx, command list ID %llx with unknown op code %u.", PayloadID, PlatformCmdListID, Op)
1177     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-589427"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSyncPointOp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1182 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSyncPointOp(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1182–1210

```
1184 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1185 Объявляет — const uint64 SyncPointID = EventData.GetValue<uint64>("SyncPointID");
1186 Объявляет — const uint8 SyncPointType = EventData.GetValue<uint8>("SyncPointType");
1187 Объявляет — const uint8 Op = EventData.GetValue<uint8>("Op");
1189 Объявляет — FPlatformPayload* Payload = FindPlatformPayload(PayloadID, TEXT("sync point op"), ThreadID);
1190 Если (!Payload)
1192   Завершает вызов без значения
1195 Объявляет — const uint32* ExistingSyncPointID = LiveSyncPoints.Find(SyncPointID);
1196 Объявляет — uint32 PermanentSyncPointID;
1197 Если (!ExistingSyncPointID)
1199   Объявляет — TPair<uint32, FSyncPoint&> NewSyncPoint = Provider.AddSyncPoint(SyncPointID, static_cast<ESyncPointType>(SyncPointType));
1200   Записывает в PermanentSyncPointID значение NewSyncPoint.Key
1201   Вызывает LiveSyncPoints.Add(SyncPointID, PermanentSyncPointID)
1203 Иначе
1205   Записывает в PermanentSyncPointID значение *ExistingSyncPointID
1208 Объявляет — auto& SyncPointList = (Op == 0) ? Payload->WaitSyncPoints : Payload->SignalSyncPoints;
1209 Вызывает SyncPointList.Add(PermanentSyncPointID)
```

<a id="sym-589428"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessManualFenceOp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1212 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessManualFenceOp(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1212–1243

```
1214 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1215 Объявляет — const uint64 FenceID = EventData.GetValue<uint64>("FenceID");
1216 Объявляет — const uint64 FenceVal = EventData.GetValue<uint64>("FenceVal");
1217 Объявляет — const uint8 Op = EventData.GetValue<uint8>("Op");
1219 Объявляет — FPlatformPayload* Payload = FindPlatformPayload(PayloadID, TEXT("manual fence op"), ThreadID);
1220 Если (!Payload)
1222   Завершает вызов без значения
1225 Объявляет — const uint32* ExistingSyncPointID = ManualSyncPoints.Find(FenceID);
1226 Объявляет — uint32 PermanentSyncPointID;
1227 Если (!ExistingSyncPointID)
1229   Объявляет — TPair<uint32, FSyncPoint&> NewSyncPoint = Provider.AddSyncPoint(FenceID, ESyncPointType::Manual);
1230   Записывает в PermanentSyncPointID значение NewSyncPoint.Key
1231   Записывает в NewSyncPoint.Value.ResolvedValue значение FenceVal
1232   Вызывает ManualSyncPoints.Add(FenceID, PermanentSyncPointID)
1234 Иначе
1236   Записывает в PermanentSyncPointID значение *ExistingSyncPointID
1237   Объявляет — FSyncPoint& ExistingSyncPoint = Provider.EditSyncPoint(PermanentSyncPointID);
1238   Записывает в ExistingSyncPoint.ResolvedValue значение FenceVal
1241 Объявляет — auto& SyncPointList = (Op == 0) ? Payload->WaitSyncPoints : Payload->SignalSyncPoints;
1242 Вызывает SyncPointList.Add(PermanentSyncPointID)
```

<a id="sym-589429"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessSubmissionQueueEnter

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1245 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessSubmissionQueueEnter(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1245–1255

```
1247 Если (PendingSubmissionBatchID != INVALID_EVENT_ID)
1249   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got new submission batch event while the previous one is still open, merging.")
1250   Завершает вызов без значения
1253 Объявляет — TPair<uint32, FSubmissionBatch&> NewSubmissionBatch = Provider.AddSubmissionBatch(ThreadID, Timestamp);
1254 Записывает в PendingSubmissionBatchID значение NewSubmissionBatch.Key
```

<a id="sym-589430"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitYieldOnUnresolvedSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1269 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitYieldOnUnresolvedSyncPoint(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1269–1276

```
1271 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1272 Объявляет — uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1273 Объявляет — uint64 SyncPointID = EventData.GetValue<uint64>("SyncPointID");
1275 Вызывает ADD_SUBMIT_EVENT(YieldSyncPoint, PayloadID, SyncPointID)
```

<a id="sym-589431"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitYieldOnUnresolvedManualFence

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1278 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitYieldOnUnresolvedManualFence(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1278–1286

```
1280 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1281 Объявляет — uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1282 Объявляет — uint64 FenceID = EventData.GetValue<uint64>("FenceID");
1283 Объявляет — uint64 FenceValue = EventData.GetValue<uint64>("FenceValue");
1285 Вызывает ADD_SUBMIT_EVENT(YieldManualFence, PayloadID, FenceID, FenceValue)
```

<a id="sym-589432"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitWaitQueueFence

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1288 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitWaitQueueFence(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1288–1296

```
1290 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1291 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("ExecutingQueue");
1292 Объявляет — const uint8 WaitOnQueue = EventData.GetValue<uint8>("WaitOnQueue");
1293 Объявляет — const uint64 Value = EventData.GetValue<uint64>("Value");
1295 Вызывает ADD_SUBMIT_EVENT(WaitQueueFence, PayloadID, WaitOnQueue, Value)
```

<a id="sym-589433"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitWaitManualFence

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1298 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitWaitManualFence(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1298–1306

```
1300 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1301 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("ExecutingQueue");
1302 Объявляет — const uint64 FenceID = EventData.GetValue<uint64>("FenceID");
1303 Объявляет — const uint64 Value = EventData.GetValue<uint64>("Value");
1305 Вызывает ADD_SUBMIT_EVENT(WaitManualFence, PayloadID, FenceID, Value)
```

<a id="sym-589434"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitPlatformCommandLists

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1308 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitPlatformCommandLists(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1308–1333

```
1310 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1311 Объявляет — TConstArrayView<uint64> PayloadIDs = EventData.GetArrayView<uint64>("PayloadIDs");
1312 Объявляет — TConstArrayView<uint64> CmdListIDs = EventData.GetArrayView<uint64>("PlatformCmdListIDs");
1314 Объявляет — TArray<uint32> PayloadPermanentIDs;
1315 Вызывает PayloadPermanentIDs.Reserve(PayloadIDs.Num())
1316 Перебор — for (uint64 PayloadID : PayloadIDs)
1318   Объявляет — const uint32* ExistingPermanentID = LivePlatformPayloads.Find(PayloadID);
1319   Если (ExistingPermanentID)
1321     Вызывает PayloadPermanentIDs.Add(*ExistingPermanentID)
1325 Вызывает ADD_SUBMIT_EVENT(Execute, PayloadPermanentIDs, CmdListIDs)
1327 Перебор — for (uint32 PayloadID : PayloadPermanentIDs)
1329   Объявляет — FPlatformPayload& Payload = Provider.EditPlatformPayload(PayloadID);
1330   Записывает в Payload.ExecutionEvent.ParentItemID значение PendingSubmissionBatchID
1331   Записывает в Payload.ExecutionEvent.ItemID значение Batch.Events.Num() - 1
```

<a id="sym-589435"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitSignalManualFence

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1335 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitSignalManualFence(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1335–1343

```
1337 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1338 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1339 Объявляет — const uint64 FenceID = EventData.GetValue<uint64>("FenceID");
1340 Объявляет — const uint64 Value = EventData.GetValue<uint64>("Value");
1342 Вызывает ADD_SUBMIT_EVENT(SignalManualFence, PayloadID, FenceID, Value)
```

<a id="sym-589436"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitSignalQueueFence

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1345 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitSignalQueueFence(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1345–1352

```
1347 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1348 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1349 Объявляет — const uint64 Value = EventData.GetValue<uint64>("Value");
1351 Вызывает ADD_SUBMIT_EVENT(SignalQueueFence, PayloadID, Value)
```

<a id="sym-589437"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitResolveSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1354 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessSubmitResolveSyncPoint(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1354–1386

```
1356 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1357 Объявляет — const uint64 PayloadID = EventData.GetValue<uint64>("PayloadID");
1358 Объявляет — const uint64 SyncPointID = EventData.GetValue<uint64>("SyncPointID");
1359 Объявляет — const uint64 Value = EventData.GetValue<uint64>("Value");
1361 Объявляет — const uint32* PermanentSyncPointID = LiveSyncPoints.Find(SyncPointID);
1362 Если (!PermanentSyncPointID)
1364   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got resolve sync point event for unknown sync point ID %llx.", SyncPointID)
1365   Завершает вызов без значения
1368 Объявляет — const uint32* PermanentPayloadID = LivePlatformPayloads.Find(PayloadID);
1369 Если (!PermanentPayloadID)
1371   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got resolve sync point event for sync point ID %llx with unknown payload ID %llx.", SyncPointID, PayloadID)
1372   Завершает вызов без значения
1375 Вызывает ADD_SUBMIT_EVENT(ResolveSyncPoint, *PermanentPayloadID, *PermanentSyncPointID, Value)
1377 Объявляет — FSyncPoint& SyncPoint = Provider.EditSyncPoint(*PermanentSyncPointID);
1378 Вызывает check(SyncPoint.ResolvedValue == 0)
1379 Записывает в SyncPoint.ResolvedValue значение Value
1380 Записывает в SyncPoint.ResolvedByPayload значение *PermanentPayloadID
1382 Объявляет — FPlatformPayload& Payload = Provider.EditPlatformPayload(*PermanentPayloadID);
1383 Вызывает Payload.ResolveSyncPointEvents.Emplace(Batch.Events.Num() - 1, PendingSubmissionBatchID)
1385 Вызывает LiveSyncPoints.Remove(SyncPointID)
```

<a id="sym-589438"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1388 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingSubmissionBatch(double Timestamp,uint8 ExitStatus)
```

AST · строки 1388–1409

```
1390 Вызывает check(PendingSubmissionBatchID != INVALID_EVENT_ID)
1392 Объявляет — FSubmissionBatch& Batch = Provider.EditSubmissionBatch(PendingSubmissionBatchID);
1393 Вызывает check(Batch.EndTime == 0.0)
1394 Записывает в Batch.EndTime значение Timestamp
1395 Записывает в Batch.ExitStatus значение ExitStatus
1397 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditSubmissionQueueTimeline();
1398 Вызывает Timeline.AppendBeginEvent(Batch.StartTime, FRenderTraceEvent(PendingSubmissionBatchID))
1399 Цикл — for (int EventIdx = 0; EventIdx < Batch.Events.Num(); ++EventIdx)
1401   Объявляет — const FSubmissionEvent& Event = Batch.Events[EventIdx];
1402   Вызывает Timeline.AppendBeginEvent(Event.Timestamp, FRenderTraceEvent(EventIdx, PendingSubmissionBatchID))
1403   Объявляет — const double EventEndTime = EventIdx < Batch.Events.Num() - 1 ? Batch.Events[EventIdx + 1].Timestamp : Batch.EndTime;
1404   Вызывает Timeline.AppendEndEvent(EventEndTime)
1406 Вызывает Timeline.AppendEndEvent(Batch.EndTime)
1408 Записывает в PendingSubmissionBatchID значение INVALID_EVENT_ID
```

<a id="sym-589439"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessSubmissionQueueExit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1411 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessSubmissionQueueExit(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1411–1421

```
1413 Если (PendingSubmissionBatchID == INVALID_EVENT_ID)
1415   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end submission batch event with no open batch, ignoring.")
1416   Завершает вызов без значения
1419 Объявляет — const uint8 ExitStatus = EventData.GetValue<uint8>("Status");
1420 Вызывает EndPendingSubmissionBatch(Timestamp, ExitStatus)
```

<a id="sym-589440"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessInterruptQueueEnter

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1425 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessInterruptQueueEnter(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1425–1435

```
1427 Если (PendingInterruptWakeUpID != INVALID_EVENT_ID)
1429   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got new interrupt wake up event while the previous one is still open, merging.")
1430   Завершает вызов без значения
1433 Объявляет — TPair<uint32, FInterruptWakeUp&> NewWakeUp = Provider.AddInterruptWakeUp(ThreadID, Timestamp);
1434 Записывает в PendingInterruptWakeUpID значение NewWakeUp.Key
```

<a id="sym-589441"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessInterruptQueueFenceSignaled

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1437 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessInterruptQueueFenceSignaled(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1437–1465

```
1439 Объявляет — const uint8 Queue = EventData.GetValue<uint8>("Queue");
1440 Объявляет — const uint64 PendingPayloadID = EventData.GetValue<uint64>("PendingPayloadID");
1441 Объявляет — const uint64 CurrentFenceValue = EventData.GetValue<uint64>("CurrentFenceValue");
1442 Объявляет — const uint64 LastCPUSignaledFenceValue = EventData.GetValue<uint64>("LastCPUSignaledFenceValue");
1444 Если (PendingInterruptWakeUpID == INVALID_EVENT_ID)
1446   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got fence signaled event with no open interrupt wake up, ignoring.")
1447   Завершает вызов без значения
1450 Объявляет — const uint32* ExistingPermanentID = LivePlatformPayloads.Find(PendingPayloadID);
1451 Если (!ExistingPermanentID)
1453   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got fence signaled event for unknown payload 0x%llx, ignoring.", PendingPayloadID)
1454   Завершает вызов без значения
1457 Объявляет — FInterruptWakeUp& WakeUp = Provider.EditInterruptWakeUp(PendingInterruptWakeUpID);
1458 Вызывает WakeUp.SignalEvents.Emplace(Timestamp, Queue, *ExistingPermanentID, CurrentFenceValue, LastCPUSignaledFenceValue)
1460 Объявляет — FPlatformPayload& Payload = Provider.EditPlatformPayload(*ExistingPermanentID);
1461 Записывает в Payload.InterruptEvent.ParentItemID значение PendingInterruptWakeUpID
1462 Записывает в Payload.InterruptEvent.ItemID значение WakeUp.SignalEvents.Num() - 1
1464 Вызывает LivePlatformPayloads.Remove(PendingPayloadID)
```

<a id="sym-589442"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1467 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingInterruptWakeUp(double Timestamp,uint8 ExitStatus)
```

AST · строки 1467–1488

```
1469 Вызывает check(PendingInterruptWakeUpID != INVALID_EVENT_ID)
1471 Объявляет — FInterruptWakeUp& WakeUp = Provider.EditInterruptWakeUp(PendingInterruptWakeUpID);
1472 Вызывает check(WakeUp.EndTime == 0.0)
1473 Записывает в WakeUp.EndTime значение Timestamp
1474 Записывает в WakeUp.ExitStatus значение ExitStatus
1476 Объявляет — IRenderTraceProvider::TEventTimeline& Timeline = Provider.EditInterruptTimeline();
1477 Вызывает Timeline.AppendBeginEvent(WakeUp.StartTime, FRenderTraceEvent(PendingInterruptWakeUpID))
1478 Цикл — for (int EventIdx = 0; EventIdx < WakeUp.SignalEvents.Num(); ++EventIdx)
1480   Объявляет — const FInterruptFenceSignaledEvent& Event = WakeUp.SignalEvents[EventIdx];
1481   Вызывает Timeline.AppendBeginEvent(Event.Timestamp, FRenderTraceEvent(EventIdx, PendingInterruptWakeUpID))
1482   Объявляет — const double EventEndTime = EventIdx < WakeUp.SignalEvents.Num() - 1 ? WakeUp.SignalEvents[EventIdx + 1].Timestamp : WakeUp.EndTime;
1483   Вызывает Timeline.AppendEndEvent(EventEndTime)
1485 Вызывает Timeline.AppendEndEvent(WakeUp.EndTime)
1487 Записывает в PendingInterruptWakeUpID значение INVALID_EVENT_ID
```

<a id="sym-589443"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessInterruptQueueExit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1490 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessProcessInterruptQueueExit(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

AST · строки 1490–1500

```
1492 Если (PendingInterruptWakeUpID == INVALID_EVENT_ID)
1494   Вызывает UE_LOGF(LogRenderTrace, Warning, "Got end interrupt wake up event with no open event, ignoring.")
1495   Завершает вызов без значения
1498 Объявляет — const uint8 ExitStatus = EventData.GetValue<uint8>("Status");
1499 Вызывает EndPendingInterruptWakeUp(Timestamp, ExitStatus)
```

<a id="sym-589444"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1502 · function

```
bool UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs()
```

AST · строки 1502–1545

```
1505 Если (GameThreadID != 0 && RenderThreadID != 0 && RHIThreadID != 0)
1507   Возвращает false
1510 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1511 Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(Session);
1512 Если (ThreadProvider.GetModCount() == LastThreadProviderModCount)
1515   Возвращает false
1518 Объявляет — bool bThreadAdded = false;
1519 Вызывает ThreadProvider.EnumerateThreads([this, &bThreadAdded](const TraceServices::FThreadInfo& ThreadInfo) { if (FCString::Strcmp(ThreadInfo.Name, TEXT("GameThread")) == 0) { GameThreadID = ThreadInfo.Id; } else if (FCString::Strncmp(ThreadInfo.Name, TEXT("RenderThread"), 12) == 0) { if (RenderThreadID == 0) { RenderThreadID = ThreadInfo.Id; bThreadAdded = true; } } else if (FCString::Strncmp(ThreadInfo.Name, TEXT("RHIThread"), 9) == 0) { if (RHIThreadID == 0) { RHIThreadID = ThreadInfo.Id; bThreadAdded = true; } } })
1543 Записывает в LastThreadProviderModCount значение ThreadProvider.GetModCount()
1544 Возвращает bThreadAdded
```

<a id="sym-589445"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs::__anone53253740202

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1520 · function

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs::__anone53253740202(const TraceServices::FThreadInfo& ThreadInfo)
```

Лямбда AST · строки 1520–1541

```
1519 Захват лямбды — [this, &bThreadAdded]
1521 Если (FCString::Strcmp(ThreadInfo.Name, TEXT("GameThread")) == 0)
1523   Записывает в GameThreadID значение ThreadInfo.Id
1525 Иначе
1525   Если (FCString::Strncmp(ThreadInfo.Name, TEXT("RenderThread"), 12) == 0)
1527     Если (RenderThreadID == 0)
1529       Записывает в RenderThreadID значение ThreadInfo.Id
1530       Записывает в bThreadAdded значение true
1533   Иначе
1533     Если (FCString::Strncmp(ThreadInfo.Name, TEXT("RHIThread"), 9) == 0)
1535       Если (RHIThreadID == 0)
1537         Записывает в RHIThreadID значение ThreadInfo.Id
1538         Записывает в bThreadAdded значение true
```

<a id="sym-589446"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1547 · function

```
bool UE::RenderTraceInsights::FRenderTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & EventContext)
```

AST · строки 1547–1637

```
1549 Вызывает LLM_SCOPE_BYNAME(TEXT("Insights/FRenderTraceAnalyzer"))
1551 Объявляет — const FEventData& EventData = EventContext.EventData;
1552 Объявляет — const uint32 ThreadID = EventContext.ThreadInfo.GetId();
1553 Объявляет — const double Timestamp = EventContext.EventTime.AsSeconds(EventData.GetValue<uint64>("Timestamp"));
1555 Объявляет — bool bThreadAdded = CacheThreadIDs();
1557 Записывает в FinalTimestamp значение FMath::Max(Timestamp, FinalTimestamp)
1559 Объявляет — double CurrentDuration;
1561 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(Session);
1562 Записывает в CurrentDuration значение Session.GetDurationSeconds()
1565 Если (FinalTimestamp - CurrentDuration > 5.0)
1567   Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
1568   Вызывает Session.UpdateDurationSeconds(FinalTimestamp)
1571 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
1573 Если (bThreadAdded)
1578   Если (RenderThreadID != 0)
1580     Вызывает Provider.EditRDGThreadTimeline(RenderThreadID)
1583   Если (RHIThreadID != 0)
1585     Вызывает Provider.EditRHITranslateThreadTimeline(RHIThreadID)
1589 Операция — #define DISPATCH_EVENT(Name) case Packet_##Name: Process##Name(EventData, ThreadID, Timestamp); break
1591 Выбор ветви — switch (RouteId)
1593   Вызывает DISPATCH_EVENT(CommandListCreated)
1594   Вызывает DISPATCH_EVENT(CommandListDetach)
1595   Вызывает DISPATCH_EVENT(CommandListFinishRecording)
1596   Вызывает DISPATCH_EVENT(CommandListDestroyed)
1597   Вызывает DISPATCH_EVENT(AddDispatchPassCommandList)
1598   Вызывает DISPATCH_EVENT(SubmitCommandLists)
1599   Вызывает DISPATCH_EVENT(SplitTranslateJob)
1600   Вызывает DISPATCH_EVENT(DispatchCommandList)
1601   Вызывает DISPATCH_EVENT(BeginTranslateCommandList)
1602   Вызывает DISPATCH_EVENT(ActivatePipelines)
1603   Вызывает DISPATCH_EVENT(SetTranslateContext)
1604   Вызывает DISPATCH_EVENT(EndTranslateCommandList)
1605   Вызывает DISPATCH_EVENT(FinalizeTranslateJob)
1606   Вызывает DISPATCH_EVENT(SubmitTranslateJobs)
1607   Вызывает DISPATCH_EVENT(AssociateContext)
1608   Вызывает DISPATCH_EVENT(PayloadCreated)
1609   Вызывает DISPATCH_EVENT(AddPayload)
1610   Вызывает DISPATCH_EVENT(CommandListOp)
1611   Вызывает DISPATCH_EVENT(SyncPointOp)
1612   Вызывает DISPATCH_EVENT(ManualFenceOp)
1613   Вызывает DISPATCH_EVENT(ProcessSubmissionQueueEnter)
1614   Вызывает DISPATCH_EVENT(SubmitYieldOnUnresolvedSyncPoint)
1615   Вызывает DISPATCH_EVENT(SubmitYieldOnUnresolvedManualFence)
1616   Вызывает DISPATCH_EVENT(SubmitWaitQueueFence)
1617   Вызывает DISPATCH_EVENT(SubmitWaitManualFence)
1618   Вызывает DISPATCH_EVENT(SubmitPlatformCommandLists)
1619   Вызывает DISPATCH_EVENT(SubmitSignalManualFence)
1620   Вызывает DISPATCH_EVENT(SubmitSignalQueueFence)
1621   Вызывает DISPATCH_EVENT(SubmitResolveSyncPoint)
1622   Вызывает DISPATCH_EVENT(ProcessSubmissionQueueExit)
1623   Вызывает DISPATCH_EVENT(ProcessInterruptQueueEnter)
1624   Вызывает DISPATCH_EVENT(InterruptQueueFenceSignaled)
1625   Вызывает DISPATCH_EVENT(ProcessInterruptQueueExit)
1627   Ветка Packet_RDGPassNameSpec
1627     Вызывает ProcessRDGPassNameSpec(EventData, ThreadID, Timestamp)
1627     Выходит из ближайшего цикла или switch — break;
1628   Ветка Packet_BeginExecuteRDGPass
1628     Вызывает ProcessBeginExecuteRDGPass(EventData, ThreadID, Timestamp, false)
1628     Выходит из ближайшего цикла или switch — break;
1629   Ветка Packet_BeginExecuteDispatchPass
1629     Вызывает ProcessBeginExecuteRDGPass(EventData, ThreadID, Timestamp, true)
1629     Выходит из ближайшего цикла или switch — break;
1630   Ветка Packet_EndExecuteRDGPass
1630     Вызывает ProcessEndExecuteRDGPass(EventData, ThreadID, Timestamp, false)
1630     Выходит из ближайшего цикла или switch — break;
1631   Ветка Packet_EndExecuteDispatchPass
1631     Вызывает ProcessEndExecuteRDGPass(EventData, ThreadID, Timestamp, true)
1631     Выходит из ближайшего цикла или switch — break;
1634 Операция — #undef DISPATCH_EVENT
1636 Возвращает true
```

<a id="sym-589447"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisEnd

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.cpp, строка 1639 · function

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 1639–1721

```
1642 Объявляет — TraceServices::FAnalysisSessionEditScope SessionEditScope(Session);
1643 Вызывает Session.UpdateDurationSeconds(FinalTimestamp)
1646 Объявляет — TraceServices::FProviderEditScopeLock ProviderEditScope(Provider);
1649 Объявляет — const double Timestamp = std::numeric_limits<double>::infinity();
1652 Если (!LiveRDGPasses.IsEmpty())
1654   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending RDG passes, force-closing them.", LiveRDGPasses.Num())
1655   Перебор — for (const auto& Pair : LiveRDGPasses)
1657     Вызывает EndRDGPassExecute(Pair.Value, Timestamp)
1659   Вызывает LiveRDGPasses.Empty()
1662 Если (!LiveCommandLists.IsEmpty())
1664   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending RHI command lists, force-closing them.", LiveCommandLists.Num())
1665   Перебор — for (const auto& Pair : LiveCommandLists)
1667     Вызывает EndCommandList(Pair.Value, Timestamp)
1669   Вызывает LiveCommandLists.Empty()
1672 Если (!LiveTranslateJobs.IsEmpty())
1674   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending translate jobs, force-closing them.", LiveTranslateJobs.Num())
1675   Перебор — for (const auto& Pair : LiveTranslateJobs)
1677     Вызывает EndTranslateTask(Pair.Value.PermanentID, Timestamp)
1679   Вызывает LiveTranslateJobs.Empty()
1682 Если (!LiveRHIContexts.IsEmpty())
1684   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending RHI contexts.", LiveRHIContexts.Num())
1685   Вызывает LiveRHIContexts.Empty()
1688 Вызывает PlatformToRHIContext.Empty()
1690 Если (!PendingRTSubmitIDs.IsEmpty())
1692   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending render thread submits.", PendingRTSubmitIDs.Num())
1693   Вызывает PendingRTSubmitIDs.Empty()
1696 Если (!LivePlatformPayloads.IsEmpty())
1698   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending platform payloads.", LivePlatformPayloads.Num())
1699   Вызывает LivePlatformPayloads.Empty()
1702 Если (!LiveSyncPoints.IsEmpty())
1704   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended with %u pending sync points.", LiveSyncPoints.Num())
1705   Вызывает LiveSyncPoints.Empty()
1708 Вызывает ManualSyncPoints.Empty()
1710 Если (PendingSubmissionBatchID != INVALID_EVENT_ID)
1712   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended a pending submission batch, force-closing it.")
1713   Вызывает EndPendingSubmissionBatch(Timestamp, 0)
1716 Если (PendingInterruptWakeUpID != INVALID_EVENT_ID)
1718   Вызывает UE_LOGF(LogRenderTrace, Warning, "Analysis ended a pending interrupt wake up, force-closing it.")
1719   Вызывает EndPendingInterruptWakeUp(Timestamp, 0)
```

<a id="sym-589448"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::FRenderTraceAnalyzer

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 18 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::FRenderTraceAnalyzer(TraceServices::IAnalysisSession & InSession,IEditableRenderTraceProvider & InProvider)
```

[Разбор связанной реализации](symbols-0590.md#sym-589395)

<a id="sym-589449"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisBegin

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 20 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589396)

<a id="sym-589450"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisEnd

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 21 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::OnAnalysisEnd()
```

[Разбор связанной реализации](symbols-0590.md#sym-589447)

<a id="sym-589451"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::OnEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 22 · prototype

```
bool UE::RenderTraceInsights::FRenderTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & EventContext)
```

[Разбор связанной реализации](symbols-0590.md#sym-589446)

<a id="sym-589452"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::FLiveTranslateJob::FLiveTranslateJob

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 69 · function

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::FLiveTranslateJob::FLiveTranslateJob(uint32 InPermanentID)
```

AST · строки 69–69

```
69 Инициализирует — : PermanentID(InPermanentID)
69 Пустое тело функции.
```

<a id="sym-589453"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::BeginCmdListExecute

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 95 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::BeginCmdListExecute(uint64 CmdListAppID,uint32 PermanentPassID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589397)

<a id="sym-589454"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndRDGPassExecute

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 96 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndRDGPassExecute(uint32 PermanentPassID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589398)

<a id="sym-589455"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::AddCommandListToTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 97 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::AddCommandListToTimeline(uint32 PermanentCmdListID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589399)

<a id="sym-589456"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 98 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndCommandList(uint32 PermanentCmdListID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589400)

<a id="sym-589457"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 99 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::AddTranslateTasksToTimeline(uint32 ThreadID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589401)

<a id="sym-589458"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndTranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 100 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndTranslateTask(uint32 PermanentTaskID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589403)

<a id="sym-589459"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 101 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingSubmissionBatch(double Timestamp,uint8 ExitStatus)
```

[Разбор связанной реализации](symbols-0590.md#sym-589438)

<a id="sym-589460"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 102 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::EndPendingInterruptWakeUp(double Timestamp,uint8 ExitStatus)
```

[Разбор связанной реализации](symbols-0590.md#sym-589442)

<a id="sym-589461"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::GetTranslateJobForCmdList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 103 · prototype

```
FRHITranslateTask * UE::RenderTraceInsights::FRenderTraceAnalyzer::GetTranslateJobForCmdList(uint64 CmdListID,const TCHAR * EventName,uint32 ThreadID,uint32 * OutTranslateJobID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589417)

<a id="sym-589462"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::FindPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 104 · prototype

```
FPlatformPayload * UE::RenderTraceInsights::FRenderTraceAnalyzer::FindPlatformPayload(uint64 PayloadID,const TCHAR * EventName,uint32 ThreadID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589404)

<a id="sym-589463"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 105 · prototype

```
bool UE::RenderTraceInsights::FRenderTraceAnalyzer::CacheThreadIDs()
```

[Разбор связанной реализации](symbols-0590.md#sym-589444)

<a id="sym-589464"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 108 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(CommandListCreated)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589465"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 109 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(CommandListDetach)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589466"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 110 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(CommandListFinishRecording)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589467"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 111 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(CommandListDestroyed)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589468"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 112 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(AddDispatchPassCommandList)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589469"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 113 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitCommandLists)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589470"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 114 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SplitTranslateJob)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589471"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 115 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(DispatchCommandList)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589472"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 116 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(BeginTranslateCommandList)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589473"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 117 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ActivatePipelines)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589474"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 118 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SetTranslateContext)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589475"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 119 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(EndTranslateCommandList)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589476"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 120 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(FinalizeTranslateJob)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589477"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 121 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitTranslateJobs)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589478"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 122 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(AssociateContext)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589479"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 123 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(PayloadCreated)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589480"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 124 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(AddPayload)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589481"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 125 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(CommandListOp)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589482"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 126 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SyncPointOp)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589483"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 127 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ManualFenceOp)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589484"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 128 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ProcessSubmissionQueueEnter)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589485"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 129 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitYieldOnUnresolvedSyncPoint)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589486"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 130 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitYieldOnUnresolvedManualFence)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589487"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 131 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitWaitQueueFence)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589488"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 132 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitWaitManualFence)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589489"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 133 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitPlatformCommandLists)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589490"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 134 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitSignalManualFence)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589491"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 135 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitSignalQueueFence)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589492"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 136 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(SubmitResolveSyncPoint)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589493"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 137 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ProcessSubmissionQueueExit)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589494"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 138 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ProcessInterruptQueueEnter)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589495"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 139 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(InterruptQueueFenceSignaled)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589496"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 140 · prototype

```
UE::RenderTraceInsights::FRenderTraceAnalyzer::DECLARE_EVENT_PROCESSING_FUNC(ProcessInterruptQueueExit)
```

[Одноимённые определения макроса](macros.md#macro-307)

<a id="sym-589497"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginExecuteRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 144 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessBeginExecuteRDGPass(const FEventData & EventData,uint32 ThreadID,double Timestamp,bool bIsDispatch)
```

[Разбор связанной реализации](symbols-0590.md#sym-589410)

Комментарий исходника

```
These are shared between regular and dispatch RDG passes so they have different signatures from the other event processing methods.
```

<a id="sym-589498"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndExecuteRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 145 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessEndExecuteRDGPass(const FEventData & EventData,uint32 ThreadID,double Timestamp,bool bIsDispatch)
```

[Разбор связанной реализации](symbols-0590.md#sym-589411)

<a id="sym-589499"></a>

## UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessRDGPassNameSpec

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceAnalyzer.h, строка 146 · prototype

```
void UE::RenderTraceInsights::FRenderTraceAnalyzer::ProcessRDGPassNameSpec(const FEventData & EventData,uint32 ThreadID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589409)

<a id="sym-589500"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::Get

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.cpp, строка 13 · function

```
FRenderTraceInsightsModule & UE::RenderTraceInsights::FRenderTraceInsightsModule::Get()
```

Границы Ctags · строки 13–16

```
15 Возвращает FModuleManager::LoadModuleChecked<FRenderTraceInsightsModule>("RenderTraceInsights")
```

<a id="sym-589501"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::StartupModule

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.cpp, строка 18 · function

```
void UE::RenderTraceInsights::FRenderTraceInsightsModule::StartupModule()
```

AST · строки 18–22

```
20 Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
21 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-589502"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::ShutdownModule

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.cpp, строка 24 · function

```
void UE::RenderTraceInsights::FRenderTraceInsightsModule::ShutdownModule()
```

AST · строки 24–28

```
26 Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &TraceModule)
27 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::Insights::Timing::TimingViewExtenderFeatureName, &TimingViewExtender)
```

<a id="sym-589503"></a>

## IMPLEMENT_MODULE

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.cpp, строка 33 · prototype

```
IMPLEMENT_MODULE(UE::RenderTraceInsights::FRenderTraceInsightsModule,RenderTraceInsights)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-589504"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::Get

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.h, строка 18 · prototype

```
FRenderTraceInsightsModule & UE::RenderTraceInsights::FRenderTraceInsightsModule::Get()
```

[Разбор связанной реализации](symbols-0590.md#sym-589500)

<a id="sym-589505"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::StartupModule

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.h, строка 21 · prototype

```
void UE::RenderTraceInsights::FRenderTraceInsightsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589501)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-589506"></a>

## UE::RenderTraceInsights::FRenderTraceInsightsModule::ShutdownModule

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceInsightsModule.h, строка 22 · prototype

```
void UE::RenderTraceInsights::FRenderTraceInsightsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589502)

<a id="sym-589507"></a>

## UE::RenderTraceInsights::DEFINE_LOG_CATEGORY

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.cpp, строка 12 · prototype

```
UE::RenderTraceInsights::DEFINE_LOG_CATEGORY(LogRenderTrace)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-589508"></a>

## UE::RenderTraceInsights::FRenderTraceModule::GetModuleInfo

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.cpp, строка 16 · function

```
void UE::RenderTraceInsights::FRenderTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

AST · строки 16–20

```
18 Записывает в OutModuleInfo.Name значение ModuleName
19 Записывает в OutModuleInfo.DisplayName значение TEXT("RenderTrace")
```

<a id="sym-589509"></a>

## UE::RenderTraceInsights::FRenderTraceModule::OnAnalysisBegin

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.cpp, строка 22 · function

```
void UE::RenderTraceInsights::FRenderTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & InSession)
```

AST · строки 22–28

```
24 Объявляет — TSharedPtr<FRenderTraceProvider> Provider = MakeShared<FRenderTraceProvider>(InSession);
25 Вызывает InSession.AddProvider(FRenderTraceProvider::ProviderName, Provider)
27 Вызывает InSession.AddAnalyzer(new FRenderTraceAnalyzer(InSession, *Provider))
```

<a id="sym-589510"></a>

## UE::RenderTraceInsights::FRenderTraceModule::GetLoggers

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.cpp, строка 30 · function

```
void UE::RenderTraceInsights::FRenderTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

AST · строки 30–33

```
32 Вызывает OutLoggers.Add(TEXT("RenderTrace"))
```

<a id="sym-589511"></a>

## UE::RenderTraceInsights::DECLARE_LOG_CATEGORY_EXTERN

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.h, строка 12 · prototype

```
UE::RenderTraceInsights::DECLARE_LOG_CATEGORY_EXTERN(LogRenderTrace,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-589512"></a>

## UE::RenderTraceInsights::FRenderTraceModule::GetModuleInfo

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.h, строка 18 · prototype

```
void UE::RenderTraceInsights::FRenderTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0590.md#sym-589508)

Комментарий исходника

```
~ Begin TraceServices::IModule interface
```

<a id="sym-589513"></a>

## UE::RenderTraceInsights::FRenderTraceModule::OnAnalysisBegin

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.h, строка 19 · prototype

```
void UE::RenderTraceInsights::FRenderTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0590.md#sym-589509)

<a id="sym-589514"></a>

## UE::RenderTraceInsights::FRenderTraceModule::GetLoggers

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.h, строка 20 · prototype

```
void UE::RenderTraceInsights::FRenderTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0590.md#sym-589510)

<a id="sym-589515"></a>

## UE::RenderTraceInsights::FRenderTraceModule::GetCommandLineArgument

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceModule.h, строка 21 · function

```
const TCHAR * UE::RenderTraceInsights::FRenderTraceModule::GetCommandLineArgument()
```

Возвращает результат TEXT с аргументами "rendertrace". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает TEXT("rendertrace")
```

<a id="sym-589516"></a>

## UE::RenderTraceInsights::GetRenderTraceProviderName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 14 · function

```
FName UE::RenderTraceInsights::GetRenderTraceProviderName()
```

AST · строки 14–17

```
16 Возвращает FRenderTraceProvider::ProviderName
```

<a id="sym-589517"></a>

## UE::RenderTraceInsights::ReadRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 19 · function

```
const IRenderTraceProvider * UE::RenderTraceInsights::ReadRenderTraceProvider(const TraceServices::IAnalysisSession & Session)
```

AST · строки 19–22

```
21 Возвращает Session.ReadProvider<IRenderTraceProvider>(FRenderTraceProvider::ProviderName)
```

<a id="sym-589518"></a>

## UE::RenderTraceInsights::EditRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 24 · function

```
IEditableRenderTraceProvider * UE::RenderTraceInsights::EditRenderTraceProvider(TraceServices::IAnalysisSession & Session)
```

AST · строки 24–27

```
26 Возвращает Session.EditProvider<IEditableRenderTraceProvider>(FRenderTraceProvider::ProviderName)
```

<a id="sym-589519"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::FRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 29 · function

```
UE::RenderTraceInsights::FRenderTraceProvider::FRenderTraceProvider(TraceServices::IAnalysisSession & InSession)
```

AST · строки 29–36

```
30 Инициализирует — : Session(InSession)
32 Записывает в RTSubmissionTimeline значение MakeUnique<TEventTimeline>(Session.GetLinearAllocator())
33 Записывает в RHISubmissionTimeline значение MakeUnique<TEventTimeline>(Session.GetLinearAllocator())
34 Записывает в SubmissionQueueTimeline значение MakeUnique<TEventTimeline>(Session.GetLinearAllocator())
35 Записывает в InterruptTimeline значение MakeUnique<TEventTimeline>(Session.GetLinearAllocator())
```

<a id="sym-589520"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandLists

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 38 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandLists() const
```

AST · строки 38–42

```
40 Вызывает ReadAccessCheck()
41 Возвращает CommandLists.Num()
```

<a id="sym-589521"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 44 · function

```
const FCommandListInstance & UE::RenderTraceInsights::FRenderTraceProvider::GetCommandList(uint32 ID) const
```

Границы Ctags · строки 44–48

```
46 Вызывает ReadAccessCheck()
47 Возвращает CommandLists[ID]
```

<a id="sym-589522"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 50 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandListTimelines() const
```

AST · строки 50–54

```
52 Вызывает ReadAccessCheck()
53 Возвращает CommandListTimelines.Num()
```

<a id="sym-589523"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::ReadCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 56 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::ReadCommandListTimelines(TFunctionRef<void (uint32,const TEventTimeline &)> Callback) const
```

AST · строки 56–63

```
58 Вызывает ReadAccessCheck()
59 Цикл — for (uint32 i = 0; i < (uint32)CommandListTimelines.Num(); ++i)
61   Вызывает Callback(i, *CommandListTimelines[i])
```

<a id="sym-589524"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 65 · function

```
TPair<uint32,FCommandListInstance &> UE::RenderTraceInsights::FRenderTraceProvider::AddCommandList(uint64 AppID,double Timestamp,ECommandListType Type)
```

AST · строки 65–71

```
67 Вызывает EditAccessCheck()
68 Объявляет — const uint32 ID = CommandLists.Num();
69 Объявляет — FCommandListInstance& NewCmdList = CommandLists.Emplace_GetRef(AppID, Timestamp, Type);
70 Возвращает TPair<uint32, FCommandListInstance&>(ID, NewCmdList)
```

<a id="sym-589525"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 73 · function

```
FCommandListInstance & UE::RenderTraceInsights::FRenderTraceProvider::EditCommandList(uint32 ID)
```

Границы Ctags · строки 73–77

```
75 Вызывает EditAccessCheck()
76 Возвращает CommandLists[ID]
```

<a id="sym-589526"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EnumerateCommandListsForEdit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 79 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::EnumerateCommandListsForEdit(TFunctionRef<void (uint32,FCommandListInstance &)> Callback)
```

AST · строки 79–86

```
81 Вызывает EditAccessCheck()
82 Цикл — for (uint32 i = 0; i < (uint32)CommandLists.Num(); ++i)
84   Вызывает Callback(i, CommandLists[i])
```

<a id="sym-589527"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 88 · function

```
TPair<uint32,FRenderTraceProvider::TEventTimeline &> UE::RenderTraceInsights::FRenderTraceProvider::AddCommandListTimeline()
```

AST · строки 88–95

```
90 Вызывает EditAccessCheck()
91 Операция — ++TimelinesModCount
92 Объявляет — uint32 Index = CommandListTimelines.Num();
93 Объявляет — TUniquePtr<TEventTimeline>& Timeline = CommandListTimelines.Emplace_GetRef(MakeUnique<TEventTimeline>(Session.GetLinearAllocator()));
94 Возвращает TPair<uint32, TEventTimeline&>(Index, *Timeline)
```

<a id="sym-589528"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 97 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditCommandListTimeline(uint32 Index)
```

Границы Ctags · строки 97–101

```
99 Вызывает EditAccessCheck()
100 Возвращает *CommandListTimelines[Index]
```

<a id="sym-589529"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumRDGPasses

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 103 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumRDGPasses() const
```

AST · строки 103–107

```
105 Вызывает ReadAccessCheck()
106 Возвращает RDGPasses.Num()
```

<a id="sym-589530"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 109 · function

```
const FRDGPassInstance & UE::RenderTraceInsights::FRenderTraceProvider::GetRDGPass(uint32 ID) const
```

Границы Ctags · строки 109–113

```
111 Вызывает ReadAccessCheck()
112 Возвращает RDGPasses[ID]
```

<a id="sym-589531"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::ReadRDGTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 115 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::ReadRDGTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

AST · строки 115–122

```
117 Вызывает ReadAccessCheck()
118 Цикл — for (uint32 i = 0; i < (uint32)RDGTimelines.Num(); ++i)
120   Вызывает Callback(i, RDGTimelines[i].ThreadID, *RDGTimelines[i].Timeline)
```

<a id="sym-589532"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 124 · function

```
const FRenderTraceProvider::TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetRenderThreadSubmissionTimeline() const
```

AST · строки 124–128

```
126 Вызывает ReadAccessCheck()
127 Возвращает RTSubmissionTimeline.Get()
```

<a id="sym-589533"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 130 · function

```
TPair<uint32,FRDGPassInstance &> UE::RenderTraceInsights::FRenderTraceProvider::AddRDGPass(const TCHAR * Name,uint32 ThreadID,double Timestamp,ERDGPassType Type)
```

AST · строки 130–136

```
132 Вызывает EditAccessCheck()
133 Объявляет — const uint32 ID = RDGPasses.Num();
134 Объявляет — FRDGPassInstance& NewPass = RDGPasses.Emplace_GetRef(Name, ThreadID, Timestamp, Type);
135 Возвращает TPair<uint32, FRDGPassInstance&>(ID, NewPass)
```

<a id="sym-589534"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 138 · function

```
FRDGPassInstance & UE::RenderTraceInsights::FRenderTraceProvider::EditRDGPass(uint32 ID)
```

Границы Ctags · строки 138–142

```
140 Вызывает EditAccessCheck()
141 Возвращает RDGPasses[ID]
```

<a id="sym-589535"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRDGThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 144 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRDGThreadTimeline(uint32 ThreadID)
```

Границы Ctags · строки 144–158

```
146 Вызывает EditAccessCheck()
148 Объявляет — uint32* ExistingIndex = RDGThreadToTimeline.Find(ThreadID);
149 Если (ExistingIndex)
151   Возвращает *RDGTimelines[*ExistingIndex].Timeline
154 Объявляет — FThreadTimeline& NewTimeline = RDGTimelines.Emplace_GetRef(ThreadID, Session.GetLinearAllocator());
155 Вызывает RDGThreadToTimeline.Add(ThreadID, RDGTimelines.Num() - 1)
156 Операция — ++TimelinesModCount
157 Возвращает *NewTimeline.Timeline
```

<a id="sym-589536"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 160 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRenderThreadSubmissionTimeline()
```

Границы Ctags · строки 160–164

```
162 Вызывает EditAccessCheck()
163 Возвращает *RTSubmissionTimeline
```

<a id="sym-589537"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumRHITranslateTasks

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 166 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumRHITranslateTasks() const
```

AST · строки 166–170

```
168 Вызывает ReadAccessCheck()
169 Возвращает RHITranslateTasks.Num()
```

<a id="sym-589538"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 172 · function

```
const FRHITranslateTask & UE::RenderTraceInsights::FRenderTraceProvider::GetRHITranslateTask(uint32 ID) const
```

Границы Ctags · строки 172–176

```
174 Вызывает ReadAccessCheck()
175 Возвращает RHITranslateTasks[ID]
```

<a id="sym-589539"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::FindRHITaskByPredicate

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 178 · function

```
uint32 UE::RenderTraceInsights::FRenderTraceProvider::FindRHITaskByPredicate(uint32 StartAtTaskID,double TimeRange,TFunctionRef<int (const FRHITranslateTask &)> Pred) const
```

AST · строки 178–226

```
180 Вызывает ReadAccessCheck()
182 Если (StartAtTaskID >= (uint32)RHITranslateTasks.Num())
184   Возвращает INVALID_EVENT_ID
187 Объявляет — const double StartTaskTime = RHITranslateTasks[StartAtTaskID].StartTime;
188 Объявляет — const double MinTime = StartTaskTime - TimeRange;
189 Объявляет — const double MaxTime = StartTaskTime + TimeRange;
190 Объявляет — int32 LeftIdx = (int32)StartAtTaskID - 1;
191 Объявляет — int32 RightIdx = (int32)StartAtTaskID + 1;
192 Объявляет — bool bLeftStop = false, bRightStop = false;
194 Цикл с условием — while (!bLeftStop || !bRightStop)
196   Если (!bLeftStop && LeftIdx >= 0 && RHITranslateTasks[LeftIdx].StartTime >= MinTime)
198     Выбор ветви — switch (Pred(RHITranslateTasks[LeftIdx]))
200       Ветка -1
200         Записывает в bLeftStop значение true
200         Выходит из ближайшего цикла или switch — break;
201       Ветка 0
201         Операция — --LeftIdx
201         Выходит из ближайшего цикла или switch — break;
202       Ветка 1
202         Возвращает LeftIdx
205   Иначе
207     Записывает в bLeftStop значение true
210   Если (!bRightStop && RightIdx < RHITranslateTasks.Num() && RHITranslateTasks[RightIdx].StartTime <= MaxTime)
212     Выбор ветви — switch (Pred(RHITranslateTasks[RightIdx]))
214       Ветка -1
214         Записывает в bRightStop значение true
214         Выходит из ближайшего цикла или switch — break;
215       Ветка 0
215         Операция — ++RightIdx
215         Выходит из ближайшего цикла или switch — break;
216       Ветка 1
216         Возвращает RightIdx
219   Иначе
221     Записывает в bRightStop значение true
225 Возвращает INVALID_EVENT_ID
```

<a id="sym-589540"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EnumerateRHITranslateTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 228 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::EnumerateRHITranslateTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

AST · строки 228–235

```
230 Вызывает ReadAccessCheck()
231 Цикл — for (uint32 i = 0; i < (uint32)RHITranslateTimelines.Num(); ++i)
233   Вызывает Callback(i, RHITranslateTimelines[i].ThreadID, *RHITranslateTimelines[i].Timeline)
```

<a id="sym-589541"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 237 · function

```
const FRenderTraceProvider::TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetRHISubmissionTimeline() const
```

AST · строки 237–241

```
239 Вызывает ReadAccessCheck()
240 Возвращает RHISubmissionTimeline.Get()
```

<a id="sym-589542"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 243 · function

```
TPair<uint32,FRHITranslateTask &> UE::RenderTraceInsights::FRenderTraceProvider::AddRHITranslateTask(uint64 AppID,ERHITranslateTaskType Type,uint32 ThreadID,double Timestamp)
```

AST · строки 243–249

```
245 Вызывает EditAccessCheck()
246 Объявляет — const uint32 ID = RHITranslateTasks.Num();
247 Объявляет — FRHITranslateTask& NewTask = RHITranslateTasks.Emplace_GetRef(AppID, Type, ThreadID, Timestamp);
248 Возвращает TPair<uint32, FRHITranslateTask&>(ID, NewTask)
```

<a id="sym-589543"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 251 · function

```
FRHITranslateTask & UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateTask(uint32 ID)
```

Границы Ctags · строки 251–255

```
253 Вызывает EditAccessCheck()
254 Возвращает RHITranslateTasks[ID]
```

<a id="sym-589544"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 257 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateThreadTimeline(uint32 ThreadID)
```

Границы Ctags · строки 257–271

```
259 Вызывает EditAccessCheck()
261 Объявляет — uint32* ExistingIndex = RHIThreadToTimeline.Find(ThreadID);
262 Если (ExistingIndex)
264   Возвращает *RHITranslateTimelines[*ExistingIndex].Timeline
267 Объявляет — FThreadTimeline& NewTimeline = RHITranslateTimelines.Emplace_GetRef(ThreadID, Session.GetLinearAllocator());
268 Вызывает RHIThreadToTimeline.Add(ThreadID, RHITranslateTimelines.Num() - 1)
269 Операция — ++TimelinesModCount
270 Возвращает *NewTimeline.Timeline
```

<a id="sym-589545"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 273 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRHISubmissionTimeline()
```

Границы Ctags · строки 273–277

```
275 Вызывает EditAccessCheck()
276 Возвращает *RHISubmissionTimeline
```

<a id="sym-589546"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumPlatformPayloads

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 279 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumPlatformPayloads() const
```

AST · строки 279–283

```
281 Вызывает ReadAccessCheck()
282 Возвращает PlatformPayloads.Num()
```

<a id="sym-589547"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 285 · function

```
const FPlatformPayload & UE::RenderTraceInsights::FRenderTraceProvider::GetPlatformPayload(uint32 ID) const
```

Границы Ctags · строки 285–289

```
287 Вызывает ReadAccessCheck()
288 Возвращает PlatformPayloads[ID]
```

<a id="sym-589548"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 291 · function

```
TPair<uint32,FPlatformPayload &> UE::RenderTraceInsights::FRenderTraceProvider::AddPlatformPayload(uint64 InAppID,double InStartTime,uint8 InPipeIdx)
```

AST · строки 291–297

```
293 Вызывает EditAccessCheck()
294 Объявляет — const uint32 ID = PlatformPayloads.Num();
295 Объявляет — FPlatformPayload& NewPayload = PlatformPayloads.Emplace_GetRef(InAppID, InStartTime, InPipeIdx);
296 Возвращает TPair<uint32, FPlatformPayload&>(ID, NewPayload)
```

<a id="sym-589549"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 299 · function

```
FPlatformPayload & UE::RenderTraceInsights::FRenderTraceProvider::EditPlatformPayload(uint32 ID)
```

Границы Ctags · строки 299–303

```
301 Вызывает EditAccessCheck()
302 Возвращает PlatformPayloads[ID]
```

<a id="sym-589550"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumSyncPoints

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 305 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumSyncPoints() const
```

AST · строки 305–309

```
307 Вызывает ReadAccessCheck()
308 Возвращает SyncPoints.Num()
```

<a id="sym-589551"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 311 · function

```
const FSyncPoint & UE::RenderTraceInsights::FRenderTraceProvider::GetSyncPoint(uint32 ID) const
```

Границы Ctags · строки 311–315

```
313 Вызывает ReadAccessCheck()
314 Возвращает SyncPoints[ID]
```

<a id="sym-589552"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 317 · function

```
TPair<uint32,FSyncPoint &> UE::RenderTraceInsights::FRenderTraceProvider::AddSyncPoint(uint64 InAppID,ESyncPointType InType)
```

AST · строки 317–323

```
319 Вызывает EditAccessCheck()
320 Объявляет — const uint32 ID = SyncPoints.Num();
321 Объявляет — FSyncPoint& NewSyncPoint = SyncPoints.Emplace_GetRef(InAppID, InType);
322 Возвращает TPair<uint32, FSyncPoint&>(ID, NewSyncPoint)
```

<a id="sym-589553"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 325 · function

```
FSyncPoint & UE::RenderTraceInsights::FRenderTraceProvider::EditSyncPoint(uint32 ID)
```

Границы Ctags · строки 325–329

```
327 Вызывает EditAccessCheck()
328 Возвращает SyncPoints[ID]
```

<a id="sym-589554"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumSubmissionBatches

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 331 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumSubmissionBatches() const
```

AST · строки 331–335

```
333 Вызывает ReadAccessCheck()
334 Возвращает SubmissionBatches.Num()
```

<a id="sym-589555"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 337 · function

```
const FSubmissionBatch & UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionBatch(uint32 ID) const
```

Границы Ctags · строки 337–341

```
339 Вызывает ReadAccessCheck()
340 Возвращает SubmissionBatches[ID]
```

<a id="sym-589556"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 343 · function

```
const FRenderTraceProvider::TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionQueueTimeline() const
```

AST · строки 343–347

```
345 Вызывает ReadAccessCheck()
346 Возвращает SubmissionQueueTimeline.Get()
```

<a id="sym-589557"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 349 · function

```
TPair<uint32,FSubmissionBatch &> UE::RenderTraceInsights::FRenderTraceProvider::AddSubmissionBatch(uint32 ThreadID,double Timestamp)
```

AST · строки 349–355

```
351 Вызывает EditAccessCheck()
352 Объявляет — const uint32 ID = SubmissionBatches.Num();
353 Объявляет — FSubmissionBatch& NewBatch = SubmissionBatches.Emplace_GetRef(ThreadID, Timestamp);
354 Возвращает TPair<uint32, FSubmissionBatch&>(ID, NewBatch)
```

<a id="sym-589558"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 357 · function

```
FSubmissionBatch & UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionBatch(uint32 ID)
```

Границы Ctags · строки 357–361

```
359 Вызывает EditAccessCheck()
360 Возвращает SubmissionBatches[ID]
```

<a id="sym-589559"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 363 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionQueueTimeline()
```

Границы Ctags · строки 363–367

```
365 Вызывает EditAccessCheck()
366 Возвращает *SubmissionQueueTimeline
```

<a id="sym-589560"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumInterruptWakeUps

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 369 · function

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumInterruptWakeUps() const
```

AST · строки 369–373

```
371 Вызывает ReadAccessCheck()
372 Возвращает InterruptWakeUps.Num()
```

<a id="sym-589561"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 375 · function

```
const FInterruptWakeUp & UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptWakeUp(uint32 ID) const
```

Границы Ctags · строки 375–379

```
377 Вызывает ReadAccessCheck()
378 Возвращает InterruptWakeUps[ID]
```

<a id="sym-589562"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 381 · function

```
const FRenderTraceProvider::TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptTimeline() const
```

AST · строки 381–385

```
383 Вызывает ReadAccessCheck()
384 Возвращает InterruptTimeline.Get()
```

<a id="sym-589563"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 387 · function

```
TPair<uint32,FInterruptWakeUp &> UE::RenderTraceInsights::FRenderTraceProvider::AddInterruptWakeUp(uint32 ThreadID,double Timestamp)
```

AST · строки 387–393

```
389 Вызывает EditAccessCheck()
390 Объявляет — const uint32 ID = InterruptWakeUps.Num();
391 Объявляет — FInterruptWakeUp& NewWakeUp = InterruptWakeUps.Emplace_GetRef(ThreadID, Timestamp);
392 Возвращает TPair<uint32, FInterruptWakeUp&>(ID, NewWakeUp)
```

<a id="sym-589564"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 395 · function

```
FInterruptWakeUp & UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptWakeUp(uint32 ID)
```

Границы Ctags · строки 395–399

```
397 Вызывает EditAccessCheck()
398 Возвращает InterruptWakeUps[ID]
```

<a id="sym-589565"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.cpp, строка 401 · function

```
FRenderTraceProvider::TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptTimeline()
```

Границы Ctags · строки 401–405

```
403 Вызывает EditAccessCheck()
404 Возвращает *InterruptTimeline
```

<a id="sym-589566"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::UE_NONCOPYABLE

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 22 · prototype

```
UE::RenderTraceInsights::FRenderTraceProvider::UE_NONCOPYABLE(FRenderTraceProvider)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-589567"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::FRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 26 · prototype

```
UE::RenderTraceInsights::FRenderTraceProvider::FRenderTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589519)

<a id="sym-589568"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::BeginRead

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 29 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 29–29

```
29 Вызывает Lock.BeginRead(GRenderTraceProviderLockState)
```

<a id="sym-589569"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EndRead

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 30 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 30–30

```
30 Вызывает Lock.EndRead(GRenderTraceProviderLockState)
```

<a id="sym-589570"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::ReadAccessCheck

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 31 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает Lock.ReadAccessCheck(GRenderTraceProviderLockState)
```

<a id="sym-589571"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::BeginEdit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 34 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает Lock.BeginWrite(GRenderTraceProviderLockState)
```

<a id="sym-589572"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EndEdit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 35 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает Lock.EndWrite(GRenderTraceProviderLockState)
```

<a id="sym-589573"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditAccessCheck

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 36 · function

```
void UE::RenderTraceInsights::FRenderTraceProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами GRenderTraceProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает Lock.WriteAccessCheck(GRenderTraceProviderLockState)
```

<a id="sym-589574"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetTimelinesModCount

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 41 · function

```
uint64 UE::RenderTraceInsights::FRenderTraceProvider::GetTimelinesModCount() const
```

AST · строки 41–41

```
41 Возвращает TimelinesModCount
```

<a id="sym-589575"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandLists

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 43 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandLists() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589520)

<a id="sym-589576"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 44 · prototype

```
const FCommandListInstance & UE::RenderTraceInsights::FRenderTraceProvider::GetCommandList(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589521)

<a id="sym-589577"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 45 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumCommandListTimelines() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589522)

<a id="sym-589578"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::ReadCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 46 · prototype

```
void UE::RenderTraceInsights::FRenderTraceProvider::ReadCommandListTimelines(TFunctionRef<void (uint32,const TEventTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589523)

<a id="sym-589579"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumRDGPasses

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 48 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumRDGPasses() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589529)

<a id="sym-589580"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 49 · prototype

```
const FRDGPassInstance & UE::RenderTraceInsights::FRenderTraceProvider::GetRDGPass(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589530)

<a id="sym-589581"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::ReadRDGTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 50 · prototype

```
void UE::RenderTraceInsights::FRenderTraceProvider::ReadRDGTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589531)

<a id="sym-589582"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 51 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetRenderThreadSubmissionTimeline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-589583"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumRHITranslateTasks

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 53 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumRHITranslateTasks() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589537)

<a id="sym-589584"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 54 · prototype

```
const FRHITranslateTask & UE::RenderTraceInsights::FRenderTraceProvider::GetRHITranslateTask(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589538)

<a id="sym-589585"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::FindRHITaskByPredicate

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 55 · prototype

```
uint32 UE::RenderTraceInsights::FRenderTraceProvider::FindRHITaskByPredicate(uint32 StartAtTaskID,double TimeRange,TFunctionRef<int (const FRHITranslateTask &)> Pred) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589539)

<a id="sym-589586"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EnumerateRHITranslateTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 56 · prototype

```
void UE::RenderTraceInsights::FRenderTraceProvider::EnumerateRHITranslateTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589540)

<a id="sym-589587"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 57 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetRHISubmissionTimeline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-589588"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumPlatformPayloads

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 59 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumPlatformPayloads() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589546)

<a id="sym-589589"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 60 · prototype

```
const FPlatformPayload & UE::RenderTraceInsights::FRenderTraceProvider::GetPlatformPayload(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589547)

<a id="sym-589590"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumSyncPoints

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 62 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumSyncPoints() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589550)

<a id="sym-589591"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 63 · prototype

```
const FSyncPoint & UE::RenderTraceInsights::FRenderTraceProvider::GetSyncPoint(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589551)

<a id="sym-589592"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumSubmissionBatches

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 65 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumSubmissionBatches() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589554)

<a id="sym-589593"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 66 · prototype

```
const FSubmissionBatch & UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionBatch(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589555)

<a id="sym-589594"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 67 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetSubmissionQueueTimeline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-589595"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetNumInterruptWakeUps

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 69 · prototype

```
int32 UE::RenderTraceInsights::FRenderTraceProvider::GetNumInterruptWakeUps() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589560)

<a id="sym-589596"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 70 · prototype

```
const FInterruptWakeUp & UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptWakeUp(uint32 ID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589561)

<a id="sym-589597"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 71 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::FRenderTraceProvider::GetInterruptTimeline() const
```

Реализация для этой записи пока не установлена.

<a id="sym-589598"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 76 · prototype

```
TPair<uint32,FCommandListInstance &> UE::RenderTraceInsights::FRenderTraceProvider::AddCommandList(uint64 AppID,double Timestamp,ECommandListType Type)
```

[Разбор связанной реализации](symbols-0590.md#sym-589524)

<a id="sym-589599"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 77 · prototype

```
FCommandListInstance & UE::RenderTraceInsights::FRenderTraceProvider::EditCommandList(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589525)

<a id="sym-589600"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EnumerateCommandListsForEdit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 78 · prototype

```
void UE::RenderTraceInsights::FRenderTraceProvider::EnumerateCommandListsForEdit(TFunctionRef<void (uint32,FCommandListInstance &)> Callback)
```

[Разбор связанной реализации](symbols-0590.md#sym-589526)

<a id="sym-589601"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 79 · prototype

```
TPair<uint32,TEventTimeline &> UE::RenderTraceInsights::FRenderTraceProvider::AddCommandListTimeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-589602"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 80 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditCommandListTimeline(uint32 Index)
```

[Разбор связанной реализации](symbols-0590.md#sym-589528)

<a id="sym-589603"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 82 · prototype

```
TPair<uint32,FRDGPassInstance &> UE::RenderTraceInsights::FRenderTraceProvider::AddRDGPass(const TCHAR * Name,uint32 ThreadID,double Timestamp,ERDGPassType Type)
```

[Разбор связанной реализации](symbols-0590.md#sym-589533)

<a id="sym-589604"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 83 · prototype

```
FRDGPassInstance & UE::RenderTraceInsights::FRenderTraceProvider::EditRDGPass(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589534)

<a id="sym-589605"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRDGThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 84 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRDGThreadTimeline(uint32 ThreadID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589535)

<a id="sym-589606"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 85 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRenderThreadSubmissionTimeline()
```

[Разбор связанной реализации](symbols-0590.md#sym-589536)

<a id="sym-589607"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 87 · prototype

```
TPair<uint32,FRHITranslateTask &> UE::RenderTraceInsights::FRenderTraceProvider::AddRHITranslateTask(uint64 AppID,ERHITranslateTaskType Type,uint32 ThreadID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589542)

<a id="sym-589608"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 88 · prototype

```
FRHITranslateTask & UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateTask(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589543)

<a id="sym-589609"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 89 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRHITranslateThreadTimeline(uint32 ThreadID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589544)

<a id="sym-589610"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 90 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditRHISubmissionTimeline()
```

[Разбор связанной реализации](symbols-0590.md#sym-589545)

<a id="sym-589611"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 92 · prototype

```
TPair<uint32,FPlatformPayload &> UE::RenderTraceInsights::FRenderTraceProvider::AddPlatformPayload(uint64 InAppID,double InStartTime,uint8 InPipeIdx)
```

[Разбор связанной реализации](symbols-0590.md#sym-589548)

<a id="sym-589612"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 93 · prototype

```
FPlatformPayload & UE::RenderTraceInsights::FRenderTraceProvider::EditPlatformPayload(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589549)

<a id="sym-589613"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 95 · prototype

```
TPair<uint32,FSyncPoint &> UE::RenderTraceInsights::FRenderTraceProvider::AddSyncPoint(uint64 InAppID,ESyncPointType InType)
```

[Разбор связанной реализации](symbols-0590.md#sym-589552)

<a id="sym-589614"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 96 · prototype

```
FSyncPoint & UE::RenderTraceInsights::FRenderTraceProvider::EditSyncPoint(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589553)

<a id="sym-589615"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 98 · prototype

```
TPair<uint32,FSubmissionBatch &> UE::RenderTraceInsights::FRenderTraceProvider::AddSubmissionBatch(uint32 ThreadID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589557)

<a id="sym-589616"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 99 · prototype

```
FSubmissionBatch & UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionBatch(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589558)

<a id="sym-589617"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 100 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditSubmissionQueueTimeline()
```

[Разбор связанной реализации](symbols-0590.md#sym-589559)

<a id="sym-589618"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::AddInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 102 · prototype

```
TPair<uint32,FInterruptWakeUp &> UE::RenderTraceInsights::FRenderTraceProvider::AddInterruptWakeUp(uint32 ThreadID,double Timestamp)
```

[Разбор связанной реализации](symbols-0590.md#sym-589563)

<a id="sym-589619"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 103 · prototype

```
FInterruptWakeUp & UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptWakeUp(uint32 ID)
```

[Разбор связанной реализации](symbols-0590.md#sym-589564)

<a id="sym-589620"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 104 · prototype

```
TEventTimeline & UE::RenderTraceInsights::FRenderTraceProvider::EditInterruptTimeline()
```

[Разбор связанной реализации](symbols-0590.md#sym-589565)

<a id="sym-589621"></a>

## UE::RenderTraceInsights::FRenderTraceProvider::FThreadTimeline::FThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceProvider.h, строка 109 · function

```
UE::RenderTraceInsights::FRenderTraceProvider::FThreadTimeline::FThreadTimeline(uint32 InThreadID,TraceServices::ILinearAllocator & InAllocator)
```

AST · строки 109–112

```
110 Инициализирует — : ThreadID(InThreadID) , Timeline(MakeUnique<TEventTimeline>(InAllocator))
112 Пустое тело функции.
```

<a id="sym-589622"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnBeginSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.cpp, строка 14 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 14–33

```
16 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
18   Завершает вызов без значения
21 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
22 Если (PerSessionData == nullptr)
24   Записывает в PerSessionData значение &PerSessionDataMap.Add(&InSession)
25   Записывает в PerSessionData->SharedData значение MakeShared<FRenderTraceTimingViewSession>()
27   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
29 Иначе
31   Вызывает PerSessionData->SharedData->OnBeginSession(InSession)
```

<a id="sym-589623"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnEndSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.cpp, строка 35 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

AST · строки 35–49

```
37 Если (InSession.GetName() != FInsightsManagerTabs::TimingProfilerTabId)
39   Завершает вызов без значения
42 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
43 Если (PerSessionData != nullptr)
45   Вызывает PerSessionData->SharedData->OnEndSession(InSession)
48 Вызывает PerSessionDataMap.Remove(&InSession)
```

<a id="sym-589624"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::Tick

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.cpp, строка 51 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 51–58

```
53 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
54 Если (PerSessionData != nullptr)
56   Вызывает PerSessionData->SharedData->Tick(InSession, InAnalysisSession)
```

<a id="sym-589625"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::ExtendFilterMenu

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.cpp, строка 60 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

AST · строки 60–67

```
62 Объявляет — FPerSessionData* PerSessionData = PerSessionDataMap.Find(&InSession);
63 Если (PerSessionData != nullptr)
65   Вызывает PerSessionData->SharedData->ExtendFilterMenu(InMenuBuilder)
```

<a id="sym-589626"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnBeginSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.h, строка 21 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589622)

Комментарий исходника

```
~ Begin UE::Insights::Timing::ITimingViewExtender interface
```

<a id="sym-589627"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnEndSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.h, строка 22 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::OnEndSession(UE::Insights::Timing::ITimingViewSession & InSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589623)

<a id="sym-589628"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::Tick

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.h, строка 23 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::Tick(UE::Insights::Timing::ITimingViewSession & InSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589624)

<a id="sym-589629"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewExtender::ExtendFilterMenu

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewExtender.h, строка 24 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewExtender::ExtendFilterMenu(UE::Insights::Timing::ITimingViewSession & InSession,FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0590.md#sym-589625)

<a id="sym-589630"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ClearState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 21 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ClearState()
```

AST · строки 21–41

```
23 Вызывает RDGPassTracks.Empty()
24 Вызывает RDGThreadToTrackIndex.Empty()
26 Вызывает CommandListTracks.Empty()
28 Вызывает RHIThreadTracks.Empty()
29 Вызывает RHIThreadToTrackIndex.Empty()
31 Вызывает SubmissionQueueTrack.Reset()
32 Вызывает InterruptTrack.Reset()
34 Вызывает CpuThreadTrackCache.Empty()
36 Вызывает TimingViewSession->OnSelectedEventChanged().RemoveAll(this)
38 Записывает в AnalysisSession значение nullptr
39 Записывает в RenderTraceProvider значение nullptr
40 Записывает в LastTimelinesModCount значение 0
```

<a id="sym-589631"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnBeginSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 43 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 43–50

```
45 Записывает в TimingViewSession значение &InTimingViewSession
47 Вызывает ClearState()
49 Вызывает TimingViewSession->OnSelectedEventChanged().AddSP(SharedThis(this), &FRenderTraceTimingViewSession::OnEventSelected)
```

<a id="sym-589632"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEndSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 52 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

AST · строки 52–59

```
54 Записывает в TimingViewSession значение &InTimingViewSession
56 Вызывает ClearState()
58 Записывает в TimingViewSession значение nullptr
```

<a id="sym-589633"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 61 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

AST · строки 61–218

```
63 Записывает в TimingViewSession значение &InTimingViewSession
64 Записывает в AnalysisSession значение &InAnalysisSession
66 Записывает в RenderTraceProvider значение ReadRenderTraceProvider(*AnalysisSession)
67 Если (!RenderTraceProvider)
69   Завершает вызов без значения
72 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*RenderTraceProvider);
73 Если (RenderTraceProvider->GetTimelinesModCount() == LastTimelinesModCount)
76   Завершает вызов без значения
79 Записывает в LastTimelinesModCount значение RenderTraceProvider->GetTimelinesModCount()
81 Объявляет — TraceServices::FAnalysisSessionReadScope SessionReadScope(GetAnalysisSession());
83 Объявляет — const TraceServices::IThreadProvider& ThreadProvider = TraceServices::ReadThreadProvider(*AnalysisSession);
84 Объявляет — bool bTrackAdded = false;
86 Объявляет — static constexpr int32 RDGTrackOrderStart = FTimingTrackOrder::Last + FTimingTrackOrder::GroupRange;
87 Объявляет — static constexpr int32 CmdListTrackOrderStart = RDGTrackOrderStart + 1024;
88 Объявляет — static constexpr int32 RHIThreadTrackOrderStart = CmdListTrackOrderStart + 1024;
89 Объявляет — static constexpr int32 SubmissionQueueTrackOrderStart = RHIThreadTrackOrderStart + 1024;
90 Объявляет — static constexpr int32 InterruptTrackOrderStart = SubmissionQueueTrackOrderStart + 1024;
92 Вызывает RenderTraceProvider->ReadRDGTimelines([this, &ThreadProvider, &bTrackAdded](uint32 Index, uint32 ThreadID, const IRenderTraceProvider::TEventTimeline& Timeline) { if (Index >= (uint32)RDGPassTracks.Num()) { RDGPassTracks.SetNum(Index + 1); } if (RDGPassTracks[Index].IsValid()) { return; } const int32 TrackOrder = RDGTrackOrderStart + Index; const TCHAR* ThreadName = ThreadProvider.GetThreadName(ThreadID); const FString TrackName = FString::Printf(TEXT("RDG Pass Exec %s"), ThreadName); TSharedPtr<FRDGThreadTrack> Track = MakeShared<FRDGThreadTrack>(*this, TrackName, &Timeline); Track->SetVisibilityFlag(bTracksVisible); Track->SetOrder(TrackOrder); RDGPassTracks[Index] = Track; RDGThreadToTrackIndex.Add(ThreadID, Index); if (FCString::Strncmp(ThreadName, TEXT("RenderThread"), 12) == 0) { // Add a render thread submission child track to the render thread track. TSharedRef<FRenderThreadSubmissionTrack> SubmissionTrack = MakeShared<FRenderThreadSubmissionTrack>(*this, TEXT("RT Submission"), RenderTraceProvider->GetRenderThreadSubmissionTimeline()); SubmissionTrack->SetParentTrack(Track); Track->AddChildTrack(SubmissionTrack); } TimingViewSession->AddScrollableTrack(Track); bTrackAdded = true; })
127 Вызывает RenderTraceProvider->ReadCommandListTimelines([this, &bTrackAdded](uint32 Index, const IRenderTraceProvider::TEventTimeline& Timeline) { if (Index >= (uint32)CommandListTracks.Num()) { CommandListTracks.SetNum(Index + 1); } if (CommandListTracks[Index].IsValid()) { return; } const int32 TrackOrder = CmdListTrackOrderStart + Index; const FString TrackName = FString::Printf(TEXT("RHI CmdList Lane %u"), Index); TSharedPtr<FCommandListTrack> Track = MakeShared<FCommandListTrack>(*this, TrackName, &Timeline); Track->SetVisibilityFlag(bTracksVisible); Track->SetOrder(TrackOrder); CommandListTracks[Index] = Track; TimingViewSession->AddScrollableTrack(Track); bTrackAdded = true; })
151 Вызывает RenderTraceProvider->EnumerateRHITranslateTimelines([this, &ThreadProvider, &bTrackAdded](uint32 Index, uint32 ThreadID, const IRenderTraceProvider::TEventTimeline& Timeline) { if (Index >= (uint32)RHIThreadTracks.Num()) { RHIThreadTracks.SetNum(Index + 1); } if (RHIThreadTracks[Index].IsValid()) { return; } const int32 TrackOrder = RHIThreadTrackOrderStart + Index; const TCHAR* ThreadName = ThreadProvider.GetThreadName(ThreadID); const FString TrackName = FString::Printf(TEXT("RHI Tasks %s"), ThreadName); TSharedPtr<FRHIThreadTrack> Track = MakeShared<FRHIThreadTrack>(*this, TrackName, &Timeline); Track->SetVisibilityFlag(bTracksVisible); Track->SetOrder(TrackOrder); RHIThreadTracks[Index] = Track; RHIThreadToTrackIndex.Add(ThreadID, Index); if (FCString::Strncmp(ThreadName, TEXT("RHIThread"), 9) == 0) { // Add an RHI submission child track to the RHI thread track. TSharedRef<FRHISubmissionTrack> SubmissionTrack = MakeShared<FRHISubmissionTrack>(*this, TEXT("RHI Submission"), RenderTraceProvider->GetRHISubmissionTimeline()); SubmissionTrack->SetParentTrack(Track); Track->AddChildTrack(SubmissionTrack); } TimingViewSession->AddScrollableTrack(Track); bTrackAdded = true; })
186 Если (!SubmissionQueueTrack.IsValid())
188   Объявляет — const IRenderTraceProvider::TEventTimeline* Timeline = RenderTraceProvider->GetSubmissionQueueTimeline();
189   Если (Timeline)
191     Записывает в SubmissionQueueTrack значение MakeShared<FSubmissionQueueTrack>(*this, TEXT("Submission Queue"), Timeline)
192     Вызывает SubmissionQueueTrack->SetVisibilityFlag(bTracksVisible)
193     Вызывает SubmissionQueueTrack->SetOrder(SubmissionQueueTrackOrderStart)
195     Вызывает TimingViewSession->AddScrollableTrack(SubmissionQueueTrack)
196     Записывает в bTrackAdded значение true
200 Если (!InterruptTrack.IsValid())
202   Объявляет — const IRenderTraceProvider::TEventTimeline* Timeline = RenderTraceProvider->GetInterruptTimeline();
203   Если (Timeline)
205     Записывает в InterruptTrack значение MakeShared<FInterruptTrack>(*this, TEXT("Interrupt"), Timeline)
206     Вызывает InterruptTrack->SetVisibilityFlag(bTracksVisible)
207     Вызывает InterruptTrack->SetOrder(InterruptTrackOrderStart)
209     Вызывает TimingViewSession->AddScrollableTrack(InterruptTrack)
210     Записывает в bTrackAdded значение true
214 Если (bTrackAdded)
216   Вызывает TimingViewSession->InvalidateScrollableTracksOrder()
```

<a id="sym-589634"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750102

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 93 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750102(uint32 Index, uint32 ThreadID, const IRenderTraceProvider::TEventTimeline& Timeline)
```

Лямбда AST · строки 93–125

```
92 Захват лямбды — [this, &ThreadProvider, &bTrackAdded]
94 Если (Index >= (uint32)RDGPassTracks.Num())
96   Вызывает RDGPassTracks.SetNum(Index + 1)
99 Если (RDGPassTracks[Index].IsValid())
101   Завершает вызов без значения
104 Объявляет — const int32 TrackOrder = RDGTrackOrderStart + Index;
105 Объявляет — const TCHAR* ThreadName = ThreadProvider.GetThreadName(ThreadID);
106 Объявляет — const FString TrackName = FString::Printf(TEXT("RDG Pass Exec %s"), ThreadName);
108 Объявляет — TSharedPtr<FRDGThreadTrack> Track = MakeShared<FRDGThreadTrack>(*this, TrackName, &Timeline);
109 Вызывает Track->SetVisibilityFlag(bTracksVisible)
110 Вызывает Track->SetOrder(TrackOrder)
111 Записывает в RDGPassTracks[Index] значение Track
113 Вызывает RDGThreadToTrackIndex.Add(ThreadID, Index)
115 Если (FCString::Strncmp(ThreadName, TEXT("RenderThread"), 12) == 0)
118   Объявляет — TSharedRef<FRenderThreadSubmissionTrack> SubmissionTrack = MakeShared<FRenderThreadSubmissionTrack>(*this, TEXT("RT Submission"), RenderTraceProvider->GetRenderThreadSubmissionTimeline());
119   Вызывает SubmissionTrack->SetParentTrack(Track)
120   Вызывает Track->AddChildTrack(SubmissionTrack)
123 Вызывает TimingViewSession->AddScrollableTrack(Track)
124 Записывает в bTrackAdded значение true
```

<a id="sym-589635"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750202

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 128 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750202(uint32 Index, const IRenderTraceProvider::TEventTimeline& Timeline)
```

Лямбда AST · строки 128–149

```
127 Захват лямбды — [this, &bTrackAdded]
129 Если (Index >= (uint32)CommandListTracks.Num())
131   Вызывает CommandListTracks.SetNum(Index + 1)
134 Если (CommandListTracks[Index].IsValid())
136   Завершает вызов без значения
139 Объявляет — const int32 TrackOrder = CmdListTrackOrderStart + Index;
140 Объявляет — const FString TrackName = FString::Printf(TEXT("RHI CmdList Lane %u"), Index);
142 Объявляет — TSharedPtr<FCommandListTrack> Track = MakeShared<FCommandListTrack>(*this, TrackName, &Timeline);
143 Вызывает Track->SetVisibilityFlag(bTracksVisible)
144 Вызывает Track->SetOrder(TrackOrder)
145 Записывает в CommandListTracks[Index] значение Track
147 Вызывает TimingViewSession->AddScrollableTrack(Track)
148 Записывает в bTrackAdded значение true
```

<a id="sym-589636"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750302

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 152 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick::__anon741a83750302(uint32 Index, uint32 ThreadID, const IRenderTraceProvider::TEventTimeline& Timeline)
```

Лямбда AST · строки 152–184

```
151 Захват лямбды — [this, &ThreadProvider, &bTrackAdded]
153 Если (Index >= (uint32)RHIThreadTracks.Num())
155   Вызывает RHIThreadTracks.SetNum(Index + 1)
158 Если (RHIThreadTracks[Index].IsValid())
160   Завершает вызов без значения
163 Объявляет — const int32 TrackOrder = RHIThreadTrackOrderStart + Index;
164 Объявляет — const TCHAR* ThreadName = ThreadProvider.GetThreadName(ThreadID);
165 Объявляет — const FString TrackName = FString::Printf(TEXT("RHI Tasks %s"), ThreadName);
167 Объявляет — TSharedPtr<FRHIThreadTrack> Track = MakeShared<FRHIThreadTrack>(*this, TrackName, &Timeline);
168 Вызывает Track->SetVisibilityFlag(bTracksVisible)
169 Вызывает Track->SetOrder(TrackOrder)
170 Записывает в RHIThreadTracks[Index] значение Track
172 Вызывает RHIThreadToTrackIndex.Add(ThreadID, Index)
174 Если (FCString::Strncmp(ThreadName, TEXT("RHIThread"), 9) == 0)
177   Объявляет — TSharedRef<FRHISubmissionTrack> SubmissionTrack = MakeShared<FRHISubmissionTrack>(*this, TEXT("RHI Submission"), RenderTraceProvider->GetRHISubmissionTimeline());
178   Вызывает SubmissionTrack->SetParentTrack(Track)
179   Вызывает Track->AddChildTrack(SubmissionTrack)
182 Вызывает TimingViewSession->AddScrollableTrack(Track)
183 Записывает в bTrackAdded значение true
```

<a id="sym-589637"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 220 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

AST · строки 220–241

```
222 Вызывает InMenuBuilder.BeginSection("RenderTraceTracks", LOCTEXT("RenderTraceHeader", "RenderTrace"))
224 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("RenderTraceTimingTracks", "RenderTrace Tracks"), LOCTEXT("RenderTraceTimingTracks_Tooltip", "Show/hide the RenderTrace tracks"), FSlateIcon(), FUIAction( // CreateRaw seems to be OK here because of how the UI lifetime is managed. A shared pointer would be // safer, but I don't want to introduce a cyclical dependency and this pattern is used in all other // view session extenders anyway. FExecuteAction::CreateRaw(this, &FRenderTraceTimingViewSession::ToggleRenderTraceTrack), FCanExecuteAction(), FIsActionChecked::CreateLambda([this]() { return bTracksVisible; }) ), NAME_None, EUserInterfaceActionType::ToggleButton )
240 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-589638"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu::__anon741a83750402

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 234 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu::__anon741a83750402()
```

Лямбда AST · строки 234–234

```
234 Захват лямбды — [this]
234 Возвращает bTracksVisible
```

<a id="sym-589639"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRDGThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 243 · function

```
TSharedPtr<const FRDGThreadTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRDGThreadTrack(uint32 ThreadID) const
```

AST · строки 243–252

```
245 Объявляет — const uint32* TrackIndex = RDGThreadToTrackIndex.Find(ThreadID);
246 Если (!TrackIndex)
248   Возвращает nullptr
251 Возвращает RDGPassTracks[*TrackIndex]
```

<a id="sym-589640"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRHIThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 254 · function

```
TSharedPtr<const FRHIThreadTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRHIThreadTrack(uint32 ThreadID) const
```

AST · строки 254–263

```
256 Объявляет — const uint32* TrackIndex = RHIThreadToTrackIndex.Find(ThreadID);
257 Если (!TrackIndex)
259   Возвращает nullptr
262 Возвращает RHIThreadTracks[*TrackIndex]
```

<a id="sym-589641"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ToggleRenderTraceTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 265 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ToggleRenderTraceTrack()
```

AST · строки 265–302

```
267 Записывает в bTracksVisible значение !bTracksVisible
269 Перебор — for (TSharedPtr<FRDGThreadTrack>& Track : RDGPassTracks)
271   Если (Track.IsValid())
273     Вызывает Track->SetVisibilityFlag(bTracksVisible)
277 Перебор — for (TSharedPtr<FCommandListTrack>& Track : CommandListTracks)
279   Если (Track.IsValid())
281     Вызывает Track->SetVisibilityFlag(bTracksVisible)
285 Перебор — for (TSharedPtr<FRHIThreadTrack>& Track : RHIThreadTracks)
287   Если (Track.IsValid())
289     Вызывает Track->SetVisibilityFlag(bTracksVisible)
293 Если (SubmissionQueueTrack.IsValid())
295   Вызывает SubmissionQueueTrack->SetVisibilityFlag(bTracksVisible)
298 Если (InterruptTrack.IsValid())
300   Вызывает InterruptTrack->SetVisibilityFlag(bTracksVisible)
```

<a id="sym-589642"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 304 · function

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

AST · строки 304–342

```
311 Если (!TimingViewSession || !RenderTraceProvider)
313   Завершает вызов без значения
317 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*RenderTraceProvider);
320 Вызывает TimingViewSession->EditCurrentRelations().RemoveAll([](TUniquePtr<ITimingEventRelation>& Item) { return Item->Is<FRenderTraceRelation>(); })
326 Если (!InSelectedEvent.IsValid() || !InSelectedEvent->Is<FTimingEvent>())
328   Завершает вызов без значения
332 Объявляет — TSharedRef<const FBaseTimingTrack> BaseTrack = InSelectedEvent->GetTrack();
333 Если (!BaseTrack->Is<FRenderTraceTrack>())
335   Завершает вызов без значения
339 Объявляет — const FRenderTraceTrack& Track = BaseTrack->As<const FRenderTraceTrack>();
340 Объявляет — const FTimingEvent& Event = InSelectedEvent->As<FTimingEvent>();
341 Вызывает Track.OnRenderTraceEventSelected(Event)
```

<a id="sym-589643"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected::__anon741a83750502

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 321 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected::__anon741a83750502(TUniquePtr<ITimingEventRelation>& Item)
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — []
322 Возвращает Item->Is<FRenderTraceRelation>()
```

<a id="sym-589644"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 344 · function

```
TSharedPtr<const FBaseTimingTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack(uint32 ThreadID) const
```

AST · строки 344–380

```
346 Если (!TimingViewSession)
348   Возвращает nullptr
352 Если (TWeakPtr<FBaseTimingTrack>* Cached = CpuThreadTrackCache.Find(ThreadID))
354   Объявляет — TSharedPtr<FBaseTimingTrack> Pinned = Cached->Pin();
355   Если (Pinned)
357     Возвращает Pinned
361   Вызывает CpuThreadTrackCache.Remove(ThreadID)
365 Объявляет — TSharedPtr<FBaseTimingTrack> FoundTrack;
366 Вызывает TimingViewSession->EnumerateTracks([this, &FoundTrack, ThreadID](TSharedPtr<FBaseTimingTrack> Track) { if (Track->Is<UE::Insights::TimingProfiler::FThreadTimingTrack>()) { UE::Insights::TimingProfiler::FThreadTimingTrack& ThreadTrack = Track->As<UE::Insights::TimingProfiler::FThreadTimingTrack>(); CpuThreadTrackCache.Add(ThreadTrack.GetThreadId(), Track); if (ThreadTrack.GetThreadId() == ThreadID) { FoundTrack = Track; } } })
379 Возвращает FoundTrack
```

<a id="sym-589645"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack::__anon741a83750602

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.cpp, строка 367 · function

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack::__anon741a83750602(TSharedPtr<FBaseTimingTrack> Track)
```

Лямбда AST · строки 367–377

```
366 Захват лямбды — [this, &FoundTrack, ThreadID]
368 Если (Track->Is<UE::Insights::TimingProfiler::FThreadTimingTrack>())
370   Объявляет — UE::Insights::TimingProfiler::FThreadTimingTrack& ThreadTrack = Track->As<UE::Insights::TimingProfiler::FThreadTimingTrack>();
371   Вызывает CpuThreadTrackCache.Add(ThreadTrack.GetThreadId(), Track)
372   Если (ThreadTrack.GetThreadId() == ThreadID)
374     Записывает в FoundTrack значение Track
```

<a id="sym-589646"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::FRenderTraceTimingViewSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 30 · prototype

```
UE::RenderTraceInsights::FRenderTraceTimingViewSession::FRenderTraceTimingViewSession()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589647"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnBeginSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 32 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnBeginSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589631)

<a id="sym-589648"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEndSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 33 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEndSession(UE::Insights::Timing::ITimingViewSession & InTimingViewSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589632)

<a id="sym-589649"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 34 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::Tick(UE::Insights::Timing::ITimingViewSession & InTimingViewSession,const TraceServices::IAnalysisSession & InAnalysisSession)
```

[Разбор связанной реализации](symbols-0590.md#sym-589633)

<a id="sym-589650"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 35 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ExtendFilterMenu(FMenuBuilder & InMenuBuilder)
```

[Разбор связанной реализации](symbols-0590.md#sym-589637)

<a id="sym-589651"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetAnalysisSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 37 · function

```
const TraceServices::IAnalysisSession & UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetAnalysisSession() const
```

Границы Ctags · строки 37–37

```
37 Возвращает *AnalysisSession
```

<a id="sym-589652"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetTimingViewSession

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 38 · function

```
UE::Insights::Timing::ITimingViewSession * UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetTimingViewSession() const
```

AST · строки 38–38

```
38 Возвращает TimingViewSession
```

<a id="sym-589653"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 39 · function

```
const IRenderTraceProvider * UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRenderTraceProvider() const
```

AST · строки 39–39

```
39 Возвращает RenderTraceProvider
```

<a id="sym-589654"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRDGThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 40 · prototype

```
TSharedPtr<const FRDGThreadTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRDGThreadTrack(uint32 ThreadID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589639)

<a id="sym-589655"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCommandListTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 41 · function

```
TSharedPtr<const FCommandListTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCommandListTrack(int32 Index) const
```

AST · строки 41–41

```
41 Возвращает Index >= 0 && Index < CommandListTracks.Num() ? CommandListTracks[Index] : nullptr
```

<a id="sym-589656"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRHIThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 42 · prototype

```
TSharedPtr<const FRHIThreadTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetRHIThreadTrack(uint32 ThreadID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589640)

<a id="sym-589657"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetSubmissionTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 43 · function

```
TSharedPtr<const FSubmissionQueueTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetSubmissionTrack() const
```

AST · строки 43–43

```
43 Возвращает SubmissionQueueTrack
```

<a id="sym-589658"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetInterruptTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 44 · function

```
TSharedPtr<const FInterruptTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetInterruptTrack() const
```

AST · строки 44–44

```
44 Возвращает InterruptTrack
```

<a id="sym-589659"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 46 · prototype

```
TSharedPtr<const FBaseTimingTrack> UE::RenderTraceInsights::FRenderTraceTimingViewSession::GetCpuThreadTrack(uint32 ThreadID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589644)

<a id="sym-589660"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ClearState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 49 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ClearState()
```

[Разбор связанной реализации](symbols-0590.md#sym-589630)

<a id="sym-589661"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::ToggleRenderTraceTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 50 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::ToggleRenderTraceTrack()
```

[Разбор связанной реализации](symbols-0590.md#sym-589641)

<a id="sym-589662"></a>

## UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTimingViewSession.h, строка 51 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTimingViewSession::OnEventSelected(TSharedPtr<const ITimingEvent> InSelectedEvent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589642)

<a id="sym-589663"></a>

## UE::RenderTraceInsights::INSIGHTS_IMPLEMENT_RTTI

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 20 · prototype

```
FRenderTraceRelation UE::RenderTraceInsights::INSIGHTS_IMPLEMENT_RTTI(FRenderTraceTrack)
```

[Одноимённые определения макроса](macros.md#macro-691)

<a id="sym-589664"></a>

## UE::RenderTraceInsights::GetRDGPassTypeName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 42 · function

```
const TCHAR * UE::RenderTraceInsights::GetRDGPassTypeName(ERDGPassType Type)
```

AST · строки 42–53

```
44 Выбор ветви — switch (Type)
46   Ветка ERDGPassType::Regular
46     Возвращает TEXT("Regular")
47   Ветка ERDGPassType::Dispatch
47     Возвращает TEXT("Dispatch")
48   Ветка ERDGPassType::Submit
48     Выходит из ближайшего цикла или switch — break;
51 Вызывает checkNoEntry()
52 Возвращает TEXT("INVALID")
```

<a id="sym-589665"></a>

## UE::RenderTraceInsights::GetCommandListTypeName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 55 · function

```
const TCHAR * UE::RenderTraceInsights::GetCommandListTypeName(ECommandListType Type)
```

AST · строки 55–66

```
57 Выбор ветви — switch (Type)
59   Ветка ECommandListType::Regular
59     Возвращает TEXT("Regular")
60   Ветка ECommandListType::Immediate
60     Возвращает TEXT("Immediate")
61   Ветка ECommandListType::Detached
61     Возвращает TEXT("Detached")
64 Вызывает checkNoEntry()
65 Возвращает TEXT("INVALID")
```

<a id="sym-589666"></a>

## UE::RenderTraceInsights::GetPipeName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 68 · function

```
const TCHAR * UE::RenderTraceInsights::GetPipeName(uint32 PipeIdx)
```

AST · строки 68–79

```
70 Выбор ветви — switch (PipeIdx)
72   Ветка 0
72     Возвращает TEXT("Graphics")
73   Ветка 1
73     Возвращает TEXT("Async Compute")
74   Ветка 2
74     Возвращает TEXT("Copy")
77 Вызывает checkNoEntry()
78 Возвращает TEXT("INVALID")
```

<a id="sym-589667"></a>

## UE::RenderTraceInsights::GetSyncPointTypeName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 81 · function

```
const TCHAR * UE::RenderTraceInsights::GetSyncPointTypeName(ESyncPointType Type)
```

AST · строки 81–92

```
83 Выбор ветви — switch (Type)
85   Ветка ESyncPointType::GPU
85     Возвращает TEXT("GPU")
86   Ветка ESyncPointType::GPUAndCPU
86     Возвращает TEXT("GPUAndCPU")
87   Ветка ESyncPointType::Manual
87     Возвращает TEXT("Manual")
90 Вызывает checkNoEntry()
91 Возвращает TEXT("INVALID")
```

<a id="sym-589668"></a>

## UE::RenderTraceInsights::GetCommandListName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 94 · function

```
FString UE::RenderTraceInsights::GetCommandListName(const FCommandListInstance & CmdList)
```

AST · строки 94–97

```
96 Возвращает FString::Printf(TEXT("0x%llx"), CmdList.AppID)
```

<a id="sym-589669"></a>

## UE::RenderTraceInsights::GetTranslateTaskName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 99 · function

```
FString UE::RenderTraceInsights::GetTranslateTaskName(const FRHITranslateTask & Task)
```

AST · строки 99–102

```
101 Возвращает FString::Printf(TEXT("0x%llx"), Task.AppID)
```

<a id="sym-589670"></a>

## UE::RenderTraceInsights::GetExitStatusStr

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 104 · function

```
FString UE::RenderTraceInsights::GetExitStatusStr(uint8 ExitStatus)
```

AST · строки 104–111

```
106 Объявляет — FString ExitStatusStr;
107 Если (ExitStatus & 0x01)
107   Обновляет ExitStatusStr операцией += с TEXT("Processed ")
108 Если (ExitStatus & 0x02)
108   Обновляет ExitStatusStr операцией += с TEXT("Pending ")
109 Если (ExitStatusStr.IsEmpty())
109   Записывает в ExitStatusStr значение TEXT("Empty")
110 Возвращает ExitStatusStr
```

<a id="sym-589671"></a>

## UE::RenderTraceInsights::GetFirstChildTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 113 · function

```
TSharedPtr<const FBaseTimingTrack> UE::RenderTraceInsights::GetFirstChildTrack(TSharedPtr<const FTimingEventsTrack> Track)
```

AST · строки 113–127

```
115 Если (!Track.IsValid())
117   Возвращает nullptr
120 Объявляет — TArrayView<const TSharedRef<FBaseTimingTrack>> Children = Track->GetChildTracks();
121 Если (Children.IsEmpty())
123   Возвращает nullptr
126 Возвращает Children[0]
```

<a id="sym-589672"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::IEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 142 · function

```
UE::RenderTraceInsights::IEventDetailsBuilder::IEventDetailsBuilder(const IRenderTraceProvider & InProvider)
```

AST · строки 142–142

```
142 Инициализирует — : Provider(InProvider)
142 Пустое тело функции.
```

<a id="sym-589673"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::~IEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 143 · function

```
UE::RenderTraceInsights::IEventDetailsBuilder::~IEventDetailsBuilder()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-589674"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::GetDetailLevel

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 144 · prototype

```
EEventDetailLevel UE::RenderTraceInsights::IEventDetailsBuilder::GetDetailLevel() const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589675"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::AddTitle

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 145 · prototype

```
void UE::RenderTraceInsights::IEventDetailsBuilder::AddTitle(FStringView Title)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589676"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::AddNameValueTextLine

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 146 · prototype

```
void UE::RenderTraceInsights::IEventDetailsBuilder::AddNameValueTextLine(FStringView Name,FStringView Value)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589677"></a>

## UE::RenderTraceInsights::IEventDetailsBuilder::GetProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 147 · function

```
const IRenderTraceProvider & UE::RenderTraceInsights::IEventDetailsBuilder::GetProvider() const
```

Границы Ctags · строки 147–147

```
147 Возвращает Provider
```

<a id="sym-589678"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::FTooltipEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 155 · function

```
UE::RenderTraceInsights::FTooltipEventDetailsBuilder::FTooltipEventDetailsBuilder(const IRenderTraceProvider & InProvider,FTooltipDrawState & InTooltip)
```

AST · строки 155–160

```
156 Инициализирует — : IEventDetailsBuilder(InProvider) , Tooltip(InTooltip)
159 Вызывает Tooltip.ResetContent()
```

<a id="sym-589679"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::~FTooltipEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 162 · function

```
UE::RenderTraceInsights::FTooltipEventDetailsBuilder::~FTooltipEventDetailsBuilder()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-589680"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::GetDetailLevel

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 164 · function

```
EEventDetailLevel UE::RenderTraceInsights::FTooltipEventDetailsBuilder::GetDetailLevel() const
```

AST · строки 164–164

```
164 Возвращает EEventDetailLevel::Brief
```

<a id="sym-589681"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::AddTitle

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 166 · function

```
void UE::RenderTraceInsights::FTooltipEventDetailsBuilder::AddTitle(FStringView Title)
```

Передаёт управление Tooltip.AddTitle с аргументами Title. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Tooltip.AddTitle(Title)
```

<a id="sym-589682"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::AddNameValueTextLine

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 171 · function

```
void UE::RenderTraceInsights::FTooltipEventDetailsBuilder::AddNameValueTextLine(FStringView Name,FStringView Value)
```

Передаёт управление Tooltip.AddNameValueTextLine с аргументами Name, Value. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает Tooltip.AddNameValueTextLine(Name, Value)
```

<a id="sym-589683"></a>

## UE::RenderTraceInsights::FTooltipEventDetailsBuilder::Finish

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 176 · function

```
void UE::RenderTraceInsights::FTooltipEventDetailsBuilder::Finish()
```

Передаёт управление Tooltip.UpdateLayout без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Tooltip.UpdateLayout()
```

<a id="sym-589684"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::FClipboardEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 188 · function

```
UE::RenderTraceInsights::FClipboardEventDetailsBuilder::FClipboardEventDetailsBuilder(const IRenderTraceProvider & InProvider)
```

AST · строки 188–188

```
188 Инициализирует — : IEventDetailsBuilder(InProvider)
188 Пустое тело функции.
```

<a id="sym-589685"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::~FClipboardEventDetailsBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 189 · function

```
UE::RenderTraceInsights::FClipboardEventDetailsBuilder::~FClipboardEventDetailsBuilder()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-589686"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::GetDetailLevel

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 191 · function

```
EEventDetailLevel UE::RenderTraceInsights::FClipboardEventDetailsBuilder::GetDetailLevel() const
```

AST · строки 191–191

```
191 Возвращает EEventDetailLevel::Full
```

<a id="sym-589687"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::AddTitle

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 193 · function

```
void UE::RenderTraceInsights::FClipboardEventDetailsBuilder::AddTitle(FStringView Title)
```

AST · строки 193–197

```
195 Операция — StringBuilder << Title
196 Операция — StringBuilder << TEXT("\n")
```

<a id="sym-589688"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::AddNameValueTextLine

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 199 · function

```
void UE::RenderTraceInsights::FClipboardEventDetailsBuilder::AddNameValueTextLine(FStringView Name,FStringView Value)
```

AST · строки 199–205

```
201 Операция — StringBuilder << Name
202 Операция — StringBuilder << TEXT(" ")
203 Операция — StringBuilder << Value
204 Операция — StringBuilder << TEXT("\n")
```

<a id="sym-589689"></a>

## UE::RenderTraceInsights::FClipboardEventDetailsBuilder::Finish

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 207 · function

```
void UE::RenderTraceInsights::FClipboardEventDetailsBuilder::Finish()
```

AST · строки 207–210

```
209 Вызывает FPlatformApplicationMisc::ClipboardCopy(StringBuilder.ToString())
```

<a id="sym-589690"></a>

## UE::RenderTraceInsights::GetAppIDForItemID

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 216 · prototype

```
uint64 UE::RenderTraceInsights::GetAppIDForItemID(const IRenderTraceProvider & Provider,uint32 ItemID)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0590.md#sym-589691) · [вариант 2](symbols-0590.md#sym-589692)

<a id="sym-589691"></a>

## UE::RenderTraceInsights::GetAppIDForItemID

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 217 · function

```
uint64 UE::RenderTraceInsights::GetAppIDForItemID(const IRenderTraceProvider & Provider,uint32 ItemID)
```

AST · строки 217–217

```
217 Возвращает Provider.GetCommandList(ItemID).AppID
```

<a id="sym-589692"></a>

## UE::RenderTraceInsights::GetAppIDForItemID

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 218 · function

```
uint64 UE::RenderTraceInsights::GetAppIDForItemID(const IRenderTraceProvider & Provider,uint32 ItemID)
```

AST · строки 218–218

```
218 Возвращает Provider.GetRHITranslateTask(ItemID).AppID
```

<a id="sym-589693"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::FAppIDListBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 224 · function

```
UE::RenderTraceInsights::FAppIDListBuilder::FAppIDListBuilder(IEventDetailsBuilder & InDetailsBuilder,int32 InNumItems)
```

AST · строки 224–227

```
225 Инициализирует — : DetailsBuilder(InDetailsBuilder) , NumItems(InNumItems)
227 Пустое тело функции.
```

<a id="sym-589694"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::~FAppIDListBuilder

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 228 · function

```
UE::RenderTraceInsights::FAppIDListBuilder::~FAppIDListBuilder()
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-589695"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::AddItem

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 230 · function

```
void UE::RenderTraceInsights::FAppIDListBuilder::AddItem(uint64 AppID)
```

AST · строки 230–244

```
232 Обновляет Line операцией += с FString::Printf(TEXT("0x%llx"), AppID)
233 Если (ItemIdx < NumItems - 1)
235   Обновляет Line операцией += с TEXT(", ")
237 Операция — ++ItemIdx
239 Если ((ItemIdx % 8) == 0)
241   Вызывает DetailsBuilder.AddNameValueTextLine(TEXTVIEW(""), Line)
242   Записывает в Line значение TEXT("")
```

<a id="sym-589696"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::AddEvents

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 246 · function

```
void UE::RenderTraceInsights::FAppIDListBuilder::AddEvents(TConstArrayView<FEventInterval> Events,bool bFinish)
```

AST · строки 246–258

```
248 Перебор — for (const FEventInterval& Event : Events)
250   Объявляет — uint64 AppID = GetAppIDForItemID<ItemType>(DetailsBuilder.GetProvider(), Event.ItemID);
251   Вызывает AddItem(AppID)
254 Если (bFinish)
256   Вызывает Finish()
```

<a id="sym-589697"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::AddIDs

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 260 · function

```
void UE::RenderTraceInsights::FAppIDListBuilder::AddIDs(TConstArrayView<uint64> AppIDs,bool bFinish)
```

AST · строки 260–271

```
262 Перебор — for (uint64 ID : AppIDs)
264   Вызывает AddItem(ID)
267 Если (bFinish)
269   Вызывает Finish()
```

<a id="sym-589698"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::Finish

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 273 · function

```
void UE::RenderTraceInsights::FAppIDListBuilder::Finish()
```

AST · строки 273–279

```
275 Если (!Line.IsEmpty())
277   Вызывает DetailsBuilder.AddNameValueTextLine(TEXTVIEW(""), Line)
```

<a id="sym-589699"></a>

## UE::RenderTraceInsights::FAppIDListBuilder::AddAllEvents

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 281 · function

```
void UE::RenderTraceInsights::FAppIDListBuilder::AddAllEvents(IEventDetailsBuilder & DetailsBuilder,const TCHAR * Title,TConstArrayView<FEventInterval> Events)
```

AST · строки 281–286

```
283 Объявляет — FAppIDListBuilder<ItemType> ListBuilder(DetailsBuilder, Events.Num());
284 Вызывает DetailsBuilder.AddNameValueTextLine(Title, LexToString(Events.Num()))
285 Вызывает ListBuilder.AddEvents(Events, true)
```

<a id="sym-589700"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::FRenderTraceRelation

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 295 · function

```
UE::RenderTraceInsights::FRenderTraceRelation::FRenderTraceRelation(TSharedPtr<const FBaseTimingTrack> InSourceTrack,double InSourceTime,uint32 InSourceDepth,TSharedPtr<const FBaseTimingTrack> InTargetTrack,double InTargetTime,uint32 InTargetDepth,const FLinearColor & InColor)
```

AST · строки 295–304

```
296 Инициализирует — : SourceTrack(InSourceTrack) , TargetTrack(InTargetTrack) , SourceTime(InSourceTime) , TargetTime(InTargetTime) , SourceDepth(InSourceDepth) , TargetDepth(InTargetDepth) , Color(InColor)
303 Пустое тело функции.
```

<a id="sym-589701"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::Draw

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 306 · function

```
void UE::RenderTraceInsights::FRenderTraceRelation::Draw(const UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

AST · строки 306–417

```
308 Объявляет — int32 LayerId = Helper.GetRelationLayerId();
310 Объявляет — TSharedPtr<const FBaseTimingTrack> SourceTrackShared = SourceTrack.Pin();
311 Объявляет — TSharedPtr<const FBaseTimingTrack> TargetTrackShared = TargetTrack.Pin();
313 Если (!SourceTrackShared.IsValid() || !TargetTrackShared.IsValid() || (!SourceTrackShared->IsVisible() && !TargetTrackShared->IsVisible()))
315   Завершает вызов без значения
318 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenScrollableTracks)
320   Если (SourceTrackShared->GetLocation() != ETimingTrackLocation::Scrollable || TargetTrackShared->GetLocation() != ETimingTrackLocation::Scrollable)
323     Завершает вызов без значения
327 Если (Filter == ITimingEventRelation::EDrawFilter::BetweenDockedTracks)
329   Если (SourceTrackShared->GetLocation() == ETimingTrackLocation::Scrollable && TargetTrackShared->GetLocation() == ETimingTrackLocation::Scrollable)
332     Завершает вызов без значения
335   Записывает в LayerId значение DrawContext.LayerId
338 Объявляет — FVector2D StartPoint, EndPoint;
340 Записывает в StartPoint.X значение Viewport.TimeToSlateUnitsRounded(SourceTime)
341 Записывает в EndPoint.X значение Viewport.TimeToSlateUnitsRounded(TargetTime)
342 Если (FMath::Max(StartPoint.X, EndPoint.X) < 0.0f || FMath::Min(StartPoint.X, EndPoint.X) > Viewport.GetWidth())
344   Завершает вызов без значения
347 Объявляет — const auto ComputeY = [&Viewport](const FBaseTimingTrack* Track, uint32 Depth) -> float { const float ChildTracksHeight = Track->GetChildTracksTopHeight(Viewport.GetLayout()); const float LaneY = Viewport.GetLayout().GetLaneY(Depth) + Viewport.GetLayout().EventH / 2.0f; return Track->GetPosY() + ChildTracksHeight + LaneY; };
353 Записывает в StartPoint.Y значение ComputeY(SourceTrackShared.Get(), SourceDepth)
354 Записывает в EndPoint.Y значение ComputeY(TargetTrackShared.Get(), TargetDepth)
356 Объявляет — const double Distance = FVector2D::Distance(StartPoint, EndPoint);
357 Объявляет — constexpr double LineHeightAtStart = 4.0;
358 Объявляет — constexpr double LineLengthAtStart = 4.0;
359 Объявляет — constexpr double LineLengthAtEnd = 12.0;
360 Объявляет — constexpr float OutlineThickness = 5.0f;
361 Объявляет — constexpr float LineThickness = 3.0f;
362 Объявляет — constexpr double ArrowDirectionLen = 10.0;
363 Объявляет — constexpr double ArrowRotationAngle = 20.0;
365 Объявляет — const FVector2D StartDir(FMath::Max((EndPoint.X - StartPoint.X), 4.0 * (LineLengthAtStart + LineLengthAtEnd)), 0.0);
366 Объявляет — FVector2D ArrowDirection;
370 Объявляет — TArray<FVector2D> LinePoints;
371 Вызывает LinePoints.SetNum(2)
373 Объявляет — constexpr FLinearColor OutlineColor(0.0f, 0.0f, 0.0f, 1.0f);
374 Объявляет — const int32 OutlineLayerId = LayerId - 1;
376 Объявляет — const auto DrawLine = [&DrawContext, LayerId, OutlineLayerId, OutlineColor, Color=Color, &LinePoints](FVector2D Start, FVector2D End) { LinePoints[0] = Start; LinePoints[1] = End; DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness); DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness); };
384 Вызывает DrawLine(StartPoint + FVector2D(0.0, -LineHeightAtStart / 2.0), StartPoint + FVector2D(0.0, LineHeightAtStart / 2.0))
386 Объявляет — constexpr double MinDistance = 1.5 * (LineLengthAtStart + LineLengthAtEnd);
387 Объявляет — constexpr double MaxDistance = 10000.0;
388 Если (Distance > MinDistance && Distance < MaxDistance && !FMath::IsNearlyEqual(StartPoint.Y, EndPoint.Y))
391   Объявляет — FVector2D SplineStart(StartPoint.X + LineLengthAtStart, StartPoint.Y);
392   Объявляет — FVector2D SplineEnd(EndPoint.X - LineLengthAtEnd, EndPoint.Y);
393   Вызывает DrawLine(StartPoint, SplineStart)
395   Вызывает DrawContext.DrawSpline(OutlineLayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, OutlineThickness, OutlineColor)
396   Вызывает DrawContext.DrawSpline(LayerId, 0.0f, 0.0f, SplineStart, StartDir, SplineEnd, StartDir, LineThickness, Color)
398   Вызывает DrawLine(SplineEnd, EndPoint)
401   Записывает в ArrowDirection значение FVector2D(-ArrowDirectionLen, 0.0)
403 Иначе
406   Вызывает DrawLine(StartPoint, EndPoint)
409   Записывает в ArrowDirection значение StartPoint - EndPoint
410   Вызывает ArrowDirection.Normalize()
411   Обновляет ArrowDirection операцией *= с ArrowDirectionLen
415 Вызывает DrawLine(EndPoint, EndPoint + ArrowDirection.GetRotated(-ArrowRotationAngle))
416 Вызывает DrawLine(EndPoint, EndPoint + ArrowDirection.GetRotated(+ArrowRotationAngle))
```

<a id="sym-589702"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::Draw::__anon94c0a9a30102

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 347 · function

```
float UE::RenderTraceInsights::FRenderTraceRelation::Draw::__anon94c0a9a30102(const FBaseTimingTrack* Track, uint32 Depth)
```

Лямбда AST · строки 347–351

```
347 Захват лямбды — [&Viewport]
348 Объявляет — const float ChildTracksHeight = Track->GetChildTracksTopHeight(Viewport.GetLayout());
349 Объявляет — const float LaneY = Viewport.GetLayout().GetLaneY(Depth) + Viewport.GetLayout().EventH / 2.0f;
350 Возвращает Track->GetPosY() + ChildTracksHeight + LaneY
```

<a id="sym-589703"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::Draw::__anon94c0a9a30202

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 376 · function

```
UE::RenderTraceInsights::FRenderTraceRelation::Draw::__anon94c0a9a30202(FVector2D Start, FVector2D End)
```

Лямбда AST · строки 376–381

```
376 Захват лямбды — [&DrawContext, LayerId, OutlineLayerId, OutlineColor, Color=Color, &LinePoints]
377 Записывает в LinePoints[0] значение Start
378 Записывает в LinePoints[1] значение End
379 Вызывает DrawContext.DrawLines(OutlineLayerId, 0.0f, 0.0f, LinePoints, OutlineColor, /*bAntialias=*/ true, OutlineThickness)
380 Вызывает DrawContext.DrawLines(LayerId, 0.0f, 0.0f, LinePoints, Color, /*bAntialias=*/ true, LineThickness)
```

<a id="sym-589704"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::FRenderTraceTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 419 · function

```
UE::RenderTraceInsights::FRenderTraceTrack::FRenderTraceTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 419–424

```
420 Инициализирует — : FTimingEventsTrack(Name) , SharedData(InSharedData) , Timeline(InTimeline)
423 Пустое тело функции.
```

<a id="sym-589705"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::GetEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 426 · function

```
const TSharedPtr<const ITimingEvent> UE::RenderTraceInsights::FRenderTraceTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

AST · строки 426–468

```
428 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
429 Если (!Timeline || !Provider)
431   Возвращает nullptr
434 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*Provider);
436 Объявляет — const double Tolerance = 2.0 * SecondsPerPixel;
439 Объявляет — TSharedPtr<FTimingEvent> FoundEvent;
440 Вызывает Timeline->EnumerateEvents(InTime - Tolerance, InTime + Tolerance, [this, Depth, InTime, &FoundEvent](double TimelineEventStart, double TimelineEventEnd, uint32 TimelineEventDepth, const FRenderTraceEvent& TimelineEvent) { if (InTime < TimelineEventStart || InTime > TimelineEventEnd) { return TraceServices::EEventEnumerate::Continue; } // Allow the subclass to customize the find event logic. FoundEvent = GetEventAtTime(InTime, Depth, TimelineEventStart, TimelineEventEnd, TimelineEventDepth, TimelineEvent); if (FoundEvent.IsValid()) { return TraceServices::EEventEnumerate::Stop; } // In most cases we can just use the timeline event at the corresponding depth. if (TimelineEventDepth == Depth) { // We'll just use FTimingEvent since it has a uint64 field (Type) where we can pack our 32-bit item and parent IDs. Hacky but works for now. const uint64 Packed = ((uint64)TimelineEvent.ParentItemID << 32) | TimelineEvent.ItemID; FoundEvent = MakeShared<FTimingEvent>(SharedThis(this), TimelineEventStart, TimelineEventEnd, Depth, Packed); return TraceServices::EEventEnumerate::Stop; } return TraceServices::EEventEnumerate::Continue; })
467 Возвращает FoundEvent
```

<a id="sym-589706"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::GetEvent::__anon94c0a9a30302

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 442 · function

```
UE::RenderTraceInsights::FRenderTraceTrack::GetEvent::__anon94c0a9a30302(double TimelineEventStart, double TimelineEventEnd, uint32 TimelineEventDepth, const FRenderTraceEvent& TimelineEvent)
```

Лямбда AST · строки 442–465

```
441 Захват лямбды — [this, Depth, InTime, &FoundEvent]
443 Если (InTime < TimelineEventStart || InTime > TimelineEventEnd)
445   Возвращает TraceServices::EEventEnumerate::Continue
449 Записывает в FoundEvent значение GetEventAtTime(InTime, Depth, TimelineEventStart, TimelineEventEnd, TimelineEventDepth, TimelineEvent)
450 Если (FoundEvent.IsValid())
452   Возвращает TraceServices::EEventEnumerate::Stop
456 Если (TimelineEventDepth == Depth)
459   Объявляет — const uint64 Packed = ((uint64)TimelineEvent.ParentItemID << 32) | TimelineEvent.ItemID;
460   Записывает в FoundEvent значение MakeShared<FTimingEvent>(SharedThis(this), TimelineEventStart, TimelineEventEnd, Depth, Packed)
461   Возвращает TraceServices::EEventEnumerate::Stop
464 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-589707"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 470 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

AST · строки 470–491

```
472 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
473 Если (!Timeline || !Provider)
475   Завершает вызов без значения
478 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*Provider);
480 Объявляет — const FTimingTrackViewport& Viewport = Context.GetViewport();
481 Объявляет — const double SecondsPerPixel = 1.0 / Viewport.GetScaleX();
483 Вызывает Timeline->EnumerateEventsDownSampled(Viewport.GetStartTime(), Viewport.GetEndTime(), SecondsPerPixel, [this, &Builder, Provider](double InStartTime, double InEndTime, uint32 InDepth, const FRenderTraceEvent& InEvent) { // TODO: use string views here to avoid allocations. Currently not possible because some event names are built on the fly. FString EventName = GetEventName(Provider, InDepth, InEvent); Builder.AddEvent(InStartTime, InEndTime, InDepth, *EventName); CustomizeEventDrawState(Builder, InStartTime, InEndTime, InDepth, InEvent); return TraceServices::EEventEnumerate::Continue; })
```

<a id="sym-589708"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState::__anon94c0a9a30402

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 484 · function

```
UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState::__anon94c0a9a30402(double InStartTime, double InEndTime, uint32 InDepth, const FRenderTraceEvent& InEvent)
```

Лямбда AST · строки 484–490

```
483 Захват лямбды — [this, &Builder, Provider]
486 Объявляет — FString EventName = GetEventName(Provider, InDepth, InEvent);
487 Вызывает Builder.AddEvent(InStartTime, InEndTime, InDepth, *EventName)
488 Вызывает CustomizeEventDrawState(Builder, InStartTime, InEndTime, InDepth, InEvent)
489 Возвращает TraceServices::EEventEnumerate::Continue
```

<a id="sym-589709"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::OnClipboardCopyEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 493 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

AST · строки 493–508

```
495 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
496 Если (!Provider)
498   Завершает вызов без значения
501 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*Provider);
503 Объявляет — const FTimingEvent& TimingEvent = InSelectedEvent.As<FTimingEvent>();
505 Объявляет — FClipboardEventDetailsBuilder Builder(*Provider);
506 Вызывает PopulateEventDetails(Builder, TimingEvent)
507 Вызывает Builder.Finish()
```

<a id="sym-589710"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::InitTooltip

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 510 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & TooltipEvent) const
```

AST · строки 510–541

```
512 Если (!TooltipEvent.Is<FTimingEvent>())
514   Завершает вызов без значения
517 Если (!TooltipEvent.CheckTrack(this))
520   Перебор — for (const TSharedRef<FBaseTimingTrack>& Track : GetChildTracks())
522     Вызывает Track->InitTooltip(Tooltip, TooltipEvent)
524   Завершает вызов без значения
527 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
528 Если (!Provider)
530   Вызывает Tooltip.ResetContent()
531   Вызывает Tooltip.UpdateLayout()
532   Завершает вызов без значения
535 Объявляет — TraceServices::FProviderReadScopeLock ProviderReadScope(*Provider);
536 Объявляет — const FTimingEvent& TimingEvent = TooltipEvent.As<FTimingEvent>();
538 Объявляет — FTooltipEventDetailsBuilder Builder(*Provider, Tooltip);
539 Вызывает PopulateEventDetails(Builder, TimingEvent)
540 Вызывает Builder.Finish()
```

<a id="sym-589711"></a>

## UE::RenderTraceInsights::FCommandListTrack::FCommandListTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 543 · function

```
UE::RenderTraceInsights::FCommandListTrack::FCommandListTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 543–546

```
544 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
545 Пустое тело функции.
```

<a id="sym-589712"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateCommandListEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 548 · function

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateCommandListEventDetails(IEventDetailsBuilder & Builder,uint32 CmdListID) const
```

AST · строки 548–631

```
550 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
551 Объявляет — const FCommandListInstance& CmdList = Provider.GetCommandList(CmdListID);
553 Вызывает Builder.AddTitle(FString::Printf(TEXT("Command list %s"), *GetCommandListName(CmdList)))
554 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Type:"), GetCommandListTypeName(CmdList.Type))
557 Объявляет — FString FlagList;
558 Вызывает ADD_FLAG_TO_LIST(CmdList.RecordingFlags, ECommandListRecordingFlag, UsesLockFence)
559 Если (FlagList.IsEmpty())
559   Записывает в FlagList значение TEXT("None")
560 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Flags:"), FlagList)
563 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Creation Time:"), Insights::FormatTime(CmdList.CreateTime, UE::Insights::FTimeValue::Microsecond))
565 Если (CmdList.FinishRecordingTime != 0.0)
567   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Finish Recording Time:"), Insights::FormatTime(CmdList.FinishRecordingTime, UE::Insights::FTimeValue::Microsecond))
570 Если (CmdList.SubmitTime != 0.0)
572   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Submit Time:"), Insights::FormatTime(CmdList.SubmitTime, UE::Insights::FTimeValue::Microsecond))
575 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Destruction Time:"), Insights::FormatTime(CmdList.DestroyTime, UE::Insights::FTimeValue::Microsecond))
577 Если (CmdList.DetachedCmdListID != INVALID_EVENT_ID)
579   Объявляет — const FCommandListInstance& DetachedCmdList = Provider.GetCommandList(CmdList.DetachedCmdListID);
580   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Detached To:"), GetCommandListName(DetachedCmdList))
581   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Detached At:"), Insights::FormatTime(CmdList.DetachTime, UE::Insights::FTimeValue::Microsecond))
584 Если (CmdList.SourceCmdListID != INVALID_EVENT_ID)
586   Объявляет — const FCommandListInstance& SourceCmdList = Provider.GetCommandList(CmdList.SourceCmdListID);
587   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Detached From:"), GetCommandListName(SourceCmdList))
588   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Detached At:"), Insights::FormatTime(SourceCmdList.DetachTime, UE::Insights::FTimeValue::Microsecond))
591 Если (CmdList.DetachedCmdListID == INVALID_EVENT_ID)
594   Если (CmdList.SubmitPassID != INVALID_EVENT_ID)
596     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Submitted By:"), LexToString(CmdList.SubmitPassID))
598   Иначе
600     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("NOT SUBMITTED"), TEXTVIEW(""))
603   Если (CmdList.TranslateTaskID != INVALID_EVENT_ID)
605     Объявляет — const FRHITranslateTask& TranslateTask = Provider.GetRHITranslateTask(CmdList.TranslateTaskID);
606     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Translated By:"), GetTranslateTaskName(TranslateTask))
608   Иначе
610     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("NOT TRANSLATED"), TEXTVIEW(""))
614 Если (!CmdList.RecordingEvents.IsEmpty())
616   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Recording Events:"), LexToString(CmdList.RecordingEvents.Num()))
617   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Recording Interval:"), FString::Printf(TEXT("%s -> %s"), *Insights::FormatTime(CmdList.RecordingEvents[0].Start, UE::Insights::FTimeValue::Microsecond), *Insights::FormatTime(CmdList.RecordingEvents.Last().End, UE::Insights::FTimeValue::Microsecond) ))
622   Если (Builder.GetDetailLevel() == EEventDetailLevel::Full)
624     Перебор — for (const FEventInterval& RecordingEvent : CmdList.RecordingEvents)
626       Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(RecordingEvent.ItemID);
627       Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), Pass.Name)
```

<a id="sym-589713"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateRecordingEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 633 · function

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateRecordingEventDetails(IEventDetailsBuilder & Builder,uint32 PassID,double StartTime,double EndTime) const
```

AST · строки 633–642

```
635 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
636 Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(PassID);
638 Вызывает Builder.AddTitle(Pass.Name)
639 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Type:"), GetRDGPassTypeName(Pass.Type))
640 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Recording Start:"), Insights::FormatTime(StartTime, UE::Insights::FTimeValue::Microsecond))
641 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Recording Duration:"), Insights::FormatTimeAuto(EndTime - StartTime))
```

<a id="sym-589714"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 644 · function

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 644–665

```
646 Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
647 Выбор ветви — switch (Event.GetDepth())
649   Ветка 0
651     Вызывает PopulateCommandListEventDetails(Builder, ItemID)
652     Выходит из ближайшего цикла или switch — break;
655   Ветка 1
657     Вызывает PopulateRecordingEventDetails(Builder, ItemID, Event.GetStartTime(), Event.GetEndTime())
658     Выходит из ближайшего цикла или switch — break;
661   Ветка default
662     Вызывает checkNoEntry()
663     Завершает вызов без значения
```

<a id="sym-589715"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnCommandListSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 667 · function

```
void UE::RenderTraceInsights::FCommandListTrack::OnCommandListSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 667–762

```
669 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
670 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
671 Вызывает check(TimingView && Provider)
673 Объявляет — const uint32 CmdListID = static_cast<uint32>(InSelectedEvent.GetType());
674 Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(CmdListID);
677 Перебор — for (const FEventInterval& RecordingEvent : CmdList.RecordingEvents)
679   Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(RecordingEvent.ItemID);
680   Объявляет — TSharedPtr<const FRDGThreadTrack> PassTrack = SharedData.GetRDGThreadTrack(Pass.ExecThreadID);
681   Если (!PassTrack.IsValid())
683     Переходит к следующей итерации — continue;
686   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( PassTrack, Pass.StartTime, 0, SharedThis(this), RecordingEvent.Start, 1, GRelationColorRecording );
690   Вызывает TimingView->AddRelation(Relation)
694 Если (CmdList.DetachedCmdListID != INVALID_EVENT_ID)
696   Объявляет — const FCommandListInstance& DetachedCmdList = Provider->GetCommandList(CmdList.DetachedCmdListID);
697   Объявляет — TSharedPtr<const FCommandListTrack> DetachedCmdListTrack = SharedData.GetCommandListTrack(DetachedCmdList.TimelineIndex);
698   Если (DetachedCmdListTrack.IsValid())
700     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), CmdList.DetachTime, 0, DetachedCmdListTrack, CmdList.DetachTime, 0, GRelationColorDetach );
704     Вызывает TimingView->AddRelation(Relation)
709 Если (CmdList.Type == ECommandListType::Detached && CmdList.SourceCmdListID != INVALID_EVENT_ID)
711   Объявляет — const FCommandListInstance& SourceCmdList = Provider->GetCommandList(CmdList.SourceCmdListID);
712   Если (SourceCmdList.DetachedCmdListID == CmdListID)
714     Объявляет — TSharedPtr<const FCommandListTrack> SourceCmdListTrack = SharedData.GetCommandListTrack(SourceCmdList.TimelineIndex);
715     Если (SourceCmdListTrack.IsValid())
717       Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SourceCmdListTrack, SourceCmdList.DetachTime, 0, SharedThis(this), SourceCmdList.DetachTime, 0, GRelationColorDetach );
721       Вызывает TimingView->AddRelation(Relation)
727 Если (CmdList.SubmitPassID != INVALID_EVENT_ID)
729   Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(CmdList.SubmitPassID);
730   Объявляет — TSharedPtr<const FBaseTimingTrack> RTSubmissionTrack = GetFirstChildTrack(SharedData.GetRDGThreadTrack(Pass.ExecThreadID));
731   Если (RTSubmissionTrack.IsValid())
733     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( RTSubmissionTrack, Pass.StartTime, 0, SharedThis(this), CmdList.TimelineStart, 0, GRelationColorSubmitCmdList );
737     Вызывает TimingView->AddRelation(Relation)
742 Если (CmdList.TranslateTaskID != INVALID_EVENT_ID)
744   Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(CmdList.TranslateTaskID);
745   Объявляет — TSharedPtr<const FRHIThreadTrack> TaskTrack = SharedData.GetRHIThreadTrack(Task.ThreadID);
746   Если (TaskTrack.IsValid())
748     Перебор — for (const FEventInterval& CmdListEvent : Task.ProcessedItems)
750       Если (CmdListEvent.ItemID == CmdListID)
752         Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), CmdList.FinishRecordingTime, 0, TaskTrack, CmdListEvent.Start, 1, GRelationColorTranslate );
756         Вызывает TimingView->AddRelation(Relation)
757         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-589716"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnRecordingEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 764 · function

```
void UE::RenderTraceInsights::FCommandListTrack::OnRecordingEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 764–783

```
766 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
767 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
768 Вызывает check(TimingView && Provider)
770 Объявляет — const uint32 PassID = static_cast<uint32>(InSelectedEvent.GetType());
771 Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(PassID);
772 Объявляет — TSharedPtr<const FRDGThreadTrack> PassTrack = SharedData.GetRDGThreadTrack(Pass.ExecThreadID);
773 Если (!PassTrack.IsValid())
775   Завершает вызов без значения
778 Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( PassTrack, Pass.StartTime, 0, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorRecording );
782 Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589717"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 785 · function

```
void UE::RenderTraceInsights::FCommandListTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 785–809

```
787 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
788 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
789 Если (!TimingView || !Provider)
791   Завершает вызов без значения
794 Объявляет — const uint32 Depth = InSelectedEvent.GetDepth();
795 Выбор ветви — switch (Depth)
797   Ветка 0
798     Вызывает OnCommandListSelected(InSelectedEvent)
799     Выходит из ближайшего цикла или switch — break;
801   Ветка 1
802     Вызывает OnRecordingEventSelected(InSelectedEvent)
803     Выходит из ближайшего цикла или switch — break;
805   Ветка default
806     Вызывает checkNoEntry()
807     Завершает вызов без значения
```

<a id="sym-589718"></a>

## UE::RenderTraceInsights::FCommandListTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 811 · function

```
FString UE::RenderTraceInsights::FCommandListTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 811–835

```
813 Выбор ветви — switch (InDepth)
815   Ветка 0
818     Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(InEvent.ItemID);
819     Возвращает GetCommandListName(CmdList)
822   Ветка 1
825     Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(InEvent.ItemID);
826     Возвращает Pass.Name
829   Ветка default
831     Вызывает checkNoEntry()
832     Возвращает TEXT("invalid")
```

<a id="sym-589719"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::FRDGThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 837 · function

```
UE::RenderTraceInsights::FRDGThreadTrack::FRDGThreadTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 837–840

```
838 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
839 Пустое тело функции.
```

<a id="sym-589720"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 842 · function

```
void UE::RenderTraceInsights::FRDGThreadTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 842–901

```
844 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
845 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
846 Если (!TimingView || !Provider)
848   Завершает вызов без значения
851 Объявляет — const uint32 PassID = static_cast<uint32>(InSelectedEvent.GetType());
852 Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(PassID);
853 Вызывает check(Pass.Type != ERDGPassType::Submit)
856 Объявляет — TSharedPtr<const FBaseTimingTrack> CpuThreadTrack = SharedData.GetCpuThreadTrack(Pass.ExecThreadID);
857 Если (CpuThreadTrack)
859   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Pass.StartTime, 0, CpuThreadTrack, Pass.StartTime, 0, GRelationColorExecThread );
862   Вызывает TimingView->AddRelation(Relation)
866 Перебор — for (uint32 CmdListID : Pass.CommandListIDs)
868   Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(CmdListID);
872   Если (CmdList.TimelineIndex < 0)
874     Переходит к следующей итерации — continue;
877   Объявляет — TSharedPtr<const FCommandListTrack> CmdListTrack = SharedData.GetCommandListTrack(CmdList.TimelineIndex);
878   Если (!CmdListTrack.IsValid())
880     Переходит к следующей итерации — continue;
883   Перебор — for (const FEventInterval& RecordEvent : CmdList.RecordingEvents)
885     Если (RecordEvent.ItemID != PassID)
887       Переходит к следующей итерации — continue;
891     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Pass.StartTime, 0, CmdListTrack, RecordEvent.Start, 1, GRelationColorRecording );
895     Вызывает TimingView->AddRelation(Relation)
898     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-589721"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 903 · function

```
void UE::RenderTraceInsights::FRDGThreadTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 903–969

```
905 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
906 Объявляет — const uint32 PassID = static_cast<uint32>(Event.GetType());
907 Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(PassID);
908 Вызывает check(Pass.Type != ERDGPassType::Submit)
910 Вызывает Builder.AddTitle(Pass.Name)
911 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Type:"), GetRDGPassTypeName(Pass.Type))
913 Объявляет — FString FlagList;
914 Объявляет — bool bShowFlags = false, bShowTaskMode = false, bShowDuration = false;
916 Выбор ветви — switch (Pass.Type)
918   Ветка ERDGPassType::Regular
919     Записывает в bShowFlags значение bShowTaskMode = bShowDuration = true
920     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, Raster)
921     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, Compute)
922     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, AsyncCompute)
923     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, Copy)
924     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, NeverCull)
925     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, SkipRenderPass)
926     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, NeverMerge)
927     Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassFlag, NeverParallel)
928     Выходит из ближайшего цикла или switch — break;
930   Ветка ERDGPassType::Dispatch
931     Записывает в bShowDuration значение true
932     Выходит из ближайшего цикла или switch — break;
934   Ветка default
935     Вызывает checkNoEntry()
936     Завершает вызов без значения
939 Если (bShowFlags)
941   Если (FlagList.IsEmpty())
941     Записывает в FlagList значение TEXT("None")
942   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Flags:"), FlagList)
945 Если (bShowTaskMode)
947   Объявляет — const TCHAR* TaskModeStr;
948   Выбор ветви — switch (Pass.TaskMode)
950     Ветка ERDGPassTaskMode::Inline
950       Записывает в TaskModeStr значение TEXT("Inline")
950       Выходит из ближайшего цикла или switch — break;
951     Ветка ERDGPassTaskMode::Await
951       Записывает в TaskModeStr значение TEXT("Await")
951       Выходит из ближайшего цикла или switch — break;
952     Ветка ERDGPassTaskMode::Async
952       Записывает в TaskModeStr значение TEXT("Async")
952       Выходит из ближайшего цикла или switch — break;
953     Ветка default
953       Записывает в TaskModeStr значение TEXT("INVALID")
953       Выходит из ближайшего цикла или switch — break;
956   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Task Mode:"), TaskModeStr)
959 Если (bShowDuration)
961   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Duration:"), Insights::FormatTimeAuto(Event.GetDuration()))
964 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Command Lists:"), LexToString(Pass.CommandListIDs.Num()))
965 Перебор — for (uint32 CmdListID : Pass.CommandListIDs)
967   Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), GetCommandListName(Provider.GetCommandList(CmdListID)))
```

<a id="sym-589722"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 971 · function

```
FString UE::RenderTraceInsights::FRDGThreadTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 971–975

```
973 Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(InEvent.ItemID);
974 Возвращает Pass.Name
```

<a id="sym-589723"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::FRenderThreadSubmissionTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 977 · function

```
UE::RenderTraceInsights::FRenderThreadSubmissionTrack::FRenderThreadSubmissionTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 977–980

```
978 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
979 Пустое тело функции.
```

<a id="sym-589724"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 982 · function

```
void UE::RenderTraceInsights::FRenderThreadSubmissionTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 982–1042

```
984 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
985 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
986 Если (!TimingView || !Provider)
988   Завершает вызов без значения
991 Объявляет — const uint32 PassID = static_cast<uint32>(InSelectedEvent.GetType());
992 Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(PassID);
993 Вызывает check(Pass.Type == ERDGPassType::Submit)
996 Объявляет — TSharedPtr<const FBaseTimingTrack> CpuThreadTrack = SharedData.GetCpuThreadTrack(Pass.ExecThreadID);
997 Если (CpuThreadTrack)
999   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Pass.StartTime, 0, CpuThreadTrack, Pass.StartTime, 0, GRelationColorExecThread );
1002   Вызывает TimingView->AddRelation(Relation)
1006 Перебор — for (uint32 CmdListID : Pass.CommandListIDs)
1008   Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(CmdListID);
1009   Если (CmdList.TimelineIndex < 0)
1011     Переходит к следующей итерации — continue;
1014   Объявляет — TSharedPtr<const FCommandListTrack> CmdListTrack = SharedData.GetCommandListTrack(CmdList.TimelineIndex);
1015   Если (!CmdListTrack.IsValid())
1017     Переходит к следующей итерации — continue;
1020   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Pass.StartTime, 0, CmdListTrack, CmdList.TimelineStart, 0, GRelationColorSubmitCmdList );
1024   Вызывает TimingView->AddRelation(Relation)
1028 Если (Pass.SubmitTaskID != INVALID_EVENT_ID)
1030   Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(Pass.SubmitTaskID);
1031   Вызывает check(Task.Type == ERHITranslateTaskType::Submit)
1032   Объявляет — TSharedPtr<const FBaseTimingTrack> RHISubmissionTrack = GetFirstChildTrack(SharedData.GetRHIThreadTrack(Task.ThreadID));
1033   Если (RHISubmissionTrack.IsValid())
1035     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), InSelectedEvent.GetEndTime(), 0, RHISubmissionTrack, Task.StartTime, 0, GRelationColorTriggerSubmission );
1039     Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589725"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1044 · function

```
FString UE::RenderTraceInsights::FRenderThreadSubmissionTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 1044–1048

```
1046 Объявляет — const FRDGPassInstance& Pass = Provider->GetRDGPass(InEvent.ItemID);
1047 Возвращает Pass.Name
```

<a id="sym-589726"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1050 · function

```
void UE::RenderTraceInsights::FRenderThreadSubmissionTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 1050–1082

```
1052 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1053 Объявляет — const uint32 PassID = static_cast<uint32>(Event.GetType());
1054 Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(PassID);
1055 Вызывает check(Pass.Type == ERDGPassType::Submit)
1057 Вызывает Builder.AddTitle(TEXTVIEW("Submit"))
1058 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("ID:"), LexToString(PassID))
1060 Объявляет — FString FlagList;
1061 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, SubmitToGPU)
1062 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, DeleteResources)
1063 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, FlushRHIThread)
1064 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, EndFrame)
1065 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, EnableBypass)
1066 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, DisableBypass)
1067 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, EnableDrawEvents)
1068 Вызывает ADD_FLAG_TO_LIST(Pass.Flags, ERDGPassSubmitFlag, DisableDrawEvents)
1069 Если (FlagList.IsEmpty())
1069   Записывает в FlagList значение TEXT("None")
1070 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Flags:"), FlagList)
1072 Если (Pass.SubmitTaskID != INVALID_EVENT_ID)
1074   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("RHI Submit Task:"), LexToString(Pass.SubmitTaskID))
1077 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Command Lists:"), LexToString(Pass.CommandListIDs.Num()))
1078 Перебор — for (uint32 CmdListID : Pass.CommandListIDs)
1080   Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), GetCommandListName(Provider.GetCommandList(CmdListID)))
```

<a id="sym-589727"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::FRHIThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1084 · function

```
UE::RenderTraceInsights::FRHIThreadTrack::FRHIThreadTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 1084–1087

```
1085 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
1086 Пустое тело функции.
```

<a id="sym-589728"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1089 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask(const IRenderTraceProvider & Provider,uint32 TaskID) const
```

AST · строки 1089–1152

```
1094 Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(TaskID);
1095 Если (Task.SplitFromTranslateTaskID < INVALID_EVENT_ID)
1098   Завершает вызов без значения
1101 Если (Task.ProcessedItems.IsEmpty())
1104   Записывает в Task.SplitFromTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1105   Завершает вызов без значения
1109 Объявляет — const FCommandListInstance& FirstCmdList = Provider.GetCommandList(Task.ProcessedItems[0].ItemID);
1110 Если (FirstCmdList.TranslatePrevJobAppID == 0)
1113   Записывает в Task.SplitFromTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1114   Завершает вызов без значения
1117 Объявляет — const uint32 PrevTaskID = Provider.FindRHITaskByPredicate(TaskID, 0.05, [&Task, &FirstCmdList](const FRHITranslateTask& OtherTask) -> int { if (OtherTask.AppID == FirstCmdList.TranslatePrevJobAppID) return 1; // If we encounter another task with the same app ID as ourselves it's a reused pointer, so we've moved past our lifetime. return (OtherTask.AppID == Task.AppID) ? -1 : 0; });
1124 Если (PrevTaskID == INVALID_EVENT_ID)
1126   Вызывает UE_LOGF(LogRenderTrace, Warning, "Translate task %llx (permanent ID %x) split from %llx: could not find previous task.", Task.AppID, TaskID, FirstCmdList.TranslatePrevJobAppID)
1127   Записывает в Task.SplitFromTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1128   Завершает вызов без значения
1131 Объявляет — const FRHITranslateTask& PrevTask = Provider.GetRHITranslateTask(PrevTaskID);
1132 Если (PrevTask.Type != ERHITranslateTaskType::Translate)
1134   Вызывает UE_LOGF(LogRenderTrace, Warning, "Translate task %llx (permanent ID %x) split from %llx: found previous task with permanent ID %x, but it's not a translate task.", Task.AppID, TaskID, FirstCmdList.TranslatePrevJobAppID, PrevTaskID)
1136   Записывает в Task.SplitFromTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1137   Завершает вызов без значения
1140 Если (PrevTask.SplitToTranslateTaskID != INVALID_EVENT_ID && PrevTask.SplitToTranslateTaskID != TaskID)
1142   Вызывает UE_LOGF(LogRenderTrace, Warning, "Translate task %llx (permanent ID %x) split from %llx: found previous task with permanent ID %x which already has a different split to ID: %x.", Task.AppID, TaskID, FirstCmdList.TranslatePrevJobAppID, PrevTaskID, PrevTask.SplitToTranslateTaskID)
1144   Записывает в Task.SplitFromTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1145   Завершает вызов без значения
1148 Записывает в Task.SplitFromTranslateTaskID значение PrevTaskID
1151 Записывает в PrevTask.SplitToTranslateTaskID значение TaskID
```

<a id="sym-589729"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask::__anon94c0a9a30502

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1118 · function

```
int UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask::__anon94c0a9a30502(const FRHITranslateTask& OtherTask)
```

Лямбда AST · строки 1118–1122

```
1117 Захват лямбды — [&Task, &FirstCmdList]
1119 Если (OtherTask.AppID == FirstCmdList.TranslatePrevJobAppID)
1119   Возвращает 1
1121 Возвращает (OtherTask.AppID == Task.AppID) ? -1 : 0
```

<a id="sym-589730"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1154 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask(const IRenderTraceProvider & Provider,uint32 TaskID) const
```

AST · строки 1154–1200

```
1158 Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(TaskID);
1159 Если (Task.SplitToTranslateTaskID < INVALID_EVENT_ID)
1162   Завершает вызов без значения
1166 Объявляет — const uint32 NextTaskID = Provider.FindRHITaskByPredicate(TaskID, 0.05, [&Provider, &Task](const FRHITranslateTask& OtherTask) -> int { if (OtherTask.Type == ERHITranslateTaskType::Translate && !OtherTask.ProcessedItems.IsEmpty()) { const FCommandListInstance& FirstCmdList = Provider.GetCommandList(OtherTask.ProcessedItems[0].ItemID); if (FirstCmdList.TranslatePrevJobAppID == Task.AppID) return 1; } // If we encounter another task with the same app ID as ourselves it's a reused pointer, so we've moved past our lifetime. return (OtherTask.AppID == Task.AppID) ? -1 : 0; } );
1180 Если (NextTaskID == INVALID_EVENT_ID)
1182   Записывает в Task.SplitToTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1183   Завершает вызов без значения
1186 Объявляет — const FRHITranslateTask& NextTask = Provider.GetRHITranslateTask(NextTaskID);
1187 Вызывает check(NextTask.Type == ERHITranslateTaskType::Translate)
1192 Вызывает CacheSplitFromTask(Provider, NextTaskID)
1193 Если (NextTask.SplitFromTranslateTaskID != TaskID)
1195   Записывает в Task.SplitToTranslateTaskID значение RELATED_TRANSLATE_JOB_NOT_FOUND
1196   Завершает вызов без значения
1199 Записывает в Task.SplitToTranslateTaskID значение NextTaskID
```

<a id="sym-589731"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask::__anon94c0a9a30602

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1168 · function

```
int UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask::__anon94c0a9a30602(const FRHITranslateTask& OtherTask)
```

Лямбда AST · строки 1168–1177

```
1167 Захват лямбды — [&Provider, &Task]
1169 Если (OtherTask.Type == ERHITranslateTaskType::Translate && !OtherTask.ProcessedItems.IsEmpty())
1171   Объявляет — const FCommandListInstance& FirstCmdList = Provider.GetCommandList(OtherTask.ProcessedItems[0].ItemID);
1172   Если (FirstCmdList.TranslatePrevJobAppID == Task.AppID)
1172     Возвращает 1
1176 Возвращает (OtherTask.AppID == Task.AppID) ? -1 : 0
```

<a id="sym-589732"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateJobDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1202 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateJobDetails(IEventDetailsBuilder & Builder,uint32 TaskID,const FRHITranslateTask & Task) const
```

AST · строки 1202–1264

```
1204 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1206 Вызывает Builder.AddTitle(FString::Printf(TEXT("Translate job %s"), *GetTranslateTaskName(Task)))
1209 Объявляет — FString FlagList;
1210 Вызывает ADD_FLAG_TO_LIST(Task.JobFlags, ERHITranslateJobFlag, Parallel)
1211 Вызывает ADD_FLAG_TO_LIST(Task.JobFlags, ERHITranslateJobFlag, UsingSubCmdLists)
1212 Если (FlagList.IsEmpty())
1212   Записывает в FlagList значение TEXT("None")
1213 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Flags:"), FlagList)
1216 Если (!Task.ProcessedItems.IsEmpty())
1218   Объявляет — const FCommandListInstance& FirstCmdList = Provider.GetCommandList(Task.ProcessedItems[0].ItemID);
1219   Объявляет — FString FlagList;
1220   Вызывает ADD_FLAG_TO_LIST(FirstCmdList.TranslateSplitFlags, ERHITranslateJobSplitFlag, Parallel)
1221   Вызывает ADD_FLAG_TO_LIST(FirstCmdList.TranslateSplitFlags, ERHITranslateJobSplitFlag, Threshold)
1222   Вызывает ADD_FLAG_TO_LIST(FirstCmdList.TranslateSplitFlags, ERHITranslateJobSplitFlag, ParentChild)
1223   Вызывает ADD_FLAG_TO_LIST(FirstCmdList.TranslateSplitFlags, ERHITranslateJobSplitFlag, JumpThreads)
1224   Если (FlagList.IsEmpty())
1224     Записывает в FlagList значение TEXT("None")
1225   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Split Reason:"), FlagList)
1227   Если (FirstCmdList.TranslatePrevJobAppID > 0)
1229     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Split From:"), FString::Printf(TEXT("0x%llx"), FirstCmdList.TranslatePrevJobAppID))
1233 Вызывает CacheSplitToTask(Provider, TaskID)
1234 Если (Task.SplitToTranslateTaskID < RELATED_TRANSLATE_JOB_NOT_FOUND)
1236   Объявляет — const FRHITranslateTask& SplitToTask = Provider.GetRHITranslateTask(Task.SplitToTranslateTaskID);
1237   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Split To:"), GetTranslateTaskName(SplitToTask))
1240 Если (Task.NextPhaseTaskID != INVALID_EVENT_ID)
1242   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Submitted By:"), LexToString(Task.NextPhaseTaskID))
1244 Иначе
1246   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("NOT SUBMITTED"), TEXTVIEW(""))
1249 Вызывает FAppIDListBuilder<FCommandListInstance>::AddAllEvents(Builder, TEXT("Command Lists:"), Task.ProcessedItems)
1251 Если (Builder.GetDetailLevel() == EEventDetailLevel::Full)
1253   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("RDG Passes:"), TEXTVIEW(""))
1254   Перебор — for (const FEventInterval& CmdListEvent : Task.ProcessedItems)
1256     Объявляет — const FCommandListInstance& CmdList = Provider.GetCommandList(CmdListEvent.ItemID);
1257     Перебор — for (const FEventInterval& RecordingEvent : CmdList.RecordingEvents)
1259       Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(RecordingEvent.ItemID);
1260       Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), Pass.Name)
```

<a id="sym-589733"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::ListSyncPoints

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1265 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::ListSyncPoints(IEventDetailsBuilder & Builder,const TCHAR * Title,TConstArrayView<uint32> SyncPointIDs) const
```

AST · строки 1265–1279

```
1267 Если (SyncPointIDs.IsEmpty())
1269   Завершает вызов без значения
1272 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1273 Вызывает Builder.AddNameValueTextLine(Title, TEXTVIEW(""))
1274 Перебор — for (uint32 SyncPointID : SyncPointIDs)
1276   Объявляет — const FSyncPoint& SyncPoint = Provider.GetSyncPoint(SyncPointID);
1277   Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), FString::Printf(TEXT("0x%llx (%s): %llu"), SyncPoint.AppID, GetSyncPointTypeName(SyncPoint.Type), SyncPoint.ResolvedValue))
```

<a id="sym-589734"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulatePayloadDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1281 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulatePayloadDetails(IEventDetailsBuilder & Builder,uint32 TranslateJobID,uint32 PipeIdx,uint32 PayloadIdx) const
```

AST · строки 1281–1305

```
1283 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1285 Объявляет — const FRHITranslateTask& TranslateJob = Provider.GetRHITranslateTask(TranslateJobID);
1286 Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
1287 Объявляет — const FRHITranslateContext& Context = TranslateJob.Contexts[PipeIdx];
1288 Вызывает check(Context.RHIContextID != 0)
1289 Объявляет — const FPlatformPayload& Payload = Provider.GetPlatformPayload(Context.PayloadIDs[PayloadIdx]);
1291 Вызывает Builder.AddTitle(FString::Printf(TEXT("Payload 0x%llx"), Payload.AppID))
1293 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pipe:"), GetPipeName(PipeIdx))
1294 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Context ID:"), FString::Printf(TEXT("0x%llx"), Context.RHIContextID))
1297 Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, Payload.CmdLists.Num());
1298 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Platform Command Lists:"), LexToString(Payload.CmdLists.Num()))
1299 Перебор — for (uint64 CmdListID : Payload.CmdLists)
1299   Вызывает ListBuilder.AddItem(CmdListID)
1300 Вызывает ListBuilder.Finish()
1303 Вызывает ListSyncPoints(Builder, TEXT("Wait Sync Points:"), Payload.WaitSyncPoints)
1304 Вызывает ListSyncPoints(Builder, TEXT("Signal Sync Points:"), Payload.SignalSyncPoints)
```

<a id="sym-589735"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateContextDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1307 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateContextDetails(IEventDetailsBuilder & Builder,uint32 TranslateJobID,uint32 PipeIdx) const
```

AST · строки 1307–1346

```
1309 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1311 Объявляет — const FRHITranslateTask& TranslateJob = Provider.GetRHITranslateTask(TranslateJobID);
1312 Вызывает check(TranslateJob.Type == ERHITranslateTaskType::Translate)
1313 Объявляет — const FRHITranslateContext& Context = TranslateJob.Contexts[PipeIdx];
1314 Вызывает check(Context.RHIContextID != 0)
1316 Вызывает Builder.AddTitle(FString::Printf(TEXT("Translate Context 0x%llx"), Context.RHIContextID))
1317 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pipe:"), GetPipeName(PipeIdx))
1319 Объявляет — uint32 NumCmdLists = 0;
1322 Объявляет — FAppIDListBuilder<FPlatformPayload> ListBuilder(Builder, Context.PayloadIDs.Num());
1323 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payloads:"), LexToString(Context.PayloadIDs.Num()))
1324 Перебор — for (uint32 ID : Context.PayloadIDs)
1326   Объявляет — const FPlatformPayload& Payload = Provider.GetPlatformPayload(ID);
1327   Вызывает ListBuilder.AddItem(Payload.AppID)
1328   Обновляет NumCmdLists операцией += с Payload.CmdLists.Num()
1330 Вызывает ListBuilder.Finish()
1334 Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, NumCmdLists);
1335 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Platform Command Lists:"), LexToString(NumCmdLists))
1336 Перебор — for (uint32 ID : Context.PayloadIDs)
1338   Объявляет — const FPlatformPayload& Payload = Provider.GetPlatformPayload(ID);
1339   Перебор — for (uint64 CmdListID: Payload.CmdLists)
1341     Вызывает ListBuilder.AddItem(CmdListID)
1344 Вызывает ListBuilder.Finish()
```

<a id="sym-589736"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1348 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 1348–1394

```
1350 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1352 Объявляет — const uint32 EventDepth = Event.GetDepth();
1354 Выбор ветви — switch (EventDepth)
1356   Ветка 0
1358     Объявляет — const uint32 TaskID = static_cast<uint32>(Event.GetType());
1359     Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(TaskID);
1360     Вызывает check(Task.Type == ERHITranslateTaskType::Translate)
1361     Вызывает PopulateTranslateJobDetails(Builder, TaskID, Task)
1362     Завершает вызов без значения
1365   Ветка 1
1367     Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
1368     Объявляет — const uint32 ParentTaskID = static_cast<uint32>(Event.GetType() >> 32);
1369     Объявляет — const FRHITranslateTask& ParentTask = Provider.GetRHITranslateTask(ParentTaskID);
1370     Вызывает check(ParentTask.Type == ERHITranslateTaskType::Translate)
1371     Объявляет — const FCommandListInstance& CmdList = Provider.GetCommandList(ItemID);
1372     Вызывает Builder.AddTitle(FString::Printf(TEXT("Command List %s"), *GetCommandListName(CmdList)))
1373     Завершает вызов без значения
1377 Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
1378 Объявляет — const uint32 ParentTaskID = static_cast<uint32>(Event.GetType() >> 32);
1380 Объявляет — const uint32 FirstContextDepth = 2;
1381 Объявляет — const uint32 ContextDepth = EventDepth - FirstContextDepth;
1382 Объявляет — const uint32 PipeIdx = ContextDepth / 2;
1383 Объявляет — const bool bIsPayload = (ContextDepth % 2) == 1;
1384 Вызывает check(PipeIdx < 2)
1386 Если (bIsPayload)
1388   Вызывает PopulatePayloadDetails(Builder, ParentTaskID, PipeIdx, ItemID)
1390 Иначе
1392   Вызывает PopulateTranslateContextDetails(Builder, ParentTaskID, PipeIdx)
```

<a id="sym-589737"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1396 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1396–1513

```
1398 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1399 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1400 Вызывает check(TimingView && Provider)
1402 Объявляет — const uint32 TaskID = static_cast<uint32>(InSelectedEvent.GetType());
1403 Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(TaskID);
1404 Вызывает check(Task.Type == ERHITranslateTaskType::Translate)
1407 Объявляет — TSharedPtr<const FBaseTimingTrack> CpuThreadTrack = SharedData.GetCpuThreadTrack(Task.ThreadID);
1408 Если (CpuThreadTrack)
1410   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Task.StartTime, 0, CpuThreadTrack, Task.StartTime, 0, GRelationColorExecThread );
1413   Вызывает TimingView->AddRelation(Relation)
1417 Цикл — for (int32 CmdListEventIdx = 0; CmdListEventIdx < Task.ProcessedItems.Num(); ++CmdListEventIdx)
1419   Объявляет — const FEventInterval& CmdListEvent = Task.ProcessedItems[CmdListEventIdx];
1420   Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(CmdListEvent.ItemID);
1422   Если (CmdList.TimelineIndex < 0 || CmdList.FinishRecordingTime == 0.0)
1424     Переходит к следующей итерации — continue;
1427   Объявляет — TSharedPtr<const FCommandListTrack> CmdListTrack = SharedData.GetCommandListTrack(CmdList.TimelineIndex);
1428   Если (!CmdListTrack.IsValid())
1430     Переходит к следующей итерации — continue;
1433   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( CmdListTrack, CmdList.FinishRecordingTime, 0, SharedThis(this), CmdListEvent.Start, 1, GRelationColorTranslate );
1437   Вызывает TimingView->AddRelation(Relation)
1441 Если (Task.NextPhaseTaskID != INVALID_EVENT_ID)
1443   Объявляет — const FRHITranslateTask& SubmitTask = Provider->GetRHITranslateTask(Task.NextPhaseTaskID);
1444   Вызывает check(SubmitTask.Type == ERHITranslateTaskType::Submit)
1446   Объявляет — TSharedPtr<const FBaseTimingTrack> RHISubmissionTrack = GetFirstChildTrack(SharedData.GetRHIThreadTrack(SubmitTask.ThreadID));
1447   Если (RHISubmissionTrack.IsValid())
1449     Перебор — for (const FEventInterval& TranslateEvent : SubmitTask.ProcessedItems)
1451       Если (TranslateEvent.ItemID == TaskID)
1453         Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Task.EndTime, 0, RHISubmissionTrack, TranslateEvent.Start, 1, GRelationColorSubmitTranslateJob );
1457         Вызывает TimingView->AddRelation(Relation)
1458         Выходит из ближайшего цикла или switch — break;
1465 Если (Task.SubmitTaskID != INVALID_EVENT_ID)
1467   Объявляет — const FRHITranslateTask& SubmitTask = Provider->GetRHITranslateTask(Task.SubmitTaskID);
1468   Вызывает check(SubmitTask.Type == ERHITranslateTaskType::Submit)
1469   Объявляет — TSharedPtr<const FBaseTimingTrack> RHISubmissionTrack = GetFirstChildTrack(SharedData.GetRHIThreadTrack(SubmitTask.ThreadID));
1470   Если (RHISubmissionTrack.IsValid())
1472     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Task.EndTime, 0, RHISubmissionTrack, SubmitTask.StartTime, 0, GRelationColorTriggerSubmission );
1476     Вызывает TimingView->AddRelation(Relation)
1480 Вызывает CacheSplitFromTask(*Provider, TaskID)
1481 Если (Task.SplitFromTranslateTaskID < RELATED_TRANSLATE_JOB_NOT_FOUND)
1484   Объявляет — const FRHITranslateTask& PrevTask = Provider->GetRHITranslateTask(Task.SplitFromTranslateTaskID);
1485   Вызывает check(PrevTask.Type == ERHITranslateTaskType::Translate)
1486   Объявляет — TSharedPtr<const FRHIThreadTrack> PrevTaskTrack = SharedData.GetRHIThreadTrack(PrevTask.ThreadID);
1487   Если (PrevTaskTrack.IsValid())
1489     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( PrevTaskTrack, PrevTask.EndTime, 0, SharedThis(this), Task.StartTime, 0, GRelationColorSplitFromTranslateJob );
1493     Вызывает TimingView->AddRelation(Relation)
1497 Вызывает CacheSplitToTask(*Provider, TaskID)
1498 Если (Task.SplitToTranslateTaskID < RELATED_TRANSLATE_JOB_NOT_FOUND)
1501   Объявляет — const FRHITranslateTask& NextTask = Provider->GetRHITranslateTask(Task.SplitToTranslateTaskID);
1502   Вызывает check(NextTask.Type == ERHITranslateTaskType::Translate)
1503   Объявляет — TSharedPtr<const FRHIThreadTrack> NextTaskTrack = SharedData.GetRHIThreadTrack(NextTask.ThreadID);
1504   Если (NextTaskTrack.IsValid())
1506     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Task.EndTime, 0, NextTaskTrack, NextTask.StartTime, 0, GRelationColorSplitToTranslateJob );
1510     Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589738"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateCommandListEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1514 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateCommandListEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1514–1539

```
1516 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1517 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1518 Вызывает check(TimingView && Provider)
1521 Объявляет — const uint32 CmdListID = static_cast<uint32>(InSelectedEvent.GetType());
1522 Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(CmdListID);
1523 Если (CmdList.TimelineIndex < 0 || CmdList.FinishRecordingTime == 0.0)
1525   Завершает вызов без значения
1528 Объявляет — TSharedPtr<const FCommandListTrack> CmdListTrack = SharedData.GetCommandListTrack(CmdList.TimelineIndex);
1529 Если (!CmdListTrack.IsValid())
1531   Завершает вызов без значения
1534 Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( CmdListTrack, CmdList.FinishRecordingTime, 0, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorTranslate );
1538 Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589739"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnPayloadEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1540 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnPayloadEventSelected(const FTimingEvent & InSelectedEvent,uint32 TranslateJobID,uint8 PipeIdx,uint32 PayloadIdx) const
```

AST · строки 1540–1597

```
1542 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1543 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1544 Вызывает check(TimingView && Provider)
1546 Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(TranslateJobID);
1547 Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
1549 Объявляет — const uint32 PayloadID = TranslateTask.Contexts[PipeIdx].PayloadIDs[PayloadIdx];
1550 Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(PayloadID);
1552 Объявляет — TSharedPtr<const FSubmissionQueueTrack> SubmissionTrack = SharedData.GetSubmissionTrack();
1553 Если (SubmissionTrack.IsValid())
1556   Если (Payload.ExecutionEvent.ParentItemID != INVALID_EVENT_ID)
1558     Объявляет — const FSubmissionBatch& SubmissionBatch = Provider->GetSubmissionBatch(Payload.ExecutionEvent.ParentItemID);
1559     Объявляет — const FSubmissionEvent& ExecuteEvent = SubmissionBatch.Events[Payload.ExecutionEvent.ItemID];
1560     Вызывает check(ExecuteEvent.Data.GetIndex() == ESubmissionEvent_Execute)
1562     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), InSelectedEvent.GetEndTime(), InSelectedEvent.GetDepth(), SubmissionTrack, ExecuteEvent.Timestamp, 1, GRelationColorExecute );
1566     Вызывает TimingView->AddRelation(Relation)
1570   Перебор — for (const FRenderTraceEvent& ResolveEventLocator : Payload.ResolveSyncPointEvents)
1572     Объявляет — const FSubmissionBatch& SubmissionBatch = Provider->GetSubmissionBatch(ResolveEventLocator.ParentItemID);
1573     Объявляет — const FSubmissionEvent& ResolveEvent = SubmissionBatch.Events[ResolveEventLocator.ItemID];
1574     Вызывает check(ResolveEvent.Data.GetIndex() == ESubmissionEvent_ResolveSyncPoint)
1576     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), InSelectedEvent.GetEndTime(), InSelectedEvent.GetDepth(), SubmissionTrack, ResolveEvent.Timestamp, 1, GRelationColorResolveSyncPoint );
1580     Вызывает TimingView->AddRelation(Relation)
1585 Объявляет — TSharedPtr<const FInterruptTrack> InterruptTrack = SharedData.GetInterruptTrack();
1586 Если (InterruptTrack.IsValid() && Payload.InterruptEvent.ParentItemID != INVALID_EVENT_ID)
1588   Объявляет — const FInterruptWakeUp& WakeUp = Provider->GetInterruptWakeUp(Payload.InterruptEvent.ParentItemID);
1589   Объявляет — const FInterruptFenceSignaledEvent& SignalEvent = WakeUp.SignalEvents[Payload.InterruptEvent.ItemID];
1591   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), InSelectedEvent.GetEndTime(), InSelectedEvent.GetDepth(), InterruptTrack, SignalEvent.Timestamp, 1, GRelationColorInterrupt );
1595   Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589740"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1599 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1599–1645

```
1601 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1602 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1603 Если (!Provider || !TimingView)
1605   Завершает вызов без значения
1608 Объявляет — const uint32 Depth = InSelectedEvent.GetDepth();
1609 Объявляет — const uint32 ParentItemID = static_cast<uint32>(InSelectedEvent.GetType() >> 32);
1610 Объявляет — const uint32 ItemID = static_cast<uint32>(InSelectedEvent.GetType());
1612 Выбор ветви — switch (Depth)
1614   Ветка 0
1616     Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(ItemID);
1617     Вызывает check(Task.Type == ERHITranslateTaskType::Translate)
1618     Вызывает OnTranslateEventSelected(InSelectedEvent)
1619     Завершает вызов без значения
1622   Ветка 1
1624     Вызывает check(ParentItemID != INVALID_EVENT_ID)
1625     Объявляет — const FRHITranslateTask& ParentTask = Provider->GetRHITranslateTask(ParentItemID);
1626     Вызывает check(ParentTask.Type == ERHITranslateTaskType::Translate)
1627     Вызывает OnTranslateCommandListEventSelected(InSelectedEvent)
1628     Завершает вызов без значения
1632 Объявляет — const uint32 FirstContextDepth = 2;
1633 Объявляет — const uint32 ContextDepth = Depth - FirstContextDepth;
1634 Объявляет — const uint32 PipeIdx = ContextDepth / 2;
1635 Если (PipeIdx > 1)
1637   Завершает вызов без значения
1640 Объявляет — const bool bIsPayload = (ContextDepth % 2) == 1;
1641 Если (bIsPayload)
1643   Вызывает OnPayloadEventSelected(InSelectedEvent, ParentItemID, PipeIdx, ItemID)
```

<a id="sym-589741"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1647 · function

```
FString UE::RenderTraceInsights::FRHIThreadTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 1647–1670

```
1649 Выбор ветви — switch (InDepth)
1651   Ветка 0
1653     Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(InEvent.ItemID);
1654     Вызывает check(Task.Type == ERHITranslateTaskType::Translate)
1655     Возвращает FString::Printf(TEXT("Translate %s"), *GetTranslateTaskName(Task))
1658   Ветка 1
1660     Вызывает check(InEvent.ParentItemID != INVALID_EVENT_ID)
1661     Объявляет — const FRHITranslateTask& ParentTask = Provider->GetRHITranslateTask(InEvent.ParentItemID);
1662     Вызывает check(ParentTask.Type == ERHITranslateTaskType::Translate)
1663     Объявляет — const FCommandListInstance& CmdList = Provider->GetCommandList(InEvent.ItemID);
1664     Возвращает FString::Printf(TEXT("CMD %s"), *GetCommandListName(CmdList))
1668 Вызывает checkNoEntry()
1669 Возвращает TEXT("invalid")
```

<a id="sym-589742"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CustomizeEventDrawState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1672 · function

```
void UE::RenderTraceInsights::FRHIThreadTrack::CustomizeEventDrawState(ITimingEventsTrackDrawStateBuilder & Builder,double StartTime,double EndTime,uint32 Depth,const FRenderTraceEvent & Event) const
```

AST · строки 1672–1711

```
1675 Если (Depth > 0)
1677   Завершает вызов без значения
1680 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1681 Если (!Provider)
1683   Завершает вызов без значения
1686 Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(Event.ItemID);
1687 Если (Task.Type != ERHITranslateTaskType::Translate || Task.ProcessedItems.IsEmpty())
1689   Завершает вызов без значения
1692 Цикл — for (int PipeIdx = 0; PipeIdx < 2; ++PipeIdx)
1694   Объявляет — const int ContextDepth = 2 + 2 * PipeIdx;
1695   Объявляет — const FRHITranslateContext& Context = Task.Contexts[PipeIdx];
1696   Объявляет — const FString ContextName = FString::Printf(TEXT("CTX 0x%llx"), Context.RHIContextID);
1698   Перебор — for (const FTimeInterval& Interval : Context.ActiveIntervals)
1700     Объявляет — const double CtxEndTime = Interval.End != 0 ? FMath::Min(Interval.End, EndTime) : EndTime;
1701     Вызывает Builder.AddEvent(Interval.Start, CtxEndTime, ContextDepth, *ContextName)
1704   Перебор — for (uint32 PayloadID : Context.PayloadIDs)
1706     Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(PayloadID);
1707     Объявляет — FString PayloadName = FString::Printf(TEXT("Payload 0x%llx"), Payload.AppID);
1708     Вызывает Builder.AddEvent(Payload.StartTime, Payload.EndTime, ContextDepth + 1, *PayloadName)
```

<a id="sym-589743"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::GetEventAtTime

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1713 · function

```
TSharedPtr<FTimingEvent> UE::RenderTraceInsights::FRHIThreadTrack::GetEventAtTime(double EventTime,int32 EventDepth,double TimelineEventStart,double TimelineEventEnd,int32 TimelineEventDepth,const FRenderTraceEvent & TimelineEvent) const
```

AST · строки 1713–1796

```
1715 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1716 Если (!Provider)
1718   Возвращает nullptr
1722 Объявляет — const int32 FirstContextDepth = 2;
1723 Если (EventDepth < FirstContextDepth)
1725   Возвращает nullptr
1729 Если (TimelineEventDepth > 0)
1731   Возвращает nullptr
1735 Объявляет — const int32 ContextDepth = EventDepth - FirstContextDepth;
1736 Объявляет — const int32 PipeIdx = ContextDepth / 2;
1737 Если (PipeIdx >= 2)
1739   Возвращает nullptr
1742 Объявляет — const bool bIsPayload = (ContextDepth % 2) == 1;
1744 Объявляет — const FRHITranslateTask& TranslateJob = Provider->GetRHITranslateTask(TimelineEvent.ItemID);
1745 Если (TranslateJob.Type != ERHITranslateTaskType::Translate)
1747   Возвращает nullptr
1750 Объявляет — const FRHITranslateContext& Context = TranslateJob.Contexts[PipeIdx];
1751 Если (Context.ActiveIntervals.IsEmpty())
1753   Возвращает nullptr
1758 Объявляет — uint32 ItemID = INVALID_EVENT_ID;
1760 Объявляет — double EventStart = TimelineEventStart, EventEnd = TimelineEventEnd;
1762 Если (bIsPayload)
1766   Цикл — for (int PayloadIdx = 0; PayloadIdx < Context.PayloadIDs.Num(); ++PayloadIdx)
1768     Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(Context.PayloadIDs[PayloadIdx]);
1769     Если (EventTime >= Payload.StartTime && EventTime <= Payload.EndTime)
1771       Записывает в ItemID значение PayloadIdx
1772       Записывает в EventStart значение Payload.StartTime
1773       Записывает в EventEnd значение Payload.EndTime
1774       Выходит из ближайшего цикла или switch — break;
1778   Если (ItemID == INVALID_EVENT_ID)
1780     Возвращает nullptr
1783 Иначе
1787   Записывает в EventStart значение Context.ActiveIntervals[0].Start
1788   Записывает в EventEnd значение Context.ActiveIntervals.Last().End
1791 Записывает в EventEnd значение (EventEnd != 0.0) ? FMath::Min(EventEnd, TranslateJob.EndTime) : TranslateJob.EndTime
1794 Объявляет — const uint64 Packed = ((uint64)TimelineEvent.ItemID << 32) | ItemID;
1795 Возвращает MakeShared<FTimingEvent>(SharedThis(this), EventStart, EventEnd, EventDepth, Packed)
```

<a id="sym-589744"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::FRHISubmissionTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1798 · function

```
UE::RenderTraceInsights::FRHISubmissionTrack::FRHISubmissionTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 1798–1801

```
1799 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
1800 Пустое тело функции.
```

<a id="sym-589745"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1803 · function

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1803–1858

```
1805 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1806 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1807 Вызывает check(TimingView && Provider)
1809 Объявляет — const uint32 SubmitTaskID = static_cast<uint32>(InSelectedEvent.GetType());
1810 Объявляет — const FRHITranslateTask& SubmitTask = Provider->GetRHITranslateTask(SubmitTaskID);
1811 Вызывает check(SubmitTask.Type == ERHITranslateTaskType::Submit)
1814 Если (SubmitTask.SubmitTaskID != INVALID_EVENT_ID)
1816   Объявляет — TSharedPtr<const FBaseTimingTrack> InstigatorTrack;
1817   Объявляет — double InstigatorTime;
1818   Если (SubmitTask.bEagerSubmission)
1821     Объявляет — const FRHITranslateTask& InstigatorTask = Provider->GetRHITranslateTask(SubmitTask.SubmitTaskID);
1822     Вызывает check(InstigatorTask.Type == ERHITranslateTaskType::Translate)
1823     Записывает в InstigatorTrack значение SharedData.GetRHIThreadTrack(InstigatorTask.ThreadID)
1824     Записывает в InstigatorTime значение InstigatorTask.EndTime
1826   Иначе
1829     Объявляет — const FRDGPassInstance& SubmitPass = Provider->GetRDGPass(SubmitTask.SubmitTaskID);
1830     Записывает в InstigatorTrack значение GetFirstChildTrack(SharedData.GetRDGThreadTrack(SubmitPass.ExecThreadID))
1831     Записывает в InstigatorTime значение SubmitPass.EndTime
1834   Если (InstigatorTrack.IsValid())
1836     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( InstigatorTrack, InstigatorTime, 0, SharedThis(this), SubmitTask.StartTime, 0, GRelationColorTriggerSubmission );
1839     Вызывает TimingView->AddRelation(Relation)
1844 Перебор — for (const FEventInterval& TranslateEvent : SubmitTask.ProcessedItems)
1846   Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(TranslateEvent.ItemID);
1847   Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
1848   Объявляет — TSharedPtr<const FRHIThreadTrack> TranslateTrack = SharedData.GetRHIThreadTrack(TranslateTask.ThreadID);
1849   Если (TranslateTrack.IsValid())
1851     Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( TranslateTrack, TranslateTask.EndTime, 0, SharedThis(this), TranslateEvent.Start, 1, GRelationColorSubmitTranslateJob );
1855     Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589746"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitTranslateJobEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1860 · function

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitTranslateJobEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1860–1882

```
1862 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1863 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1864 Вызывает check(TimingView && Provider)
1867 Объявляет — const uint32 TranslateTaskID = static_cast<uint32>(InSelectedEvent.GetType());
1868 Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(TranslateTaskID);
1869 Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
1871 Объявляет — TSharedPtr<const FRHIThreadTrack> TranslateTrack = SharedData.GetRHIThreadTrack(TranslateTask.ThreadID);
1872 Если (!TranslateTrack.IsValid())
1874   Завершает вызов без значения
1877 Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( TranslateTrack, TranslateTask.EndTime, 0, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorSubmitTranslateJob );
1881 Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589747"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1884 · function

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 1884–1918

```
1886 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
1887 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
1888 Если (!Provider || !TimingView)
1890   Завершает вызов без значения
1893 Объявляет — const uint32 Depth = InSelectedEvent.GetDepth();
1895 Выбор ветви — switch (Depth)
1897   Ветка 0
1899     Объявляет — const uint32 TaskID = static_cast<uint32>(InSelectedEvent.GetType());
1900     Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(TaskID);
1901     Вызывает check(Task.Type == ERHITranslateTaskType::Submit)
1902     Вызывает OnSubmitEventSelected(InSelectedEvent)
1903     Завершает вызов без значения
1906   Ветка 1
1908     Объявляет — const uint32 ParentItemID = static_cast<uint32>(InSelectedEvent.GetType() >> 32);
1909     Вызывает check(ParentItemID != INVALID_EVENT_ID)
1910     Объявляет — const FRHITranslateTask& ParentTask = Provider->GetRHITranslateTask(ParentItemID);
1911     Вызывает check(ParentTask.Type == ERHITranslateTaskType::Submit)
1912     Вызывает OnSubmitTranslateJobEventSelected(InSelectedEvent)
1913     Завершает вызов без значения
1917 Вызывает checkNoEntry()
```

<a id="sym-589748"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1920 · function

```
FString UE::RenderTraceInsights::FRHISubmissionTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 1920–1941

```
1922 Выбор ветви — switch (InDepth)
1924   Ветка 0
1926     Объявляет — const FRHITranslateTask& Task = Provider->GetRHITranslateTask(InEvent.ItemID);
1927     Вызывает check(Task.Type == ERHITranslateTaskType::Submit)
1928     Возвращает FString::Printf(TEXT("Submit %s"), *GetTranslateTaskName(Task))
1931   Ветка 1
1933     Вызывает check(InEvent.ParentItemID != INVALID_EVENT_ID)
1934     Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(InEvent.ItemID);
1935     Возвращает GetTranslateTaskName(TranslateTask)
1939 Вызывает checkNoEntry()
1940 Возвращает TEXT("invalid")
```

<a id="sym-589749"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::PopulateSubmitTaskDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 1943 · function

```
void UE::RenderTraceInsights::FRHISubmissionTrack::PopulateSubmitTaskDetails(IEventDetailsBuilder & Builder,uint32 TaskID,const FRHITranslateTask & Task) const
```

AST · строки 1943–2008

```
1945 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
1947 Вызывает Builder.AddTitle(TEXTVIEW("Submit Task"))
1948 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("ID:"), LexToString(Task.AppID))
1950 Если (Task.SubmitTaskID != INVALID_EVENT_ID)
1952   Если (Task.bEagerSubmission)
1954     Объявляет — const FRHITranslateTask& InstigatorTask = Provider.GetRHITranslateTask(Task.SubmitTaskID);
1955     Вызывает check(InstigatorTask.Type == ERHITranslateTaskType::Translate)
1956     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Triggered By:"), FString::Printf(TEXT("Translate job 0x%llx"), InstigatorTask.AppID))
1958   Иначе
1960     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Triggered By:"), FString::Printf(TEXT("RT submit event %u"), Task.SubmitTaskID))
1963 Иначе
1965   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("NO INSTIGATOR INFO"), TEXTVIEW(""))
1968 Вызывает FAppIDListBuilder<FRHITranslateTask>::AddAllEvents(Builder, TEXT("Translate Jobs:"), Task.ProcessedItems)
1970 Объявляет — uint32 NumCmdLists = 0, NumPasses = 0;
1971 Перебор — for (const FEventInterval& TranslateTaskEvent : Task.ProcessedItems)
1973   Объявляет — const FRHITranslateTask& TranslateTask = Provider.GetRHITranslateTask(TranslateTaskEvent.ItemID);
1974   Обновляет NumCmdLists операцией += с TranslateTask.ProcessedItems.Num()
1975   Перебор — for (const FEventInterval& CmdListEvent : TranslateTask.ProcessedItems)
1977     Объявляет — const FCommandListInstance& CmdList = Provider.GetCommandList(CmdListEvent.ItemID);
1978     Обновляет NumPasses операцией += с CmdList.RecordingEvents.Num()
1982 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Command Lists:"), LexToString(NumCmdLists))
1983 Объявляет — FAppIDListBuilder<FCommandListInstance> CmdListNames(Builder, NumCmdLists);
1984 Перебор — for (const FEventInterval& TranslateTaskEvent : Task.ProcessedItems)
1986   Объявляет — const FRHITranslateTask& TranslateTask = Provider.GetRHITranslateTask(TranslateTaskEvent.ItemID);
1987   Вызывает CmdListNames.AddEvents(TranslateTask.ProcessedItems, false)
1989 Вызывает CmdListNames.Finish()
1991 Если (Builder.GetDetailLevel() == EEventDetailLevel::Full)
1993   Вызывает Builder.AddNameValueTextLine(TEXTVIEW("RDG Passes:"), LexToString(NumPasses))
1994   Перебор — for (const FEventInterval& TranslateTaskEvent : Task.ProcessedItems)
1996     Объявляет — const FRHITranslateTask& TranslateTask = Provider.GetRHITranslateTask(TranslateTaskEvent.ItemID);
1997     Перебор — for (const FEventInterval& CmdListEvent : TranslateTask.ProcessedItems)
1999       Объявляет — const FCommandListInstance& CmdList = Provider.GetCommandList(CmdListEvent.ItemID);
2000       Перебор — for (const FEventInterval& RecordingEvent : CmdList.RecordingEvents)
2002         Объявляет — const FRDGPassInstance& Pass = Provider.GetRDGPass(RecordingEvent.ItemID);
2003         Вызывает Builder.AddNameValueTextLine(TEXTVIEW(""), Pass.Name)
```

<a id="sym-589750"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2010 · function

```
void UE::RenderTraceInsights::FRHISubmissionTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 2010–2040

```
2012 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
2014 Объявляет — const uint32 EventDepth = Event.GetDepth();
2016 Выбор ветви — switch (EventDepth)
2018   Ветка 0
2020     Объявляет — const uint32 TaskID = static_cast<uint32>(Event.GetType());
2021     Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(TaskID);
2022     Вызывает check(Task.Type == ERHITranslateTaskType::Submit)
2023     Вызывает PopulateSubmitTaskDetails(Builder, TaskID, Task)
2024     Завершает вызов без значения
2027   Ветка 1
2029     Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
2030     Объявляет — const uint32 ParentTaskID = static_cast<uint32>(Event.GetType() >> 32);
2031     Объявляет — const FRHITranslateTask& ParentTask = Provider.GetRHITranslateTask(ParentTaskID);
2032     Вызывает check(ParentTask.Type == ERHITranslateTaskType::Submit)
2033     Объявляет — const FRHITranslateTask& Task = Provider.GetRHITranslateTask(ItemID);
2034     Вызывает Builder.AddTitle(FString::Printf(TEXT("Translate job %s"), *GetTranslateTaskName(Task)))
2035     Завершает вызов без значения
2039 Вызывает checkNoEntry()
```

<a id="sym-589751"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::FSubmissionQueueTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2042 · function

```
UE::RenderTraceInsights::FSubmissionQueueTrack::FSubmissionQueueTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 2042–2045

```
2043 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
2044 Пустое тело функции.
```

<a id="sym-589752"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnSubmissionBatchSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2047 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnSubmissionBatchSelected(const FTimingEvent & InSelectedEvent,uint32 BatchID) const
```

AST · строки 2047–2064

```
2049 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
2050 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
2051 Вызывает check(TimingView && Provider)
2053 Объявляет — const FSubmissionBatch& Batch = Provider->GetSubmissionBatch(BatchID);
2056 Объявляет — TSharedPtr<const FBaseTimingTrack> CpuThreadTrack = SharedData.GetCpuThreadTrack(Batch.ThreadID);
2057 Если (CpuThreadTrack)
2059   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), Batch.StartTime, 0, CpuThreadTrack, Batch.StartTime, 0, GRelationColorExecThread );
2062   Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589753"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnResolveSyncPointEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2066 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnResolveSyncPointEventSelected(const FTimingEvent & InSelectedEvent,const FSubmissionEvent::FResolveSyncPoint & ResolveEvent) const
```

AST · строки 2066–2097

```
2068 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
2069 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
2070 Вызывает check(TimingView && Provider)
2072 Объявляет — const FSyncPoint& SyncPoint = Provider->GetSyncPoint(ResolveEvent.SyncPointID);
2073 Если (SyncPoint.ResolvedByPayload == INVALID_EVENT_ID)
2075   Завершает вызов без значения
2079 Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(SyncPoint.ResolvedByPayload);
2080 Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(Payload.TranslateEvent.ParentItemID);
2081 Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
2083 Объявляет — TSharedPtr<const FRHIThreadTrack> TranslateTrack = SharedData.GetRHIThreadTrack(TranslateTask.ThreadID);
2084 Если (!TranslateTrack.IsValid())
2086   Завершает вызов без значения
2089 Объявляет — const uint32 FirstContextDepth = 2;
2090 Объявляет — const uint32 SourceDepth = FirstContextDepth + 2 * Payload.PipeIdx + 1;
2092 Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( TranslateTrack, Payload.EndTime, SourceDepth, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorResolveSyncPoint );
2096 Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589754"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnExecuteEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2099 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnExecuteEventSelected(const FTimingEvent & InSelectedEvent,const FSubmissionEvent::FExecute & ExecEvent) const
```

AST · строки 2099–2132

```
2101 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
2102 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
2103 Вызывает check(TimingView && Provider)
2105 Перебор — for (uint32 PayloadID : ExecEvent.PayloadIDs)
2107   Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(PayloadID);
2108   Если (Payload.TranslateEvent.ParentItemID == INVALID_EVENT_ID)
2110     Переходит к следующей итерации — continue;
2113   Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(Payload.TranslateEvent.ParentItemID);
2114   Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
2117   Объявляет — TSharedPtr<const FRHIThreadTrack> TranslateTrack = SharedData.GetRHIThreadTrack(TranslateTask.ThreadID);
2118   Если (!TranslateTrack.IsValid())
2120     Переходит к следующей итерации — continue;
2123   Объявляет — const uint32 FirstContextDepth = 2;
2124   Объявляет — const uint32 SourceDepth = FirstContextDepth + 2 * Payload.PipeIdx + 1;
2126   Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( TranslateTrack, Payload.EndTime, SourceDepth, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorExecute );
2130   Вызывает TimingView->AddRelation(Relation)
```

<a id="sym-589755"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2134 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 2134–2163

```
2136 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
2137 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
2138 Если (!Provider || !TimingView)
2140   Завершает вызов без значения
2143 Объявляет — const uint32 Depth = InSelectedEvent.GetDepth();
2144 Объявляет — const uint32 ParentItemID = static_cast<uint32>(InSelectedEvent.GetType() >> 32);
2145 Объявляет — const uint32 ItemID = static_cast<uint32>(InSelectedEvent.GetType());
2147 Если (Depth == 0)
2149   Вызывает OnSubmissionBatchSelected(InSelectedEvent, ItemID)
2150   Завершает вызов без значения
2153 Вызывает check(Depth == 1)
2155 Объявляет — const FSubmissionBatch& Batch = Provider->GetSubmissionBatch(ParentItemID);
2156 Объявляет — const FSubmissionEvent& Event = Batch.Events[ItemID];
2158 Выбор ветви — switch (Event.Data.GetIndex())
2160   Ветка ESubmissionEvent_ResolveSyncPoint
2160     Вызывает OnResolveSyncPointEventSelected(InSelectedEvent, Event.Data.Get<FSubmissionEvent::FResolveSyncPoint>())
2160     Завершает вызов без значения
2161   Ветка ESubmissionEvent_Execute
2161     Вызывает OnExecuteEventSelected(InSelectedEvent, Event.Data.Get<FSubmissionEvent::FExecute>())
2161     Завершает вызов без значения
```

<a id="sym-589756"></a>

## UE::RenderTraceInsights::GetSubmissionEventTypeName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2165 · function

```
FString UE::RenderTraceInsights::GetSubmissionEventTypeName(const FSubmissionEvent & SubmissionEvent)
```

AST · строки 2165–2181

```
2167 Объявляет — const TCHAR* TypeName;
2168 Выбор ветви — switch (SubmissionEvent.Data.GetIndex())
2170   Ветка ESubmissionEvent_YieldSyncPoint
2170     Записывает в TypeName значение TEXT("Yield SyncPoint")
2170     Выходит из ближайшего цикла или switch — break;
2171   Ветка ESubmissionEvent_YieldManualFence
2171     Записывает в TypeName значение TEXT("Yield Manual Fence")
2171     Выходит из ближайшего цикла или switch — break;
2172   Ветка ESubmissionEvent_WaitQueueFence
2172     Записывает в TypeName значение TEXT("Wait Queue Fence")
2172     Выходит из ближайшего цикла или switch — break;
2173   Ветка ESubmissionEvent_WaitManualFence
2173     Записывает в TypeName значение TEXT("Wait Manual Fence")
2173     Выходит из ближайшего цикла или switch — break;
2174   Ветка ESubmissionEvent_Execute
2174     Записывает в TypeName значение TEXT("Execute")
2174     Выходит из ближайшего цикла или switch — break;
2175   Ветка ESubmissionEvent_SignalManualFence
2175     Записывает в TypeName значение TEXT("Signal Manual Fence")
2175     Выходит из ближайшего цикла или switch — break;
2176   Ветка ESubmissionEvent_SignalQueueFence
2176     Записывает в TypeName значение TEXT("Signal Queue Fence")
2176     Выходит из ближайшего цикла или switch — break;
2177   Ветка ESubmissionEvent_ResolveSyncPoint
2177     Записывает в TypeName значение TEXT("Resolve Sync Point")
2177     Выходит из ближайшего цикла или switch — break;
2178   Ветка default
2178     Записывает в TypeName значение TEXT("UNKNOWN")
2178     Выходит из ближайшего цикла или switch — break;
2180 Возвращает FString::Printf(TEXT("[%s] %s"), GetPipeName(SubmissionEvent.Queue), TypeName)
```

<a id="sym-589757"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2183 · function

```
FString UE::RenderTraceInsights::FSubmissionQueueTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 2183–2193

```
2185 Если (InDepth == 0)
2187   Возвращает TEXT("ProcessSubmissionQueue")
2190 Объявляет — const FSubmissionBatch& Batch = Provider->GetSubmissionBatch(InEvent.ParentItemID);
2191 Объявляет — const FSubmissionEvent& SubmissionEvent = Batch.Events[InEvent.ItemID];
2192 Возвращает GetSubmissionEventTypeName(SubmissionEvent)
```

<a id="sym-589758"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateSubmissionBatchDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2195 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateSubmissionBatchDetails(IEventDetailsBuilder & Builder,uint32 ItemID) const
```

AST · строки 2195–2291

```
2197 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
2198 Объявляет — const FSubmissionBatch& Batch = Provider.GetSubmissionBatch(ItemID);
2200 Вызывает Builder.AddTitle(TEXTVIEW("ProcessSubmissionQueue"))
2201 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Exit Status:"), GetExitStatusStr(Batch.ExitStatus))
2203 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Events:"), LexToString(Batch.Events.Num()))
2205 Объявляет — uint32 NumPayloads = 0, NumCmdLists = 0;
2206 Перебор — for (const FSubmissionEvent& Event : Batch.Events)
2208   Если (Event.Data.IsType<FSubmissionEvent::FExecute>())
2210     Объявляет — const FSubmissionEvent::FExecute& ECL = Event.Data.Get<FSubmissionEvent::FExecute>();
2211     Обновляет NumPayloads операцией += с ECL.PayloadIDs.Num()
2212     Обновляет NumCmdLists операцией += с ECL.PlatformCmdListIDs.Num()
2216 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Executed Payloads:"), LexToString(NumPayloads))
2217 Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Executed CmdLists:"), LexToString(NumCmdLists))
2219 Если (Builder.GetDetailLevel() == EEventDetailLevel::Brief)
2221   Завершает вызов без значения
2224 Перебор — for (const FSubmissionEvent& Event : Batch.Events)
2226   Объявляет — const FString EventLabel = GetSubmissionEventTypeName(Event) + TEXT(":");
2228   Выбор ветви — switch (Event.Data.GetIndex())
2230     Ветка ESubmissionEvent_YieldSyncPoint
2232       Объявляет — const FSubmissionEvent::FYieldSyncPoint& YieldEvent = Event.Data.Get<FSubmissionEvent::FYieldSyncPoint>();
2233       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("payload=0x%llx syncpoint=0x%llx"), YieldEvent.PayloadID, YieldEvent.SyncPointID))
2234       Выходит из ближайшего цикла или switch — break;
2236     Ветка ESubmissionEvent_YieldManualFence
2238       Объявляет — const FSubmissionEvent::FYieldManualFence& YieldEvent = Event.Data.Get<FSubmissionEvent::FYieldManualFence>();
2239       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("payload=0x%llx fence=0x%llx value=%llu"), YieldEvent.PayloadID, YieldEvent.FenceID, YieldEvent.FenceValue))
2240       Выходит из ближайшего цикла или switch — break;
2242     Ветка ESubmissionEvent_WaitQueueFence
2244       Объявляет — const FSubmissionEvent::FWaitQueueFence& WaitQueueFenceEvent = Event.Data.Get<FSubmissionEvent::FWaitQueueFence>();
2245       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("wait on %s value=%llu payload=0x%llx"), GetPipeName(WaitQueueFenceEvent.OtherQueue), WaitQueueFenceEvent.Value, WaitQueueFenceEvent.PayloadID))
2246       Выходит из ближайшего цикла или switch — break;
2248     Ветка ESubmissionEvent_WaitManualFence
2250       Объявляет — const FSubmissionEvent::FWaitManualFence& WaitManualFenceEvent = Event.Data.Get<FSubmissionEvent::FWaitManualFence>();
2251       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("fence=0x%llx value=%llu payload=0x%llx"), WaitManualFenceEvent.FenceID, WaitManualFenceEvent.Value, WaitManualFenceEvent.PayloadID))
2252       Выходит из ближайшего цикла или switch — break;
2254     Ветка ESubmissionEvent_Execute
2256       Объявляет — const FSubmissionEvent::FExecute& ExecuteEvent = Event.Data.Get<FSubmissionEvent::FExecute>();
2257       Вызывает Builder.AddNameValueTextLine(EventLabel, TEXTVIEW(""))
2259       Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payloads:"), LexToString(ExecuteEvent.PayloadIDs.Num()))
2260       Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, ExecuteEvent.PayloadIDs.Num());
2261       Перебор — for (uint32 PayloadID : ExecuteEvent.PayloadIDs)
2261         Вызывает ListBuilder.AddItem(Provider.GetPlatformPayload(PayloadID).AppID)
2262       Вызывает ListBuilder.Finish()
2265       Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Platform CmdLists:"), LexToString(ExecuteEvent.PlatformCmdListIDs.Num()))
2266       Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, ExecuteEvent.PlatformCmdListIDs.Num());
2267       Вызывает ListBuilder.AddIDs(ExecuteEvent.PlatformCmdListIDs, true)
2269       Выходит из ближайшего цикла или switch — break;
2271     Ветка ESubmissionEvent_SignalManualFence
2273       Объявляет — const FSubmissionEvent::FSignalManualFence& SignalManualFenceEvent = Event.Data.Get<FSubmissionEvent::FSignalManualFence>();
2274       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("fence=0x%llx value=%llu payload=0x%llx"), SignalManualFenceEvent.FenceID, SignalManualFenceEvent.Value, SignalManualFenceEvent.PayloadID))
2275       Выходит из ближайшего цикла или switch — break;
2277     Ветка ESubmissionEvent_SignalQueueFence
2279       Объявляет — const FSubmissionEvent::FSignalQueueFence& SignalQueueFenceEvent = Event.Data.Get<FSubmissionEvent::FSignalQueueFence>();
2280       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("value=%llu payload=0x%llx"), SignalQueueFenceEvent.Value, SignalQueueFenceEvent.PayloadID))
2281       Выходит из ближайшего цикла или switch — break;
2283     Ветка ESubmissionEvent_ResolveSyncPoint
2285       Объявляет — const FSubmissionEvent::FResolveSyncPoint& ResolveSyncPointEvent = Event.Data.Get<FSubmissionEvent::FResolveSyncPoint>();
2286       Вызывает Builder.AddNameValueTextLine(EventLabel, FString::Printf(TEXT("payload=0x%llx syncpoint=0x%llx value=%llu"), Provider.GetPlatformPayload(ResolveSyncPointEvent.PayloadID).AppID, Provider.GetSyncPoint(ResolveSyncPointEvent.SyncPointID).AppID, ResolveSyncPointEvent.Value))
2287       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-589759"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2293 · function

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 2293–2406

```
2295 Объявляет — const uint32 Depth = Event.GetDepth();
2296 Объявляет — const uint32 ParentItemID = static_cast<uint32>(Event.GetType() >> 32);
2297 Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
2299 Если (Depth == 0)
2301   Вызывает PopulateSubmissionBatchDetails(Builder, ItemID)
2302   Завершает вызов без значения
2305 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
2306 Объявляет — const FSubmissionBatch& Batch = Provider.GetSubmissionBatch(ParentItemID);
2307 Объявляет — const FSubmissionEvent& SubmissionEvent = Batch.Events[ItemID];
2308 Выбор ветви — switch (SubmissionEvent.Data.GetIndex())
2310   Ветка ESubmissionEvent_YieldSyncPoint
2312     Объявляет — const FSubmissionEvent::FYieldSyncPoint& YieldEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FYieldSyncPoint>();
2313     Вызывает Builder.AddTitle(TEXTVIEW("Yield SyncPoint"))
2314     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2315     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pending payload:"), FString::Printf(TEXT("0x%llx"), YieldEvent.PayloadID))
2316     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pending sync point:"), FString::Printf(TEXT("0x%llx"), YieldEvent.SyncPointID))
2317     Выходит из ближайшего цикла или switch — break;
2320   Ветка ESubmissionEvent_YieldManualFence
2322     Объявляет — const FSubmissionEvent::FYieldManualFence& YieldEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FYieldManualFence>();
2323     Вызывает Builder.AddTitle(TEXTVIEW("Yield Manual Fence"))
2324     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2325     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pending payload:"), FString::Printf(TEXT("0x%llx"), YieldEvent.PayloadID))
2326     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Pending fence:"), FString::Printf(TEXT("0x%llx"), YieldEvent.FenceID))
2327     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence value:"), FString::Printf(TEXT("%llu"), YieldEvent.FenceValue))
2328     Выходит из ближайшего цикла или switch — break;
2331   Ветка ESubmissionEvent_WaitQueueFence
2333     Объявляет — const FSubmissionEvent::FWaitQueueFence& WaitQueueFenceEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FWaitQueueFence>();
2334     Вызывает Builder.AddTitle(TEXTVIEW("Wait Queue Fence"))
2335     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2336     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Other Queue:"), GetPipeName(WaitQueueFenceEvent.OtherQueue))
2337     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), FString::Printf(TEXT("%llu"), WaitQueueFenceEvent.Value))
2338     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), WaitQueueFenceEvent.PayloadID))
2339     Выходит из ближайшего цикла или switch — break;
2342   Ветка ESubmissionEvent_WaitManualFence
2344     Объявляет — const FSubmissionEvent::FWaitManualFence& WaitManualFenceEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FWaitManualFence>();
2345     Вызывает Builder.AddTitle(TEXTVIEW("Wait Manual Fence"))
2346     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2347     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence ID:"), FString::Printf(TEXT("0x%llx"), WaitManualFenceEvent.FenceID))
2348     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), FString::Printf(TEXT("%llu"), WaitManualFenceEvent.Value))
2349     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), WaitManualFenceEvent.PayloadID))
2350     Выходит из ближайшего цикла или switch — break;
2353   Ветка ESubmissionEvent_Execute
2355     Объявляет — const FSubmissionEvent::FExecute& ExecuteEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FExecute>();
2356     Вызывает Builder.AddTitle(TEXTVIEW("Execute Command Lists"))
2357     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2359     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payloads:"), LexToString(ExecuteEvent.PayloadIDs.Num()))
2361     Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, ExecuteEvent.PayloadIDs.Num());
2362     Перебор — for (uint32 PayloadID : ExecuteEvent.PayloadIDs)
2362       Вызывает ListBuilder.AddItem(Provider.GetPlatformPayload(PayloadID).AppID)
2363     Вызывает ListBuilder.Finish()
2366     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Command Lists:"), LexToString(ExecuteEvent.PlatformCmdListIDs.Num()))
2368     Объявляет — FAppIDListBuilder<uint64> ListBuilder(Builder, ExecuteEvent.PlatformCmdListIDs.Num());
2369     Вызывает ListBuilder.AddIDs(ExecuteEvent.PlatformCmdListIDs, true)
2371     Выходит из ближайшего цикла или switch — break;
2374   Ветка ESubmissionEvent_SignalManualFence
2376     Объявляет — const FSubmissionEvent::FSignalManualFence& SignalManualFenceEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FSignalManualFence>();
2377     Вызывает Builder.AddTitle(TEXTVIEW("Signal Manual Fence"))
2378     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2379     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence ID:"), FString::Printf(TEXT("0x%llx"), SignalManualFenceEvent.FenceID))
2380     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), FString::Printf(TEXT("%llu"), SignalManualFenceEvent.Value))
2381     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), SignalManualFenceEvent.PayloadID))
2382     Выходит из ближайшего цикла или switch — break;
2385   Ветка ESubmissionEvent_SignalQueueFence
2387     Объявляет — const FSubmissionEvent::FSignalQueueFence& SignalQueueFenceEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FSignalQueueFence>();
2388     Вызывает Builder.AddTitle(TEXTVIEW("Signal Queue Fence"))
2389     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2390     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), FString::Printf(TEXT("%llu"), SignalQueueFenceEvent.Value))
2391     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), SignalQueueFenceEvent.PayloadID))
2392     Выходит из ближайшего цикла или switch — break;
2395   Ветка ESubmissionEvent_ResolveSyncPoint
2397     Объявляет — const FSubmissionEvent::FResolveSyncPoint& ResolveSyncPointEvent = SubmissionEvent.Data.Get<FSubmissionEvent::FResolveSyncPoint>();
2398     Вызывает Builder.AddTitle(TEXTVIEW("Resolve Sync Point"))
2399     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SubmissionEvent.Queue))
2400     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), Provider.GetPlatformPayload(ResolveSyncPointEvent.PayloadID).AppID))
2401     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Sync Point:"), FString::Printf(TEXT("0x%llx"), Provider.GetSyncPoint(ResolveSyncPointEvent.SyncPointID).AppID))
2402     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), FString::Printf(TEXT("%llu"), ResolveSyncPointEvent.Value))
2403     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-589760"></a>

## UE::RenderTraceInsights::FInterruptTrack::FInterruptTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2408 · function

```
UE::RenderTraceInsights::FInterruptTrack::FInterruptTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

AST · строки 2408–2411

```
2409 Инициализирует — : FRenderTraceTrack(InSharedData, Name, InTimeline)
2410 Пустое тело функции.
```

<a id="sym-589761"></a>

## UE::RenderTraceInsights::FInterruptTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2413 · function

```
void UE::RenderTraceInsights::FInterruptTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 2413–2476

```
2415 Объявляет — UE::Insights::Timing::ITimingViewSession* TimingView = SharedData.GetTimingViewSession();
2416 Объявляет — const IRenderTraceProvider* Provider = SharedData.GetRenderTraceProvider();
2417 Если (!TimingView || !Provider)
2419   Завершает вызов без значения
2422 Объявляет — const uint32 Depth = InSelectedEvent.GetDepth();
2423 Объявляет — const uint32 ParentItemID = static_cast<uint32>(InSelectedEvent.GetType() >> 32);
2424 Объявляет — const uint32 ItemID = static_cast<uint32>(InSelectedEvent.GetType());
2426 Выбор ветви — switch (Depth)
2428   Ветка 0
2431     Объявляет — const FInterruptWakeUp& WakeUp = Provider->GetInterruptWakeUp(ItemID);
2433     Объявляет — TSharedPtr<const FBaseTimingTrack> CpuThreadTrack = SharedData.GetCpuThreadTrack(WakeUp.ThreadID);
2434     Если (CpuThreadTrack)
2436       Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( SharedThis(this), WakeUp.StartTime, 0, CpuThreadTrack, WakeUp.StartTime, 0, GRelationColorExecThread );
2439       Вызывает TimingView->AddRelation(Relation)
2442     Завершает вызов без значения
2445   Ветка 1
2448     Объявляет — const FInterruptWakeUp& WakeUp = Provider->GetInterruptWakeUp(ParentItemID);
2449     Объявляет — const FInterruptFenceSignaledEvent& SignalEvent = WakeUp.SignalEvents[ItemID];
2451     Объявляет — const FPlatformPayload& Payload = Provider->GetPlatformPayload(SignalEvent.PayloadID);
2452     Если (Payload.TranslateEvent.ParentItemID == INVALID_EVENT_ID)
2454       Завершает вызов без значения
2457     Объявляет — const FRHITranslateTask& TranslateTask = Provider->GetRHITranslateTask(Payload.TranslateEvent.ParentItemID);
2458     Вызывает check(TranslateTask.Type == ERHITranslateTaskType::Translate)
2460     Объявляет — TSharedPtr<const FRHIThreadTrack> TranslateTrack = SharedData.GetRHIThreadTrack(TranslateTask.ThreadID);
2461     Если (TranslateTrack.IsValid())
2463       Объявляет — const uint32 FirstContextDepth = 2;
2464       Объявляет — const uint32 SourceDepth = FirstContextDepth + 2 * Payload.PipeIdx + 1;
2466       Объявляет — TUniquePtr<ITimingEventRelation> Relation = MakeUnique<FRenderTraceRelation>( TranslateTrack, Payload.EndTime, SourceDepth, SharedThis(this), InSelectedEvent.GetStartTime(), 1, GRelationColorInterrupt );
2470       Вызывает TimingView->AddRelation(Relation)
2473     Завершает вызов без значения
```

<a id="sym-589762"></a>

## UE::RenderTraceInsights::FInterruptTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2478 · function

```
FString UE::RenderTraceInsights::FInterruptTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

AST · строки 2478–2488

```
2480 Если (InDepth == 0)
2482   Возвращает TEXT("ProcessInterruptQueue")
2485 Объявляет — const FInterruptWakeUp& WakeUp = Provider->GetInterruptWakeUp(InEvent.ParentItemID);
2486 Объявляет — const FInterruptFenceSignaledEvent& SignalEvent = WakeUp.SignalEvents[InEvent.ItemID];
2487 Возвращает FString::Printf(TEXT("%s Signaled %llu"), GetPipeName(SignalEvent.Queue), SignalEvent.FenceValue)
```

<a id="sym-589763"></a>

## UE::RenderTraceInsights::FInterruptTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.cpp, строка 2490 · function

```
void UE::RenderTraceInsights::FInterruptTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 2490–2535

```
2492 Объявляет — const IRenderTraceProvider& Provider = Builder.GetProvider();
2494 Объявляет — const uint32 Depth = Event.GetDepth();
2495 Объявляет — const uint32 ParentItemID = static_cast<uint32>(Event.GetType() >> 32);
2496 Объявляет — const uint32 ItemID = static_cast<uint32>(Event.GetType());
2498 Выбор ветви — switch (Depth)
2500   Ветка 0
2502     Объявляет — const FInterruptWakeUp& WakeUp = Provider.GetInterruptWakeUp(ItemID);
2503     Вызывает Builder.AddTitle(TEXTVIEW("ProcessInterruptQueue"))
2504     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Exit Status:"), GetExitStatusStr(WakeUp.ExitStatus))
2505     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Signal Events:"), LexToString(WakeUp.SignalEvents.Num()))
2507     Если (Builder.GetDetailLevel() == EEventDetailLevel::Full)
2509       Перебор — for (const FInterruptFenceSignaledEvent& SignalEvent : WakeUp.SignalEvents)
2511         Объявляет — const FPlatformPayload& Payload = Provider.GetPlatformPayload(SignalEvent.PayloadID);
2512         Объявляет — FString Label = FString::Printf(TEXT("[%s] Signaled:"), GetPipeName(SignalEvent.Queue));
2513         Объявляет — FString Details = FString::Printf(TEXT("value=%llu payload=0x%llx lastCPU=%llu"), SignalEvent.FenceValue, Payload.AppID, SignalEvent.LastCPUSignaledFenceValue);
2514         Вызывает Builder.AddNameValueTextLine(Label, Details)
2518     Завершает вызов без значения
2521   Ветка 1
2523     Объявляет — const FInterruptWakeUp& WakeUp = Provider.GetInterruptWakeUp(ParentItemID);
2524     Объявляет — const FInterruptFenceSignaledEvent& SignalEvent = WakeUp.SignalEvents[ItemID];
2525     Объявляет — const FPlatformPayload& Payload = Provider.GetPlatformPayload(SignalEvent.PayloadID);
2527     Вызывает Builder.AddTitle(TEXTVIEW("Signal Queue Fence"))
2528     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Queue:"), GetPipeName(SignalEvent.Queue))
2529     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Payload:"), FString::Printf(TEXT("0x%llx"), Payload.AppID))
2530     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Fence Value:"), LexToString(SignalEvent.FenceValue))
2531     Вызывает Builder.AddNameValueTextLine(TEXTVIEW("Last CPU Signaled Value:"), LexToString(SignalEvent.LastCPUSignaledFenceValue))
2532     Завершает вызов без значения
```

<a id="sym-589764"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::FRenderTraceRelation

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 29 · prototype

```
FRenderTraceRelation UE::RenderTraceInsights::FRenderTraceRelation::FRenderTraceRelation(TSharedPtr<const FBaseTimingTrack> InSourceTrack,double InSourceTime,uint32 InSourceDepth,TSharedPtr<const FBaseTimingTrack> InTargetTrack,double InTargetTime,uint32 InTargetDepth,const FLinearColor & InColor)
```

Реализация для этой записи пока не установлена.

<a id="sym-589765"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::~FRenderTraceRelation

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 30 · prototype

```
UE::RenderTraceInsights::FRenderTraceRelation::~FRenderTraceRelation()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589766"></a>

## UE::RenderTraceInsights::FRenderTraceRelation::Draw

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 32 · prototype

```
void UE::RenderTraceInsights::FRenderTraceRelation::Draw(const UE::Insights::FDrawContext & DrawContext,const FTimingTrackViewport & Viewport,const ITimingViewDrawHelper & Helper,const ITimingEventRelation::EDrawFilter Filter)
```

[Разбор связанной реализации](symbols-0590.md#sym-589701)

<a id="sym-589767"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::FRenderTraceTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 49 · prototype

```
UE::RenderTraceInsights::FRenderTraceTrack::FRenderTraceTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589704)

<a id="sym-589768"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::GetEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 52 · prototype

```
const TSharedPtr<const ITimingEvent> UE::RenderTraceInsights::FRenderTraceTrack::GetEvent(double InTime,double SecondsPerPixel,int32 Depth) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589705)

Комментарий исходника

```
FBaseTimingTrack interface.
```

<a id="sym-589769"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::InitTooltip

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 53 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTrack::InitTooltip(FTooltipDrawState & Tooltip,const ITimingEvent & TooltipEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589710)

<a id="sym-589770"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::OnClipboardCopyEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 54 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTrack::OnClipboardCopyEvent(const ITimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589709)

<a id="sym-589771"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 57 · prototype

```
void UE::RenderTraceInsights::FRenderTraceTrack::BuildDrawState(ITimingEventsTrackDrawStateBuilder & Builder,const ITimingTrackUpdateContext & Context)
```

[Разбор связанной реализации](symbols-0590.md#sym-589707)

Комментарий исходника

```
FTimingEventsTrack interface.
```

<a id="sym-589772"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 60 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-589773"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 61 · function

```
FString UE::RenderTraceInsights::FRenderTraceTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает TEXT("")
```

<a id="sym-589774"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 62 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-589775"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::CustomizeEventDrawState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 63 · function

```
void UE::RenderTraceInsights::FRenderTraceTrack::CustomizeEventDrawState(ITimingEventsTrackDrawStateBuilder & Builder,double StartTime,double EndTime,uint32 Depth,const FRenderTraceEvent & Event) const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-589776"></a>

## UE::RenderTraceInsights::FRenderTraceTrack::GetEventAtTime

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 64 · function

```
TSharedPtr<FTimingEvent> UE::RenderTraceInsights::FRenderTraceTrack::GetEventAtTime(double EventTime,int32 EventDepth,double TimelineEventStart,double TimelineEventEnd,int32 TimelineEventDepth,const FRenderTraceEvent & TimelineEvent) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 64–64

```
64 Возвращает nullptr
```

<a id="sym-589777"></a>

## UE::RenderTraceInsights::FCommandListTrack::FCommandListTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 76 · prototype

```
UE::RenderTraceInsights::FCommandListTrack::FCommandListTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589711)

<a id="sym-589778"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 79 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589717)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589779"></a>

## UE::RenderTraceInsights::FCommandListTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 80 · prototype

```
FString UE::RenderTraceInsights::FCommandListTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589718)

<a id="sym-589780"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 81 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589714)

<a id="sym-589781"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnCommandListSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 84 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::OnCommandListSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589715)

<a id="sym-589782"></a>

## UE::RenderTraceInsights::FCommandListTrack::OnRecordingEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 85 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::OnRecordingEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589716)

<a id="sym-589783"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateCommandListEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 86 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateCommandListEventDetails(IEventDetailsBuilder & Builder,uint32 CmdListID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589712)

<a id="sym-589784"></a>

## UE::RenderTraceInsights::FCommandListTrack::PopulateRecordingEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 87 · prototype

```
void UE::RenderTraceInsights::FCommandListTrack::PopulateRecordingEventDetails(IEventDetailsBuilder & Builder,uint32 PassID,double StartTime,double EndTime) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589713)

<a id="sym-589785"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::FRDGThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 95 · prototype

```
UE::RenderTraceInsights::FRDGThreadTrack::FRDGThreadTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589719)

<a id="sym-589786"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 98 · prototype

```
void UE::RenderTraceInsights::FRDGThreadTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589720)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589787"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 99 · prototype

```
FString UE::RenderTraceInsights::FRDGThreadTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589722)

<a id="sym-589788"></a>

## UE::RenderTraceInsights::FRDGThreadTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 100 · prototype

```
void UE::RenderTraceInsights::FRDGThreadTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589721)

<a id="sym-589789"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::FRenderThreadSubmissionTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 108 · prototype

```
UE::RenderTraceInsights::FRenderThreadSubmissionTrack::FRenderThreadSubmissionTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589723)

<a id="sym-589790"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 111 · prototype

```
void UE::RenderTraceInsights::FRenderThreadSubmissionTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589724)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589791"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 112 · prototype

```
FString UE::RenderTraceInsights::FRenderThreadSubmissionTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589725)

<a id="sym-589792"></a>

## UE::RenderTraceInsights::FRenderThreadSubmissionTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 113 · prototype

```
void UE::RenderTraceInsights::FRenderThreadSubmissionTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589726)

<a id="sym-589793"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::FRHIThreadTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 121 · prototype

```
UE::RenderTraceInsights::FRHIThreadTrack::FRHIThreadTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589727)

<a id="sym-589794"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 124 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589740)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589795"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 125 · prototype

```
FString UE::RenderTraceInsights::FRHIThreadTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589741)

<a id="sym-589796"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 126 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589736)

<a id="sym-589797"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CustomizeEventDrawState

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 127 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::CustomizeEventDrawState(ITimingEventsTrackDrawStateBuilder & Builder,double StartTime,double EndTime,uint32 Depth,const FRenderTraceEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589742)

<a id="sym-589798"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::GetEventAtTime

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 128 · prototype

```
TSharedPtr<FTimingEvent> UE::RenderTraceInsights::FRHIThreadTrack::GetEventAtTime(double EventTime,int32 EventDepth,double TimelineEventStart,double TimelineEventEnd,int32 TimelineEventDepth,const FRenderTraceEvent & TimelineEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589743)

<a id="sym-589799"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 131 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitFromTask(const IRenderTraceProvider & Provider,uint32 TaskID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589728)

<a id="sym-589800"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 132 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::CacheSplitToTask(const IRenderTraceProvider & Provider,uint32 TaskID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589730)

<a id="sym-589801"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 133 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589737)

<a id="sym-589802"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateCommandListEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 134 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnTranslateCommandListEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589738)

<a id="sym-589803"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::OnPayloadEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 135 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::OnPayloadEventSelected(const FTimingEvent & InSelectedEvent,uint32 TranslateJobID,uint8 PipeIdx,uint32 PayloadIdx) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589739)

<a id="sym-589804"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateJobDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 136 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateJobDetails(IEventDetailsBuilder & Builder,uint32 TaskID,const FRHITranslateTask & Task) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589732)

<a id="sym-589805"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::ListSyncPoints

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 137 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::ListSyncPoints(IEventDetailsBuilder & Builder,const TCHAR * Title,TConstArrayView<uint32> SyncPointIDs) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589733)

<a id="sym-589806"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulatePayloadDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 138 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulatePayloadDetails(IEventDetailsBuilder & Builder,uint32 TranslateJobID,uint32 PipeIdx,uint32 PayloadIdx) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589734)

<a id="sym-589807"></a>

## UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateContextDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 139 · prototype

```
void UE::RenderTraceInsights::FRHIThreadTrack::PopulateTranslateContextDetails(IEventDetailsBuilder & Builder,uint32 TranslateJobID,uint32 PipeIdx) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589735)

<a id="sym-589808"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::FRHISubmissionTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 147 · prototype

```
UE::RenderTraceInsights::FRHISubmissionTrack::FRHISubmissionTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589744)

<a id="sym-589809"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 150 · prototype

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589747)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589810"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 151 · prototype

```
FString UE::RenderTraceInsights::FRHISubmissionTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589748)

<a id="sym-589811"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 152 · prototype

```
void UE::RenderTraceInsights::FRHISubmissionTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589750)

<a id="sym-589812"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 155 · prototype

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589745)

<a id="sym-589813"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitTranslateJobEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 156 · prototype

```
void UE::RenderTraceInsights::FRHISubmissionTrack::OnSubmitTranslateJobEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589746)

<a id="sym-589814"></a>

## UE::RenderTraceInsights::FRHISubmissionTrack::PopulateSubmitTaskDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 157 · prototype

```
void UE::RenderTraceInsights::FRHISubmissionTrack::PopulateSubmitTaskDetails(IEventDetailsBuilder & Builder,uint32 TaskID,const FRHITranslateTask & Task) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589749)

<a id="sym-589815"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::FSubmissionQueueTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 165 · prototype

```
UE::RenderTraceInsights::FSubmissionQueueTrack::FSubmissionQueueTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589751)

<a id="sym-589816"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 168 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589755)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589817"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 169 · prototype

```
FString UE::RenderTraceInsights::FSubmissionQueueTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589757)

<a id="sym-589818"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 170 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589759)

<a id="sym-589819"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateSubmissionBatchDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 173 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::PopulateSubmissionBatchDetails(IEventDetailsBuilder & Builder,uint32 ItemID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589758)

<a id="sym-589820"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnSubmissionBatchSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 174 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnSubmissionBatchSelected(const FTimingEvent & InSelectedEvent,uint32 BatchID) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589752)

<a id="sym-589821"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnResolveSyncPointEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 175 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnResolveSyncPointEventSelected(const FTimingEvent & InSelectedEvent,const FSubmissionEvent::FResolveSyncPoint & ResolveEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589753)

<a id="sym-589822"></a>

## UE::RenderTraceInsights::FSubmissionQueueTrack::OnExecuteEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 176 · prototype

```
void UE::RenderTraceInsights::FSubmissionQueueTrack::OnExecuteEventSelected(const FTimingEvent & InSelectedEvent,const FSubmissionEvent::FExecute & ExecEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589754)

<a id="sym-589823"></a>

## UE::RenderTraceInsights::FInterruptTrack::FInterruptTrack

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 184 · prototype

```
UE::RenderTraceInsights::FInterruptTrack::FInterruptTrack(const FRenderTraceTimingViewSession & InSharedData,const FString & Name,const IRenderTraceProvider::TEventTimeline * InTimeline)
```

[Разбор связанной реализации](symbols-0590.md#sym-589760)

<a id="sym-589824"></a>

## UE::RenderTraceInsights::FInterruptTrack::OnRenderTraceEventSelected

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 187 · prototype

```
void UE::RenderTraceInsights::FInterruptTrack::OnRenderTraceEventSelected(const FTimingEvent & InSelectedEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589761)

Комментарий исходника

```
FRenderTraceTrack interface.
```

<a id="sym-589825"></a>

## UE::RenderTraceInsights::FInterruptTrack::GetEventName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 188 · prototype

```
FString UE::RenderTraceInsights::FInterruptTrack::GetEventName(const IRenderTraceProvider * Provider,uint32 InDepth,const FRenderTraceEvent & InEvent) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589762)

<a id="sym-589826"></a>

## UE::RenderTraceInsights::FInterruptTrack::PopulateEventDetails

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Private/RenderTraceTrack.h, строка 189 · prototype

```
void UE::RenderTraceInsights::FInterruptTrack::PopulateEventDetails(IEventDetailsBuilder & Builder,const FTimingEvent & Event) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589763)

<a id="sym-589827"></a>

## UE::RenderTraceInsights::FTimeInterval::FTimeInterval

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 24 · function

```
UE::RenderTraceInsights::FTimeInterval::FTimeInterval()
```

AST · строки 24–24

```
24 Инициализирует — : Start(0.0), End(0.0)
24 Пустое тело функции.
```

<a id="sym-589828"></a>

## UE::RenderTraceInsights::FTimeInterval::FTimeInterval

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 25 · function

```
UE::RenderTraceInsights::FTimeInterval::FTimeInterval(double InStart)
```

AST · строки 25–25

```
25 Инициализирует — : Start(InStart), End(0.0)
25 Пустое тело функции.
```

<a id="sym-589829"></a>

## UE::RenderTraceInsights::FTimeInterval::FTimeInterval

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 26 · function

```
UE::RenderTraceInsights::FTimeInterval::FTimeInterval(double InStart,double InEnd)
```

AST · строки 26–26

```
26 Инициализирует — : Start(InStart), End(InEnd)
26 Пустое тело функции.
```

<a id="sym-589830"></a>

## UE::RenderTraceInsights::FEventInterval::FEventInterval

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 33 · function

```
UE::RenderTraceInsights::FEventInterval::FEventInterval(uint32 InItemID,double InStartTime)
```

AST · строки 33–33

```
33 Инициализирует — : ItemID(InItemID), Start(InStartTime), End(0.0)
33 Пустое тело функции.
```

<a id="sym-589831"></a>

## UE::RenderTraceInsights::FEventInterval::FEventInterval

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 34 · function

```
UE::RenderTraceInsights::FEventInterval::FEventInterval(uint32 InItemID,double InStartTime,double InEndTime)
```

AST · строки 34–34

```
34 Инициализирует — : ItemID(InItemID), Start(InStartTime), End(InEndTime)
34 Пустое тело функции.
```

<a id="sym-589832"></a>

## UE::RenderTraceInsights::FRenderTraceEvent::FRenderTraceEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 42 · function

```
UE::RenderTraceInsights::FRenderTraceEvent::FRenderTraceEvent()
```

AST · строки 42–42

```
42 Инициализирует — : ItemID(INVALID_EVENT_ID), ParentItemID(INVALID_EVENT_ID)
42 Пустое тело функции.
```

<a id="sym-589833"></a>

## UE::RenderTraceInsights::FRenderTraceEvent::FRenderTraceEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 43 · function

```
UE::RenderTraceInsights::FRenderTraceEvent::FRenderTraceEvent(uint32 InItemID,uint32 InParentItemID=INVALID_EVENT_ID)
```

AST · строки 43–43

```
43 Инициализирует — : ItemID(InItemID), ParentItemID(InParentItemID)
43 Пустое тело функции.
```

<a id="sym-589834"></a>

## UE::RenderTraceInsights::FCommandListInstance::FCommandListInstance

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 72 · function

```
FCommandListInstance UE::RenderTraceInsights::FCommandListInstance::FCommandListInstance(uint64 InAppID,double InCreateTime,ECommandListType InType)
```

AST · строки 72–76

```
73 Инициализирует — : AppID(InAppID) , Type(InType) , CreateTime(InCreateTime)
76 Пустое тело функции.
```

<a id="sym-589835"></a>

## UE::RenderTraceInsights::FRDGPassInstance::FRDGPassInstance

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 153 · function

```
FRDGPassInstance UE::RenderTraceInsights::FRDGPassInstance::FRDGPassInstance(const TCHAR * InName,uint32 InExecThreadID,double InStartTime,ERDGPassType InType)
```

AST · строки 153–158

```
154 Инициализирует — : Name(InName) , Type(InType) , StartTime(InStartTime) , ExecThreadID(InExecThreadID)
158 Пустое тело функции.
```

<a id="sym-589836"></a>

## UE::RenderTraceInsights::FSyncPoint::FSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 190 · function

```
FSyncPoint UE::RenderTraceInsights::FSyncPoint::FSyncPoint(uint64 InAppID,ESyncPointType InType)
```

AST · строки 190–190

```
190 Инициализирует — : AppID(InAppID), Type(InType)
190 Пустое тело функции.
```

<a id="sym-589837"></a>

## UE::RenderTraceInsights::FPlatformPayload::FPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 200 · function

```
FPlatformPayload UE::RenderTraceInsights::FPlatformPayload::FPlatformPayload(uint64 InAppID,double InStartTime,uint8 InPipeIdx)
```

AST · строки 200–200

```
200 Инициализирует — : AppID(InAppID), StartTime(InStartTime), PipeIdx(InPipeIdx)
200 Пустое тело функции.
```

<a id="sym-589838"></a>

## UE::RenderTraceInsights::FRHITranslateContext::FRHITranslateContext

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 217 · function

```
FRHITranslateContext UE::RenderTraceInsights::FRHITranslateContext::FRHITranslateContext()
```

AST · строки 217–217

```
217 Пустое тело функции.
```

<a id="sym-589839"></a>

## UE::RenderTraceInsights::FRHITranslateTask::FRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 239 · function

```
FRHITranslateTask UE::RenderTraceInsights::FRHITranslateTask::FRHITranslateTask(uint64 InAppID,ERHITranslateTaskType InType,uint32 InThreadID,double InStartTime)
```

AST · строки 239–244

```
240 Инициализирует — : AppID(InAppID) , Type(InType) , ThreadID(InThreadID) , StartTime(InStartTime)
244 Пустое тело функции.
```

<a id="sym-589840"></a>

## UE::RenderTraceInsights::FSubmissionEvent::FSubmissionEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 292 · function

```
FSubmissionEvent UE::RenderTraceInsights::FSubmissionEvent::FSubmissionEvent(double InTimestamp,uint8 InQueue)
```

AST · строки 292–292

```
292 Инициализирует — : Timestamp(InTimestamp), Queue(InQueue)
292 Пустое тело функции.
```

<a id="sym-589841"></a>

## UE::RenderTraceInsights::FSubmissionEvent::~FSubmissionEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 293 · prototype

```
UE::RenderTraceInsights::FSubmissionEvent::~FSubmissionEvent()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589842"></a>

## UE::RenderTraceInsights::FSubmissionEvent::FExecute::FExecute

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 327 · function

```
UE::RenderTraceInsights::FSubmissionEvent::FExecute::FExecute(TConstArrayView<uint32> InPayloadIDs,TConstArrayView<uint64> InPlatformCmdListIDs)
```

AST · строки 327–327

```
327 Инициализирует — : PayloadIDs(InPayloadIDs), PlatformCmdListIDs(InPlatformCmdListIDs)
327 Пустое тело функции.
```

<a id="sym-589843"></a>

## UE::RenderTraceInsights::FSubmissionBatch::FSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 358 · function

```
FSubmissionBatch UE::RenderTraceInsights::FSubmissionBatch::FSubmissionBatch(uint32 InThreadID,double InStartTime)
```

AST · строки 358–358

```
358 Инициализирует — : ThreadID(InThreadID), StartTime(InStartTime)
358 Пустое тело функции.
```

<a id="sym-589844"></a>

## UE::RenderTraceInsights::FInterruptFenceSignaledEvent::FInterruptFenceSignaledEvent

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 369 · function

```
UE::RenderTraceInsights::FInterruptFenceSignaledEvent::FInterruptFenceSignaledEvent(double InTimestamp,uint8 InQueue,uint32 InPayloadID,uint64 InFenceValue,uint64 InLastCPUSignaledFenceValue)
```

AST · строки 369–370

```
369 Инициализирует — : Timestamp(InTimestamp), Queue(InQueue), PayloadID(InPayloadID), FenceValue(InFenceValue), LastCPUSignaledFenceValue(InLastCPUSignaledFenceValue)
370 Пустое тело функции.
```

<a id="sym-589845"></a>

## UE::RenderTraceInsights::FInterruptWakeUp::FInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 382 · function

```
FInterruptWakeUp UE::RenderTraceInsights::FInterruptWakeUp::FInterruptWakeUp(uint32 InThreadID,double InStartTime)
```

AST · строки 382–382

```
382 Инициализирует — : ThreadID(InThreadID), StartTime(InStartTime)
382 Пустое тело функции.
```

<a id="sym-589846"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetTimelinesModCount

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 397 · prototype

```
uint64 UE::RenderTraceInsights::IRenderTraceProvider::GetTimelinesModCount() const
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589847"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumCommandLists

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 403 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumCommandLists() const
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589848"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 404 · prototype

```
const FCommandListInstance & UE::RenderTraceInsights::IRenderTraceProvider::GetCommandList(uint32 ID) const
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589849"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 405 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumCommandListTimelines() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589850"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::ReadCommandListTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 406 · prototype

```
void UE::RenderTraceInsights::IRenderTraceProvider::ReadCommandListTimelines(TFunctionRef<void (uint32,const TEventTimeline &)> Callback) const
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589851"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumRDGPasses

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 409 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumRDGPasses() const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589852"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 410 · prototype

```
const FRDGPassInstance & UE::RenderTraceInsights::IRenderTraceProvider::GetRDGPass(uint32 ID) const
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589853"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::ReadRDGTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 411 · prototype

```
void UE::RenderTraceInsights::IRenderTraceProvider::ReadRDGTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589854"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 412 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::IRenderTraceProvider::GetRenderThreadSubmissionTimeline() const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589855"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumRHITranslateTasks

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 415 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumRHITranslateTasks() const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589856"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 416 · prototype

```
const FRHITranslateTask & UE::RenderTraceInsights::IRenderTraceProvider::GetRHITranslateTask(uint32 ID) const
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589857"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::FindRHITaskByPredicate

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 417 · prototype

```
uint32 UE::RenderTraceInsights::IRenderTraceProvider::FindRHITaskByPredicate(uint32 StartAtTaskID,double TimeRange,TFunctionRef<int (const FRHITranslateTask &)> Pred) const
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589858"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::EnumerateRHITranslateTimelines

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 418 · prototype

```
void UE::RenderTraceInsights::IRenderTraceProvider::EnumerateRHITranslateTimelines(TFunctionRef<void (uint32,uint32,const TEventTimeline &)> Callback) const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589859"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 419 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::IRenderTraceProvider::GetRHISubmissionTimeline() const
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589860"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumPlatformPayloads

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 422 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumPlatformPayloads() const
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589861"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 423 · prototype

```
const FPlatformPayload & UE::RenderTraceInsights::IRenderTraceProvider::GetPlatformPayload(uint32 ID) const
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589862"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumSyncPoints

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 426 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumSyncPoints() const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589863"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 427 · prototype

```
const FSyncPoint & UE::RenderTraceInsights::IRenderTraceProvider::GetSyncPoint(uint32 ID) const
```

Явное объявление · строки 427–427

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589864"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumSubmissionBatches

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 430 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumSubmissionBatches() const
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589865"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 431 · prototype

```
const FSubmissionBatch & UE::RenderTraceInsights::IRenderTraceProvider::GetSubmissionBatch(uint32 ID) const
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589866"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 432 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::IRenderTraceProvider::GetSubmissionQueueTimeline() const
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589867"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetNumInterruptWakeUps

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 435 · prototype

```
int32 UE::RenderTraceInsights::IRenderTraceProvider::GetNumInterruptWakeUps() const
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589868"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 436 · prototype

```
const FInterruptWakeUp & UE::RenderTraceInsights::IRenderTraceProvider::GetInterruptWakeUp(uint32 ID) const
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589869"></a>

## UE::RenderTraceInsights::IRenderTraceProvider::GetInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 437 · prototype

```
const TEventTimeline * UE::RenderTraceInsights::IRenderTraceProvider::GetInterruptTimeline() const
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589870"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 443 · prototype

```
TPair<uint32,FCommandListInstance &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddCommandList(uint64 AppID,double Timestamp,ECommandListType Type)
```

Явное объявление · строки 443–443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589871"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditCommandList

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 444 · prototype

```
FCommandListInstance & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditCommandList(uint32 ID)
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589872"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EnumerateCommandListsForEdit

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 445 · prototype

```
void UE::RenderTraceInsights::IEditableRenderTraceProvider::EnumerateCommandListsForEdit(TFunctionRef<void (uint32,FCommandListInstance &)> Callback)
```

Явное объявление · строки 445–445

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589873"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 446 · prototype

```
TPair<uint32,TEventTimeline &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddCommandListTimeline()
```

Явное объявление · строки 446–446

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589874"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditCommandListTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 447 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditCommandListTimeline(uint32 Index)
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589875"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 449 · prototype

```
TPair<uint32,FRDGPassInstance &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddRDGPass(const TCHAR * Name,uint32 ThreadID,double Timestamp,ERDGPassType Type)
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589876"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRDGPass

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 450 · prototype

```
FRDGPassInstance & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRDGPass(uint32 ID)
```

Явное объявление · строки 450–450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589877"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRDGThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 451 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRDGThreadTimeline(uint32 ThreadID)
```

Явное объявление · строки 451–451

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589878"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRenderThreadSubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 452 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRenderThreadSubmissionTimeline()
```

Явное объявление · строки 452–452

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589879"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 454 · prototype

```
TPair<uint32,FRHITranslateTask &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddRHITranslateTask(uint64 AppID,ERHITranslateTaskType Type,uint32 ThreadID,double Timestamp)
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589880"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHITranslateTask

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 455 · prototype

```
FRHITranslateTask & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHITranslateTask(uint32 ID)
```

Явное объявление · строки 455–455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589881"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHITranslateThreadTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 456 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHITranslateThreadTimeline(uint32 ThreadID)
```

Явное объявление · строки 456–456

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589882"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHISubmissionTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 457 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditRHISubmissionTimeline()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589883"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 459 · prototype

```
TPair<uint32,FPlatformPayload &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddPlatformPayload(uint64 InAppID,double InStartTime,uint8 InPipeIdx)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589884"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditPlatformPayload

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 460 · prototype

```
FPlatformPayload & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditPlatformPayload(uint32 ID)
```

Явное объявление · строки 460–460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589885"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 462 · prototype

```
TPair<uint32,FSyncPoint &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddSyncPoint(uint64 InAppID,ESyncPointType InType)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589886"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSyncPoint

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 463 · prototype

```
FSyncPoint & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSyncPoint(uint32 ID)
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589887"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 465 · prototype

```
TPair<uint32,FSubmissionBatch &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddSubmissionBatch(uint32 ThreadID,double Timestamp)
```

Явное объявление · строки 465–465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589888"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSubmissionBatch

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 466 · prototype

```
FSubmissionBatch & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSubmissionBatch(uint32 ID)
```

Явное объявление · строки 466–466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589889"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSubmissionQueueTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 467 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditSubmissionQueueTimeline()
```

Явное объявление · строки 467–467

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589890"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::AddInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 469 · prototype

```
TPair<uint32,FInterruptWakeUp &> UE::RenderTraceInsights::IEditableRenderTraceProvider::AddInterruptWakeUp(uint32 ThreadID,double Timestamp)
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589891"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditInterruptWakeUp

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 470 · prototype

```
FInterruptWakeUp & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditInterruptWakeUp(uint32 ID)
```

Явное объявление · строки 470–470

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589892"></a>

## UE::RenderTraceInsights::IEditableRenderTraceProvider::EditInterruptTimeline

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 471 · prototype

```
TEventTimeline & UE::RenderTraceInsights::IEditableRenderTraceProvider::EditInterruptTimeline()
```

Явное объявление · строки 471–471

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-589893"></a>

## UE::RenderTraceInsights::GetRenderTraceProviderName

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 474 · prototype

```
FName UE::RenderTraceInsights::GetRenderTraceProviderName()
```

[Разбор связанной реализации](symbols-0590.md#sym-589516)

<a id="sym-589894"></a>

## UE::RenderTraceInsights::ReadRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 475 · prototype

```
const IRenderTraceProvider * UE::RenderTraceInsights::ReadRenderTraceProvider(const TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0590.md#sym-589517)

<a id="sym-589895"></a>

## UE::RenderTraceInsights::EditRenderTraceProvider

Plugins/RenderTraceInsights/Source/RenderTraceInsights/Public/IRenderTraceProvider.h, строка 476 · prototype

```
IEditableRenderTraceProvider * UE::RenderTraceInsights::EditRenderTraceProvider(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0590.md#sym-589518)

<a id="sym-589896"></a>

## UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.cpp, строка 15 · function

```
UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut(const int32 InChannelIndex,const uint32 InNumSamples,Audio::IAudioMixerPlatformInterface * InMixerPlatform)
```

AST · строки 15–20

```
17 Записывает в ChannelIndex значение InChannelIndex
18 Записывает в MixerPlatform значение InMixerPlatform
19 Вызывает InitializeTempBuffers(InNumSamples)
```

<a id="sym-589897"></a>

## UE::ADM::Spatialization::FSourceDirectOut::~FSourceDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.cpp, строка 22 · function

```
UE::ADM::Spatialization::FSourceDirectOut::~FSourceDirectOut()
```

AST · строки 22–27

```
24 Объявляет — FScopeLock ScopeLock(&DestructorCriticalSection);
26 Записывает в MixerPlatform значение nullptr
```

<a id="sym-589898"></a>

## UE::ADM::Spatialization::FSourceDirectOut::InitializeTempBuffers

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.cpp, строка 29 · function

```
void UE::ADM::Spatialization::FSourceDirectOut::InitializeTempBuffers(const uint32 InNumSamples)
```

AST · строки 29–40

```
31 Если (!SilienceBuffer.IsValid())
33   Записывает в SilienceBuffer значение MakeUnique<Audio::FAlignedFloatBuffer>()
35   Если (SilienceBuffer.IsValid())
37     Вызывает SilienceBuffer->SetNumZeroed(InNumSamples)
```

<a id="sym-589899"></a>

## UE::ADM::Spatialization::FSourceDirectOut::ProcessDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.cpp, строка 42 · function

```
void UE::ADM::Spatialization::FSourceDirectOut::ProcessDirectOut(const FAudioPluginSourceInputData & InInputData)
```

AST · строки 42–63

```
44 Если (!DestructorCriticalSection.TryLock())
46   Завершает вызов без значения
49 Если (MixerPlatform)
51   Если (InInputData.NumChannels == 1)
55     Объявляет — Audio::FAlignedFloatBuffer* InputBuffer = const_cast<Audio::FAlignedFloatBuffer*>(InInputData.AudioBuffer);
56     Вызывает Audio::ArrayRangeClamp(*InputBuffer, -1.0f, 1.0f)
58     Вызывает MixerPlatform->SubmitDirectOutBuffer(ChannelIndex, *InInputData.AudioBuffer)
62 Вызывает DestructorCriticalSection.Unlock()
```

<a id="sym-589900"></a>

## UE::ADM::Spatialization::FSourceDirectOut::ProcessSilence

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.cpp, строка 65 · function

```
void UE::ADM::Spatialization::FSourceDirectOut::ProcessSilence()
```

AST · строки 65–78

```
67 Если (!DestructorCriticalSection.TryLock())
69   Завершает вызов без значения
72 Если (MixerPlatform)
74   Вызывает MixerPlatform->SubmitDirectOutBuffer(ChannelIndex, *SilienceBuffer)
77 Вызывает DestructorCriticalSection.Unlock()
```

<a id="sym-589901"></a>

## UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 16 · prototype

```
UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-589902"></a>

## UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 17 · prototype

```
UE::ADM::Spatialization::FSourceDirectOut::FSourceDirectOut(const int32 InChannelIndex,const uint32 InNumSamples,Audio::IAudioMixerPlatformInterface * InMixerPlatform)
```

[Разбор связанной реализации](symbols-0590.md#sym-589896)

<a id="sym-589903"></a>

## UE::ADM::Spatialization::FSourceDirectOut::~FSourceDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 18 · prototype

```
UE::ADM::Spatialization::FSourceDirectOut::~FSourceDirectOut()
```

[Разбор связанной реализации](symbols-0590.md#sym-589897)

<a id="sym-589904"></a>

## UE::ADM::Spatialization::FSourceDirectOut::ProcessDirectOut

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 20 · prototype

```
void UE::ADM::Spatialization::FSourceDirectOut::ProcessDirectOut(const FAudioPluginSourceInputData & InInputData)
```

[Разбор связанной реализации](symbols-0590.md#sym-589899)

<a id="sym-589905"></a>

## UE::ADM::Spatialization::FSourceDirectOut::ProcessSilence

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 21 · prototype

```
void UE::ADM::Spatialization::FSourceDirectOut::ProcessSilence()
```

[Разбор связанной реализации](symbols-0590.md#sym-589900)

<a id="sym-589906"></a>

## UE::ADM::Spatialization::FSourceDirectOut::SetIsActive

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 23 · function

```
void UE::ADM::Spatialization::FSourceDirectOut::SetIsActive(const bool bInIsActive)
```

Выполняет присваивание bIsActive из bInIsActive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в bIsActive значение bInIsActive
```

<a id="sym-589907"></a>

## UE::ADM::Spatialization::FSourceDirectOut::GetIsActive

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 24 · function

```
bool UE::ADM::Spatialization::FSourceDirectOut::GetIsActive() const
```

AST · строки 24–24

```
24 Возвращает bIsActive
```

<a id="sym-589908"></a>

## UE::ADM::Spatialization::FSourceDirectOut::SetSourceId

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 26 · function

```
void UE::ADM::Spatialization::FSourceDirectOut::SetSourceId(const int32 InSourceId)
```

Выполняет присваивание SourceId из InSourceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в SourceId значение InSourceId
```

<a id="sym-589909"></a>

## UE::ADM::Spatialization::FSourceDirectOut::GetSourceId

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 27 · function

```
int32 UE::ADM::Spatialization::FSourceDirectOut::GetSourceId() const
```

AST · строки 27–27

```
27 Возвращает SourceId
```

<a id="sym-589910"></a>

## UE::ADM::Spatialization::FSourceDirectOut::InitializeTempBuffers

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMDirectOutChannel.h, строка 39 · prototype

```
void UE::ADM::Spatialization::FSourceDirectOut::InitializeTempBuffers(const uint32 InNumSamples)
```

[Разбор связанной реализации](symbols-0590.md#sym-589898)

<a id="sym-589911"></a>

## UADMEngineSubsystem::SetSendIPAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 16 · function

```
void UADMEngineSubsystem::SetSendIPAddress(const FString & InIPAddress,int32 Port)
```

AST · строки 16–32

```
18 Объявляет — using namespace UE::ADM::Spatialization;
20 Объявляет — const FString EndpointStr = FString::Printf(TEXT("%s:%i"), *InIPAddress, Port);
21 Объявляет — FIPv4Endpoint Endpoint;
22 Если (FIPv4Endpoint::Parse(EndpointStr, Endpoint))
24   Объявляет — FModule& Module = FModuleManager::Get().LoadModuleChecked<FModule>("ADMSpatialization");
25   Объявляет — FADMSpatializationFactory& SpatFactory = Module.GetFactory();
26   Вызывает SpatFactory.SetSendIPEndpoint(Endpoint)
28 Иначе
30   Вызывает UE_LOGF(LogADMSpatialization, Error, "Failed to parse specified ADM Spatialization client endpoint '%ls'. Client IP not updated for ADM Spatialization.", *EndpointStr)
```

<a id="sym-589912"></a>

## UE::ADM::Spatialization::FADMClient::FADMClient

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 58 · function

```
UE::ADM::Spatialization::FADMClient::FADMClient(const FIPv4Endpoint & InEndpoint,const int32 InObjectIndexOffset)
```

AST · строки 58–69

```
58 Инициализирует — : ObjectIndexOffset(InObjectIndexOffset)
61 Объявляет — FIPv4Endpoint IPEndpoint = InEndpoint;
62 Если (!SpatPrivate::SendEndpointCVar.IsEmpty())
64   Вызывает FIPv4Endpoint::Parse(SpatPrivate::SendEndpointCVar, IPEndpoint)
67 Записывает в ClientProxy значение UE::OSC::IClientProxy::Create(SpatPrivate::SystemName)
68 Вызывает ClientProxy->SetSendIPEndpoint(IPEndpoint)
```

<a id="sym-589913"></a>

## UE::ADM::Spatialization::FADMClient::GetObjectIndexOffset

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 71 · function

```
int32 UE::ADM::Spatialization::FADMClient::GetObjectIndexOffset() const
```

AST · строки 71–81

```
73 Если (SpatPrivate::PositionAddressOffsetCVar >= 0)
75   Возвращает SpatPrivate::PositionAddressOffsetCVar
77 Иначе
79   Возвращает ObjectIndexOffset
```

<a id="sym-589914"></a>

## UE::ADM::Spatialization::FADMClient::CreateConfigAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 83 · function

```
FOSCAddress UE::ADM::Spatialization::FADMClient::CreateConfigAddress(int32 InObjIndex,FString InMethod) const
```

AST · строки 83–96

```
85 Объявляет — TArray<FString> Containers { TEXT("adm"), TEXT("obj"), FString::FromInt(InObjIndex + GetObjectIndexOffset()), TEXT("config") };
93 Объявляет — FOSCAddress OSCAddress;
94 Вызывает OSCAddress.Set(MoveTemp(Containers), MoveTemp(InMethod))
95 Возвращает OSCAddress
```

<a id="sym-589915"></a>

## UE::ADM::Spatialization::FADMClient::CreatePositionAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 98 · function

```
FOSCAddress UE::ADM::Spatialization::FADMClient::CreatePositionAddress(int32 InObjIndex,FString InMethod) const
```

AST · строки 98–110

```
100 Объявляет — TArray<FString> Containers { TEXT("adm"), TEXT("obj"), FString::FromInt(InObjIndex + GetObjectIndexOffset()) };
107 Объявляет — FOSCAddress OSCAddress;
108 Вызывает OSCAddress.Set(MoveTemp(Containers), MoveTemp(InMethod))
109 Возвращает OSCAddress
```

<a id="sym-589916"></a>

## UE::ADM::Spatialization::FADMClient::InitObjectIndex

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 112 · function

```
void UE::ADM::Spatialization::FADMClient::InitObjectIndex(int32 InObjIndex,bool bCartesian)
```

AST · строки 112–124

```
114 Объявляет — using namespace UE::OSC;
116 Если (ClientProxy.IsValid())
118   Объявляет — FOSCAddress OSCAddress = CreateConfigAddress(InObjIndex, TEXT("cartesian"));
119   Объявляет — FOSCMessage Msg(MoveTemp(OSCAddress), { FOSCData((int32)(bCartesian)) });
120   Вызывает ClientProxy->SendMessage(Msg)
122   Вызывает UE_LOGF(LogADMSpatialization, Verbose, "InitObjectIndex: %d", InObjIndex + GetObjectIndexOffset())
```

<a id="sym-589917"></a>

## UE::ADM::Spatialization::FADMClient::SetPosition

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 126 · function

```
void UE::ADM::Spatialization::FADMClient::SetPosition(int32 InObjIndex,const FVector & InPosition)
```

AST · строки 126–139

```
128 Объявляет — using namespace UE::OSC;
130 Если (ClientProxy.IsValid())
132   Объявляет — FVector ADMPosition = UnrealToADMCoordinates(InPosition);
134   Объявляет — FOSCAddress OSCAddress = CreatePositionAddress(InObjIndex, TEXT("xyz"));
135   Объявляет — FOSCMessage Msg(MoveTemp(OSCAddress), { FOSCData((float)ADMPosition.X) , FOSCData((float)ADMPosition.Y), FOSCData((float)ADMPosition.Z) });
137   Вызывает ClientProxy->SendMessage(Msg)
```

<a id="sym-589918"></a>

## UE::ADM::Spatialization::FADMClient::IsSet

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 141 · function

```
bool UE::ADM::Spatialization::FADMClient::IsSet() const
```

Возвращает результат ClientProxy.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает ClientProxy.IsValid()
```

<a id="sym-589919"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetDisplayName

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 146 · function

```
FString UE::ADM::Spatialization::FADMSpatializationFactory::GetDisplayName()
```

AST · строки 146–149

```
148 Возвращает SpatPrivate::SystemName
```

<a id="sym-589920"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::SupportsPlatform

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 151 · function

```
bool UE::ADM::Spatialization::FADMSpatializationFactory::SupportsPlatform(const FString & PlatformName)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 151–154

```
153 Возвращает true
```

<a id="sym-589921"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::CreateNewSpatializationPlugin

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 156 · function

```
TAudioSpatializationPtr UE::ADM::Spatialization::FADMSpatializationFactory::CreateNewSpatializationPlugin(FAudioDevice * OwningDevice)
```

AST · строки 156–159

```
158 Возвращает MakeShared<FADMSpatialization>()
```

<a id="sym-589922"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetCustomSpatializationSettingsClass

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 161 · function

```
UClass * UE::ADM::Spatialization::FADMSpatializationFactory::GetCustomSpatializationSettingsClass() const
```

Возвращает результат UADMSpatializationSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает UADMSpatializationSourceSettings::StaticClass()
```

<a id="sym-589923"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::IsExternalSend

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 166 · function

```
bool UE::ADM::Spatialization::FADMSpatializationFactory::IsExternalSend()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 166–171

```
170 Возвращает true
```

<a id="sym-589924"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetMaxSupportedChannels

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 173 · function

```
int32 UE::ADM::Spatialization::FADMSpatializationFactory::GetMaxSupportedChannels()
```

AST · строки 173–176

```
175 Возвращает 1
```

<a id="sym-589925"></a>

## UE::ADM::Spatialization::FADMSpatialization::Initialize

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 178 · function

```
void UE::ADM::Spatialization::FADMSpatialization::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

AST · строки 178–215

```
180 Объявляет — FModule& Module = FModuleManager::Get().LoadModuleChecked<FModule>("ADMSpatialization");
181 Объявляет — FADMSpatializationFactory& SpatFactory = Module.GetFactory();
182 Объявляет — const FIPv4Endpoint Endpoint = SpatFactory.GetSendIPEndpoint();
184 Объявляет — int32 NumDirectOutChannels = 0;
185 Объявляет — Audio::FMixerDevice* AudioMixerDevice = static_cast<Audio::FMixerDevice*>(InitializationParams.AudioDevicePtr);
186 Если (!ensureMsgf(AudioMixerDevice, TEXT("Unable to initialize FADMSpatialization, null audio device")))
188   Завершает вызов без значения
191 Объявляет — Audio::IAudioMixerPlatformInterface* MixerPlatform = AudioMixerDevice->GetAudioMixerPlatform();
192 Если (!ensureMsgf(MixerPlatform, TEXT("Unable to initialize FADMSpatialization, null mixer platform")))
194   Завершает вызов без значения
197 Записывает в NumBedChannels значение AudioMixerDevice->GetNumDeviceChannels()
198 Записывает в NumDirectOutChannels значение AudioMixerDevice->GetNumDirectOutChannels()
200 Записывает в NumSources значение InitializationParams.NumSources
201 Записывает в SampleRate значение InitializationParams.SampleRate
203 Вызывает checkf(NumSources >= 0 && NumSources <= AudioMixerDevice->GetMaxSources(), TEXT("NumSources is expected to be in the range of 0 to max sources for the mixer device"))
204 Вызывает checkf(SampleRate == AudioMixerDevice->GetSampleRate(), TEXT("SampleRate is expected to match the mixer device sample rate"))
206 Вызывает DirectOuts.Reset(InitializationParams.NumSources)
207 Цикл — for (uint32 Index = 0; Index < InitializationParams.NumSources; Index++)
209   Вызывает DirectOuts.Emplace(Index, InitializationParams.BufferLength, MixerPlatform)
212 Вызывает SourceIdChannelMap.Empty(InitializationParams.NumSources)
214 Вызывает SetClient(FADMClient(Endpoint, NumBedChannels))
```

<a id="sym-589926"></a>

## UE::ADM::Spatialization::FADMSpatialization::Shutdown

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 217 · function

```
void UE::ADM::Spatialization::FADMSpatialization::Shutdown()
```

AST · строки 217–221

```
219 Вызывает DirectOuts.Reset()
220 Вызывает SourceIdChannelMap.Reset()
```

<a id="sym-589927"></a>

## UE::ADM::Spatialization::FADMSpatialization::SetClient

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 223 · function

```
void UE::ADM::Spatialization::FADMSpatialization::SetClient(FADMClient && InClient)
```

AST · строки 223–226

```
225 Записывает в Client значение MoveTemp(InClient)
```

<a id="sym-589928"></a>

## UE::ADM::Spatialization::FADMSpatialization::IsSpatializationEffectInitialized

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 228 · function

```
bool UE::ADM::Spatialization::FADMSpatialization::IsSpatializationEffectInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 228–231

```
230 Возвращает true
```

<a id="sym-589929"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnInitSource

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 233 · function

```
void UE::ADM::Spatialization::FADMSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,const uint32 NumChannels,USpatializationPluginSourceSettingsBase * InSettings)
```

AST · строки 233–267

```
235 Вызывает checkf((int32)SourceId < NumSources, TEXT("SourceId is expected to be less than the initialized max number of sources"))
237 Если (ensure(!SourceIdChannelMap.Contains(SourceId)))
239   Объявляет — int32 ChannelIndex = INDEX_NONE;
240   Цикл — for (int32 Index = 0; Index < DirectOuts.Num(); ++Index)
242     Если (!DirectOuts[Index].GetIsActive())
244       Записывает в ChannelIndex значение Index
245       Выходит из ближайшего цикла или switch — break;
249   Если (DirectOuts.IsValidIndex(ChannelIndex))
251     Вызывает DirectOuts[ChannelIndex].SetIsActive(true)
252     Вызывает DirectOuts[ChannelIndex].SetSourceId(SourceId)
254     Вызывает SourceIdChannelMap.Emplace(SourceId, ChannelIndex)
258     Вызывает Client.InitObjectIndex(ChannelIndex)
260     Вызывает UE_LOGF(LogADMSpatialization, Verbose, "OnInitSource: %d [%d]", SourceId, ChannelIndex)
262   Иначе
264     Вызывает UE_LOGF(LogADMSpatialization, Warning, "Failed to find available direct out channel for SourceId: %d", SourceId)
```

<a id="sym-589930"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnReleaseSource

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 269 · function

```
void UE::ADM::Spatialization::FADMSpatialization::OnReleaseSource(const uint32 SourceId)
```

AST · строки 269–285

```
271 Вызывает checkf((int32)SourceId < NumSources, TEXT("SourceId is expected to be less than the initialized max number of sources"))
273 Если (ensure(SourceIdChannelMap.Contains(SourceId)))
275   Объявляет — const int32 ChannelIndex = SourceIdChannelMap[SourceId];
277   Если (ensure(DirectOuts.IsValidIndex(ChannelIndex)))
279     Вызывает DirectOuts[ChannelIndex].SetIsActive(false)
280     Вызывает DirectOuts[ChannelIndex].SetSourceId(INDEX_NONE)
283   Вызывает SourceIdChannelMap.Remove(SourceId)
```

<a id="sym-589931"></a>

## UE::ADM::Spatialization::FADMSpatialization::ProcessAudio

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 287 · function

```
void UE::ADM::Spatialization::FADMSpatialization::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

AST · строки 287–305

```
289 Вызывает checkf(InputData.SourceId < NumSources, TEXT("SourceId is expected to be less than the initialized max number of sources"))
291 Если (SourceIdChannelMap.Contains(InputData.SourceId))
293   Объявляет — const int32 ChannelIndex = SourceIdChannelMap[InputData.SourceId];
295   Если (DirectOuts.IsValidIndex(ChannelIndex) && DirectOuts[ChannelIndex].GetIsActive())
297     Вызывает DirectOuts[ChannelIndex].ProcessDirectOut(InputData)
299     Объявляет — FTransform ListenerTransform = FTransform(InputData.SpatializationParams->ListenerPosition);
300     Объявляет — FVector ListenerRelEmitterPos = ListenerTransform.Inverse().TransformPosition(InputData.SpatializationParams->EmitterWorldPosition);
302     Вызывает Client.SetPosition(ChannelIndex, ListenerRelEmitterPos.GetSafeNormal())
```

<a id="sym-589932"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnAllSourcesProcessed

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.cpp, строка 307 · function

```
void UE::ADM::Spatialization::FADMSpatialization::OnAllSourcesProcessed()
```

AST · строки 307–317

```
309 Перебор — for (FSourceDirectOut& DirectOut : DirectOuts)
311   Если (!DirectOut.GetIsActive())
314     Вызывает DirectOut.ProcessSilence()
```

<a id="sym-589933"></a>

## UADMSpatializationSourceSettings::UADMSpatializationSourceSettings

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 27 · prototype

```
UADMSpatializationSourceSettings::UADMSpatializationSourceSettings()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589934"></a>

## UADMEngineSubsystem::ShouldCreateSubsystem

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 36 · function

```
bool UADMEngineSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-589935"></a>

## UADMEngineSubsystem::Initialize

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 37 · function

```
void UADMEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-589936"></a>

## UADMEngineSubsystem::Deinitialize

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 38 · function

```
void UADMEngineSubsystem::Deinitialize()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-589937"></a>

## UADMEngineSubsystem::SetSendIPAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 43 · prototype

```
void UADMEngineSubsystem::SetSendIPAddress(const FString & IPAddress,int32 Port)
```

[Разбор связанной реализации](symbols-0590.md#sym-589911)

Комментарий исходника

```
Set the IP Address to communicate ADM updates over OSC to
```

<a id="sym-589938"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::FADMSpatializationFactory

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 52 · prototype

```
UE::ADM::Spatialization::FADMSpatializationFactory::FADMSpatializationFactory()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589939"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::~FADMSpatializationFactory

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 53 · prototype

```
UE::ADM::Spatialization::FADMSpatializationFactory::~FADMSpatializationFactory()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589940"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetDisplayName

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 55 · prototype

```
FString UE::ADM::Spatialization::FADMSpatializationFactory::GetDisplayName()
```

[Разбор связанной реализации](symbols-0590.md#sym-589919)

<a id="sym-589941"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::SupportsPlatform

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 56 · prototype

```
bool UE::ADM::Spatialization::FADMSpatializationFactory::SupportsPlatform(const FString & PlatformName)
```

[Разбор связанной реализации](symbols-0590.md#sym-589920)

<a id="sym-589942"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::CreateNewSpatializationPlugin

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 57 · prototype

```
TAudioSpatializationPtr UE::ADM::Spatialization::FADMSpatializationFactory::CreateNewSpatializationPlugin(FAudioDevice * OwningDevice)
```

[Разбор связанной реализации](symbols-0590.md#sym-589921)

<a id="sym-589943"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetCustomSpatializationSettingsClass

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 58 · prototype

```
UClass * UE::ADM::Spatialization::FADMSpatializationFactory::GetCustomSpatializationSettingsClass() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589922)

<a id="sym-589944"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::IsExternalSend

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 59 · prototype

```
bool UE::ADM::Spatialization::FADMSpatializationFactory::IsExternalSend()
```

[Разбор связанной реализации](symbols-0590.md#sym-589923)

<a id="sym-589945"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetMaxSupportedChannels

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 60 · prototype

```
int32 UE::ADM::Spatialization::FADMSpatializationFactory::GetMaxSupportedChannels()
```

[Разбор связанной реализации](symbols-0590.md#sym-589924)

<a id="sym-589946"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::SetSendIPEndpoint

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 62 · function

```
void UE::ADM::Spatialization::FADMSpatializationFactory::SetSendIPEndpoint(const FIPv4Endpoint & InIPEndpoint)
```

AST · строки 62–66

```
64 Объявляет — FScopeLock Lock(&ClientIPCritSec);
65 Записывает в IPEndpoint значение InIPEndpoint
```

<a id="sym-589947"></a>

## UE::ADM::Spatialization::FADMSpatializationFactory::GetSendIPEndpoint

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 68 · function

```
const FIPv4Endpoint & UE::ADM::Spatialization::FADMSpatializationFactory::GetSendIPEndpoint() const
```

Границы Ctags · строки 68–72

```
70 Объявляет — FScopeLock Lock(&ClientIPCritSec);
71 Возвращает IPEndpoint
```

<a id="sym-589948"></a>

## UE::ADM::Spatialization::FADMClient::FADMClient

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 84 · prototype

```
UE::ADM::Spatialization::FADMClient::FADMClient()
```

Явное объявление · строки 84–84

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589949"></a>

## UE::ADM::Spatialization::FADMClient::FADMClient

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 85 · prototype

```
UE::ADM::Spatialization::FADMClient::FADMClient(const FIPv4Endpoint & InEndpoint,const int32 InObjectIndexOffset=0)
```

[Разбор связанной реализации](symbols-0590.md#sym-589912)

<a id="sym-589950"></a>

## UE::ADM::Spatialization::FADMClient::InitObjectIndex

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 87 · prototype

```
void UE::ADM::Spatialization::FADMClient::InitObjectIndex(int32 InObjIndex,bool bCartesian=true)
```

[Разбор связанной реализации](symbols-0590.md#sym-589916)

<a id="sym-589951"></a>

## UE::ADM::Spatialization::FADMClient::IsSet

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 88 · prototype

```
bool UE::ADM::Spatialization::FADMClient::IsSet() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589918)

<a id="sym-589952"></a>

## UE::ADM::Spatialization::FADMClient::SetPosition

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 90 · prototype

```
void UE::ADM::Spatialization::FADMClient::SetPosition(int32 InObjIndex,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-0590.md#sym-589917)

<a id="sym-589953"></a>

## UE::ADM::Spatialization::FADMClient::GetObjectIndexOffset

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 96 · prototype

```
int32 UE::ADM::Spatialization::FADMClient::GetObjectIndexOffset() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589913)

<a id="sym-589954"></a>

## UE::ADM::Spatialization::FADMClient::CreateConfigAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 98 · prototype

```
FOSCAddress UE::ADM::Spatialization::FADMClient::CreateConfigAddress(int32 InObjIndex,FString InMethod) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589914)

<a id="sym-589955"></a>

## UE::ADM::Spatialization::FADMClient::CreatePositionAddress

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 99 · prototype

```
FOSCAddress UE::ADM::Spatialization::FADMClient::CreatePositionAddress(int32 InObjIndex,FString InMethod) const
```

[Разбор связанной реализации](symbols-0590.md#sym-589915)

<a id="sym-589956"></a>

## UE::ADM::Spatialization::FADMClient::UnrealToADMCoordinates

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 101 · function

```
FVector UE::ADM::Spatialization::FADMClient::UnrealToADMCoordinates(const FVector & InPosition)
```

AST · строки 101–114

```
113 Возвращает { InPosition.Y, InPosition.X, InPosition.Z }
```

<a id="sym-589957"></a>

## UE::ADM::Spatialization::FADMSpatialization::FADMSpatialization

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 121 · prototype

```
UE::ADM::Spatialization::FADMSpatialization::FADMSpatialization()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589958"></a>

## UE::ADM::Spatialization::FADMSpatialization::~FADMSpatialization

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 122 · prototype

```
UE::ADM::Spatialization::FADMSpatialization::~FADMSpatialization()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-589959"></a>

## UE::ADM::Spatialization::FADMSpatialization::Initialize

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 124 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::Initialize(const FAudioPluginInitializationParams InitializationParams)
```

[Разбор связанной реализации](symbols-0590.md#sym-589925)

<a id="sym-589960"></a>

## UE::ADM::Spatialization::FADMSpatialization::IsSpatializationEffectInitialized

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 125 · prototype

```
bool UE::ADM::Spatialization::FADMSpatialization::IsSpatializationEffectInitialized() const
```

[Разбор связанной реализации](symbols-0590.md#sym-589928)

<a id="sym-589961"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnInitSource

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 126 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::OnInitSource(const uint32 SourceId,const FName & AudioComponentUserId,const uint32 NumChannels,USpatializationPluginSourceSettingsBase * InSettings)
```

[Разбор связанной реализации](symbols-0590.md#sym-589929)

<a id="sym-589962"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnReleaseSource

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 127 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::OnReleaseSource(const uint32 SourceId)
```

[Разбор связанной реализации](symbols-0590.md#sym-589930)

<a id="sym-589963"></a>

## UE::ADM::Spatialization::FADMSpatialization::ProcessAudio

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 128 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::ProcessAudio(const FAudioPluginSourceInputData & InputData,FAudioPluginSourceOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0590.md#sym-589931)

<a id="sym-589964"></a>

## UE::ADM::Spatialization::FADMSpatialization::OnAllSourcesProcessed

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 129 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::OnAllSourcesProcessed()
```

[Разбор связанной реализации](symbols-0590.md#sym-589932)

<a id="sym-589965"></a>

## UE::ADM::Spatialization::FADMSpatialization::Shutdown

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 130 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::Shutdown()
```

[Разбор связанной реализации](symbols-0590.md#sym-589926)

<a id="sym-589966"></a>

## UE::ADM::Spatialization::FADMSpatialization::SetClient

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatialization.h, строка 132 · prototype

```
void UE::ADM::Spatialization::FADMSpatialization::SetClient(FADMClient && InClient)
```

[Разбор связанной реализации](symbols-0590.md#sym-589927)

<a id="sym-589967"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogADMSpatialization,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-589968"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogADMSpatialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-589969"></a>

## UE::ADM::Spatialization::FModule::StartupModule

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.cpp, строка 13 · function

```
void UE::ADM::Spatialization::FModule::StartupModule()
```

AST · строки 13–37

```
15 Вызывает IModularFeatures::Get().RegisterModularFeature(IAudioSpatializationFactory::GetModularFeatureName(), &SpatializationFactory)
17 Если (const UADMSpatializationSettings* Settings = GetDefault<UADMSpatializationSettings>())
19   Объявляет — FIPv4Address IPAddress;
20   Если (FIPv4Address::Parse(Settings->IPAddress, IPAddress))
22     Вызывает SpatializationFactory.SetSendIPEndpoint(FIPv4Endpoint(IPAddress, Settings->IPPort))
24   Иначе
26     Вызывает UE_LOGF(LogADMSpatialization, Display, "Failed to parse specified default ADM Spatialization client endpoint in developer settings. Default IP not set for ADM Spatialization.")
29 Иначе
31   Вызывает UE_LOGF(LogADMSpatialization, Error, "Failed to find ADM Spatialization Developer Settings. Default IP not set for ADM Spatialization.")
35 Объявляет — constexpr bool bEnable = true;
36 Вызывает FAudioDeviceManager::EnableAggregateDeviceSupport(bEnable)
```

<a id="sym-589970"></a>

## UE::ADM::Spatialization::FModule::ShutdownModule

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.cpp, строка 39 · function

```
void UE::ADM::Spatialization::FModule::ShutdownModule()
```

AST · строки 39–42

```
41 Вызывает IModularFeatures::Get().UnregisterModularFeature(IAudioSpatializationFactory::GetModularFeatureName(), &SpatializationFactory)
```

<a id="sym-589971"></a>

## UE::ADM::Spatialization::FModule::GetFactory

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.cpp, строка 44 · function

```
FADMSpatializationFactory & UE::ADM::Spatialization::FModule::GetFactory()
```

Границы Ctags · строки 44–47

```
46 Возвращает SpatializationFactory
```

<a id="sym-589972"></a>

## UE::ADM::Spatialization::FModule::GetFactory

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.h, строка 13 · prototype

```
FADMSpatializationFactory & UE::ADM::Spatialization::FModule::GetFactory()
```

[Разбор связанной реализации](symbols-0590.md#sym-589971)

<a id="sym-589973"></a>

## UE::ADM::Spatialization::FModule::StartupModule

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.h, строка 15 · prototype

```
void UE::ADM::Spatialization::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589969)

<a id="sym-589974"></a>

## UE::ADM::Spatialization::FModule::ShutdownModule

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationModule.h, строка 16 · prototype

```
void UE::ADM::Spatialization::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0590.md#sym-589970)

<a id="sym-589975"></a>

## UADMSpatializationSettings::ADMConnect

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationSettings.cpp, строка 13 · function

```
void UADMSpatializationSettings::ADMConnect()
```

AST · строки 13–42

```
15 Объявляет — using namespace UE::ADM::Spatialization;
17 Объявляет — FIPv4Address ADMAddress;
18 Вызывает FIPv4Address::Parse(IPAddress, ADMAddress)
19 Объявляет — FIPv4Endpoint ADMEndpoint(ADMAddress, IPPort);
21 Объявляет — FModule& ADMSpatializationModule = FModuleManager::Get().LoadModuleChecked<FModule>("ADMSpatialization");
22 Объявляет — FADMSpatializationFactory& SpatFactory = ADMSpatializationModule.GetFactory();
23 Вызывает SpatFactory.SetSendIPEndpoint(ADMEndpoint)
25 Объявляет — FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get();
26 Вызывает check(AudioDeviceManager)
28 Вызывает AudioDeviceManager->IterateOverAllDevices([&SpatFactory, &ADMEndpoint](Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice) { if (AudioDevice) { FAudioDevice::FAudioSpatializationInterfaceInfo Info = AudioDevice->GetCurrentSpatializationPluginInterfaceInfo(); if (Info.PluginName == SpatFactory.GetDisplayName()) { if (FADMSpatialization* Spatializer = static_cast<FADMSpatialization*>(AudioDevice->GetSpatializationPluginInterface().Get())) { Spatializer->SetClient(FADMClient(ADMEndpoint)); } } } })
```

<a id="sym-589976"></a>

## UADMSpatializationSettings::ADMConnect::__anon362697810102

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationSettings.cpp, строка 29 · function

```
UADMSpatializationSettings::ADMConnect::__anon362697810102(Audio::FDeviceId DeviceId, FAudioDevice* AudioDevice)
```

Лямбда AST · строки 29–41

```
28 Захват лямбды — [&SpatFactory, &ADMEndpoint]
30 Если (AudioDevice)
32   Объявляет — FAudioDevice::FAudioSpatializationInterfaceInfo Info = AudioDevice->GetCurrentSpatializationPluginInterfaceInfo();
33   Если (Info.PluginName == SpatFactory.GetDisplayName())
35     Если (FADMSpatialization* Spatializer = static_cast<FADMSpatialization*>(AudioDevice->GetSpatializationPluginInterface().Get()))
37       Вызывает Spatializer->SetClient(FADMClient(ADMEndpoint))
```

<a id="sym-589977"></a>

## UADMSpatializationSettings::PostEditChangeProperty

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationSettings.cpp, строка 44 · function

```
void UADMSpatializationSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 44–55

```
46 Объявляет — const FName PropName = InPropertyChangedEvent.GetPropertyName();
47 Объявляет — const bool bUpdatedADMClientSettings = PropName == GET_MEMBER_NAME_CHECKED(UADMSpatializationSettings, IPAddress) || PropName == GET_MEMBER_NAME_CHECKED(UADMSpatializationSettings, IPPort);
51 Если (bUpdatedADMClientSettings)
53   Вызывает ADMConnect()
```

<a id="sym-589978"></a>

## UADMSpatializationSettings::ADMConnect

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationSettings.h, строка 31 · prototype

```
void UADMSpatializationSettings::ADMConnect()
```

[Разбор связанной реализации](symbols-0590.md#sym-589975)

Комментарий исходника

```
Initializes (or reinitializes) the ADM client with the given settings.
```

<a id="sym-589979"></a>

## UADMSpatializationSettings::PostEditChangeProperty

Plugins/Runtime/ADM/Source/ADMSpatialization/Private/ADMSpatializationSettings.h, строка 33 · prototype

```
void UADMSpatializationSettings::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0590.md#sym-589977)

<a id="sym-589980"></a>

## UARLiveLinkRetargetAsset::PostEditChangeProperty

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARLiveLinkRetargetAsset.cpp, строка 7 · function

```
void UARLiveLinkRetargetAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 7–80

```
10 Если (!BoneMap.Num())
12   Если (PropertyChangedEvent.Property)
14     Объявляет — const FName PropertyName(PropertyChangedEvent.Property->GetFName());
15     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, SourceType))
17       Если (SourceType == EARLiveLinkSourceType::ARKitPoseTracking)
19         Записывает в BoneMap значение { {TEXT("hips_joint"), TEXT("pelvis")}, {TEXT("spine_2_joint"), TEXT("spine_01")}, {TEXT("spine_4_joint"), TEXT("spine_02")}, {TEXT("spine_7_joint"), TEXT("spine_03")}, {TEXT("left_shoulder_1_joint"), TEXT("clavicle_l")}, {TEXT("left_arm_joint"), TEXT("upperarm_l")}, {TEXT("left_forearm_joint"), TEXT("lowerarm_l")}, {TEXT("left_hand_joint"), TEXT("hand_l")}, {TEXT("left_handIndex_1_joint"), TEXT("index_01_l")}, {TEXT("left_handIndex_2_joint"), TEXT("index_02_l")}, {TEXT("left_handIndex_3_joint"), TEXT("index_03_l")}, {TEXT("left_handMid_1_joint"), TEXT("middle_01_l")}, {TEXT("left_handMid_2_joint"), TEXT("middle_02_l")}, {TEXT("left_handMid_3_joint"), TEXT("middle_03_l")}, {TEXT("left_handPinky_1_joint"), TEXT("pinky_01_l")}, {TEXT("left_handPinky_2_joint"), TEXT("pinky_02_l")}, {TEXT("left_handPinky_3_joint"), TEXT("pinky_03_l")}, {TEXT("left_handRing_1_joint"), TEXT("ring_01_l")}, {TEXT("left_handRing_2_joint"), TEXT("ring_02_l")}, {TEXT("left_handRing_3_joint"), TEXT("ring_03_l")}, {TEXT("left_handThumbStart_joint"), TEXT("thumb_01_l")}, {TEXT("left_handThumb_1_joint"), TEXT("thumb_02_l")}, {TEXT("left_handThumb_2_joint"), TEXT("thumb_03_l")}, {TEXT("right_shoulder_1_joint"), TEXT("clavicle_r")}, {TEXT("right_arm_joint"), TEXT("upperarm_r")}, {TEXT("right_forearm_joint"), TEXT("lowerarm_r")}, {TEXT("right_hand_joint"), TEXT("hand_r")}, {TEXT("right_handIndex_1_joint"), TEXT("index_01_r")}, {TEXT("right_handIndex_2_joint"), TEXT("index_02_r")}, {TEXT("right_handIndex_3_joint"), TEXT("index_03_r")}, {TEXT("right_handMid_1_joint"), TEXT("middle_01_r")}, {TEXT("right_handMid_2_joint"), TEXT("middle_02_r")}, {TEXT("right_handMid_3_joint"), TEXT("middle_03_r")}, {TEXT("right_handPinky_1_joint"), TEXT("pinky_01_r")}, {TEXT("right_handPinky_2_joint"), TEXT("pinky_02_r")}, {TEXT("right_handPinky_3_joint"), TEXT("pinky_03_r")}, {TEXT("right_handRing_1_joint"), TEXT("ring_01_r")}, {TEXT("right_handRing_2_joint"), TEXT("ring_02_r")}, {TEXT("right_handRing_3_joint"), TEXT("ring_03_r")}, {TEXT("right_handThumbStart_joint"), TEXT("thumb_01_r")}, {TEXT("right_handThumb_1_joint"), TEXT("thumb_02_r")}, {TEXT("right_handThumb_2_joint"), TEXT("thumb_03_r")}, {TEXT("neck_1_joint"), TEXT("neck_01")}, {TEXT("head_joint"), TEXT("head")}, {TEXT("left_upLeg_joint"), TEXT("thigh_l")}, {TEXT("left_leg_joint"), TEXT("calf_l")}, {TEXT("left_foot_joint"), TEXT("foot_l")}, {TEXT("left_toes_joint"), TEXT("ball_l")}, {TEXT("right_upLeg_joint"), TEXT("thigh_r")}, {TEXT("right_leg_joint"), TEXT("calf_r")}, {TEXT("right_foot_joint"), TEXT("foot_r")}, {TEXT("right_toes_joint"), TEXT("ball_r")} }
79 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-589981"></a>

## UARLiveLinkRetargetAsset::BuildPoseFromAnimationData

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARLiveLinkRetargetAsset.cpp, строка 83 · function

```
void UARLiveLinkRetargetAsset::BuildPoseFromAnimationData(float DeltaTime,const FLiveLinkSkeletonStaticData * InSkeletonData,const FLiveLinkAnimationFrameData * InFrameData,FCompactPose & OutPose)
```

AST · строки 83–92

```
85 Объявляет — static const auto& FeatureName = IARLiveLinkRetargetingLogic::GetModularFeatureName();
86 Объявляет — auto& ModularFeatures = IModularFeatures::Get();
87 Если (ModularFeatures.IsModularFeatureAvailable(FeatureName))
89   Объявляет — auto& Logic = ModularFeatures.GetModularFeature<IARLiveLinkRetargetingLogic>(FeatureName);
90   Вызывает Logic.BuildPoseFromAnimationData(*this, DeltaTime, InSkeletonData, InFrameData, OutPose)
```

<a id="sym-589982"></a>

## UARLiveLinkRetargetAsset::GetRemappedBoneName

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARLiveLinkRetargetAsset.cpp, строка 94 · function

```
FName UARLiveLinkRetargetAsset::GetRemappedBoneName(FName BoneName) const
```

AST · строки 94–101

```
96 Если (auto Record = BoneMap.Find(BoneName))
98   Возвращает *Record
100 Возвращает BoneName
```

<a id="sym-589983"></a>

## AARPassthroughManager::AARPassthroughManager

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 11 · function

```
AARPassthroughManager::AARPassthroughManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(TEXT("RootComponent"))
15 Записывает в PassthroughUpdateComponent значение CreateDefaultSubobject<UPassthroughMaterialUpdateComponent>(TEXT("PassthroughUpdateComponent"))
18 Записывает в PassthroughUpdateComponent->CreationMethod значение EComponentCreationMethod::Instance
```

<a id="sym-589984"></a>

## AARPassthroughManager::BeginPlay

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 21 · function

```
void AARPassthroughManager::BeginPlay()
```

AST · строки 21–26

```
23 Вызывает Super::BeginPlay()
25 Вызывает UARLifeCycleComponent::OnSpawnARActorDelegate.AddUObject(this, &ThisClass::OnSpawnARActor)
```

<a id="sym-589985"></a>

## AARPassthroughManager::OnSpawnARActor

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 28 · function

```
void AARPassthroughManager::OnSpawnARActor(AARActor * NewARActor,UARComponent * NewARComponent,FGuid NativeID)
```

AST · строки 28–57

```
30 Ветка препроцессора — #if !UE_SERVER
31   Если (!NewARComponent)
33     Завершает вызов без значения
36   Объявляет — auto bIsValidComponent = false;
38   Перебор — for (auto ComponentClass : ARComponentClasses)
40     Если (ComponentClass && NewARComponent->GetClass()->IsChildOf(ComponentClass))
42       Записывает в bIsValidComponent значение true
43       Выходит из ближайшего цикла или switch — break;
47   Если (bIsValidComponent)
49     Вызывает NewARComponent->OnMRMeshCreated.AddUObject(this, &ThisClass::OnMRMeshCreated)
50     Вызывает NewARComponent->OnMRMeshDestroyed.AddUObject(this, &ThisClass::OnMRMeshDestroyed)
51     Если (auto MeshComponent = NewARComponent->GetMRMesh())
53       Вызывает OnMRMeshCreated(MeshComponent)
```

<a id="sym-589986"></a>

## AARPassthroughManager::OnMRMeshCreated

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 59 · function

```
void AARPassthroughManager::OnMRMeshCreated(UMRMeshComponent * MeshComponent)
```

Передаёт управление PassthroughUpdateComponent->AddAffectedComponent с аргументами MeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает PassthroughUpdateComponent->AddAffectedComponent(MeshComponent)
```

<a id="sym-589987"></a>

## AARPassthroughManager::OnMRMeshDestroyed

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 64 · function

```
void AARPassthroughManager::OnMRMeshDestroyed(UMRMeshComponent * MeshComponent)
```

Передаёт управление PassthroughUpdateComponent->RemoveAffectedComponent с аргументами MeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает PassthroughUpdateComponent->RemoveAffectedComponent(MeshComponent)
```

<a id="sym-589988"></a>

## AARPassthroughManager::GetPassthroughMaterialUpdateComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARPassthroughManager.cpp, строка 69 · function

```
UPassthroughMaterialUpdateComponent * AARPassthroughManager::GetPassthroughMaterialUpdateComponent() const
```

AST · строки 69–72

```
71 Возвращает PassthroughUpdateComponent
```

<a id="sym-589989"></a>

## FARUtilitiesModule::StartupModule

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilities.cpp, строка 8 · function

```
void FARUtilitiesModule::StartupModule()
```

AST · строки 8–11

```
9 Пустое тело функции.
```

<a id="sym-589990"></a>

## FARUtilitiesModule::ShutdownModule

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilities.cpp, строка 13 · function

```
void FARUtilitiesModule::ShutdownModule()
```

AST · строки 13–17

```
14 Пустое тело функции.
```

<a id="sym-589991"></a>

## UARUtilitiesFunctionLibrary::GetUVOffset

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilitiesFunctionLibrary.cpp, строка 8 · function

```
FVector2D UARUtilitiesFunctionLibrary::GetUVOffset(const FVector2D & ViewSize,const FVector2D & TextureSize)
```

AST · строки 8–23

```
10 Объявляет — const auto ViewAspectRatio = ViewSize.X / ViewSize.Y;
11 Объявляет — const auto TextureAspectRatio = TextureSize.X / TextureSize.Y;
12 Объявляет — FVector2D Offset(0, 0);
14 Если (ViewAspectRatio > TextureAspectRatio)
16   Записывает в Offset.Y значение (1.f - TextureAspectRatio / ViewAspectRatio) * 0.5f
18 Иначе
20   Записывает в Offset.X значение (1.f - ViewAspectRatio / TextureAspectRatio) * 0.5f
22 Возвращает Offset
```

<a id="sym-589992"></a>

## UARUtilitiesFunctionLibrary::GetPassthroughCameraUVs

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilitiesFunctionLibrary.cpp, строка 25 · function

```
void UARUtilitiesFunctionLibrary::GetPassthroughCameraUVs(TArray<FVector2D> & OutUVs,const FVector2D & UVOffset)
```

AST · строки 25–32

```
27 Вызывает OutUVs.SetNumUninitialized(4)
28 Записывает в OutUVs[0] значение FVector2D(UVOffset.X, UVOffset.Y)
29 Записывает в OutUVs[1] значение FVector2D(UVOffset.X, 1.0f - UVOffset.Y)
30 Записывает в OutUVs[2] значение FVector2D(1.0f - UVOffset.X, UVOffset.Y)
31 Записывает в OutUVs[3] значение FVector2D(1.0f - UVOffset.X, 1.0f - UVOffset.Y)
```

<a id="sym-589993"></a>

## UARUtilitiesFunctionLibrary::UpdateCameraTextureParam

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilitiesFunctionLibrary.cpp, строка 34 · function

```
void UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(UMaterialInstanceDynamic * MaterialInstance,UTexture * CameraTexture,float ColorScale)
```

AST · строки 34–45

```
36 Если (MaterialInstance && CameraTexture)
38   Объявляет — static const FName ParamName(TEXT("CameraTexture"));
39   Объявляет — static const FName ExternalParamName(TEXT("ExternalCameraTexture"));
40   Объявляет — static const FName ColorScaleParamName(TEXT("ColorScale"));
41   Объявляет — const auto bIsExternalTexture = CameraTexture->GetMaterialType() == EMaterialValueType::MCT_TextureExternal;
42   Вызывает MaterialInstance->SetTextureParameterValue(bIsExternalTexture ? ExternalParamName : ParamName, CameraTexture)
43   Вызывает MaterialInstance->SetScalarParameterValue(ColorScaleParamName, ColorScale)
```

<a id="sym-589994"></a>

## UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilitiesFunctionLibrary.cpp, строка 47 · function

```
void UARUtilitiesFunctionLibrary::UpdateSceneDepthTexture(UMaterialInstanceDynamic * MaterialInstance,UTexture * SceneDepthTexture,float DepthToMeterScale)
```

AST · строки 47–57

```
49 Если (MaterialInstance && SceneDepthTexture)
51   Объявляет — static const FName SceneDepthTextureParamName(TEXT("SceneDepthTexture"));
52   Объявляет — static const FName DepthToMeterScaleParamName(TEXT("DepthToMeterScale"));
54   Вызывает MaterialInstance->SetTextureParameterValue(SceneDepthTextureParamName, SceneDepthTexture)
55   Вызывает MaterialInstance->SetScalarParameterValue(DepthToMeterScaleParamName, DepthToMeterScale)
```

<a id="sym-589995"></a>

## UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/ARUtilitiesFunctionLibrary.cpp, строка 59 · function

```
void UARUtilitiesFunctionLibrary::UpdateWorldToMeterScale(UMaterialInstanceDynamic * MaterialInstance,float WorldToMeterScale)
```

AST · строки 59–66

```
61 Если (MaterialInstance)
63   Объявляет — static const FName WorldToMeterScaleParamName(TEXT("WorldToMeterScale"));
64   Вызывает MaterialInstance->SetScalarParameterValue(WorldToMeterScaleParamName, WorldToMeterScale)
```

<a id="sym-589996"></a>

## UPassthroughMaterialUpdateComponent::UPassthroughMaterialUpdateComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/PassthroughMaterialUpdateComponent.cpp, строка 11 · function

```
UPassthroughMaterialUpdateComponent::UPassthroughMaterialUpdateComponent()
```

AST · строки 11–26

```
13 Ветка препроцессора — #if UE_SERVER
14   Записывает в PrimaryComponentTick.bCanEverTick значение false
15   Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
16   Ветка препроцессора — #else
17     Записывает в PrimaryComponentTick.bCanEverTick значение true
18     Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
20     Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultPassthroughMaterialRef(TEXT("/ARUtilities/Materials/M_ScreenSpacePassthroughCamera.M_ScreenSpacePassthroughCamera"));
21     Записывает в PassthroughMaterial значение DefaultPassthroughMaterialRef.Object
23     Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultPassthroughMaterialExternalTextureRef(TEXT("/ARUtilities/Materials/MI_ScreenSpacePassthroughCameraExternalTexture.MI_ScreenSpacePassthroughCameraExternalTexture"));
24     Записывает в PassthroughMaterialExternalTexture значение DefaultPassthroughMaterialExternalTextureRef.Object
```

<a id="sym-589997"></a>

## UPassthroughMaterialUpdateComponent::TickComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/PassthroughMaterialUpdateComponent.cpp, строка 28 · function

```
void UPassthroughMaterialUpdateComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 28–65

```
30 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
32 Ветка препроцессора — #if !UE_SERVER
33   Если (auto Texture = UARBlueprintLibrary::GetARTexture(TextureType))
35     Объявляет — const auto bIsExternalTexture = Texture->GetMaterialType() == EMaterialValueType::MCT_TextureExternal;
38     Перебор — for (auto Component : PendingComponents)
40       Если (Component)
42         Вызывает Component->CreateAndSetMaterialInstanceDynamicFromMaterial(0, bIsExternalTexture ? PassthroughMaterialExternalTexture : PassthroughMaterial)
43         Вызывает AffectedComponents.Add(Component)
47     Записывает в PendingComponents значение {}
50     Перебор — for (auto Component : AffectedComponents)
52       Если (Component)
54         Если (auto MaterialInstance = Cast<UMaterialInstanceDynamic>(Component->GetMaterial(0)))
56           Вызывает UARUtilitiesFunctionLibrary::UpdateCameraTextureParam(MaterialInstance, Texture)
58           Объявляет — static const FName DebugColorParam(TEXT("DebugColor"));
59           Вызывает MaterialInstance->SetVectorParameterValue(DebugColorParam, PassthroughDebugColor)
```

<a id="sym-589998"></a>

## UPassthroughMaterialUpdateComponent::AddAffectedComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/PassthroughMaterialUpdateComponent.cpp, строка 67 · function

```
void UPassthroughMaterialUpdateComponent::AddAffectedComponent(UPrimitiveComponent * InComponent)
```

AST · строки 67–78

```
69 Ветка препроцессора — #if !UE_SERVER
70   Если (!InComponent)
72     Завершает вызов без значения
76   Вызывает PendingComponents.Add(InComponent)
```

<a id="sym-589999"></a>

## UPassthroughMaterialUpdateComponent::RemoveAffectedComponent

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/PassthroughMaterialUpdateComponent.cpp, строка 80 · function

```
void UPassthroughMaterialUpdateComponent::RemoveAffectedComponent(UPrimitiveComponent * InComponent)
```

AST · строки 80–91

```
82 Ветка препроцессора — #if !UE_SERVER
83   Если (!InComponent)
85     Завершает вызов без значения
88   Вызывает AffectedComponents.RemoveSingleSwap(InComponent)
89   Вызывает PendingComponents.RemoveSingleSwap(InComponent)
```

<a id="sym-590000"></a>

## UPassthroughMaterialUpdateComponent::SetPassthroughDebugColor

Plugins/Runtime/AR/ARUtilities/Source/ARUtilities/Private/PassthroughMaterialUpdateComponent.cpp, строка 93 · function

```
void UPassthroughMaterialUpdateComponent::SetPassthroughDebugColor(FLinearColor NewDebugColor)
```

Выполняет присваивание PassthroughDebugColor из NewDebugColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в PassthroughDebugColor значение NewDebugColor
```

